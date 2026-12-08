"""Variants of a built DOCX for T118's Word reading (D63). The parts are
whichever of settings, styles, footnotes, document, headers and footers
the DOCX holds; the modes change the document defaults (styles.xml's
w:docDefaults) unless they say otherwise.

  variant.py <in.docx> <out.docx> rtl
      Puts `<w:rtl/>` in rPrDefault's rPr, before its w:lang (CT_RPr's
      order: ... vertAlign, rtl, cs, em, lang ...): conflict 7, whether
      Word then shows "HTML/PDF/Word" in another order in an Arabic
      paragraph.
  variant.py <in.docx> <out.docx> nolig
      Drops every `w14:ligatures` (the width of "office" without them).
  variant.py <in.docx> <out.docx> nokern
      Drops every `w:kern` (the note marks' x without kerning).
  variant.py <in.docx> <out.docx> widow0
      Puts `<w:widowControl w:val="0"/>` first in pPrDefault's pPr (in
      place of a `<w:widowControl/>` there), making the pPr if there is
      none: T103's probe, whether Word then turns widow control off for
      paragraphs that do not set it (w02-widows' tests 1 and 2).
  variant.py <in.docx> <out.docx> hyphen <true|false>
      Sets settings.xml's `w:autoHyphenation` (adding it before
      w:compat when there is none).

  variant.py <in.docx> <out.docx> codeltr
      Puts `<w:rtl w:val="0"/>` at the end of the Verbatim Char style's
      rPr (inline code: whether its `f(x);` keeps the semicolon after
      the parenthesis under rPrDefault's w:rtl).
  variant.py <in.docx> <out.docx> barswap
      Moves the Block Text and Callout styles' left paragraph border to
      the right side (whether Word then draws the quote's bar at the
      start side in an RTL paragraph, as the PDF does).
  variant.py <in.docx> <out.docx> furnswap
      In the header parts, a paragraph's `w:jc` left becomes right and
      right left; in the footer parts, the runs after a paragraph's tab
      move before it and those before it after (right_lines first):
      whether a bidi header and footer then place their lines
      physically, as the PDF does (D38).
  variant.py <in.docx> <out.docx> furnltr
      Gives every header and footer paragraph `<w:bidi w:val="0"/>`
      after its pStyle (the other remedy: LTR furniture paragraphs).
  variant.py <in.docx> <out.docx> fieldltr
      Gives every run of the header and footer parts that holds a field
      character, a field code or only digits `<w:rtl w:val="0"/>` (the
      page number after "FL" under rPrDefault's w:rtl).
  variant.py <in.docx> <out.docx> tocnum
      Fills each empty PAGEREF result in document.xml with the page
      numbers given in turn (default 1, 2, ...): where Word puts a TOC
      entry's number under w:bidi (the scratch copies keep fields as
      built, and writer leaves PAGEREF results empty).

  variant.py <in.docx> <out.docx> split
      Splits every text run of the document, notes, header and footer
      parts that holds right-to-left letters (Hebrew, Arabic and their
      presentation forms) at each change of strong direction, and gives
      the right-to-left pieces `<w:rtl/>`: spaces, digits and other
      neutrals go with the letters before them (with the next ones at a
      run's start). Runs without such letters (Latin text, inline code,
      fields) stay as they are. This is how Word itself marks a mixed
      line typed in an RTL paragraph; the alternative to rPrDefault's
      w:rtl (conflict 7).

  variant.py <in.docx> <out.docx> resolve
      `split` with the neutrals resolved over each paragraph's text runs
      in turn (fields' results included) as the Unicode bidi algorithm
      does in an RTL paragraph: digits after Latin letters are Latin
      (W7), neutrals between two Latin letters (or digits counted so)
      Latin, every other neutral right-to-left (N1, N2); then each run
      is split where the resolved direction changes and the
      right-to-left pieces get `<w:rtl/>`. Inline code (rStyle
      VerbatimChar) counts as Latin throughout and stays whole.
      Paragraphs without right-to-left letters stay as they are.
      (`split` left a Latin piece's trailing space Latin, so Word showed
      it on the wrong side, "H2Oوالمساحة".)
  variant.py <in.docx> <out.docx> lang <from> <to>
      Replaces every `w:val`, `w:eastAsia` and `w:bidi` value `<from>`
      of a `w:lang` in the styles, document and notes with `<to>`
      (whether Word hyphenates German tagged "de-DE" where it does not
      under writer's "de").
  variant.py <in.docx> <out.docx> codenoproof
      Puts `<w:noProof/>` in the Verbatim Char style's rPr after its
      w:rFonts (CT_RPr's order: ... imprint, noProof, ...): whether Word
      then leaves inline code unhyphenated, as the PDF and HTML do.

Modes combine in one output, each after a `+`, applied in turn:
`variant.py in.docx out.docx nolig + nokern`."""
import re
import sys
import zipfile

