"""T115's follow-up confirmed in Word: reads wordx.py's captures of case-t,
case-t2, case-u, t115-split and t115-foot as writer builds them after the
follow-up (D36's marks, settings.xml's `w:footnotePr`, the separators'
`w:after` 0, the U+200A run after a note's number), unpatched, and
compares them with Word's model (scripts/xfmt/word.py on the same DOCX)
and the PDF of the same build.

  confirm.py <readings.json> --date D  name <wordx out> <run.py out> ...

`name` is a label (case-t, t115-foot, ...); `<run.py out>` is run.py's
folder of the document (<xfmt>/<stem>), whose DOCX is the one read. The
rows are t115/read.py's and t115b/read.py's (their docstrings list them),
with these predictions:
- **Body marks**: size and raise from the DOCX (Footnote Reference's
  `w:sz` and `w:position`, D36's 7.0 and 3.0), the PDF's span beside
  them (the PDF now raises by the same 3.0).
- **A note's first line**: the number's x (10.00), size (7.0) and raise
  (the run's `w:position`, 2.5) against the model and the PDF's span;
  the text's x against word.py's `text_x`, which now holds the gap run's
  advance and spacing (13.765 after one digit), and the PDF's span
  (13.755); `note gap after N` is the text's x less the number's x and
  its advance at 7 pt, against the model's and the PDF's own.
- **Separator**: word.py's rule (footnotes.xml's, 149.70 long, its
  space after 0 added to the first note's 5.5 before, so 14.69 above the
  first note line) and the PDF's (149.67, 14.44); above a continued note
  word.py's footnote −1 with that page's own offset (9.19,
  t115b/read.py's `continued`).
- **Bibliography and links** (case-u): t115/read.py's."""
import importlib.util
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# t115b/read.py patches t115/read.py's readers (its `base`); this module
# patches the two whose predictions the follow-up changed.
follow = load("t115b_read", HERE / "read.py")
base = follow.base
put = base.put
glyph = base.glyph
prefetch = base.prefetch
width = base.width
first_token = base.first_token
NOTE = base.NOTE
PDF_MARGIN = base.PDF_MARGIN
CURRENT = follow.CURRENT


