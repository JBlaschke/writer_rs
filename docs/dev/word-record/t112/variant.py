"""Make t112-variant.docx from writer's build of t112-lists.md: the same
document with raw OpenXML changes that tell where Word puts a list number
and a left border (T112's Word record).

- Numbering: the second level (ilvl 1) of every list aligned left, the
  third (ilvl 2) centred; the first stays right-aligned (writer's). A
  left-aligned number starts at w:left − w:hanging; a centred one is
  centred there.
- Left borders, direct on four body paragraphs with the text at 15.25 pt
  (w:ind left 305), 1.5 pt wide (sz 12): HE1 w:space 0, HK1 4, HP1 14 (as
  Block Text), HU1 14 with sz 4 (0.5 pt).

usage: variant.py <t112-lists.docx> <t112-variant.docx>"""
import re
import sys
import zipfile

BORDERS = {"HE1": (12, 0), "HK1": (12, 4), "HP1": (12, 14), "HU1": (4, 14)}


def numbering(xml):
    def level(match):
        text = match[0]
        ilvl = int(match[1])
        jc = {1: "left", 2: "center"}.get(ilvl)
        if jc:
            text = text.replace(
                '<w:lvlJc w:val="right"/>', f'<w:lvlJc w:val="{jc}"/>'
            )
        return text
    return re.sub(r'<w:lvl w:ilvl="(\d)">.*?</w:lvl>', level, xml, flags=re.S)


def document(xml):
    def paragraph(match):
        text = match[0]
        for tag, (size, space) in BORDERS.items():
            if f">{tag} EFH<" in text:
                border = (
                    '<w:pBdr><w:left w:val="single" '
                    f'w:sz="{size}" w:space="{space}" w:color="C8C9C3"/>'
                    '</w:pBdr><w:ind w:left="305"/>'
                )
                text = re.sub(
                    r"(<w:pStyle [^>]*/>)", r"\1" + border, text, count=1
                )
        return text
    return re.sub(r"<w:p[ >].*?</w:p>", paragraph, xml, flags=re.S)


def main():
    source, target = sys.argv[1], sys.argv[2]
    with zipfile.ZipFile(source) as zin, \
            zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as zout:
        for item in zin.infolist():
            data = zin.read(item.filename)
            if item.filename == "word/numbering.xml":
                data = numbering(data.decode()).encode()
            elif item.filename == "word/document.xml":
                data = document(data.decode()).encode()
            zout.writestr(item, data)


if __name__ == "__main__":
    main()
