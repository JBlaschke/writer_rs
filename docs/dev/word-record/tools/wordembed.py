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

usage: wordembed.py <in.docx> <out.docx> [--family "Libertinus Serif"]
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
    squashed = family.replace(" ", "")
    # The PostScript name keeps its length (the CFF table holds it too):
    # the prefix replaces the end of the family part.
    short = (prefix + squashed)[:len(squashed)]
    name = tables[b"name"]
    _, count, start = struct.unpack(">HHH", name[:6])
    records, strings = [], b""
    for index in range(count):
        platform, encoding, language, name_id, length, offset = \
            struct.unpack(">HHHHHH", name[6 + 12 * index:18 + 12 * index])
        raw = name[start + offset:start + offset + length]
        wide = platform in (0, 3)
        text = raw.decode("utf-16-be" if wide else "mac_roman")
        text = text.replace(squashed, short)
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
            squashed.encode() + b"-", short.encode() + b"-"
        )
    return sfnt_build(version, tables)


def obfuscate(data, key):
    """ECMA-376's obfuscation: the first 32 bytes XORed with the GUID's 16
    bytes in reverse order."""
    digits = bytes.fromhex(key.strip("{}").replace("-", ""))[::-1]
    head = bytes(data[index] ^ digits[index % 16] for index in range(32))
    return head + data[32:]


def scratch_copy(source, target, family, prefix, fonts):
    renamed = f"{prefix} {family}"
    stem = family.replace(" ", "")
    faces = []
    for face, element in (("Regular", "embedRegular"), ("Bold", "embedBold")):
        path = pathlib.Path(fonts) / f"{stem}-{face}.otf"
        if path.exists():
            faces.append((face, element, path))
    if not faces:
        raise SystemExit(f"no {stem}-*.otf in {fonts}")
    keys = [("{" + str(uuid.uuid4()).upper() + "}") for _ in faces]
    entries = "".join(
        f'<w:{element} r:id="rIdT{number}" w:fontKey="{key}"/>'
        for number, ((_, element, _), key) in enumerate(zip(faces, keys), 1)
    )
    font_table = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        f'<w:fonts xmlns:w="{W}" xmlns:r="{R}"><w:font w:name="{renamed}">'
        '<w:charset w:val="00"/><w:family w:val="roman"/>'
        f'<w:pitch w:val="variable"/>{entries}</w:font></w:fonts>'
    )
    table_rels = (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/'
        '2006/relationships">'
        + "".join(
            f'<Relationship Id="rIdT{number}" Type="{FONT_REL}" '
            f'Target="fonts/t112font{number}.odttf"/>'
            for number in range(1, len(faces) + 1)
        )
        + "</Relationships>"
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
                    text = text.replace(f'"{family}"', f'"{renamed}"')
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
            for number, ((_, _, path), key) in enumerate(zip(faces, keys), 1):
                font = rename(path.read_bytes(), family, prefix)
                zout.writestr(
                    f"word/fonts/t112font{number}.odttf", obfuscate(font, key)
                )
    return [face for face, _, _ in faces]


def main():
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    options = dict(zip(sys.argv[1:], sys.argv[2:]))
    source, target = pathlib.Path(args[0]), pathlib.Path(args[1])
    faces = scratch_copy(
        source, target, options.get("--family", "Libertinus Serif"),
        options.get("--prefix", "T112"), options.get("--fonts", FONTS)
    )
    print(f"{target}: embedded {', '.join(faces)}")


if __name__ == "__main__":
    main()
