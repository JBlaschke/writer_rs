"""Read baselines, text starts, list markers and left borders out of the
window captures wordx.py takes (T112).

Every line of the probes starts its text with a flat-footed capital (E, F
or H) whose left stem runs from the cap height to the baseline. For each
paragraph that wordx.py's word.json lists, in order, the script looks for
that stem near the text start the DOCX gives (`--expect`), within a few
points of the line top Word reports, and measures, to a fraction of a
pixel (half-strength crossings, as wordcap.py):

- the baseline (the stem's lower end) and the cap top;
- the stem's left edge; less the stem's distance from the glyph's origin
  (glyphbox.swift's `mid`: the stem, not the serif's tip, which is the
  lsb, 1.02 pt further left at 11 pt) it is the text start;
- both edges of the ink left of the text (the list marker or task box),
  and with the marker glyph's right side bearing its advance edge, where
  Word's right-aligned number box ends;
- the columns inked on every row of the line left of the text: a
  paragraph border, its two edges;
- for a paragraph whose DOCX gives it a right border (direct or from its
  style), the columns inked on every row from 3 pt before to 25 pt past
  the right edge of its text area (the page's width less both margins
  and its right indent): the right border's inner and outer edges
  (`right_border`, T112 round 2). Its text must end before that box.

Strength is a pixel's distance from the paper's grey, so a dark page with
light text (R12's captures) and a light page read alike. x is in pt from
the left margin, y in pt from the page's top edge. x is read from the
page's left edge (its 1 px outline), then corrected so that the first
paragraph's text (at the margin) starts at 0; the correction (printed as
the x offset) is under a pixel when the stem offsets are right.

Captures n > 0 are placed by the expected scroll (`step` small scrolls of
12 pt each) and refined by the lines they share with the ones before; the
JSON keeps each capture's page top (`capture_tops_px`).

usage: wordink.py <out dir> <in.docx> [--json read.json]"""
import json
import pathlib
import re
import subprocess
import sys
import zipfile

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import wordcap  # noqa: E402

ROOT = TOOLS.parents[3]
FONT = ROOT / "vendor" / "typst-assets" / "files" / "fonts"
# The left stem's edge of the first glyph (glyphbox.swift's `mid`) and the
# right side bearing of the marker, in em (LibertinusSerif-Regular.otf and
# -Bold.otf).
STEM = {"E": 0.105, "F": 0.105, "H": 0.106}
STEM_BOLD = {"E": 0.102, "F": 0.102, "H": 0.114}
RSB = {"•": 0.061, "◦": 0.049, "‣": 0.038, ".": 0.057}
SIZE = 11.0
CLICK = 12.0


class Image:
    def __init__(self, path):
        self.width, self.height, self.raw = wordcap.load(str(path))

    def __call__(self, x, y):
        return self.raw[y * self.width + x]


def crossing(values, level):
    """Index (fractional) where `values` first rises through `level`."""
    for index in range(1, len(values)):
        before, after = values[index - 1], values[index]
        if before < level <= after:
            return index - 1 + (level - before) / (after - before)
    return None


def frame(image, scale):
    """Canvas grey, paper grey, the page's left edge column, the page's top
    edge row (or None) and the rows of the document view."""
    middle = image.height // 2
    background = image(5, middle)
    left = next(
        x for x in range(5, image.width)
        if abs(image(x, middle) - background) > 12
    )
    paper = image(left + 40, middle)
    # The view sits between the ribbon and the status bar (wordcap.py's
    # bounds; the ribbon's grey equals the canvas's).
    view = (150 * scale, image.height - 50 * scale)
    top = None
    probe = left + 12
    for y in range(view[0], view[1]):
        value = image(probe, y)
        if abs(value - background) <= 4:
            continue
        if abs(value - paper) > 20:
            top = y
        break
    return background, paper, left, top, view


