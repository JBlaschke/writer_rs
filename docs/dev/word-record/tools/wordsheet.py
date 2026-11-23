"""Fill the reading sheet's Word column from wordread.py's output.

usage: wordsheet.py <out root> [--write]

<out root> holds one folder per input (w01-atleast, ...), each with the
read.json and word.json that wordread.py wrote. For every row of the sheet
(predict.py's rows) the script finds the two lines the row names and prints
the gap between their baselines (C) and between their tops (Q), with the
predicted value next to it. `--write` saves the readings to
../readings.json, which predict.py puts in the sheet's Word column.

wordread.py tags the captured lines with Q's H lines in order. Where that
order is not the page's (a table row is one captured line but one Q
paragraph per cell; equations, captions and note lines are not in Q's
list or not H lines) TAGS gives the tags of the captured lines that are not
rules, top to bottom. A tag ending in "*" is a line whose first glyph is a
note mark: its baseline is the mark's, not the line's. Rows that are not a
gap between two tagged lines are in SPECIAL."""
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(HERE))
import predict  # noqa: E402

TAGS = {
    "w10": ["HA1", "HE1", "HB1", "HE2", "HC1", "HE3", "fraction", "HD1",
            "footer"],
    "w11": ["HA1", "HB1", "HC1", "HD1", "HE1", "HF1", "HG1", "HH1", "HK1",
            "HL1", "HM1", "HN1", "HP1", "HQ1", "HR1", "HS1", "HT1", "HU1",
            "HV1", "HW1", "HX1", "HY1"],
    "w12": ["HA1", "HB1", "HC1", "HN1*", "HN2", "HN3", "HP1*", "HP2", "HP3"],
    "w13": ["HA1", "figure caption", "HB1", "table caption", "HS1", "HT1",
            "HC1", "footer"],
    "w15": ["HU1", "HV1", "HW1", "HY1", "HZ1", "caption", "HZ2", "footer"],
}
# Lines past Q's last H line: the notes and the footer.
TAIL = {
    "w01": ["footer"], "w02": ["page 2"], "w03": ["footer"],
    "w04": ["footer"],
    "w06": ["footer"], "w07": ["footer"],
    "w14": ["HN1*", "HN2", "HN3", "HO1*", "HO2"],
}


def load(root, docx):
    folder = next(root.glob(docx + "-*"))
    read = json.loads((folder / "read.json").read_text())
    lines = json.loads((folder / "word.json").read_text())
    text = [line for line in read if line["tag"] != "rule"]
    if docx in TAGS:
        tags = TAGS[docx]
    else:
        tags = [line["tag"].split("=")[0] for line in text
                if line["tag"] != "+"]
        tags += TAIL.get(docx, [])
    if len(tags) != len(text):
        raise SystemExit(f"{docx}: {len(text)} captured lines, "
                         f"{len(tags)} tags")
    base = {tag: line["baseline"] for tag, line in zip(tags, text)}
    rules = [line["baseline"] for line in read if line["tag"] == "rule"]
    tops = {}
    for line in lines:
        words = line["text"].replace("\xa0", " ").split()
        key = words[0].split("=")[0] if words else ""
        if line["page"] == 1 and key and key not in tops:
            tops[key] = (line["top"], line)
    return base, rules, tops, lines


def pages(lines):
    """The tag of the first H line on each page."""
    first = {}
    for line in lines:
        words = line["text"].split()
        if words and words[0].startswith("H"):
            first.setdefault(line["page"], words[0])
    return first


# Readings by eye (method V), from the captures.
VISUAL = {
    "K15": "V: yes; one grey band per block, no seam; HQ2's bar ends where "
           "the grey does",
}


