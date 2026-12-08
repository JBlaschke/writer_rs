#!/usr/bin/env python3
"""The cross-format measurement harness (T102, docs/dev/xfmt-harness.md).

usage: run.py [--writer BIN] [--out DIR] [--manifest FILE]
              [--check | --update] [--strict] [--verbose] [NAME ...]
       run.py [--writer BIN] [--out DIR] --doc FILE [--config FILE]
              [--media print|screen] [--root SELECTOR] [--width PX]

Builds each reference document of tests/xfmt/xfmt.toml (or the one --doc
names) as HTML, PDF, DOCX and Typst source with writer, reads every text
baseline of the PDF (Ghostscript txtwrite at 7200 dpi), of Chrome's screen
layout of the HTML and of Chrome's printed PDF of it (one headless Chrome
over the DevTools protocol, cdp-print.mjs), and computes Word's from the
DOCX's XML (word.py). It prints one table per document, one row per gap
between consecutive PDF lines, and a summary line.

--check compares each table with tests/xfmt/expected/<name>.txt and exits 1
when one differs; --update writes them. Exit status 2: a document could not
be built or measured. --strict also exits 1 when a check is outside
tolerance: a row, a printed baseline off the grid or the printed mean.

Each document is built in <out>/<name>, a folder the harness marks as its
own (BUILD_MARK). It empties that folder on each run and refuses to touch
one there that it did not make.

Python 3.11 or later, standard library only; Node 22 or later; Ghostscript;
Google Chrome or Chromium (CHROME_PATH)."""
import argparse
import difflib
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import baselines  # noqa: E402
import metrics  # noqa: E402
import strokes  # noqa: E402
import word  # noqa: E402

PT_PER_PX = 0.75
WORD_TOLERANCE = 0.3
SCREEN_TOLERANCE = 0.3
PRINT_TOLERANCE = 0.5
# The screen's and the print's tolerance on the x rows of a line that a
# design div centres or right-aligns (T117).
X_TOLERANCE = 0.5
# The screen layout's blocks whose aligned lines get those rows: a
# paragraph's or heading's middle or end, and code's start.
TEXT_BLOCKS = {"p", "h1", "h2", "h3", "h4", "h5", "h6"}
CODE_BLOCKS = {"pre", "code"}
# The style of Word's bibliography entries, whose x rows the table shows.
BIBLIOGRAPHY = "bibliography"
MEAN_TOLERANCE = 0.1
MEAN_MINIMUM = 8
GRID = 0.75
GRID_TOLERANCE = 0.01
PROFILE_PREFIX = "xfmt-chrome-"
DEFAULT_ROOT = "[data-writer-document]"
CHROME_TIMEOUT = 300
MANIFEST = ROOT / "tests" / "xfmt" / "xfmt.toml"
RELEASE_WRITER = ROOT / "target" / "release" / "writer"
BUILD_MARK = ".xfmt-build"


class Failure(Exception):
    pass


# What measuring a document can raise; the document then fails (exit 2).
MEASURE_ERRORS = (
    Failure, OSError, subprocess.CalledProcessError, ValueError, KeyError
)


# Sources ---------------------------------------------------------------

def fresh(target):
    """Makes `target` an empty folder of the harness's own. A folder that is
    there already is removed only when the harness made it (it holds
    BUILD_MARK) or when it is empty."""
    if target.exists():
        if not (target / BUILD_MARK).is_file() and any(target.iterdir()):
            raise Failure(
                f"{target} exists and run.py did not make it; remove it or "
                "pass another --out"
            )
        shutil.rmtree(target)
    target.mkdir(parents=True)
    (target / BUILD_MARK).write_text(
        "Made by scripts/xfmt/run.py, which empties this folder on each "
        "run.\n"
    )


def build(doc, writer, out):
    """Builds `doc` into the folder `out`; returns the paths of its
    outputs."""
    if doc.get("html"):
        return {"html": doc["html"]}
    source = doc["source"]
    command = [
        str(writer), "--quiet", "build", str(source),
        "--to", "html,pdf,docx,typst", "-o", str(out)
    ]
    if doc.get("config"):
        command[3:3] = ["--config", str(doc["config"])]
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode != 0:
        raise Failure(f"writer build failed: {done.stderr.strip()}")
    stem = source.stem
    paths = {kind: out / f"{stem}.{kind}" for kind in ("html", "pdf", "docx")}
    for kind, path in paths.items():
        if not path.exists():
            raise Failure(f"writer wrote no {kind}: {path}")
    paths["design"] = out / f"{stem}_assets" / "writer-design.json"
    return paths