def stem(image, paper, x0, x1, y0, y1):
    """The first tall vertical stem in the box: its left edge (x, px,
    fractional), cap top and baseline (y, px, fractional) and width."""
    x0, x1 = max(0, int(x0)), min(image.width - 2, int(x1))
    y0, y1 = max(0, int(y0)), min(image.height - 2, int(y1))
    strength = [
        [abs(image(x, y) - paper) for x in range(x0, x1)]
        for y in range(y0, y1)
    ]
    peak = max(max(row) for row in strength)
    if peak < 40:
        return None
    half = peak / 2
    counts = [
        sum(1 for row in strength if row[i] > half) for i in range(x1 - x0)
    ]
    tall = max(counts)
    if tall < 15:
        return None
    first = next(i for i, count in enumerate(counts) if count >= 0.7 * tall)
    last = first
    while last + 1 < len(counts) and counts[last + 1] >= 0.7 * tall:
        last += 1
    band = range(first + 1, last) if last - first >= 2 else [first, last]
    profile = [sum(row[i] for i in band) / len(band) for row in strength]
    high = max(profile)
    rise = crossing(profile, high / 2)
    fall = crossing(profile[::-1], high / 2)
    cap = y0 + rise + 0.5
    base = y0 + (len(profile) - 1 - fall) + 0.5
    # The left edge at the stem's middle row.
    row = round((cap + base) / 2) - y0
    line = strength[row]
    level = line[first + 1] / 2 if last > first + 1 else high / 2
    edge = crossing(line[max(0, first - 4):last + 1], level)
    if edge is None:
        # The middle row never crosses half its stem's strength (a faint
        # or broken stem): the stem's first column.
        edge = first - max(0, first - 4)
    left = x0 + max(0, first - 4) + edge + 0.5
    return {"left": left, "cap": cap, "base": base,
            "width": last - first + 1}


def left_ink(image, paper, x0, x1, y0, y1, mode):
    """Both edges of the ink in the box (mode "max": inked on any row, a
    marker) or of the columns inked on every row (mode "min": a border),
    px, fractional."""
    x0, x1 = max(0, int(x0)), int(x1)
    y0, y1 = int(y0), int(y1)
    if x1 - x0 < 3:
        return None
    columns = []
    for x in range(x0, x1):
        values = [abs(image(x, y) - paper) for y in range(y0, y1)]
        columns.append(max(values) if mode == "max" else min(values))
    peak = max(columns)
    if peak < 40:
        return None
    half = peak / 2
    inked = [i for i, value in enumerate(columns) if value > half]
    first, last = inked[0], inked[0]
    if mode == "max":
        last = inked[-1]
    while last + 1 < len(columns) and columns[last + 1] > half:
        last += 1
    before = columns[first - 1] if first > 0 else 0
    left = first - 1 + (half - before) / (columns[first] - before) + 0.5
    after = columns[last + 1] if last + 1 < len(columns) else 0
    right = last + (columns[last] - half) / (columns[last] - after) + 0.5
    return {"left": x0 + left, "right": x0 + right}


def geometry(docx):
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode()
    margin = re.search(r'<w:pgMar [^>]*w:left="(\d+)"', document)
    top = re.search(r'<w:pgMar [^>]*w:top="(\d+)"', document)
    return int(margin[1]) / 20, int(top[1]) / 20


