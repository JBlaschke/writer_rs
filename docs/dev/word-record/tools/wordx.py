"""Read one document in Word for x positions as well as line tops, and
capture its window, addressing only that document by its name.

Unlike wordq.py and wordshot.py, which act on Word's active document and
window, every call here names the scratch copy (`document "<name>"`,
`window 1 of document "<name>"`), so other documents open in Word are
neither read nor moved. Every osascript call runs under a timeout; a
timeout stops the script (Word may be showing a dialog) and nothing is
retried.

  wordx.py open <in.docx> <out dir> [--embed] [--zoom Z] [--tag t112]
          [--families "Libertinus Serif,DejaVu Sans Mono" [--prefix T113]]
      Copies the DOCX to ~/Documents/writer-spacing-scratch as
      <tag>-<time>-<stem>.docx without w:updateFields (with --embed, through
      wordembed.py: the built-in design's Libertinus Serif embedded under
      a family of its own; with --families, each family named, T113),
      opens it, sets its window to Print Layout at Z % (default: 0.2 pt
      per pixel), and writes <out dir>/word.json: per
      paragraph its text, style id, list string and, at its first
      character, Word's `vertical position relative to page` (the line
      top), `horizontal position relative to page` (the text start) and
      page; with --chars also every character's x of the first paragraph
      whose text starts with that tag (fonts are read after the captures,
      below). <out dir>/name holds the copy's name.
  wordx.py shoot <out dir> [--captures N] [--step K] [--right] [--skip S]
      Captures the copy's window (screencapture -l, the window only) at the
      top of the document (with --skip, S small scrolls below it: T115's
      fourth page) and after each K small scrolls further down:
      c0.png, c1.png, ...; with --right also r0.png, r1.png, ... scrolled
      fully right at the same height (T113: a box's right edge, read from
      the page's right edge); writes params.json (zoom, scale, step). A
      capture that fails is tried again after a minute, at most twice,
      and then stops the reading (T115's follow-up).
  wordx.py fonts <out dir> [--fonts] [--charfonts MB1,MD1] [--select MB1]
      After the captures: the font of each paragraph's first character,
      of every character of the paragraphs starting with a prefix, and
      the ribbon's font box with a character selected (sel.png; T113).
  wordx.py links <out dir>
      After the captures (T115): Word's hyperlinks (count; each one's sub
      address, address, text to display, range and that range's font
      colour and underline), the bookmarks the DOCX's w:hyperlink anchors
      name (whether Word has each, and its start) and the fields' codes,
      each query in its own `try`, nothing clicked; into word.json.
  wordx.py close <out dir>
      Closes the copy by its exact name without saving and deletes it and
      its lock file.
  wordx.py read <in.docx> <out dir> [options]
      open, shoot, fonts (with any of its options), links (with --links)
      and close in turn; close runs whatever happens.

Every osascript call first checks that Word is running (`pgrep -x`), so
that no call launches it, and none follows a timeout, -609, -600 or -1712
(T113's second reading); close then leaves the copy and says so."""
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


# Errors after which Word is not asked anything more (T113's second
# reading): the connection is gone (-609), the application is not running
# (-600), an Apple event timed out (-1712), or osascript itself timed out.
FATAL = (-609, -600, -1712)
STATE = {"dead": None}


def word_running():
    found = subprocess.run(
        ["pgrep", "-x", "Microsoft Word"], capture_output=True, text=True,
        timeout=30,
    )
    return found.returncode == 0


def osascript(script, timeout=120):
    """Runs `script` only while Word is running (a `tell` would launch
    it) and nothing has gone wrong with Word before."""
    if STATE["dead"]:
        raise Stop(f"not asking Word again: {STATE['dead']}")
    if not word_running():
        STATE["dead"] = "Word is not running"
        raise Stop(STATE["dead"])
    try:
        result = subprocess.run(
            ["osascript", "-e", script],
            capture_output=True, text=True, timeout=timeout,
        )
    except subprocess.TimeoutExpired as error:
        STATE["dead"] = f"osascript timed out after {timeout} s"
        raise Stop(STATE["dead"]) from error
    if result.returncode != 0:
        message = result.stderr.strip()
        code = re.search(r"\((-\d+)\)\s*$", message)
        if code and int(code[1]) in FATAL:
            STATE["dead"] = message
        raise Stop("osascript failed: " + message)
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

