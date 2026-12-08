"""Read T113's probes out of wordx.py's captures (page 1) and write each
reading next to its prediction (readings.json).

For every paragraph Word lists, paired with the DOCX's paragraph and
scripts/xfmt/word.py's line by its text, the script finds the left stem of
the first flat-footed capital (B D E F H I K L M N P R T, else a 1) at
the x the DOCX gives it (the text start plus the advances before it, in
the run's own font and size, glyphbox.swift), and reads the baseline (the
stem's lower end) and the text start (the stem's left edge less the
characters before it and the glyph's `mid`). Rows are compared with the
model (scripts/xfmt/word.py) and, gap by gap, with the Word, PDF and
HTML (screen after c) columns of tests/xfmt/expected/<case>.txt.

The code's own readings (T113, C14, C15, C20, C21):
- each code box's top and bottom (a column 4 pt left of its text, red
  channel: the dark page's paper 34, the box 48, the highlight 64) and
  its left and right edges (a row in its top padding; the right edge in
  the r captures, scrolled fully right, placed by the page's right
  outline at 595.3 pt). Word's prediction: borders w:space + w:sz / 8
  above the first line's top and below the last line's bottom, and the
  left and right borders WORD_BORDER_OFFSET (src/docx/design.rs) further
  out than w:space, their strokes further still; the PDF's and HTML's
  box: the same height, the column's width (0 to the text width) less
  the indent of a list item or quote;
- a highlighted line's bar: its top and bottom against the line's box,
  its ends against the box's;
- line numbers: the digit's ink with its side bearings, against its
  origin (the first line's indent + 2 ch) and its advance edge (+ 3 ch);
- inline code: the shading's band (a column between its first two
  glyphs, a row below the baseline) against the line's tallest ascent
  and descent (`top_pred`, `bottom_pred`) and the run's own
  (`top_run`, `bottom_run`), and its advances;
- a callout's bar: its edges (the columns inked on every row of a line)
  and its ends (walked along a column at its middle, in colour, so that
  two bars that join part at their colours) against the first line's
  top and the last line's bottom (`*_pred`, C21's Word), HTML's and the
  PDF's 9.35 pt further (`*_html`), and the rule the readings follow
  (`*_space`: the title's space before beyond the previous paragraph's
  space after, the last paragraph's whole space after), which flags a
  difference (the first reading flagged against `*_pred`; writer has
  since spaced callouts so that `*_space` is `*_html` beside a
  paragraph, design.md exception 23);
- an error output's rule: its edges.

x is in pt from the left margin, y in pt from the page's top edge; the
page's left edge is the first paper column right of its outline, its top
the first paper row below it. A flag is a difference over 0.5 pt in x or
0.3 pt in y.

usage: read.py <readings.json> [--date D] <name> <read dir> <in.docx> ..."""
import datetime
import json
import pathlib
import re
import subprocess
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(HERE.parent / "tools"))
sys.path.insert(0, str(ROOT / "scripts" / "xfmt"))
import metrics  # noqa: E402
import word  # noqa: E402
import wordink  # noqa: E402

FONTS = ROOT / "vendor" / "typst-assets" / "files" / "fonts"
# The math reading the first reading did not take (README, "T113 Word
# record"); the second reading's is t113/read2.py's.
MATH = {
    "probe": "case-m",
    "read": False,
    "note": (
        "Word 16.115.2 quit (osascript: Connection is invalid, -609) "
        "while opening case-m's scratch copy with New Computer Modern "
        "Math's Book face embedded under its installed name "
        "(NewComputerModernMath, as m:mathFont names it, beside "
        "Libertinus Serif and DejaVu Sans Mono). Under the task's stop "
        "rule Word was not opened again: the copy naming no embedded "
        "math font (what Word substitutes) and the Cambria Math copy "
        "(t113/mathfont.py) were not read. writer embeds no math font, "
        "so the crash is the probe's."
    ),
}
EXPECTED = ROOT / "tests" / "xfmt" / "expected"
GLYPHBOX = HERE.parent / "tools" / "glyphbox.swift"
OFFSET = float(re.search(
    r"const WORD_BORDER_OFFSET: Pt = Pt\(([\d.]+)\);",
    (ROOT / "src" / "docx" / "design.rs").read_text()
)[1])
# p7's Source Sans 3 is the installed one (Word used it: p7's copy
# embeds DejaVu Sans Mono only).
USER_FONTS = pathlib.Path.home() / "Library" / "Fonts"
FACES = {
    ("libertinus serif", False, False): FONTS / "LibertinusSerif-Regular.otf",
    ("libertinus serif", True, False): FONTS / "LibertinusSerif-Bold.otf",
    ("libertinus serif", False, True): FONTS / "LibertinusSerif-Italic.otf",
    ("libertinus serif", True, True): FONTS / "LibertinusSerif-BoldItalic.otf",
    ("dejavu sans mono", False, False): FONTS / "DejaVuSansMono.ttf",
    ("dejavu sans mono", True, False): FONTS / "DejaVuSansMono-Bold.ttf",
    ("dejavu sans mono", False, True): FONTS / "DejaVuSansMono-Oblique.ttf",
    ("dejavu sans mono", True, True): FONTS / "DejaVuSansMono-BoldOblique.ttf",
    ("source sans 3", False, False): USER_FONTS / "SourceSans3-Regular.ttf",
    ("source sans 3", True, False): USER_FONTS / "SourceSans3-Bold.ttf",
    ("source sans 3", False, True): USER_FONTS / "SourceSans3-Italic.ttf",
}
GOOD = "BDEFHIKLMNPRT"
CODE = ("SourceCode", "CellOutput")
HIGHLIGHT = "FFF0B3"
PAGE_WIDTH = 595.3
CLICK = 12.0
X_FLAG = 0.5
Y_FLAG = 0.3
# HTML's and the PDF's callout bar runs a padding (0.85 em) past the
# first line's top and the last line's bottom (C21).
CALLOUT_PAD = 9.35
# A body line's depth below its baseline and a code line's height and
# depth (word.py's model: (L / 240) s z less A z).
BODY_BELOW = 337 / 240 * 1.14 * 11 - 0.894 * 11
CODE_PITCH = 309 / 240 * 1.1640625 * 9.5
CODE_ABOVE = 0.92822265625 * 9.5


def key(text):
    return " ".join(text.replace("\xa0", " ").split())


# -- glyphs -----------------------------------------------------------------

GLYPHS = {}


