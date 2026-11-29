"""Variants of a built DOCX: T115's (whether Word keeps a line with a
footnote mark at its pitch) and T116's (`rulespace`: a header's or
footer's rule border at another `w:space`; `ruleind`: its paragraph
indented). A copy of t115/variant.py; here the parts are whichever of
settings, styles, footnotes, document, headers and footers the DOCX
holds.

  variant.py <in.docx> <out.docx> rulespace <points>
      Sets the `w:space` of every paragraph border in the header and
      footer parts to <points> (C62 writes clamp(round(0.3 size - 1 -
      w/2), 0, 31): 2 for an 11 pt header with a 0.5 pt rule; `rulespace
      1` asks whether Word measures the border's space from the line box,
      as word.py models: the rule's centre 1 pt higher, 53.86 against
      54.86 in case-x2).

  variant.py <in.docx> <out.docx> ruleind <twips>
      Indents every header and footer paragraph that holds a border by
      <twips> on each side (`w:ind w:left w:right`, after its
      `w:spacing`): T116's Word record found the rules 1.55 pt past each
      end of the text (-1.55 and 455.15 on case-x2's 453.60 pt text);
      `ruleind 31` asks whether Word then draws them from 0 to 453.60.

  variant.py <in.docx> <out.docx> compat [option]
      Adds one compatibility option to word/settings.xml's w:compat,
      before its w:compatSetting (the schema's order); by default
      `w:noSpaceRaiseLower` ("Do not increase line height for
      raised/lowered text").
  variant.py <in.docx> <out.docx> superscript <half-points>
      Gives the Footnote Reference style `w:vertAlign` superscript at the
      size given in place of its `w:position` and size (in CT_RPr's
      order: size, then vertAlign), and drops the note numbers' own
      `w:position`.
  variant.py <in.docx> <out.docx> footnotepr
      Adds settings.xml's `w:footnotePr` naming the separator and
      continuation separator footnotes (`w:footnote` -1 and 0), before
      w:compat (CT_Settings' order), as Word writes it: whether Word then
      draws footnotes.xml's separator rather than its own.
  variant.py <in.docx> <out.docx> raise <reference> <number>
      Sets the Footnote Reference style's `w:position` to <reference>
      half points and the note numbers' own to <number> (remedy a: a raise
      low enough that Word grows no line; by Word's model 4 and 2 at the
      defaults' sizes).
  variant.py <in.docx> <out.docx> exact <twips> [<note twips>]
      Sets the document defaults' line to exactly <twips> and, when given,
      Footnote Text's to exactly <note twips> (remedy b: whether an exact
      line keeps a line with a mark at its pitch).
  variant.py <in.docx> <out.docx> numgap <hex> <twips>
      Drops the note numbers' `w:spacing` and puts a run after each number
      holding the character U+<hex> with `w:spacing` <twips> (none for 0),
      in the note's own size: candidates for the 0.05 em gap that Word
      skips on a footnoteRef run, such as `200B 10` (a zero-width space
      and 0.5 pt), `200A 5` (a hair space and 0.25 pt) or `20 -40`.
  variant.py <in.docx> <out.docx> mark <half-points> <reference> <number>
      Sets the Footnote Reference style's size (`w:sz`, `w:szCs`) and
      `w:position` to <half-points> and <reference>, and the note numbers'
      own `w:position` to <number> (their size is the style's, as writer
      writes it): D36's marks, sz 14 with 6 and 5 (T115's follow-up).
  variant.py <in.docx> <out.docx> sepafter <twips> [<continuation twips>]
      Sets the separator footnote's paragraph's `w:after` to <twips> and,
      when given, the continuation separator's to the second value: Word
      adds a separator's space after to the first note's space before
      (T115's follow-up), so 0 leaves the note's gap alone. `-` for
      <twips> leaves the separator's alone.
  variant.py <in.docx> <out.docx> sepright <twips> [<continuation twips>]
      Sets the separator's and the continuation separator's right indent
      (`w:ind w:right`) in the same way: a continuation separator of
      another length shows which of the two Word draws (T115's
      follow-up: `sepright - 3078`, 299.7 pt against 149.7).
  variant.py <in.docx> <out.docx> after <tag> <twips>
      Gives the body paragraph whose text starts with <tag> a direct
      `w:spacing w:after` of <twips>: whether Word ends a page one line
      early because it keeps the reference paragraph's space after above
      the notes area (T115's follow-up, confirmed reading: `after SM1 0`
      on t115-split, `after FR1 0` on t115-foot).

Modes combine in one output, each after a `+`, applied in turn:
`variant.py in.docx out.docx mark 14 6 5 + footnotepr + numgap 200B 10`."""
import re
import sys
import zipfile


def compat(parts, option="noSpaceRaiseLower"):
    text, count = re.subn(
        r"<w:compat>", f"<w:compat><w:{option}/>", parts["word/settings.xml"]
    )
    if count != 1:
        raise SystemExit("no single w:compat in settings.xml")
    parts["word/settings.xml"] = text
    return f"w:{option} added"


