"""Read T114's tables out of wordx.py's captures and write each reading
next to its prediction (readings.json).

The baselines are t113/read.py's (its `read_lines`: the left stem of the
first flat-footed capital of each paragraph Word lists, at 0.1 pt per
pixel), with each table cell paired to its row in scripts/xfmt/word.py's
model: a row is one model line, its cells' texts joined, and its first
cell with text stands for it in the gaps. A cell beyond the c captures'
right edge (the probe's second column at 394 pt) is read in the r
captures, scrolled fully right at the same height and placed by the
page's right outline at 595.3 pt (t113's `Extras.row`). A cell's line
after a manual break (case-r's RD1) is read as a line of its own at the
model's pitch below the first.

Per table, from the model's rows (`word.table_rows`: each row's top is
its first line's baseline less that line's place in the row):
- each rule's top, bottom and thickness, read in a 5 px column 150 pt
  into the table (its ink against the paper, Word's dark page drawing
  the rules light), at half its peak; predicted as the model counts
  them: the rule above a row ends at the row's top and is its `edge`
  wide, the bottom rule starts at the last row's bottom;
- each rule's left end in the c captures and right end in the r
  captures (a 3 px row at the rule's middle, half its peak), predicted
  at `w:tblInd` and `w:tblInd` + `w:tblW` (Word's tables in
  compatibility mode 15 start at the indent), beside HTML's table edges
  and the PDF's rule ends (t114/ends.py; the PDF's overhang by half the
  thickness, exception 26);
- each cell's text start (the read stem less its `mid` and the advances
  before it, in the cell's face: the head row bold), predicted at
  `w:tblInd` + the cell margin (`w:tblCellMar` left, 7.15 pt) plus the
  grid's columns before it for a table of fixed width; an autofit
  table's later columns (D30) against HTML's and the PDF's (HTML's only
  where its table is Word's width: the harness lays HTML out at
  453.75 pt, p10's text is 481.9 wide). Also each cell's first glyph's
  ink (`ink_start`), which stands for the stem where the stem follows
  bold text: Word draws the embedded family's bold synthesised from its
  Regular (the embedded Bold unused), whose advances the model does not
  know;
- the PDF's rules beside Word's, matched at the model's places less the
  model's lead over the PDF at the table's first row (26.4 pt below a
  C40 marker paragraph).

Also: each list marker's ink (the bullet's box at half its peak; its
baseline is the ink's bottom plus the glyph's bottom bearing) against
the item's model line, for a table that starts an item (C40) the empty
marker paragraph Word writes above it; the first row on a page after a
forced break (the cells' space before kept or dropped); the body's last
paragraph after a table that ends it; callout bars beside and around
tables (t113's `Extras.callouts`, its `*_space` rule, exception 23)
against the PDF's and HTML's bars, each end counted from a line all
three show.

x is in pt from the left margin (the first body paragraph's text start
is read at its DOCX x), y in pt from the page's top edge. A flag is a
difference over 0.5 pt in x or 0.3 pt in y.

usage: read.py <readings.json> [--date D] <name>[@page] <read dir>
       <in.docx> <ends.json> ..."""
import datetime
import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(HERE.parent / "tools"))
sys.path.insert(0, str(ROOT / "scripts" / "xfmt"))
import metrics  # noqa: E402
import word  # noqa: E402
import wordink  # noqa: E402

SPEC = importlib.util.spec_from_file_location(
    "t113_read", HERE.parent / "t113" / "read.py"
)
t113 = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(t113)
# p10 sets some text in Source Sans 3 Bold Italic (installed, not embedded).
t113.FACES.setdefault(
    ("source sans 3", True, True),
    t113.USER_FONTS / "SourceSans3-BoldItalic.ttf",
)

W = word.W
TWIP = 1 / 20
key = t113.key
X_FLAG = t113.X_FLAG
Y_FLAG = t113.Y_FLAG
PAGE_WIDTH = t113.PAGE_WIDTH
# How far into a table the rules' y is read (pt from its indent): clear of
# the first column's short texts, left of the second column.
RULE_COLUMN = 150.0
# The rows read around a rule (pt above and below its predicted band).
RULE_REACH = 3.0
MARKERS = ("•", "◦", "‣")


def squash(text):
    return "".join(text.split())


def glyph_box(face, char):
    """advance, lsb, rsb, bottom and top (em) of `char` in `face`."""
    answer = subprocess.run(
        ["swift", str(t113.GLYPHBOX), str(t113.FACES[face]), char],
        capture_output=True, text=True, check=True, timeout=600
    ).stdout
    found = re.search(
        r"advance ([-\d.]+) lsb ([-\d.]+) rsb ([-\d.]+) bottom ([-\d.]+) "
        r"top ([-\d.]+)", answer
    )
    names = ("advance", "lsb", "rsb", "bottom", "top")
    return {name: float(found[n + 1]) for n, name in enumerate(names)}


# -- the DOCX's tables ------------------------------------------------------

def attr(element, name):
    return word.attr(element, name)


def cell_margin(styles_xml, sid):
    """The left cell margin (pt) of table style `sid` or its bases."""
    root = ET.fromstring(styles_xml)
    by_id = {attr(style, "styleId"): style for style in root.iter(W + "style")}
    while sid in by_id:
        style = by_id[sid]
        found = style.find(f"{W}tblPr/{W}tblCellMar/{W}left")
        if found is not None:
            return int(attr(found, "w")) * TWIP
        sid = attr(style.find(W + "basedOn"), "val")
    return 0.0


