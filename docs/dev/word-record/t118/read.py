"""T118's Word reading (D63): each section reads one question from
wordx.py's readings (captures at 500 %, Word's object model) and compares
it with Word's model (scripts/xfmt/word.py through t115/model.py) and the
PDF (and the printed HTML where it says), then stores its rows under its
own key in readings.json, keeping the other sections.

  read.py <readings.json> --date D <section> <arguments ...>

Every reading is in pt; a row is flagged where it differs from a
prediction by more than 0.3 (y, size) or 0.5 (x), as T115's put does.

- **kern** `name <wordx out> <run.py out> ...`: t115b/confirm.py's rows
  (body lines, marks, note lines) of each document as writer builds it,
  with a body mark's model x from word.py's pair model: the line's
  measured start plus its text's advances plus the font's kerning pairs
  within the text (scripts/xfmt/metrics.py `kerning`, as run.py's
  `measurer` adds them for a run with `w:kern` at or under its size).
  Each mark's note gives the unkerned model and the pairs' sum. A
  variant without `w:kern` (t118/variant.py `nokern`) is read with
  `--plain`, so its model stays unkerned. The model's rules are the
  page geometry's `rules` (run.word_lines returns the geometry since
  T116).
- **pages** `[--source <dir>] name <wordx out> <run.py out> ...`: Word's
  page of each line (wordx.py's `--charpos` paragraphs line by line,
  every other paragraph by its first line) against word.py's (its keep
  and widow model) and the PDF's line with the same first token, and
  the first line on each page in all three. A row is flagged where a
  page differs.
- **scripts** `name <wordx out> <run.py out> [<source dir>]`: each
  raised or lowered glyph's raise and height in Word and the PDF
  against the run's `w:position`, and each line's baseline and pitch
  against word.py's (no line grows) and the PDF's (`scripts_section`).
  Word's lines pair with the PDF's in order by their left ink edge, so
  a line Word moved to the next page leaves the rest paired.
- **marks** `name <wordx out> <pdf> <printed pdf> <docx>`: t118-hl's
  highlight shading (its top, bottom, height and pitch) and small caps
  (the lower-case letters' ink height, each word's left edge) in Word,
  the PDF and the printed HTML (`marks_section`).
- **stems** `name <wordx out> <pdf> <printed pdf>`: t118-semi's faces
  (T117's D53: Source Sans 3 SemiBold with w:b off, Strong inside it,
  the header line) by the width of each word's first stem in Word, the
  PDF and the printed HTML, with the font Word names (`stems_section`).
- **bands** `name <bands.json>[:<reference bands.json>] ...`: t118/
  bands.py's ink lines of Word's page 1 (top, bottom, each segment's
  edges) against the PDF's and the printed HTML's (`bands_section`).
- **breaks** `[--source <dir>] name <wordx out> <run.py out> ...`: each
  --charpos paragraph's line count and line ends in Word against the
  PDF's (`breaks_section`; t118-de's hyphenation and justify).
- **widows** `name <wordx out> ...`: the page of each line of the
  --charpos paragraphs, the first reading the baseline
  (`widows_section`; w02-widows and its widow0 variant).
- **sides** `name <wordx out> ...`: the object model's line top and
  start point of each body and furniture paragraph (`sides_section`;
  t118-ar and its variants).
"""
import importlib.util
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RECORD = HERE.parent
sys.path.insert(0, str(ROOT / "scripts" / "xfmt"))
import metrics  # noqa: E402


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def store(target, date, section, value):
    found = json.loads(target.read_text()) if target.exists() else {}
    found.setdefault("date", date)
    found[section] = value
    target.write_text(json.dumps(found, indent=1, ensure_ascii=False) + "\n")


def show(rows):
    for row in rows:
        flag = " FLAG " + ",".join(row["flag"]) if row.get("flag") else ""
        print(
            f"{row['doc']:<14} p{row['page']} {row['what']:<44} "
            f"{row['reading']!s:>9} m {row['model']!s:>9} "
            f"pdf {row['pdf']!s:>9} {row.get('minus_model', '')!s:>7} "
            f"{row.get('minus_pdf', '')!s:>7}{flag} {row['note']}"
        )


# -- kern -------------------------------------------------------------------

