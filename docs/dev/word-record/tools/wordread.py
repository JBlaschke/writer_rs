"""Read one probe document in Word: Q (line tops and pages from the object
model, wordq.py) and C (baselines of page 1 from window captures,
wordcap.py), the captures chained on Word's scroll step.

usage: wordread.py <in.docx> <out dir> [--zoom Z] [--step N]
                   [--captures N] [--pt-per-px 0.2] [--reuse]

The scale (the capture's pixels per screen point: 2 on a Retina display,
1 on most external ones) is the capture's width over the window's width in
points (winlist.swift). The zoom defaults to the one that gives
`--pt-per-px` (0.2 pt per pixel, R12 §2.1's resolution): 500 % at scale 1,
250 % at scale 2. One `small scroll` moves the view by 12 pt of page
(measured 2026-11-23: 60 pixels at 500 % and scale 1, and at 250 % and
scale 2), so capture n sits `--step` scrolls below capture n − 1.
wordcap.py's own chaining matches shared baselines without that
expectation and can lock one line off where lines are evenly spaced; here
a shared baseline only refines the expected shift. Word stops scrolling
once the end of the document is in view, so a capture that shows the
page's bottom edge is placed by that edge (the page height from the DOCX's
`w:pgSz`) instead (see `chain`).

Writes <out dir>/word.json (Q), the captures, <out dir>/params.json (scale,
zoom, step) and <out dir>/read.json: the page-1 baselines in pt from the
page's top edge, each with the stem width in pixels and, where the count of
H lines on page 1 matches, the tag of its Q line. Prints both lists side by
side. `--reuse` reads the captures and word.json already in <out dir>
again without Word."""
import json
import pathlib
import re
import subprocess
import sys
import zipfile

TOOLS = pathlib.Path(__file__).parent
sys.path.insert(0, str(TOOLS))
import wordcap  # noqa: E402


def run(*args):
    result = subprocess.run(
        [sys.executable, *map(str, args)],
        capture_output=True, text=True, timeout=600,
    )
    if result.returncode != 0:
        raise SystemExit(result.stdout + result.stderr)
    return result.stdout


def window_width(title):
    listing = subprocess.run(
        ["swift", str(TOOLS / "winlist.swift"), "Word"],
        capture_output=True, text=True, timeout=120,
    ).stdout
    for row in listing.splitlines():
        if row.rstrip().endswith("title: " + title):
            fields = row.split()
            return float(fields[fields.index("w") + 1])
    raise SystemExit("no Word window titled " + title)


def page_height(docx):
    """The first section's page height in pt (`w:pgSz w:h`, in twips)."""
    with zipfile.ZipFile(docx) as archive:
        document = archive.read("word/document.xml").decode()
    return int(re.search(r'<w:pgSz [^>]*w:h="(\d+)"', document)[1]) / 20


def probe_column(path, scale):
    """The column wordcap.read_capture probes for the page's top edge, just
    inside the page's left edge, and the canvas's grey level."""
    width, height, raw = wordcap.load(str(path))
    middle = (150 * scale + height - 50 * scale) // 2
    row = raw[middle * width:(middle + 1) * width]
    background = row[5 * scale]
    left = next(x for x in range(5 * scale, width)
                if abs(row[x] - background) > 12)
    return left + 12 * scale, background


def bottom_edge(path, scale, column, background):
    """The pixel edge just below the last row of the page's outline where
    the paper ends in the view (the outline is brighter than the paper and
    the canvas below it), or None."""
    width, height, raw = wordcap.load(str(path))
    values = [raw[y * width + column]
              for y in range(150 * scale, height - 50 * scale)]
    for index in range(1, len(values) - 2):
        outline = values[index] > values[index - 1] + 60
        if not outline:
            continue
        end = index
        while values[end + 1] > values[index - 1] + 60:
            end += 1
        above, below = values[index - 1], values[end + 1]
        if abs(below - background) <= 4 and above > below + 4:
            return 150 * scale + end + 1
    return None


def shared(more, merged, guess, tolerance):
    """The offsets (merged y − capture baseline) of the largest set of
    baselines that coincide under one offset within `tolerance` of
    `guess`."""
    best = []
    for line in more:
        for known in merged:
            offset = known["y"] - line["base_px"]
            if abs(offset - guess) > tolerance:
                continue
            hits = [
                b["y"] - a["base_px"] for a in more for b in merged
                if abs(a["base_px"] + offset - b["y"]) < 1.0
            ]
            if len(hits) > len(best):
                best = hits
    return best


