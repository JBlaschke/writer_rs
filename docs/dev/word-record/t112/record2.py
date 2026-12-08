"""Write T112's round 2 Word readings (readings-round2.json): record.py's
rows for each document (baselines against scripts/xfmt/word.py's model,
text starts, markers), and for the borders round 2 changed:

- border_word: where Word draws a left border by round 2's model, the
  first line's indent less w:space less WORD_BORDER_OFFSET (read from
  src/docx/design.rs) for the inner edge, less the stroke's width for the
  outer; border_pred stays record.py's, without the offset;
- border_d26: where HTML and the PDF draw a Block Text paragraph's bar
  (D26), the outer edge at its quote's indent and the inner a stroke
  further in; a quote's indent is the paragraph's w:ind left less its
  numbering level's w:left (a list item in a quote) less Block Text's own
  w:ind left;
- right_border_word and right_border_space: a right border's inner edge at
  its text area's right edge plus w:space plus the offset (round 2
  mirrors it) or plus w:space alone, the outer edge a stroke further out;
- rules: where each Horizontal Rule's top border starts (`left`) against
  its w:ind left (HTML's and the PDF's start, `left_diff`) and that less
  the offset (`left_word`, exception 22), read from the captures here.

Each prediction has its reading minus prediction (`*_diff`, outer and
inner edge for a left border, inner and outer for a right one). A flag is
over 0.5 pt in x against border_word, right_border_word or the text and
marker predictions, over 0.3 pt in y; a bar off border_d26 by more than
0.5 pt is listed as `bar` (exception 7's steps). A heading's x is not read
(wordink.py's stem offsets are the 11 pt body's): its text_x is null and
record.py's text_x flag on it is dropped.

usage: record2.py <readings-round2.json> [--date D] [--macos M]
       [--method TEXT] <name> <read dir> <in.docx> [...]"""
import datetime
import json
import pathlib
import re
import subprocess
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import record  # noqa: E402

ROOT = record.ROOT
OFFSET = float(re.search(
    r"const WORD_BORDER_OFFSET: Pt = Pt\(([\d.]+)\);",
    (ROOT / "src" / "docx" / "design.rs").read_text()
)[1])
X_FLAG = record.X_FLAG
METHOD = (
    "C: captures at 0.1 pt per pixel (500 % on a 2x display; wordx.py, "
    "wordink.py)"
)


def side(xml, tag):
    """w:space (pt) and width (pt) of the `tag` side of the first w:pBdr in
    `xml`, or None."""
    found = re.search(
        rf"<w:pBdr>(?:(?!</w:pBdr>).)*<w:{tag} ([^>]*)/>", xml, flags=re.S
    )
    if not found:
        return None
    space = re.search(r'w:space="(\d+)"', found[1])
    size = re.search(r'w:sz="(\d+)"', found[1])
    return float(space[1]), int(size[1]) / 8


def attribute(xml, name):
    found = re.search(rf'<w:ind [^>]*w:{name}="(\d+)"', xml)
    return record.twips(found[1]) if found else None


