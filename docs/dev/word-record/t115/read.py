"""T115's Word reading (D35): footnotes, their separator, the marks and
the bibliography as Word draws them, read from wordx.py's captures at
500 % (0.1 pt per pixel) and compared with Word's model (word.py through
model.py), the PDF and HTML.

  read.py <readings.json> --date D  name <wordx out> <run.py out> ...

`name` is a label (case-t, t115-foot, ...); `<run.py out>` is run.py's
folder of the document (<xfmt>/<stem>), whose DOCX is the one read.
Every reading is in pt: y from the page's top, x from the left margin
(Word's 70.85 pt, the PDF's 70.866). The scrolls are checked to be
whole: consecutive captures overlap best at K small scrolls of 12 pt
(the largest deviation of the best shift within 3 px is printed); a
capture that moved less, at the document's end, is placed at its real
shift.

- **Body lines**: the baseline of the first upright flat-footed capital
  (wordink.stem), against the model's `y` and the PDF's baseline; the
  pitch of consecutive lines; the text's start (`x`).
- **Marks**: the ink box of a body mark's digits right of the line's
  text (located from the line's measured start and the font's advances)
  gives its x (ink left less the digit's lsb), its size (ink height over
  the digits' em height) and raise (line baseline less the digits'
  baseline); predictions Word's 8.5 pt raised 4.0 (`w:position` 8), the
  PDF's span.
- **Notes**: per page, the rows with ink between x 4 and 80 pt below the
  body make one band per line (the quote's bar, left of 4 pt, is left
  out); each band is a note line, in order: the page's carried lines,
  then the lines of the notes its body references. Each line's baseline
  and start come from its first N or M's stem; a first line's number
  from its digits' ink (x, size, raise). Predictions: the model's lines
  for the notes Word has on that page stacked up from the model's last
  baseline (763.98, the bottom margin less a line's depth) with the
  model's gaps (16.0075 within a paragraph, 21.5075 between paragraphs
  and notes); D32's number at 10.00 and text at 10 + n (3.9525 + 0.5),
  the PDF's spans. A list item's text start, which the model does not
  give, is the PDF's. A page whose foot the captures do not reach is
  counted, not read.
- **Separator**: the thin band in the rows' ink between x 100 and 140 pt:
  centre, thickness, ends along its middle row (length), screen colour
  beside the quote bar's (both C8C9C3 in the DOCX) and the paper's.
- **Quote in a note** (C52): its lines' start (15.25) and the bar's
  edges, from the columns inked on every row of the quote.
- **Bibliography**: each entry's baseline (the upright P of "Pub", or,
  when "Pub" wraps, the initial A's ink bottom), its start (the first
  ink less the first character's lsb: "[" or an author-date entry's
  capital), its text's x after a label (the first ink past the label's
  advance, less A's lsb), a later line's x and baseline (the B's foot),
  pitch and step. Word draws the embedded family's italic synthesised
  from its Regular, so places along a line use Regular's advances and a
  later line's B Regular's side bearing and bottom.
- **Links**: wordx.py `links`'s answers (word.json).
"""
import importlib.util
import json
import pathlib
import re
import subprocess
import sys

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


t113 = load("t113_read", HERE.parent / "t113" / "read.py")
t114 = load("t114_read", HERE.parent / "t114" / "read.py")
model = load("t115_model", HERE / "model.py")

FONTS = ROOT / "vendor" / "typst-assets" / "files" / "fonts"
FACE_FILES = {
    False: FONTS / "LibertinusSerif-Regular.otf",
    True: FONTS / "LibertinusSerif-Italic.otf",
}
GOOD = t113.GOOD + "M"
CLICK = 12.0
PDF_MARGIN = 70.866
BODY, NOTE, MARK, BIB = 11.0, 10.0, 8.5, 10.5
NOTE_PITCH = 16.0075
NOTE_GAP = 21.5075
X_FLAG, Y_FLAG = 0.5, 0.3
# A page's top in a capture scrolled to the top (wordink.frame's outline
# row plus one) and the page pitch (8528 px at 500 % on a 2x display),
# for a capture that shows a later page's top only.
PAGE_PITCH = 8528

GLYPH = {False: {}, True: {}}


def glyph(char, italic=False):
    """advance, lsb, rsb, bottom, top and mid (em) of `char`."""
    table = GLYPH[italic]
    if char not in table:
        prefetch(char, italic)
    return table[char]