def read(out, docx, expect):
    info = json.loads((out / "word.json").read_text())
    params = json.loads((out / "params.json").read_text())
    per_pt = params["zoom"] / 100 * params["scale"]
    margin, _ = geometry(docx)
    right_expect = right_edges(docx)
    paragraphs = [
        p for p in info["paragraphs"] if p["page"] == 1 and p["text"]
    ]
    shots = sorted(
        out.glob("c[0-9]*.png"), key=lambda path: int(path.stem[1:])
    )
    images = [Image(path) for path in shots]
    _, paper, page_left, page_top, view = frame(images[0], params["scale"])
    if page_top is None:
        raise SystemExit("the first capture does not show the page's top")
    # Each capture's page top (px row of the page's top edge).
    tops = [page_top]
    found = {}
    for number, image in enumerate(images):
        if number:
            tops.append(tops[-1] - params["step"] * CLICK * per_pt)
        _, _, _, _, view = frame(image, params["scale"])
        shared = []
        for index, paragraph in enumerate(paragraphs):
            x = expect[index]
            y = paragraph["top"]
            box = (
                page_left + (margin + x - 3) * per_pt,
                page_left + (margin + x + 5) * per_pt,
                tops[number] + (y - 4) * per_pt,
                tops[number] + (y + 22) * per_pt,
            )
            if box[2] < view[0] + 2 or box[3] > view[1] - 2:
                continue
            got = stem(images[number], paper, *box)
            if got is None:
                continue
            got["capture"] = number
            if index in found:
                shared.append(
                    got["base"] - found[index]["base_px"]
                    - tops[number] + found[index]["top_px"]
                )
                continue
            found[index] = dict(
                got, base_px=got["base"], top_px=tops[number]
            )
        if shared and number:
            shift = sum(shared) / len(shared)
            tops[number] += shift
            for index, line in found.items():
                if line["capture"] == number:
                    line["top_px"] = tops[number]
    lines = []
    for index, paragraph in enumerate(paragraphs):
        line = found.get(index)
        text = paragraph["text"]
        listed = paragraph["list"] or text[0] in "☐☒"
        entry = {
            "tag": text.replace("\t", " ").split()[-2] if listed
            else text.split()[0],
            "style": paragraph["style"], "list": paragraph["list"],
            "q_top": paragraph["top"], "q_x": paragraph["left"],
        }
        if line is None:
            entry["missing"] = True
            lines.append(entry)
            continue
        image = images[line["capture"]]
        top_px = line["top_px"]
        entry["capture"] = line["capture"]
        entry["baseline"] = (line["base"] - top_px) / per_pt
        entry["cap"] = (line["base"] - line["cap"]) / per_pt
        stem_x = (line["left"] - page_left) / per_pt - margin
        first = text.replace("☐", "").replace("☒", "").strip()[0]
        bold = paragraph["style"] == "DefinitionTerm"
        origin = (STEM_BOLD if bold else STEM).get(first, 0.105) * SIZE
        entry["text_x_raw"] = stem_x - origin
        y0 = line["cap"] - 0.25 * (line["base"] - line["cap"])
        y1 = line["base"] + 0.25 * (line["base"] - line["cap"])
        x0 = page_left + (margin - 20) * per_pt
        x1 = line["left"] - 1.2 * per_pt
        marker = left_ink(image, paper, x0, x1, y0, y1, "max")
        if marker:
            entry["ink_raw"] = [
                (marker["left"] - page_left) / per_pt - margin,
                (marker["right"] - page_left) / per_pt - margin,
            ]
            entry["ink_right_raw"] = entry["ink_raw"][1]
            glyph = paragraph["list"][-1:] if paragraph["list"] else ""
            if glyph in RSB:
                entry["marker_glyph"] = glyph
                entry["marker_rsb"] = RSB[glyph] * SIZE
        border = left_ink(
            image, paper, x0, x1, line["cap"], line["base"], "min"
        )
        if border:
            entry["border_raw"] = [
                (border["left"] - page_left) / per_pt - margin,
                (border["right"] - page_left) / per_pt - margin,
            ]
        edge = right_expect[index] if index < len(right_expect) else None
        if edge is not None:
            right = left_ink(
                image, paper,
                page_left + (margin + edge - 3) * per_pt,
                page_left + (margin + edge + 25) * per_pt,
                line["cap"], line["base"], "min",
            )
            if right:
                entry["right_border_raw"] = [
                    (right["left"] - page_left) / per_pt - margin,
                    (right["right"] - page_left) / per_pt - margin,
                ]
        lines.append(entry)
    # The first paragraph's text is at the margin: its reading is the
    # offset of the capture's page edge.
    offset = lines[0]["text_x_raw"]
    for entry in lines:
        if "text_x_raw" not in entry:
            continue
        entry["text_x"] = entry["text_x_raw"] - offset
        if "ink_right_raw" in entry:
            entry["marker_ink"] = [x - offset for x in entry["ink_raw"]]
            entry["marker_ink_right"] = entry["ink_right_raw"] - offset
            if "marker_rsb" in entry:
                entry["marker_right"] = (
                    entry["marker_ink_right"] + entry["marker_rsb"]
                )
        if "border_raw" in entry:
            entry["border"] = [x - offset for x in entry["border_raw"]]
        if "right_border_raw" in entry:
            entry["right_border"] = [
                x - offset for x in entry["right_border_raw"]
            ]
    return {"per_pt": per_pt, "page_left_px": page_left,
            "page_top_px": page_top, "capture_tops_px": tops,
            "x_offset": offset, "lines": lines}