def tables_of(docx, fonts):
    """Each body-level table: its indent, width, grid, cell margin, whether
    its first row is a head row, its model rows (`word.table_rows`) and the
    rule below it; and, for each paragraph with text in document order,
    where it sits: (table, row, column) or None, and whether a table
    precedes it in the body."""
    with zipfile.ZipFile(docx) as archive:
        names = archive.namelist()
        document = ET.fromstring(archive.read("word/document.xml"))
        styles_xml = archive.read("word/styles.xml")
        numbering_xml = None
        if "word/numbering.xml" in names:
            numbering_xml = archive.read("word/numbering.xml")
    styles = word.Styles(styles_xml)
    numbering = word.Numbering(numbering_xml)
    text_width = word.section(document)["text_width"]
    body = document.find(W + "body")
    tables = []
    places = []
    previous = None
    for block in word.blocks(body):
        if block.tag == W + "p":
            text = "".join(t.text or "" for t in block.iter(W + "t"))
            if text.strip():
                places.append({
                    "cell": None, "after_table": previous == W + "tbl"
                })
        elif block.tag == W + "tbl":
            properties = block.find(W + "tblPr")
            sid = attr(properties.find(W + "tblStyle"), "val") \
                or styles.default_table
            indent = properties.find(W + "tblInd")
            width = properties.find(W + "tblW")
            if attr(width, "type") == "pct":
                wide = int(attr(width, "w")) / 5000 * text_width
            else:
                wide = int(attr(width, "w")) * TWIP
            grid = [
                int(attr(column, "w")) * TWIP
                for column in block.iter(W + "gridCol")
            ]
            look = word.look(properties)
            layout = word.table_rows(block, styles, numbering, fonts)
            table = {
                "index": len(tables),
                "indent": int(attr(indent, "w")) * TWIP
                if indent is not None else 0.0,
                "width": wide, "fixed": attr(width, "type") == "dxa",
                "grid": grid, "margin": cell_margin(styles_xml, sid),
                "head": look["firstRow"],
                "rows": layout[0] if layout else None,
                "rule": layout[1] if layout else None,
            }
            tables.append(table)
            for r, row in enumerate(block.findall(W + "tr")):
                for c, cell in enumerate(row.findall(W + "tc")):
                    for paragraph in cell.iter(W + "p"):
                        text = "".join(
                            t.text or "" for t in paragraph.iter(W + "t")
                        )
                        if text.strip():
                            places.append({
                                "cell": (table["index"], r, c),
                                "after_table": False,
                            })
        previous = block.tag
    return tables, places, text_width


def docx_paragraphs(docx, tables, places):
    """t113's paragraphs with each one's table cell, the head row's
    cells in bold (the Table style's `firstRow`), and no space after
    above a paragraph that follows a table (a table holds no space)."""
    result = t113.paragraphs(docx)
    if len(result) != len(places):
        raise SystemExit(
            f"{docx}: {len(result)} paragraphs with text, "
            f"{len(places)} places"
        )
    for paragraph, place in zip(result, places):
        paragraph["cell"] = place["cell"]
        if place["after_table"]:
            paragraph["prev_after"] = 0.0
        if place["cell"] is None:
            continue
        table = tables[place["cell"][0]]
        if table["head"] and place["cell"][1] == 0:
            for char in paragraph["chars"]:
                face = char["face"]
                char["face"] = (face[0], True, face[2])
    return result


# -- pairing ----------------------------------------------------------------

def split_chars(dpar, pieces):
    """The DOCX paragraph cut at Word's manual line breaks: one copy per
    piece of Word's text, each with its characters."""
    if len(pieces) == 1:
        return [dpar]
    result = []
    chars = list(dpar["chars"])
    for piece in pieces:
        want = len(squash(piece))
        taken = []
        while chars and len(squash("".join(c["char"] for c in taken))) < want:
            taken.append(chars.pop(0))
        while chars and not chars[0]["char"].strip():
            chars.pop(0)
        text = "".join(char["char"] for char in taken)
        result.append(dict(dpar, text=text, key=key(text), chars=taken))
    return result


def contains(line_text, text):
    return f" {key(line_text)} ".find(f" {key(text)} ") >= 0


def pair(reader, docx_pars, model_lines):
    """(wpar, dpar, line) per piece of each Word paragraph with text, and
    each one's role: "body", "row" (the first cell with text on a model
    line: it stands for the row), "cell" (another cell on that line)."""
    words = [
        p for p in reader.info["paragraphs"]
        if p["page"] == reader.page and p["text"].strip()
    ]
    pairs = []
    roles = []
    claimed = set()
    at_docx = 0
    at_model = 0
    for wpar in words:
        wsq = squash(wpar["text"])
        found = next(
            (
                (n, p) for n, p in enumerate(docx_pars)
                if n >= at_docx and squash(p["text"]) == wsq
            ), None
        )
        if found is None:
            continue
        at_docx = found[0] + 1
        dpar = found[1]
        pieces = [
            piece for piece in re.split(r"[\x0b\r]", wpar["text"])
            if piece.strip()
        ]
        first_y = None
        for part, piece in zip(split_chars(dpar, pieces), pieces):
            line = None
            index = None
            if part["cell"] is None:
                for n in range(at_model, len(model_lines)):
                    if key(model_lines[n]["text"]) == key(piece):
                        index = n
                        break
            else:
                for n in range(max(0, at_model - 1), len(model_lines)):
                    if contains(model_lines[n]["text"], piece):
                        index = n
                        break
            if index is not None:
                line = model_lines[index]
                at_model = index + 1
            here = dict(wpar, text=piece)
            if first_y is None:
                first_y = line["y"] if line else None
            elif line is not None and first_y is not None:
                # A later line of the same paragraph: Word's top for it
                # is the first's moved by the model's pitch.
                here["top"] = wpar["top"] + line["y"] - first_y
            if part["cell"] is None:
                role = "body"
            elif index is not None and index not in claimed:
                role = "row"
            else:
                role = "cell"
            if index is not None:
                claimed.add(index)
            pairs.append((here, part, line))
            roles.append(role)
    return pairs, roles


# -- reading ----------------------------------------------------------------