STYLES = "word/styles.xml"


def defaults(parts):
    found = re.search(
        r"<w:docDefaults>.*?</w:docDefaults>", parts[STYLES], flags=re.S
    )
    if not found:
        raise SystemExit("no w:docDefaults in styles.xml")
    return found


def put_defaults(parts, found, text):
    parts[STYLES] = (
        parts[STYLES][:found.start()] + text + parts[STYLES][found.end():]
    )


def rtl(parts):
    found = defaults(parts)
    text, count = re.subn(
        r"(<w:rPrDefault><w:rPr>.*?)(<w:lang\b)", r"\1<w:rtl/>\2", found[0],
        count=1, flags=re.S
    )
    if count != 1 or "<w:rtl" in found[0]:
        raise SystemExit("no w:lang in rPrDefault, or a w:rtl already")
    put_defaults(parts, found, text)
    return "w:rtl in rPrDefault"


def drop(parts, pattern, label):
    count = 0
    for name in sorted(parts):
        parts[name], done = re.subn(pattern, "", parts[name])
        count += done
    if not count:
        raise SystemExit(f"no {label} to drop")
    return f"{count} {label} dropped"


def nolig(parts):
    return drop(parts, r"<w14:ligatures\b[^>]*/>", "w14:ligatures")


def nokern(parts):
    return drop(parts, r"<w:kern\b[^>]*/>", "w:kern")


def widow0(parts):
    found = defaults(parts)
    text = found[0]
    off = '<w:widowControl w:val="0"/>'
    if "<w:pPrDefault>" not in text:
        text = text.replace(
            "</w:docDefaults>",
            f"<w:pPrDefault><w:pPr>{off}</w:pPr></w:pPrDefault>"
            "</w:docDefaults>"
        )
    elif "<w:pPrDefault/>" in text:
        raise SystemExit("an empty w:pPrDefault")
    else:
        text = re.sub(r"(<w:pPrDefault>)\s*<w:pPr/>", r"\1<w:pPr></w:pPr>", text)
        text = re.sub(r"<w:widowControl\b[^>]*/>", "", text)
        text, count = re.subn(
            r"(<w:pPrDefault>\s*<w:pPr>)", rf"\1{off}", text, count=1
        )
        if count != 1:
            raise SystemExit("no w:pPr in pPrDefault")
    put_defaults(parts, found, text)
    return "pPrDefault w:widowControl 0"


def hyphen(parts, value):
    name = "word/settings.xml"
    tag = f'<w:autoHyphenation w:val="{value}"/>'
    text, count = re.subn(r"<w:autoHyphenation\b[^>]*/>", tag, parts[name])
    if not count:
        text, count = re.subn(r"(<w:compat>)", rf"{tag}\1", parts[name])
    if count != 1:
        raise SystemExit("no single w:autoHyphenation or w:compat")
    parts[name] = text
    return f"w:autoHyphenation {value}"