def wrapper(reference):
    """`word.model`'s `wrap`: a line's texts as the `reference` lines
    break it."""

    def wrap(text):
        """The reference lines that, joined, make `text`, when it takes
        more than one. Where the text goes on to another page, the lines
        between (the page's furniture, a table's repeated head) are passed
        over (T117)."""
        whole = squash(text)
        for start, line in enumerate(reference):
            if not line["full"] or not whole.startswith(line["full"]):
                continue
            parts = [line["text"]]
            joined = line["full"]
            page = line["page"]
            index = start + 1
            while joined != whole and index < len(reference):
                ahead = [
                    at for at in range(index, min(index + 8, len(reference)))
                    if at == index or reference[at]["page"] != page
                ]
                found = next(
                    (
                        at for at in ahead
                        if whole.startswith(joined + reference[at]["full"])
                    ),
                    None
                )
                if found is None:
                    break
                parts.append(reference[found]["text"])
                joined += reference[found]["full"]
                page = reference[found]["page"]
                index = found + 1
            if joined == whole and len(parts) > 1:
                return parts
        return None

    return wrap


def word_lines(doc, paths, reference):
    """Word's lines from the model, with line breaks borrowed from the
    reference layout, and its page geometry (`word.model`'s: the footnote
    separators' rules, the header and footer lines and their rules), or
    None without a DOCX."""
    if "docx" not in paths:
        return [], None
    names = word.families(paths["docx"])
    known = {}
    if paths["design"].exists():
        design = json.loads(paths["design"].read_text())
        for family, line in design.get("lines", {}).items():
            known[family.lower()] = (line["single"], line["ascent"])
    dirs = [doc["dir"], ROOT / "vendor" / "typst-assets" / "files" / "fonts"]
    dirs = [str(d) for d in dirs]
    known.update(metrics.lookup(names - known.keys(), dirs))
    measure = measurer(metrics.files(names, dirs))

    wrap = wrapper(reference)
    page, lines, _ = word.model_keep(paths["docx"], known, wrap, measure)
    lines = [
        dict(line, key=key(line["text"]), full=squash(line["text"]))
        for line in lines if line["text"]
    ]
    page["furniture"] = [
        dict(line, key=key(line["text"]), full=squash(line["text"]))
        for line in page["furniture"] if line["text"]
    ]
    return lines, page


def measurer(files):
    """Word's `measure`: the width in pt of a list of (text, (family,
    size, kerned, ligated, small caps)), each piece set as one run
    (`metrics.shaper`) from its family's file in `files`: with the font's
    standard ligatures where Word forms them (`w14:ligatures`), with its
    kerning pairs between the glyphs where Word kerns the piece
    (`w:kern`), and in Word's synthetic small capitals (`word.small_caps`)
    under `w:smallCaps` (T118 and its Word record); or None for a family
    or a character it does not have. Pairs and ligatures across pieces are
    not formed. Flags left out are off."""
    shapers = {}

    def measure(pieces):
        width = 0.0
        for text, font in pieces:
            path = files.get((font[0] or "").lower()) if font else None
            if path is None:
                return None
            if path not in shapers:
                shapers[path] = metrics.shaper(path)
            kerned, ligated, small = (tuple(font[2:]) + (False,) * 3)[:3]
            parts = (
                word.small_caps(text, font[1]) if small
                else [(text, font[1])]
            )
            for part, size in parts:
                em = shapers[path](part, kerned, ligated)
                if em is None:
                    return None
                width += em * size
        return width

    return measure


def squash(text):
    return re.sub(r"\s+", "", text)


MARKER = re.compile(r"^(?:[^\w\s]|\d+[.)]|[a-zA-Z][.)]|[ivxlc]+[.)])\s+")
TASK = re.compile(r"^[☐☑☒]\s*")
# A code line's number: Word and the PDF set it as text, HTML in ::before,
# which the screen layout does not read (T113). A footnote's number: Word
# and the PDF set it as text before the note's first line, the PDF with no
# space after it, HTML as its list item's marker (T115).
LINE_NUMBER = re.compile(r"^\d+\s*(?=[A-Z]{2}\d)")
# HTML's link back from an endnote to its reference (T115).
BACK_LINK = re.compile("[\u21a9\ufe0e]")
LEADER = re.compile(r"(?:\s*[.·…]){3,}\s*\S*$")


def key(text):
    """What lines are matched by across formats: the text without an
    endnote's link back, a code line's or a footnote's number, a list
    marker, a task's box (after a marker or in its place; HTML's box is a
    checkbox, not text), a leader and page number, or spaces, in one case
    (a style's `case` changes the PDF's text, not Word's or the page's);
    its first 16 characters."""
    text = LINE_NUMBER.sub("", BACK_LINK.sub("", text).strip())
    text = TASK.sub("", MARKER.sub("", text))
    text = LEADER.sub("", text)
    return squash(text).casefold()[:16]