def mark(name, doc, built, entry, digits, start):
    """A body mark's size, raise and x against the DOCX's values and the
    PDF's span."""
    values = CURRENT["values"]
    size_pt = values["size"]
    text = entry["text"]
    x_mark = entry["x"] + width(text[:-len(digits)], base.BODY)
    baseline = entry["base"]
    got = doc.ink(
        entry["page"], baseline - 11.5, baseline - 1.5, x_mark + 0.2,
        x_mark + len(digits) * 3.95 + 1.2
    )
    if got is None:
        print(f"{name}: no mark {digits}")
        return
    bottom, top = base.digit_box(digits)
    size = (got["bottom"] - got["top"]) / (top - bottom)
    digit_base = got["bottom"] + bottom * size_pt
    x = got["left"] - glyph(digits[0])["lsb"] * size_pt
    pdf_line = entry["pdf"]
    pdf = base.pdf_span(built, pdf_line, digits, below=6.0)
    token = first_token(text)
    page = entry["page"]
    put(
        name, f"mark {digits} size ({token})", size, size_pt,
        pdf[4] if pdf else None, axis="pt", page=page
    )
    put(
        name, f"mark {digits} raise ({token})", baseline - digit_base,
        values["raise"], pdf_line["y"] - pdf[1] if pdf else None, axis="pt",
        page=page
    )
    put(
        name, f"mark {digits} x ({token})", x, x_mark,
        pdf[2] - PDF_MARGIN if pdf else None, axis="x", page=page,
        note="model: the line's measured start plus its text's advances"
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
    if digits:
        expect = line["text_x"]
        before = 0.0
        reach = 1.5
    elif pdf and len(pdf["parts"]) > 1:
        # A list item: the model gives no text start; the PDF's.
        expect = pdf["parts"][-1][0] - PDF_MARGIN
        model_x = None
        before = 0.0
        reach = 2.5
    else:
        expect = line["x"]
        before = width(text[:index], NOTE)
        reach = 2.5
    got = doc.stem(
        page, top - 0.8, low + 0.8, expect + before + mid - reach,
        expect + before + mid + reach
    )
    if got is None:
        print(f"{name}: no stem for note line {token}")
        return None
    x = got["left"] - mid - before
    same = pdf and pdf["page"] == page
    put(
        name, f"note baseline {token}", got["base"], predicted,
        pdf["y"] if same else None, page=page,
        note="" if line["page"] == page else
        f"model: page {line['page']}; prediction stacked on Word's page"
    )
    result = {
        "base": got["base"], "x": x, "line": line, "pdf": pdf,
        "token": token
    }
    if not digits:
        put(
            name, f"note x {token}", x, model_x,
            pdf["parts"][-1][0] - PDF_MARGIN if pdf else None, axis="x",
            page=page, note="" if model_x is not None else
            "a list item's text: model none, the PDF's"
        )
        return result
    pdf_text = pdf_number = None
    if pdf:
        after = text[len(digits):].split()[0]
        for span in built.spans:
            if span[0] == pdf["page"] and abs(span[1] - pdf["y"]) <= 0.6 \
                    and span[6].startswith(after):
                pdf_text = span
        pdf_number = base.pdf_span(built, pdf, digits, below=6.0)
    ink = doc.ink(page, got["base"] - 11.5, got["base"] - 1.0, 8.0, x + 0.1)
    if ink is None:
        print(f"{name}: no number {digits}")
        return result
    bottom, top_em = base.digit_box(digits)
    size = (ink["bottom"] - ink["top"]) / (top_em - bottom)
    digit_base = ink["bottom"] + bottom * size_pt
    number_x = ink["left"] - glyph(digits[0])["lsb"] * size_pt
    pdf_x = pdf_number[2] - PDF_MARGIN if pdf_number else None
    pdf_text_x = pdf_text[2] - PDF_MARGIN if pdf_text else None
    put(
        name, f"note number {digits} x", number_x, line["x"], pdf_x,
        axis="x", page=page
    )
    put(
        name, f"note number {digits} size", size, size_pt,
        pdf_number[4] if pdf_number else None, axis="pt", page=page
    )
    put(
        name, f"note number {digits} raise", got["base"] - digit_base,
        values["number_raise"],
        pdf["y"] - pdf_number[1] if pdf_number else None, axis="pt",
        page=page
    )
    put(
        name, f"note text x after {digits} ({token})", x, line["text_x"],
        pdf_text_x, axis="x", page=page,
        note="model: word.py's text_x (the number's advance, the gap "
        "run's advance and spacing)"
    )
    put(
        name, f"note gap after {digits} ({token})", x - number_x - advance,
        line["text_x"] - line["x"] - advance,
        pdf_text_x - pdf_x - advance
        if pdf_text_x is not None and pdf_x is not None else None,
        axis="gap", page=page,
        note=f"the text's x less the number's x and its advance "
        f"({advance:.3f})"
    )
    # The number's ink ends at its advance less its last digit's rsb; the
    # text's (an N or M) starts at its x plus the glyph's lsb.
    text_ink = x + glyph(text[index])["lsb"] * NOTE
    between = follow.number_ink(
        doc, page, top - 0.8, low + 0.8, ink["right"] + 0.15,
        text_ink - 0.15
    )
    put(
        name, f"ink between number and text ({token})", between, 0,
        axis="ink", page=page,
        note=f"columns {ink['right'] + 0.15:.2f}..{text_ink - 0.15:.2f}, "
        "grey levels off the paper (a glyph's stem reads over 100)"
    )
    return result


base.mark = mark
base.note_line = note_line


def read(name, out, xfmt):
    source_dir = base.HERE if name.startswith("t115-") else \
        base.ROOT / "tests" / "xfmt"
    built = base.model.Built(xfmt, source_dir)
    docx = built.paths["docx"]
    has_notes = any(line.get("note") for line in built.word)
    values = follow.docx_values(docx) if has_notes else {}
    CURRENT["values"] = values
    if has_notes:
        base.MARK = values["size"]
        follow.clean(built, values["gap_char"])
    doc = base.Doc(out, docx)
    print(
        f"== {name}: {values}; tops {doc.tops}, scroll check "
        f"{doc.scroll} px, clipped {doc.clipped}"
    )
    put(
        name, "scroll check (best shift less expected, px)", doc.scroll, 0,
        axis="check", note="; ".join(
            f"c{k} moved {shift} px (the document's end)"
            for k, shift in doc.clipped.items()
        )
    )
    wpars = doc.info["paragraphs"]
    for before, after in zip(wpars, wpars[1:]):
        if before["page"] == after["page"]:
            put(
                name, f"Word top {first_token(before['text'])} -> "
                f"{first_token(after['text'])}",
                after["top"] - before["top"], None, axis="top",
                page=after["page"]
            )
    start = len(base.ROWS)
    readings = base.body(name, doc, built, wpars)
    if has_notes:
        base.notes(name, doc, built, wpars, readings)
        follow.continued(built, start)
    base.bibliography(name, doc, built, wpars, docx)
    base.links(name, doc)
    model_lines = [
        {
            k: line.get(k)
            for k in ("page", "y", "x", "text_x", "lift", "style", "text")
        }
        for line in built.word
    ]
    pdf_lines = [
        {k: line.get(k) for k in ("page", "y", "left", "text")}
        for line in built.pdf
    ]
    return {
        "name": name, "copy": doc.info["name"], "word": doc.info["word"],
        "zoom": doc.info["zoom"], "scale": doc.info["scale"],
        "docx": values, "tops": {str(k): v for k, v in doc.tops.items()},
        "pages": {first_token(p["text"]): p["page"] for p in wpars},
        "model": model_lines, "pdf": pdf_lines,
        "model_rules": built.word_rules, "pdf_rules": built.pdf_rules,
    }


def main():
    args = sys.argv[1:]
    target = pathlib.Path(args.pop(0))
    date = ""
    if args and args[0] == "--date":
        date = args[1]
        args = args[2:]
    docs = [read(*args[i:i + 3]) for i in range(0, len(args), 3)]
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