def kern_section(args):
    confirm = load("t115b_confirm", RECORD / "t115b" / "confirm.py")
    base = confirm.base
    pairs_of = metrics.kerning(str(base.FACE_FILES[False]))
    plain_mark = confirm.mark
    state = {"kerned": True}

    def pairs(text):
        return sum(pairs_of(a, b) for a, b in zip(text, text[1:]))

    def kerned_width(text, size, italic=False):
        return base.width(text, size, italic) + pairs(text) * size

    def mark(name, doc, built, entry, digits, start):
        before = entry["text"][:-len(digits)]
        shift = pairs(before) * base.BODY
        if state["kerned"]:
            confirm.width = kerned_width
        try:
            plain_mark(name, doc, built, entry, digits, start)
        finally:
            confirm.width = base.width
        row = base.ROWS[-1]
        if row["what"].startswith(f"mark {digits} x"):
            unkerned = entry["x"] + base.width(before, base.BODY)
            model = "word.py's pairs" if state["kerned"] else "no w:kern"
            row["note"] = (
                f"model: the line's start plus its advances ({model}); "
                f"unkerned {unkerned:.3f}, pairs {shift:+.3f}"
            )

    # run.word_lines now returns the page's geometry, whose `rules` are
    # what t115/read.py reads as the model's rules (T116 changed it).
    class Built(base.model.Built):
        def __init__(self, out, source_dir=None):
            super().__init__(out, source_dir)
            self.page = self.word_rules
            self.word_rules = self.page["rules"]

    base.model.Built = Built
    base.mark = mark
    documents = []
    while args:
        state["kerned"] = args[0] != "--plain"
        if not state["kerned"]:
            args = args[1:]
        name, out, xfmt = args[:3]
        args = args[3:]
        found = confirm.read(name, out, xfmt)
        documents.append({
            k: found[k]
            for k in ("name", "copy", "word", "zoom", "scale", "docx")
        })
    show(base.ROWS)
    return {"documents": documents, "readings": base.ROWS}


# -- pages ------------------------------------------------------------------

def word_lines(info):
    """Word's lines from wordx.py's word.json: each line of a paragraph
    read with --charpos (a change of top starts a line), else each
    paragraph's first line, as (first token, page, top)."""
    split = {cp["index"]: cp for cp in info.get("charpos", {}).values()}
    lines = []
    for paragraph in info["paragraphs"]:
        cp = split.get(paragraph["index"])
        if cp is None:
            text = paragraph["text"].replace("\x0b", " ").replace("\t", " ")
            if text.split():
                lines.append(
                    (text.split()[0], paragraph["page"], paragraph["top"])
                )
            continue
        current = None
        for i, char in enumerate(cp["text"]):
            at = (cp["page"][i], round(cp["top"][i], 1))
            if at != current:
                current = at
                rest = cp["text"][i:].replace("\x0b", " ").split()
                lines.append((rest[0] if rest else "", at[0], at[1]))
    return lines


def pages_section(args):
    """`name <wordx out> <run.py out> [<source dir>] ...` (a `--source
    <dir>` before a name sets the folder of the document's Markdown,
    tests/xfmt by default): each Word line's page against word.py's and
    the PDF's line with the same first token, and the first line of each
    of Word's pages."""
    model = load("t115_model", RECORD / "t115" / "model.py")
    rows = []
    documents = []
    source = None
    while args:
        if args[0] == "--source":
            source = ROOT / args[1]
            args = args[2:]
            continue
        name, out, xfmt = args[:3]
        args = args[3:]
        info = json.loads((pathlib.Path(out) / "word.json").read_text())
        built = model.Built(xfmt, source)
        used = set()

        def find(lines, token):
            for k, line in enumerate(lines):
                words = line["text"].replace("\t", " ").split()
                if (id(lines), k) not in used and words and \
                        words[0] == token:
                    used.add((id(lines), k))
                    return line
            return None

        firsts = {}
        for token, page, top in word_lines(info):
            if not token:
                continue
            got = find(built.word, token)
            pdf = find(built.pdf, token)
            first = page not in firsts
            firsts.setdefault(page, token)
            row = {
                "doc": name, "what": f"page {token}", "page": page,
                "reading": page, "top": top,
                "model": got["page"] if got else None,
                "model_y": round(got["y"], 2) if got else None,
                "pdf": pdf["page"] if pdf else None,
                "first_on_page": first,
            }
            row["flag"] = [
                k for k in ("model", "pdf")
                if row[k] is not None and row[k] != page
            ]
            rows.append(row)
        model_firsts = {}
        for line in built.word:
            words = line["text"].split()
            if words:
                model_firsts.setdefault(line["page"], words[0])
        pdf_firsts = {}
        for line in built.pdf:
            words = line["text"].split()
            if words:
                pdf_firsts.setdefault(line["page"], words[0])
        documents.append({
            "name": name, "copy": info["name"], "word": info["word"],
            "scale": info["scale"], "firsts": firsts,
            "model_firsts": model_firsts, "pdf_firsts": pdf_firsts,
        })
        print(f"== {name}: Word {firsts}")
        print(f"   model {model_firsts}")
        print(f"   pdf   {pdf_firsts}")
    for row in rows:
        if row["flag"] or row["first_on_page"]:
            flag = " FLAG " + ",".join(row["flag"]) if row["flag"] else ""
            print(
                f"{row['doc']:<8} {row['what']:<14} Word p{row['reading']} "
                f"top {row['top']:7.2f}  model p{row['model']} "
                f"y {row['model_y']}  pdf p{row['pdf']}{flag}"
            )
    return {"documents": documents, "readings": rows}