def glyphs(face, chars):
    """advance, lsb, rsb and mid (em) of each of `chars` in `face`."""
    table = GLYPHS.setdefault(face, {})
    missing = "".join(sorted(set(chars) - set(table)))
    if not missing:
        return table
    answer = subprocess.run(
        ["swift", str(GLYPHBOX), str(FACES[face]), missing],
        capture_output=True, text=True, check=True, timeout=600
    ).stdout
    pattern = (
        r"U\+([0-9A-F]+) .*?advance ([-\d.]+) lsb ([-\d.]+) "
        r"rsb ([-\d.]+) bottom [-\d.]+ top [-\d.]+ mid ([-\d.]+)"
    )
    for found in re.finditer(pattern, answer):
        values = [float(found[n]) for n in range(2, 6)]
        table[chr(int(found[1], 16))] = values
    for char in missing:
        table.setdefault(char, None)
    return table


# -- the DOCX ---------------------------------------------------------------

def twips(text):
    return int(text) / 20


def first(pattern, *xmls):
    for xml in xmls:
        found = re.search(pattern, xml or "", flags=re.S)
        if found:
            return found
    return None


class Styles:
    def __init__(self, archive):
        xml = archive.read("word/styles.xml").decode()
        self.default = re.search(
            r"<w:rPrDefault>.*?</w:rPrDefault>", xml, flags=re.S
        )[0]
        found = re.search(r"<w:pPrDefault>.*?</w:pPrDefault>", xml, re.S)
        self.default_ppr = found[0] if found else ""
        self.table = {}
        for found in re.finditer(
            r'<w:style [^>]*w:styleId="([^"]+)".*?</w:style>', xml,
            flags=re.S
        ):
            based = re.search(r'<w:basedOn w:val="([^"]+)"', found[0])
            ppr = re.search(r"<w:pPr>.*?</w:pPr>", found[0], flags=re.S)
            rpr = re.search(r"<w:rPr>.*?</w:rPr>", found[0], flags=re.S)
            self.table[found[1]] = {
                "based": based[1] if based else None,
                "ppr": ppr[0] if ppr else "",
                "rpr": rpr[0] if rpr else "",
            }

    def chain(self, sid, part):
        result = []
        while sid in self.table:
            result.append(self.table[sid][part])
            sid = self.table[sid]["based"]
        return result


def toggle(name, xmls):
    """A run property such as w:b from the first of `xmls` naming it."""
    for xml in xmls:
        found = re.search(rf'<w:{name}(?: w:val="(\w+)")?/>', xml or "")
        if found:
            return found[1] not in ("0", "false")
    return False


def border(side, xmls):
    """w:space, width (pt) and colour of the first `side` border."""
    for xml in xmls:
        found = re.search(
            rf"<w:pBdr>(?:(?!</w:pBdr>).)*<w:{side} ([^>]*)/>", xml or "",
            flags=re.S
        )
        if found:
            attrs = dict(re.findall(r'w:(\w+)="([^"]*)"', found[1]))
            if attrs.get("val") in ("nil", "none"):
                return None
            return {
                "space": float(attrs.get("space", 0)),
                "width": int(attrs.get("sz", 0)) / 8,
                "color": attrs.get("color", ""),
            }
    return None


def paragraphs(docx):
    """Every paragraph with text: its style, indents, borders, shading,
    justification, whether it sits in a table, and its characters with
    their face and size."""
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode()
        styles = Styles(archive)
        numbering = archive.read("word/numbering.xml").decode() \
            if "word/numbering.xml" in archive.namelist() else ""
    abstract = {
        found[1]: found[0] for found in re.finditer(
            r'<w:abstractNum w:abstractNumId="(\d+)".*?</w:abstractNum>',
            numbering, flags=re.S
        )
    }
    nums = dict(re.findall(
        r'<w:num w:numId="(\d+)"><w:abstractNumId w:val="(\d+)"/>',
        numbering
    ))
    body = document.split("<w:body>", 1)[1]
    tables = [
        found.span() for found in re.finditer(
            r"<w:tbl>.*?</w:tbl>", body, flags=re.S
        )
    ]
    result = []
    for found in re.finditer(r"<w:p[ >].*?</w:p>", body, flags=re.S):
        chunk = found[0]
        ppr = re.search(r"<w:pPr>.*?</w:pPr>", chunk, flags=re.S)
        ppr = ppr[0] if ppr else ""
        style = re.search(r'<w:pStyle w:val="([^"]+)"', ppr)
        sid = style[1] if style else "Normal"
        pchain = [ppr] + styles.chain(sid, "ppr")
        level = re.search(
            r'<w:ilvl w:val="(\d)"/><w:numId w:val="(\d+)"', ppr
        )
        level_xml = ""
        if level and level[2] in nums:
            level_xml = re.search(
                rf'<w:lvl w:ilvl="{level[1]}">.*?</w:lvl>',
                abstract[nums[level[2]]], flags=re.S
            )[0]
        ind = {}
        for name in ("left", "right", "hanging", "firstLine"):
            got = first(
                rf'<w:ind [^>]*w:{name}="(\d+)"', ppr, level_xml,
                *pchain[1:]
            )
            ind[name] = twips(got[1]) if got else 0.0
        jc = first(r'<w:jc w:val="(\w+)"', *pchain)
        spacing = {}
        for name in ("before", "after"):
            got = first(
                rf'<w:spacing [^>]*w:{name}="(\d+)"', *pchain,
                styles.default_ppr
            )
            spacing[name] = twips(got[1]) if got else 0.0
        shd = first(r'<w:shd [^>]*w:fill="(\w+)"', *pchain)
        chars = []
        runs = re.findall(r"<w:r>.*?</w:r>|<w:r .*?</w:r>", chunk, re.S)
        for run in runs:
            rpr = re.search(r"<w:rPr>.*?</w:rPr>", run, flags=re.S)
            rpr = rpr[0] if rpr else ""
            rstyle = re.search(r'<w:rStyle w:val="([^"]+)"', rpr)
            rchain = [rpr] + (
                styles.chain(rstyle[1], "rpr") if rstyle else []
            ) + styles.chain(sid, "rpr") + [styles.default]
            font = first(r'<w:rFonts [^>]*w:ascii="([^"]+)"', *rchain)
            size = first(r'<w:sz w:val="(\d+)"', *rchain)
            face = (
                font[1].lower(), toggle("b", rchain), toggle("i", rchain)
            )
            text = "".join(
                "\t" if piece.startswith("<w:tab") else
                re.sub(r"<[^>]+>", "", piece)
                for piece in re.findall(
                    r"<w:t(?: [^>]*)?>[^<]*</w:t>|<w:tab/>", run
                )
            )
            text = text.replace("&quot;", '"').replace("&apos;", "'")
            text = text.replace("&lt;", "<").replace("&gt;", ">")
            text = text.replace("&amp;", "&")
            for char in text:
                chars.append({
                    "char": char, "face": face, "size": int(size[1]) / 2,
                    "rstyle": rstyle[1] if rstyle else "",
                })
        text = "".join(char["char"] for char in chars)
        result.append({
            "text": text, "key": key(text), "style": sid, "ind": ind,
            "jc": jc[1] if jc else "left", "spacing": spacing,
            "shd": shd[1] if shd else "",
            "list": bool(level),
            "table": any(a <= found.start() < b for a, b in tables),
            "borders": {
                side: border(side, pchain)
                for side in ("top", "left", "bottom", "right")
            },
            "chars": chars,
        })
    # The space after of the paragraph before and the space before of the
    # one after, empty paragraphs (a rule) included.
    for index, paragraph in enumerate(result):
        before = result[index - 1] if index else None
        after = result[index + 1] if index + 1 < len(result) else None
        paragraph["prev_after"] = before["spacing"]["after"] if before \
            else 0.0
        paragraph["next_before"] = after["spacing"]["before"] if after \
            else 0.0
    return [paragraph for paragraph in result if paragraph["text"].strip()]