def codeltr(parts):
    style = re.compile(
        r'(<w:style [^>]*w:styleId="VerbatimChar".*?<w:rPr>.*?)(</w:rPr>)',
        re.S
    )
    text, count = style.subn(r'\1<w:rtl w:val="0"/>\2', parts[STYLES])
    if count != 1:
        raise SystemExit("no single Verbatim Char rPr")
    parts[STYLES] = text
    return "Verbatim Char w:rtl 0"


def barswap(parts):
    count = 0
    for sid in ("BlockText", "Callout"):
        style = re.compile(
            rf'(<w:style [^>]*w:styleId="{sid}".*?<w:pBdr>)<w:left\b'
            r'([^>]*/>)(</w:pBdr>)', re.S
        )
        parts[STYLES], done = style.subn(r"\1<w:right\2\3", parts[STYLES])
        count += done
    if not count:
        raise SystemExit("no left bar to swap")
    return f"{count} bar(s) moved right"


def furniture_parts(parts, kind):
    return [
        name for name in sorted(parts)
        if re.fullmatch(rf"word/{kind}\d+\.xml", name)
    ]


def furnswap(parts):
    done = []
    for name in furniture_parts(parts, "header"):
        swap = {"left": "right", "right": "left"}
        parts[name] = re.sub(
            r'<w:jc w:val="(left|right)"/>',
            lambda found: f'<w:jc w:val="{swap[found[1]]}"/>', parts[name]
        )
        done.append(name)
    for name in furniture_parts(parts, "footer"):

        def paragraph(found):
            text = found[0]
            head = re.match(r"<w:p>(?:<w:pPr>.*?</w:pPr>)?", text, re.S)[0]
            body = text[len(head):-len("</w:p>")]
            runs = re.findall(r"<w:r>.*?</w:r>", body, re.S)
            if "".join(runs) != body:
                raise SystemExit(f"{name}: a footer paragraph with more "
                                 "than runs")
            at = [i for i, run in enumerate(runs) if "<w:tab/>" in run]
            if len(at) != 1:
                return text
            i = at[0]
            runs = runs[i + 1:] + [runs[i]] + runs[:i]
            return head + "".join(runs) + "</w:p>"

        parts[name] = re.sub(
            r"<w:p>.*?</w:p>", paragraph, parts[name], flags=re.S
        )
        done.append(name)
    if not done:
        raise SystemExit("no header or footer")
    return f"furniture swapped in {', '.join(done)}"


def furnltr(parts):
    count = 0
    for name in furniture_parts(parts, "header") + \
            furniture_parts(parts, "footer"):
        parts[name], done = re.subn(
            r'(<w:pStyle w:val="[^"]+"/>)', r'\1<w:bidi w:val="0"/>',
            parts[name]
        )
        count += done
    if not count:
        raise SystemExit("no furniture paragraph with a pStyle")
    return f"{count} furniture paragraph(s) w:bidi 0"


def fieldltr(parts):
    count = 0
    for name in furniture_parts(parts, "header") + \
            furniture_parts(parts, "footer"):

        def run(found):
            nonlocal count
            text = found[0]
            plain = "".join(re.findall(r"<w:t[^>]*>([^<]*)</w:t>", text))
            if not ("<w:fldChar" in text or "<w:instrText" in text
                    or (plain and plain.isdigit())):
                return text
            count += 1
            if "</w:rPr>" in text:
                return text.replace("</w:rPr>", '<w:rtl w:val="0"/></w:rPr>')
            return text.replace(
                "<w:r>", '<w:r><w:rPr><w:rtl w:val="0"/></w:rPr>', 1
            )

        parts[name] = re.sub(r"<w:r>.*?</w:r>", run, parts[name], flags=re.S)
    return f"{count} field run(s) w:rtl 0"


def tocnum(parts, *numbers):
    name = "word/document.xml"
    values = iter(numbers or [str(n) for n in range(1, 100)])
    pattern = re.compile(
        r'(<w:instrText xml:space="preserve"> PAGEREF [^<]*</w:instrText>'
        r'</w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>)'
        r'(<w:r><w:fldChar w:fldCharType="end"/>)'
    )
    text, count = pattern.subn(
        lambda found: f"{found[1]}<w:r><w:t>{next(values)}</w:t></w:r>"
        f"{found[2]}", parts[name]
    )
    if not count:
        raise SystemExit("no empty PAGEREF result")
    parts[name] = text
    return f"{count} PAGEREF result(s) filled"


