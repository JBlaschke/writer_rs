"""T116's Word reading (D43): headers, footers, the page number, their
rules and pictures, the body's end above a tall footer and the page
colour, read from wordx.py's captures at 500 % (0.1 pt per pixel) and
compared with Word's model (word.py through t115/model.py) and the PDF.

  read.py <readings.json> --date D  name <wordx out> <run.py out> ...

`name` is a label (case-w, t116-tall, ...); `<run.py out>` is run.py's
folder of the document (<xfmt>/<stem>), whose DOCX is the one read (for
a variant, a folder holding the variant under the stem's name beside the
build's PDF). Every reading is in pt: y from the page's top, x from the
left margin. Captures are placed as T115's (t115/read.py's Doc: whole
scrolls checked, page tops from the page's top outline); a place right
of the c captures is read in the r captures (scrolled fully right),
placed by the page's right outline.

- **Furniture lines**: per model line (word.py's `furniture`) the DOCX
  part's paragraph, split at its tabs into segments placed as Word lays
  them out from the font's advances (no kerning): a centred paragraph
  shifted by half its free width, a right tab's segment ending at the
  stop. Each segment's baseline, cap height (size) and start come from
  its first upright flat-footed capital's stem (wordink.stem); a
  segment of digits (a page number) from their ink box: baseline (ink
  bottom less the digits' bottom), size (ink height over the digits' em
  height) and start (ink left less the first digit's lsb). Predictions:
  the model's `y`, the advances' x, the run's size; the PDF's span.
- **Word's own values**: wordx.py `furniture`'s page setup, each
  paragraph's line top (`vertical position relative to page`) against
  the model's line top (y less its ascent), its font, size and colour.
- **Rules**: the band in the rows' mean ink between x 20 and 200 pt:
  centre, thickness; its ends along its middle row (the right one in
  the r captures), against the model's (word.py's `x` and `length`,
  1.55 pt past the text since this reading; it predicted 0 and the text
  width, as readings.json holds); screen colour.
- **Pictures**: the header picture's edges (top and bottom along its
  middle column, left and right along its middle row) at half the
  contrast of its outer border, in Word's captures and in the PDF
  rendered by Ghostscript at 720 dpi (the same 0.1 pt per pixel).
- **Body lines**: a named line's baseline (its first flat-footed
  capital's stem) and Word's page, against the model's page and y.
- **Page colour** (t116-bg): the colours on the page's first and last
  rows and columns (the right ones in the r captures), the picture's
  colour inside, its bottom edge in the blue channel, and the body
  text's stems over both.
"""
import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import zipfile
from xml.etree import ElementTree

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
TOOLS = HERE.parent / "tools"
sys.path.insert(0, str(TOOLS))
import wordink  # noqa: E402


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


t115 = load("t115_read", HERE.parent / "t115" / "read.py")
t113, t114, model = t115.t113, t115.t114, t115.model

W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
REL = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
FONTS = ROOT / "vendor" / "typst-assets" / "files" / "fonts"
USER_FONTS = pathlib.Path.home() / "Library" / "Fonts"
FACES = {
    ("Libertinus Serif", False): FONTS / "LibertinusSerif-Regular.otf",
    ("Libertinus Serif", True): FONTS / "LibertinusSerif-Bold.otf",
    ("Source Sans 3", False): USER_FONTS / "SourceSans3-Regular.ttf",
    ("Source Sans 3", True): USER_FONTS / "SourceSans3-Bold.ttf",
}
GOOD = t113.GOOD
X_FLAG, Y_FLAG = 0.5, 0.3
BODY_STYLES = ("FirstParagraph", "BodyText")

GLYPH = {}


def glyph(face, char):
    """advance, lsb, rsb, bottom, top and mid (em) of `char` in `face`
    (a FACES key)."""
    table = GLYPH.setdefault(face, {})
    if char not in table:
        prefetch(face, char)
    return table[char]


def prefetch(face, chars):
    table = GLYPH.setdefault(face, {})
    missing = "".join(sorted(set(chars) - set(table)))
    if not missing:
        return
    answer = subprocess.run(
        ["swift", str(TOOLS / "glyphbox.swift"), str(FACES[face]), missing],
        capture_output=True, text=True, check=True, timeout=600
    ).stdout
    names = ("advance", "lsb", "rsb", "bottom", "top", "mid")
    for found in re.finditer(
        r"U\+([0-9A-F]+) .*?advance ([-\d.]+) lsb ([-\d.]+) rsb ([-\d.]+) "
        r"bottom ([-\d.]+) top ([-\d.]+) mid ([-\d.]+)", answer
    ):
        table[chr(int(found[1], 16))] = dict(
            zip(names, (float(found[n]) for n in range(2, 8)))
        )
    for char in missing:
        table.setdefault(char, None)


def advance(runs):
    """The width (pt) of runs [(text, size, face)] from the advances."""
    total = 0.0
    for text, size, face in runs:
        prefetch(face, text)
        total += sum(glyph(face, char)["advance"] for char in text) * size
    return total


# -- the DOCX's headers and footers ----------------------------------------

def twips(value):
    return int(value) / 20


def on(element):
    """Whether a toggle property element (w:b, ...) is on."""
    if element is None:
        return None
    return element.get(W + "val", "true") not in ("0", "false", "off")