def superscript(parts, size):
    style = re.compile(
        r'(<w:style w:styleId="FootnoteReference".*?<w:rPr>)(.*?)(</w:rPr>)',
        re.S
    )
    text, count = style.subn(
        rf'\g<1><w:sz w:val="{size}"/><w:szCs w:val="{size}"/>'
        rf'<w:vertAlign w:val="superscript"/>\g<3>',
        parts["word/styles.xml"]
    )
    if count != 1:
        raise SystemExit("no single Footnote Reference style")
    parts["word/styles.xml"] = text
    notes, dropped = re.subn(
        r'<w:position w:val="7"/>', "", parts["word/footnotes.xml"]
    )
    parts["word/footnotes.xml"] = notes
    return f"superscript at {size} half points, {dropped} positions dropped"


def footnotepr(parts):
    text, count = re.subn(
        r"<w:compat>",
        '<w:footnotePr><w:footnote w:id="-1"/><w:footnote w:id="0"/>'
        "</w:footnotePr><w:compat>", parts["word/settings.xml"]
    )
    if count != 1 or "<w:footnotePr>" in parts["word/settings.xml"]:
        raise SystemExit("no single w:compat, or a w:footnotePr already")
    parts["word/settings.xml"] = text
    return "w:footnotePr (-1, 0) added"


def raise_(parts, reference, number):
    style = re.compile(
        r'(<w:style w:styleId="FootnoteReference".*?<w:position w:val=")'
        r'\d+(")', re.S
    )
    text, count = style.subn(
        rf"\g<1>{reference}\g<2>", parts["word/styles.xml"]
    )
    if count != 1:
        raise SystemExit("no single Footnote Reference position")
    parts["word/styles.xml"] = text
    notes, changed = re.subn(
        r'(<w:rStyle w:val="FootnoteReference"/>(?:<w:spacing [^>]*/>)?'
        r'<w:position w:val=")\d+(")', rf"\g<1>{number}\g<2>",
        parts["word/footnotes.xml"]
    )
    parts["word/footnotes.xml"] = notes
    return f"raise {reference}, numbers {number} ({changed} runs)"


def exact(parts, line, note=None):
    defaults = re.compile(
        r'(<w:pPrDefault><w:pPr><w:spacing [^>]*w:line=")\d+'
        r'(" w:lineRule=")auto(")'
    )
    text, count = defaults.subn(
        rf"\g<1>{line}\g<2>exact\g<3>", parts["word/styles.xml"]
    )
    if count != 1:
        raise SystemExit("no single auto line in the document defaults")
    done = f"defaults exactly {line}"
    if note is not None:
        style = re.compile(
            r'(<w:style w:styleId="FootnoteText".*?<w:spacing )', re.S
        )
        text, count = style.subn(
            rf'\g<1>w:line="{note}" w:lineRule="exact" ', text
        )
        if count != 1:
            raise SystemExit("no single Footnote Text spacing")
        done += f", Footnote Text exactly {note}"
    parts["word/styles.xml"] = text
    return done


def numgap(parts, code, twips):
    char = chr(int(code, 16))
    spacing = f'<w:spacing w:val="{twips}"/>' if int(twips) else ""
    run = (
        f"<w:r><w:rPr>{spacing}</w:rPr>"
        f'<w:t xml:space="preserve">{char}</w:t></w:r>'
    )
    notes, dropped = re.subn(
        r'(<w:rStyle w:val="FootnoteReference"/>)<w:spacing [^>]*/>',
        r"\g<1>", parts["word/footnotes.xml"]
    )
    notes, count = re.subn(
        r"(<w:footnoteRef/></w:r>)", rf"\g<1>{run}", notes
    )
    parts["word/footnotes.xml"] = notes
    return f"U+{code.upper()} with {twips} after {count} numbers ({dropped})"


def mark(parts, size, reference, number):
    style = re.compile(
        r'(<w:style w:styleId="FootnoteReference".*?<w:rPr>)(.*?)(</w:rPr>)',
        re.S
    )
    found = style.search(parts["word/styles.xml"])
    if found is None or len(style.findall(parts["word/styles.xml"])) != 1:
        raise SystemExit("no single Footnote Reference style")
    props = found[2]
    values = (("position", reference), ("sz", size), ("szCs", size))
    for name, value in values:
        props, count = re.subn(
            rf'<w:{name} w:val="\d+"/>', f'<w:{name} w:val="{value}"/>', props
        )
        if count != 1:
            raise SystemExit(f"Footnote Reference has no single w:{name}")
    parts["word/styles.xml"] = (
        parts["word/styles.xml"][:found.start(2)] + props
        + parts["word/styles.xml"][found.end(2):]
    )
    notes, changed = re.subn(
        r'(<w:rStyle w:val="FootnoteReference"/>(?:<w:spacing [^>]*/>)?'
        r'<w:position w:val=")\d+(")', rf"\g<1>{number}\g<2>",
        parts["word/footnotes.xml"]
    )
    parts["word/footnotes.xml"] = notes
    return (
        f"Footnote Reference sz {size} raised {reference}, numbers raised "
        f"{number} ({changed} runs)"
    )