def pdf_lines(path):
    """The PDF's lines; `left`, `right` (the last part's right end) and
    `parts` (each (left, text)) in pt from the page's left edge. A line
    that is only an endnote's link back (in Chrome's printed PDF) is left
    out."""
    return [
        {
            "page": row["page"], "y": row["y"], "text": row["text"],
            "size": row["size"], "key": key(row["text"]),
            "full": squash(row["text"]), "left": row["left"],
            "right": max(right for _, right, _, _ in row["parts"]),
            "parts": [(left, text) for left, _, _, text in row["parts"]],
        }
        for row in baselines.rows(path) if not link_only(row["text"])
    ]


def screen_lines(path):
    """The screen layout's lines; `left`, `right` and `parts` in pt from
    the measured element's content edge, `note` for a line of HTML's
    endnotes, `block` its block's tag and `styled` the design style of the
    nearest div that has one (`data-style`). A line that is only an
    endnote's link back is left out."""
    rows = json.loads(Path(path).read_text())
    return [
        {
            "page": None, "y": row["baseline"] * PT_PER_PX,
            "text": row["text"], "offset": row["offset"] * PT_PER_PX,
            "style": row["style"] or row["className"] or row["block"],
            "key": key(row["text"]), "full": squash(row["text"]),
            "left": row.get("left", 0.0) * PT_PER_PX,
            "right": max(
                (right for _, right, _ in row.get("parts", [])),
                default=row.get("left", 0.0)
            ) * PT_PER_PX,
            "block": row.get("block"), "styled": row.get("style"),
            "parts": [
                (left * PT_PER_PX, text)
                for left, _, text in row.get("parts", [])
            ],
            "note": row.get("note", False),
        }
        for row in rows if row["text"] and not link_only(row["text"])
    ]


def link_only(text):
    """Whether a line holds only an endnote's link back."""
    return bool(BACK_LINK.search(text)) and not BACK_LINK.sub("", text).strip()


# Chrome ----------------------------------------------------------------

def run_chrome(jobs, verbose):
    """Runs cdp-print.mjs over `jobs` in one Chrome; returns Chrome's
    version and what the client wrote to stderr. However this ends (an
    error, a timeout, Ctrl-C, SIGTERM), no process of this run's Chrome
    profile outlives it and the profile is removed."""
    if not jobs:
        return None, ""
    stdout = stderr = ""
    proc = None
    profile = tempfile.mkdtemp(prefix=PROFILE_PREFIX)
    try:
        proc = subprocess.Popen(
            ["node", str(HERE / "cdp-print.mjs"), "-", "--profile", profile],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.PIPE, text=True, start_new_session=True
        )
        stdout, stderr = proc.communicate(
            json.dumps(jobs, indent=1), timeout=CHROME_TIMEOUT
        )
    except subprocess.TimeoutExpired:
        stderr = f"cdp-print: no result in {CHROME_TIMEOUT} s"
    except OSError as error:
        stderr = f"cdp-print: cannot start node: {error}"
    finally:
        stop(proc, profile)
    version = stdout.splitlines()[0] if stdout else None
    if verbose and stderr.strip():
        print(stderr.strip(), file=sys.stderr)
    return version, stderr


def stop(proc, profile):
    """Ends cdp-print (SIGTERM lets it close Chrome), then kills anything
    still running with the profile and removes it."""
    for sig, wait in ((signal.SIGTERM, 5), (signal.SIGKILL, 5)):
        if proc is None or proc.poll() is not None:
            break
        try:
            os.killpg(proc.pid, sig)
            proc.wait(wait)
        except (ProcessLookupError, subprocess.TimeoutExpired):
            pass
    for _ in range(20):
        found = subprocess.run(
            ["pgrep", "-f", profile], capture_output=True, text=True
        ).stdout.split()
        if not found:
            break
        for pid in found:
            try:
                os.kill(int(pid), signal.SIGKILL)
            except (ProcessLookupError, ValueError):
                pass
        time.sleep(0.1)
    shutil.rmtree(profile, ignore_errors=True)


def chrome_failure(stderr, html):
    """Why Chrome gave no layout of `html`: the client's line about it,
    else its last line."""
    lines = [line for line in stderr.splitlines() if line.strip()]
    about = [line for line in lines if str(html) in line]
    why = about[0] if about else (lines[-1] if lines else None)
    return "Chrome did not measure the HTML" + (f": {why}" if why else "")


# Matching and the table -------------------------------------------------

def match(reference, other):
    """Index in `other` of each reference line, by key, in order."""
    found = {}
    matcher = difflib.SequenceMatcher(
        None, [line["key"] for line in reference],
        [line["key"] for line in other], autojunk=False
    )
    for a, b, size in matcher.get_matching_blocks():
        for step in range(size):
            found[a + step] = b + step
    return found


