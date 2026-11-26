"""Make t112-right.docx from writer's build of t112-right.md: eight body
paragraphs with raw OpenXML right borders that tell where Word puts a
right border (T112's Word record, round 2), as variant.py does for the
left.

Every bordered paragraph's text area ends 70 pt right of the left margin
(w:ind right 7672 on A4 with 1417-twip margins), so the border is in the
window at 0.1 pt per pixel and the text ("Hx1 EFH", about 44 pt) ends
before it.

- HB1, HC1, HD1: right border 1.5 pt wide (sz 12), w:space 0, 4 and 14;
  HE1: w:space 14 with sz 4 (0.5 pt), as variant.py's left borders.
- HF1: a left and a right border with sz 12 and w:space 12, what writer
  writes for layer 0's quote since round 2, the text at 15.25 pt
  (w:ind left 305).
- HG1: no border, the text at 70 pt (w:ind left 1400): how the reading's
  scale holds where the right borders are.

usage: right.py <t112-right.docx> <t112-right-variant.docx>"""
import re
import sys
import zipfile

INSET = 7672
SIDE = '<w:{side} w:val="single" w:sz="{size}" w:space="{space}" ' \
    'w:color="C8C9C3"/>'


def border(sides, size, space):
    lines = "".join(
        SIDE.format(side=side, size=size, space=space) for side in sides
    )
    return f"<w:pBdr>{lines}</w:pBdr>"


CHANGES = {
    "HB1": border(["right"], 12, 0) + f'<w:ind w:right="{INSET}"/>',
    "HC1": border(["right"], 12, 4) + f'<w:ind w:right="{INSET}"/>',
    "HD1": border(["right"], 12, 14) + f'<w:ind w:right="{INSET}"/>',
    "HE1": border(["right"], 4, 14) + f'<w:ind w:right="{INSET}"/>',
    "HF1": border(["left", "right"], 12, 12)
    + f'<w:ind w:left="305" w:right="{INSET}"/>',
    "HG1": '<w:ind w:left="1400"/>',
}


def document(xml):
    def paragraph(match):
        text = match[0]
        for tag, properties in CHANGES.items():
            if f">{tag} EFH<" in text:
                text = re.sub(
                    r"(<w:pStyle [^>]*/>)", r"\1" + properties, text,
                    count=1
                )
        return text
    return re.sub(r"<w:p[ >].*?</w:p>", paragraph, xml, flags=re.S)


def main():
    source, target = sys.argv[1], sys.argv[2]
    with zipfile.ZipFile(source) as zin, \
            zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as zout:
        for item in zin.infolist():
            data = zin.read(item.filename)
            if item.filename == "word/document.xml":
                data = document(data.decode()).encode()
            zout.writestr(item, data)


if __name__ == "__main__":
    main()