# -- breaks -----------------------------------------------------------------

def breaks_section(args):
    """`[--source <dir>] name <wordx out> <run.py out> ...`: the line
    breaks of each paragraph wordx.py read with --charpos (a change of
    line top starts a line) against the PDF's lines of the paragraph
    starting with the same token (lines under 20 pt apart; word.py
    takes the PDF's breaks, so it has no breaks of its own): the count,
    and each line's last word (a soft hyphen and spaces stripped). A
    row is flagged where they differ."""
    model = load("t115_model", RECORD / "t115" / "model.py")
    rows = []
    source = None
    while args:
        if args[0] == "--source":
            source = ROOT / args[1]
            args = args[2:]
            continue
        name, out, xfmt = args[:3]
        args = args[3:]
        info = json.loads((pathlib.Path(out) / "word.json").read_text())
        built = model.Built(xfmt, source)
        for cp in info.get("charpos", {}).values():
            word = []
            current = None
            for i, char in enumerate(cp["text"]):
                at = (cp["page"][i], round(cp["top"][i], 1))
                if at != current:
                    current = at
                    word.append("")
                word[-1] += char
            token = cp["text"].split()[0]
            start = next((
                k for k, line in enumerate(built.pdf)
                if line["text"].split() and line["text"].split()[0] == token
            ), None)
            pdf = []
            if start is not None:
                pdf.append(built.pdf[start]["text"])
                for a, b in zip(built.pdf[start:], built.pdf[start + 1:]):
                    if b["page"] != a["page"] or b["y"] - a["y"] > 20:
                        break
                    pdf.append(b["text"])
            row = {
                "doc": name, "page": cp["page"][0], "axis": "count",
                "what": f"lines {token[:24]}", "reading": len(word),
                "model": len(pdf) or None, "pdf": len(pdf) or None,
                "note": "", "flag": [],
            }
            if not pdf:
                row["note"] = (
                    "no PDF line starts with this token (a list item's "
                    "bullet or a table row comes first): not compared"
                )
                rows.append(row)
                continue
            if len(word) != len(pdf):
                row["flag"] = ["model", "pdf"]
            rows.append(row)
            for n in range(max(len(word), len(pdf))):
                w = last_word(word[n]) if n < len(word) else None
                p = last_word(pdf[n]) if n < len(pdf) else None
                rows.append({
                    "doc": name, "page": cp["page"][0], "axis": "text",
                    "what": f"line {n + 1} end {token[:24]}", "reading": w,
                    "model": p, "pdf": p, "flag": [] if w == p else
                    ["model", "pdf"],
                    "note": "PDF hyphenated" if pdf and n < len(pdf) and
                    pdf[n].rstrip().endswith(("\u00ad", "-")) else "",
                })
    show(rows)
    return {"readings": rows}


def last_word(text):
    """A line's last word without a soft hyphen, Word's note mark
    character (U+0002) or the PDF's mark digits."""
    text = text.replace("\x0b", " ").replace("\u00ad", "")
    text = text.replace("\x02", "")
    words = text.split()
    word = words[-1] if words else ""
    return word.replace("1.", ".") if word.endswith("1.") else word


# -- widows -----------------------------------------------------------------

def widows_section(args):
    """`name <wordx out> ...` (w02-widows and its widow0 variant): the
    page of each line of the paragraphs wordx.py read with --charpos (a
    change of line top starts a line), one row per line; the first
    reading is the baseline the others are compared with, line by line,
    and a row is flagged where its page differs from it."""
    rows = []
    base = {}
    for n in range(0, len(args), 2):
        name, out = args[n:n + 2]
        info = json.loads((pathlib.Path(out) / "word.json").read_text())
        for cp in info.get("charpos", {}).values():
            token = cp["text"].split()[0]
            pages = []
            current = None
            for i in range(len(cp["text"])):
                at = (cp["page"][i], round(cp["top"][i], 1))
                if at != current:
                    current = at
                    pages.append(at[0])
            for k, page in enumerate(pages):
                key = (token, k)
                first = base.setdefault(key, page) if n == 0 else \
                    base.get(key)
                row = {
                    "doc": name, "page": page, "axis": "page",
                    "what": f"{token} line {k + 1} of {len(pages)}",
                    "reading": page, "model": None, "pdf": None,
                    "note": "" if n == 0 else f"widow control on: p{first}",
                    "flag": [],
                }
                if n and first is not None and first != page:
                    row["flag"] = ["on"]
                rows.append(row)
    show(rows)
    return {"readings": rows}


