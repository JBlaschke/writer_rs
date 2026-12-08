"""HTML's and the PDF's callout bars and equation boxes, read from the
harness's outputs (scripts/xfmt/run.py --out DIR), for T113's second Word
reading (read2.py).

- The PDF: each page rendered by Ghostscript at 720 dpi (10 px per pt).
  A callout's bar is a run of coloured pixels (saturation over 25) down a
  column at the bar's middle, 1.375 pt right of the margin and of the
  margin + 15.40 pt (a nested callout's); its ends are the half-coverage
  crossings. Each bar holds the text lines (Ghostscript's txtwrite,
  scripts/xfmt/baselines.py) whose baselines fall inside it: its title
  and its last line. An equation's ink is the band of inked rows between
  two text lines, over the text width less the number column.
- HTML (Chrome's layout with print media emulated in a 605 px viewport,
  run.py's "screen" column, R13 §0.2): one headless Chrome
  over the DevTools protocol (cdp-eval.mjs) returns lines.js's rows and
  the border boxes of `.callout` (the bar is its background, the box's
  full height), `.equation` and `math`, in px from the document's top;
  0.75 pt per px.

Lengths are in pt; a PDF's y from its page's top, HTML's from the
document's top (only distances to baselines compare across formats).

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
import baselines  # noqa: E402

DPI = 720
PX = DPI / 72
PT_PER_CSS_PX = 0.75
WIDTH_PX = 605
MARGIN = 1417 / 20
TEXT_WIDTH = (11906 - 2 * 1417) / 20
# The bar's middle: 0.25em of 11 pt wide, at the margin and at a nested
# callout's text, 15.40 pt in (C21).
BAR_COLUMNS = (1.375, 15.40 + 1.375)
# The number column of a numbered equation's table (907 of 9072 twips).
NUMBER_X = (907 + 7258) / 20


def render(pdf, folder):
    """One PNG per page at DPI; their paths."""
    subprocess.run(
        [
            "gs", "-q", "-dNOPAUSE", "-dBATCH", "-dSAFER", "-sDEVICE=png16m",
            f"-r{DPI}", "-dTextAlphaBits=4", "-dGraphicsAlphaBits=4",
            f"-sOutputFile={folder}/page-%d.png", str(pdf)
        ],
        check=True, timeout=600,
    )
    return sorted(
        pathlib.Path(folder).glob("page-*.png"),
        key=lambda path: int(path.stem.split("-")[1])
    )


class Page:
    def __init__(self, path):
        size = subprocess.run(
            ["magick", "identify", "-format", "%w %h", str(path)],
            capture_output=True, text=True, check=True,
        ).stdout.split()
        self.width, self.height = int(size[0]), int(size[1])
        self.path = path
        self.columns = {}

    def strip(self, x0, x1, y0=0, y1=None):
        """RGB rows y0..y1 of columns x0..x1 (px): a list per row of
        (r, g, b)."""
        y1 = self.height - 1 if y1 is None else y1
        key = (x0, x1, y0, y1)
        if key not in self.columns:
            width, height = x1 - x0 + 1, y1 - y0 + 1
            raw = subprocess.run(
                [
                    "magick", str(self.path), "-crop",
                    f"{width}x{height}+{x0}+{y0}", "+repage",
                    "-depth", "8", "rgb:-"
                ],
                capture_output=True, check=True,
            ).stdout
            rows = []
            for y in range(height):
                at = 3 * width * y
                rows.append([
                    tuple(raw[at + 3 * x:at + 3 * x + 3])
                    for x in range(width)
                ])
            self.columns[key] = rows
        return self.columns[key]


def crossings(values, level):
    """Every (rise, fall) of `values` through `level`, in pixel edges."""
    runs = []
    start = None
    for index in range(1, len(values)):
        before, after = values[index - 1], values[index]
        if before < level <= after:
            start = index - 1 + (level - before) / (after - before) + 0.5
        elif before >= level > after and start is not None:
            end = index - 1 + (before - level) / (before - after) + 0.5
            runs.append((start, end))
            start = None
    return runs


def runs(values, floor):
    """Each run of `values` above `floor`, its ends at half its own peak
    (pixel edges): bars of different colours in one column."""
    result = []
    index = 0
    while index < len(values):
        if values[index] <= floor:
            index += 1
            continue
        end = index
        while end + 1 < len(values) and values[end + 1] > floor:
            end += 1
        lo, hi = max(0, index - 3), min(len(values), end + 4)
        part = values[lo:hi]
        found = crossings(part, max(part) / 2)
        if found:
            result.append((lo + found[0][0], lo + found[-1][1]))
        index = end + 1
    return result


def pdf_bars(pdf, folder):
    """Every callout bar of every page: its x column, top, bottom and the
    lines inside it."""
    lines = baselines.lines(pdf)
    result = []
    for number, path in enumerate(render(pdf, folder), start=1):
        page = Page(path)
        for column in BAR_COLUMNS:
            x = round((MARGIN + column) * PX)
            rows = page.strip(x - 2, x + 2)
            # A pixel's colour: how far its saturation goes towards the
            # bar's (0 paper, text or rule; 1 the bar).
            sat = [
                sum(max(rgb) - min(rgb) for rgb in row) / len(row)
                for row in rows
            ]
            for top, bottom in runs(sat, 12):
                top_pt, bottom_pt = top / PX, bottom / PX
                if bottom_pt - top_pt < 5:
                    continue
                inside = [
                    line for line in lines
                    if line[0] == number and top_pt < line[1] < bottom_pt
                    and line[2] > MARGIN + column
                ]
                result.append({
                    "page": number, "x": column, "top": top_pt,
                    "bottom": bottom_pt,
                    "first": inside[0][5] if inside else None,
                    "first_baseline": inside[0][1] if inside else None,
                    "last": inside[-1][5] if inside else None,
                    "last_baseline": inside[-1][1] if inside else None,
                })
    return result


def pdf_equations(pdf, folder):
    """The ink of each equation (a line set in the math font) on page 1:
    its band of inked rows between the text lines around it, over the
    text width less the number column, and the number's ink."""
    lines = baselines.lines(pdf)
    path = render(pdf, folder)[0]
    page = Page(path)
    text = [line for line in lines if "Libertinus" in line[4]]
    result = []
    done = set()
    for line in lines:
        if "NewCM" not in line[4] or line[0] != 1:
            continue
        above = max(
            (t[1] for t in text if t[1] < line[1] - 6), default=0
        )
        below = min(
            (t[1] for t in text if t[1] > line[1] + 6), default=line[1] + 60
        )
        key = (above, below)
        if key in done:
            continue
        done.add(key)
        y0 = round((above + 3.5) * PX)
        y1 = round((below - 9) * PX)
        x0 = round((MARGIN - 2) * PX)
        x1 = round((MARGIN + NUMBER_X - 2) * PX)
        rows = page.strip(x0, x1, y0, y1)
        ink = [
            max(255 - min(rgb) for rgb in row) for row in rows
        ]
        runs = crossings(ink, max(ink) / 2) if max(ink) > 40 else []
        entry = {
            "text": line[5], "baseline": line[1], "above": above,
            "below": below,
        }
        if runs:
            entry["ink_top"] = (y0 + runs[0][0]) / PX
            entry["ink_bottom"] = (y0 + runs[-1][1]) / PX
        # The equation's own baselines (Typst sets limits and fractions as
        # lines of their own): the one with its first letters.
        own = [
            other for other in lines
            if other[0] == 1 and "NewCM" in other[4]
            and above < other[1] < below
        ]
        entry["math_lines"] = [[other[1], other[5]] for other in own]
        result.append(entry)
    return result