FONT = '''
tell application "Microsoft Word"
    set d to document "{name}"
    set acc to ""
    repeat with s in {{{offsets}}}
        set r to create range d start s end (s + 1)
        set acc to acc & s & "{sep}" & (name of font object of r) & linefeed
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

# `horizontal percent scrolled` neither moves the view nor reads back
# (Word 16.115.2): small scrolls to the side do, 60 reaching either end
# at 500 % (T113).
RIGHT = '''
tell application "Microsoft Word"
    set w to window 1 of document "{name}"
    small scroll w {side} 60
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
    if "--families" in options:
        wordembed.families_copy(
            source, copy, options["--families"].split(","),
            options.get("--prefix", "T113"), wordembed.FONTS
        )
    elif "--embed" in sys.argv:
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
    # A table's end-of-row marks are paragraphs to Word, not to the DOCX:
    # past a table the styles run short (and out of step).
    for paragraph in paragraphs:
        paragraph.setdefault("style", "")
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
        "word": version,
        "embedded": options.get("--families", "--embed" in sys.argv),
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


CHARFONT = '''
tell application "Microsoft Word"
    set d to document "{name}"
    set acc to ""
    repeat with s from {start} to {stop}
        set r to create range d start s end (s + 1)
        set acc to acc & s & "{sep}" & (name of font object of r) & linefeed
    end repeat
    return acc
end tell
'''

SELECT = '''
tell application "Microsoft Word"
    set d to document "{name}"
    select (create range d start {start} end {stop})
    return "selected"
end tell
'''


def do_fonts(out, options):
    """After the captures (T113's second reading): the font Word sets each
    paragraph's first character in (`--fonts`), every character's of the
    paragraphs whose text starts with one of `--charfonts` (comma-
    separated prefixes: an equation's, where m:mathFont names a font Word
    may not have), and with `--select P` the first character of the
    paragraph starting with P selected and the window captured (sel.png:
    the ribbon's font box). Written into word.json."""
    name = (out / "name").read_text().strip()
    info = json.loads((out / "word.json").read_text())
    paragraphs = info["paragraphs"]
    if "--fonts" in sys.argv:
        answer = osascript(FONT.format(
            name=quoted(name), sep=SEP, offsets=", ".join(
                str(paragraph["start"]) for paragraph in paragraphs
            )
        ), timeout=240)
        fonts = dict(
            row.split(SEP, 1) for row in answer.splitlines() if row.strip()
        )
        for paragraph in paragraphs:
            paragraph["font"] = fonts.get(str(paragraph["start"]), "")
    prefixes = [
        prefix for prefix in options.get("--charfonts", "").split(",")
        if prefix
    ]
    for paragraph in paragraphs:
        if not any(paragraph["text"].startswith(p) for p in prefixes):
            continue
        answer = osascript(CHARFONT.format(
            name=quoted(name), sep=SEP, start=paragraph["start"],
            stop=paragraph["end"] - 1
        ), timeout=240)
        # Offsets are UTF-16 units: a math italic (U+1D465) takes two, and
        # the text is not echoed (a paragraph mark or half a surrogate
        # pair would break the rows).
        paragraph["char_fonts"] = [
            row.split(SEP, 1) for row in answer.split("\n") if row.strip()
        ]
    if "--select" in options:
        target = next(
            paragraph for paragraph in paragraphs
            if paragraph["text"].startswith(options["--select"])
        )
        osascript(SELECT.format(
            name=quoted(name), start=target["start"],
            stop=target["start"] + 1
        ))
        time.sleep(0.5)
        shoot_one(name, out / "sel.png")
        info["selected"] = target["text"]
    (out / "word.json").write_text(json.dumps(
        info, indent=1, ensure_ascii=False
    ))
    for paragraph in paragraphs:
        if "font" in paragraph or "char_fonts" in paragraph:
            fonts = sorted({
                row[-1] for row in paragraph.get("char_fonts", [])
            })
            print(
                f"{paragraph['text'][:24]:<24} first: "
                f"{paragraph.get('font', '')}  chars: {', '.join(fonts)}"
            )