def strong(char):
    """R, L or None (a neutral, digit or mark) for a character."""
    code = ord(char)
    if 0x0590 <= code <= 0x08FF or 0xFB1D <= code <= 0xFDFF \
            or 0xFE70 <= code <= 0xFEFF:
        return "R"
    if char.isalpha():
        return "L"
    return None


def pieces(text):
    """[(direction, text)] at each change of strong direction."""
    found = []
    pending = ""
    for char in text:
        side = strong(char)
        if side is None:
            if found:
                found[-1][1] += char
            else:
                pending += char
            continue
        if found and found[-1][0] == side:
            found[-1][1] += char
        else:
            found.append([side, pending + char])
            pending = ""
    if pending:
        found.append(["L", pending])
    return found


def with_rtl(rpr):
    if not rpr:
        return "<w:rPr><w:rtl/></w:rPr>"
    for tag in ("<w:cs/>", "<w:em ", "<w:lang ", "<w:eastAsianLayout",
                "</w:rPr>"):
        if tag in rpr:
            return rpr.replace(tag, "<w:rtl/>" + tag, 1)
    raise SystemExit("an rPr without its end")


def split(parts):
    count = 0
    names = [
        name for name in sorted(parts)
        if name in ("word/document.xml", "word/footnotes.xml")
        or re.fullmatch(r"word/(header|footer)\d+\.xml", name)
    ]
    run = re.compile(
        r'<w:r>(<w:rPr>(?:(?!</w:rPr>).)*</w:rPr>)?'
        r'<w:t( xml:space="preserve")?>([^<]*)</w:t></w:r>', re.S
    )

    def one(found):
        nonlocal count
        rpr, text = found[1] or "", found[3]
        if not any(strong(char) == "R" for char in text):
            return found[0]
        count += 1
        out = []
        for side, piece in pieces(text):
            piece_rpr = with_rtl(rpr) if side == "R" else rpr
            out.append(
                f'<w:r>{piece_rpr}<w:t xml:space="preserve">{piece}</w:t>'
                "</w:r>"
            )
        return "".join(out)

    for name in names:
        parts[name] = run.sub(one, parts[name])
    if not count:
        raise SystemExit("no run with right-to-left letters")
    return f"{count} run(s) split, RTL pieces w:rtl"


TEXT_RUN = re.compile(
    r'<w:r>(<w:rPr>(?:(?!</w:rPr>).)*</w:rPr>)?'
    r'<w:t( xml:space="preserve")?>([^<]*)</w:t></w:r>', re.S
)


def resolved(text, forced=None):
    """Per character True when it resolves right-to-left in an RTL
    paragraph (see `resolve`); `forced` marks characters taken as Latin."""
    forced = forced or [False] * len(text)
    kinds = []
    last = "R"
    for char, latin in zip(text, forced):
        side = "L" if latin else strong(char)
        if side is None and char.isdigit():
            side = "L" if last == "L" else "N"
        kinds.append(side or "N")
        if side in ("L", "R"):
            last = side
    out = [kind == "R" for kind in kinds]
    i = 0
    while i < len(kinds):
        if kinds[i] != "N":
            i += 1
            continue
        j = i
        while j < len(kinds) and kinds[j] == "N":
            j += 1
        before = kinds[i - 1] if i else "R"
        after = kinds[j] if j < len(kinds) else "R"
        rtl_ = not (before == "L" and after == "L")
        for k in range(i, j):
            out[k] = rtl_
        i = j
    return out