def prefetch(chars, italic=False):
    table = GLYPH[italic]
    missing = "".join(sorted(set(chars) - set(table)))
    if not missing:
        return
    answer = subprocess.run(
        ["swift", str(TOOLS / "glyphbox.swift"), str(FACE_FILES[italic]),
         missing],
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


def width(text, size, italic=False):
    return sum(glyph(char, italic)["advance"] for char in text) * size


# -- one document's captures -----------------------------------------------

class Doc:
    def __init__(self, out, docx):
        self.out = pathlib.Path(out)
        self.info = json.loads((self.out / "word.json").read_text())
        self.params = json.loads((self.out / "params.json").read_text())
        self.per_pt = self.params["zoom"] / 100 * self.params["scale"]
        step = self.params["step"] * CLICK * self.per_pt
        skip = self.params.get("skip", 0) * CLICK * self.per_pt
        self.shots = t113.captures(self.out, "c")
        image = self.shots[0].grey
        self.background, self.paper, outline, _, self.view = \
            wordink.frame(image, self.params["scale"])
        self.left = outline + 1
        self.margin, _ = wordink.geometry(docx)
        self.offsets = [round(skip + k * step) for k in range(len(self.shots))]
        self.scroll = self.check_scroll()
        self.tops = self.page_tops()

    def check_scroll(self):
        """The largest deviation (px) of the best shift between
        consecutive captures from the expected one: per pair, the shift
        within 3 px of it whose overlap's ink profiles (the summed ink of
        each row) differ least; pairs whose overlap holds no ink are
        skipped. 0: every scroll whole. A pair with no clear best there
        is searched for its real shift (`clipped`)."""
        x0 = self.left + 600
        x1 = min(self.shots[0].grey.width - 2, self.left + 3000)
        profiles = []
        for shot in self.shots:
            image = shot.grey
            profiles.append([
                sum(abs(image(x, y) - self.paper) for x in range(x0, x1, 7))
                for y in range(image.height)
            ])
        lo, hi = self.view[0] + 5, self.view[1] - 5

        def errors(k, shifts):
            found = {}
            for shift in shifts:
                rows = [y for y in range(lo, hi) if lo <= y + shift < hi]
                if len(rows) < 50:
                    continue
                if max(profiles[k][y] for y in rows) < 500:
                    continue
                found[shift] = sum(
                    abs(profiles[k - 1][y + shift] - profiles[k][y])
                    for y in rows
                ) / len(rows)
            return found

        worst = 0
        self.clipped = {}
        for k in range(1, len(self.shots)):
            expected = self.offsets[k] - self.offsets[k - 1]
            near = errors(k, range(expected - 3, expected + 4))
            if not near:
                continue
            best = min(near, key=near.get)
            if near[best] > 0.25 * max(near.values()):
                # No clear match near the expected shift: Word stops
                # scrolling at the document's end, so the last capture
                # moved less than asked. Find its real shift and move it
                # (and any after it).
                wide = errors(k, range(0, expected + 4))
                best = min(wide, key=wide.get)
                typical = sorted(wide.values())[len(wide) // 2]
                if wide[best] > 0.25 * typical:
                    raise SystemExit(f"capture c{k}: no overlap found")
                for later in range(k, len(self.shots)):
                    self.offsets[later] -= expected - best
                if best != expected:
                    self.clipped[k] = best
                continue
            worst = max(worst, abs(best - expected))
        return worst

    def page_tops(self):
        """Each page's top (doc px: the first row past its top outline),
        from every capture's probe column 12 px into the page."""
        probe = self.left + 12
        found = set()
        for k, shot in enumerate(self.shots):
            image = shot.grey
            for y in range(self.view[0] + 1, self.view[1]):
                was = abs(image(probe, y - 1) - self.background) <= 4
                now = abs(image(probe, y) - self.background) <= 4
                if was and not now:
                    found.add(self.offsets[k] + y + 1)
        tops = {}
        first = min(found)
        base = first if self.params.get("skip", 0) == 0 else None
        for top in sorted(found):
            if base is None:
                # A later page's top alone: page 1's top in a capture at
                # the document's top is row 419 (every reading here).
                page = 1 + round((top - 419) / PAGE_PITCH)
            else:
                page = 1 + round((top - base) / PAGE_PITCH)
            tops[page] = top
        return tops

    def row(self, k, page, y):
        return self.tops[page] + y * self.per_pt - self.offsets[k]

    def y_of(self, k, page, row):
        return (self.offsets[k] + row - self.tops[page]) / self.per_pt

    def col(self, x):
        return self.left + (self.margin + x) * self.per_pt

    def x_of(self, col):
        return (col - self.left) / self.per_pt - self.margin

    def shot_for(self, page, y0, y1):
        if page not in self.tops:
            return None
        for k in range(len(self.shots)):
            if (self.row(k, page, y0) >= self.view[0] + 3
                    and self.row(k, page, y1) <= self.view[1] - 3):
                return k
        return None

    def stem(self, page, y0, y1, x0, x1):
        k = self.shot_for(page, y0, y1)
        if k is None:
            return None
        got = wordink.stem(
            self.shots[k].grey, self.paper, self.col(x0), self.col(x1),
            self.row(k, page, y0), self.row(k, page, y1)
        )
        if got is None:
            return None
        return {
            "left": self.x_of(got["left"]),
            "base": self.y_of(k, page, got["base"]),
            "cap": self.y_of(k, page, got["cap"]), "capture": k,
        }

    def ink(self, page, y0, y1, x0, x1):
        k = self.shot_for(page, y0, y1)
        if k is None:
            return None
        got = t114.ink_box(
            self.shots[k].grey, self.paper, self.col(x0), self.col(x1),
            self.row(k, page, y0), self.row(k, page, y1)
        )
        if got is None:
            return None
        return {
            "left": self.x_of(got["left"]), "right": self.x_of(got["right"]),
            "top": self.y_of(k, page, got["top"]),
            "bottom": self.y_of(k, page, got["bottom"]), "capture": k,
        }

    def foot(self, page, y0, y1, x0, x1):
        """The ink's left edge and bottom (pt) in the box, at half its
        peak, for ink that may run past the box's right side."""
        k = self.shot_for(page, y0, y1)
        if k is None:
            return None
        image = self.shots[k].grey
        c0, c1 = int(self.col(x0)), int(self.col(x1))
        r0, r1 = int(self.row(k, page, y0)), int(self.row(k, page, y1))
        strength = [
            [abs(image(x, y) - self.paper) for x in range(c0, c1)]
            for y in range(r0, r1)
        ]
        peak = max(max(row) for row in strength)
        if peak < 40:
            return None
        columns = [max(row[i] for row in strength) for i in range(c1 - c0)]
        left = t113.rise(columns, peak / 2)
        bottom = t113.last_fall([max(row) for row in strength], peak / 2)
        if left is None or bottom is None:
            return None
        return {"left": self.x_of(c0 + left),
                "bottom": self.y_of(k, page, r0 + bottom)}

    def first_ink(self, page, y0, y1, x0, x1):
        """The first column (pt) whose ink, on any row, passes half the
        box's peak (wordink.left_ink, mode max)."""
        k = self.shot_for(page, y0, y1)
        if k is None:
            return None
        got = wordink.left_ink(
            self.shots[k].grey, self.paper, self.col(x0), self.col(x1),
            self.row(k, page, y0), self.row(k, page, y1), "max"
        )
        return None if got is None else self.x_of(got["left"])

    def profile(self, page, y0, y1, x0, x1, mode="max"):
        """Per doc row from y0 to y1 (pt) the max (or mean) ink of the
        columns x0..x1, each row from the first capture showing it."""
        c0, c1 = int(self.col(x0)), int(self.col(x1))
        top = self.tops[page]
        rows = []
        for doc_row in range(int(top + y0 * self.per_pt),
                             int(top + y1 * self.per_pt)):
            value = None
            for k, shot in enumerate(self.shots):
                r = doc_row - self.offsets[k]
                if self.view[0] + 3 <= r <= self.view[1] - 3:
                    image = shot.grey
                    inks = [
                        abs(image(x, r) - self.paper)
                        for x in range(c0, c1, 2 if mode == "max" else 1)
                    ]
                    value = max(inks) if mode == "max" else \
                        sum(inks) / len(inks)
                    break
            rows.append((doc_row, value))
        return rows

    def capture_row(self, page, y):
        """(capture, row) showing y (pt) on the page."""
        k = self.shot_for(page, y - 1, y + 1)
        return k, int(round(self.row(k, page, y)))


# -- the record -------------------------------------------------------------

ROWS = []


def put(doc, what, reading, model_value=None, pdf=None, html=None,
        axis="y", page=None, note=""):
    limit = X_FLAG if axis == "x" else Y_FLAG
    row = {
        "doc": doc, "what": what, "page": page, "axis": axis,
        "reading": rnd(reading), "model": rnd(model_value), "pdf": rnd(pdf),
        "html": rnd(html), "note": note,
    }
    for name, other in (("model", model_value), ("pdf", pdf)):
        if isinstance(reading, (int, float)) and \
                isinstance(other, (int, float)):
            row[f"minus_{name}"] = rnd(reading - other)
            if axis in ("x", "y", "pt") and abs(reading - other) > limit:
                row.setdefault("flag", []).append(name)
    ROWS.append(row)
    return row


def rnd(value):
    if isinstance(value, float):
        return round(value, 3)
    return value


def first_token(text):
    parts = text.replace("\t", " ").split()
    return parts[0] if parts else ""


def marker_of(text):
    """The digits a body line ends with (its mark), if any."""
    found = re.search(r"EFH(\d+)$", text)
    return found[1] if found else None


# -- body lines and marks ---------------------------------------------------

def body(name, doc, built, wpars):
    """Body lines (FirstParagraph, BodyText): baseline, start, pitch, and
    the marks. Returns {Word paragraph index: [line readings]}."""
    by_token = {first_token(wpar["text"]): wpar for wpar in wpars}
    readings = []
    last = None
    for line in built.word:
        if line.get("note") or line["style"] not in (
                "FirstParagraph", "BodyText"):
            continue
        text = line["text"]
        token = first_token(text)
        wpar = by_token.get(token)
        if wpar is not None:
            page = wpar["page"]
            y0, y1 = wpar["top"] - 1.5, wpar["top"] + 22
        elif last is not None:
            wpar, page = last["wpar"], last["page"]
            y0, y1 = last["base"] + 4, last["base"] + 24
        else:
            continue
        if page not in doc.tops:
            continue
        index = next(
            (i for i, char in enumerate(text) if char in GOOD), None
        )
        prefetch(text)
        before = width(text[:index], BODY)
        mid = glyph(text[index])["mid"] * BODY
        start = line.get("x") or 0.0
        got = doc.stem(page, y0, y1, start + before + mid - 2.0,
                       start + before + mid + 2.5)
        if got is None:
            print(f"{name}: no stem for {token}")
            continue
        x = got["left"] - mid - before
        pdf = built.pdf_line(line["key"])
        entry = {
            "text": text, "page": page, "base": got["base"], "x": x,
            "model": line, "pdf": pdf, "wpar": wpar,
            "model_page": line["page"],
        }
        same = line["page"] == page
        put(name, f"baseline {token}", got["base"],
            line["y"] if same else None,
            pdf["y"] if pdf and pdf["page"] == page else None, page=page,
            note="" if same else f"model page {line['page']}")
        put(name, f"x {token}", x, start,
            pdf["left"] - PDF_MARGIN if pdf else None, axis="x", page=page)
        if last is not None and last["page"] == page:
            m = line["y"] - last["model"]["y"] \
                if same and last["model_page"] == page else None
            p = pdf["y"] - last["pdf"]["y"] if pdf and last["pdf"] and \
                pdf["page"] == last["pdf"]["page"] else None
            put(name, f"pitch {first_token(last['text'])} -> {token}",
                got["base"] - last["base"], m, p, page=page)
        digits = marker_of(text)
        if digits:
            mark(name, doc, built, entry, digits, start)
        readings.append(entry)
        last = entry
    return readings


def digit_box(digits):
    """The digits' ink bottom and top (em)."""
    prefetch(digits)
    return (min(glyph(d)["bottom"] for d in digits),
            max(glyph(d)["top"] for d in digits))


def mark(name, doc, built, entry, digits, start):
    text = entry["text"]
    x_mark = entry["x"] + width(text[:-len(digits)], BODY)
    base = entry["base"]
    got = doc.ink(entry["page"], base - 11.5, base - 2.0, x_mark + 0.2,
                  x_mark + len(digits) * 3.95 + 1.2)
    if got is None:
        print(f"{name}: no mark {digits}")
        return
    bottom, top = digit_box(digits)
    size = (got["bottom"] - got["top"]) / (top - bottom)
    digit_base = got["bottom"] + bottom * MARK
    x = got["left"] - glyph(digits[0])["lsb"] * MARK
    pdf = pdf_span(built, entry["pdf"], digits, below=6.0)
    token = first_token(text)
    put(name, f"mark {digits} size ({token})", size, MARK,
        pdf[4] if pdf else None, axis="pt", page=entry["page"])
    put(name, f"mark {digits} raise ({token})", base - digit_base, 4.0,
        entry["pdf"]["y"] - pdf[1] if pdf else None, axis="pt",
        page=entry["page"])
    put(name, f"mark {digits} x ({token})", x, x_mark,
        pdf[2] - PDF_MARGIN if pdf else None, axis="x", page=entry["page"],
        note="model: the line's measured start plus its text's advances")


def pdf_span(built, pdf_line, text, below):
    """The PDF's span `text` at most `below` pt above `pdf_line`'s
    baseline, at a size under 9 pt."""
    if pdf_line is None:
        return None
    for span in built.spans:
        if span[0] == pdf_line["page"] and span[6] == text and \
                span[4] < 9 and 0 < pdf_line["y"] - span[1] < below:
            return span
    return None


# -- notes ------------------------------------------------------------------

def note_lines(built):
    """The model's note lines by note, in order, each with the model's gap
    to the line before it (within a note: the model's own; the first
    line of a note: NOTE_GAP)."""
    notes = {}
    previous = None
    for line in built.word:
        if not line.get("note"):
            continue
        gap = None
        if previous is not None and previous["page"] == line["page"]:
            gap = line["y"] - previous["y"]
        if line["note"] not in notes:
            gap = NOTE_GAP if gap is None else gap
            notes[line["note"]] = []
        notes[line["note"]].append(dict(line, gap=gap))
        previous = line
    return notes


def bands(doc, page, y0, y1):
    """Text lines between y0 and y1 (pt): runs of rows whose ink between
    x 4 and 80 pt passes 60, at least 3 pt tall; (top, bottom) in pt."""
    rows = doc.profile(page, y0, y1, 4.0, 80.0)
    found = []
    start = None
    for index, (doc_row, value) in enumerate(rows):
        inked = value is not None and value > 60
        if inked and start is None:
            start = doc_row
        if not inked and start is not None:
            found.append((start, doc_row))
            start = None
    if start is not None:
        found.append((start, rows[-1][0]))
    merged = []
    for top, bottom in found:
        if merged and top - merged[-1][1] < 1.5 * doc.per_pt:
            merged[-1] = (merged[-1][0], bottom)
        else:
            merged.append((top, bottom))
    result = []
    for top, bottom in merged:
        if bottom - top >= 3 * doc.per_pt:
            result.append((
                (top - doc.tops[page]) / doc.per_pt,
                (bottom - doc.tops[page]) / doc.per_pt,
            ))
    return result


def separator(name, doc, page, y0, y1, model_rule, pdf_rule, quote_colour):
    """The rule between y0 and y1 (pt): centre, thickness, ends, colour."""
    rows = doc.profile(page, y0, y1, 100.0, 140.0, mode="mean")
    values = [doc.paper + (value or 0) for _, value in rows]
    got = t114.band(values, doc.paper)
    if got is None:
        print(f"{name}: no separator on page {page}")
        return None
    upper, lower, _ = got
    top = y0 + upper / doc.per_pt
    bottom = y0 + lower / doc.per_pt
    centre = (top + bottom) / 2
    k, r = doc.capture_row(page, centre)
    image = doc.shots[k].grey
    c0, c1 = int(doc.col(-20)), int(doc.col(220))
    left, right = t114.ends([image(x, r) for x in range(c0, c1)], doc.paper)
    x0 = doc.x_of(c0 + left)
    x1 = doc.x_of(c0 + right)
    colour = doc.shots[k].colour(int(doc.col(20)), int(doc.col(120)), r)
    paper = doc.shots[k].colour(int(doc.col(160)), int(doc.col(200)), r)
    put(name, "separator centre", centre,
        model_rule["y"] if model_rule else None,
        pdf_rule["y"] if pdf_rule else None, page=page)
    put(name, "separator thickness", bottom - top,
        model_rule["width"] if model_rule else 0.5,
        pdf_rule["width"] if pdf_rule else None, axis="pt", page=page)
    put(name, "separator left end", x0, 0.0,
        pdf_rule["x0"] - PDF_MARGIN if pdf_rule else None, axis="x",
        page=page)
    put(name, "separator length", x1 - x0,
        model_rule["length"] if model_rule else 149.7,
        pdf_rule["x1"] - pdf_rule["x0"] if pdf_rule else None, axis="x",
        page=page)
    put(name, "separator screen colour", [round(v) for v in colour],
        quote_colour, None, axis="colour", page=page,
        note=f"model column: the quote bar's screen colour (both C8C9C3); "
        f"paper {[round(v) for v in paper]}")
    return {"centre": centre, "top": top, "bottom": bottom}


def quote_bar(doc, page, y0, y1):
    """The quote's bar between y0 and y1 (pt): its edges (columns inked
    on every row) and screen colour."""
    k = doc.shot_for(page, y0, y1)
    got = wordink.left_ink(
        doc.shots[k].grey, doc.paper, doc.col(-2), doc.col(8),
        doc.row(k, page, y0), doc.row(k, page, y1), "min"
    )
    if got is None:
        return None
    middle = int((got["left"] + got["right"]) / 2)
    r = int(doc.row(k, page, (y0 + y1) / 2))
    colour = doc.shots[k].colour(middle - 2, middle + 2, r)
    rows = doc.profile(page, y0 - 12, y1 + 12, doc.x_of(middle - 2),
                       doc.x_of(middle + 2), mode="mean")
    values = [doc.paper + (value or 0) for _, value in rows]
    upper, lower, _ = t114.band(values, doc.paper)
    return {
        "left": doc.x_of(got["left"]), "right": doc.x_of(got["right"]),
        "colour": [round(v) for v in colour],
        "top": y0 - 12 + upper / doc.per_pt,
        "bottom": y0 - 12 + lower / doc.per_pt,
    }


def notes(name, doc, built, wpars, readings):
    """Every page's notes, separator and quote bar."""
    by_note = note_lines(built)
    pages = sorted({wpar["page"] for wpar in wpars})
    rule_offset = None
    for rule in built.word_rules:
        firsts = [
            line for line in built.word
            if line.get("note") and line["page"] == rule["page"]
        ]
        if firsts:
            rule_offset = firsts[0]["y"] - rule["y"]
            break
    queue = []
    quote_colour = None
    for page in pages:
        refs = [
            digits for entry in readings if entry["page"] == page
            for digits in [marker_of(entry["text"])] if digits
        ]
        for digits in refs:
            queue.extend(by_note.get(digits, []))
        page_body = [entry for entry in readings if entry["page"] == page]
        page_pars = [wpar for wpar in wpars if wpar["page"] == page]
        if not queue:
            continue
        if doc.shot_for(page, 740, 776) is None:
            print(f"{name} p{page}: the page's foot is not captured; "
                  f"{len(queue)} note lines left unread")
            put(name, "note lines not captured", len(queue), None,
                axis="count", page=page,
                note="the captures end above this page's foot")
            queue = []
            break
        if page_body:
            y_from = max(entry["base"] for entry in page_body) + 12
        else:
            y_from = max(wpar["top"] for wpar in page_pars) + 30
        found = bands(doc, page, y_from, 776)
        lines = queue[:len(found)]
        del queue[:len(found)]
        print(f"{name} p{page}: {len(found)} note lines from {y_from:.1f}")
        # The model's stack for these lines, from the model's last
        # baseline up.
        bottom_line = max(
            line["y"] for line in built.word if line.get("note")
        )
        predicted = [None] * len(lines)
        if lines:
            predicted[-1] = bottom_line
            for i in range(len(lines) - 2, -1, -1):
                predicted[i] = predicted[i + 1] - lines[i + 1]["gap"]
        read = []
        for i, ((top, low), line) in enumerate(zip(found, lines)):
            read.append(note_line(
                name, doc, built, page, top, low, line, predicted[i]
            ))
        for before, after in zip(read, read[1:]):
            if before and after:
                m = after["line"]["gap"] if after["line"]["gap"] else None
                p = None
                if before["pdf"] and after["pdf"] and \
                        before["pdf"]["page"] == after["pdf"]["page"]:
                    p = after["pdf"]["y"] - before["pdf"]["y"]
                put(name, f"note pitch {before['token']} -> "
                    f"{after['token']}", after["base"] - before["base"],
                    m, p, page=page)
        quotes = [r for r in read if r and r["line"]["style"] ==
                  "FootnoteBlockText"]
        if quotes:
            bar = quote_bar(doc, page, quotes[0]["base"] - 6,
                            quotes[-1]["base"])
            if bar:
                quote_colour = bar["colour"]
                put(name, "quote bar left edge", bar["left"], None,
                    axis="x", page=page,
                    note="Word: 15.25 - 12 (w:space) - 1.5 (sz 12)")
                put(name, "quote bar width", bar["right"] - bar["left"],
                    1.5, axis="pt", page=page)
                put(name, "quote bar top", bar["top"], None, page=page)
                put(name, "quote bar bottom", bar["bottom"], None,
                    page=page)
        first_band = found[0][0] if found else 776
        model_rule = next(
            (rule for rule in built.word_rules if rule["page"] == page),
            None
        )
        pdf_rule = next(
            (rule for rule in built.pdf_rules if rule["page"] == page),
            None
        )
        # The model's rule for the notes Word has on the page.
        if read and read[0] and rule_offset is not None and lines:
            model_rule = dict(
                model_rule or built.word_rules[0],
                y=predicted[0] - rule_offset
            )
        got = separator(name, doc, page, y_from, first_band - 1,
                        model_rule, pdf_rule, quote_colour)
        if got and read and read[0]:
            first_pdf = read[0]["pdf"]
            put(name, "separator centre -> first note line",
                read[0]["base"] - got["centre"], rule_offset,
                first_pdf["y"] - pdf_rule["y"] if pdf_rule and first_pdf
                and first_pdf["page"] == pdf_rule["page"] else None,
                page=page, note=f"to {read[0]['token']}")
            if page_body:
                last = max(page_body, key=lambda entry: entry["base"])
                put(name, "body's last baseline -> separator centre",
                    got["centre"] - last["base"], None, None, page=page,
                    note=f"after {first_token(last['text'])}")
        if read and read[-1]:
            put(name, "last note line on the page", read[-1]["base"],
                bottom_line, read[-1]["pdf"]["y"] if read[-1]["pdf"] and
                read[-1]["pdf"]["page"] == page else None, page=page)
    if queue:
        print(f"{name}: {len(queue)} note lines not found")


def note_line(name, doc, built, page, top, low, line, predicted):
    text = line["text"]
    token = first_token(text)
    index = next(i for i, char in enumerate(text) if char in GOOD)
    digits = text[:index] if text[:index].isdigit() else ""
    prefetch(text)
    mid = glyph(text[index])["mid"] * NOTE
    key = t113.key(text)
    pdf = next(
        (p for p in built.pdf if t113.key(p["text"]) == key), None
    ) or built.pdf_line(line["key"])
    model_x = line["x"]
    if digits:
        expect = 10.0 + len(digits) * (glyph("1")["advance"] * MARK + 0.5)
        before = 0.0
    elif pdf and len(pdf["parts"]) > 1:
        # A list item: the model gives no text start; the PDF's.
        expect = pdf["parts"][-1][0] - PDF_MARGIN
        model_x = None
        before = 0.0
    else:
        expect = line["x"]
        before = width(text[:index], NOTE)
    got = doc.stem(page, top - 0.8, low + 0.8, expect + before + mid - 2.5,
                   expect + before + mid + 2.5)
    if got is None:
        print(f"{name}: no stem for note line {token}")
        return None
    x = got["left"] - mid - before
    put(name, f"note baseline {token}", got["base"], predicted,
        pdf["y"] if pdf and pdf["page"] == page else None, page=page,
        note="" if line["page"] == page else
        f"model: page {line['page']}; prediction stacked on Word's page")
    result = {"base": got["base"], "x": x, "line": line, "pdf": pdf,
              "token": token}
    if not digits:
        put(name, f"note x {token}", x, model_x,
            pdf["parts"][-1][0] - PDF_MARGIN if pdf else None, axis="x",
            page=page, note="" if model_x is not None else
            "a list item's text: model none, the PDF's")
        return result
    text_after = text[len(digits):]
    pdf_text = None
    pdf_number = None
    if pdf:
        for span in built.spans:
            if span[0] != pdf["page"] or abs(span[1] - pdf["y"]) > 0.6:
                continue
            if span[6].startswith(text_after.split()[0]):
                pdf_text = span
        pdf_number = pdf_span(built, pdf, digits, below=6.0)
    put(name, f"note text x after {digits} ({token})", x, expect,
        pdf_text[2] - PDF_MARGIN if pdf_text else None, axis="x", page=page,
        note="model: 10 + digits x (3.9525 + 0.5), D32 and exception 35")
    # Right to just short of the text's first ink, past a blank column:
    # a 4's ink ends 0.17 pt short of its advance, N's starts 0.09 pt
    # past its origin.
    ink = doc.ink(page, got["base"] - 11.5, got["base"] - 1.0, 8.0,
                  x + 0.1)
    if ink is None:
        print(f"{name}: no number {digits}")
        return result
    bottom, top_em = digit_box(digits)
    size = (ink["bottom"] - ink["top"]) / (top_em - bottom)
    digit_base = ink["bottom"] + bottom * MARK
    put(name, f"note number {digits} x", ink["left"] - glyph(digits[0])[
        "lsb"] * MARK, line["x"],
        pdf_number[2] - PDF_MARGIN if pdf_number else None, axis="x",
        page=page)
    put(name, f"note number {digits} size", size, MARK,
        pdf_number[4] if pdf_number else None, axis="pt", page=page)
    put(name, f"note number {digits} raise", got["base"] - digit_base, 3.5,
        pdf["y"] - pdf_number[1] if pdf_number else None, axis="pt",
        page=page)
    return result


# -- the bibliography -------------------------------------------------------

def bibliography(name, doc, built, wpars, docx):
    """Each entry's baseline, start, text start and step, and its later
    lines' start and pitch. Word draws the embedded family's italic
    synthesised from its Regular (as T114 found for bold), so the titles
    are set at Regular's advances: places along a line use those."""
    by_token = {}
    for wpar in wpars:
        if wpar["style"] == "Bibliography":
            by_token[first_token(wpar["text"])] = wpar
    dpars = {
        first_token(dpar["text"]): dpar for dpar in t113.paragraphs(docx)
        if dpar["style"] == "Bibliography"
    }
    prefetch("AB[P", False)
    last = None
    entries = []
    for line in built.word:
        if line["style"] != "Bibliography":
            continue
        label = line.get("label")
        # The label (the model's text may join it to the next word).
        token = label or first_token(line["text"])
        pdf = built.pdf_line(line["key"])
        screen = built.screen_line(line["key"])
        if not line.get("para_first", label is not None):
            # A later line of the entry before: its italic B (synthesised
            # by shearing Regular's about the baseline, so its foot keeps
            # Regular's left side bearing and bottom).
            if last is None:
                continue
            page = last["page"]
            guess = last["base"] + 16.8
            got = doc.foot(page, guess - 8, guess + 1, line["x"] - 4.0,
                           line["x"] + 3.0)
            if got is None:
                print(f"{name}: no later line after {last['token']}")
                continue
            base = got["bottom"] + glyph("B")["bottom"] * BIB
            x = got["left"] - glyph("B")["lsb"] * BIB
            put(name, f"bib later line x ({last['token']})", x, line["x"],
                pdf["left"] - PDF_MARGIN if pdf else None,
                screen["left"] if screen else None, axis="x", page=page)
            put(name, f"bib pitch ({last['token']})", base - last["base"],
                line["y"] - last["model"]["y"],
                pdf["y"] - last["pdf"]["y"] if pdf and last["pdf"] else None,
                screen["y"] - last["screen"]["y"]
                if screen and last["screen"] else None, page=page)
            continue
        wpar = by_token.get(token)
        dpar = dpars.get(token)
        if wpar is None or dpar is None:
            last = None
            continue
        page = wpar["page"]
        if page not in doc.tops:
            last = None
            continue
        # The x of each character at Word's advances (italic at Regular's):
        # the label from the line's x, the text from the tab stop.
        xs = []
        x = line["x"]
        for char in dpar["chars"]:
            prefetch(char["char"])
            if char["char"] == "\t":
                x = line["tab_x"]
                xs.append(x)
                continue
            xs.append(x)
            x += glyph(char["char"])["advance"] * char["size"]
        text = dpar["text"]
        at = text.find(". Pub") + 2
        p_offset = None
        if 1 < at and xs[at] < line["x"] + 300:
            mid = glyph("P")["mid"] * BIB
            got = doc.stem(page, wpar["top"] - 1.5, wpar["top"] + 20,
                           xs[at] + mid - 2.0, xs[at] + mid + 2.5)
            if got is None:
                print(f"{name}: no P for {token}")
                last = None
                continue
            base = got["base"]
            p_offset = got["left"] - mid - xs[at]
        else:
            # "Pub" is on a later line: the initial A's ink bottom (flat
            # serifs) less A's bottom, near the baseline the entry before
            # put below its paragraph's top.
            at = text.find("A. ")
            guess = wpar["top"] + (entries[-1]["drop"] if entries else 12.0)
            # The box ends between the A's right foot (its advance) and
            # the full stop's ink (0.6 pt further).
            got = doc.ink(page, guess - 8.0, guess + 1.5, xs[at] - 2.0,
                          xs[at] + glyph("A")["advance"] * BIB + 0.25)
            if got is None:
                print(f"{name}: no A for {token}")
                last = None
                continue
            base = got["bottom"] + glyph("A")["bottom"] * BIB
        first = text[0]
        prefetch(first)
        start_x = doc.first_ink(page, base - 8, base + 2.2, -2.0, 3.0)
        start_x -= glyph(first)["lsb"] * BIB
        same = line["page"] == page
        put(name, f"bib baseline {token}", base, line["y"] if same else None,
            pdf["y"] if pdf and pdf["page"] == page else None, page=page,
            note="" if p_offset is not None else "from the initial A's ink")
        put(name, f"bib start x {token}", start_x, line["x"],
            pdf["left"] - PDF_MARGIN if pdf else None,
            screen["left"] if screen else None, axis="x", page=page,
            note=f"the first ink less {first}'s lsb")
        if label is not None:
            # The text after the tab: its first ink (the A's foot serif
            # reaches the baseline) less A's lsb.
            label_right = width(label, BIB) - glyph("]")["rsb"] * BIB
            text_x = doc.first_ink(page, base - 7, base + 0.6,
                                   label_right + 0.15, label_right + 30)
            text_x -= glyph("A")["lsb"] * BIB
            pdf_text = pdf["parts"][1][0] - PDF_MARGIN \
                if pdf and len(pdf["parts"]) > 1 else None
            html_text = screen["parts"][1][0] \
                if screen and len(screen["parts"]) > 1 else None
            put(name, f"bib text x {label}", text_x, line["tab_x"], pdf_text,
                html_text, axis="x", page=page)
        if p_offset is not None:
            put(name, f"bib P x less its place {token}", p_offset, 0.0,
                axis="x", page=page,
                note="the P of Pub against Word's advances from the line's "
                "start or tab (the title's italic at Regular's)")
        entry = {"token": token, "page": page, "base": base, "model": line,
                 "pdf": pdf, "screen": screen, "drop": base - wpar["top"]}
        prior = entries[-1] if entries else None
        if prior and prior["page"] == page:
            put(name, f"bib step {prior['token']} -> {token}",
                base - prior["base"],
                line["y"] - prior["model"]["y"] if same else None,
                pdf["y"] - prior["pdf"]["y"] if pdf and prior["pdf"] and
                pdf["page"] == prior["pdf"]["page"] else None,
                screen["y"] - prior["screen"]["y"]
                if screen and prior["screen"] else None, page=page,
                note="later line between" if last is not prior else "")
        entries.append(entry)
        last = entry


# -- links -------------------------------------------------------------------

def links(name, doc):
    found = doc.info.get("links")
    if not found:
        return
    anchors = found["anchors"]
    put(name, "hyperlinks", int(found["count"]), len(anchors), axis="count")
    starts = {
        first_token(p["text"]).rstrip(","): p["start"]
        for p in doc.info["paragraphs"] if p["style"] == "Bibliography"
    }
    marks = {row[0]: row for row in found["found"]}
    text_colour = {row[1] for row in found["paragraph_fonts"]}
    for index, row in enumerate(found["links"]):
        _index, sub, _address, shown, _start, _end, colour, underline = row
        label = shown.split(",")[0].split()[0]
        if label.startswith("[") and not label.endswith("]"):
            label += "]"
        entry = starts.get(label)
        mark_row = marks.get(sub, [sub, "false", "", ""])
        put(name, f"link {shown}", {
            "sub address": sub, "anchor": anchors[index],
            "bookmark": mark_row[1], "bookmark start": mark_row[2],
            "entry start": entry, "colour": colour, "underline": underline,
        }, None, None, axis="link", note=(
            "ok" if sub == anchors[index] and mark_row[1] == "true"
            and str(entry) == mark_row[2] and colour in text_colour
            and underline == "underline none" else "CHECK"
        ))
    put(name, "fields", found["fields"], len(anchors), axis="count",
        note="every field a HYPERLINK \\l to its anchor" if all(
            row[1] == f'HYPERLINK \\l "{anchors[i]}"'
            for i, row in enumerate(found["codes"])
        ) else "CHECK")
    put(name, "text colour (16-bit RGB)", sorted(text_colour), "23262B",
        axis="colour", note="every paragraph's first character")


# -- main -------------------------------------------------------------------

def read(name, out, xfmt):
    source_dir = HERE if name.startswith("t115-") else \
        ROOT / "tests" / "xfmt"
    built = model.Built(xfmt, source_dir)
    docx = built.paths["docx"]
    doc = Doc(out, docx)
    print(f"== {name}: tops {doc.tops}, scroll check {doc.scroll} px, "
          f"clipped {doc.clipped}")
    put(name, "scroll check (best shift less expected, px)", doc.scroll, 0,
        axis="check", note="; ".join(
            f"c{k} moved {shift} px (the document's end)"
            for k, shift in doc.clipped.items()
        ))
    wpars = doc.info["paragraphs"]
    for before, after in zip(wpars, wpars[1:]):
        if before["page"] == after["page"]:
            put(name, f"Word top {first_token(before['text'])} -> "
                f"{first_token(after['text'])}", after["top"] - before["top"],
                None, axis="top", page=after["page"])
    readings = body(name, doc, built, wpars)
    if any(line.get("note") for line in built.word):
        notes(name, doc, built, wpars, readings)
    bibliography(name, doc, built, wpars, docx)
    links(name, doc)
    return {
        "name": name, "copy": doc.info["name"], "word": doc.info["word"],
        "zoom": doc.info["zoom"], "scale": doc.info["scale"],
        "tops": {str(k): v for k, v in doc.tops.items()},
        "pages": {
            first_token(p["text"]): p["page"] for p in wpars
        },
    }


def main():
    args = sys.argv[1:]
    target = pathlib.Path(args.pop(0))
    date = ""
    if args and args[0] == "--date":
        date = args[1]
        args = args[2:]
    docs = []
    for i in range(0, len(args), 3):
        docs.append(read(*args[i:i + 3]))
    for row in ROWS:
        flag = " FLAG " + ",".join(row["flag"]) if row.get("flag") else ""
        print(
            f"{row['doc']:<12} p{row['page']} {row['what']:<44} "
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