# -- scripts ----------------------------------------------------------------

def vertical(get_row, per_pt, paper, y0, y1, x0, x1, level=60):
    """The first and last inked rows (pt, the row's top and bottom edge)
    between x0 and x1 (pt) in the band y0..y1, or None."""
    rows = []
    y = y0
    while y < y1:
        values = get_row(y)
        if values is not None:
            part = values[max(0, int(x0 * per_pt)):int(x1 * per_pt) + 1]
            if any(v is not None and abs(v - paper) > level for v in part):
                rows.append(y)
        y += 1 / per_pt
    if not rows:
        return None
    return rows[0], rows[-1] + 1 / per_pt


def ink_lines(sheet, get_row, per_pt, paper, glyph_gap):
    """Every inked band of one rendering (Word's page or the PDF's) in
    order: its top and bottom, its glyph windows (segments `glyph_gap`
    pt apart) with their ink top and bottom, its left and right ink edge,
    the baseline (the median bottom), each glyph's raise and the median
    glyph height."""
    bands, _ = sheet.lines_of(get_row, per_pt, paper)
    found = []
    for y0, y1 in bands:
        glyphs = []
        for x0, x1, _ in sheet.segments(
                get_row, per_pt, paper, y0, y1, gap=glyph_gap):
            box = vertical(get_row, per_pt, paper, y0, y1, x0, x1)
            if box:
                glyphs.append({
                    "x0": x0, "x1": x1, "top": box[0], "bottom": box[1]
                })
        if not glyphs:
            continue
        bottoms = sorted(g["bottom"] for g in glyphs)
        heights = sorted(g["bottom"] - g["top"] for g in glyphs)
        base = bottoms[len(bottoms) // 2]
        for g in glyphs:
            g["raise"] = base - g["bottom"]
        found.append({
            "top": y0, "bottom": y1, "base": base,
            "left": glyphs[0]["x0"], "right": glyphs[-1]["x1"],
            "height": heights[len(heights) // 2], "glyphs": glyphs,
        })
    return found


def pair_bands(word, pdf, ahead=3, tolerance=1.0):
    """{PDF band index: Word band index}, in order: each PDF band takes
    the first of the next `ahead` unpaired Word bands whose left ink edge
    is within `tolerance` pt of its own. A PDF line Word moved to another
    page (a note's line, l2) stays unpaired, and Word's lines after it
    still pair by their text's edge, not by a y that has drifted."""
    pairs = {}
    last = -1
    for i, band in enumerate(pdf):
        for j in range(last + 1, min(last + 1 + ahead, len(word))):
            if abs(word[j]["left"] - band["left"]) <= tolerance:
                pairs[i] = j
                last = j
                break
    return pairs


def scripts_section(args):
    """`name <wordx out> <run.py out> [<source dir>]`: the raised and
    lowered runs (sz and w:position, D54) of each line holding one, in
    Word's captures (sheet.py) and in the PDF rendered at the same
    scale: each script glyph's raise (the line's baseline, its glyphs'
    median ink bottom, less the glyph's ink bottom: a digit 2 sits on
    its baseline) and height (its ink top to bottom), against the DOCX's
    `w:position` and the PDF's; and every line's baseline against the
    model's (word.py: no line grows) and the PDF's, with the pitch from
    the line before."""
    sheet = load("t118_sheet", HERE / "sheet.py")
    model = load("t115_model", RECORD / "t115" / "model.py")
    name, out, xfmt = args[:3]
    source = ROOT / args[3] if len(args) > 3 else None
    built = model.Built(xfmt, source)
    page = sheet.Sheet(out)
    per_pt = page.per_pt
    lines = [line for line in built.word if line["page"] == 1]

    def word_row(y):
        return page.pixel_row(1, y)

    pdf = sheet.Rendered(
        built.paths["pdf"], 1, per_pt, pathlib.Path(out).parent / "render"
    )
    word_bands = ink_lines(sheet, word_row, per_pt, page.paper, 0.15)
    pdf_bands = ink_lines(sheet, pdf.pixel_row, per_pt, 255, 0.15)
    pairs = pair_bands(word_bands, pdf_bands)
    word, paper = {}, {}
    for line in lines:
        near = [
            i for i, band in enumerate(pdf_bands)
            if abs(band["base"] - line["y"]) < 3
        ]
        if not near:
            continue
        i = min(near, key=lambda i: abs(pdf_bands[i]["base"] - line["y"]))
        paper[line["text"]] = pdf_bands[i]
        if i in pairs:
            word[line["text"]] = word_bands[pairs[i]]
    rows = []

    def put(what, reading, model_value, pdf_value, axis, note=""):
        row = {"doc": name, "what": what, "page": 1, "axis": axis,
               "reading": rnd(reading), "model": rnd(model_value),
               "pdf": rnd(pdf_value), "note": note, "flag": []}
        for key, other in (("model", model_value), ("pdf", pdf_value)):
            if reading is not None and other is not None:
                row[f"minus_{key}"] = rnd(reading - other)
                limit = 0.5 if axis == "x" else 0.3
                if abs(reading - other) > limit:
                    row["flag"].append(key)
        rows.append(row)

    positions = docx_positions(built.paths["docx"])
    last = None
    for line in lines:
        text = line["text"]
        w, p = word.get(text), paper.get(text)
        if not w:
            print(f"{name}: no Word band on page 1 for {text!r}")
            put(f"page 1 {text[:24]}", None, 1, 1 if p else None, "page",
                note="not on Word's page 1: Word set it on a later page")
            rows[-1]["flag"] = ["model", "pdf"]
            continue
        base = w["base"]
        put(f"baseline {text[:24]}", base, line["y"],
            p["base"] if p else None, "y")
        if last is not None:
            put(f"pitch -> {text[:24]}", base - last[0],
                line["y"] - last[1],
                p["base"] - last[2] if p and last[2] is not None else None,
                "y")
        last = (base, line["y"], p["base"] if p else None)
        shifted = script_glyphs(w)
        p_shifted = script_glyphs(p) if p else []
        expect = positions.get(text.split()[0], [])
        for k, glyph in enumerate(shifted):
            other = min(
                p_shifted, key=lambda g: abs(g["x0"] - glyph["x0"]),
                default=None
            )
            kind = "raised" if glyph["raise"] > 0 else "lowered"
            given = None
            size = None
            for pos, half in expect:
                if (pos > 0) == (glyph["raise"] > 0):
                    given, size = pos / 2, half / 2
                    break
            put(f"{kind} 2 raise {text[:20]} x {glyph['x0']:.1f}",
                glyph["raise"], given, other["raise"] if other else None,
                "y", note=f"run sz {size} pt" if size else "")
            put(f"{kind} 2 height {text[:20]} x {glyph['x0']:.1f}",
                glyph["bottom"] - glyph["top"], None,
                other["bottom"] - other["top"] if other else None, "pt")
            put(f"{kind} 2 x {text[:20]}", glyph["x0"], None,
                other["x0"] if other else None, "x")
    show(rows)
    return {"documents": [{"name": name, "scale": page.scale}],
            "readings": rows}


def script_glyphs(band):
    """A band's raised or lowered script glyphs: off its baseline by more
    than 0.8 pt and shorter than 0.8 of its median glyph (a letter's
    descender, Q's tail, is as tall as a capital or taller)."""
    return [
        g for g in band["glyphs"]
        if abs(g["raise"]) > 0.8 and g["bottom"] - g["top"] < 0.8 * band["height"]
    ]


def docx_positions(path):
    """{first token of a paragraph: [(w:position, w:sz) of its runs with
    a w:position]} in half points, from document.xml and footnotes.xml
    (each paragraph's text keyed by its first word)."""
    import re
    import zipfile
    found = {}
    with zipfile.ZipFile(path) as docx:
        for part in ("word/document.xml", "word/footnotes.xml"):
            if part not in docx.namelist():
                continue
            text = docx.read(part).decode("utf-8")
            for para in re.findall(r"<w:p[ >](?:(?!</w:p>).)*</w:p>", text,
                                   re.S):
                words = "".join(
                    re.findall(r"<w:t[^>]*>([^<]*)</w:t>", para)
                ).split()
                runs = re.findall(
                    r'<w:position w:val="(-?\d+)"/>(?:<w:sz w:val="(\d+)"/>)?',
                    para
                )
                if words and runs:
                    found[words[0]] = [
                        (int(pos), int(size) if size else None)
                        for pos, size in runs if size
                    ]
    return found


# -- marks ------------------------------------------------------------------

def run_of(get_row, per_pt, paper, x, y0, y1, level=6):
    """The runs of rows (pt) between y0 and y1 whose pixel at x differs
    from the paper by more than `level`: a shading's top and bottom."""
    found = []
    y = y0
    while y < y1:
        values = get_row(y)
        value = values[int(x * per_pt)] if values is not None else None
        if value is not None and abs(value - paper) > level:
            if found and y - found[-1][1] <= 1.5 / per_pt:
                found[-1][1] = y
            else:
                found.append([y, y])
        y += 1 / per_pt
    return [(a, b + 1 / per_pt) for a, b in found]


def marks_section(args):
    """`name <wordx out> <pdf> <printed pdf> <docx>` (t118-hl): the
    highlight's shading (w:shd, D55) down the column x = 141.8 pt, inside
    the first gap of each shaded run, in Word, the PDF and the printed
    HTML: its top and bottom on each of the three shaded lines, against
    a prediction (word.py has no shading): the line top Word's object
    model gives plus the font's ascent and descent (hhea 894 and 246 of
    1000), and the pitch between the two lines of the long run against
    word.py's (w:line 337 auto); and the small-caps run (`w:smallCaps`):
    the ink height of its lower-case letters against the capitals', and
    each word's left edge."""
    sheet = load("t118_sheet", HERE / "sheet.py")
    name, out, pdf_path, print_path, docx = args[:5]
    info = json.loads((pathlib.Path(out) / "word.json").read_text())
    page = sheet.Sheet(out)
    per_pt = page.per_pt
    scratch = pathlib.Path(out).parent / "render"
    pdf = sheet.Rendered(pdf_path, 1, per_pt, scratch)
    printed = sheet.Rendered(print_path, 1, per_pt, scratch)
    sources = {
        "word": (lambda y: page.pixel_row(1, y), page.paper),
        "pdf": (pdf.pixel_row, 255), "print": (printed.pixel_row, 255),
    }
    size = 11.0
    height = (894 + 246) / 1000 * size
    tops = []
    for paragraph in info["paragraphs"]:
        if paragraph["text"].startswith(("HH1", "HH2")):
            tops.append(paragraph["top"])
    for cp in info.get("charpos", {}).values():
        if cp["text"].startswith("HH2"):
            tops += sorted({t for t in cp["top"] if t > tops[-1] + 5})[:1]
    runs = {
        key: run_of(get_row, per_pt, paper, 141.8, 170, 255)
        for key, (get_row, paper) in sources.items()
    }
    rows = []

    def put(what, reading, model_value, pdf_value, axis, note=""):
        row = {"doc": name, "what": what, "page": 1, "axis": axis,
               "reading": rnd(reading), "model": rnd(model_value),
               "pdf": rnd(pdf_value), "note": note, "flag": []}
        for key, other in (("model", model_value), ("pdf", pdf_value)):
            if reading is not None and other is not None:
                row[f"minus_{key}"] = rnd(reading - other)
                limit = 0.5 if axis == "x" else 0.3
                if abs(reading - other) > limit:
                    row["flag"].append(key)
        rows.append(row)

    for k, line in enumerate(("HH1", "HH2 line 1", "HH2 line 2")):
        w, p, h = (runs[key][k] for key in ("word", "pdf", "print"))
        model_top = tops[k] if k < len(tops) else None
        put(f"shading top {line}", w[0], model_top, p[0], "y",
            f"printed HTML {h[0]:.2f}")
        put(f"shading bottom {line}", w[1],
            model_top + height if model_top else None, p[1], "y",
            f"printed HTML {h[1]:.2f}")
        put(f"shading height {line}", w[1] - w[0], height, p[1] - p[0],
            "pt", f"printed HTML {h[1] - h[0]:.2f}")
    w, p, h = (runs[key] for key in ("word", "pdf", "print"))
    pitch = 337 / 240 * height
    put("shading pitch HH2", w[2][0] - w[1][0], pitch, p[2][0] - p[1][0],
        "y", f"printed HTML {h[2][0] - h[1][0]:.2f}; the gap between "
        f"shadings: Word {w[2][0] - w[1][1]:.2f}")
    found = {}
    for key, (get_row, paper) in sources.items():
        bands, _ = sheet.lines_of(get_row, per_pt, paper)
        for y0, y1 in bands:
            words = sheet.segments(get_row, per_pt, paper, y0, y1, gap=1.5)
            if len(words) == 5 and 255 < y0 < 285:
                break
        boxes = [
            vertical(get_row, per_pt, paper, y0, y1, a, b)
            for a, b, _ in words
        ]
        found[key] = {"words": words, "boxes": boxes}
    names = ("HS1", "EFH", "EFH (small caps)", "hefh (small caps)", "EFH")
    for k, label in enumerate(names):
        w, p, h = (found[key]["words"][k][0] for key in found)
        put(f"x {label}", w, None, p, "x", f"printed HTML {h:.2f}")
    caps = {key: found[key]["boxes"][1] for key in found}
    small = {key: found[key]["boxes"][3] for key in found}
    for key in found:
        found[key]["cap"] = caps[key][1] - caps[key][0]
        found[key]["small"] = caps[key][1] - small[key][0]
    put("small caps: lower-case ink height", found["word"]["small"], None,
        found["pdf"]["small"], "pt",
        f"printed HTML {found['print']['small']:.2f}; capitals "
        f"Word {found['word']['cap']:.2f}, PDF {found['pdf']['cap']:.2f}")
    show(rows)
    return {"documents": [{
        "name": name, "copy": info["name"], "word": info["word"],
        "scale": info["scale"], "docx": docx,
    }], "readings": rows}


# -- stems ------------------------------------------------------------------

def stem_runs(values, paper, per_pt):
    """The ink runs along one pixel row as (left edge, width) in pt,
    each edge where the ink crosses half the row's peak (interpolated
    between pixels)."""
    ink = [abs((v if v is not None else paper) - paper) for v in values]
    half = max(ink) / 2
    found = []
    start = None
    for i, v in enumerate(ink + [0]):
        if v > half and start is None:
            start = i
        elif v <= half and start is not None:
            a = start - 1 + (half - ink[start - 1]) / (
                ink[start] - ink[start - 1]
            )
            b = i - 1 + (ink[i - 1] - half) / (ink[i - 1] - ink[i])
            found.append((a / per_pt, (b - a) / per_pt))
            start = None
    return found


def stems_section(args):
    """`name <wordx out> <pdf> <printed pdf> [cap height]` (t118-semi,
    T117's D53): the weight of each face as its stem: along the pixel row
    a quarter of the cap height (7.2 pt) below each line's ink top, the
    first ink run of each word (every word starts with H or E, whose left
    stem is all the row crosses there), its left edge and width in Word,
    the PDF and the printed HTML, with the font Word names for the
    word's first character (wordx.py --charfonts). Lines pair in order
    (the header line, then the body's); words are the PDF's segments
    2.8 pt apart (a space is wider, a gap between letters narrower),
    since Word's squiggles under repeated words join its own."""
    sheet = load("t118_sheet", HERE / "sheet.py")
    name, out, pdf_path, print_path = args[:4]
    cap = float(args[4]) if len(args) > 4 else 7.2
    info = json.loads((pathlib.Path(out) / "word.json").read_text())
    page = sheet.Sheet(out)
    per_pt = page.per_pt
    scratch = pathlib.Path(out).parent / "render"
    pdf = sheet.Rendered(pdf_path, 1, per_pt, scratch)
    printed = sheet.Rendered(print_path, 1, per_pt, scratch)
    sources = {
        "word": (lambda y: page.pixel_row(1, y), page.paper),
        "pdf": (pdf.pixel_row, 255), "print": (printed.pixel_row, 255),
    }
    lines = {}
    for key, (get_row, paper) in sources.items():
        bands, _ = sheet.lines_of(get_row, per_pt, paper)
        lines[key] = [b for b in bands if b[1] - b[0] > 3 and b[0] < 700]
    fonts = {}
    for paragraph in info["paragraphs"]:
        for offset, font in paragraph.get("char_fonts", []):
            k = int(offset) - paragraph["start"]
            fonts[(paragraph["text"].split()[0], k)] = font
    texts = ["HSH EFH"] + [p["text"] for p in info["paragraphs"]]
    rows = []
    for k, text in enumerate(texts[:len(lines["pdf"])]):
        y0, y1 = lines["pdf"][k]
        words = sheet.segments(
            sources["pdf"][0], per_pt, 255, y0, y1, gap=2.8
        )
        found = {}
        for key, (get_row, paper) in sources.items():
            top = lines[key][k][0]
            found[key] = stem_runs(get_row(top + cap / 4), paper, per_pt)
        offset = 0
        for n, (a, b, _) in enumerate(words):
            label = text.split()[n] if n < len(text.split()) else "?"
            at = text.find(label, offset)
            offset = at + len(label)
            got = {}
            for key in found:
                inside = [r for r in found[key] if a - 1 <= r[0] <= b]
                got[key] = inside[0] if inside else None
            if not all(got.values()):
                continue
            w, p, h = got["word"], got["pdf"], got["print"]
            font = fonts.get((text.split()[0], at), "")
            for what, axis, i in (("stem", "pt", 1), ("x", "x", 0)):
                note = f"printed HTML {h[i]:.2f}"
                if font:
                    note += f"; Word's font {font}"
                row = {
                    "doc": name, "page": 1, "axis": axis,
                    "what": f"{what} {text.split()[0]} word {n + 1} {label}",
                    "reading": rnd(w[i]), "model": None, "pdf": rnd(p[i]),
                    "minus_pdf": rnd(w[i] - p[i]), "note": note, "flag": [],
                }
                if abs(w[i] - p[i]) > (0.5 if axis == "x" else 0.3):
                    row["flag"].append("pdf")
                rows.append(row)
    show(rows)
    return {"documents": [{
        "name": name, "copy": info["name"], "word": info["word"],
        "scale": info["scale"],
    }], "readings": rows}


# -- bands ------------------------------------------------------------------

def bands_section(args):
    """`name <bands.json>[:<reference bands.json>] ...`: bands.py's
    lines of Word's page 1 against the PDF's (and the printed HTML's, in
    the note), each from the file's own `pdf` (`html` or `print`) or, for
    a variant read without them, the reference's. Lines pair in order,
    each PDF line with the next Word line whose top is within 4 pt of its
    own plus the drift of the last pair; segments pair in order when a
    pair has as many on each side. Rows: each line's ink top and bottom,
    each segment's left and right edge."""
    rows = []
    while args:
        name, spec = args[:2]
        args = args[2:]
        path, _, ref = spec.partition(":")
        found = json.loads(pathlib.Path(path).read_text())
        refs = json.loads(pathlib.Path(ref).read_text()) if ref else found
        word = [
            line for line in found["word"]["1"]
            if line["bottom"] - line["top"] > 0.5
        ]
        others = {
            key: refs[key]["1"] for key in ("pdf", "html", "print")
            if key in refs
        }
        pdf = others.pop("pdf")
        printed = next(iter(others.values()), None)
        drift = 0.0
        j = 0
        for k, line in enumerate(pdf):
            match = None
            for i in range(j, min(j + 4, len(word))):
                if abs(word[i]["top"] - line["top"] - drift) < 4:
                    match = i
                    break
            if match is None:
                continue
            w = word[match]
            j = match + 1
            drift = w["top"] - line["top"]
            h = printed[k] if printed and k < len(printed) else None
            tag = f"line {k + 1} at {line['top']:.1f}"
            for edge in ("top", "bottom"):
                note = f"printed HTML {h[edge]:.2f}" if h else ""
                rows.append(band_row(
                    name, f"{tag} {edge}", w[edge], line[edge], "y", note
                ))
            ws, ps = w["segments"], line["segments"]
            if len(ws) != len(ps):
                rows.append({
                    "doc": name, "page": 1, "axis": "x",
                    "what": f"{tag} segments", "reading": len(ws),
                    "model": None, "pdf": len(ps), "flag": [],
                    "note": "counts differ: not paired",
                })
                continue
            hs = h["segments"] if h and len(h["segments"]) == len(ps) \
                else None
            for n, (a, b) in enumerate(zip(ws, ps)):
                for side, i in (("left", 0), ("right", 1)):
                    note = f"printed HTML {hs[n][i]:.2f}" if hs else ""
                    rows.append(band_row(
                        name, f"{tag} segment {n + 1} {side}", a[i], b[i],
                        "x", note
                    ))
    show(rows)
    return {"readings": rows}


def sides_section(args):
    """`name <wordx out> ...` (t118-ar and its variants): Word's object
    model for each paragraph of the body and of the header and footer
    parts: its style (or part), page, line top and the x of the
    insertion point at its start (`horizontal position relative to
    page`; in a right-to-left run Word gives a point that need not be
    the line's start side), with the text's head. word.py has no
    right-to-left model, so there is no prediction: the sides were
    compared with the PDF and the printed HTML in the captures, and
    t118-ar-res's lines by `bands`."""
    rows = []
    for n in range(0, len(args), 2):
        name, out = args[n:n + 2]
        info = json.loads((pathlib.Path(out) / "word.json").read_text())
        for p in info["paragraphs"]:
            rows.append({
                "doc": name, "page": p["page"], "axis": "x",
                "what": f"{p['style'] or p.get('font', '')} "
                        f"{p['text'][:24]}",
                "reading": rnd(float(p["left"])), "top": rnd(p["top"]),
                "model": None, "pdf": None, "note": p["list"], "flag": [],
            })
        for p in (info.get("furniture") or {}).get("paragraphs", []):
            if float(p["left"]) < 0:
                continue
            rows.append({
                "doc": name, "page": None, "axis": "x",
                "what": f"{p['part']} {p['text'][:24]}",
                "reading": rnd(float(p["left"])),
                "top": rnd(float(p["top"])), "model": None, "pdf": None,
                "note": "", "flag": [],
            })
    show(rows)
    return {"readings": rows}


def band_row(name, what, reading, pdf, axis, note):
    row = {
        "doc": name, "page": 1, "axis": axis, "what": what,
        "reading": rnd(reading), "model": None, "pdf": rnd(pdf),
        "minus_pdf": rnd(reading - pdf), "note": note, "flag": [],
    }
    if abs(reading - pdf) > (0.5 if axis == "x" else 0.3):
        row["flag"].append("pdf")
    return row


def rnd(value):
    return round(value, 3) if isinstance(value, float) else value


SECTIONS = {
    "kern": kern_section, "pages": pages_section,
    "scripts": scripts_section, "marks": marks_section,
    "stems": stems_section, "bands": bands_section,
    "breaks": breaks_section, "widows": widows_section,
    "sides": sides_section,
}


def main():
    args = sys.argv[1:]
    target = pathlib.Path(args.pop(0))
    date = ""
    if args and args[0] == "--date":
        date = args[1]
        args = args[2:]
    section = args.pop(0)
    store(target, date, section, SECTIONS[section](args))


if __name__ == "__main__":
    main()
