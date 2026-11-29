"""T115's follow-up Word reading (D36, footnotePr, the number gap): reads
wordx.py's captures of variants of case-t, case-t2 and t115-split built by
t115/variant.py, with t115/read.py's readers, and compares them with Word's
model (scripts/xfmt/word.py on the variant DOCX), the PDF and D36's values.

  read.py <readings.json> --date D  name <wordx out> <model dir> <d36 dir> ...

`name` is a label (case-t-g1, case-t2, t115-split, ...); `<model dir>` is
run.py's folder of the document (<xfmt>/<stem>) with the variant DOCX in
place of the built one; `<d36 dir>` is run.py's folder of the same source
built with case-t-d36.toml (Footnote Reference at 7pt), whose PDF gives
the note number's and text's x for a 7 pt number.

What it reads beyond t115/read.py (whose docstring lists the rest):
- **D36's values** come from each variant DOCX: Footnote Reference's size
  and `w:position` (the body marks' size and raise), the note numbers'
  `w:position` (their raise), the number run's `w:spacing` and the run
  `variant.py numgap` puts after the number (its character and spacing).
  The body marks' and note numbers' size and raise are read against
  them; the PDF's columns are left empty there, D36 setting the same
  values in every format (the PDF built today raises by Typst's
  superscript offset).
- **The note's first line**: the number's x, size and raise and the text's
  x (its first N's stem), against word.py's `text_x` (the number's
  advance, no gap: word.py knows neither a `numgap` run's spacing nor
  Word honouring it) and the D36 PDF's spans. `note gap after N` is the
  text's x less the number's x and its advance at the DOCX's size: D32's
  0.5 pt where Word applies the gap, 0 where it does not.
- **Ink between the number and the text**: the largest ink (grey levels
  off the paper) in the columns between the number's ink and the text's,
  over the line's rows: what Word draws for a `numgap` character.
- The model's lines lose the `numgap` character after a note's number, so
  that they match the PDF's (`1NA1 EFH`).
- Each document's values also hold the separator's and the continuation
  separator's space after and length (`variant.py sepafter`, `sepright`).
  The separator rows are t115/read.py's; on a page whose notes go on from
  the page before, the model's rule is footnotes.xml's continuation
  separator (word.py's choice), its length and its offset above the
  page's first note line its own (`continued`): t115-split-k tells it
  apart from the separator by both."""
import importlib.util
import json
import pathlib
import re
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "xfmt"))
import baselines  # noqa: E402
import run  # noqa: E402


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


base = load("t115_read", HERE.parent / "t115" / "read.py")
put = base.put
glyph = base.glyph
prefetch = base.prefetch
width = base.width
first_token = base.first_token
NOTE = base.NOTE
PDF_MARGIN = base.PDF_MARGIN

# The document being read: its DOCX's values and its D36 PDF.
CURRENT = {}


def docx_values(docx):
    """Footnote Reference's size and raise, the note numbers' raise and
    spacing, the numgap run's character and spacing (pt), footnotePr, and
    the separator's and continuation separator's space after and length
    (pt, `variant.py sepafter` and `sepright`)."""
    with zipfile.ZipFile(docx) as archive:
        styles = archive.read("word/styles.xml").decode("utf-8")
        notes = archive.read("word/footnotes.xml").decode("utf-8")
        settings = archive.read("word/settings.xml").decode("utf-8")
    style = re.search(
        r'<w:style w:styleId="FootnoteReference".*?</w:style>', styles, re.S
    )[0]
    size = int(re.search(r'<w:sz w:val="(\d+)"/>', style)[1]) / 2
    raise_ = int(re.search(r'<w:position w:val="(\d+)"/>', style)[1]) / 2
    number = re.search(
        r'<w:rStyle w:val="FootnoteReference"/>'
        r'(?:<w:spacing w:val="(-?\d+)"/>)?<w:position w:val="(\d+)"/>',
        notes
    )
    gap = re.search(
        r"<w:footnoteRef/></w:r><w:r><w:rPr>"
        r'(?:<w:spacing w:val="(-?\d+)"/>)?</w:rPr>'
        r'<w:t xml:space="preserve">(.)</w:t></w:r>', notes
    )
    return {
        "size": size, "raise": raise_,
        "number_raise": int(number[2]) / 2,
        "number_spacing": int(number[1] or 0) / 20,
        "gap_char": gap[2] if gap else None,
        "gap_spacing": int(gap[1] or 0) / 20 if gap else None,
        "footnotepr": "<w:footnotePr>" in settings,
        **separator_values(notes, archive_width(docx)),
    }


