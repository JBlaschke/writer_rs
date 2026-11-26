"""Read one document in Word for x positions as well as line tops, and
capture its window, addressing only that document by its name.

Unlike wordq.py and wordshot.py, which act on Word's active document and
window, every call here names the scratch copy (`document "<name>"`,
`window 1 of document "<name>"`), so other documents open in Word are
neither read nor moved. Every osascript call runs under a timeout; a
timeout stops the script (Word may be showing a dialog) and nothing is
retried.

  wordx.py open <in.docx> <out dir> [--embed] [--zoom Z] [--tag t112]
      Copies the DOCX to ~/Documents/writer-spacing-scratch as
      <tag>-<time>-<stem>.docx without w:updateFields (with --embed, through
      wordembed.py: the built-in design's Libertinus Serif embedded under
      a family of its own), opens it, sets its window to Print Layout at
      Z % (default: 0.2 pt per pixel), and writes <out dir>/word.json: per
      paragraph its text, style id, list string and, at its first
      character, Word's `vertical position relative to page` (the line
      top), `horizontal position relative to page` (the text start) and
      page; with --chars also every character's x of the first paragraph
      whose text starts with that tag. <out dir>/name holds the copy's
      name.
  wordx.py shoot <out dir> [--captures N] [--step K]
      Captures the copy's window (screencapture -l, the window only) at the
      top of the document and after each K small scrolls further down:
      c0.png, c1.png, ...; writes params.json (zoom, scale, step).
  wordx.py close <out dir>
      Closes the copy by its exact name without saving and deletes it and
      its lock file.
  wordx.py read <in.docx> <out dir> [options]
      open, shoot and close in turn; close runs whatever happens."""
import json
import pathlib
import re
import subprocess
import sys
import time
import zipfile

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import wordembed  # noqa: E402

SCRATCH = pathlib.Path.home() / "Documents" / "writer-spacing-scratch"
SEP = "¦"
END = "¤"


class Stop(Exception):
    """Word did not answer in time, or refused: stop, do not retry."""


def osascript(script, timeout=120):
    try:
        result = subprocess.run(
            ["osascript", "-e", script],
            capture_output=True, text=True, timeout=timeout,
        )
    except subprocess.TimeoutExpired as error:
        raise Stop(f"osascript timed out after {timeout} s") from error
    if result.returncode != 0:
        raise Stop("osascript failed: " + result.stderr.strip())
    return result.stdout.strip()


def quoted(name):
    return name.replace("\\", "\\\\").replace('"', '\\"')


def window_row(name):
    """winlist.swift's row of the copy's window (its title is the name,
    with or without .docx)."""
    stem = name.removesuffix(".docx")
    listing = subprocess.run(
        ["swift", str(TOOLS / "winlist.swift"), "Microsoft Word"],
        capture_output=True, text=True, timeout=180,
    ).stdout
    for row in listing.splitlines():
        title = row.split("title: ", 1)[-1].rstrip()
        # A window on a locked screen or another Space is "onscreen 0";
        # screencapture -l still captures its contents.
        if title in (name, stem):
            return row
    raise Stop(f"no Word window titled {stem}")


def styles_of(docx):
    with zipfile.ZipFile(docx) as archive:
        xml = archive.read("word/document.xml").decode("utf-8")
    body = xml.split("<w:body>", 1)[1]
    styles = []
    for chunk in re.findall(r"<w:p[ >].*?</w:p>|<w:p/>", body, flags=re.S):
        found = re.search(r'<w:pStyle w:val="([^"]+)"', chunk)
        styles.append(found.group(1) if found else "")
    return styles


OPEN = '''
set source to (POSIX file "{path}")
tell application "Microsoft Word"
    open source
    return name of document "{name}"
end tell
'''

LIST = '''
tell application "Microsoft Word"
    set d to document "{name}"
    set n to count paragraphs of d
    set acc to ""
    repeat with i from 1 to n
        set r to text object of paragraph i of d
        set marker to ""
        try
            set marker to (list string of list format of r) as string
        end try
        set acc to acc & i & "{sep}" & (start of content of r) & "{sep}" ¬
            & (end of content of r) & "{sep}" & (content of r) & "{sep}" ¬
            & marker & "{end}"
    end repeat
    return acc
end tell
'''