def shoot_one(name, path, retries=2, wait=60):
    """Captures the copy's window into `path`. A capture that fails (the
    display asleep or the screen locked: T115 lost one so) is tried again
    after `wait` seconds, at most `retries` times, then stops the reading;
    nothing wakes or unlocks the Mac (T115's follow-up)."""
    for attempt in range(retries + 1):
        row = window_row(name)
        try:
            done = subprocess.run(
                ["screencapture", "-x", "-o", "-l", row.split()[0], str(path)],
                capture_output=True, text=True, timeout=60,
            )
        except subprocess.TimeoutExpired as error:
            raise Stop("screencapture timed out") from error
        if done.returncode == 0 and path.exists():
            return
        message = (done.stderr or done.stdout).strip()
        print(f"capture {path.name} failed ({message}), try {attempt + 1}")
        if attempt < retries:
            time.sleep(wait)
    raise Stop(f"capture {path.name} failed {retries + 1} times: unread")


def do_shoot(out, options):
    name = (out / "name").read_text().strip()
    info = json.loads((out / "word.json").read_text())
    count = int(options.get("--captures", 4))
    step = int(options.get("--step", 20))
    osascript(SCROLL.format(
        name=quoted(name), move="set vertical percent scrolled of w to 0"
    ))
    osascript(SCROLL.format(name=quoted(name), move="small scroll w up 400"))
    skip = int(options.get("--skip", 0))
    if skip:
        osascript(SCROLL.format(
            name=quoted(name), move=f"small scroll w down {skip}"
        ))
        time.sleep(0.5)
    right = "--right" in sys.argv
    for index in range(count):
        if index:
            osascript(SCROLL.format(
                name=quoted(name), move=f"small scroll w down {step}"
            ))
            time.sleep(0.5)
        shoot_one(name, out / f"c{index}.png")
        if right:
            # The page's right side at the same vertical scroll (T113).
            osascript(RIGHT.format(name=quoted(name), side="to right"))
            time.sleep(0.5)
            shoot_one(name, out / f"r{index}.png")
            osascript(RIGHT.format(name=quoted(name), side="to left"))
            time.sleep(0.5)
    params = {
        "zoom": info["zoom"], "scale": info["scale"], "step": step,
        "count": count, "right": right, "skip": skip,
    }
    (out / "params.json").write_text(json.dumps(params))
    print(
        f"{count} captures, {step} small scrolls apart, zoom "
        f"{info['zoom']} %, scale {info['scale']}"
    )


LINKS = """
tell application "Microsoft Word"
    set d to document "{name}"
    set acc to ""
    set n to 0
    try
        set n to count of hyperlink objects of d
        set acc to acc & "count{sep}" & n & linefeed
    on error msg
        set acc to acc & "count{sep}ERR " & msg & linefeed
    end try
    repeat with i from 1 to n
        set h to hyperlink object i of d
        set txt to "link{sep}" & i
        try
            set txt to txt & "{sep}" & (sub address of h)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        try
            set txt to txt & "{sep}" & (address of h)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        try
            set txt to txt & "{sep}" & (text to display of h)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        set r to missing value
        try
            set r to text object of h
            set txt to txt & "{sep}" & (start of content of r) & "{sep}" ¬
                & (end of content of r)
        on error msg
            set txt to txt & "{sep}ERR " & msg & "{sep}"
        end try
        try
            set c to color of font object of r
            set txt to txt & "{sep}" & (item 1 of c) & "," & (item 2 of c) ¬
                & "," & (item 3 of c)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        try
            set txt to txt & "{sep}" ¬
                & ((underline of font object of r) as string)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        set acc to acc & txt & linefeed
    end repeat
    try
        set acc to acc & "bookmarks{sep}" & (count of bookmarks of d) & linefeed
    on error msg
        set acc to acc & "bookmarks{sep}ERR " & msg & linefeed
    end try
    repeat with b in {{{marks}}}
        set nm to contents of b
        set txt to "mark{sep}" & nm
        try
            set txt to txt & "{sep}" & (exists bookmark nm of d)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        try
            set m to bookmark nm of d
            set txt to txt & "{sep}" & (start of bookmark of m) & "{sep}" ¬
                & (end of bookmark of m)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        set acc to acc & txt & linefeed
    end repeat
    set f to 0
    try
        set f to count of fields of d
        set acc to acc & "fields{sep}" & f & linefeed
    on error msg
        set acc to acc & "fields{sep}ERR " & msg & linefeed
    end try
    repeat with i from 1 to f
        try
            set acc to acc & "field{sep}" & i & "{sep}" ¬
                & (content of field code of field i of d) & linefeed
        on error msg
            set acc to acc & "field{sep}" & i & "{sep}ERR " & msg & linefeed
        end try
    end repeat
    return acc
end tell
"""