def archive_width(docx):
    """The text width (pt) from document.xml's page size and margins."""
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode("utf-8")
    page = int(re.search(r'<w:pgSz w:w="(\d+)"', document)[1])
    left = int(re.search(r'<w:pgMar [^>]*w:left="(\d+)"', document)[1])
    right = int(re.search(r'<w:pgMar [^>]*w:right="(\d+)"', document)[1])
    return (page - left - right) / 20


def separator_values(notes, text_width):
    """Each separator footnote's paragraph `w:after` and rule length."""
    values = {}
    for kind in ("separator", "continuationSeparator"):
        label = kind.removesuffix("Separator")
        found = re.search(
            rf'<w:footnote w:type="{kind}" w:id="-?\d+">(.*?)</w:footnote>',
            notes, re.S
        )
        if found is None:
            continue
        after = re.search(r'<w:spacing [^>]*w:after="(\d+)"', found[1])
        right = re.search(r'<w:ind [^>]*w:right="(\d+)"', found[1])
        values[f"{label}_after"] = int(after[1]) / 20 if after else None
        values[f"{label}_length"] = round(
            text_width - (int(right[1]) / 20 if right else 0.0), 2
        )
    return values


class Pdf:
    """The D36 build's PDF lines and spans (base.pdf_span takes it)."""

    def __init__(self, folder):
        folder = pathlib.Path(folder)
        path = folder / f"{folder.name}.pdf"
        self.pdf = run.pdf_lines(path)
        self.spans = baselines.spans(path)

    def line(self, text):
        key = base.t113.key(text)
        return next(
            (line for line in self.pdf if base.t113.key(line["text"]) == key),
            None
        )


def clean(built, char):
    """The model's note lines without the numgap character after the
    number."""
    if char is None:
        return
    # word.py's lines join their words with one space: a hair space is one.
    pattern = re.compile(rf"^(\d+){' ' if char.isspace() else re.escape(char)}")
    for line in built.word:
        if line.get("note") and pattern.match(line["text"]):
            text = pattern.sub(r"\1", line["text"])
            line.update(text=text, key=run.key(text), full=run.squash(text))


def mark(name, doc, built, entry, digits, start):
    """A body mark's size, raise and x (t115/read.py's, against the
    DOCX's values)."""
    values = CURRENT["values"]
    size_pt = values["size"]
    text = entry["text"]
    x_mark = entry["x"] + width(text[:-len(digits)], base.BODY)
    baseline = entry["base"]
    got = doc.ink(entry["page"], baseline - 11.5, baseline - 1.5,
                  x_mark + 0.2, x_mark + len(digits) * 3.95 + 1.2)
    if got is None:
        print(f"{name}: no mark {digits}")
        return
    bottom, top = base.digit_box(digits)
    size = (got["bottom"] - got["top"]) / (top - bottom)
    digit_base = got["bottom"] + bottom * size_pt
    x = got["left"] - glyph(digits[0])["lsb"] * size_pt
    token = first_token(text)
    note = "D36: the same in the PDF and HTML"
    put(name, f"mark {digits} size ({token})", size, size_pt, axis="pt",
        page=entry["page"], note=note)
    put(name, f"mark {digits} raise ({token})", baseline - digit_base,
        values["raise"], axis="pt", page=entry["page"], note=note)
    put(name, f"mark {digits} x ({token})", x, x_mark, axis="x",
        page=entry["page"],
        note="model: the line's measured start plus its text's advances")


def number_ink(doc, page, top, low, x0, x1):
    """The largest ink (grey levels off the paper) in the columns x0..x1
    (pt) over the rows top..low (pt), from the capture showing them."""
    k = doc.shot_for(page, top, low)
    if k is None or x1 <= x0:
        return None
    image = doc.shots[k].grey
    c0, c1 = int(round(doc.col(x0))), int(round(doc.col(x1)))
    r0, r1 = int(doc.row(k, page, top)), int(doc.row(k, page, low))
    return max(
        abs(image(x, y) - doc.paper)
        for x in range(c0, c1 + 1) for y in range(r0, r1 + 1)
    )