class Parts:
    """The section's header and footer paragraphs, as runs and stops."""

    def __init__(self, docx):
        with zipfile.ZipFile(docx) as archive:
            read = archive.read
            names = set(archive.namelist())
            document = ElementTree.fromstring(read("word/document.xml"))
            styles = ElementTree.fromstring(read("word/styles.xml"))
            rels = ElementTree.fromstring(
                read("word/_rels/document.xml.rels")
            )
            settings = ElementTree.fromstring(read("word/settings.xml")) \
                if "word/settings.xml" in names else None
            self.styles = {
                style.get(W + "styleId"): style
                for style in styles.iter(W + "style")
            }
            self.defaults = styles.find(f"{W}docDefaults/{W}rPrDefault/{W}rPr")
            targets = {
                rel.get("Id"): rel.get("Target") for rel in rels
            }
            section = document.find(f"{W}body/{W}sectPr")
            self.title_page = section.find(W + "titlePg") is not None
            size = section.find(W + "pgSz")
            margin = section.find(W + "pgMar")
            self.width = twips(size.get(W + "w"))
            self.left = twips(margin.get(W + "left"))
            self.text_width = self.width - self.left - twips(
                margin.get(W + "right")
            )
            stop = settings.find(W + "defaultTabStop") \
                if settings is not None else None
            self.default_stop = twips(stop.get(W + "val")) \
                if stop is not None else 36.0
            self.refs = {}
            for tag in ("headerReference", "footerReference"):
                for ref in section.findall(W + tag):
                    target = "word/" + targets[ref.get(REL + "id")]
                    part = ElementTree.fromstring(read(target))
                    self.refs[(tag[:6], ref.get(W + "type"))] = [
                        self.paragraph(p) for p in part.iter(W + "p")
                    ]

    def chain(self, sid):
        while sid in self.styles:
            style = self.styles[sid]
            yield style
            based = style.find(W + "basedOn")
            sid = based.get(W + "val") if based is not None else None

    def style_value(self, sid, path, read):
        for style in self.chain(sid):
            found = style.find(path)
            if found is not None:
                return read(found)
        return None

    def run_props(self, rpr, sid):
        """(size, bold, family) of a run: its own, its paragraph style's,
        the defaults'."""
        def pick(path, read):
            if rpr is not None and rpr.find(path) is not None:
                return read(rpr.find(path))
            found = self.style_value(sid, f"{W}rPr/{path}", read)
            if found is None and self.defaults is not None and \
                    self.defaults.find(path) is not None:
                found = read(self.defaults.find(path))
            return found

        size = pick(W + "sz", lambda e: int(e.get(W + "val")) / 2) or 10.0
        bold = pick(W + "b", on) or False
        family = pick(W + "rFonts", lambda e: e.get(W + "ascii"))
        return size, bold, family

    def paragraph(self, element):
        ppr = element.find(W + "pPr")
        sid = None
        if ppr is not None and ppr.find(W + "pStyle") is not None:
            sid = ppr.find(W + "pStyle").get(W + "val")
        jc = ppr.find(W + "jc") if ppr is not None else None
        jc = jc.get(W + "val") if jc is not None else self.style_value(
            sid, f"{W}pPr/{W}jc", lambda e: e.get(W + "val")
        )
        stops = []
        tabs = ppr.find(W + "tabs") if ppr is not None else None
        if tabs is None:
            tabs = next(
                (s.find(f"{W}pPr/{W}tabs") for s in self.chain(sid)
                 if s.find(f"{W}pPr/{W}tabs") is not None), None
            )
        if tabs is not None:
            for tab in tabs.findall(W + "tab"):
                stops.append((tab.get(W + "val"), twips(tab.get(W + "pos"))))
        runs = []
        field, code = None, ""
        for run in element.iter(W + "r"):
            rpr = run.find(W + "rPr")
            size, bold, family = self.run_props(rpr, sid)
            for child in run:
                tag = child.tag[len(W):]
                if tag == "fldChar":
                    kind = child.get(W + "fldCharType")
                    if kind == "begin":
                        field, code = "code", ""
                    elif kind == "separate":
                        field = code.split()[0] if code.split() else "?"
                    else:
                        field = None
                elif tag == "instrText":
                    code += child.text or ""
                elif tag == "t" and field != "code":
                    runs.append((child.text or "", size, bold, family, field))
                elif tag == "tab":
                    runs.append(("\t", size, bold, family, None))
        return {"style": sid, "jc": jc or "left", "stops": sorted(
            stops, key=lambda stop: stop[1]), "runs": runs}

    def part(self, kind, page):
        """A page's header or footer paragraphs (word.py's choice)."""
        if page == 1 and self.title_page:
            return self.refs.get((kind, "first"))
        return self.refs.get((kind, "default"))


def face_of(family, bold):
    family = re.sub(r"^T113 ", "", family or "Libertinus Serif")
    return (family, bool(bold)) if (family, bool(bold)) in FACES \
        else (family, False)


def segments(parts, paragraph, page, pages):
    """The paragraph's segments (split at tabs) on page `page`: text,
    runs [(text, size, face)], x (pt from the margin) and width."""
    pieces = [[]]
    for text, size, bold, family, field in paragraph["runs"]:
        if field == "PAGE":
            text = str(page)
        elif field == "NUMPAGES":
            text = str(pages)
        for index, part in enumerate(text.split("\t")):
            if index:
                pieces.append([])
            if part:
                pieces[-1].append((part, size, face_of(family, bold)))
    found = []
    x = 0.0
    for index, runs in enumerate(pieces):
        width = advance(runs)
        if index:
            stop = next(
                (s for s in paragraph["stops"] if s[1] > x + 0.01), None
            )
            if stop is None:
                stop = ("left", (int(x / parts.default_stop) + 1)
                        * parts.default_stop)
            kind, pos = stop
            x = pos - width if kind in ("right", "end") else \
                pos - width / 2 if kind == "center" else pos
        if runs:
            found.append({
                "text": "".join(run[0] for run in runs), "runs": runs,
                "x": x, "width": width,
            })
        x += width
    end = x
    shift = {"center": 0.5, "right": 1.0, "end": 1.0}.get(
        paragraph["jc"], 0.0
    ) * (parts.text_width - end)
    for segment in found:
        segment["x"] += shift
    return found


def split_runs(runs, count):
    """The runs of the first `count` characters."""
    found = []
    for text, size, face in runs:
        if count <= 0:
            break
        found.append((text[:count], size, face))
        count -= len(text)
    return found


def char_run(runs, index):
    """(char, size, face) at character `index` of the runs."""
    for text, size, face in runs:
        if index < len(text):
            return text[index], size, face
        index -= len(text)
    return None


# -- captures ---------------------------------------------------------------