VIEW = '''
tell application "Microsoft Word"
    set w to window 1 of document "{name}"
    set view type of view of w to print view
    set percentage of zoom of view of w to {zoom}
    set horizontal percent scrolled of w to 0
    set vertical percent scrolled of w to 0
    return percentage of zoom of view of w
end tell
'''

WHERE = '''
tell application "Microsoft Word"
    set d to document "{name}"
    set acc to ""
    repeat with s in {{{offsets}}}
        set r to create range d start s end s
        set y to get range information r ¬
            information type vertical position relative to page
        set x to get range information r ¬
            information type horizontal position relative to page
        set p to get range information r ¬
            information type active end page number
        set acc to acc & s & "{sep}" & y & "{sep}" & x & "{sep}" & p & linefeed
    end repeat
    return acc
end tell
'''

SCROLL = '''
tell application "Microsoft Word"
    set w to window 1 of document "{name}"
    set horizontal percent scrolled of w to 0
    {move}
    return vertical percent scrolled of w
end tell
'''

CLOSE = '''
tell application "Microsoft Word"
    close document "{name}" saving no
end tell
'''


def number(text):
    return float(text.replace(",", "."))


def where(name, offsets):
    answer = osascript(WHERE.format(
        name=quoted(name), sep=SEP,
        offsets=", ".join(str(offset) for offset in offsets)
    ), timeout=240)
    found = {}
    for row in answer.splitlines():
        if row.strip():
            offset, top, left, page = row.split(SEP)
            found[int(offset)] = (number(top), number(left), int(page))
    return found


def do_open(source, out, options):
    SCRATCH.mkdir(exist_ok=True)
    tag = options.get("--tag", "t112")
    stamp = time.strftime("%H%M%S")
    name = f"{tag}-{stamp}-{source.stem}.docx"
    copy = SCRATCH / name
    if "--embed" in sys.argv:
        wordembed.scratch_copy(
            source, copy, "Libertinus Serif", "T112", wordembed.FONTS
        )
    else:
        with zipfile.ZipFile(source) as zin, \
                zipfile.ZipFile(copy, "w", zipfile.ZIP_DEFLATED) as zout:
            for item in zin.infolist():
                data = zin.read(item.filename)
                if item.filename == "word/settings.xml":
                    data = re.sub(rb"<w:updateFields[^>]*/>", b"", data)
                zout.writestr(item, data)
    (out / "name").write_text(name)
    (out / "copy").write_text(name)
    opened = osascript(OPEN.format(path=copy, name=quoted(name)), timeout=180)
    if opened != name:
        raise Stop(f"Word opened {opened}, not {name}")
    return do_query(source, out, options)