def resolve(parts):
    count = 0
    names = [
        name for name in sorted(parts)
        if name in ("word/document.xml", "word/footnotes.xml")
        or re.fullmatch(r"word/(header|footer)\d+\.xml", name)
    ]

    def paragraph(found):
        nonlocal count
        text = found[0]
        runs = list(TEXT_RUN.finditer(text))
        whole = "".join(run[3] for run in runs)
        if not any(strong(char) == "R" for char in whole):
            return text
        forced = [
            'w:val="VerbatimChar"' in (run[1] or "")
            for run in runs for _ in run[3]
        ]
        flags = resolved(whole, forced)
        out = []
        at = 0
        cursor = 0
        for run in runs:
            rpr, body = run[1] or "", run[3]
            mine = flags[cursor:cursor + len(body)]
            cursor += len(body)
            pieces_ = []
            for char, flag in zip(body, mine):
                if pieces_ and pieces_[-1][0] == flag:
                    pieces_[-1][1] += char
                else:
                    pieces_.append([flag, char])
            new = "".join(
                f'<w:r>{with_rtl(rpr) if flag else rpr}'
                f'<w:t xml:space="preserve">{piece}</w:t></w:r>'
                for flag, piece in pieces_
            ) or run[0]
            out.append(text[at:run.start()] + new)
            at = run.end()
            count += 1
        out.append(text[at:])
        return "".join(out)

    for name in names:
        parts[name] = re.sub(
            r"<w:p[ >](?:(?!</w:p>).)*</w:p>", paragraph, parts[name],
            flags=re.S
        )
    if not count:
        raise SystemExit("no paragraph with right-to-left letters")
    return f"{count} run(s) resolved, RTL pieces w:rtl"


def lang(parts, old, new):
    count = 0

    def one(found):
        nonlocal count
        element = found[0]
        for attr in ("w:val", "w:eastAsia", "w:bidi"):
            if f'{attr}="{old}"' in element:
                element = element.replace(f'{attr}="{old}"', f'{attr}="{new}"')
                count += 1
        return element

    for name in (STYLES, "word/document.xml", "word/footnotes.xml"):
        if name in parts:
            parts[name] = re.sub(r"<w:lang\b[^>]*>", one, parts[name])
    if not count:
        raise SystemExit(f"no w:lang {old}")
    return f"{count} w:lang value(s) {old} -> {new}"


def codenoproof(parts):
    text = parts[STYLES]
    found = re.search(
        r'(<w:style [^>]*w:styleId="VerbatimChar".*?<w:rPr>'
        r'(?:<w:rFonts [^>]*/>)?)', text, re.S
    )
    if not found:
        raise SystemExit("no Verbatim Char rPr")
    parts[STYLES] = (
        text[:found.end()] + "<w:noProof/>" + text[found.end():]
    )
    return "Verbatim Char w:noProof"


def main():
    source, target = sys.argv[1:3]
    steps = [[]]
    for arg in sys.argv[3:]:
        if arg == "+":
            steps.append([])
        else:
            steps[-1].append(arg)
    with zipfile.ZipFile(source) as zin:
        items = zin.infolist()
        data = {item.filename: zin.read(item.filename) for item in items}
    names = (
        "word/settings.xml", STYLES, "word/footnotes.xml", "word/document.xml"
    )
    parts = {
        name: body.decode("utf-8") for name, body in data.items()
        if name in names or re.fullmatch(r"word/(header|footer)\d+\.xml", name)
    }
    modes = {
        "rtl": rtl, "nolig": nolig, "nokern": nokern, "widow0": widow0,
        "hyphen": hyphen, "codeltr": codeltr, "barswap": barswap,
        "furnswap": furnswap, "furnltr": furnltr, "fieldltr": fieldltr,
        "tocnum": tocnum, "split": split, "resolve": resolve, "lang": lang,
        "codenoproof": codenoproof
    }
    done = "; ".join(modes[mode](parts, *extra) for mode, *extra in steps)
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as zout:
        for item in items:
            body = data[item.filename]
            if item.filename in parts:
                body = parts[item.filename].encode("utf-8")
            zout.writestr(item, body)
    print(f"{target}: {done}")


if __name__ == "__main__":
    main()
