"""T113's second Word reading (readings-round2.json): the callout bars
read by read.py next to HTML's and the PDF's (ends.py), and the math
lines (C19) read out of wordx.py's captures next to theirs.

The bars: each bar's top less its first line's baseline and its bottom
less its last line's, in Word (read.py's readings), the PDF and HTML
(ends.py); HTML's both also after its residual c (R13 §3.2: Chrome puts
a body line's baseline 16 px, 12.00 pt, below its line box's top, Word
and the PDF 0.894 em, 9.83 pt; HTML's bar spans the box), so that a
difference is in the bar, not in where each format hangs a line. Word's
reading against its own rule (read.py's `*_space`, design.md exception
23) is read.py's.

The math: for each paragraph Word lists on page 1 (word.json, in
order):

- a text line (its first character a flat-footed capital, M or P, at
  the margin): its baseline, the lower end of that capital's left stem
  (wordink.stem, as read.py), searched from 3 pt above Word's line top
  to 22.5 pt below it (a line with an inline fraction sits lower in its
  box);
- a display equation (Word's font for it is Cambria Math): the band
  between the baselines of the text lines around it (from 1.5 pt below
  the one above to 8.5 pt above the one below, clear of their ink), over
  the columns the captures show (0 to 290 pt from the margin; a numbered
  equation's number, at 413 pt, is off the captures). In it the rows
  inked at half the band's peak strength or more give the equation's
  ink top and bottom, and the first such column its first glyph, whose
  left stem (upright M or P, flat-footed) gives the equation's baseline.

Word's line tops (word.json's `top`) are kept: a text line's is its
box's top, an equation's a position 2.45 to 2.5 pt inside its line (the
numbered equation's cell, whose line starts 3.85 pt below the row's
top), so an equation's line box is read where a table row bounds it.

x is in pt from the left margin, y in pt from the page's top edge.

usage: read2.py <out.json> [--date D]
           --callouts <read.py's json> <name>=<ends.json> ...
           --math <name> <read dir> <in.docx> <ends.json> ..."""
import datetime
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import read  # noqa: E402
from read import wordink  # noqa: E402

FACE = ("libertinus serif", False, False)
SIZE = 11.0
# The columns the captures show (pt from the margin) and a text line's
# reach below Word's line top.
VISIBLE = 290.0
BELOW_TOP = 22.5
# HTML's residual c for a body line (above) and the bars' columns: a
# top-level callout's at 0, a nested one's 15.40 pt in (C21).
ABOVE = 0.894 * SIZE
HTML_C = 16 * 0.75 - ABOVE
NESTED = 15.40


def bars(readings, ends):
    """Each Word bar of read.py's `readings` against the PDF's and HTML's
    bar of the same callout (`ends`: ends.py's json by document)."""
    rows = []
    for doc in readings["documents"]:
        found = ends[doc["docx"]]
        page = doc.get("page", 1)
        word = {
            line["text"]: line["baseline"] for line in doc["lines"]
            if "baseline" in line
        }
        pdf = {
            read.key(text): y for number, y, text in found["pdf_lines"]
            if number == page
        }
        html = {read.key(text): y for y, text in found["html_rows"]}
        for bar in doc["callouts"]:
            nested = bar["x"][0] > NESTED / 2
            first, last = bar["first"], bar["last"]
            pdf_bar = next(
                item for item in found["pdf_bars"]
                if item["page"] == page and item["first"] == first
                and (item["x"] > NESTED / 2) == nested
            )
            html_bar = next(
                item for item in found["html_bars"]
                if item["first"] == first
                and (item["x"] > NESTED / 2) == nested
            )
            row = {
                "docx": doc["docx"], "page": page, "first": first,
                "last": last, "style": bar["style"], "x": bar["x"],
                "word": [bar["top"] - word[first], bar["bottom"] - word[last]],
                "pdf": [
                    pdf_bar["top"] - pdf[first], pdf_bar["bottom"] - pdf[last]
                ],
                "pdf_last": pdf_bar["last"],
                "html": [
                    html_bar["top"] - html[first],
                    html_bar["bottom"] - html[last]
                ],
                "html_last": html_bar["last"],
                "rule_diff": [bar["top_diff_space"], bar["bottom_diff_space"]],
            }
            row["html_c"] = [value + HTML_C for value in row["html"]]
            row["diff_pdf"] = [
                w - p for w, p in zip(row["word"], row["pdf"])
            ]
            row["diff_html_c"] = [
                w - h for w, h in zip(row["word"], row["html_c"])
            ]
            row["flags"] = [
                f"{side} against {name}"
                for name, diffs in (
                    ("the PDF", row["diff_pdf"]), ("HTML", row["diff_html_c"])
                )
                for side, diff in zip(("top", "bottom"), diffs)
                if abs(diff) > read.Y_FLAG
            ]
            rows.append(row)
    return rows