def borders(docx):
    """Per body paragraph with text: its left border's space, width, first
    line indent and D26 quote indent (Block Text only), and its right
    border's space, width and text area's right edge, as the DOCX gives
    them."""
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode()
        styles = archive.read("word/styles.xml").decode()
        numbering = archive.read("word/numbering.xml").decode()
    style_xml = {
        found[1]: found[0] for found in re.finditer(
            r'<w:style [^>]*w:styleId="([^"]+)".*?</w:style>', styles,
            flags=re.S
        )
    }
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
    width = record.twips(re.search(r'<w:pgSz [^>]*w:w="(\d+)"', document)[1])
    margins = sum(
        record.twips(re.search(rf'<w:pgMar [^>]*w:{key}="(\d+)"', document)[1])
        for key in ("left", "right")
    )
    body = document.split("<w:body>", 1)[1]
    result = []
    for chunk in re.findall(r"<w:p[ >].*?</w:p>", body, flags=re.S):
        if "<w:t" not in chunk:
            continue
        ppr = re.search(r"<w:pPr>.*?</w:pPr>", chunk, flags=re.S)
        ppr = ppr[0] if ppr else ""
        style = re.search(r'<w:pStyle w:val="([^"]+)"', ppr)
        sid = style[1] if style else ""
        sxml = style_xml.get(sid, "")
        level = re.search(
            r'<w:ilvl w:val="(\d)"/><w:numId w:val="(\d+)"', ppr
        )
        level_xml = ""
        if level:
            level_xml = re.search(
                rf'<w:lvl w:ilvl="{level[1]}">.*?</w:lvl>',
                abstract[nums[level[2]]], flags=re.S
            )[0]
        entry = {"style": sid}
        left = side(ppr, "left") or side(sxml, "left")
        if left:
            indent = record.ind(ppr) or record.ind(sxml) or (0.0, 0.0)
            entry["left"] = {
                "space": left[0], "width": left[1],
                "first": indent[0] - indent[1],
            }
            if sid == "BlockText" and not side(ppr, "left"):
                own = attribute(sxml, "left") or 0.0
                text = attribute(ppr, "left")
                text = own if text is None else text
                listed = attribute(level_xml, "left") or 0.0
                entry["left"]["quote"] = text - listed - own
        right = side(ppr, "right") or side(sxml, "right")
        if right:
            inset = attribute(ppr, "right")
            inset = attribute(sxml, "right") if inset is None else inset
            entry["right"] = {
                "space": right[0], "width": right[1],
                "edge": width - margins - (inset or 0.0),
            }
        result.append(entry)
    return result


def rule_indents(docx):
    """The w:ind left (pt) of each Horizontal Rule paragraph, in order."""
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode()
    body = document.split("<w:body>", 1)[1]
    result = []
    for chunk in re.findall(r"<w:p[ >].*?</w:p>", body, flags=re.S):
        if '<w:pStyle w:val="HorizontalRule"/>' in chunk:
            result.append(attribute(chunk, "left") or 0.0)
    return result


