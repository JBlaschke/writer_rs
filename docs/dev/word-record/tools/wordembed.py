"""Make a Word scratch copy of a DOCX whose font is embedded under a name of
its own, for a Mac where the font is not installed.

writer's built-in design sets Libertinus Serif, which this Mac does not
have; Word would set the text in a substitute and every line box would
move. The copy embeds the font files (Regular and Bold, obfuscated as
ECMA-376 Part 1 §17.8.1 says) under a renamed family, `<prefix> <family>`
(PostScript name `<prefix><family>-<face>`, shortened to keep the CFF
table's length), and the DOCX's runs name that family. The renamed family
is one no other document asks for, so the fonts Word loads for this copy
change nothing in any other open document, and nothing is installed. The
font files' metrics, outlines and advances are unchanged: only the `name`
table and the CFF table's font name differ.

The copy also loses `w:updateFields` (as wordq.py's), so that Word opens it
without a prompt.

T113 embeds several families at once (`--families`, comma-separated, each
with the faces FACES lists: Libertinus Serif and DejaVu Sans Mono in their
four faces, New Computer Modern Math's Book face under its installed name,
"NewComputerModernMath"); `m:mathFont` in settings.xml is renamed with the
runs' fonts, so an embedded math font is the one the copy asks for.

usage: wordembed.py <in.docx> <out.docx> [--family "Libertinus Serif"]
       [--families "Libertinus Serif,DejaVu Sans Mono"]
       [--prefix T112] [--fonts vendor/typst-assets/files/fonts]"""
import pathlib
import re
import struct
import sys
import uuid
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[4]
FONTS = ROOT / "vendor" / "typst-assets" / "files" / "fonts"
W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
FONT_REL = f"{R}/font"
TABLE_REL = f"{R}/fontTable"
TABLE_TYPE = (
    "application/vnd.openxmlformats-officedocument."
    "wordprocessingml.fontTable+xml"
)
OBFUSCATED = "application/vnd.openxmlformats-officedocument.obfuscatedFont"
# The files of each family's faces (T113), by the font table's element.
FACES = {
    "Libertinus Serif": [
        ("embedRegular", "LibertinusSerif-Regular.otf"),
        ("embedBold", "LibertinusSerif-Bold.otf"),
        ("embedItalic", "LibertinusSerif-Italic.otf"),
        ("embedBoldItalic", "LibertinusSerif-BoldItalic.otf"),
    ],
    "DejaVu Sans Mono": [
        ("embedRegular", "DejaVuSansMono.ttf"),
        ("embedBold", "DejaVuSansMono-Bold.ttf"),
        ("embedItalic", "DejaVuSansMono-Oblique.ttf"),
        ("embedBoldItalic", "DejaVuSansMono-BoldOblique.ttf"),
    ],
    "NewComputerModernMath": [("embedRegular", "NewCMMath-Book.otf")],
}


def checksum(data):
    data = data + b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF


def sfnt_tables(data):
    count = struct.unpack(">H", data[4:6])[0]
    tables = {}
    for index in range(count):
        tag, _, offset, length = struct.unpack(
            ">4sIII", data[12 + 16 * index:28 + 16 * index]
        )
        tables[tag] = data[offset:offset + length]
    return tables


def sfnt_build(version, tables):
    """An sfnt with `tables` (tag -> bytes), checksums and head's
    checkSumAdjustment recomputed."""
    tags = sorted(tables)
    count = len(tags)
    power = 1 << (count.bit_length() - 1)
    header = struct.pack(
        ">IHHHH", version, count, power * 16, power.bit_length() - 1,
        count * 16 - power * 16
    )
    if b"head" in tables:
        head = bytearray(tables[b"head"])
        head[8:12] = b"\0\0\0\0"
        tables[b"head"] = bytes(head)
    offset = 12 + 16 * count
    records, body = b"", b""
    for tag in tags:
        table = tables[tag]
        records += struct.pack(
            ">4sIII", tag, checksum(table), offset, len(table)
        )
        padded = table + b"\0" * (-len(table) % 4)
        body += padded
        offset += len(padded)
    font = bytearray(header + records + body)
    if b"head" in tables:
        adjust = (0xB1B0AFBA - checksum(bytes(font))) & 0xFFFFFFFF
        start = font.find(tables[b"head"], 12 + 16 * count)
        font[start + 8:start + 12] = struct.pack(">I", adjust)
    return bytes(font)