def special(key, data):
    """Readings that are not a gap between two tagged lines."""
    if key in VISUAL:
        return VISUAL[key]
    base, rules, tops, lines = data
    if key.startswith("W"):
        test = int(key[1:])
        page = {1: 2, 2: 4, 3: 6, 4: 8, 5: 10, 6: 12}[test]
        return f"P: {pages(lines)[page]}"
    if key == "N3":
        return f"C {base['HP3']:.2f}"
    if key == "N4":
        return (f"C {base['HP2'] - base['HN2']:.2f} (HN2 → HP2; "
                "F not run)")
    if key == "N5":
        separator = max(rule for rule in rules if rule < base["HN2"])
        return f"C {base['HN2'] - separator:.2f}"
    if key not in ("C1", "C2", "C3", "C4", "C5", "D30", "D31", "D32"):
        return None
    figure = next(line["top"] for line in lines if line["text"] == "/")
    caption = next(line["top"] for line in lines
                   if line["text"].startswith("Figure"))
    table = next((line["top"] for line in lines
                  if line["text"].startswith("Table")), None)
    if key in ("C1", "D30"):
        before = tops["HA1" if key == "C1" else "HZ1"][0]
        return f"Q {figure - before:.2f}"
    if key in ("C2", "D31"):
        return (f"Q {caption - figure:.2f} (box "
                f"{caption - figure - 3:.2f})")
    if key in ("C3", "D32"):
        after = tops["HB1" if key == "C3" else "HZ2"][0]
        return f"Q {after - caption:.2f}"
    if key == "C4":
        return f"Q {table - tops['HB1'][0]:.2f}"
    if key == "C5":
        return f"Q {tops['HS1'][0] - table:.2f}"
    return None


def reading(key, read, method, data):
    found = special(key, data)
    if found is not None:
        return found
    base, _, tops, _ = data
    pair = re.findall(r"\b(H[A-Z]\d+)\b", read)
    if len(pair) < 2:
        return None
    first, second = pair[0], pair[1]
    parts = []
    if first in base and second in base:
        parts.append(f"C {base[second] - base[first]:.2f}")
    if "Q" in method and first in tops and second in tops:
        parts.append(f"Q {tops[second][0] - tops[first][0]:.2f}")
    return "; ".join(parts) or None


# Rows whose prediction is a gap between line tops of unequal boxes (an
# equation, an image, a caption): Q decides. Elsewhere a C reading decides
# where there is one, the method column notwithstanding: Q's tops jitter by
# up to 0.6 pt (D1: Q 14.30, C 14.80).
TOP_ROWS = {"E1", "E2", "E3", "E4", "E5", "E6", "D22", "D23",
            "C1", "C2", "C3", "C4", "C5", "D30", "D31", "D32"}


def number(text, label):
    """The value after `label` ("C" or "Q") in a reading or prediction."""
    found = re.search(rf"\b{label} (-?\d+\.\d+)", text)
    return float(found[1]) if found else None


def flag(key, predicted, value):
    """The reading minus the prediction where it is over 0.3 pt: C against
    the predicted baseline gap, else Q against the predicted top gap ("(Q
    x)"). Predictions that are not one number are compared by hand."""
    if not value or not re.match(r"(Q |C )?\d", predicted):
        return ""
    if " or " in predicted:
        return ""
    model = float(re.search(r"\d+\.\d+", predicted)[0])
    top = number(predicted, "Q") or (
        model if predicted.startswith("Q") else None
    )
    measured = number(value, "C") if key not in TOP_ROWS else None
    if measured is None:
        measured, model = number(value, "Q"), top or model
    if measured is None or abs(measured - model) <= 0.3:
        return ""
    return f"{measured - model:+.2f}"


def main():
    root = pathlib.Path(sys.argv[1])
    predict.build()
    cache = {}
    readings = {}
    for key, docx, read, method, predicted, *_ in predict.ROWS:
        if docx not in cache:
            cache[docx] = load(root, docx)
        value = reading(key, read, method, cache[docx])
        print(f"{key:>4}  {predicted[:34]:34}  {value or '-':40}"
              f"  {flag(key, predicted, value)}")
        if value:
            readings[key] = value
    if "--write" in sys.argv:
        (HERE / "readings.json").write_text(
            json.dumps(readings, indent=1, ensure_ascii=False) + "\n"
        )


if __name__ == "__main__":
    main()
