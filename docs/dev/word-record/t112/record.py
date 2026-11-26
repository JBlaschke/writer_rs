"""Write T112's Word readings (readings.json) from wordx.py's and
wordink.py's output, each next to its prediction.

Predictions come from the DOCX alone:
- a line's baseline and the gap to the line above: scripts/xfmt/word.py's
  model, with the fonts' s and A from vendor/typst-assets (Word's own line
  top, Q, and its gap are recorded too: every line here has the same box,
  so Q's gaps should equal the baselines' but for its jitter);
- the text start: wordink.py's expected_x (direct w:ind, else the
  numbering level's, else the style's);
- a list marker: its anchor w:left − w:hanging (direct w:ind, else the
  level's), where the marker ends (lvlJc right), starts (left) or is
  centred (center); a task box: the right tab it sits at;
- a left border: from the first line's indent (w:left − w:hanging) less
  w:space to that less w:sz / 8, from direct w:pBdr or the style's.

The marker's reading is its ink edge with the glyph's side bearing
(glyphbox.swift): the advance edge where the prediction puts one.

usage: record.py <readings.json> [--date D] [--macos M]
       <name> <read dir> <in.docx> [<name> <read dir> <in.docx> ...]"""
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
# Advance, lsb and rsb in em, and the size in pt: Libertinus Serif Regular
# at 11 pt; the task boxes in Segoe UI Symbol at 9 pt (Word's DFonts).
GLYPHS = {
    "•": (0.351, 0.062, 0.061, 11), "◦": (0.351, 0.049, 0.049, 11),
    "‣": (0.375, 0.073, 0.038, 11), "1": (0.465, 0.089, 0.084, 11),
    "2": (0.465, 0.052, 0.053, 11), "3": (0.465, 0.044, 0.052, 11),
    ".": (0.220, 0.057, 0.057, 11),
    "☐": (0.8613, 0.0806, 0.0806, 9), "☒": (0.8613, 0.0806, 0.0806, 9),
}
X_FLAG = 0.5
Y_FLAG = 0.3


def twips(text):
    return int(text) / 20


def ind(xml):
    """w:left and w:hanging (pt) of the first w:ind in `xml`, or None."""
    found = re.search(r"<w:ind [^>]*/>", xml)
    if not found:
        return None
    left = re.search(r'w:left="(\d+)"', found[0])
    hanging = re.search(r'w:hanging="(\d+)"', found[0])
    return (twips(left[1]) if left else 0.0,
            twips(hanging[1]) if hanging else 0.0)


def left_border(xml):
    found = re.search(r"<w:pBdr>.*?<w:left ([^>]*)/>", xml, flags=re.S)
    if not found:
        return None
    space = re.search(r'w:space="(\d+)"', found[1])
    size = re.search(r'w:sz="(\d+)"', found[1])
    return float(space[1]), int(size[1]) / 8


def expectations(docx):
    """Per body paragraph with text: its marker anchor and justification
    and its left border, as the DOCX gives them."""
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
    body = document.split("<w:body>", 1)[1]
    result = []
    for chunk in re.findall(r"<w:p[ >].*?</w:p>", body, flags=re.S):
        if "<w:t" not in chunk:
            continue
        ppr = re.search(r"<w:pPr>.*?</w:pPr>", chunk, flags=re.S)
        ppr = ppr[0] if ppr else ""
        style = re.search(r'<w:pStyle w:val="([^"]+)"', ppr)
        sxml = style_xml.get(style[1], "") if style else ""
        entry = {}
        level = re.search(
            r'<w:ilvl w:val="(\d)"/><w:numId w:val="(\d+)"', ppr
        )
        indent = ind(ppr)
        if level:
            lvl = re.search(
                rf'<w:lvl w:ilvl="{level[1]}">.*?</w:lvl>',
                abstract[nums[level[2]]], flags=re.S
            )[0]
            left, hanging = indent or ind(lvl)
            jc = re.search(r'<w:lvlJc w:val="(\w+)"', lvl)[1]
            entry["marker"] = {"anchor": left - hanging, "jc": jc}
        tab = re.search(r'<w:tab w:val="right" w:pos="(\d+)"', ppr)
        box = re.search(r"<w:t[^>]*>([☐☒])", chunk)
        if tab and box:
            entry["marker"] = {
                "anchor": twips(tab[1]), "jc": "right", "text": box[1]
            }
        border = left_border(ppr) or left_border(sxml)
        if border:
            left, hanging = indent or ind(sxml) or (0.0, 0.0)
            space, width = border
            first = left - hanging
            entry["border"] = [first - space - width, first - space]
        result.append(entry)
    return result