def note_line(name, doc, built, page, top, low, line, predicted):
    """A note line's baseline and x; on a note's first line its number's
    x, size and raise, the text's x, the gap and the ink between."""
    values = CURRENT["values"]
    size_pt = values["size"]
    text = line["text"]
    token = first_token(text)
    index = next(i for i, char in enumerate(text) if char in base.GOOD)
    digits = text[:index] if text[:index].isdigit() else ""
    prefetch(text)
    mid = glyph(text[index])["mid"] * NOTE
    key = base.t113.key(text)
    pdf = next(
        (p for p in built.pdf if base.t113.key(p["text"]) == key), None
    ) or built.pdf_line(line["key"])
    model_x = line["x"]
    advance = len(digits) * glyph("1")["advance"] * size_pt
    gap = 0.0
    if values["gap_char"] is not None:
        prefetch(values["gap_char"])
        gap = glyph(values["gap_char"])["advance"] * NOTE \
            + values["gap_spacing"]
    if digits:
        expect = line["x"] + advance + gap
        before = 0.0
        reach = 1.5
    elif pdf and len(pdf["parts"]) > 1:
        expect = pdf["parts"][-1][0] - PDF_MARGIN
        model_x = None
        before = 0.0
        reach = 2.5
    else:
        expect = line["x"]
        before = width(text[:index], NOTE)
        reach = 2.5
    got = doc.stem(page, top - 0.8, low + 0.8,
                   expect + before + mid - reach, expect + before + mid + reach)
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
    d36 = CURRENT["d36"]
    d36_line = d36.line(text) if d36 else None
    d36_text = d36_number = None
    if d36_line:
        after = text[len(digits):].split()[0]
        for span in d36.spans:
            if span[0] == d36_line["page"] and \
                    abs(span[1] - d36_line["y"]) <= 0.6 and \
                    span[6].startswith(after):
                d36_text = span
        d36_number = base.pdf_span(d36, d36_line, digits, below=6.0)
    ink = doc.ink(page, got["base"] - 11.5, got["base"] - 1.0, 8.0,
                  x + 0.1)
    if ink is None:
        print(f"{name}: no number {digits}")
        return result
    bottom, top_em = base.digit_box(digits)
    size = (ink["bottom"] - ink["top"]) / (top_em - bottom)
    digit_base = ink["bottom"] + bottom * size_pt
    number_x = ink["left"] - glyph(digits[0])["lsb"] * size_pt
    d36_x = d36_number[2] - PDF_MARGIN if d36_number else None
    put(name, f"note number {digits} x", number_x, line["x"], d36_x,
        axis="x", page=page, note="PDF: the D36 build's")
    put(name, f"note number {digits} size", size, size_pt,
        d36_number[4] if d36_number else None, axis="pt", page=page,
        note="PDF: the D36 build's")
    put(name, f"note number {digits} raise", got["base"] - digit_base,
        values["number_raise"], axis="pt", page=page,
        note="D36: the same in the PDF")
    d36_text_x = d36_text[2] - PDF_MARGIN if d36_text else None
    put(name, f"note text x after {digits} ({token})", x, line["text_x"],
        d36_text_x, axis="x", page=page,
        note="model: word.py's text_x (the number's advance, no gap); "
        "PDF: the D36 build's")
    put(name, f"note gap after {digits} ({token})", x - number_x - advance,
        0.0, d36_text_x - d36_x - advance
        if d36_text_x is not None and d36_x is not None else None,
        axis="gap", page=page,
        note=f"the text's x less the number's x and its advance "
        f"({advance:.3f}); candidate {gap:.3f}")
    # The number's ink ends at its advance less its last digit's rsb; the
    # text's (an N) starts at its x plus N's lsb.
    ink_right = ink["right"]
    text_ink = x + glyph(text[index])["lsb"] * NOTE
    between = number_ink(doc, page, top - 0.8, low + 0.8, ink_right + 0.15,
                         text_ink - 0.15)
    put(name, f"ink between number and text ({token})", between, 0,
        axis="ink", page=page,
        note=f"columns {ink_right + 0.15:.2f}..{text_ink - 0.15:.2f}, "
        f"grey levels off the paper (a glyph's stem reads over 100)")
    return result


