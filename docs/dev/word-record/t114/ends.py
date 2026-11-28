"""HTML's and the PDF's tables, read from the harness's outputs
(scripts/xfmt/run.py --out DIR), for T114's Word reading (read.py).

- The PDF (Typst): each page rendered by Ghostscript at 720 dpi (10 px per
  pt, t113/ends.py's `render`). A rule is a run of rows whose mean ink
  over the page's width stands out (a table's rules are the only long
  dark lines of the probes); its top and bottom are the half-height
  crossings of that mean, its ends the half-ink crossings along its
  middle row. Text from Ghostscript's txtwrite (scripts/xfmt/baselines.py):
  each span's left edge (its first glyph's origin) and baseline, so a
  cell's text start is its span's left; a list marker is a span of its
  own.
- HTML (Chrome's layout with print media emulated at 605 px, run.py's
  "screen" column): one headless Chrome over the DevTools protocol
  (cdp-eval.mjs) returns each table's border box, each cell's border box,
  border widths and text start (a Range over its first text), in pt.
  Chrome's printed PDF (run.py's print.pdf) gives the list markers'
  baselines (`print_markers`, pt from the page's top and left edges),
  which the DOM does not show.

x is in pt from the leftmost text start (the margin in the PDF, the
document's content edge in HTML), y from the page's top in the PDF and
from the document's top in HTML (only distances compare across formats).
t113/ends.py's callout bars come along for documents with callouts.

usage: ends.py <harness out>/<name> <out.json>"""
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
XFMT = ROOT / "scripts" / "xfmt"
sys.path.insert(0, str(XFMT))
sys.path.insert(0, str(HERE.parent / "t113"))
import baselines  # noqa: E402
import ends as t113_ends  # noqa: E402

DPI = 720
PX = DPI / 72
PT_PER_CSS_PX = 0.75
WIDTH_PX = 605
# A rule's rows: their mean ink (0 paper .. 255 black) over the page's
# width stands above this; a 100 pt rule on A4 gives about 43, a line of
# text well under 10.
RULE_MEAN = 20
# The shortest rule (px at 720 dpi): 100 pt.
MIN_RULE = 100 * PX


def grey_rows(path, width, height):
    """The mean darkness of each pixel row (0..255), through ImageMagick's
    box scaling to one column."""
    raw = subprocess.run(
        [
            "magick", str(path), "-colorspace", "gray", "-negate",
            "-filter", "box", "-resize", f"1x{height}!", "-depth", "8",
            "gray:-"
        ],
        capture_output=True, check=True, timeout=300,
    ).stdout
    return list(raw)


def grey_row(path, width, y):
    """The darkness of each pixel of row y (0..255)."""
    raw = subprocess.run(
        [
            "magick", str(path), "-crop", f"{width}x1+0+{y}", "+repage",
            "-colorspace", "gray", "-negate", "-depth", "8", "gray:-"
        ],
        capture_output=True, check=True, timeout=300,
    ).stdout
    return list(raw)


def crossing_up(values, level, start):
    """Fractional pixel edge where values rise through level, searching
    left from `start` (values[start] >= level)."""
    index = start
    while index > 0 and values[index - 1] >= level:
        index -= 1
    if index == 0:
        return 0.0
    before, after = values[index - 1], values[index]
    return index - 1 + (level - before) / (after - before) + 0.5


def crossing_down(values, level, start):
    index = start
    while index + 1 < len(values) and values[index + 1] >= level:
        index += 1
    if index + 1 >= len(values):
        return float(len(values))
    before, after = values[index], values[index + 1]
    return index + (before - level) / (before - after) + 0.5


def longest_run(values, level):
    """First and last index of the longest run of values >= level."""
    best = (0, -1)
    start = None
    for index, value in enumerate(values + [level - 1]):
        if value >= level and start is None:
            start = index
        elif value < level and start is not None:
            if index - 1 - start > best[1] - best[0]:
                best = (start, index - 1)
            start = None
    return best


def origin(xs):
    """The least of `xs`: the text start of the body's paragraphs (the
    margin), left of every cell's, list item's and centred title's."""
    return min(xs)


def pdf_rules(pdf, folder):
    """Every rule of every page: page, top, bottom, thickness, left and
    right ends (pt from the page's top and left edges)."""
    result = []
    for number, path in enumerate(t113_ends.render(pdf, folder), start=1):
        page = t113_ends.Page(path)
        rows = grey_rows(path, page.width, page.height)
        y = 0
        while y < len(rows):
            if rows[y] <= RULE_MEAN:
                y += 1
                continue
            end = y
            while end + 1 < len(rows) and rows[end + 1] > RULE_MEAN:
                end += 1
            peak = max(rows[y:end + 1])
            middle = (y + end) // 2
            top = crossing_up(rows, peak / 2, rows.index(peak, y))
            bottom = crossing_down(rows, peak / 2, rows.index(peak, y))
            line = grey_row(path, page.width, middle)
            high = max(line)
            # A rule is the row's longest run inked without a break; a row
            # of bold text (a head row's capitals) has none as long, and a
            # callout's bar beside a rule is a run of its own.
            first, last = longest_run(line, high / 2)
            if last - first < MIN_RULE:
                y = end + 1
                continue
            left = crossing_up(line, high / 2, first)
            right = crossing_down(line, high / 2, last)
            result.append({
                "page": number, "top": top / PX, "bottom": bottom / PX,
                "thickness": (bottom - top) / PX,
                "left": left / PX, "right": right / PX,
            })
            y = end + 1
    return result