def fmt(value, width=7):
    return f"{value:{width}.2f}" if value is not None else f"{'-':>{width}}"


def short(text, width=22):
    text = LEADER.sub("", text)
    return text if len(text) <= width else text[:width - 1] + "…"


def off_grid(y):
    return abs(y - GRID * round(y / GRID)) > GRID_TOLERANCE


def after_label(line, label, edge):
    """Where the text after a bibliography entry's label starts on `line`
    (pt from the text edge, `edge` for a PDF's page edge): the left of the
    first part after the parts that make the label, or None where no run
    of whole parts makes it."""
    if line is None or label is None or edge is None:
        return None
    want = squash(label)
    seen = ""
    for left, text in line["parts"]:
        if seen == want:
            return left - edge
        seen += squash(text)
        if not want.startswith(seen):
            return None
    return None


def aligned(screen, aligns):
    """Which x row a screen line gets when the design style of its nearest
    styled div centres or right-aligns it (`aligns`: each style's
    alignment by its casefolded name; T117): `start` for code, which
    starts at the div's start in every format (C68), `middle` for a
    centred paragraph's or heading's line, `end` for a right-aligned one,
    else None. A list item's line, whose marker HTML does not read, and a
    table's cells, which keep their column's alignment, get none."""
    align = aligns.get((screen.get("styled") or "").casefold())
    if align not in ("center", "right"):
        return None
    if screen.get("block") in CODE_BLOCKS:
        return "start"
    if screen.get("block") not in TEXT_BLOCKS:
        return None
    return "middle" if align == "center" else "end"


def aligned_x(line, what, origin):
    """Where `line` starts (`start`), has its middle (`middle`) or ends
    (`end`), in pt from `origin`; None without a line."""
    if line is None:
        return None
    if what == "start":
        return line["left"] - origin
    if what == "middle":
        return (line["left"] + line["right"]) / 2 - origin
    return line["right"] - origin


def separator(strokes_found, line, previous):
    """The PDF's footnote separator above the first note line `line`: the
    nearest stroke of its page above it and below the line `previous`
    that is not a rectangle's edge, or None."""
    above = None
    if previous is not None and previous["page"] == line["page"]:
        above = previous["y"]
    found = [
        stroke for stroke in strokes_found
        if stroke["page"] == line["page"] and not stroke["rect"]
        and stroke["y"] < line["y"]
        and (above is None or stroke["y"] > above)
    ]
    return max(found, key=lambda stroke: stroke["y"]) if found else None