def note_lines(built):
    """t115/read.py's, with a gap for a note's line whose line before
    stands on the model's previous page (word.py now splits a note,
    t115-split): the pitch within a paragraph, the probe's lines being
    joined by line breaks."""
    notes = NOTE_LINES(built)
    for lines in notes.values():
        for line in lines[1:]:
            if line["gap"] is None:
                line["gap"] = base.NOTE_PITCH
    return notes


NOTE_LINES = base.note_lines
base.mark = mark
base.note_line = note_line
base.note_lines = note_lines


def continued(built, start):
    """On a page whose notes go on from the page before, word.py's rule is
    the continuation separator, its space after above the continued note
    and no space before: the page's own offset between the rule and its
    first note line, where t115/read.py stacks every page's rule with the
    first page's. The rows from `start` of such a page's separator are
    predicted again with its own offset (t115-split-k's 20.19)."""
    offsets = {}
    for rule in built.word_rules:
        firsts = [
            line for line in built.word
            if line.get("note") and line["page"] == rule["page"]
        ]
        if firsts:
            offsets.setdefault(rule["page"], firsts[0]["y"] - rule["y"])
    first = next(iter(offsets.values()), None)
    for row in base.ROWS[start:]:
        offset = offsets.get(row["page"])
        if offset is None or abs(offset - first) < 0.005:
            continue
        if row["what"] == "separator centre -> first note line":
            model = offset
        elif row["what"] == "separator centre" and row["model"] is not None:
            model = row["model"] + first - offset
        else:
            continue
        row["model"] = base.rnd(model)
        row["minus_model"] = base.rnd(row["reading"] - model)
        flags = [name for name in row.get("flag", []) if name != "model"]
        if abs(row["reading"] - model) > base.Y_FLAG:
            flags.insert(0, "model")
        row.pop("flag", None)
        if flags:
            row["flag"] = flags
        row["note"] = (
            f"{row['note']}; model: the page's own rule, {offset:.2f} "
            "above its first note line"
        ).lstrip("; ")


def read(name, out, xfmt, d36_dir):
    source_dir = base.HERE if name.startswith("t115-") else \
        ROOT / "tests" / "xfmt"
    built = base.model.Built(xfmt, source_dir)
    docx = built.paths["docx"]
    values = docx_values(docx)
    CURRENT["values"] = values
    CURRENT["d36"] = Pdf(d36_dir) if d36_dir != "-" else None
    base.MARK = values["size"]
    clean(built, values["gap_char"])
    doc = base.Doc(out, docx)
    print(f"== {name}: {values}; tops {doc.tops}, scroll check "
          f"{doc.scroll} px, clipped {doc.clipped}")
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
    start = len(base.ROWS)
    readings = base.body(name, doc, built, wpars)
    base.notes(name, doc, built, wpars, readings)
    continued(built, start)
    model_lines = [
        {k: line.get(k) for k in ("page", "y", "x", "text_x", "lift", "text")}
        for line in built.word
    ]
    return {
        "name": name, "copy": doc.info["name"], "word": doc.info["word"],
        "zoom": doc.info["zoom"], "scale": doc.info["scale"],
        "docx": values, "tops": {str(k): v for k, v in doc.tops.items()},
        "pages": {first_token(p["text"]): p["page"] for p in wpars},
        "model": model_lines,
        "model_rules": built.word_rules, "pdf_rules": built.pdf_rules,
    }


def main():
    args = sys.argv[1:]
    target = pathlib.Path(args.pop(0))
    date = ""
    if args and args[0] == "--date":
        date = args[1]
        args = args[2:]
    docs = [read(*args[i:i + 4]) for i in range(0, len(args), 4)]
    for row in base.ROWS:
        flag = " FLAG " + ",".join(row["flag"]) if row.get("flag") else ""
        print(
            f"{row['doc']:<12} p{row['page']} {row['what']:<44} "
            f"{row['reading']!s:>9} m {row['model']!s:>9} "
            f"pdf {row['pdf']!s:>9} {row.get('minus_model', '')!s:>7} "
            f"{row.get('minus_pdf', '')!s:>7}{flag} {row['note']}"
        )
    target.write_text(json.dumps(
        {"date": date, "documents": docs, "readings": base.ROWS},
        indent=1, ensure_ascii=False
    ) + "\n")


if __name__ == "__main__":
    main()