def rules(out, docx, ink):
    """Each rule's stroke in the captures: rows inked on every sampled
    column from 40 to 220 pt right of the margin, its page y (pt, from
    the capture tops wordink.py placed), its height and where its row
    first rises through half strength from 10 pt left of the margin (pt
    from the margin, with wordink.py's x offset), once per rule."""
    params = json.loads((out / "params.json").read_text())
    per_pt = params["zoom"] / 100 * params["scale"]
    margin, top_margin = record.wordink.geometry(docx)
    shots = sorted(
        out.glob("c[0-9]*.png"), key=lambda path: int(path.stem[1:])
    )
    found = []
    for number, path in enumerate(shots):
        image = record.wordink.Image(path)
        _, paper, page_left, _, view = record.wordink.frame(
            image, params["scale"]
        )
        top = ink["capture_tops_px"][number]
        x0 = int(page_left + (margin + 40) * per_pt)
        x1 = int(page_left + (margin + 220) * per_pt)
        rows = [
            y for y in range(view[0] + 2, view[1] - 2)
            if min(abs(image(x, y) - paper) for x in range(x0, x1, 7)) > 40
        ]
        groups = []
        for y in rows:
            if groups and y == groups[-1][-1] + 1:
                groups[-1].append(y)
            else:
                groups.append([y])
        for group in groups:
            middle = group[len(group) // 2]
            y_pt = (middle - top) / per_pt
            if group[0] <= view[0] + 2 or group[-1] >= view[1] - 3 \
                    or y_pt < top_margin \
                    or any(abs(y_pt - rule["y"]) < 2 for rule in found):
                continue
            a = int(page_left + (margin - 10) * per_pt)
            b = int(page_left + (margin + 60) * per_pt)
            values = [abs(image(x, middle) - paper) for x in range(a, b)]
            edge = record.wordink.crossing(values, max(values) / 2)
            if edge is None:
                continue
            found.append({
                "capture": number, "y": y_pt, "height": len(group) / per_pt,
                "left": (a + edge + 0.5 - page_left) / per_pt - margin
                - ink["x_offset"],
            })
    indents = rule_indents(docx)
    if len(found) != len(indents):
        return {"error": f"{len(found)} rules read, {len(indents)} in the "
                         "DOCX", "rules": found}
    for rule, indent in zip(found, indents):
        rule["indent"] = indent
        rule["left_word"] = indent - OFFSET
        rule["left_diff"] = rule["left"] - indent
        rule["left_word_diff"] = rule["left"] - rule["left_word"]
    return found


def pair(reading, prediction):
    return [got - want for got, want in zip(reading, prediction)]


def document(name, out, docx):
    entry = record.document(name, out, docx)
    ink = json.loads((out / "ink.json").read_text())
    want = borders(docx)
    flags = [
        flag for flag in entry["flags"]
        if not flag.endswith(" border") and not flag.endswith(" text_x")
    ]
    for row, read, expect in zip(entry["lines"], ink["lines"], want):
        tag = row["tag"]
        heading = row["style"].startswith("Heading")
        if heading:
            row["text_x"] = None
            row["text_x_note"] = "not read: the stem offsets are the body's"
        elif abs(row["text_x"] - row["text_x_pred"]) > X_FLAG:
            flags.append(f"{tag} text_x")
        if "left" in expect and "border" in row:
            left = expect["left"]
            inner = left["first"] - left["space"] - OFFSET
            row["border_word"] = [inner - left["width"], inner]
            row["border_word_diff"] = pair(row["border"], row["border_word"])
            row["border_offset"] = (
                left["first"] - left["space"] - row["border"][1]
            )
            if max(map(abs, row["border_word_diff"])) > X_FLAG:
                flags.append(f"{tag} border")
            if "quote" in left:
                bar = left["quote"]
                row["border_d26"] = [bar, bar + left["width"]]
                row["border_d26_diff"] = pair(
                    row["border"], row["border_d26"]
                )
                if max(map(abs, row["border_d26_diff"])) > X_FLAG:
                    flags.append(f"{tag} bar")
        if "right" in expect and "right_border" in read:
            right = expect["right"]
            inner = right["edge"] + right["space"]
            row["right_border"] = read["right_border"]
            row["right_border_space"] = [inner, inner + right["width"]]
            row["right_border_word"] = [
                inner + OFFSET, inner + OFFSET + right["width"]
            ]
            row["right_border_word_diff"] = pair(
                row["right_border"], row["right_border_word"]
            )
            row["right_border_offset"] = row["right_border"][0] - inner
            if max(map(abs, row["right_border_word_diff"])) > X_FLAG:
                flags.append(f"{tag} right border")
    entry["flags"] = flags
    entry["word_border_offset"] = OFFSET
    if rule_indents(docx):
        entry["rules"] = rules(out, docx, ink)
    return entry


def main():
    args = sys.argv[1:]
    options = {}
    for key in ("--date", "--macos", "--method"):
        if key in args:
            at = args.index(key)
            options[key] = args[at + 1]
            del args[at:at + 2]
    target, rest = pathlib.Path(args[0]), args[1:]
    macos = options.get("--macos") or "{} ({})".format(*(
        subprocess.run(
            ["sw_vers", flag], capture_output=True, text=True
        ).stdout.strip()
        for flag in ("-productVersion", "-buildVersion")
    ))
    result = {
        "round": 2,
        "date": options.get("--date", datetime.date.today().isoformat()),
        "macos": macos,
        "method": options.get("--method", METHOD),
        "word_border_offset": OFFSET,
        "documents": [],
    }
    for at in range(0, len(rest), 3):
        name, out, docx = rest[at:at + 3]
        result["documents"].append(document(
            name, pathlib.Path(out), pathlib.Path(docx)
        ))
    target.write_text(
        json.dumps(record.rounded(result), indent=1, ensure_ascii=False)
        + "\n"
    )
    for entry in result["documents"]:
        print(entry["docx"], "flags:", ", ".join(entry["flags"]) or "none")


if __name__ == "__main__":
    main()