def table(name, sources, rules=None, edge=None, aligns=None):
    """The rows and the summary of one document, as text lines, the number
    of rows compared and the number of checks outside tolerance.

    The rows follow the reference flow, the PDF's lines (the screen
    layout's when there is no PDF). A line that neither the screen layout
    nor Word's body has, furniture of the PDF, is shown at its position
    from the page top, with Word's header or footer line of the same text
    on the same page (`sources["wordf"]`, T116) and the print's. Every
    other line gets a row: its position from the page top when it is the
    first on its page, else its gap to the line before. After the last
    row, a row for each of Word's header and footer rules (`rules`'s
    `furniture`) compares its centre with the PDF's nearest horizontal
    stroke on that page on the same half of the page (`rules`'s `page`,
    Word's page geometry); the print's rules are borders, which the
    harness does not read.

    Footnotes (T115): the gap from the body to a page's first note is
    compared between Word and the PDF only (HTML's endnotes follow the
    body, exception 1); before it, rows compare the separator's rule (its
    centre's y and its length) in Word and the PDF (`rules`: their rules,
    `strokes.horizontal`'s and `word.model`'s). After a line of Word's
    bibliography, x rows compare where it starts, in pt from the text
    edge (the PDF's at `edge` from its page's left edge, as the print's),
    and, after a label, where its text starts. After a note's first line
    in Word, x rows compare Word's and the PDF's x of its number and of
    its text after the number. After a line that a design div centres or
    right-aligns (`aligns`, `aligned`; T117), an x row compares the PDF's,
    the screen's and the print's middle or end of it, or a code line's
    start, from the text edge, the screen's and the print's within
    X_TOLERANCE; Word's model has no x for them, and a note's line has no
    such row (HTML's endnotes are an indented list, exception 1).

    Outside tolerance are each row with a fault, each printed baseline off
    the 0.75 pt grid and the printed mean gap when it is outside."""
    rules = rules or {}
    aligns = aligns or {}
    pdf = sources.get("pdf") or []
    reference = pdf or sources.get("screen") or []
    others = {
        kind: (lines, match(reference, lines))
        for kind, lines in sources.items() if lines
    }
    body = [
        found for kind, (lines, found) in others.items()
        if kind in ("screen", "word") and lines is not reference
    ]

    def get(kind, index):
        if kind not in others or index is None:
            return None
        lines, found = others[kind]
        return lines[found[index]] if index in found else None

    def residual(index):
        """c of the line: Chrome's offset of its block's first baseline
        minus Word's part of the box above the baseline (R13 §3.2), less
        what a raised run adds to it in Word only (T115's Word record)."""
        screen, model = get("screen", index), get("word", index)
        if screen is None or model is None:
            return None
        return screen["offset"] - (model["above"] - model.get("lift", 0.0))

    def noted(index):
        """Whether the line is a footnote's (Word's) or an endnote's
        (HTML's)."""
        return index is not None and any(
            (get(kind, index) or {}).get("note")
            for kind in ("word", "screen")
        )

    out = [
        f"== {name}",
        f"{'Word':>7} {'PDF':>7} {'screen':>7} {'scr+c':>7} "
        f"{'print':>7}  {'verdict':<18} line"
    ]
    checked = outside = 0
    print_gaps = []
    shift = word_shift = 0
    last = None

    def row(values, faults, compared, label):
        nonlocal checked, outside
        verdict = " ".join(faults) if faults else ("ok" if compared else "-")
        checked += compared
        outside += bool(faults)
        out.append(
            f"{fmt(values.get('word'))} {fmt(values.get('pdf'))} "
            f"{fmt(values.get('screen'))} {fmt(values.get('scr+c'))} "
            f"{fmt(values.get('print'))}  {verdict:<18} {label}"
        )

    def compare(values, label, word_only=False, tolerance=None):
        """A row of values that the PDF's is the reference for;
        `tolerance`, when given, is the screen's and the print's."""
        faults = []
        compared = False
        limits = (
            ("word", "W", WORD_TOLERANCE),
            ("screen", "H", tolerance or SCREEN_TOLERANCE),
            ("print", "Pr", tolerance or PRINT_TOLERANCE)
        )
        for kind, letter, limit in limits[:1] if word_only else limits:
            if values.get(kind) is None or values.get("pdf") is None:
                continue
            compared = True
            diff = values[kind] - values["pdf"]
            if abs(diff) > limit:
                faults.append(f"{letter}{diff:+.2f}")
        row(values, faults, compared, label)

    def rule_rows(index, previous):
        """The rows of the separator above the first note line `index`."""
        line = reference[index]
        model = get("word", index)
        page = model["page"] if model else line["page"]
        drawn = [
            rule for rule in rules.get("word", []) if rule["page"] == page
        ]
        drawn = drawn[0] if drawn else None
        stroke = separator(rules.get("pdf", []), line, previous)
        if drawn is None and stroke is None:
            return
        where = []
        if stroke is not None:
            where.append(f"PDF {stroke['width']:.2f} {stroke['color']}")
        if drawn is not None:
            where.append(f"Word {drawn['width']:.2f} {drawn['color']}")
        compare(
            {
                "word": drawn and drawn["y"],
                "pdf": stroke and stroke["y"],
            },
            f"p{line['page']} rule: y ({', '.join(where)})", True
        )
        compare(
            {
                "word": drawn and drawn["length"],
                "pdf": stroke and stroke["x1"] - stroke["x0"],
            },
            f"p{line['page']} rule: length", True
        )

    def furniture_rule_rows():
        """The rows of Word's header and footer rules: each centre's y
        against the PDF's nearest horizontal stroke of its page on its half
        of the page, so that furniture taller than its margin (exception
        37) still finds its rule."""
        page = rules.get("page")
        if not pdf or page is None:
            return
        middle = page["height"] / 2
        for drawn in rules.get("furniture", []):
            header = drawn["kind"] == "header"
            found = [
                stroke for stroke in rules.get("pdf", [])
                if stroke["page"] == drawn["page"] and not stroke["rect"]
                and (
                    stroke["y"] < middle if header else stroke["y"] > middle
                )
            ]
            stroke = min(
                found, key=lambda stroke: abs(stroke["y"] - drawn["y"]),
                default=None
            )
            where = []
            if stroke is not None:
                where.append(f"PDF {stroke['width']:.2f} {stroke['color']}")
            where.append(f"Word {drawn['width']:.2f} {drawn['color']}")
            compare(
                {"word": drawn["y"], "pdf": stroke and stroke["y"]},
                f"p{drawn['page']} {drawn['kind']} rule: y "
                f"({', '.join(where)})", True
            )

    def x_rows(index):
        """The x rows of a line of Word's bibliography or of a note's
        first line."""
        model = get("word", index)
        if not pdf or model is None or model.get("x") is None:
            return
        if model.get("text_x") is not None:
            note_rows(index, model)
            return
        if (model["style"] or "").casefold() != BIBLIOGRAPHY:
            return
        line = reference[index]
        printed, screen = get("print", index), get("screen", index)
        starts = {
            "word": model["x"],
            "pdf": line["left"] - edge if edge is not None else None,
            "screen": screen["left"] if screen else None,
            "print": (
                printed["left"] - edge
                if printed and edge is not None else None
            ),
        }
        if not model.get("para_first"):
            compare(starts, f"x: {short(line['text'])} (continuation)")
            return
        what = "label" if model.get("label") else "start"
        compare(starts, f"x: {short(line['text'])} ({what})")
        if model.get("label"):
            label = model["label"]
            compare(
                {
                    "word": model.get("tab_x"),
                    "pdf": after_label(line, label, edge),
                    "screen": after_label(screen, label, 0.0),
                    "print": after_label(printed, label, edge),
                },
                f"x: {short(line['text'])} (text)"
            )

    def note_rows(index, model):
        """The x rows of a note's first line in Word and the PDF (HTML's
        endnotes number their list, exception 1): its number's and its
        text's after it."""
        line = reference[index]
        number = re.match(r"\d+", line["text"])
        if number is None or edge is None:
            return
        compare(
            {"word": model["x"], "pdf": line["left"] - edge},
            f"x: {short(line['text'])} (number)", True
        )
        compare(
            {
                "word": model["text_x"],
                "pdf": after_label(line, number.group(), edge),
            },
            f"x: {short(line['text'])} (text)", True
        )

    def aligned_rows(index):
        """The x row of a line that a design div centres or right-aligns,
        or of code in such a div."""
        screen = get("screen", index)
        if not pdf or edge is None or screen is None or noted(index):
            return
        what = aligned(screen, aligns)
        if what is None:
            return
        line = reference[index]
        compare(
            {
                "pdf": aligned_x(line, what, edge),
                "screen": aligned_x(screen, what, 0.0),
                "print": aligned_x(get("print", index), what, edge),
            },
            f"x: {short(line['text'])} ({what})", tolerance=X_TOLERANCE
        )

    for index, line in enumerate(reference):
        values = dict.fromkeys(("word", "pdf", "screen", "scr+c", "print"))
        faults = []
        compared = False
        printed = get("print", index)
        note = noted(index)
        furniture = body and not any(index in found for found in body)
        if (
            pdf and printed and not note
            and printed["page"] - line["page"] != shift
        ):
            shift = printed["page"] - line["page"]
            faults.append(f"Pr page {printed['page']}")
            compared = True
        # C80: Word's model puts the line on another page than the PDF,
        # relative to the pages before (a page broken elsewhere).
        modelled = get("word", index)
        if (
            pdf and modelled and modelled["anchored"] and not note
            and modelled["page"] - line["page"] != word_shift
        ):
            word_shift = modelled["page"] - line["page"]
            faults.append(f"W page {modelled['page']}")
            compared = True
        if furniture:
            values["pdf"] = line["y"]
            placed = get("wordf", index)
            if placed and placed["page"] == line["page"]:
                values["word"] = placed["y"]
                compared = True
                diff = placed["y"] - line["y"]
                if abs(diff) > WORD_TOLERANCE:
                    faults.append(f"W{diff:+.2f}")
            if printed and printed["page"] == line["page"]:
                values["print"] = printed["y"]
                compared = True
                diff = printed["y"] - line["y"]
                if abs(diff) > PRINT_TOLERANCE:
                    faults.append(f"Pr{diff:+.2f}")
            label = f"p{line['page']} at: {short(line['text'])}"
        else:
            up, last = last, index
            previous = reference[up] if up is not None else None
            model = get("word", index)
            c = residual(index)
            top = previous is None or (
                line["page"] is not None and previous["page"] != line["page"]
            )
            # The body's last line to the page's first note: HTML's
            # endnotes follow the body (exception 1).
            entry = note and not noted(up)
            if entry and pdf:
                rule_rows(index, previous)
            if top:
                values["pdf"] = line["y"] if pdf else None
                if model and model["anchored"] and model["first"]:
                    values["word"] = model["y"]
                if printed:
                    values["print"] = printed["y"]
                    if (
                        pdf and c is not None
                        and printed["page"] == line["page"]
                    ):
                        compared = True
                        diff = printed["y"] - c - line["y"]
                        if abs(diff) > PRINT_TOLERANCE:
                            faults.append(f"Pr{diff:+.2f}")
                label = f"p{line['page'] or 1} top: {short(line['text'])}"
            else:
                values["pdf"] = line["y"] - previous["y"] if pdf else None
                upper = get("word", up)
                if (
                    model and upper and model["segment"] == upper["segment"]
                    and model["page"] == upper["page"]
                ):
                    values["word"] = model["y"] - upper["y"]
                screen, upper = get("screen", index), get("screen", up)
                c_up = residual(up)
                if screen and upper and not entry:
                    values["screen"] = screen["y"] - upper["y"]
                    if c is not None and c_up is not None:
                        values["scr+c"] = values["screen"] - (c - c_up)
                upper = get("print", up)
                if (
                    printed and upper and not entry
                    and printed["page"] == upper["page"]
                ):
                    values["print"] = printed["y"] - upper["y"]
                    if pdf and c is not None and c_up is not None:
                        print_gaps.append(
                            values["print"] - (c - c_up) - values["pdf"]
                        )
                label = f"{short(previous['text'])} → {short(line['text'])}"
            shown = get("screen", index) or {}
            style = (model or {}).get("style") or shown.get("style")
            if style:
                label += f" ({style})"
            if pdf and values["word"] is not None:
                compared = True
                diff = values["word"] - values["pdf"]
                if abs(diff) > WORD_TOLERANCE:
                    faults.append(f"W{diff:+.2f}")
            if pdf and values["scr+c"] is not None:
                compared = True
                diff = values["scr+c"] - values["pdf"]
                if abs(diff) > SCREEN_TOLERANCE:
                    faults.append(f"H{diff:+.2f}")
        row(values, faults, compared, label)
        if not furniture:
            x_rows(index)
            aligned_rows(index)
    furniture_rule_rows()
    notes = ""
    printed = sources.get("print") or []
    if printed:
        off = [line for line in printed if off_grid(line["y"])]
        outside += len(off)
        notes = (
            f"; print: {len(printed)} baselines, {len(off)} off the "
            f"{GRID} pt grid"
        )
        for line in off:
            out.append(
                f"off grid: p{line['page']} {line['y']:.2f} "
                f"{short(line['text'])}"
            )
        if print_gaps:
            mean = sum(print_gaps) / len(print_gaps)
            verdict = ""
            if len(print_gaps) >= MEAN_MINIMUM:
                within = abs(mean) <= MEAN_TOLERANCE
                verdict = " ok" if within else " outside"
                outside += not within
            notes += (
                f", mean gap after c {mean:+.2f} pt against the PDF over "
                f"{len(print_gaps)} gaps{verdict}"
            )
    out.append(
        f"xfmt result: {name}: {checked} gaps checked, {outside} outside "
        f"tolerance{notes}"
    )
    return out, checked, outside