def stem_in(reader, number, paragraph, bottom):
    """The left stem of a text line's first capital in capture `number`
    (px), or None."""
    char = paragraph["text"][0]
    mid = read.glyphs(FACE, char)[char][3] * SIZE
    top = paragraph["top"]
    if not reader.visible(number, top - 3, bottom):
        return None
    return wordink.stem(
        reader.shots[number].grey, reader.paper,
        reader.px_x(mid - 3), reader.px_x(mid + 5),
        reader.px_y(number, top - 3), reader.px_y(number, bottom)
    )


def place(reader, texts):
    """Each capture's page top: the one before's less the expected scroll,
    moved by the mean difference of the stems of the text lines both show
    (read.py's read_lines); the moves (px)."""
    moves = []
    for number in range(1, len(reader.shots)):
        reader.tops[number] = reader.tops[number - 1] - reader.step_px
        shifts = []
        for paragraph in texts:
            bottom = paragraph["top"] + 14
            before = stem_in(reader, number - 1, paragraph, bottom)
            after = stem_in(reader, number, paragraph, bottom)
            if before and after:
                shifts.append(
                    after["base"] - reader.tops[number]
                    - before["base"] + reader.tops[number - 1]
                )
        move = sum(shifts) / len(shifts) if shifts else None
        if move is not None:
            reader.tops[number] += move
        moves.append({"capture": number, "lines": len(shifts), "move": move})
    return moves


def text_line(reader, paragraph, next_top):
    """The baseline of a text line's first capital (its left stem)."""
    char = paragraph["text"][0]
    mid = read.glyphs(FACE, char)[char][3] * SIZE
    top = paragraph["top"]
    bottom = min(top + BELOW_TOP, next_top - 0.5) if next_top else (
        top + BELOW_TOP
    )
    number = reader.capture_for(top - 3, bottom)
    if number is None:
        return None
    shot = reader.shots[number]
    got = wordink.stem(
        shot.grey, reader.paper,
        reader.px_x(mid - 3), reader.px_x(mid + 5),
        reader.px_y(number, top - 3), reader.px_y(number, bottom)
    )
    if got is None:
        return None
    return {
        "capture": number, "baseline": reader.y_of(number, got["base"]),
        "cap_top": reader.y_of(number, got["cap"]),
        "x": reader.x_of(got["left"]) - mid,
    }


def equation(reader, above, below):
    """The ink of the band between baselines `above` and `below` (pt):
    its top and bottom, its left and right ends and its first glyph's
    baseline."""
    y0, y1 = above + 1.5, below - 8.5
    number = reader.capture_for(y0, y1)
    if number is None:
        return None
    image = reader.shots[number].grey
    paper = reader.paper
    px0, px1 = int(reader.px_y(number, y0)), int(reader.px_y(number, y1))
    x0 = int(reader.px_x(-2))
    x1 = min(int(reader.px_x(VISIBLE)), image.width - 30)
    strength = [
        [abs(image(x, y) - paper) for x in range(x0, x1)]
        for y in range(px0, px1)
    ]
    rows = [max(row) for row in strength]
    columns = [
        max(strength[y][x] for y in range(len(strength)))
        for x in range(x1 - x0)
    ]
    peak = max(rows)
    level = peak / 2
    top = read.rise(rows, level)
    bottom = read.last_fall(rows, level)
    left = read.rise(columns, level)
    right = read.last_fall(columns, level)
    result = {
        "capture": number, "band": [y0, y1],
        "ink_top": reader.y_of(number, px0 + top),
        "ink_bottom": reader.y_of(number, px0 + bottom),
        "ink_left": reader.x_of(x0 + left),
        "ink_right": reader.x_of(x0 + right),
    }
    got = wordink.stem(
        image, paper, x0 + left - 3, x0 + left + 2.5 * reader.per_pt,
        px0, px1
    )
    if got is not None:
        result["baseline"] = reader.y_of(number, got["base"])
        result["cap_top"] = reader.y_of(number, got["cap"])
    return result