def separators(parts, element, name, twips, continuation):
    """Sets attribute `name` of the first `element` in the separator
    footnote to `twips` and in the continuation separator's to
    `continuation`; None or "-" leaves that one alone."""
    done = []
    kinds = (("separator", twips), ("continuationSeparator", continuation))
    for kind, value in kinds:
        if value in (None, "-"):
            continue
        note = re.compile(
            rf'(<w:footnote w:type="{kind}" w:id="-?\d+">.*?'
            rf'<w:{element} [^>]*w:{name}=")\d+(")', re.S
        )
        text, count = note.subn(
            rf"\g<1>{value}\g<2>", parts["word/footnotes.xml"]
        )
        if count != 1:
            raise SystemExit(f"no single {kind} footnote with w:{name}")
        parts["word/footnotes.xml"] = text
        done.append(f"{kind} {name} {value}")
    return ", ".join(done)


def sepafter(parts, twips, continuation=None):
    return separators(parts, "spacing", "after", twips, continuation)


def sepright(parts, twips, continuation=None):
    return separators(parts, "ind", "right", twips, continuation)


def after(parts, tag, twips):
    """Gives the one paragraph whose text starts with `tag` a direct
    `w:spacing w:after`, at the end of its `w:pPr` (one is added if it
    has none); properties that already hold a spacing, or anything CT_PPr
    orders after it, stop the variant."""
    text = parts["word/document.xml"]
    found = [
        p for p in re.finditer(r"<w:p>.*?</w:p>", text)
        if "".join(re.findall(r"<w:t(?: [^>]*)?>([^<]*)", p[0]))
        .startswith(tag + " ")
    ]
    if len(found) != 1:
        raise SystemExit(f"no single paragraph starting with {tag}")
    paragraph = found[0][0]
    spacing = f'<w:spacing w:after="{twips}"/>'
    props = re.match(r"<w:p><w:pPr>(.*?)</w:pPr>", paragraph)
    if props is None:
        changed = f"<w:p><w:pPr>{spacing}</w:pPr>" + paragraph[5:]
    else:
        later = (
            "spacing", "ind", "contextualSpacing", "mirrorIndents", "jc",
            "textDirection", "textAlignment", "outlineLvl", "rPr", "sectPr"
        )
        if any(f"<w:{name}" in props[1] for name in later):
            raise SystemExit(f"{tag}'s paragraph needs a hand edit")
        changed = (
            paragraph[:props.end(1)] + spacing + paragraph[props.end(1):]
        )
    parts["word/document.xml"] = (
        text[:found[0].start()] + changed + text[found[0].end():]
    )
    return f"{tag}'s paragraph after {twips}"


def rulespace(parts, points):
    """Sets the `w:space` of every paragraph border (`w:pBdr`'s sides) in
    the header and footer parts to `points` (T116, C62)."""
    count = 0
    for name in sorted(parts):
        if not re.fullmatch(r"word/(header|footer)\d+\.xml", name):
            continue

        def side(found):
            nonlocal count
            count += 1
            return re.sub(r'w:space="\d+"', f'w:space="{points}"', found[0])

        parts[name] = re.sub(
            r"<w:pBdr>.*?</w:pBdr>", side, parts[name], flags=re.S
        )
    if not count:
        raise SystemExit("no paragraph border in a header or footer")
    return f"{count} furniture border(s) at w:space {points}"


def ruleind(parts, twips):
    """Indents every paragraph with a `w:pBdr` in the header and footer
    parts by `twips` on each side (T116)."""
    count = 0
    indent = f'<w:ind w:left="{twips}" w:right="{twips}"/>'
    for name in sorted(parts):
        if not re.fullmatch(r"word/(header|footer)\d+\.xml", name):
            continue

        def ppr(found):
            nonlocal count
            text = found[0]
            if "<w:pBdr>" not in text:
                return text
            if "<w:ind " in text:
                raise SystemExit("a bordered paragraph with its own w:ind")
            text, done = re.subn(
                r"(<w:spacing\b[^>]*/>)", rf"\1{indent}", text, count=1
            )
            if not done:
                raise SystemExit("a bordered paragraph without w:spacing")
            count += 1
            return text

        parts[name] = re.sub(
            r"<w:pPr>.*?</w:pPr>", ppr, parts[name], flags=re.S
        )
    if not count:
        raise SystemExit("no paragraph border in a header or footer")
    return f"{count} furniture border paragraph(s) indented {twips}"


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
        "word/settings.xml", "word/styles.xml", "word/footnotes.xml",
        "word/document.xml"
    )
    parts = {
        name: body.decode("utf-8") for name, body in data.items()
        if name in names or re.fullmatch(r"word/(header|footer)\d+\.xml", name)
    }
    modes = {
        "compat": compat, "superscript": superscript, "footnotepr": footnotepr,
        "raise": raise_, "exact": exact, "numgap": numgap, "mark": mark,
        "sepafter": sepafter, "sepright": sepright, "after": after,
        "rulespace": rulespace, "ruleind": ruleind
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