# Driver ----------------------------------------------------------------

def text_edge(paths):
    """The text area's left edge in the PDF and the print, pt from the
    page's left edge: the design's left page margin, or None."""
    design = paths.get("design")
    if design is None or not design.exists():
        return None
    margin = json.loads(design.read_text()).get("page", {}).get("margin")
    return (margin or {}).get("left")


def alignments(paths):
    """The alignment of each of the design's styles that sets one, by its
    casefolded name, as HTML's `data-style` names a div's style."""
    design = paths.get("design")
    if design is None or not design.exists():
        return {}
    styles = json.loads(design.read_text()).get("styles") or {}
    return {
        name.casefold(): style["align"]
        for name, style in styles.items() if style.get("align")
    }


def load_manifest(path, names):
    manifest = tomllib.loads(path.read_text())
    docs = []
    for entry in manifest.get("doc", []):
        doc = dict(entry)
        for field in ("source", "html", "config"):
            if doc.get(field):
                doc[field] = (path.parent / doc[field]).resolve()
        main = doc.get("source") or doc.get("html")
        doc.setdefault("name", main.stem)
        doc["dir"] = main.parent
        if not names or doc["name"] in names:
            docs.append(doc)
    missing = set(names) - {doc["name"] for doc in docs}
    if missing:
        raise SystemExit(f"run.py: not in the manifest: {sorted(missing)}")
    return docs