def marker_reading(ink, text, jc):
    """Where the marker `text` ends, starts or is centred, from its ink
    edges and the glyphs' side bearings."""
    if not text or text[0] not in GLYPHS or text[-1] not in GLYPHS:
        return None
    advance = sum(GLYPHS[c][0] * GLYPHS[c][3] for c in text if c in GLYPHS)
    start = ink[0] - GLYPHS[text[0]][1] * GLYPHS[text[0]][3]
    end = ink[1] + GLYPHS[text[-1]][2] * GLYPHS[text[-1]][3]
    return {"right": end, "left": start,
            "center": (start + end) / 2 if advance else None}[jc]


def document(name, out, docx):
    info = json.loads((out / "word.json").read_text())
    ink = json.loads((out / "ink.json").read_text())
    fonts = metrics.lookup(word.families(docx), [str(FONTS)])
    _, lines = word.model(docx, fonts)
    lines = [
        line for line in lines if line["page"] == 1 and line["text"].strip()
    ]
    expect = expectations(docx)
    readings = ink["lines"]
    if not len(lines) == len(readings) == len(expect):
        raise SystemExit(
            f"{name}: {len(lines)} model lines, "
            f"{len(readings)} read, {len(expect)} paragraphs"
        )
    rows, flags = [], []
    above = None
    columns = zip(lines, readings, expect, ink["expected_x"])
    for line, read, want, text_x in columns:
        tag = read["tag"]
        row = {
            "tag": tag, "style": read["style"],
            "baseline": read["baseline"], "model": line["y"],
        }
        row["q_top"] = read["q_top"]
        if above:
            row["gap"] = read["baseline"] - above[0]
            row["gap_model"] = line["y"] - above[1]
            row["q_gap"] = read["q_top"] - above[2]
            if abs(row["gap"] - row["gap_model"]) > Y_FLAG:
                flags.append(f"{tag} gap")
        above = (read["baseline"], line["y"], read["q_top"])
        row["text_x"] = read["text_x"]
        row["text_x_pred"] = text_x
        pairs = [("text_x", "text_x_pred")]
        if "marker" in want and "marker_ink" in read:
            marker = want["marker"].get("text") or read["list"]
            row["marker"] = marker
            row["marker_ink"] = read["marker_ink"]
            row["marker_jc"] = want["marker"]["jc"]
            row["marker_x"] = marker_reading(
                read["marker_ink"], marker, want["marker"]["jc"]
            )
            row["marker_x_pred"] = want["marker"]["anchor"]
            pairs.append(("marker_x", "marker_x_pred"))
        if "border" in want and "border" in read:
            row["border"] = read["border"]
            row["border_pred"] = want["border"]
            for side in (0, 1):
                if abs(read["border"][side] - want["border"][side]) > X_FLAG:
                    flags.append(f"{tag} border")
                    break
        for got, pred in pairs:
            if row.get(got) is not None and abs(row[got] - row[pred]) > X_FLAG:
                flags.append(f"{tag} {got}")
        rows.append(row)
    return {
        "docx": name, "copy": info["name"], "word": info["word"],
        "zoom": info["zoom"], "scale": info["scale"],
        "pt_per_px": info["pt_per_px"], "embedded": info["embedded"],
        "x_offset": ink["x_offset"], "lines": rows, "flags": flags,
    }


def rounded(value):
    if isinstance(value, float):
        return round(value, 2)
    if isinstance(value, list):
        return [rounded(item) for item in value]
    if isinstance(value, dict):
        return {key: rounded(item) for key, item in value.items()}
    return value


def main():
    args = sys.argv[1:]
    options = {}
    for key in ("--date", "--macos"):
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
        "date": options.get("--date", datetime.date.today().isoformat()),
        "macos": macos,
        "method": "C: captures at 0.2 pt per pixel (wordx.py, wordink.py)",
        "documents": [],
    }
    for at in range(0, len(rest), 3):
        name, out, docx = rest[at:at + 3]
        result["documents"].append(document(
            name, pathlib.Path(out), pathlib.Path(docx)
        ))
    target.write_text(
        json.dumps(rounded(result), indent=1, ensure_ascii=False) + "\n"
    )
    for entry in result["documents"]:
        print(entry["docx"], "flags:", ", ".join(entry["flags"]) or "none")


if __name__ == "__main__":
    main()