def do_query(source, out, options):
    name = (out / "name").read_text().strip()
    probe = out / "probe.png"
    shoot_one(name, probe)
    capture_width = int(subprocess.run(
        ["magick", "identify", "-format", "%w", str(probe)],
        capture_output=True, text=True, timeout=60,
    ).stdout)
    row = window_row(name).split()
    scale = round(capture_width / float(row[row.index("w") + 1]))
    pt_per_px = float(options.get("--pt-per-px", 0.2))
    zoom = int(options.get("--zoom", round(100 / (pt_per_px * scale))))
    zoom_set = int(osascript(VIEW.format(name=quoted(name), zoom=zoom)))
    listing = osascript(
        LIST.format(name=quoted(name), sep=SEP, end=END), timeout=240
    )
    paragraphs = []
    for row_text in listing.split(END):
        if not row_text.strip():
            continue
        index, start, end, text, marker = row_text.split(SEP, 4)
        paragraphs.append({
            "index": int(index), "start": int(start), "end": int(end),
            "text": text.rstrip("\r\x07").strip(), "list": marker,
        })
    styles = styles_of(source)
    for paragraph, style in zip(paragraphs, styles):
        paragraph["style"] = style
    found = where(name, [paragraph["start"] for paragraph in paragraphs])
    for paragraph in paragraphs:
        top, left, page = found[paragraph["start"]]
        paragraph.update(top=top, left=left, page=page)
    chars = {}
    if "--chars" in options:
        first = next(
            paragraph for paragraph in paragraphs
            if paragraph["text"].startswith(options["--chars"])
        )
        offsets = list(range(first["start"], first["end"]))
        at = where(name, offsets)
        chars = {
            "text": first["text"], "x": [at[offset][1] for offset in offsets]
        }
    version = osascript(
        'tell application "Microsoft Word" to return version', timeout=60
    )
    result = {
        "name": name, "source": str(source), "zoom": zoom_set,
        "scale": scale, "pt_per_px": 100 / (zoom_set * scale),
        "word": version, "embedded": "--embed" in sys.argv,
        "paragraphs": paragraphs, "chars": chars,
    }
    (out / "word.json").write_text(json.dumps(
        result, indent=1, ensure_ascii=False
    ))
    last = None
    for paragraph in paragraphs:
        gap = ""
        if last is not None and last["page"] == paragraph["page"]:
            gap = f"{paragraph['top'] - last['top']:7.2f}"
        print(
            f"p{paragraph['page']} top {paragraph['top']:7.2f} {gap:>7} "
            f"x {paragraph['left']:7.2f}  {paragraph['style']:<14} "
            f"{paragraph['list']:<3} {paragraph['text'][:24]}"
        )
        last = paragraph
    return result


def shoot_one(name, path):
    row = window_row(name)
    try:
        subprocess.run(
            ["screencapture", "-x", "-o", "-l", row.split()[0], str(path)],
            check=True, timeout=60,
        )
    except subprocess.TimeoutExpired as error:
        raise Stop("screencapture timed out") from error


def do_shoot(out, options):
    name = (out / "name").read_text().strip()
    info = json.loads((out / "word.json").read_text())
    count = int(options.get("--captures", 4))
    step = int(options.get("--step", 20))
    osascript(SCROLL.format(
        name=quoted(name), move="set vertical percent scrolled of w to 0"
    ))
    osascript(SCROLL.format(name=quoted(name), move="small scroll w up 400"))
    shoot_one(name, out / "c0.png")
    for index in range(1, count):
        osascript(SCROLL.format(
            name=quoted(name), move=f"small scroll w down {step}"
        ))
        time.sleep(0.5)
        shoot_one(name, out / f"c{index}.png")
    params = {
        "zoom": info["zoom"], "scale": info["scale"], "step": step,
        "count": count,
    }
    (out / "params.json").write_text(json.dumps(params))
    print(
        f"{count} captures, {step} small scrolls apart, zoom "
        f"{info['zoom']} %, scale {info['scale']}"
    )


def do_close(out):
    name = (out / "name").read_text().strip()
    try:
        osascript(CLOSE.format(name=quoted(name)), timeout=60)
        print("closed", name)
    finally:
        copy = (out / "copy").read_text().strip()
        for stale in (SCRATCH / copy, SCRATCH / ("~$" + copy[2:])):
            if stale.exists():
                stale.unlink()


def main():
    command = sys.argv[1]
    args = [arg for arg in sys.argv[2:] if not arg.startswith("--")]
    options = dict(zip(sys.argv[2:], sys.argv[3:]))
    try:
        if command == "open":
            out = pathlib.Path(args[1])
            out.mkdir(parents=True, exist_ok=True)
            do_open(pathlib.Path(args[0]), out, options)
        elif command == "query":
            do_query(pathlib.Path(args[0]), pathlib.Path(args[1]), options)
        elif command == "shoot":
            do_shoot(pathlib.Path(args[0]), options)
        elif command == "close":
            do_close(pathlib.Path(args[0]))
        elif command == "read":
            out = pathlib.Path(args[1])
            out.mkdir(parents=True, exist_ok=True)
            try:
                do_open(pathlib.Path(args[0]), out, options)
                do_shoot(out, options)
            finally:
                if (out / "name").exists():
                    do_close(out)
        else:
            raise SystemExit(__doc__)
    except Stop as error:
        raise SystemExit(f"stopped: {error}") from None


if __name__ == "__main__":
    main()