def main():
    parser = argparse.ArgumentParser(
        description="Cross-format baseline tables (docs/dev/xfmt-harness.md)"
    )
    parser.add_argument("names", nargs="*", help="documents of the manifest")
    parser.add_argument(
        "--writer", default=os.environ.get("XFMT_WRITER", RELEASE_WRITER)
    )
    parser.add_argument("--out", default=ROOT / "target" / "xfmt")
    parser.add_argument("--manifest", default=MANIFEST)
    parser.add_argument("--doc", help="one document (.md, or .html as is)")
    parser.add_argument("--config", help="writer.toml for --doc")
    parser.add_argument(
        "--media", default="print",
        help="CSS media of --doc's screen layout; the print is always print"
    )
    parser.add_argument("--root", default=DEFAULT_ROOT)
    parser.add_argument("--width", type=float)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--update", action="store_true")
    parser.add_argument("--strict", action="store_true")
    parser.add_argument("--verbose", action="store_true")
    args = parser.parse_args()
    if args.doc and (args.check or args.update or args.names):
        parser.error("--doc takes no NAME, --check or --update")
    # Ctrl-C, SIGTERM and SIGHUP end the run through run_chrome's finally.
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, lambda number, _: sys.exit(128 + number))
    started = time.monotonic()
    out = Path(args.out).resolve()
    writer = Path(args.writer).resolve()
    if args.doc:
        path = Path(args.doc).resolve()
        doc = {
            "name": path.stem, "dir": path.parent, "media": args.media,
            "root": args.root, "width": args.width
        }
        doc["html" if path.suffix == ".html" else "source"] = path
        if args.config:
            doc["config"] = Path(args.config).resolve()
        docs = [doc]
        expected_dir = None
    else:
        manifest = Path(args.manifest).resolve()
        docs = load_manifest(manifest, args.names)
        expected_dir = manifest.parent / "expected"
    out.mkdir(parents=True, exist_ok=True)

    errors = {}
    jobs = []
    built = {}
    for doc in docs:
        name = doc["name"]
        target = out / name
        try:
            if doc.get("source") and not writer.exists():
                raise Failure(
                    f"no writer binary at {writer}; build it with "
                    "`cargo build --release` or pass --writer"
                )
            fresh(target)
            paths = build(doc, writer, target)
        except (Failure, OSError) as error:
            errors[name] = str(error)
            continue
        width = doc.get("width")
        if width is None and "docx" in paths:
            width = word.geometry(paths["docx"])["text_width"] / PT_PER_PX
        paths["screen"] = target / "screen.json"
        paths["print"] = target / "print.pdf"
        jobs.append({
            "html": str(paths["html"]), "lines": str(paths["screen"]),
            "pdf": str(paths["print"]) if doc.get("print", True) else None,
            "media": doc.get("media", "print"),
            "root": doc.get("root", DEFAULT_ROOT),
            "width": round(width or 800),
        })
        built[name] = paths
    version, stderr = run_chrome(jobs, args.verbose)
    if version:
        print(version)

    status = 0
    total_checked = total_outside = 0
    for doc in docs:
        name = doc["name"]
        if name in errors:
            print(f"== {name}\nxfmt error: {errors[name]}")
            status = 2
            continue
        paths = built[name]
        try:
            if not paths["screen"].exists():
                raise Failure(chrome_failure(stderr, paths["html"]))
            sources = {"screen": screen_lines(paths["screen"])}
            if "pdf" in paths:
                sources["pdf"] = pdf_lines(paths["pdf"])
            if paths["print"].exists():
                sources["print"] = pdf_lines(paths["print"])
            reference = sources.get("pdf") or sources["screen"]
            sources["word"], geometry = word_lines(doc, paths, reference)
            rules = {}
            if geometry is not None:
                sources["wordf"] = geometry["furniture"]
                rules["word"] = geometry["rules"]
                rules["furniture"] = geometry["furniture_rules"]
                rules["page"] = geometry
            if "pdf" in paths:
                rules["pdf"] = strokes.horizontal(paths["pdf"])
            lines, checked, outside = table(
                name, sources, rules, text_edge(paths), alignments(paths)
            )
        except MEASURE_ERRORS as error:
            print(f"== {name}\nxfmt error: {error}")
            status = 2
            continue
        total_checked += checked
        total_outside += outside
        text = "\n".join(lines) + "\n"
        print(text, end="")
        if args.strict and outside:
            status = max(status, 1)
        if expected_dir is None:
            continue
        expected = expected_dir / f"{name}.txt"
        if args.update:
            expected.parent.mkdir(parents=True, exist_ok=True)
            expected.write_text(text)
        elif args.check:
            if not expected.exists():
                print(f"xfmt check: {name}: no expected table {expected}")
                status = max(status, 1)
                continue
            diff = list(difflib.unified_diff(
                expected.read_text().splitlines(), text.splitlines(),
                f"expected/{name}.txt", "this run", lineterm=""
            ))
            if diff:
                print("\n".join(diff))
                print(f"xfmt check: {name}: differs from the expected table")
                status = max(status, 1)
            else:
                print(f"xfmt check: {name}: as expected")
    elapsed = time.monotonic() - started
    print(
        f"xfmt: {len(docs)} documents, {total_checked} gaps checked, "
        f"{total_outside} outside tolerance, {elapsed:.1f} s"
    )
    return status


if __name__ == "__main__":
    sys.exit(main())
