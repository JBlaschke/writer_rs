"""Copy a DOCX with another m:mathFont (T113, C19).

  mathfont.py <in.docx> <out.docx> "Cambria Math" [--runs]

writer's layer 0 names NewComputerModernMath in word/settings.xml; the
copy names the given font instead and changes nothing else, so Word's
equation lines can be read under both. With --runs every math run
(`m:r`) also names the font in a `w:rPr`'s `w:rFonts` (ascii and hAnsi),
as Word writes the runs of an equation typed in it; writer's runs name
no font (T113's second reading)."""
import re
import sys
import zipfile


def runs(data, font):
    """Each m:r with a w:rFonts naming `font` after its m:rPr (CT_R:
    m:rPr?, then w:rPr?, then the text)."""
    fonts = (
        f'<w:rPr><w:rFonts w:ascii="{font}" w:hAnsi="{font}"/></w:rPr>'
    ).encode()

    def one(found):
        run = found[0]
        if b"<w:rPr>" in run:
            raise SystemExit("a math run with a w:rPr already")
        if b"</m:rPr>" in run:
            return run.replace(b"</m:rPr>", b"</m:rPr>" + fonts, 1)
        return run.replace(b"<m:r>", b"<m:r>" + fonts, 1)

    return re.subn(rb"<m:r>.*?</m:r>", one, data, flags=re.S)


def main():
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    source, target, font = args[:3]
    pattern = re.compile(rb'<m:mathFont m:val="[^"]*"/>')
    with zipfile.ZipFile(source) as zin, zipfile.ZipFile(
        target, "w", zipfile.ZIP_DEFLATED
    ) as zout:
        for item in zin.infolist():
            data = zin.read(item.filename)
            if item.filename == "word/settings.xml":
                data, count = pattern.subn(
                    f'<m:mathFont m:val="{font}"/>'.encode(), data
                )
                if count != 1:
                    raise SystemExit(f"{count} m:mathFont elements")
            if item.filename == "word/document.xml" and "--runs" in sys.argv:
                data, count = runs(data, font)
                print(f"{target}: {count} math runs name {font}")
            zout.writestr(item, data)


if __name__ == "__main__":
    main()