def rename(data, family, prefix):
    """The font file `data` with its family renamed to `prefix family`."""
    version = struct.unpack(">I", data[:4])[0]
    tables = sfnt_tables(data)
    name = tables[b"name"]
    _, count, start = struct.unpack(">HHH", name[:6])
    entries = []
    for index in range(count):
        platform, encoding, language, name_id, length, offset = \
            struct.unpack(">HHHHHH", name[6 + 12 * index:18 + 12 * index])
        raw = name[start + offset:start + offset + length]
        wide = platform in (0, 3)
        text = raw.decode("utf-16-be" if wide else "mac_roman")
        entries.append([platform, encoding, language, name_id, wide, text])
    # The PostScript name keeps its length (the CFF table holds it too):
    # the prefix replaces the end of the part before the face.
    postscript = next(
        (entry[5] for entry in entries if entry[3] == 6), family
    )
    base = postscript.split("-")[0]
    short = (prefix + base)[:len(base)]
    records, strings = [], b""
    for platform, encoding, language, name_id, wide, text in entries:
        if name_id == 16:
            # The typographic family (New Computer Modern Math's
            # "NewComputerModern Math"): the family the DOCX names.
            text = f"{prefix} {family}"
        elif name_id in (1, 4):
            text = text.replace(family, f"{prefix} {family}")
        else:
            text = text.replace(base, short)
            if name_id == 3:
                text = text.replace(family, f"{prefix} {family}")
        raw = text.encode("utf-16-be" if wide else "mac_roman")
        records.append((
            platform, encoding, language, name_id, len(raw), len(strings)
        ))
        strings += raw
    table = struct.pack(">HHH", 0, count, 6 + 12 * count)
    table += b"".join(struct.pack(">HHHHHH", *record) for record in records)
    tables[b"name"] = table + strings
    if b"CFF " in tables:
        tables[b"CFF "] = tables[b"CFF "].replace(
            base.encode() + b"-", short.encode() + b"-"
        )
    return sfnt_build(version, tables)


def obfuscate(data, key):
    """ECMA-376's obfuscation: the first 32 bytes XORed with the GUID's 16
    bytes in reverse order."""
    digits = bytes.fromhex(key.strip("{}").replace("-", ""))[::-1]
    head = bytes(data[index] ^ digits[index % 16] for index in range(32))
    return head + data[32:]


def scratch_copy(source, target, family, prefix, fonts):
    """T112's copy: `family`'s Regular and Bold (`<Family>-<Face>.otf`)."""
    stem = family.replace(" ", "")
    faces = []
    for face, element in (("Regular", "embedRegular"), ("Bold", "embedBold")):
        path = pathlib.Path(fonts) / f"{stem}-{face}.otf"
        if path.exists():
            faces.append((element, path))
    if not faces:
        raise SystemExit(f"no {stem}-*.otf in {fonts}")
    embed_copy(source, target, [(family, faces)], prefix)
    return [path.stem.split("-")[-1] for _, path in faces]


def families_copy(source, target, families, prefix, fonts):
    """T113's copy: each family in `families` with the faces FACES lists
    that `fonts` holds."""
    chosen = []
    for family in families:
        faces = [
            (element, pathlib.Path(fonts) / file)
            for element, file in FACES[family]
            if (pathlib.Path(fonts) / file).exists()
        ]
        if not faces:
            raise SystemExit(f"no file of {family} in {fonts}")
        chosen.append((family, faces))
    embed_copy(source, target, chosen, prefix)
    return [
        f"{family}: {', '.join(path.name for _, path in faces)}"
        for family, faces in chosen
    ]