def document(name, out, docx, ends):
    reader = read.Reader(out, docx)
    words = [
        p for p in reader.info["paragraphs"]
        if p["page"] == 1 and p["text"].strip()
        and not p["text"].startswith("(")
    ]
    tops = [p["top"] for p in words]
    moves = place(reader, [
        p for p in words
        if p["font"] != "Cambria Math" and p["text"][0] in "MP"
    ])
    entries = []
    for index, paragraph in enumerate(words):
        next_top = tops[index + 1] if index + 1 < len(words) else None
        entry = {
            "text": read.key(paragraph["text"].replace("\n", " ")),
            "style": paragraph["style"], "font": paragraph["font"],
            "word_top": paragraph["top"],
        }
        if paragraph["font"] != "Cambria Math":
            entry["kind"] = "text"
            got = text_line(reader, paragraph, next_top)
            if got:
                entry.update(got)
        else:
            entry["kind"] = "equation"
        entries.append(entry)
    for index, entry in enumerate(entries):
        if entry["kind"] != "equation":
            continue
        above = entries[index - 1].get("baseline")
        below = entries[index + 1].get("baseline")
        got = equation(reader, above, below)
        if got:
            entry.update(got)
    # The other formats' baselines, ink and boxes (ends.py).
    pdf = [line for line in ends["pdf_lines"] if line[0] == 1]
    html = ends["html_rows"]
    for entry in entries:
        label = entry["text"][:3]
        pdf_line = next(
            (line for line in pdf if line[2].startswith(label)), None
        )
        html_row = next(
            (row for row in html if row[1].replace(" ", "")
             .startswith(label)), None
        )
        if pdf_line:
            entry["pdf_baseline"] = pdf_line[1]
        if html_row:
            entry["html_baseline"] = html_row[0]
        if entry["kind"] != "equation":
            continue
        for found in ends.get("pdf_equations", []):
            if any(text.startswith(label) for _, text in found["math_lines"]):
                entry["pdf_ink"] = [found["ink_top"], found["ink_bottom"]]
        for found in ends.get("html_maths", []):
            if found["display"] == "block" and found["text"].startswith(label):
                entry["html_math_box"] = [found["top"], found["bottom"]]
    gaps = []
    for before, after in zip(entries, entries[1:]):
        gap = {"from": before["text"], "to": after["text"]}
        for column, field in (
                ("word", "baseline"), ("pdf", "pdf_baseline"),
                ("html", "html_baseline")):
            if field in before and field in after:
                gap[column] = after[field] - before[field]
        if "word" in gap and "pdf" in gap:
            gap["word_pdf"] = gap["word"] - gap["pdf"]
        if "word" in gap and "html" in gap:
            gap["word_html"] = gap["word"] - gap["html"]
        gaps.append(gap)
    for entry in entries:
        if entry["kind"] == "equation" and "baseline" in entry:
            entry["ink_above_baseline"] = entry["baseline"] - entry["ink_top"]
            entry["ink_below_baseline"] = (
                entry["ink_bottom"] - entry["baseline"]
            )
        if "pdf_ink" in entry:
            entry["pdf_ink_height"] = entry["pdf_ink"][1] - entry["pdf_ink"][0]
        if "html_math_box" in entry:
            entry["html_box_height"] = (
                entry["html_math_box"][1] - entry["html_math_box"][0]
            )
        if "ink_top" in entry:
            entry["ink_height"] = entry["ink_bottom"] - entry["ink_top"]
    # The space from the text lines' boxes around an equation to its ink
    # (HTML: its `math` box, which holds the ink), the boxes hung from the
    # baselines: Word's and the PDF's 9.83 above and 7.77 below, HTML's
    # 12.00 and 5.60 (its c).
    hang = {
        "word": (ABOVE, read.BODY_BELOW, "baseline", "ink_top", "ink_bottom"),
        "pdf": (ABOVE, read.BODY_BELOW, "pdf_baseline", "pdf_ink", None),
        "html": (
            ABOVE + HTML_C, read.BODY_BELOW - HTML_C, "html_baseline",
            "html_math_box", None
        ),
    }
    for index, entry in enumerate(entries):
        if entry["kind"] != "equation" or not 0 < index < len(entries) - 1:
            continue
        before, after = entries[index - 1], entries[index + 1]
        for column, (above, below, field, top, bottom) in hang.items():
            if field not in before or field not in after or top not in entry:
                continue
            ink = (
                (entry[top], entry[bottom]) if bottom else tuple(entry[top])
            )
            entry[f"space_above_{column}"] = ink[0] - before[field] - below
            entry[f"space_below_{column}"] = after[field] - above - ink[1]
    return {
        "docx": name, "copy": reader.info["name"],
        "word": reader.info["word"], "zoom": reader.info["zoom"],
        "scale": reader.info["scale"], "pt_per_px": reader.info["pt_per_px"],
        "embedded": reader.info["embedded"],
        "selected": reader.info.get("selected"),
        "math_fonts": sorted({
            font[-1]
            for p in reader.info["paragraphs"] if p["font"] == "Cambria Math"
            for font in p.get("char_fonts", [])
            if len(font) == 3 and font[1].strip()
        } | {
            p["font"] for p in reader.info["paragraphs"]
            if p["style"] == "Equation" and not p["text"].startswith("(")
        }),
        "capture_moves_px": moves, "lines": entries, "gaps": gaps,
    }