class Doc(t115.Doc):
    """t115's Doc with the r captures, placed by the page's right
    outline (pt from the page's left edge = width less the outline's
    distance)."""

    def __init__(self, out, docx, width):
        self.page_width = width
        self.scrolled = False
        try:
            super().__init__(out, docx)
        except StopIteration:
            # Word kept the window scrolled right (case-x, p10): no left
            # outline. The canvas is the ribbon's grey, the paper the
            # middle row's; column 0 stands in for the page's left edge
            # (the page fills the window) until `anchor` places it.
            self.scrolled = True
            frame = wordink.frame
            wordink.frame = scrolled_frame
            try:
                super().__init__(out, docx)
            finally:
                wordink.frame = frame
        self.lefts = self.shots
        self.rights = t113.captures(self.out, "r")
        self.edge = None
        if self.rights:
            edges = sorted(
                edge for edge in (
                    t113.outline_right(shot.grey) for shot in self.rights
                ) if edge
            )
            self.edge = edges[len(edges) // 2]
        self.side = "c"
        if 1 not in self.tops and 2 in self.tops:
            # Captures that start below page 1's top (--skip): page 1's
            # top one page pitch above page 2's.
            self.tops[1] = self.tops[2] - t115.PAGE_PITCH

    plain_scroll = False

    def check_scroll(self):
        """t115's check, except on a coloured page (t116-bg), whose rows
        all differ from the paper grey it compares with: there page 2's
        top one page pitch below page 1's stands for it."""
        if self.plain_scroll:
            self.clipped = {}
            return None
        return super().check_scroll()

    def bottoms(self):
        """The bottom outlines in each capture: (capture, first outline
        row) where a column 100 pt into the page runs from the page
        (above 230) through the 2-px outline (198) into the canvas."""
        found = []
        col = self.left + 1000
        for k, shot in enumerate(self.shots):
            image = shot.grey
            for y in range(self.view[0] + 1, self.view[1] - 3):
                if (image(col, y - 1) > 230 and abs(image(col, y) - 198) <= 8
                        and abs(image(col, y + 1) - 198) <= 8
                        and image(col, y + 2) < 60):
                    found.append((k, y))
        return found

    def unclip_end(self):
        """On a coloured page (no scroll check): the last capture's real
        offset, from the last page's bottom outline, the pages' drawn
        height taken from page 1's (Word stops scrolling at the
        document's end, so the last capture moved less than asked).
        Returns page 1's top and bottom outline rows (doc px)."""
        found = self.bottoms()
        first = next(((k, y) for k, y in found if k < len(self.shots) - 1),
                     None)
        if first is None:
            return None
        bottom = self.offsets[first[0]] + first[1]
        drawn = bottom - self.tops[1]
        last = len(self.shots) - 1
        ends = [y for k, y in found if k == last]
        if ends:
            page = max(self.tops)
            real = self.tops[page] + drawn - ends[-1]
            if real != self.offsets[last]:
                self.clipped[last] = real - self.offsets[last - 1]
                self.offsets[last] = real
        return self.tops[1] - 1, bottom + 1

    def anchor(self, page, base, size, face, char):
        """Places the page's left edge from a body line at the margin
        whose first character is `char`: its first ink less the char's
        lsb (x readings are then relative to the body's text start)."""
        k = self.shot_for(page, base - 10, base + 1)
        got = wordink.left_ink(
            self.shots[k].grey, self.paper, 0, 900,
            self.row(k, page, base - size * 0.7), self.row(k, page, base),
            "max"
        )
        lsb = glyph(face, char)["lsb"] * size
        self.left = got["left"] - (self.margin + lsb) * self.per_pt
        return self.left

    def anchor_stem(self, page, base, size, face, text, index, from_right):
        """Places the page's left edge from a body line at the margin
        whose start Word scrolled out of view (p10): the stem `from_right`
        stems from the line's right end is character `index`'s."""
        k = self.shot_for(page, base - 10, base + 1)
        image = self.shots[k].grey
        r0 = int(self.row(k, page, base - size * 0.6))
        r1 = int(self.row(k, page, base - size * 0.1))
        counts = []
        for x in range(0, 1600):
            counts.append(sum(
                1 for y in range(r0, r1) if abs(image(x, y) - self.paper) > 80
            ))
        tall = max(counts)
        groups = []
        for x, count in enumerate(counts):
            if count >= 0.9 * tall:
                if groups and x == groups[-1][1] + 1:
                    groups[-1][1] = x
                else:
                    groups.append([x, x])
        stem_left = groups[-from_right][0]
        prefetch(face, text)
        x = sum(glyph(face, c)["advance"] for c in text[:index]) * size \
            + glyph(face, text[index])["mid"] * size
        self.left = stem_left - (self.margin + x) * self.per_pt
        return self.left

    def use(self, side):
        self.side = side
        self.shots = self.rights if side == "r" else self.lefts

    def side_for(self, x0, x1):
        """c when x0..x1 (pt from the margin) shows in the c captures,
        else r when it shows there."""
        width = self.lefts[0].grey.width
        if self.left + (self.margin + x1) * self.per_pt < width - 4:
            return "c"
        if self.rights and self.edge - (
                self.page_width - self.margin - x0) * self.per_pt > 4:
            return "r"
        return None

    def col(self, x):
        if self.side == "r":
            return self.edge - (
                self.page_width - self.margin - x
            ) * self.per_pt
        return super().col(x)

    def x_of(self, col):
        if self.side == "r":
            return self.page_width - self.margin - (
                self.edge - col
            ) / self.per_pt
        return super().x_of(col)

    def on(self, x0, x1, read):
        """`read()` in the captures that show x0..x1, or None."""
        side = self.side_for(x0, x1)
        if side is None:
            return None
        self.use(side)
        try:
            return read()
        finally:
            self.use("c")

    def pixel(self, page, x, y, rgb=True):
        """The capture's colour (or grey) at x, y (pt from the page's
        left and top edges)."""
        x_margin = x - self.margin
        side = self.side_for(x_margin, x_margin)
        if side is None:
            return None
        self.use(side)
        try:
            k = self.shot_for(page, y - 0.5, y + 0.5)
            if k is None:
                return None
            col = int(self.col(x_margin))
            row = int(self.row(k, page, y))
            if rgb:
                return [round(v) for v in self.shots[k].colour(col, col, row)]
            return self.shots[k].grey(col, row)
        finally:
            self.use("c")


def scrolled_frame(image, scale):
    """wordink.frame for a window scrolled right: the canvas from the
    ribbon (wordink.frame's note), the paper from the middle row, the
    page's left edge at column -1 (column 0 is page x 0 until
    Doc.anchor)."""
    view = (150 * scale, image.height - 50 * scale)
    return image(5, view[0] - 10), image(5, image.height // 2), -1, None, \
        view


# -- the record -------------------------------------------------------------

ROWS = []
put = t115.put
t115.ROWS = ROWS


def first_token(text):
    parts = text.replace("\t", " ").split()
    return parts[0] if parts else ""


def pdf_span(built, page, token, y, below=4.0):
    """The PDF's span on `page` starting with `token` nearest y."""
    best = None
    for span in built.spans:
        if span[0] != page or not span[6].strip().startswith(token):
            continue
        if abs(span[1] - y) > below:
            continue
        if best is None or abs(span[1] - y) < abs(best[1] - y):
            best = span
    return best


def pdf_margin(parts):
    """The PDF's left margin: the DOCX's in whole millimetres."""
    return round(parts.left / 72 * 25.4) / 25.4 * 72


def read_segment(name, doc, built, parts, line, segment, page, label):
    """One segment's baseline, size and start (see the docstring)."""
    text = segment["text"]
    runs = segment["runs"]
    y = line["y"]
    span = pdf_span(built, page, first_token(text), y)
    pdf_y = span[1] if span else None
    pdf_x = span[2] - pdf_margin(parts) if span else None
    index = next((i for i, c in enumerate(text) if c in GOOD), None)
    digits = text.strip().isdigit()
    if index is None and not digits:
        print(f"{name}: nothing to read in {text!r}")
        return None
    if digits:
        char, size, face = char_run(runs, text.index(text.strip()[0]))
        number = text.strip()
        prefetch(face, number)
        bottom = min(glyph(face, d)["bottom"] for d in number)
        top = max(glyph(face, d)["top"] for d in number)
        x0, x1 = segment["x"] - 3, segment["x"] + segment["width"] + 3
        got = doc.on(x0, x1, lambda: doc.ink(
            page, y - size * 0.95 - 1.0, y + 1.5, x0, x1
        ))
        if got is None:
            print(f"{name}: no ink for {text!r} on page {page}")
            return None
        measured = (got["bottom"] - got["top"]) / (top - bottom)
        base = got["bottom"] + bottom * measured
        x = got["left"] - glyph(face, number[0])["lsb"] * measured
        what = f"{label} number {number}"
        put(name, f"{what} baseline", base, y, pdf_y, page=page)
        put(name, f"{what} size", measured, size, span[4] if span else None,
            axis="pt", page=page, note="ink height over the digits' em")
        put(name, f"{what} x", x, segment["x"], pdf_x, axis="x", page=page)
        return {"base": base, "x": x, "size": measured}
    char, size, face = char_run(runs, index)
    before = advance(split_runs(runs, index))
    prefetch(face, char)
    metrics = glyph(face, char)
    mid = metrics["mid"] * size
    guess = segment["x"] + before + mid
    got = doc.on(guess - 4.0, guess + 3.0, lambda: doc.stem(
        page, y - size * metrics["top"] - 1.5, y + 1.2,
        guess - 4.0, guess + 3.0
    ))
    if got is None:
        print(f"{name}: no stem for {text!r} on page {page}")
        return None
    x = got["left"] - mid - before
    measured = (got["base"] - got["cap"]) / metrics["top"]
    token = first_token(text)
    put(name, f"{label} {token} baseline", got["base"], y, pdf_y, page=page)
    put(name, f"{label} {token} x", x, segment["x"], pdf_x, axis="x",
        page=page, note=f"from {char}'s stem")
    put(name, f"{label} {token} cap size", measured, size,
        span[4] if span else None, axis="pt", page=page,
        note=f"{char}'s stem height over its em top")
    return {"base": got["base"], "x": x, "size": measured}


def furniture(name, doc, built, parts, pages, page_count):
    """Every model furniture line on the read pages."""
    page_info = built.word_rules
    for line in page_info["furniture"]:
        page = line["page"]
        if page not in pages or page not in doc.tops:
            continue
        paragraphs = parts.part(line["kind"], page) or []
        token = first_token(line["text"])
        match = None
        for paragraph in paragraphs:
            pieces = segments(parts, paragraph, page, page_count)
            text = " ".join(piece["text"] for piece in pieces)
            if first_token(text) == token:
                match = pieces
                break
        if match is None:
            print(f"{name}: no DOCX paragraph for {line['text']!r}")
            continue
        for segment in match:
            read_segment(name, doc, built, parts, line, segment, page,
                         line["kind"])


def api(name, doc, built):
    """Word's own values (wordx.py furniture) beside the model's."""
    found = doc.info.get("furniture")
    if not found:
        return
    page = built.word_rules
    setup = found["setup"][0] if found.get("setup") else None
    if setup:
        for key, label in (
                ("top", "top margin"), ("bottom", "bottom margin"),
                ("header", "header distance"),
                ("footer", "footer distance")):
            put(name, f"Word {label}", float(setup[key]), page[key],
                axis="setup")
        put(name, "Word different first page", setup["first_page"],
            str(page["title_page"]).lower(), axis="setup")
    lines = {}
    for line in page["furniture"]:
        lines.setdefault((line["kind"], first_token(line["text"])), line)
    for paragraph in found.get("paragraphs", []):
        kind = paragraph["part"].split()[0]
        top = float(paragraph["top"])
        if top < 0:
            continue
        token = first_token(paragraph["text"])
        line = lines.get((kind, token))
        put(name, f"Word top {paragraph['part']} {token or '(empty)'}",
            top, line["y"] - line["above"] if line else None, axis="api",
            note=f"{paragraph['font']} {paragraph['size']} pt colour "
            f"{colour16(paragraph['colour'])}")


def colour16(text):
    """Word's 16-bit "r,g,b" as hex."""
    try:
        return "".join(
            f"{round(int(v) / 257):02X}" for v in text.split(",")
        )
    except ValueError:
        return text


def rules(name, doc, built, pages):
    """The model's furniture rules: centre, thickness, ends, colour."""
    for rule in built.word_rules.get("furniture_rules", []):
        page = rule["page"]
        if page not in pages or page not in doc.tops:
            continue
        pdf = next((
            stroke for stroke in built.pdf_rules
            if stroke["page"] == page and abs(stroke["y"] - rule["y"]) < 3
        ), None)
        y0, y1 = rule["y"] - 4, rule["y"] + 4
        rows = doc.profile(page, y0, y1, 20.0, 200.0, mode="mean")
        values = [doc.paper + (value or 0) for _, value in rows]
        got = t114.band(values, doc.paper)
        if got is None:
            print(f"{name}: no rule near {rule['y']:.2f} on page {page}")
            continue
        upper, lower, _ = got
        top = y0 + upper / doc.per_pt
        bottom = y0 + lower / doc.per_pt
        centre = (top + bottom) / 2
        label = f"{rule['kind']} rule"
        put(name, f"{label} centre", centre, rule["y"],
            pdf["y"] if pdf else None, page=page)
        put(name, f"{label} thickness", bottom - top, rule["width"],
            pdf["width"] if pdf else None, axis="pt", page=page)
        k, r = doc.capture_row(page, centre)
        image = doc.shots[k].grey
        c0, c1 = int(doc.col(-20)), int(doc.col(200))
        left, _ = t114.ends([image(x, r) for x in range(c0, c1)], doc.paper)
        margin = pdf_margin_of(doc)
        # The model's ends (word.py: 1.55 pt past the text since this
        # reading); the reading itself predicted 0 and the text width.
        start = rule.get("x", 0.0)
        width = built.word_rules["text_width"]
        stop = start + rule["length"] if "length" in rule else width
        if left is not None:
            put(name, f"{label} left end", doc.x_of(c0 + left), start,
                pdf["x0"] - margin if pdf else None, axis="x", page=page)

        def right_end():
            k2, r2 = doc.capture_row(page, centre)
            image2 = doc.shots[k2].grey
            a, b = int(doc.col(width - 150)), int(doc.col(width + 20))
            _, end = t114.ends([image2(x, r2) for x in range(a, b)],
                               doc.paper)
            return None if end is None else doc.x_of(a + end)

        end = doc.on(width - 150, width + 20, right_end)
        if end is not None:
            put(name, f"{label} right end", end, stop,
                pdf["x1"] - margin if pdf else None, axis="x", page=page)
        colour = doc.shots[k].colour(int(doc.col(40)), int(doc.col(160)), r)
        put(name, f"{label} screen colour", [round(v) for v in colour],
            rule["color"], pdf["color"] if pdf else None, axis="colour",
            page=page, note="Word dims header and footer content on screen")


def pdf_margin_of(doc):
    return round(doc.margin / 72 * 25.4) / 25.4 * 72


def body_lines(name, doc, built, tokens):
    """Named body lines: Word's page and baseline against the model's."""
    wpars = {first_token(p["text"]): p for p in doc.info["paragraphs"]}
    face = ("Libertinus Serif", False)
    for token in tokens:
        line = next(
            (l for l in built.word if first_token(l["text"]) == token), None
        )
        wpar = wpars.get(token)
        if line is None or wpar is None:
            print(f"{name}: no line {token}")
            continue
        page = wpar["page"]
        put(name, f"page of {token}", page, line["page"], axis="page",
            page=page)
        if page not in doc.tops:
            continue
        family = re.sub(r"^T113 ", "", wpar.get("font", "")) or face[0]
        line_face = (family, False) if (family, False) in FACES else face
        text = line["text"]
        size = 11.0
        prefetch(line_face, text)
        # The first flat-footed capital in view (p10's window hides the
        # margin's first letters).
        for index, char in enumerate(text):
            if char not in GOOD:
                continue
            before = sum(
                glyph(line_face, c)["advance"] for c in text[:index]
            ) * size
            mid = glyph(line_face, char)["mid"] * size
            x = (line.get("x") or 0.0) + before + mid
            if doc.col(x - 2.0) >= 5:
                break
        guess = wpar["top"] + line["above"]
        got = doc.stem(page, guess - 10, guess + 2.5, x - 2.0, x + 2.5)
        if got is None:
            print(f"{name}: no stem for {token}")
            continue
        pdf = built.pdf_line(line["key"])
        same = line["page"] == page
        put(name, f"body {token} baseline", got["base"],
            line["y"] if same else None,
            pdf["y"] if pdf and pdf["page"] == page else None, page=page,
            note="" if same else f"model page {line['page']}")
        top = glyph(line_face, text[index])["top"]
        put(name, f"body {token} cap size", (got["base"] - got["cap"]) / top,
            size, None, axis="pt", page=page,
            note=f"{text[index]}'s stem height over its em top: the "
            "calibration of the furniture's sizes")


def figure(name, doc, built):
    """p10's Figure 1: Word's page for its picture and caption, the
    caption's baseline (the ink bottom of its flat-footed "HV1 EFH",
    right of the centre: "Figure" has a descender) and HU1's baseline."""
    wpars = doc.info["paragraphs"]
    caption = next(p for p in wpars if "HV1" in p["text"])
    picture = next(
        (p for p in wpars if p["text"].strip() in ("/", "\x01")), None
    )
    line = next(l for l in built.word if "HV1" in l["text"])
    put(name, "page of Figure 1's caption", caption["page"], line["page"],
        axis="page", page=caption["page"])
    if picture is not None:
        put(name, "page of Figure 1's picture", picture["page"], 1,
            axis="page", page=picture["page"],
            note=f"Word's line top {picture['top']}")
    centre = built.word_rules["text_width"] / 2
    y = line["y"]
    got = doc.ink(caption["page"], y - 8.0, y + 1.0, centre + 2.0,
                  centre + 45.0)
    pdf = built.pdf_line(line["key"])
    if got is None:
        print(f"{name}: no caption ink")
        return
    put(name, "Figure 1 caption baseline (HV1 EFH's ink bottom)",
        got["bottom"], y, pdf["y"] if pdf else None, page=caption["page"])
    hu1 = next((
        row for row in ROWS
        if row["doc"] == name and row["what"] == "body HU1 baseline"
    ), None)
    above = next(l for l in built.word if first_token(l["text"]) == "HU1")
    pdf_above = built.pdf_line(above["key"])
    if hu1 is not None:
        put(name, "gap HU1 -> Figure 1 caption", got["bottom"] - hu1["reading"],
            y - above["y"],
            pdf["y"] - pdf_above["y"] if pdf and pdf_above else None,
            page=caption["page"])


# -- pictures ---------------------------------------------------------------

def edges(values, paper):
    """The first and last crossings (index edges) of half the contrast of
    the outer plateau: the first value 5 past the paper, the value 10
    further in as the plateau."""
    ink = [abs(value - paper) for value in values]
    start = next((i for i, v in enumerate(ink) if v > 5), None)
    end = next((i for i in range(len(ink) - 1, -1, -1) if ink[i] > 5), None)
    if start is None or end is None or end - start < 25:
        return None
    first = t113.rise(ink, ink[start + 10] / 2, max(1, start - 3))
    last_level = ink[end - 10] / 2
    last = None
    for index in range(end, len(ink)):
        if ink[index - 1] >= last_level > ink[index]:
            before, after = ink[index - 1], ink[index]
            last = index - 1 + (before - last_level) / (before - after) + 0.5
            break
    return first, last


def picture_word(doc, page, box):
    """The picture's edges in Word's captures, box = (x0, y0, x1, y1) in
    pt (x from the margin, y from the page's top) around it."""
    x0, y0, x1, y1 = box
    middle_x = (x0 + x1) / 2
    rows = doc.profile(page, y0, y1, middle_x - 0.3, middle_x + 0.3,
                       mode="mean")
    column = [doc.paper + (value or 0) for _, value in rows]
    vertical = edges(column, doc.paper)
    k, r = doc.capture_row(page, (y0 + y1) / 2)
    image = doc.shots[k].grey
    c0, c1 = int(doc.col(x0)), int(doc.col(x1))
    horizontal = edges([image(x, r) for x in range(c0, c1)], doc.paper)
    if vertical is None or horizontal is None:
        return None
    return {
        "top": y0 + vertical[0] / doc.per_pt,
        "bottom": y0 + vertical[1] / doc.per_pt,
        "left": doc.x_of(c0 + horizontal[0]),
        "right": doc.x_of(c0 + horizontal[1]),
    }


def pgm(data):
    """A binary PGM's width, height and pixels (comments skipped)."""
    tokens, pos = [], 0
    while len(tokens) < 4:
        while data[pos:pos + 1].isspace():
            pos += 1
        if data[pos:pos + 1] == b"#":
            pos = data.index(b"\n", pos) + 1
            continue
        end = pos
        while not data[end:end + 1].isspace():
            end += 1
        tokens.append(data[pos:end])
        pos = end
    return int(tokens[1]), int(tokens[2]), data[pos + 1:]


def picture_pdf(pdf, page, box, margin, scratch):
    """The same in the PDF rendered at 720 dpi (grey, white paper)."""
    target = scratch / f"{pathlib.Path(pdf).stem}-p{page}.pgm"
    if not target.exists():
        subprocess.run([
            "gs", "-q", "-dNOPAUSE", "-dBATCH", "-dSAFER", "-r720",
            "-sDEVICE=pgmraw", f"-dFirstPage={page}", f"-dLastPage={page}",
            f"-sOutputFile={target}", str(pdf)
        ], check=True, timeout=600)
    width, height, raster = pgm(target.read_bytes())
    per_pt = 10.0

    def at(x, y):
        return raster[y * width + x]

    x0, y0, x1, y1 = box
    middle = int((margin + (x0 + x1) / 2) * per_pt)
    r0, r1 = int(y0 * per_pt), int(y1 * per_pt)
    column = [
        sum(at(middle + d, y) for d in range(-3, 4)) / 7
        for y in range(r0, r1)
    ]
    vertical = edges(column, 255)
    row = int((y0 + y1) / 2 * per_pt)
    c0, c1 = int((margin + x0) * per_pt), int((margin + x1) * per_pt)
    horizontal = edges([at(x, row) for x in range(c0, c1)], 255)
    if vertical is None or horizontal is None:
        return None
    return {
        "top": (r0 + vertical[0]) / per_pt,
        "bottom": (r0 + vertical[1]) / per_pt,
        "left": (c0 + horizontal[0]) / per_pt - margin,
        "right": (c0 + horizontal[1]) / per_pt - margin,
    }


def header_picture(name, doc, built, parts, out, scratch):
    """case-x3's header picture (an inline 113.39 x 28.35 pt picture in a
    centred paragraph whose block starts `w:header` below the top)."""
    page_info = built.word_rules
    height, width = 28.3465, 113.3858
    top = page_info["header"]
    left = (page_info["text_width"] - width) / 2
    box = (left - 8, top - 6, left + width + 8, top + height + 6)
    margin = pdf_margin(parts)
    for page in (1, 2):
        if page not in doc.tops:
            continue
        got = picture_word(doc, page, box)
        pdf = picture_pdf(built.paths["pdf"], page, box, margin, scratch)
        if got is None:
            print(f"{name}: no picture on page {page}")
            continue
        model_edges = {
            "top": top, "bottom": top + height, "left": left,
            "right": left + width,
        }
        for key in ("top", "bottom", "left", "right"):
            put(name, f"header picture {key}", got[key], model_edges[key],
                pdf[key] if pdf else None,
                axis="y" if key in ("top", "bottom") else "x", page=page)
        line = next(
            (l for l in page_info["furniture"]
             if l["page"] == page and l["kind"] == "header"), None
        )
        reading = next((
            row for row in ROWS if row["doc"] == name and row["page"] == page
            and row["what"].startswith("header HI1 baseline")
        ), None)
        if line and reading and pdf:
            span = pdf_span(built, page, "HI1", line["y"])
            put(name, "gap picture bottom -> HI1 baseline",
                reading["reading"] - got["bottom"],
                line["y"] - (top + height),
                span[1] - pdf["bottom"] if span else None, page=page)


# -- page colour ------------------------------------------------------------

SCREEN_COLOUR = (249, 247, 241)


def inward(values):
    """Along a line of greys from outside the page inward: the canvas
    (dark), the 2-px outline (grey 198), then the page. Returns the
    outline's width and the index of the first pixel past it, or None
    when the line does not start on the canvas."""
    if not values or values[0] > 60:
        return None
    start = next((i for i, v in enumerate(values) if v > 150), None)
    if start is None:
        return None
    end = start
    while end + 1 < len(values) and abs(values[end + 1] - 198) <= 8:
        end += 1
    return end - start + 1, end + 1


def edge_scan(doc, page, side, at, depth=40):
    """The page colour's reach at one edge: scans the capture from 15 px
    outside the page's `side` edge inward at `at` (y for left and right,
    x for top and bottom, pt from the page's edges). Returns the outline
    width (px), the first pixel past it (rgb), and the gap (px) from it
    to the first pixel within 4 of the colour Word shows (dimmed, as all
    header content: SCREEN_COLOUR), or None where no capture shows it."""
    height = doc.page_height
    if side in ("left", "right"):
        doc.use("c" if side == "left" else "r")
        try:
            k = doc.shot_for(page, at - 0.5, at + 0.5)
            if k is None:
                return None
            row = int(doc.row(k, page, at))
            if side == "left":
                cols = range(doc.left - 15, doc.left - 15 + depth)
            else:
                cols = range(doc.edge + 15, doc.edge + 15 - depth, -1)
            shot = doc.shots[k]
            points = [(c, row) for c in cols]
        finally:
            doc.use("c")
    else:
        side_of = doc.side_for(at - doc.margin, at - doc.margin)
        if side_of is None:
            return None
        doc.use(side_of)
        try:
            y0, y1 = (-1.5, 2.5) if side == "top" else (height - 2.5,
                                                         height + 1.5)
            k = doc.shot_for(page, y0, y1)
            if k is None:
                return None
            col = int(doc.col(at - doc.margin))
            edge = doc.row(k, page, 0.0 if side == "top" else height)
            if side == "top":
                rows = range(int(edge) - 15, int(edge) - 15 + depth)
            else:
                rows = range(int(edge) + 15, int(edge) + 15 - depth, -1)
            shot = doc.shots[k]
            points = [(col, r) for r in rows]
        finally:
            doc.use("c")
    greys = [shot.grey(c, r) for c, r in points]
    got = inward(greys)
    if got is None:
        return {"greys": greys, "capture": k}
    width, first = got
    colours = [
        [round(v) for v in shot.colour(c, c, r)] for c, r in points
    ]
    gap = next((
        i - first for i in range(first, len(colours))
        if max(abs(a - b) for a, b in zip(colours[i], SCREEN_COLOUR)) <= 4
    ), None)
    return {"outline": width, "first": colours[first], "gap": gap,
            "capture": k, "point": points[first]}


class Stretched:
    """A grey image whose contrast with `paper` is scaled by `factor`
    (wordink.stem needs a peak of 40; light text on the page colour in
    dark mode differs by 27). Stem edges are found at half the peak, so
    the scale leaves them where they are."""

    def __init__(self, image, paper, factor):
        self.image = image
        self.paper = paper
        self.factor = factor
        self.width = image.width
        self.height = image.height

    def __call__(self, x, y):
        return self.paper + (self.image(x, y) - self.paper) * self.factor


def local_paper(doc, page, y):
    """The commonest grey on the row at y between the margin and 60 pt
    into the text column (the picture's or the colour's)."""
    k = doc.shot_for(page, y - 0.5, y + 0.5)
    if k is None:
        return None, None
    row = int(doc.row(k, page, y))
    greys = [
        doc.shots[k].grey(int(doc.col(x / 10)), row) for x in range(600)
    ]
    return max(set(greys), key=greys.count), k


def page_colour(name, doc, built):
    """t116-bg: the page colour picture's reach, the background picture
    above it and the text above both (see the docstring)."""
    height = built.word_rules["height"]
    width = built.word_rules["width"]
    doc.page_height = height
    probes = []
    for page in (1, 2):
        if page not in doc.tops:
            continue
        for y in (200.0, 450.0, 700.0, height - 5.0):
            probes.append((page, "left", y))
            probes.append((page, "right", y))
        for x in (5.0, 300.0, width - 5.0):
            probes.append((page, "top", x))
            probes.append((page, "bottom", x))
    for page, side, at in probes:
        got = edge_scan(doc, page, side, at)
        if got is None:
            continue
        where = f"{side} edge {'y' if side in ('left', 'right') else 'x'} " \
            f"{at:.0f}"
        if "outline" not in got:
            put(name, f"page colour at the {where}", None, 0.0, None,
                axis="pt", page=page,
                note=f"c/r{got['capture']}: no canvas then outline: "
                f"{got['greys'][:24]}")
            continue
        gap = got["gap"] / doc.per_pt if got["gap"] is not None else None
        seen = "" if gap is not None else "; the page colour not reached " \
            "within 2.5 pt: the background picture covers this edge"
        put(name, f"page colour's gap inside the outline, {where}", gap,
            0.0, None, axis="pt", page=page,
            note=f"first pixel past the {got['outline']}-px outline "
            f"{got['first']} (#f3eee0 dimmed as header content shows "
            f"{list(SCREEN_COLOUR)}); capture {got['capture']} at "
            f"{got['point']}{seen}")
    if 1 in doc.tops:
        inside = doc.pixel(1, 300.0, 400.0)
        put(name, "screen colour inside x 300 y 400", inside,
            [243, 238, 224], None, axis="colour", page=1,
            note=f"#f3eee0 dimmed toward white as header content: "
            f"{list(SCREEN_COLOUR)}")
        inside = doc.pixel(1, 300.0, 60.0)
        put(name, "screen colour inside the background picture", inside,
            [40, 70, 110], None, axis="colour", page=1,
            note="logo.png's inner box, dimmed; its border (230, 232, 236)")
        for x in (5.0, 300.0, width - 5.0):
            reds = [
                (tenth, doc.pixel(1, x, tenth / 10)) for tenth in
                range(1400, 1600)
            ]
            edge = next((
                tenth for tenth, got in reds
                if got is not None and got[0] >= 246
            ), None)
            put(name, f"background picture bottom at x {x:.0f}",
                edge / 10 if edge else None, 1890078 / 12700, None, page=1,
                note="the first row whose red is the page colour's (249 "
                "on screen) under the logo's border (243): dimmed both")
        top = edge_scan(doc, 1, "top", 300.0)
        if top and "first" in top:
            put(name, "screen colour at page 1's top edge (under the "
                "outline)", top["first"], [230, 232, 236], None,
                axis="colour", page=1,
                note="the logo's border, dimmed: the background picture "
                "covers the page colour there")
    face = ("Libertinus Serif", False)
    prefetch(face, "WE")
    for token in ("WA1", "WB1", "WC1"):
        line = next(
            (l for l in built.word if first_token(l["text"]) == token), None
        )
        if line is None or line["page"] not in doc.tops:
            continue
        page, y = line["page"], line["y"]
        local, k = local_paper(doc, page, y - 10)
        text = f"{token} EFH"
        before = sum(glyph(face, c)["advance"] for c in text[:4]) * 11
        x = before + glyph(face, "E")["mid"] * 11
        saved = doc.paper
        greys = [shot.grey for shot in doc.shots]
        doc.paper = local
        for shot in doc.shots:
            shot.grey = Stretched(shot.grey, local, 3)
        try:
            got = doc.stem(page, y - 9, y + 2.5, x - 2.0, x + 2.5)
            ink = None
            if got:
                kk = got["capture"]
                ink = greys[kk](
                    int(doc.col(got["left"] + 0.3)),
                    int(doc.row(kk, page, y - 3))
                )
        finally:
            doc.paper = saved
            for shot, grey in zip(doc.shots, greys):
                shot.grey = grey
        pdf = built.pdf_line(line["key"])
        over = "picture" if local is not None and local < 200 else \
            "page colour"
        put(name, f"body {token} baseline over the {over}",
            got["base"] if got else None, y, pdf["y"] if pdf else None,
            page=page, note=f"text grey {ink} over local grey {local} "
            "(dark mode shows the text light; contrast stretched x3)"
            if got else f"no stem (local grey {local})")


# -- main -------------------------------------------------------------------

SETS = {
    "case-w": {"body": ["WA1", "WB1", "WC1", "WD1"]},
    "case-x": {"body": ["WA1", "WC1"]},
    "case-x2": {"body": ["WA1", "WC1"]},
    "case-x2-s1": {"body": ["WA1"]},
    "case-x3": {"body": ["WA1", "WC1"], "picture": True},
    "case-x4": {"body": ["WA1", "WC1"]},
    "case-z": {"body": ["WA1", "WB1", "WC1"]},
    "t116-fillz": {"body": ["HA24", "HA25", "HA26"]},
    "t116-tall": {"body": ["HA24", "HA25", "HA26"]},
    "p10": {"body": ["HU1"], "figure": True},
    "t116-bg": {"colour": True},
}


def read(name, out, xfmt, scratch):
    source_dir = HERE if name.startswith("t116-") else ROOT / "tests" / "xfmt"
    built = model.Built(xfmt, source_dir)
    docx = built.paths["docx"]
    parts = Parts(docx)
    Doc.plain_scroll = name == "t116-bg"
    doc = Doc(out, docx, parts.width)
    if doc.plain_scroll:
        put(name, "page 2's top less page 1's (px)",
            doc.tops[2] - doc.tops[1], t115.PAGE_PITCH, axis="check",
            note="the scroll check's stand-in on a coloured page")
        span = doc.unclip_end()
        if span:
            put(name, "page 1's span between its outlines' outer rows",
                (span[1] - span[0] + 1) / doc.per_pt,
                built.word_rules["height"], None, axis="pt", page=1,
                note=f"rows {span[0]}..{span[1]} (doc px): the 2-px "
                "outline lies on the page's outermost pixels")
    print(f"== {name}: tops {doc.tops}, scroll check {doc.scroll} px, "
          f"clipped {doc.clipped}, right outline {doc.edge}")
    put(name, "scroll check (best shift less expected, px)", doc.scroll, 0,
        axis="check", note="; ".join(
            f"c{k} moved {shift} px (the document's end)"
            for k, shift in doc.clipped.items()
        ))
    if doc.scrolled:
        line = next(
            l for l in built.word if l["page"] == 1
            and l["style"] in BODY_STYLES and not l.get("x")
        )
        if name == "p10":
            # "HA1 EFH": its start is out of view; E's stem is the fourth
            # from the right (H's two, F's, E's).
            doc.anchor_stem(1, line["y"], 11.0, ("Source Sans 3", False),
                            line["text"], 4, 4)
            how = "E's stem (the fourth from the line's right end)"
        else:
            doc.anchor(1, line["y"], 11.0, ("Libertinus Serif", False),
                       line["text"][0])
            how = "its first ink less the lsb"
        put(name, "window scrolled right: x placed by", line["text"], None,
            axis="check", note=f"{how} at the margin: x readings here are "
            "relative to the body's text start")
    setting = SETS.get(name, {})
    # Pages 1 and 2 are read; a later page's top alone is not.
    pages = [page for page in sorted(doc.tops) if page <= 2]
    page_count = max(
        [p["page"] for p in doc.info["paragraphs"]] + [1]
    )
    api(name, doc, built)
    if setting.get("colour"):
        page_colour(name, doc, built)
    else:
        furniture(name, doc, built, parts, pages, page_count)
        rules(name, doc, built, pages)
        body_lines(name, doc, built, setting.get("body", []))
    if setting.get("picture"):
        header_picture(name, doc, built, parts, out, scratch)
    if setting.get("figure"):
        figure(name, doc, built)
    return {
        "name": name, "copy": doc.info["name"], "word": doc.info["word"],
        "zoom": doc.info["zoom"], "scale": doc.info["scale"],
        "tops": {str(k): v for k, v in doc.tops.items()},
        "right outline": doc.edge,
        "pages": {
            first_token(p["text"]): p["page"]
            for p in doc.info["paragraphs"]
        },
        "furniture": doc.info.get("furniture"),
        "furniture_updated": doc.info.get("furniture_updated"),
    }


def main():
    args = sys.argv[1:]
    target = pathlib.Path(args.pop(0))
    date = ""
    if args and args[0] == "--date":
        date = args[1]
        args = args[2:]
    scratch = pathlib.Path(subprocess.run(
        ["mktemp", "-d"], capture_output=True, text=True, check=True
    ).stdout.strip())
    docs = []
    for i in range(0, len(args), 3):
        docs.append(read(*args[i:i + 3], scratch))
    for row in ROWS:
        flag = " FLAG " + ",".join(row["flag"]) if row.get("flag") else ""
        print(
            f"{row['doc']:<11} p{row['page']} {row['what']:<44} "
            f"{row['reading']!s:>9} m {row['model']!s:>9} "
            f"pdf {row['pdf']!s:>9} {row.get('minus_model', '')!s:>7} "
            f"{row.get('minus_pdf', '')!s:>7}{flag} {row['note']}"
        )
    target.write_text(json.dumps(
        {"date": date, "documents": docs, "readings": ROWS},
        indent=1, ensure_ascii=False
    ) + "\n")


if __name__ == "__main__":
    main()