EXPRESSION = """
(() => {
    const rows = (%s)("[data-writer-document]");
    const root = document.querySelector("[data-writer-document]");
    const origin = node => {
        const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
        let text;
        while ((text = walker.nextNode())) {
            if (text.textContent.trim()) {
                const range = document.createRange();
                const at = text.textContent.search(/\\S/);
                range.setStart(text, at);
                range.setEnd(text, at + 1);
                const rect = range.getClientRects()[0];
                return {x: rect.left, text: text.textContent.trim()};
            }
        }
        return null;
    };
    const box = element => {
        const rect = element.getBoundingClientRect();
        return {
            top: rect.top + scrollY, bottom: rect.bottom + scrollY,
            left: rect.left, right: rect.right
        };
    };
    const tables = Array.from(root.querySelectorAll("table")).map(table => {
        const rows = Array.from(table.rows).map(row =>
            Array.from(row.cells).map(cell => {
                const style = getComputedStyle(cell);
                const start = origin(cell);
                return Object.assign(box(cell), {
                    tag: cell.tagName.toLowerCase(),
                    text: start ? cell.textContent.trim()
                        .replace(/\\s+/g, " ") : "",
                    text_x: start ? start.x : null,
                    border_top: parseFloat(style.borderTopWidth),
                    border_bottom: parseFloat(style.borderBottomWidth),
                    padding_left: parseFloat(style.paddingLeft),
                    weight: style.fontWeight
                });
            }));
        return Object.assign(box(table), {rows});
    });
    const starts = Array.from(root.querySelectorAll("p"))
        .map(origin).filter(start => start).map(start => start.x);
    return {rows, starts, tables};
})()
"""


def html_tables(html, folder):
    measure = (XFMT / "lines.js").read_text().strip().rstrip(";")
    script = pathlib.Path(folder) / "probe.js"
    script.write_text(EXPRESSION % measure)
    output = pathlib.Path(folder) / "probe.json"
    subprocess.run(
        [
            "node", str(XFMT / "cdp-eval.mjs"), str(html), str(output),
            str(script), "--media", "print", "--width", str(WIDTH_PX)
        ],
        check=True, timeout=300,
    )
    found = json.loads(output.read_text())
    x0 = origin(found["starts"])
    for row in found["rows"]:
        row["baseline"] *= PT_PER_CSS_PX
    for table in found["tables"]:
        for side in ("top", "bottom"):
            table[side] *= PT_PER_CSS_PX
        for side in ("left", "right"):
            table[side] = (table[side] - x0) * PT_PER_CSS_PX
        for row in table["rows"]:
            for cell in row:
                for side in ("top", "bottom"):
                    cell[side] *= PT_PER_CSS_PX
                for side in ("left", "right"):
                    cell[side] = (cell[side] - x0) * PT_PER_CSS_PX
                if cell["text_x"] is not None:
                    cell["text_x"] = (cell["text_x"] - x0) * PT_PER_CSS_PX
                for side in ("border_top", "border_bottom", "padding_left"):
                    cell[side] *= PT_PER_CSS_PX
    return found


def read(folder, scratch):
    folder = pathlib.Path(folder)
    name = folder.name
    pdf, html = folder / f"{name}.pdf", folder / f"{name}.html"
    result = {"name": name}
    spans = baselines.spans(pdf)
    lines = baselines.lines(pdf)
    # The leftmost text start on page 1: the PDF's x origin.
    x0 = origin([line[2] for line in lines if line[0] == 1])
    result["pdf_x0"] = x0
    result["pdf_lines"] = [[n, y, x - x0, text] for n, y, x, _, _, text
                           in lines]
    result["pdf_spans"] = [
        [n, y, left - x0, right - x0, text]
        for n, y, left, right, _, _, text in spans
    ]
    rules = pdf_rules(pdf, scratch)
    for rule in rules:
        rule["left"] -= x0
        rule["right"] -= x0
    result["pdf_rules"] = rules
    found = html_tables(html, scratch)
    result["html_rows"] = [
        [row["baseline"], row["text"]] for row in found["rows"]
    ]
    result["html_tables"] = found["tables"]
    printed = folder / "print.pdf"
    if printed.exists():
        result["print_lines"] = [
            [n, y, x, text] for n, y, x, _, _, text in baselines.lines(printed)
        ]
        # The list markers on their own: a marker beside a table sits on
        # a baseline of its own (C40).
        result["print_markers"] = [
            [n, y, left, right, text]
            for n, y, left, right, _, _, text in baselines.spans(printed)
            if text in ("•", "◦", "‣")
        ]
    if (folder / f"{name}.html").read_text().count('class="callout') \
            or "callout" in (folder / f"{name}.html").read_text():
        bars = t113_ends.read(folder, scratch)
        result["pdf_bars"] = bars.get("pdf_bars", [])
        result["html_bars"] = bars.get("html_bars", [])
    return result


def main():
    folder, target = sys.argv[1:3]
    with tempfile.TemporaryDirectory(prefix="t114-ends-") as scratch:
        result = read(folder, scratch)
    pathlib.Path(target).write_text(
        json.dumps(result, indent=1, ensure_ascii=False) + "\n"
    )
    for rule in result["pdf_rules"]:
        print("pdf rule", json.dumps({
            key: round(value, 3) for key, value in rule.items()
        }))
    for table in result["html_tables"]:
        print(
            "html table {:.2f}..{:.2f}".format(table["left"], table["right"]),
            [
                [round(cell["text_x"] or -1, 2) for cell in row]
                for row in table["rows"][:1]
            ],
        )


if __name__ == "__main__":
    main()