def show(result):
    print(f"== {result['docx']} ({result['copy']})")
    print("   moves", json.dumps(read.rounded(result["capture_moves_px"])))
    for entry in result["lines"]:
        print("  ", json.dumps(read.rounded(entry), ensure_ascii=False))
    for gap in result["gaps"]:
        print("   gap", json.dumps(read.rounded(gap), ensure_ascii=False))


def macos():
    return "{} ({})".format(*(
        subprocess.run(
            ["sw_vers", flag], capture_output=True, text=True
        ).stdout.strip()
        for flag in ("-productVersion", "-buildVersion")
    ))


def main():
    args = sys.argv[1:]
    target = pathlib.Path(args.pop(0))
    date = datetime.date.today().isoformat()
    if "--date" in args:
        at = args.index("--date")
        date = args[at + 1]
        del args[at:at + 2]
    math_at = args.index("--math") if "--math" in args else len(args)
    callouts, maths = args[:math_at], args[math_at + 1:]
    result = {
        "date": date, "macos": macos(),
        "method": (
            "C: captures at 0.2 pt per pixel (500 % on a 1x display; "
            "wordx.py, t113/read.py, t113/read2.py); HTML and the PDF "
            "by t113/ends.py from scripts/xfmt/run.py's outputs"
        ),
        "html_c": HTML_C,
    }
    if callouts:
        assert callouts[0] == "--callouts"
        readings = json.loads(pathlib.Path(callouts[1]).read_text())
        ends = {}
        for item in callouts[2:]:
            name, _, path = item.partition("=")
            ends[name] = json.loads(pathlib.Path(path).read_text())
        result["callout_readings"] = readings["documents"]
        result["bars"] = bars(readings, ends)
        for row in result["bars"]:
            print("   bar", json.dumps(read.rounded(row), ensure_ascii=False))
    result["math"] = []
    for at in range(0, len(maths), 4):
        name, out, docx, ends = maths[at:at + 4]
        entry = document(
            name, pathlib.Path(out), pathlib.Path(docx),
            json.loads(pathlib.Path(ends).read_text())
        )
        show(entry)
        result["math"].append(entry)
    target.write_text(
        json.dumps(read.rounded(result), indent=1, ensure_ascii=False)
        + "\n"
    )


if __name__ == "__main__":
    main()