def layout(paragraph, text_width):
    """x (pt from the margin) of each character, from the paragraph's
    indents, tabs (a hanging indent's tab ends at w:left) and centring.
    A list item's text follows its label's tab, at w:left."""
    ind = paragraph["ind"]
    x = ind["left"] - ind["hanging"] + ind["firstLine"]
    if paragraph["list"] and ind["hanging"]:
        x = ind["left"]
    result = []
    for char in paragraph["chars"]:
        table = glyphs(char["face"], char["char"])
        values = table.get(char["char"])
        if char["char"] == "\t":
            x = ind["left"] if ind["hanging"] and x < ind["left"] else x
            result.append(x)
            continue
        result.append(x)
        x += (values[0] if values else 0.5) * char["size"]
    if paragraph["jc"] == "center":
        available = text_width - ind["left"] - ind["right"]
        shift = ind["left"] + (available - (x - ind["left"])) / 2
        result = [value - ind["left"] + shift for value in result]
    return result


# -- captures ---------------------------------------------------------------

class Capture:
    """One capture in grey (Word's own conversion, wordcap.py) and, for
    the code's fills, in its red channel."""

    def __init__(self, path):
        self.path = path
        self.grey = wordink.Image(path)
        self._red = None
        self._rgb = None

    @property
    def red(self):
        if self._red is None:
            raw = subprocess.run(
                [
                    "magick", str(self.path), "-channel", "R", "-separate",
                    "-depth", "8", "gray:-"
                ],
                capture_output=True, check=True
            ).stdout
            image = wordink.Image.__new__(wordink.Image)
            image.width, image.height = self.grey.width, self.grey.height
            image.raw = raw
            self._red = image
        return self._red

    def colour(self, x0, x1, y):
        """The mean (r, g, b) of columns x0..x1 on row y."""
        if self._rgb is None:
            self._rgb = subprocess.run(
                ["magick", str(self.path), "-depth", "8", "rgb:-"],
                capture_output=True, check=True
            ).stdout
        width = self.grey.width
        total = [0, 0, 0]
        for x in range(x0, x1 + 1):
            at = 3 * (y * width + x)
            for channel in range(3):
                total[channel] += self._rgb[at + channel]
        return [value / (x1 - x0 + 1) for value in total]


def outline_right(image):
    """The column of the page's right outline (r captures)."""
    middle = image.height // 2
    background = image(image.width - 40, middle)
    for x in range(image.width - 40, 0, -1):
        if image(x, middle) - background > 100:
            return x
    return None


def mean_rows(image, x0, x1, y0, y1):
    """The mean of columns x0..x1 (px) on each row y0..y1."""
    return [
        sum(image(x, y) for x in range(x0, x1 + 1)) / (x1 - x0 + 1)
        for y in range(y0, y1 + 1)
    ]


def mean_columns(image, x0, x1, y0, y1):
    return [
        sum(image(x, y) for y in range(y0, y1 + 1)) / (y1 - y0 + 1)
        for x in range(x0, x1 + 1)
    ]


def rise(values, level, start=0):
    """Fractional index (pixel edges) where `values` first rises through
    `level` at or after `start`."""
    for index in range(max(1, start), len(values)):
        before, after = values[index - 1], values[index]
        if before < level <= after:
            return index - 1 + (level - before) / (after - before) + 0.5
    return None


def fall(values, level, start=0):
    flipped = [-value for value in values]
    return rise(flipped, -level, start)


def last_fall(values, level):
    """Where `values` last falls through `level`."""
    found = None
    for index in range(1, len(values)):
        before, after = values[index - 1], values[index]
        if before >= level > after:
            found = index - 1 + (before - level) / (before - after) + 0.5
    return found


def leave(values, start, step, level, tolerance):
    """From index `start`, walk by `step` while values stay within
    `tolerance` of `level`; the fractional pixel edge where they leave."""
    index = start
    while 0 <= index + step < len(values):
        after = values[index + step]
        if abs(after - level) > tolerance:
            target = level + tolerance * (1 if after > level else -1)
            before = values[index]
            part = (target - before) / (after - before)
            edge = index + step * part + 0.5
            return edge
        index += step
    return None


def captures(out, prefix):
    """c0.png, c1.png, ... (or r0.png, ...) in order."""
    paths = [
        path for path in out.glob(f"{prefix}*.png")
        if re.fullmatch(rf"{prefix}\d+", path.stem)
    ]
    paths.sort(key=lambda path: int(path.stem[1:]))
    return [Capture(path) for path in paths]