FONTAT = """
tell application "Microsoft Word"
    set d to document "{name}"
    set acc to ""
    repeat with s in {{{offsets}}}
        set txt to "at{sep}" & s
        try
            set r to create range d start s end (s + 1)
            set c to color of font object of r
            set txt to txt & "{sep}" & (item 1 of c) & "," & (item 2 of c) ¬
                & "," & (item 3 of c)
            set txt to txt & "{sep}" ¬
                & ((underline of font object of r) as string)
        on error msg
            set txt to txt & "{sep}ERR " & msg
        end try
        set acc to acc & txt & linefeed
    end repeat
    return acc
end tell
"""


def anchors_of(docx):
    """The w:hyperlink anchors of the DOCX's body, in order, and its
    bookmarks' names."""
    with zipfile.ZipFile(docx) as archive:
        xml = archive.read("word/document.xml").decode("utf-8")
    anchors = re.findall(r'<w:hyperlink [^>]*w:anchor="([^"]+)"', xml)
    marks = re.findall(r'<w:bookmarkStart [^>]*w:name="([^"]+)"', xml)
    return anchors, marks


def do_links(out):
    """Word's hyperlinks, the bookmarks they name and the fields (T115),
    read without clicking: into word.json's `links`."""
    name = (out / "name").read_text().strip()
    info = json.loads((out / "word.json").read_text())
    anchors, marks = anchors_of(info["source"])
    wanted = list(dict.fromkeys(anchors + marks))
    answer = osascript(LINKS.format(
        name=quoted(name), sep=SEP,
        marks=", ".join(f'"{quoted(mark)}"' for mark in wanted)
    ), timeout=300)
    rows = [row.split(SEP) for row in answer.splitlines() if row.strip()]
    links = [row[1:] for row in rows if row[0] == "link"]
    # The font at each paragraph's first character, for the text colour
    # the citations should keep.
    starts = [paragraph["start"] for paragraph in info["paragraphs"]]
    fonts = osascript(FONTAT.format(
        name=quoted(name), sep=SEP,
        offsets=", ".join(str(start) for start in starts)
    ), timeout=240)
    info["links"] = {
        "anchors": anchors, "marks": marks,
        "count": next((row[1] for row in rows if row[0] == "count"), None),
        "links": links,
        "bookmarks": next(
            (row[1] for row in rows if row[0] == "bookmarks"), None
        ),
        "found": [row[1:] for row in rows if row[0] == "mark"],
        "fields": next((row[1] for row in rows if row[0] == "fields"), None),
        "codes": [row[1:] for row in rows if row[0] == "field"],
        "paragraph_fonts": [
            row.split(SEP)[1:] for row in fonts.splitlines() if row.strip()
        ],
    }
    (out / "word.json").write_text(json.dumps(
        info, indent=1, ensure_ascii=False
    ))
    for row in rows:
        print(" | ".join(row))
    for row in info["links"]["paragraph_fonts"]:
        print("paragraph font", " | ".join(row))


def do_close(out):
    """Closes the copy by its exact name without saving and deletes it;
    after Word stopped answering it asks nothing (the copy stays, and the
    stop is reported), and with Word gone it only deletes the copy."""
    name = (out / "name").read_text().strip()
    copy = (out / "copy").read_text().strip()
    if STATE["dead"] and word_running():
        print(f"not closed: {name} ({STATE['dead']}); copy kept")
        return
    try:
        if not STATE["dead"]:
            osascript(CLOSE.format(name=quoted(name)), timeout=60)
            print("closed", name)
    finally:
        if not STATE["dead"] or not word_running():
            for stale in (SCRATCH / copy, SCRATCH / ("~$" + copy[2:])):
                if stale.exists():
                    stale.unlink()
                    print("deleted", stale)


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
        elif command == "fonts":
            do_fonts(pathlib.Path(args[0]), options)
        elif command == "links":
            do_links(pathlib.Path(args[0]))
        elif command == "read":
            out = pathlib.Path(args[1])
            out.mkdir(parents=True, exist_ok=True)
            try:
                do_open(pathlib.Path(args[0]), out, options)
                do_shoot(out, options)
                if {"--fonts", "--charfonts", "--select"} & set(sys.argv):
                    do_fonts(out, options)
                if "--links" in sys.argv:
                    do_links(out)
            finally:
                if (out / "name").exists():
                    do_close(out)
        else:
            raise SystemExit(__doc__)
    except Stop as error:
        raise SystemExit(f"stopped: {error}") from None


if __name__ == "__main__":
    main()