class Reader(t113.Reader):
    """t113's Reader. Where the first c capture does not show the page's
    left edge (p10: Word opened it scrolled across to the centred title,
    and the later captures at the left edge), the frame (canvas, paper,
    left edge) is read from the first capture that shows the edge, the
    page's top from the first capture's left column, and the first
    capture is shifted right by the columns that bring a line both show
    onto the later capture (`shift`), so one x frame serves both."""

    def __init__(self, out, docx, page=1):
        try:
            super().__init__(out, docx, page)
            self.shift = 0
            return
        except StopIteration:
            pass
        if page != 1:
            raise SystemExit(f"{out}: no left edge to place page {page} by")
        self.out = out
        self.docx = docx
        self.page = page
        self.info = json.loads((out / "word.json").read_text())
        self.params = json.loads((out / "params.json").read_text())
        self.per_pt = self.params["zoom"] / 100 * self.params["scale"]
        self.step_px = self.params["step"] * t113.CLICK * self.per_pt
        self.margin, _ = wordink.geometry(docx)
        self.shots = t113.captures(out, "c")
        self.rights = t113.captures(out, "r")
        self.background, self.paper, outline, _, self.view = wordink.frame(
            self.shots[1].grey, self.params["scale"]
        )
        self.left = outline + 1
        first = self.shots[0].grey
        top = next(
            y for y in range(self.view[0], self.view[1])
            if abs(first(5, y) - self.background) > 4
        )
        if abs(first(5, top) - self.paper) <= 20:
            top -= 1
        self.anchor = 0
        self.tops = [
            top + 1 - number * self.step_px
            for number in range(len(self.shots))
        ]
        self.shift = self.measure_shift()
        shifted = self.shots[0]
        shifted.grey = shifted_image(shifted.grey, self.shift, self.paper)
        shifted._red = shifted_image(shifted.red, self.shift, self.paper)
        self.paper_red = self.shots[1].red(self.left + 40, first.height // 2)

    def measure_shift(self):
        """Columns from the first capture to the second: the leftmost ink
        of the first text line in their overlap, in each."""
        first, second = self.shots[0].grey, self.shots[1].grey
        step = round(self.step_px)
        rows = [
            y for y in range(self.view[0] + step + 10, self.view[1] - 10)
            if leftmost(first, self.paper, 0, y) is not None
        ]
        line = [rows[0]]
        while line[-1] + 1 in rows:
            line.append(line[-1] + 1)
        start = self.left + 3

        def edge(image, x0, ys):
            found = [leftmost(image, self.paper, x0, y) for y in ys]
            return min(x for x in found if x is not None)

        here = edge(first, 0, line)
        best = None
        for dy in range(-40, 41):
            ys = [y - step + dy for y in line]
            if any(leftmost(second, self.paper, start, y) is None for y in ys):
                continue
            there = edge(second, start, ys)
            score = sum(
                abs(first(here + i, y) - second(there + i, y - step + dy))
                for y in line for i in range(40)
            )
            if best is None or score < best[0]:
                best = (score, there - here)
        return best[1]


def leftmost(image, paper, x0, y):
    """The first column from x0 on row y inked well off the paper."""
    for x in range(x0, image.width):
        if abs(image(x, y) - paper) > 60:
            return x
    return None


def shifted_image(image, columns, fill):
    """`image` moved right by `columns` (paper grey to its left)."""
    moved = wordink.Image.__new__(wordink.Image)
    moved.width, moved.height = image.width + columns, image.height
    pad = bytes([fill]) * columns
    moved.raw = b"".join(
        pad + bytes(image.raw[y * image.width:(y + 1) * image.width])
        for y in range(image.height)
    )
    return moved


class Right:
    """Positions in the r captures, placed by the page's right outline."""

    def __init__(self, reader):
        self.reader = reader
        self.edges = {}

    def edge(self, number):
        if number not in self.edges:
            self.edges[number] = t113.outline_right(
                self.reader.rights[number].grey
            )
        return self.edges[number]

    def px_x(self, number, x):
        reader = self.reader
        return self.edge(number) - (
            PAGE_WIDTH - reader.margin - x
        ) * reader.per_pt

    def x_of(self, number, px):
        reader = self.reader
        return PAGE_WIDTH - reader.margin - (
            self.edge(number) - px
        ) / reader.per_pt

    def low(self, number):
        """The least x (pt from the margin) the r capture shows."""
        return self.x_of(number, 60)


def as_text(pair, margin):
    """A cell's pair as t113's `read_lines` reads a paragraph of the
    body: its text at Word's `left` for it. t113 searches a cell's stem
    3 pt left and 5 pt right of its place, which in case-q's "QD1 EFH"
    takes the Q's bowl and tail for the D's stem; a paragraph's stem
    after other characters is searched 1.6 pt left and 1.8 pt right."""
    wpar, dpar, line = pair
    if not dpar["table"]:
        return pair
    ind = dict(
        dpar["ind"], left=wpar["left"] - margin, hanging=0.0, firstLine=0.0
    )
    return wpar, dict(dpar, table=False, jc="left", ind=ind), line


def stem_x(dpar, wpar, xs, target, margin):
    char = dpar["chars"][target]
    values = t113.glyphs(char["face"], char["char"])[char["char"]]
    x = xs[target] + values[3] * char["size"]
    if dpar["table"]:
        x += wpar["left"] - margin - xs[0]
    return x, values[3] * char["size"]


def read_right(reader, right, number, wpar, dpar, line, text_width):
    """A cell's stem in r capture `number`: baseline and text start."""
    xs = t113.layout(dpar, text_width)
    target = t113.stem_target(dpar, xs)
    if target is None:
        return None
    x, mid = stem_x(dpar, wpar, xs, target, reader.margin)
    above = line["above"] if line else 11.0
    y = wpar["top"]
    if not reader.visible(number, y - 3, y + above + 2.5):
        return None
    # A capital after others (case-q's "QC1 EFH": the E) is searched
    # close to its place, clear of the Q's bowl and tail on its left.
    reach = (1.6, 1.8) if dpar["text"][:target].strip() else (3, 5)
    box = (
        right.px_x(number, x - reach[0]), right.px_x(number, x + reach[1]),
        reader.px_y(number, y - 3), reader.px_y(number, y + above + 2.5),
    )
    got = wordink.stem(reader.rights[number].grey, reader.paper, *box)
    if got is None:
        return None
    return {
        "baseline": reader.y_of(number, got["base"]),
        "x": right.x_of(number, got["left"]) - mid - (xs[target] - xs[0]),
        "capture": number,
    }


def ink_box(image, paper, x0, x1, y0, y1):
    """The ink's box in the px box: left, right, top, bottom (pixel
    edges) at half its peak, from the column and row maxima."""
    x0, x1, y0, y1 = int(x0), int(x1), int(y0), int(y1)
    strength = [
        [abs(image(x, y) - paper) for x in range(x0, x1)]
        for y in range(y0, y1)
    ]
    peak = max(max(row) for row in strength)
    if peak < 40:
        return None
    rows = [max(row) for row in strength]
    columns = [max(row[i] for row in strength) for i in range(x1 - x0)]
    level = peak / 2
    left = t113.rise(columns, level)
    right = t113.last_fall(columns, level)
    top = t113.rise(rows, level)
    bottom = t113.last_fall(rows, level)
    if None in (left, right, top, bottom):
        return None
    return {
        "left": x0 + left, "right": x0 + right,
        "top": y0 + top, "bottom": y0 + bottom,
    }


def band(values, paper):
    """Top and bottom (index edges) of the ink band in a column of
    values, at half its peak."""
    ink = [abs(value - paper) for value in values]
    peak = max(ink)
    if peak < 40:
        return None
    level = peak / 2
    start = ink.index(peak)
    top = start
    while top > 0 and ink[top - 1] >= level:
        top -= 1
    bottom = start
    while bottom + 1 < len(ink) and ink[bottom + 1] >= level:
        bottom += 1
    upper = top - 1 + (level - ink[top - 1]) / (ink[top] - ink[top - 1]) \
        + 0.5 if top > 0 else 0.0
    lower = bottom + (ink[bottom] - level) / (ink[bottom] - ink[bottom + 1]) \
        + 0.5 if bottom + 1 < len(ink) else float(len(ink))
    return upper, lower, peak


def ends(values, paper):
    """First rise and last fall (index edges) through half the peak."""
    ink = [abs(value - paper) for value in values]
    peak = max(ink)
    if peak < 40:
        return None, None
    return t113.rise(ink, peak / 2), t113.last_fall(ink, peak / 2)


# -- the other formats ------------------------------------------------------

def strip_marker(text):
    return re.sub(r"^(?:•|◦|‣|\d+\.)\s+", "", text)


class Others:
    """HTML's and the PDF's readings of one document (t114/ends.py)."""

    def __init__(self, path):
        self.data = json.loads(pathlib.Path(path).read_text())
        self.pdf_at = 0
        self.html_at = 0

    def pdf_line(self, text):
        lines = self.data["pdf_lines"]
        for n in range(self.pdf_at, len(lines)):
            if key(strip_marker(lines[n][3])) == key(text):
                self.pdf_at = n + 1
                return lines[n]
        return None

    def html_row(self, text):
        rows = self.data["html_rows"]
        for n in range(self.html_at, len(rows)):
            if key(rows[n][1]) == key(text):
                self.html_at = n + 1
                return rows[n]
        return None

    def pdf_cell(self, page, y, text):
        """The PDF's text start of the cell `text` on the line at y."""
        spans = sorted(
            (
                span for span in self.data["pdf_spans"]
                if span[0] == page and abs(span[1] - y) < 0.3
            ), key=lambda span: span[2]
        )
        want = squash(text)[:6]
        for n in range(len(spans)):
            joined = squash("".join(span[4] for span in spans[n:n + 4]))
            if joined.startswith(want):
                return spans[n][2]
        return None

    def html_cell(self, text):
        for table in self.data["html_tables"]:
            for row in table["rows"]:
                for cell in row:
                    if key(cell["text"]) == key(text):
                        return cell["text_x"], table
        return None, None


# -- one document -----------------------------------------------------------

def document(name, out, docx, others_path, page=1):
    reader = Reader(out, docx, page)
    right = Right(reader)
    others = Others(others_path)
    fonts = metrics.lookup(word.families(docx), [str(t113.FONTS)])
    geometry, all_lines = word.model(docx, fonts)
    tables, places, text_width = tables_of(docx, fonts)
    docx_pars = docx_paragraphs(docx, tables, places)
    model_lines = [
        line for line in all_lines
        if line["text"].strip() and line["page"] == page
    ]
    pairs, roles = pair(reader, docx_pars, model_lines)
    # The c captures show the page up to about 290 pt from the margin: a
    # cell further right is read in the r captures only.
    limit = reader.x_of(reader.shots[0].grey.width - 80)
    visible = [
        index for index, (wpar, dpar, line) in enumerate(pairs)
        if not dpar["table"] or wpar["left"] - reader.margin + 12 < limit
    ]
    found_c = t113.read_lines(
        reader, [as_text(pairs[index], reader.margin) for index in visible],
        text_width
    )
    found = {visible[n]: got for n, got in found_c.items()}
    lines = []
    flags = []
    for index, (wpar, dpar, line) in enumerate(pairs):
        entry = {
            "text": key(wpar["text"]), "style": dpar["style"],
            "role": roles[index], "q_top": wpar["top"],
        }
        if line is not None:
            entry["line"] = key(line["text"])
            if line["anchored"]:
                entry["model"] = line["y"]
        if dpar["cell"] is not None:
            entry["cell"] = list(dpar["cell"])
        got = found.get(index)
        if got is None:
            entry["missing"] = True
            lines.append(entry)
            continue
        entry["baseline"] = reader.y_of(got["capture"], got["base"])
        entry["capture"] = got["capture"]
        entry["cap_px"] = got["cap"]
        entry["base_px"] = got["base"]
        entry["above"] = line["above"] if line else None
        if "model" in entry:
            entry["baseline_diff"] = entry["baseline"] - entry["model"]
        xs = t113.layout(dpar, text_width)
        target = t113.stem_target(dpar, xs)
        heading = dpar["style"].startswith("Heading")
        if dpar["table"]:
            entry["char"] = got["char"]
            entry["x_raw"] = (
                reader.x_of(got["left"]) - got["mid"]
                - (xs[target] - xs[0])
            )
        elif dpar["jc"] != "center" and not heading:
            entry["char"] = got["char"]
            entry["char_x"] = reader.x_of(got["left"]) - got["mid"]
            entry["char_x_pred"] = got["char_x"]
        lines.append(entry)
    # The x offset: the first body paragraph's character is where its
    # advances from the margin put it.
    first = next(
        (
            entry for entry in lines if "char_x" in entry
            and entry["style"] in ("FirstParagraph", "BodyText")
        ), None
    ) or next(entry for entry in lines if "char_x" in entry)
    offset = first["char_x"] - first["char_x_pred"]
    for entry in lines:
        if "char_x" in entry:
            entry["char_x"] -= offset
            entry["char_x_diff"] = entry["char_x"] - entry["char_x_pred"]
            if abs(entry["char_x_diff"]) > X_FLAG:
                flags.append(f"{entry['text']} x")
        if "x_raw" in entry:
            entry["x_c"] = entry.pop("x_raw") - offset
    # Cells in the r captures: those the c captures do not show, and the
    # later columns' cells the c captures show too (a check of the r
    # captures' placement).
    by_line = {}
    for index, entry in enumerate(lines):
        if entry["role"] in ("row", "cell") and "baseline" in entry:
            by_line.setdefault(entry.get("line"), entry)
    for index, (wpar, dpar, line) in enumerate(pairs):
        entry = lines[index]
        if not dpar["table"] or dpar["cell"][2] == 0:
            continue
        anchor = by_line.get(entry.get("line"))
        numbers = [anchor["capture"]] if anchor else []
        numbers += [n for n in range(len(reader.rights)) if n not in numbers]
        for number in numbers:
            if number >= len(reader.rights):
                continue
            got = read_right(
                reader, right, number, wpar, dpar, line, text_width
            )
            if got:
                entry["x_r"] = got["x"]
                entry["baseline_r"] = got["baseline"]
                entry["capture_r"] = number
                if "baseline" not in entry:
                    entry.pop("missing", None)
                    entry["baseline"] = got["baseline"]
                    entry["capture"] = number
                    if "model" in entry:
                        entry["baseline_diff"] = (
                            entry["baseline"] - entry["model"]
                        )
                break
    others_lines(lines, others)
    gaps = gap_rows(name, lines, flags)
    for entry in lines:
        if "baseline_diff" in entry and entry["role"] != "cell" \
                and abs(entry["baseline_diff"]) > Y_FLAG:
            flags.append(f"{entry['text']} baseline")
    extras = t113.Extras(reader, pairs, lines, offset, text_width, flags)
    result = {
        "docx": name, "page": page, "copy": reader.info["name"],
        "word": reader.info["word"], "zoom": reader.info["zoom"],
        "scale": reader.info["scale"], "pt_per_px": reader.info["pt_per_px"],
        "embedded": reader.info["embedded"], "x_offset": offset,
        "text_width": text_width, "margin": reader.margin,
    }
    placed = place_tables(tables, all_lines)
    result["cells"] = cells(
        reader, offset, tables, pairs, lines, others, flags
    )
    result["rules"] = rules(
        reader, extras, right, placed, page, lines, others, flags
    )
    result["markers"] = markers(
        reader, extras, pairs, lines, all_lines, others, page, flags
    )
    result["callouts"] = callouts(extras, lines, others, page)
    result["page_top"] = page_top(lines, pairs, all_lines, page, flags)
    result["end"] = body_end(reader, all_lines)
    result["lines"] = lines
    result["gaps"] = gaps
    result["flags"] = flags
    return result


def others_lines(lines, others):
    """Each row's and body line's baseline in the PDF and HTML."""
    for entry in lines:
        if entry["role"] == "cell" or "missing" in entry:
            continue
        text = entry.get("line", entry["text"])
        # The PDF's contents entries carry their leaders and page numbers:
        # one would match its heading further on and skip what follows.
        found = None
        if not entry["style"].startswith("TOC"):
            found = others.pdf_line(text)
        if found:
            entry["pdf"] = [found[0], found[1]]
        found = others.html_row(text)
        if found:
            entry["html"] = found[0]


def gap_rows(name, lines, flags):
    """Baseline gaps between body lines and rows, against the model and
    the harness's PDF and HTML (tests/xfmt/expected; for the probe,
    t114/ends.py's PDF and HTML before c)."""
    expected = t113.expected_rows(name)
    gaps = []
    previous = None
    for entry in lines:
        if entry["role"] == "cell" or "baseline" not in entry:
            continue
        if previous is not None:
            gap = {
                "from": previous.get("line", previous["text"]),
                "to": entry.get("line", entry["text"]),
                "read": entry["baseline"] - previous["baseline"],
            }
            if "model" in entry and "model" in previous:
                gap["model"] = entry["model"] - previous["model"]
            for row in expected:
                if row["from"] == key(strip_marker(gap["from"])) \
                        and row["to"] == key(strip_marker(gap["to"])):
                    gap["pdf"] = row["pdf"]
                    gap["html"] = row["html"]
                    gap["source"] = "expected"
                    break
            else:
                if "pdf" in entry and "pdf" in previous \
                        and entry["pdf"][0] == previous["pdf"][0]:
                    gap["pdf"] = entry["pdf"][1] - previous["pdf"][1]
                if "html" in entry and "html" in previous:
                    gap["html"] = entry["html"] - previous["html"]
                gap["source"] = "ends"
            if "model" in gap:
                gap["diff"] = gap["read"] - gap["model"]
                if abs(gap["diff"]) > Y_FLAG:
                    flags.append(f"{gap['from']} → {gap['to']} gap")
            if gap.get("pdf") is not None:
                gap["diff_pdf"] = gap["read"] - gap["pdf"]
            gaps.append(gap)
        previous = entry
    return gaps


def place_tables(tables, all_lines):
    """Each table's rows placed by the model: (table, [(row, top, page,
    anchored)]); a row without text follows the row above it."""
    result = []
    at = 0
    for table in tables:
        if table["rows"] is None:
            continue
        placed = []
        for row in table["rows"]:
            if row["lines"]:
                want = row["lines"][0]
                for n in range(at, len(all_lines)):
                    line = all_lines[n]
                    if line["text"] == want["text"] \
                            and line["style"] == want["style"]:
                        at = n + 1
                        placed.append([
                            row, line["y"] - want["y"], line["page"],
                            line["anchored"]
                        ])
                        break
                else:
                    placed.append([row, None, None, False])
            else:
                placed.append([row, None, None, False])
        for n in range(1, len(placed)):
            if placed[n][1] is None and placed[n - 1][1] is not None:
                row, top, page, anchored = placed[n - 1]
                placed[n][1:] = [
                    top + row["height"] + placed[n][0]["edge"], page,
                    anchored
                ]
        result.append((table, placed))
    return result


def ink_start(reader, entry, dpar, near, offset):
    """A cell's text start from its first glyph's ink: the half-strength
    edge of the leftmost inked column from the cap top to 3 pt below the
    baseline, less the glyph's left side bearing in the Regular face.

    Word draws the head row (the Table style's `firstRow` bold) in a bold
    it synthesises from the embedded Regular: the Regular's letterforms,
    a stroke widened by about 0.1 pt each side and about 0.2 pt more
    advance a glyph, not the embedded Bold. A stem read after bold text
    (QC1's E after "QC1 ") is then placed by advances the model does not
    use; the first glyph's ink is not."""
    number = entry.get("capture")
    if number is None or "cap_px" not in entry:
        return None
    image = reader.shots[number].grey
    y0 = int(entry["cap_px"]) - 5
    y1 = int(entry["base_px"] + 3 * reader.per_pt)
    x0 = int(reader.px_x(near - 3 + offset))
    x1 = int(reader.px_x(near + 4 + offset))
    columns = [
        max(abs(image(x, y) - reader.paper) for y in range(y0, y1))
        for x in range(x0, x1)
    ]
    peak = max(columns)
    if peak < 60:
        return None
    edge = t113.rise(columns, peak / 2)
    if edge is None:
        return None
    char = dpar["chars"][0]
    face = (char["face"][0], False, char["face"][2])
    lsb = t113.glyphs(face, char["char"])[char["char"]][1] * char["size"]
    return reader.x_of(x0 + edge) - offset - lsb


def cells(reader, offset, tables, pairs, lines, others, flags):
    """Each cell's text start against the Word model (the indent and the
    cell margin, plus the grid's columns before it in a table of fixed
    width), HTML's and the PDF's."""
    result = []
    for (wpar, dpar, line), entry in zip(pairs, lines):
        if dpar["cell"] is None:
            continue
        table = tables[dpar["cell"][0]]
        column = dpar["cell"][2]
        row = {
            "text": entry["text"], "cell": entry["cell"],
            "fixed": table["fixed"], "indent": table["indent"],
        }
        for name in ("x_c", "x_r"):
            if name in entry:
                row[name] = entry[name]
        pred = table["indent"] + table["margin"] \
            + sum(table["grid"][:column])
        if column == 0 or table["fixed"]:
            row["pred"] = pred
        else:
            # Word's autofit (D30) shares the width by content: the grid
            # writer writes is a hint Word recomputes.
            row["grid"] = pred
        html, html_table = others.html_cell(entry["text"])
        row["html"] = html
        # The harness lays HTML out at 605 px (453.75 pt): a page whose
        # text is wider (p10) splits its columns over a narrower table.
        html_width = html_table["right"] - html_table["left"] \
            if html_table else None
        narrow = html_width is not None \
            and abs(html_width - table["width"]) > 1
        if narrow:
            row["html_width"] = html_width
        # The PDF's line is its row's (the row's first cell holds it).
        anchor = next(
            (
                other for other in lines
                if other.get("line") == entry.get("line") and "pdf" in other
            ), None
        )
        if anchor:
            row["pdf"] = others.pdf_cell(
                anchor["pdf"][0], anchor["pdf"][1], entry["text"]
            )
        read = row.get("x_c", row.get("x_r"))
        if "x_c" in row:
            ink = ink_start(reader, entry, dpar, row["x_c"], offset)
            if ink is not None:
                row["x_ink"] = ink
                row["ink_minus_stem"] = ink - row["x_c"]
                # A stem after synthesised bold text: the first glyph's
                # ink is the reading (see ink_start).
                bold = dpar["chars"][0]["face"][1]
                if bold and t113.stem_target(dpar, None) != 0:
                    read = ink
                    row["x_from"] = "ink"
        if read is not None:
            row["x"] = read
            for name in ("pred", "html", "pdf", "grid"):
                if row.get(name) is not None:
                    row[f"diff_{name}"] = read - row[name]
            if "pred" in row and abs(row["diff_pred"]) > X_FLAG:
                flags.append(f"{entry['text']} cell x")
            split = [
                row[f"diff_{name}"] for name in ("html", "pdf")
                if row.get(name) is not None
                and not (name == "html" and narrow)
            ]
            if "pred" not in row and any(abs(d) > X_FLAG for d in split):
                flags.append(f"{entry['text']} column split")
        if "x_c" in row and "x_r" in row:
            row["c_minus_r"] = row["x_c"] - row["x_r"]
        result.append(row)
    return result


def rules(reader, extras, right, placed, page, lines, others, flags):
    """Each rule of each table on the page: y, thickness and ends against
    the model's, HTML's and the PDF's."""
    result = []
    for table, rows in placed:
        predicted = []
        for n, (row, top, at, anchored) in enumerate(rows):
            if top is None or at != page or not anchored:
                continue
            if row["edge"] > 0:
                kind = "top" if n == 0 else (
                    "head" if n == 1 and table["head"] else "inside"
                )
                predicted.append({
                    "kind": kind, "above": key(
                        row["lines"][0]["text"]
                    ) if row["lines"] else "",
                    "top_pred": top - row["edge"], "bottom_pred": top,
                    "width_pred": row["edge"],
                })
        row, top, at, anchored = rows[-1]
        if top is not None and at == page and anchored and table["rule"]:
            predicted.append({
                "kind": "bottom", "above": "",
                "top_pred": top + row["height"],
                "bottom_pred": top + row["height"] + table["rule"],
                "width_pred": table["rule"],
            })
        left_pred = table["indent"]
        right_pred = table["indent"] + table["width"]
        for rule in predicted:
            rule["table"] = table["index"]
            rule["left_pred"] = left_pred
            rule["right_pred"] = right_pred
            y0 = rule["top_pred"] - RULE_REACH
            y1 = rule["bottom_pred"] + RULE_REACH
            number = reader.capture_for(y0, y1)
            if number is None:
                rule["missing"] = True
                result.append(rule)
                continue
            x = table["indent"] + RULE_COLUMN
            values, row0 = extras.column(number, x, y0, y1, channel="grey")
            found = band(values, reader.paper)
            if found is None:
                rule["missing"] = True
                result.append(rule)
                continue
            upper, lower, peak = found
            rule["capture"] = number
            rule["top"] = reader.y_of(number, row0 + upper)
            rule["bottom"] = reader.y_of(number, row0 + lower)
            rule["width"] = rule["bottom"] - rule["top"]
            rule["top_diff"] = rule["top"] - rule["top_pred"]
            rule["bottom_diff"] = rule["bottom"] - rule["bottom_pred"]
            rule["width_diff"] = rule["width"] - rule["width_pred"]
            middle = (rule["top"] + rule["bottom"]) / 2
            values, to_x = extras.row(
                number, middle, left_pred - 8, left_pred + 12,
                channel="grey"
            )
            start, _ = ends(values, reader.paper)
            if start is not None:
                rule["left"] = to_x(start)
                rule["left_diff"] = rule["left"] - left_pred
            if number < len(reader.rights):
                values, to_x = extras.row(
                    number, middle, right_pred - 12, right_pred + 8,
                    right=True, channel="grey"
                )
                _, end = ends(values, reader.paper)
                if end is not None:
                    rule["right"] = to_x(end)
                    rule["right_diff"] = rule["right"] - right_pred
            label = f"table {table['index']} {rule['kind']} rule"
            for side in ("top", "bottom", "width"):
                extras.check(
                    f"{label} {side}", rule.get(side),
                    rule[side + "_pred"], Y_FLAG
                )
            for side in ("left", "right"):
                extras.check(
                    f"{label} {side}", rule.get(side),
                    rule[side + "_pred"], X_FLAG
                )
            result.append(rule)
        # HTML's table and the PDF's rules beside them, in order.
        html_table = None
        if rows and rows[0][0]["lines"]:
            text = rows[0][0]["lines"][0]["text"]
            for candidate in others.data["html_tables"]:
                joined = " ".join(
                    cell["text"] for cell in candidate["rows"][0]
                    if cell["text"]
                )
                if key(joined) == key(text):
                    html_table = candidate
                    break
        # The PDF's rules of this table: those at the model's places less
        # the model's lead over the PDF at the table's first row (a list
        # item's marker paragraph, C40, puts Word's table lower).
        first = next(
            (
                entry for entry in lines
                if entry["role"] == "row" and "pdf" in entry
                and "model" in entry and rows and rows[0][0]["lines"]
                and entry.get("line") == key(rows[0][0]["lines"][0]["text"])
            ), None
        )
        for rule in result:
            if rule["table"] != table["index"]:
                continue
            if html_table:
                rule["html_left"] = html_table["left"]
                rule["html_right"] = html_table["right"]
            if first is None or "top" not in rule:
                continue
            lead = first["model"] - first["pdf"][1]
            middle = (rule["top_pred"] + rule["bottom_pred"]) / 2 - lead
            near = [
                other for other in others.data["pdf_rules"]
                if other["page"] == first["pdf"][0] and abs(
                    (other["top"] + other["bottom"]) / 2 - middle
                ) < 3
            ]
            if near:
                best = min(near, key=lambda other: abs(
                    (other["top"] + other["bottom"]) / 2 - middle
                ))
                rule["pdf_lead"] = lead
                rule["pdf"] = {
                    name: best[name]
                    for name in ("top", "bottom", "thickness", "left",
                                 "right")
                }
    return result


def markers(reader, extras, pairs, lines, all_lines, others, page, flags):
    """Each list marker's ink on the page: its box and the baseline it
    gives (ink bottom + the glyph's bottom bearing) against the model's
    line for its paragraph; the marker of a table that starts an item is
    on the empty paragraph Word writes above the table (C40)."""
    face = ("libertinus serif", False, False)
    box = glyph_box(face, "•")
    result = []
    words = [
        p for p in reader.info["paragraphs"]
        if p["page"] == page and p["list"] in MARKERS
    ]
    for wpar in words:
        size = 11.0
        row = {"text": key(wpar["text"]), "q_top": wpar["top"]}
        # The model's line: the item's own, or for an empty marker
        # paragraph the empty line above the next row.
        entry = next(
            (
                (e, p) for e, p in zip(lines, pairs)
                if p[0]["index"] == wpar["index"]
            ), None
        )
        if entry is not None:
            entry, (w, dpar, line) = entry
            if line is not None:
                row["model"] = line["y"]
            if "baseline" in entry:
                row["text_baseline"] = entry["baseline"]
        else:
            following = next(
                (
                    (e, p) for e, p in zip(lines, pairs)
                    if p[0]["index"] > wpar["index"]
                ), None
            )
            if following is not None and following[1][2] is not None:
                row["next"] = following[0]["text"]
                if "baseline" in following[0]:
                    row["next_baseline"] = following[0]["baseline"]
                at = all_lines.index(following[1][2])
                for n in range(at - 1, -1, -1):
                    if not all_lines[n]["text"].strip():
                        row["model"] = all_lines[n]["y"]
                        row["next_model"] = following[1][2]["y"]
                        break
        y0, y1 = wpar["top"] - 1, wpar["top"] + 14
        number = reader.capture_for(y0, y1)
        if number is None:
            row["missing"] = True
            result.append(row)
            continue
        shot = reader.shots[number].grey
        got = ink_box(
            shot, reader.paper,
            reader.px_x(10 + extras.offset), reader.px_x(28 + extras.offset),
            reader.px_y(number, y0), reader.px_y(number, y1)
        )
        if got is None:
            row["missing"] = True
            result.append(row)
            continue
        row["capture"] = number
        row["left"] = reader.x_of(got["left"]) - extras.offset
        row["right"] = reader.x_of(got["right"]) - extras.offset
        row["top"] = reader.y_of(number, got["top"])
        row["bottom"] = reader.y_of(number, got["bottom"])
        row["baseline"] = row["bottom"] + box["bottom"] * size
        # Right-aligned at the hanging indent's start (22.0 pt at layer
        # 0's 605 and 165 twips): the ink inside the advance.
        row["left_pred"] = 22.0 - (box["advance"] - box["lsb"]) * size
        row["right_pred"] = 22.0 - box["rsb"] * size
        row["left_diff"] = row["left"] - row["left_pred"]
        row["right_diff"] = row["right"] - row["right_pred"]
        if "model" in row:
            row["baseline_diff"] = row["baseline"] - row["model"]
            extras.check(
                f"marker {row['text'] or row.get('next')} baseline",
                row["baseline"], row["model"], Y_FLAG
            )
        for side in ("left", "right"):
            extras.check(
                f"marker {row['text'] or row.get('next')} {side}",
                row[side], row[side + "_pred"], X_FLAG
            )
        if "text_baseline" in row:
            row["method_check"] = row["baseline"] - row["text_baseline"]
        if "next_baseline" in row:
            row["to_next"] = row["next_baseline"] - row["baseline"]
            row["to_next_model"] = row["next_model"] - row["model"]
        result.append(row)
    # The PDF's and printed HTML's markers, from the first row's baseline
    # of the table that starts an item.
    for row in result:
        if "next" not in row:
            continue
        pdf_row = others.data["pdf_lines"]
        line = next(
            (
                line for line in pdf_row
                if key(strip_marker(line[3])).startswith(row["next"])
            ), None
        )
        alone = [
            line for line in pdf_row
            if line[3].strip() in MARKERS and line[0] == page
        ]
        if line and alone:
            mark = min(alone, key=lambda other: abs(other[1] - line[1]))
            row["pdf_to_next"] = line[1] - mark[1]
            row["pdf_x"] = mark[2]
        printed = others.data.get("print_lines", [])
        line = next(
            (
                line for line in printed
                if row["next"] in key(line[3])
            ), None
        )
        marks = others.data.get("print_markers", [])
        if line and marks:
            mark = min(
                (m for m in marks if m[0] == line[0]),
                key=lambda other: abs(other[1] - line[1])
            )
            row["print_to_next"] = line[1] - mark[1]
    return result


def callouts(extras, lines, others, page):
    """t113's bars (`Extras.callouts`), each beside the PDF's and HTML's
    bar in the same place on the page, each end counted from a line all
    three show: the top from the title's baseline, the bottom from the
    baseline of the PDF's last line in the bar."""
    rows = extras.callouts()
    pdf = [bar for bar in others.data.get("pdf_bars", [])
           if bar["page"] == page]
    before = sum(
        1 for bar in others.data.get("pdf_bars", []) if bar["page"] < page
    )
    html = others.data.get("html_bars", [])[before:]
    by_text = {}
    for entry in lines:
        if "baseline" in entry:
            by_text.setdefault(entry.get("line", entry["text"]), entry)
            by_text.setdefault(entry["text"], entry)
    for n, row in enumerate(rows):
        first = by_text.get(row["first"])
        if "top" in row and first:
            row["top_from_first"] = row["top"] - first["baseline"]
        if n < len(pdf):
            bar = pdf[n]
            row["pdf_last"] = bar["last"]
            row["pdf_top_from_first"] = bar["top"] - bar["first_baseline"]
            row["pdf_bottom_from_last"] = bar["bottom"] - bar["last_baseline"]
            last = by_text.get(key(bar["last"]))
            if "bottom" in row and last:
                row["bottom_from_pdf_last"] = row["bottom"] - last["baseline"]
                row["bottom_from_pdf_last_diff"] = (
                    row["bottom_from_pdf_last"] - row["pdf_bottom_from_last"]
                )
            if "top_from_first" in row:
                row["top_from_first_diff"] = (
                    row["top_from_first"] - row["pdf_top_from_first"]
                )
        if n < len(html):
            bar = html[n]
            row["html_top_from_first"] = bar["top"] - bar["first_baseline"]
            row["html_bottom_from_last"] = (
                bar["bottom"] - bar["last_baseline"]
            )
    return rows


def page_top(lines, pairs, all_lines, page, flags):
    """A row first on its page: its baseline against the model's (which
    keeps the cells' space before and the rule above) and against the
    same less the cells' space before (dropped, as Word drops a
    paragraph's space before at a page top)."""
    result = []
    for entry, (wpar, dpar, line) in zip(lines, pairs):
        if entry["role"] != "row" or line is None or not line["first"]:
            continue
        if line["page"] != page or page == 1:
            continue
        row = {
            "text": entry.get("line"), "model": line["y"],
            "dropped": line["y"] - dpar["spacing"]["before"],
        }
        if "baseline" in entry:
            row["baseline"] = entry["baseline"]
            row["diff"] = entry["baseline"] - row["model"]
            row["diff_dropped"] = entry["baseline"] - row["dropped"]
        result.append(row)
    return result


def body_end(reader, all_lines):
    """The body's last paragraph (after a table that ends it): its page
    and Word's top for it against the model's line."""
    last = reader.info["paragraphs"][-1]
    line = next(
        (
            line for line in reversed(all_lines)
            if key(line["text"]) == key(last["text"])
        ),
        all_lines[-1],
    )
    return {
        "text": last["text"],
        "q_top": last["top"], "page": last["page"],
        "pages": max(p["page"] for p in reader.info["paragraphs"]),
        "model_top": line["y"] - line["above"], "model_page": line["page"],
        "diff": last["top"] - (line["y"] - line["above"]),
    }


# -- output -----------------------------------------------------------------

rounded = t113.rounded


def show(result):
    print(
        f"== {result['docx']} page {result['page']}  "
        f"x offset {result['x_offset']:+.2f}"
    )
    for entry in result["lines"]:
        if entry.get("missing"):
            print(f"   {entry['text'][:24]:<24} not found")
            continue
        x = ""
        if "char_x" in entry:
            x = f"x {entry['char_x']:6.2f} pred {entry['char_x_pred']:6.2f}"
        print(
            f"   {entry['role']:<4} {entry['text'][:24]:<24} "
            f"{entry['baseline']:8.2f} model "
            f"{entry.get('model', float('nan')):8.2f}  {x}"
        )
    for gap in result["gaps"]:
        print(
            "   gap {:<22} → {:<22} read {:6.2f} model {} pdf {} html {}"
            .format(
                gap["from"][:22], gap["to"][:22], gap["read"],
                rounded(gap.get("model")), rounded(gap.get("pdf")),
                rounded(gap.get("html"))
            )
        )
    for part in ("cells", "rules", "markers", "callouts", "page_top"):
        for row in result[part]:
            print(f"   {part}", json.dumps(rounded(row), ensure_ascii=False))
    print("   end", json.dumps(rounded(result["end"])))
    print("   flags:", ", ".join(result["flags"]) or "none")


def main():
    args = sys.argv[1:]
    options = {}
    if "--date" in args:
        at = args.index("--date")
        options["--date"] = args[at + 1]
        del args[at:at + 2]
    target, rest = pathlib.Path(args[0]), args[1:]
    macos = "{} ({})".format(*(
        subprocess.run(
            ["sw_vers", flag], capture_output=True, text=True
        ).stdout.strip()
        for flag in ("-productVersion", "-buildVersion")
    ))
    result = {
        "date": options.get("--date", datetime.date.today().isoformat()),
        "macos": macos,
        "method": (
            "C: captures at 0.1 pt per pixel (zoom 500 % on a 2x display; "
            "wordx.py, t114/read.py)"
        ),
        "documents": [],
    }
    for at in range(0, len(rest), 4):
        name, out, docx, others = rest[at:at + 4]
        name, _, page = name.partition("@")
        entry = document(
            name, pathlib.Path(out), pathlib.Path(docx),
            pathlib.Path(others), int(page or 1)
        )
        show(entry)
        result["documents"].append(entry)
    target.write_text(
        json.dumps(rounded(result), indent=1, ensure_ascii=False) + "\n"
    )


if __name__ == "__main__":
    main()