class Reader:
    def __init__(self, out, docx, page=1):
        self.out = out
        self.docx = docx
        self.page = page
        self.info = json.loads((out / "word.json").read_text())
        self.params = json.loads((out / "params.json").read_text())
        self.per_pt = self.params["zoom"] / 100 * self.params["scale"]
        self.step_px = self.params["step"] * CLICK * self.per_pt
        self.margin, _ = wordink.geometry(docx)
        self.shots = captures(out, "c")
        self.rights = captures(out, "r")
        image = self.shots[0].grey
        self.background, self.paper, outline, top, self.view = \
            wordink.frame(image, self.params["scale"])
        # The paper starts a pixel past each outline.
        self.left = outline + 1
        self.paper_red = self.shots[0].red(self.left + 40, image.height // 2)
        # The page's top in the capture that first shows it (the anchor);
        # the others are placed by the expected scroll, then refined by
        # the lines they share (read_lines).
        if page == 1:
            self.anchor, first = 0, top + 1
        else:
            self.anchor, first = self.next_page_top()
        self.tops = [
            first + (self.anchor - number) * self.step_px
            for number in range(len(self.shots))
        ]

    def next_page_top(self):
        """Page 2's top (T113's second reading, case-n2): the first
        capture after the first whose probe column (12 px into the page)
        runs from paper through the canvas between the pages back to
        paper; the first paper row below that canvas."""
        probe = self.left + 12
        for number in range(1, len(self.shots)):
            image = self.shots[number].grey
            rows = [
                abs(image(probe, y) - self.background) <= 4
                for y in range(self.view[0], self.view[1])
            ]
            run = 0
            for index, canvas in enumerate(rows):
                if canvas:
                    run += 1
                    continue
                if run >= 5:
                    y = self.view[0] + index
                    edge = abs(image(probe, y) - self.paper) > 20
                    return number, y + 1 if edge else y
                run = 0
        raise SystemExit("no capture shows the next page's top")

    def px_x(self, x):
        return self.left + (self.margin + x) * self.per_pt

    def x_of(self, px):
        return (px - self.left) / self.per_pt - self.margin

    def px_y(self, number, y):
        return self.tops[number] + y * self.per_pt

    def y_of(self, number, px):
        return (px - self.tops[number]) / self.per_pt

    def visible(self, number, y0, y1):
        view = self.view
        return (
            self.px_y(number, y0) > view[0] + 2
            and self.px_y(number, y1) < view[1] - 2
        )

    def capture_for(self, y0, y1):
        """The first capture showing y0..y1 (pt)."""
        for number in range(len(self.shots)):
            if number < len(self.tops) and self.visible(number, y0, y1):
                return number
        return None


def stem_target(paragraph, xs):
    """Index of the character whose left stem the reading uses."""
    text = paragraph["text"]
    for index, char in enumerate(text):
        if char in GOOD:
            return index
    for index, char in enumerate(text):
        if char == "1":
            return index
    return None


def read_lines(reader, pairs, text_width):
    """Baseline and text start of each paired paragraph on page 1."""
    found = {}
    for number, shot in enumerate(reader.shots):
        if number > reader.anchor:
            # Placed from the capture before, as refined.
            reader.tops[number] = reader.tops[number - 1] - reader.step_px
        shared = []
        for index, (wpar, dpar, line) in enumerate(pairs):
            xs = layout(dpar, text_width)
            target = stem_target(dpar, xs)
            if target is None:
                continue
            char = dpar["chars"][target]
            values = glyphs(char["face"], char["char"])[char["char"]]
            stem_x = xs[target] + values[3] * char["size"]
            if dpar["table"]:
                stem_x += wpar["left"] - reader.margin - xs[0]
            alone = not dpar["text"][:target].strip()
            wide = dpar["table"] or dpar["jc"] == "center"
            reach = (3, 5) if alone or wide else (1.6, 1.8)
            above = line["above"] if line else char["size"]
            y = wpar["top"]
            box = (
                reader.px_x(stem_x - reach[0]),
                reader.px_x(stem_x + reach[1]),
                reader.px_y(number, y - 3),
                reader.px_y(number, y + above + 2.5),
            )
            if not reader.visible(number, y - 3, y + above + 2.5):
                continue
            got = wordink.stem(shot.grey, reader.paper, *box)
            if got is None:
                continue
            got["capture"] = number
            if index in found:
                shared.append(
                    got["base"] - found[index]["base_px"]
                    - reader.tops[number] + found[index]["top_px"]
                )
                continue
            found[index] = dict(
                got, base_px=got["base"], top_px=reader.tops[number],
                char=char["char"], mid=values[3] * char["size"],
                char_x=stem_x - values[3] * char["size"],
                start=xs[0] + stem_x - values[3] * char["size"]
                - xs[target]
            )
        if shared and number > reader.anchor:
            shift = sum(shared) / len(shared)
            reader.tops[number] += shift
            for line in found.values():
                if line["capture"] == number:
                    line["top_px"] = reader.tops[number]
    return found


# -- the expected tables ----------------------------------------------------

def expected_rows(name):
    path = EXPECTED / f"{name}.txt"
    if not path.exists():
        return []
    rows = []
    for text in path.read_text().splitlines():
        found = re.match(
            r"\s*([-\d.]+)\s+([-\d.]+)\s+([-\d.]+)\s+([-\d.]+)\s+"
            r"([-\d.]+)\s+\S+\s+(.*)$", text
        )
        if not found or "→" not in found[6]:
            continue
        label = re.sub(r" \([^()]*\)$", "", found[6])
        source, target = label.split(" → ")

        def strip(part):
            return re.sub(r"^(?:•|◦|‣|\d+\.)\s+", "", part)

        value = lambda n: None if found[n] == "-" else float(found[n])  # noqa
        rows.append({
            "from": key(strip(source)), "to": key(strip(target)),
            "word": value(1), "pdf": value(2), "html": value(4),
        })
    return rows


# -- one document -----------------------------------------------------------

def document(name, out, docx, page=1):
    reader = Reader(out, docx, page)
    fonts = metrics.lookup(word.families(docx), [str(FONTS)])
    geometry, model_lines = word.model(docx, fonts)
    text_width = geometry["text_width"]
    model_lines = [
        line for line in model_lines
        if line["text"].strip() and line["page"] == page
    ]
    docx_pars = paragraphs(docx)
    words = [
        p for p in reader.info["paragraphs"]
        if p["page"] == page and p["text"].strip()
    ]
    pairs = []
    at_docx = 0
    at_model = 0
    for wpar in words:
        wkey = key(wpar["text"])
        dpar = next(
            (
                (n, p) for n, p in enumerate(docx_pars)
                if n >= at_docx and p["key"] == wkey
            ), None
        )
        if dpar is None:
            continue
        at_docx = dpar[0] + 1
        line = None
        if not dpar[1]["table"]:
            for n in range(at_model, len(model_lines)):
                if key(model_lines[n]["text"]) == wkey:
                    line = model_lines[n]
                    at_model = n + 1
                    break
        pairs.append((wpar, dpar[1], line))
    found = read_lines(reader, pairs, text_width)
    lines = []
    flags = []
    for index, (wpar, dpar, line) in enumerate(pairs):
        entry = {
            "text": key(wpar["text"]), "style": dpar["style"],
            "q_top": wpar["top"],
        }
        got = found.get(index)
        if line and line["anchored"]:
            entry["model"] = line["y"]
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
        heading = dpar["style"].startswith("Heading")
        if not dpar["table"] and dpar["jc"] != "center" and not heading:
            # The read character's origin (its stem's left edge less its
            # `mid`) against the DOCX's x for it. A heading's x is not
            # read: the stem search is sized for the 11 pt body (T112).
            entry["char"] = got["char"]
            entry["char_x"] = reader.x_of(got["left"]) - got["mid"]
            entry["char_x_pred"] = got["char_x"]
        lines.append(entry)
    # The x offset: the first paragraph's character is where its advances
    # from the margin put it.
    offset = lines[0]["char_x"] - lines[0]["char_x_pred"]
    for entry in lines:
        if "char_x" in entry:
            entry["char_x"] -= offset
            diff = entry["char_x"] - entry["char_x_pred"]
            entry["char_x_diff"] = diff
            if abs(diff) > X_FLAG:
                flags.append(f"{entry['text']} x")
    by_key = {}
    for entry in lines:
        by_key.setdefault(entry["text"], entry)
    gaps = []
    previous = None
    for entry in lines:
        if previous and "baseline" in entry and "baseline" in previous:
            gap = {
                "from": previous["text"], "to": entry["text"],
                "read": entry["baseline"] - previous["baseline"],
            }
            if "model" in entry and "model" in previous:
                gap["model"] = entry["model"] - previous["model"]
            gaps.append(gap)
        if "baseline" in entry:
            previous = entry
    for row in expected_rows(name):
        for gap in gaps:
            if gap["from"] == row["from"] and gap["to"] == row["to"]:
                gap["expected_word"] = row["word"]
                gap["pdf"] = row["pdf"]
                gap["html"] = row["html"]
    for gap in gaps:
        want = gap.get("model", gap.get("expected_word"))
        if want is not None:
            gap["diff"] = gap["read"] - want
            if abs(gap["diff"]) > Y_FLAG:
                flags.append(f"{gap['from']} → {gap['to']} gap")
        if gap.get("pdf") is not None:
            gap["diff_pdf"] = gap["read"] - gap["pdf"]
    result = {
        "docx": name, "page": page, "copy": reader.info["name"],
        "word": reader.info["word"], "zoom": reader.info["zoom"],
        "scale": reader.info["scale"], "pt_per_px": reader.info["pt_per_px"],
        "embedded": reader.info["embedded"], "x_offset": offset,
        "first_baseline": lines[0].get("baseline"),
        "first_baseline_model": lines[0].get("model"),
        "lines": lines, "gaps": gaps,
    }
    extras = Extras(reader, pairs, lines, offset, text_width, flags)
    result["boxes"] = extras.boxes()
    result["numbers"] = extras.numbers()
    result["bands"] = extras.bands()
    result["callouts"] = extras.callouts()
    result["flags"] = flags
    return result


class Extras:
    def __init__(self, reader, pairs, lines, offset, text_width, flags):
        self.reader = reader
        self.pairs = pairs
        self.lines = lines
        self.offset = offset
        self.text_width = text_width
        self.flags = flags

    def check(self, label, got, want, limit):
        if got is not None and want is not None and abs(got - want) > limit:
            self.flags.append(label)

    def column(self, number, x, y0, y1, channel="red"):
        """Mean of a 5 px wide column at x (pt) from y0 to y1 (pt); the
        first row's pixel index."""
        reader = self.reader
        image = getattr(reader.shots[number], channel)
        px = round(reader.px_x(x + self.offset))
        row0 = round(reader.px_y(number, y0))
        row1 = round(reader.px_y(number, y1))
        return mean_rows(image, px - 2, px + 2, row0, row1), row0

    def row(self, number, y, x0, x1, right=False, channel="red"):
        """Mean of a 3 px tall row at y (pt) from x0 to x1 (pt); with
        `right` from the r capture, placed by the page's right outline.
        Also a function from an index (pixel edges) to x (pt)."""
        reader = self.reader
        shots = reader.rights if right else reader.shots
        image = getattr(shots[number], channel)
        y_px = round(reader.px_y(number, y))
        if right:
            edge = outline_right(shots[number].grey)
            page = lambda x: edge - (  # noqa: E731
                PAGE_WIDTH - reader.margin - x
            ) * reader.per_pt
            col0 = round(page(x0))
            col1 = round(page(x1))

            def to_x(index):
                return PAGE_WIDTH - reader.margin - (
                    edge - (col0 + index)
                ) / reader.per_pt
        else:
            col0 = round(reader.px_x(x0 + self.offset))
            col1 = round(reader.px_x(x1 + self.offset))

            def to_x(index):
                return reader.x_of(col0 + index) - self.offset
        values = mean_columns(image, col0, col1, y_px - 1, y_px + 1)
        return values, to_x

    def entry(self, dpar):
        for (wpar, par, line), entry in zip(self.pairs, self.lines):
            if par is dpar:
                return entry
        return None

    def blocks(self):
        """Runs of code paragraphs, each from a top border to a bottom
        border."""
        result = []
        current = []
        for wpar, dpar, line in self.pairs:
            if dpar["style"] not in CODE:
                current = []
                continue
            if dpar["borders"]["top"] or not current:
                current = []
                result.append(current)
            current.append(dpar)
            if dpar["borders"]["bottom"]:
                current = []
        return result

    def boxes(self):
        reader = self.reader
        result = []
        for block in self.blocks():
            head, tail = block[0], block[-1]
            first_line = self.entry(head)
            last_line = self.entry(tail)
            if not first_line or not last_line:
                continue
            if "baseline" not in first_line or "baseline" not in last_line:
                continue
            above = first_line["above"] or CODE_ABOVE
            pitch_below = CODE_PITCH - CODE_ABOVE
            line_top = first_line["baseline"] - above
            line_bottom = last_line["baseline"] + pitch_below
            top_b = head["borders"]["top"] or {"space": 0, "width": 0}
            bottom_b = tail["borders"]["bottom"] or {"space": 0, "width": 0}
            left_b = head["borders"]["left"]
            right_b = head["borders"]["right"]
            ind = head["ind"]
            text_x = ind["left"] - ind["hanging"]
            if "\t" in head["text"] and ind["hanging"]:
                text_x = ind["left"]
            box = {
                "first": key(head["text"]), "last": key(tail["text"]),
                "fill": head["shd"],
                "top_pred": line_top - top_b["space"] - top_b["width"],
                "bottom_pred": line_bottom + bottom_b["space"]
                + bottom_b["width"],
            }
            # HTML's and the PDF's box: 9.5 pt above the first line's top
            # and below the last line's bottom (the PDF's line below is
            # 5.432 pt, Word's 5.420).
            box["top_html"] = line_top - 9.5
            box["bottom_html"] = last_line["baseline"] + 5.432 + 9.5
            first_left = ind["left"] - ind["hanging"]
            if left_b:
                inner = first_left - left_b["space"] - OFFSET
                box["left_border_pred"] = [inner - left_b["width"], inner]
            if right_b:
                inner = self.text_width - ind["right"] + right_b["space"] \
                    + OFFSET
                box["right_border_pred"] = [inner, inner + right_b["width"]]
            box["left_html"] = first_left - 9.5 if head["style"] in CODE \
                else None
            box["right_html"] = self.text_width - ind["right"] + 9.5
            x_col = text_x - 4
            # Clear of the text above and below (a list item's text runs
            # over the column).
            margin_pt = 8
            number = reader.capture_for(
                box["top_pred"] - margin_pt, box["bottom_pred"] + margin_pt
            )
            if number is None:
                box["missing"] = "no capture shows the whole box"
                result.append(box)
                continue
            values, row0 = self.column(
                number, x_col, box["top_pred"] - margin_pt,
                box["bottom_pred"] + margin_pt
            )
            paper = reader.paper_red
            y_pad = line_top - 4.75
            fill = self.column(number, x_col, y_pad, y_pad)[0][0]
            box["fill_level"] = [round(paper), round(fill)]
            level = (paper + fill) / 2
            top = rise(values, level)
            bottom = last_fall(values, level)
            if top is not None:
                box["top"] = reader.y_of(number, row0 + top)
            if bottom is not None:
                box["bottom"] = reader.y_of(number, row0 + bottom)
            box["column_x"] = x_col
            box["capture"] = number
            # Left edge: a row in the top padding, walking left from the
            # column until the fill ends.
            half = abs(fill - paper) / 2
            values, to_x = self.row(number, y_pad, -12, x_col)
            edge = leave(values, len(values) - 1, -1, values[-1], half)
            if edge is not None:
                box["left"] = to_x(edge)
            if reader.rights and number < len(reader.rights):
                x_right = self.text_width - ind["right"] - 4
                values, to_x = self.row(
                    number, y_pad, x_right, x_right + 16, right=True
                )
                edge = leave(values, 0, 1, values[0], half)
                if edge is not None:
                    box["right"] = to_x(edge)
            for side, pred in (
                        ("top", "top_pred"), ("bottom", "bottom_pred")
                    ):
                if side in box:
                    box[side + "_diff"] = box[side] - box[pred]
                    box[side + "_diff_html"] = box[side] - box[side + "_html"]
                    self.check(
                        f"box {box['first']} {side}", box[side], box[pred],
                        Y_FLAG
                    )
            for side in ("left", "right"):
                if side in box and box[side + "_html"] is not None:
                    box[side + "_diff_html"] = box[side] - box[side + "_html"]
            if "left_border_pred" in box:
                # The fill reaches a border of its own colour's outer
                # edge, another colour's inner edge.
                own = left_b["color"] == head["shd"] or (
                    not head["shd"] and left_b["color"] == "F2F1EC"
                )
                box["left_pred"] = box["left_border_pred"][0 if own else 1]
            if "left" in box and "left_pred" in box:
                box["left_diff"] = box["left"] - box["left_pred"]
                self.check(
                    f"box {box['first']} left", box["left"],
                    box["left_pred"], X_FLAG
                )
            if "right" in box and "right_border_pred" in box:
                box["right_diff"] = box["right"] - box["right_border_pred"][1]
                self.check(
                    f"box {box['first']} right", box["right"],
                    box["right_border_pred"][1], X_FLAG
                )
            bars = [par for par in block if par["shd"] == HIGHLIGHT]
            box["highlight"] = [
                self.highlight(number, par, x_col, fill) for par in bars
            ]
            rule = head["borders"]["left"]
            if rule and rule["color"] not in (head["shd"], "F2F1EC"):
                box["rule"] = self.rule(number, head, rule)
            result.append(box)
        return result

    def highlight(self, number, dpar, x_col, fill):
        reader = self.reader
        entry = self.entry(dpar)
        top = entry["baseline"] - CODE_ABOVE
        bottom = entry["baseline"] + CODE_PITCH - CODE_ABOVE
        bar = {"line": key(dpar["text"]), "top_pred": top,
               "bottom_pred": bottom}
        values, row0 = self.column(number, x_col, top - 6, bottom + 6)
        middle = (top + bottom) / 2
        shade = self.column(number, x_col, middle, middle)[0][0]
        bar["fill_level"] = [round(fill), round(shade)]
        level = (fill + shade) / 2
        got_top = rise(values, level)
        got_bottom = last_fall(values, level)
        if got_top is not None:
            bar["top"] = reader.y_of(number, row0 + got_top)
            bar["top_diff"] = bar["top"] - top
        if got_bottom is not None:
            bar["bottom"] = reader.y_of(number, row0 + got_bottom)
            bar["bottom_diff"] = bar["bottom"] - bottom
        y_row = top + 0.9
        half = abs(shade - self.reader.paper_red) / 2
        values, to_x = self.row(number, y_row, -12, x_col)
        edge = leave(values, len(values) - 1, -1, values[-1], half)
        if edge is not None:
            bar["left"] = to_x(edge)
        if reader.rights and number < len(reader.rights):
            x_right = self.text_width - dpar["ind"]["right"] - 4
            values, to_x = self.row(
                number, y_row, x_right, x_right + 16, right=True
            )
            edge = leave(values, 0, 1, values[0], half)
            if edge is not None:
                bar["right"] = to_x(edge)
        left_b = dpar["borders"]["left"]
        right_b = dpar["borders"]["right"]
        ind = dpar["ind"]
        bar["left_pred"] = ind["left"] - left_b["space"] - OFFSET \
            - left_b["width"]
        bar["right_pred"] = self.text_width - ind["right"] \
            + right_b["space"] + OFFSET + right_b["width"]
        for side in ("top", "bottom"):
            self.check(
                f"bar {bar['line']} {side}", bar.get(side),
                bar[side + "_pred"], Y_FLAG
            )
        for side in ("left", "right"):
            if side in bar:
                bar[side + "_diff"] = bar[side] - bar[side + "_pred"]
            self.check(
                f"bar {bar['line']} {side}", bar.get(side),
                bar[side + "_pred"], X_FLAG
            )
        return bar

    def rule(self, number, dpar, rule):
        """An error output's left rule: its edges on the line's rows."""
        reader = self.reader
        entry = self.entry(dpar)
        ind = dpar["ind"]
        inner = ind["left"] - rule["space"] - OFFSET
        got = wordink.left_ink(
            reader.shots[number].grey, reader.paper,
            reader.px_x(-6 + self.offset), reader.px_x(inner + 3 + self.offset),
            entry["cap_px"], entry["base_px"], "min"
        )
        result = {"pred": [inner - rule["width"], inner],
                  "html": [0.0, rule["width"]]}
        if got:
            result["read"] = [
                reader.x_of(got["left"]) - self.offset,
                reader.x_of(got["right"]) - self.offset,
            ]
            result["diff"] = [
                result["read"][0] - result["pred"][0],
                result["read"][1] - result["pred"][1],
            ]
        return result

    def numbers(self):
        """Line numbers: the digit's ink, with its side bearings."""
        reader = self.reader
        result = []
        for (wpar, dpar, line), entry in zip(self.pairs, self.lines):
            spans = [
                n for n, char in enumerate(dpar["chars"])
                if char["rstyle"] == "CodeLineNumber" and char["char"] != " "
            ]
            if not spans or "baseline" not in entry:
                continue
            xs = layout(dpar, self.text_width)
            head = dpar["chars"][spans[0]]
            tail = dpar["chars"][spans[-1]]
            head_g = glyphs(head["face"], head["char"])[head["char"]]
            tail_g = glyphs(tail["face"], tail["char"])[tail["char"]]
            origin = xs[spans[0]]
            advance = xs[spans[-1]] + tail_g[0] * tail["size"]
            number = entry["capture"]
            got = wordink.left_ink(
                reader.shots[number].grey, reader.paper,
                reader.px_x(origin - 2 + self.offset),
                reader.px_x(advance + 3 + self.offset),
                entry["cap_px"], entry["base_px"], "max"
            )
            row = {
                "line": entry["text"], "origin_pred": origin,
                "advance_pred": advance,
            }
            if got:
                ink = [
                    reader.x_of(got["left"]) - self.offset,
                    reader.x_of(got["right"]) - self.offset,
                ]
                row["ink"] = ink
                row["origin"] = ink[0] - head_g[1] * head["size"]
                row["advance"] = ink[1] + tail_g[2] * tail["size"]
                row["origin_diff"] = row["origin"] - origin
                row["advance_diff"] = row["advance"] - advance
                self.check(
                    f"number {entry['text']}", row["advance"], advance,
                    X_FLAG
                )
            result.append(row)
        return result

    def bands(self):
        """Inline code's shading: its band and ends."""
        reader = self.reader
        result = []
        fonts_all = metrics.lookup(
            {"dejavu sans mono", "libertinus serif"}, [str(FONTS)]
        )
        s, a = fonts_all["dejavu sans mono"]
        for (wpar, dpar, line), entry in zip(self.pairs, self.lines):
            spans = [
                n for n, char in enumerate(dpar["chars"])
                if char["rstyle"] == "VerbatimChar"
            ]
            if not spans or "baseline" not in entry:
                continue
            xs = layout(dpar, self.text_width)
            head = dpar["chars"][spans[0]]
            tail = dpar["chars"][spans[-1]]
            tail_g = glyphs(tail["face"], tail["char"])[tail["char"]]
            start = xs[spans[0]]
            end = xs[spans[-1]] + tail_g[0] * tail["size"]
            size = head["size"]
            base = entry["baseline"]
            # Word shades a run over its line's ascent and descent (the
            # tallest font's), not its own font's; the run's own are kept
            # as `*_run`.
            line_fonts = {
                (char["face"][0], char["size"]) for char in dpar["chars"]
            }
            ascent = max(
                fonts_all[family][1] * points
                for family, points in line_fonts
            )
            descent = max(
                (fonts_all[family][0] - fonts_all[family][1]) * points
                for family, points in line_fonts
            )
            band = {
                "line": entry["text"], "size": size,
                "top_pred": base - ascent, "bottom_pred": base + descent,
                "top_run": base - a * size,
                "bottom_run": base + (s - a) * size,
                "left_pred": start, "right_pred": end,
            }
            number = entry["capture"]
            between = xs[spans[1]] if len(spans) > 1 else start + 0.3
            values, row0 = self.column(number, between, base - 14, base + 7)
            inside = self.column(number, between, base - 3, base - 3)[0][0]
            level = (self.reader.paper_red + inside) / 2
            got_top = rise(values, level)
            got_bottom = last_fall(values, level)
            if got_top is not None:
                band["top"] = reader.y_of(number, row0 + got_top)
            if got_bottom is not None:
                band["bottom"] = reader.y_of(number, row0 + got_bottom)
            values, to_x = self.row(number, base + 1.2, start - 5, end + 5)
            left = rise(values, level)
            right = last_fall(values, level)
            if left is not None:
                band["left"] = to_x(left)
            if right is not None:
                band["right"] = to_x(right)
            band["fill_level"] = round(inside)
            for side, limit in (
                        ("top", Y_FLAG), ("bottom", Y_FLAG),
                        ("left", X_FLAG), ("right", X_FLAG)
                    ):
                if side in band:
                    band[side + "_diff"] = band[side] - band[side + "_pred"]
                self.check(
                    f"band {entry['text']} {side}", band.get(side),
                    band[side + "_pred"], limit
                )
            result.append(band)
        return result

    def walk(self, x, y_start, step, y_limit):
        """From y_start (pt, on the bar) walk up (step -1) or down along a
        5 px column at x while the colour stays the bar's (within half its
        distance from the paper, at most 30): the edge's y (pt) and what
        lies beyond it ("paper" or "bar": another bar joins it), or None.
        """
        reader = self.reader
        y0, y1 = sorted((y_start, y_limit))
        number = reader.capture_for(y0, y1)
        if number is None:
            # The capture that shows y_start and reaches furthest.
            best = None
            for n in range(len(reader.shots)):
                if not reader.visible(n, y_start - 1, y_start + 1):
                    continue
                low = reader.y_of(n, reader.view[0] + 3)
                high = reader.y_of(n, reader.view[1] - 3)
                reach = y_start - low if step < 0 else high - y_start
                if best is None or reach > best[0]:
                    best = (reach, n, low, high)
            if best is None:
                return None
            _, number, low, high = best
            y0, y1 = max(y0, low), min(y1, high)
        shot = reader.shots[number]
        px = round(reader.px_x(x + self.offset))
        row0 = round(reader.px_y(number, y0))
        row1 = round(reader.px_y(number, y1))
        colours = [
            shot.colour(px - 2, px + 2, y) for y in range(row0, row1 + 1)
        ]

        def distance(one, two):
            return sum((a - b) ** 2 for a, b in zip(one, two)) ** 0.5

        paper = [reader.paper] * 3
        start = round(reader.px_y(number, y_start)) - row0
        bar = colours[start]
        if distance(bar, paper) < 40:
            return None
        tolerance = min(distance(bar, paper) / 2, 30)
        index = start
        while 0 <= index + step < len(colours):
            after = distance(colours[index + step], bar)
            if after > tolerance:
                before = distance(colours[index], bar)
                part = (tolerance - before) / (after - before)
                edge = index + step * part + 0.5
                beyond = colours[min(
                    len(colours) - 1, max(0, index + 3 * step)
                )]
                kind = "paper" if distance(beyond, paper) < 20 else "bar"
                return reader.y_of(number, row0 + edge), kind
            index += step
        return None

    def callouts(self):
        """Each callout's bar: its edges and ends."""
        reader = self.reader
        groups = []
        for (wpar, dpar, line), entry in zip(self.pairs, self.lines):
            callout = dpar["style"].startswith("Callout")
            titled = any(
                char["rstyle"] == "CalloutTitle" for char in dpar["chars"]
            )
            if not callout:
                groups.append(None)
                continue
            if titled or not groups or groups[-1] is None \
                    or groups[-1][0][0]["style"] != dpar["style"]:
                groups.append([])
            groups[-1].append((dpar, entry))
        result = []
        for group in groups:
            if not group:
                continue
            head, head_entry = group[0]
            tail, tail_entry = group[-1]
            if "baseline" not in head_entry or "baseline" not in tail_entry:
                continue
            rule = head["borders"]["left"]
            ind = head["ind"]
            inner = ind["left"] - rule["space"] - OFFSET
            top = head_entry["baseline"] - (head_entry["above"] or 9.834)
            bottom = tail_entry["baseline"] + BODY_BELOW
            row = {
                "first": head_entry["text"], "last": tail_entry["text"],
                "style": head["style"],
                "x_pred": [inner - rule["width"], inner],
                "x_html": [
                    ind["left"] - 15.40, ind["left"] - 15.40 + rule["width"]
                ],
                "top_pred": top, "bottom_pred": bottom,
                "top_html": top - CALLOUT_PAD,
                "bottom_html": bottom + CALLOUT_PAD,
                # Word's border runs through the title's space before
                # beyond the previous paragraph's space after, and
                # through the last paragraph's whole space after,
                # whatever the next one's space before.
                "top_space": top - max(
                    0.0, head["spacing"]["before"] - head["prev_after"]
                ),
                "bottom_space": bottom + tail["spacing"]["after"],
            }
            edges = []
            for dpar, entry in group:
                if "baseline" not in entry:
                    continue
                got = wordink.left_ink(
                    reader.shots[entry["capture"]].grey, reader.paper,
                    reader.px_x(inner - 6 + self.offset),
                    reader.px_x(ind["left"] - 4 + self.offset),
                    entry["cap_px"], entry["base_px"], "min"
                )
                if got:
                    edges.append([
                        reader.x_of(got["left"]) - self.offset,
                        reader.x_of(got["right"]) - self.offset,
                    ])
            if edges:
                row["x"] = [
                    sum(edge[0] for edge in edges) / len(edges),
                    sum(edge[1] for edge in edges) / len(edges),
                ]
                row["x_diff"] = [
                    row["x"][0] - row["x_pred"][0],
                    row["x"][1] - row["x_pred"][1],
                ]
                for side in (0, 1):
                    self.check(
                        f"callout {row['first']} bar x", row["x"][side],
                        row["x_pred"][side], X_FLAG
                    )
                middle = (row["x"][0] + row["x"][1]) / 2
                # From the title's line and the last line, walk out along
                # the bar until it ends.
                ends = {
                    "top": self.walk(
                        middle, head_entry["baseline"] - 4, -1, top - 40
                    ),
                    "bottom": self.walk(
                        middle, tail_entry["baseline"] - 4, 1, bottom + 40
                    ),
                }
                for side in ("top", "bottom"):
                    if ends[side] is None:
                        continue
                    row[side], row[side + "_beyond"] = ends[side]
                    row[side + "_diff"] = row[side] - row[side + "_pred"]
                    row[side + "_diff_html"] = row[side] - row[side + "_html"]
                    row[side + "_diff_space"] = (
                        row[side] - row[side + "_space"]
                    )
                    # Flagged against the rule the first reading found,
                    # which writer's spacing has followed since (C21).
                    self.check(
                        f"callout {row['first']} bar {side}",
                        row.get(side), row[side + "_space"], Y_FLAG
                    )
            result.append(row)
        return result


def rounded(value):
    if isinstance(value, float):
        return round(value, 2)
    if isinstance(value, list):
        return [rounded(item) for item in value]
    if isinstance(value, dict):
        return {key: rounded(item) for key, item in value.items()}
    return value


def show(result):
    print(
        f"== {result['docx']}  x offset {result['x_offset']:+.2f}  "
        f"first baseline {result['first_baseline']:.2f} "
        f"(model {result['first_baseline_model']})"
    )
    for entry in result["lines"]:
        if entry.get("missing"):
            print(f"   {entry['text'][:24]:<24} not found")
            continue
        x = ""
        if "char_x" in entry:
            x = "{} {:6.2f} pred {:6.2f}".format(
                entry["char"], entry["char_x"], entry["char_x_pred"]
            )
        print(
            f"   {entry['text'][:24]:<24} {entry['baseline']:8.2f} "
            f"model {entry.get('model', float('nan')):8.2f}  "
            f"{x}  c{entry['capture']} {entry['style']}"
        )
    for gap in result["gaps"]:
        print(
            "   gap {:<20} → {:<20} read {:6.2f} model {} pdf {} html {}"
            .format(
                gap["from"][:20], gap["to"][:20], gap["read"],
                rounded(gap.get("model")), gap.get("pdf"), gap.get("html")
            )
        )
    for part in ("boxes", "numbers", "bands", "callouts"):
        for row in result[part]:
            print(f"   {part[:-1]}", json.dumps(rounded(row)))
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
            "C: captures at 0.2 pt per pixel (500 % on a 1x display; "
            "wordx.py, t113/read.py)"
        ),
        "word_border_offset": OFFSET,
        "math": MATH,
        "documents": [],
    }
    for at in range(0, len(rest), 3):
        name, out, docx = rest[at:at + 3]
        # name@2: the document's second page (T113's second reading).
        name, _, page = name.partition("@")
        entry = document(
            name, pathlib.Path(out), pathlib.Path(docx), int(page or 1)
        )
        show(entry)
        result["documents"].append(entry)
    target.write_text(
        json.dumps(rounded(result), indent=1, ensure_ascii=False) + "\n"
    )


if __name__ == "__main__":
    main()
