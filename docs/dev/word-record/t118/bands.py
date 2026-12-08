"""Print the text lines and their ink segments of Word's pages (a wordx.py
reading, stitched by sheet.py) and of PDFs rendered at the same scale, as
JSON for read.py and as a table.

  bands.py <wordx out> <out.json> [--pdf name=<pdf> ...] [--pages 1,2]
          [--gap 4.5]

Each line: its top and bottom (pt from the page's top edge) and the
segments of inked columns (pt from the page's left edge), runs joined
across gaps up to --gap pt, edges at half the run's peak."""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import sheet  # noqa: E402


def read_pages(get_row_for, per_pt, paper, pages, gap):
    result = {}
    for page in pages:
        get_row = get_row_for(page)
        if get_row is None:
            continue
        bands, _ = sheet.lines_of(get_row, per_pt, paper)
        lines = []
        for y0, y1 in bands:
            found = sheet.segments(get_row, per_pt, paper, y0, y1, gap=gap)
            lines.append({
                "top": round(y0, 2), "bottom": round(y1, 2),
                "segments": [
                    [round(a, 2), round(b, 2), peak] for a, b, peak in found
                ],
            })
        result[page] = lines
    return result


def show(label, pages):
    for page, lines in pages.items():
        print(f"== {label} page {page}")
        for line in lines:
            parts = " ".join(
                f"[{a:.2f}-{b:.2f}]" for a, b, _ in line["segments"][:8]
            )
            more = len(line["segments"]) - 8
            tail = f" +{more}" if more > 0 else ""
            print(
                f"{line['top']:7.2f}-{line['bottom']:7.2f} "
                f"n{len(line['segments']):<3} {parts}{tail}"
            )


def main():
    args = sys.argv[1:]
    out, target = pathlib.Path(args[0]), pathlib.Path(args[1])
    options = dict(zip(args, args[1:]))
    pages = [int(p) for p in options.get("--pages", "1,2").split(",")]
    gap = float(options.get("--gap", 4.5))
    pdfs = [
        args[i + 1] for i, arg in enumerate(args) if arg == "--pdf"
    ]
    sheet_ = sheet.Sheet(out)
    per_pt = sheet_.per_pt
    found = {"word": {}, "placement": {
        "offsets": sheet_.offsets, "tops": sheet_.tops,
        "ledge": sheet_.ledge, "redge": sheet_.redge,
        "paper": sheet_.paper, "per_pt": per_pt,
    }}

    def word_row(page):
        if page not in sheet_.tops:
            return None
        return lambda y: sheet_.pixel_row(page, y)

    found["word"] = read_pages(word_row, per_pt, sheet_.paper, pages, gap)
    show("word", found["word"])
    scratch = target.parent / "render"
    for spec in pdfs:
        name, path = spec.split("=", 1)
        rendered = {}

        def pdf_row(page, path=path):
            try:
                image = sheet.Rendered(path, page, per_pt, scratch)
            except Exception:
                return None
            rendered[page] = image
            return image.pixel_row

        found[name] = read_pages(pdf_row, per_pt, 255, pages, gap)
        show(name, found[name])
    target.write_text(json.dumps(found, indent=1))


if __name__ == "__main__":
    main()