def embed_copy(source, target, families, prefix):
    """Writes `target`: `source` with each (family, [(element, path)]) in
    `families` embedded under `prefix family`, which the runs, the styles
    and `m:mathFont` name instead."""
    renamed = {family: f"{prefix} {family}" for family, _ in families}
    fonts, rels, parts = "", "", []
    number = 0
    for family, faces in families:
        entries = ""
        for element, path in faces:
            number += 1
            key = "{" + str(uuid.uuid4()).upper() + "}"
            entries += (
                f'<w:{element} r:id="rIdT{number}" w:fontKey="{key}"/>'
            )
            rels += (
                f'<Relationship Id="rIdT{number}" Type="{FONT_REL}" '
                f'Target="fonts/t112font{number}.odttf"/>'
            )
            font = rename(path.read_bytes(), family, prefix)
            parts.append((
                f"word/fonts/t112font{number}.odttf", obfuscate(font, key)
            ))
        kind = "modern" if "Mono" in family else "roman"
        pitch = "fixed" if "Mono" in family else "variable"
        fonts += (
            f'<w:font w:name="{renamed[family]}"><w:charset w:val="00"/>'
            f'<w:family w:val="{kind}"/><w:pitch w:val="{pitch}"/>'
            f"{entries}</w:font>"
        )
    font_table = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        f'<w:fonts xmlns:w="{W}" xmlns:r="{R}">{fonts}</w:fonts>'
    )
    table_rels = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/'
        f'2006/relationships">{rels}</Relationships>'
    )
    with zipfile.ZipFile(source) as zin:
        names = zin.namelist()
        if "word/fontTable.xml" in names:
            raise SystemExit(f"{source} has a font table already")
        with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as zout:
            for item in zin.infolist():
                data = zin.read(item.filename)
                name = item.filename
                if name.startswith("word/") and name.endswith(".xml"):
                    text = data.decode("utf-8")
                    for family, new in renamed.items():
                        text = text.replace(f'"{family}"', f'"{new}"')
                    if name == "word/settings.xml":
                        text = re.sub(r"<w:updateFields[^>]*/>", "", text)
                        # CT_Settings puts embedTrueTypeFonts after zoom.
                        text = re.sub(
                            r"(<w:zoom[^>]*/>)", r"\1<w:embedTrueTypeFonts/>",
                            text, count=1
                        )
                    data = text.encode("utf-8")
                elif name == "word/_rels/document.xml.rels":
                    text = data.decode("utf-8").replace(
                        "</Relationships>",
                        f'<Relationship Id="rIdT112Fonts" Type="{TABLE_REL}" '
                        'Target="fontTable.xml"/></Relationships>'
                    )
                    data = text.encode("utf-8")
                elif name == "[Content_Types].xml":
                    text = data.decode("utf-8")
                    text = text.replace(
                        "<Default ",
                        f'<Default Extension="odttf" '
                        f'ContentType="{OBFUSCATED}"/><Default ', 1
                    ).replace(
                        "</Types>",
                        '<Override PartName="/word/fontTable.xml" '
                        f'ContentType="{TABLE_TYPE}"/></Types>'
                    )
                    data = text.encode("utf-8")
                zout.writestr(item, data)
            zout.writestr("word/fontTable.xml", font_table)
            zout.writestr("word/_rels/fontTable.xml.rels", table_rels)
            for part, data in parts:
                zout.writestr(part, data)


def main():
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    options = dict(zip(sys.argv[1:], sys.argv[2:]))
    source, target = pathlib.Path(args[0]), pathlib.Path(args[1])
    if "--families" in options:
        faces = families_copy(
            source, target, options["--families"].split(","),
            options.get("--prefix", "T113"), options.get("--fonts", FONTS)
        )
        print(f"{target}: embedded {'; '.join(faces)}")
        return
    faces = scratch_copy(
        source, target, options.get("--family", "Libertinus Serif"),
        options.get("--prefix", "T112"), options.get("--fonts", FONTS)
    )
    print(f"{target}: embedded {', '.join(faces)}")


if __name__ == "__main__":
    main()