def expected_x(docx):
    """The text start of each paragraph (pt from the margin) that the
    DOCX's own indents give: direct w:ind, else the numbering level's, else
    the style's (a task item's text after its tab at w:left)."""
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode()
        styles = archive.read("word/styles.xml").decode()
        numbering = archive.read("word/numbering.xml").decode() \
            if "word/numbering.xml" in archive.namelist() else ""
    style_left = {}
    for found in re.finditer(
        r'<w:style [^>]*w:styleId="([^"]+)".*?</w:style>', styles, flags=re.S
    ):
        ind = re.search(r'<w:ind [^>]*w:left="(\d+)"', found[0])
        style_left[found[1]] = int(ind[1]) if ind else None
    levels = {}
    lvl = r'<w:lvl w:ilvl="(\d)".*?</w:lvl>'
    for found in re.finditer(lvl, numbering, flags=re.S):
        ind = re.search(r'w:left="(\d+)"', found[0])
        levels.setdefault(int(found[1]), int(ind[1]))
    body = document.split("<w:body>", 1)[1]
    result = []
    for chunk in re.findall(r"<w:p[ >].*?</w:p>|<w:p/>", body, flags=re.S):
        if "<w:t" not in chunk:
            continue
        ind = re.search(
            r'<w:pPr>.*?<w:ind [^>]*w:left="(\d+)"', chunk, flags=re.S
        )
        level = re.search(r'<w:ilvl w:val="(\d)"', chunk)
        style = re.search(r'<w:pStyle w:val="([^"]+)"', chunk)
        if ind:
            left = int(ind[1])
        elif level:
            left = levels[int(level[1])]
        else:
            left = style_left.get(style[1] if style else "", None) or 0
        result.append(left / 20)
    return result


def right_edges(docx):
    """The right edge of the text area (pt from the left margin) of each
    paragraph with text whose direct `w:pBdr` or style has a right border,
    else None: the page's width less both margins and the right indent
    (direct w:ind, else the style's)."""
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode()
        styles = archive.read("word/styles.xml").decode()
    width = int(re.search(r'<w:pgSz [^>]*w:w="(\d+)"', document)[1])
    left = int(re.search(r'<w:pgMar [^>]*w:left="(\d+)"', document)[1])
    right = int(re.search(r'<w:pgMar [^>]*w:right="(\d+)"', document)[1])
    style_xml = {
        found[1]: found[0] for found in re.finditer(
            r'<w:style [^>]*w:styleId="([^"]+)".*?</w:style>', styles,
            flags=re.S
        )
    }
    bordered = r"<w:pBdr>(?:(?!</w:pBdr>).)*<w:right "
    body = document.split("<w:body>", 1)[1]
    result = []
    for chunk in re.findall(r"<w:p[ >].*?</w:p>|<w:p/>", body, flags=re.S):
        if "<w:t" not in chunk:
            continue
        ppr = re.search(r"<w:pPr>.*?</w:pPr>", chunk, flags=re.S)
        ppr = ppr[0] if ppr else ""
        style = re.search(r'<w:pStyle w:val="([^"]+)"', ppr)
        sxml = style_xml.get(style[1], "") if style else ""
        if not (
            re.search(bordered, ppr, flags=re.S)
            or re.search(bordered, sxml, flags=re.S)
        ):
            result.append(None)
            continue
        indent = re.search(r'<w:ind [^>]*w:right="(\d+)"', ppr) \
            or re.search(r'<w:ind [^>]*w:right="(\d+)"', sxml)
        inset = int(indent[1]) if indent else 0
        result.append((width - left - right - inset) / 20)
    return result


def main():
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    options = dict(zip(sys.argv[1:], sys.argv[2:]))
    out, docx = pathlib.Path(args[0]), pathlib.Path(args[1])
    expect = expected_x(docx)
    result = read(out, docx, expect)
    result["expected_x"] = expect
    previous = None
    print(f"x offset (page edge) {result['x_offset']:+.2f} pt")
    for entry in result["lines"]:
        if entry.get("missing"):
            print(f"{entry['tag']:>5}  not found")
            continue
        gap = ""
        if previous is not None:
            gap = f"{entry['baseline'] - previous['baseline']:7.2f}"
        marker = ""
        if "marker_ink_right" in entry:
            marker = "ink {:6.2f}..{:6.2f}".format(*entry["marker_ink"])
            if "marker_right" in entry:
                marker += f" adv {entry['marker_right']:6.2f}"
        border = ""
        if "border" in entry:
            border = "border {:6.2f}..{:6.2f}".format(*entry["border"])
        if "right_border" in entry:
            border += " right {:6.2f}..{:6.2f}".format(
                *entry["right_border"]
            )
        print(
            f"{entry['tag']:>5} {entry['baseline']:8.2f} {gap:>7}  "
            f"x {entry['text_x']:6.2f}  {marker:<32} {border}  "
            f"c{entry['capture']} {entry['style']}"
        )
        previous = entry
    if "--json" in options:
        pathlib.Path(options["--json"]).write_text(
            json.dumps(result, indent=1, ensure_ascii=False)
        )


if __name__ == "__main__":
    main()
