"""Variants of a built DOCX that try whether Word then keeps a line with a
footnote mark at its pitch (T115: the marks' `w:position` grows Word's
lines).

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
      and 0.5 pt), `200A 5` (a hair space and 0.25 pt) or `20 -40`."""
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


def main():
    source, target, mode = sys.argv[1:4]
    extra = sys.argv[4:]
    with zipfile.ZipFile(source) as zin:
        items = zin.infolist()
        data = {item.filename: zin.read(item.filename) for item in items}
    names = ("word/settings.xml", "word/styles.xml", "word/footnotes.xml")
    parts = {name: data[name].decode("utf-8") for name in names}
    modes = {
        "compat": compat, "superscript": superscript, "footnotepr": footnotepr,
        "raise": raise_, "exact": exact, "numgap": numgap
    }
    done = modes[mode](
        parts, *extra
    )
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as zout:
        for item in items:
            body = data[item.filename]
            if item.filename in parts:
                body = parts[item.filename].encode("utf-8")
            zout.writestr(item, body)
    print(f"{target}: {done}")


if __name__ == "__main__":
    main()