def chain(captures, edges, steps, click, page_px):
    """Merge the captures' baselines into page coordinates (pixels from the
    page's top edge).

    Word scrolls `steps` clicks between captures until the end of the
    document is in view, where it stops: a capture that does not show the
    page's bottom edge was scrolled the full step, and its offset is the one
    under which its baselines meet those already merged, within half a
    click of the full step (the full step where it shares none: blank
    paper). A capture that shows the bottom edge may have scrolled less; its
    offset puts that edge at `page_px`, refined by any baselines it shares
    under that offset."""
    top, lines = captures[0]
    if top is None:
        raise SystemExit("the first capture does not show the page's top edge")
    merged = [dict(line, y=line["base_px"] - top) for line in lines]
    offset = -top
    for number in range(1, len(captures)):
        more = captures[number][1]
        if edges[number] is None:
            hits = shared(more, merged, offset + steps * click, click / 2)
            confirmed = bool(hits)
            offset = sum(hits) / len(hits) if hits else offset + steps * click
        else:
            anchor = page_px - edges[number]
            hits = shared(more, merged, anchor, 1.5)
            confirmed = True
            for line in more:
                for known in merged:
                    if abs(line["base_px"] + anchor - known["y"]) < 1.5:
                        known.pop("unconfirmed", None)
            scrolled = (anchor - offset) / click
            offset = sum(hits) / len(hits) if hits else anchor
            print(f"capture {number}: the page's bottom edge, "
                  f"{scrolled:.2f} clicks down; {len(hits)} shared baselines "
                  f"move the edge by {(offset - anchor) / click * 12:+.2f} pt")
        for line in more:
            y = line["base_px"] + offset
            if all(abs(y - known["y"]) >= 1.0 for known in merged):
                merged.append(dict(line, y=y, unconfirmed=not confirmed))
        merged.sort(key=lambda line: line["y"])
    return merged


def capture(docx, out, options):
    """Q, then the captures; closes the scratch copy whatever happens."""
    run(TOOLS / "wordq.py", docx, out / "word.json", "--zoom", "500")
    name = (out / "word.name").read_text()
    try:
        title = name.removesuffix(".docx")
        probe = out / "probe.png"
        run(TOOLS / "wordshot.py", probe)
        capture_width, height, _ = wordcap.load(str(probe))
        scale = round(capture_width / window_width(title))
        pt_per_px = float(options.get("--pt-per-px", 0.2))
        zoom = int(options.get("--zoom", round(100 / (pt_per_px * scale))))
        click = 12 * zoom / 100 * scale
        view = height - 50 * scale - 210 * scale  # canvas rows, roughly
        step = int(options.get("--step", max(1, int(0.6 * view / click))))
        per_pt = zoom / 100 * scale
        count = int(options.get(
            "--captures", 2 + int((850 * per_pt - view) / (step * click))
        ))
        params = {"scale": scale, "zoom": zoom, "step": step, "count": count}
        (out / "params.json").write_text(json.dumps(params))
        print(f"scale {scale}, zoom {zoom} %, {count} captures "
              f"{step} scrolls apart")
        run(TOOLS / "wordshot.py", out / "c0.png", "--zoom", zoom,
            "--up", "400")
        for number in range(1, count):
            run(TOOLS / "wordshot.py", out / f"c{number}.png", "--down", step)
    finally:
        subprocess.run(
            ["osascript", "-e",
             f'tell application "Microsoft Word" to close document "{name}" '
             "saving no"],
            capture_output=True, text=True, timeout=60,
        )
        scratch = pathlib.Path.home() / "Documents" / "writer-spacing-scratch"
        for stale in (scratch / name, scratch / ("~$" + name[2:])):
            if stale.exists():
                stale.unlink()
    return params


def main():
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    options = dict(zip(sys.argv[1:], sys.argv[2:]))
    docx, out = pathlib.Path(args[0]), pathlib.Path(args[1])
    out.mkdir(parents=True, exist_ok=True)
    if "--reuse" in sys.argv:
        params = json.loads((out / "params.json").read_text())
    else:
        params = capture(docx, out, options)
    scale, zoom, step = params["scale"], params["zoom"], params["step"]
    per_pt = zoom / 100 * scale
    shots = [out / f"c{number}.png" for number in range(params["count"])]
    captures = [wordcap.read_capture(str(path), False, scale)
                for path in shots]
    column, background = probe_column(shots[0], scale)
    edges = [None] + [bottom_edge(path, scale, column, background)
                      for path in shots[1:]]
    page_px = page_height(docx) * per_pt
    merged = chain(captures, edges, step, 12 * per_pt, page_px)

    lines = json.loads((out / "word.json").read_text())
    tags = [line for line in lines
            if line["page"] == 1 and line["text"].startswith("H")]
    # A rule, a border, an image or the page's edge reads as a "line" whose
    # stem is wider than any H's (6 pt); it takes no tag. The H lines take
    # Q's tags in order; lines past the last tag (notes, the footer) are
    # marked "+".
    wide = 6 * per_pt
    queue = list(tags)
    result = []
    previous = None
    for line in merged:
        entry = {
            "baseline": round(line["y"] / per_pt, 2),
            "cap": round((line["base_px"] - line["top_px"]) / per_pt, 2),
            "stem_px": line["stem"],
        }
        if line.get("unconfirmed"):
            entry["unconfirmed"] = True
        if line["stem"] > wide:
            entry["tag"] = "rule"
        elif queue:
            tag = queue.pop(0)
            entry["tag"] = tag["text"].split()[0]
            entry["style"] = tag["style"]
        else:
            entry["tag"] = "+"
        gap = ""
        if previous is not None:
            gap = f"{entry['baseline'] - previous['baseline']:7.2f}"
        note = "  (no shared baseline)" if line.get("unconfirmed") else ""
        print(f"{entry.get('tag', '?'):>6} {entry['baseline']:8.2f} {gap:>7}"
              f"  cap {entry['cap']:5.2f}  stem {entry['stem_px']:>3}px"
              f"  {entry.get('style', '')}{note}")
        result.append(entry)
        previous = entry
    if queue:
        print(f"{len(queue)} H lines of page 1 in Q got no baseline:",
              " ".join(line["text"].split()[0] for line in queue))
    (out / "read.json").write_text(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