EXPRESSION = """
(() => {
    const rows = (%s)("[data-writer-document]");
    const box = element => {
        const rect = element.getBoundingClientRect();
        return {
            top: rect.top + scrollY, bottom: rect.bottom + scrollY,
            left: rect.left, right: rect.right,
            className: element.className?.baseVal ?? element.className,
            tag: element.tagName.toLowerCase(),
            display: element.getAttribute("display"),
            text: element.textContent.trim().replace(/\\s+/g, " ")
        };
    };
    const all = selector => Array.from(document.querySelectorAll(selector))
        .map(box);
    return {
        rows, callouts: all(".callout"), equations: all(".equation"),
        maths: all("math")
    };
})()
"""


def html_probe(html, folder):
    """lines.js's rows and the boxes of callouts, equations and math, in
    pt from the document's top."""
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
    for row in found["rows"]:
        row["baseline"] *= PT_PER_CSS_PX
    for part in ("callouts", "equations", "maths"):
        for item in found[part]:
            for side in ("top", "bottom", "left", "right"):
                item[side] *= PT_PER_CSS_PX
    return found


def html_bars(found):
    """Each callout's box (its bar) with the first and last lines inside
    it."""
    result = []
    for item in found["callouts"]:
        inside = [
            row for row in found["rows"]
            if item["top"] < row["baseline"] < item["bottom"]
        ]
        result.append({
            "top": item["top"], "bottom": item["bottom"],
            "x": item["left"],
            "first": inside[0]["text"] if inside else None,
            "first_baseline": inside[0]["baseline"] if inside else None,
            "last": inside[-1]["text"] if inside else None,
            "last_baseline": inside[-1]["baseline"] if inside else None,
        })
    return result


def read(folder, scratch):
    """Everything of one harness document: `folder` holds <name>.pdf and
    <name>.html."""
    folder = pathlib.Path(folder)
    name = folder.name
    pdf, html = folder / f"{name}.pdf", folder / f"{name}.html"
    result = {"name": name}
    found = html_probe(html, scratch)
    result["html_rows"] = [
        [row["baseline"], row["text"]] for row in found["rows"]
    ]
    result["pdf_lines"] = [
        [line[0], line[1], line[5]] for line in baselines.lines(pdf)
    ]
    if found["callouts"]:
        result["pdf_bars"] = pdf_bars(pdf, scratch)
        result["html_bars"] = html_bars(found)
    if found["maths"]:
        result["pdf_equations"] = pdf_equations(pdf, scratch)
        result["html_equations"] = found["equations"]
        result["html_maths"] = found["maths"]
    return result


def main():
    folder, target = sys.argv[1:3]
    with tempfile.TemporaryDirectory(prefix="t113-ends-") as scratch:
        result = read(folder, scratch)
    pathlib.Path(target).write_text(
        json.dumps(result, indent=1, ensure_ascii=False) + "\n"
    )
    for part in ("pdf_bars", "html_bars", "pdf_equations", "html_maths"):
        for row in result.get(part, []):
            print(part, json.dumps(row, ensure_ascii=False)[:300])


if __name__ == "__main__":
    main()
