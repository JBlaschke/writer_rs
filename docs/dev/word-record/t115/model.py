"""The predictions T115's Word reading compares with: Word's model
(scripts/xfmt/word.py through run.py's `word_lines`), the PDF's lines and
rules and HTML's screen lines, for one document built by run.py.

  model.py <xfmt out>/<stem> [<stem dir>]
      Prints the model's lines (page, baseline, x, style, note) and rules
      beside the PDF's baselines, to plan the captures."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "xfmt"))
import baselines  # noqa: E402
import run  # noqa: E402
import strokes  # noqa: E402


class Built:
    """One document's outputs in run.py's folder `out` (<xfmt>/<stem>)."""

    def __init__(self, out, source_dir=None):
        self.out = pathlib.Path(out)
        stem = self.out.name
        self.stem = stem
        self.paths = {
            kind: self.out / f"{stem}.{kind}"
            for kind in ("html", "pdf", "docx")
        }
        self.paths["design"] = self.out / f"{stem}_assets" / \
            "writer-design.json"
        self.paths["screen"] = self.out / "screen.json"
        self.paths["print"] = self.out / "print.pdf"
        doc = {"dir": pathlib.Path(source_dir or ROOT / "tests" / "xfmt")}
        self.pdf = run.pdf_lines(self.paths["pdf"])
        self.screen = run.screen_lines(self.paths["screen"])
        self.print = run.pdf_lines(self.paths["print"])
        self.word, self.word_rules = run.word_lines(
            doc, self.paths, self.pdf
        )
        self.pdf_rules = strokes.horizontal(self.paths["pdf"])
        self.spans = baselines.spans(self.paths["pdf"])

    def pdf_line(self, key, page=None):
        for line in self.pdf:
            if line["key"] == key and page in (None, line["page"]):
                return line
        return None

    def screen_line(self, key):
        for line in self.screen:
            if line["key"] == key:
                return line
        return None


def main():
    built = Built(*sys.argv[1:3])
    for line in built.word:
        pdf = built.pdf_line(line["key"])
        got = f"{pdf['page']} {pdf['y']:7.2f}" if pdf else ""
        print(
            f"p{line['page']} y {line['y']:7.2f} x {line.get('x', 0):6.2f}"
            f" {line.get('style', ''):<18} n {str(line.get('note')):<5}"
            f" {line['text'][:30]:<30} pdf {got}"
        )
    for rule in built.word_rules:
        print("rule", rule)
    for rule in built.pdf_rules:
        print("pdf rule", rule)


if __name__ == "__main__":
    main()
