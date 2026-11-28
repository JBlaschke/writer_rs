"""The Word model's tables (T114): T103's Word readings and DOCX built here.

Run from the repository root:
    python3 -B -I -m unittest discover -s scripts/xfmt -p 'test_*.py'
"""
import json
from pathlib import Path
import sys
import tempfile
import unittest
import zipfile

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import metrics  # noqa: E402
import word  # noqa: E402

RECORD = HERE.parents[1] / "docs" / "dev" / "word-record"
NS = (
    'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" '
    'xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"'
)
# A font of 1.2 em single line and 1 em ascent: at 10 pt a line box is
# 10 pt above its baseline and 2 pt below it.
FONT = {"probe": (1.2, 1.0)}
ABOVE = 10.0
BELOW = 2.0
# Normal: 10 pt after. Compact: 2 pt before and after. Table: rules of
# 1 pt above and below, 0.5 pt under the header row, whose cells sit at
# the bottom (as writer's styles.xml).
STYLES = f"""<w:styles {NS}>
<w:docDefaults>
<w:rPrDefault><w:rPr>
<w:rFonts w:ascii="Probe" w:hAnsi="Probe"/><w:sz w:val="20"/>
</w:rPr></w:rPrDefault>
<w:pPrDefault><w:pPr>
<w:spacing w:before="0" w:after="200" w:line="240" w:lineRule="auto"/>
</w:pPr></w:pPrDefault>
</w:docDefaults>
<w:style w:type="paragraph" w:default="1" w:styleId="Normal"/>
<w:style w:type="paragraph" w:styleId="Compact">
<w:pPr><w:spacing w:before="40" w:after="40"/></w:pPr>
</w:style>
<w:style w:type="table" w:default="1" w:styleId="TableNormal">
<w:tblPr><w:tblCellMar>
<w:top w:w="0" w:type="dxa"/><w:bottom w:w="0" w:type="dxa"/>
</w:tblCellMar></w:tblPr>
</w:style>
<w:style w:type="table" w:styleId="Table">
<w:basedOn w:val="TableNormal"/>
<w:tblPr><w:tblBorders>
<w:top w:val="single" w:sz="8" w:space="0"/>
<w:bottom w:val="single" w:sz="8" w:space="0"/>
</w:tblBorders></w:tblPr>
<w:tblStylePr w:type="firstRow"><w:tcPr>
<w:tcBorders><w:bottom w:val="single" w:sz="4" w:space="0"/></w:tcBorders>
<w:vAlign w:val="bottom"/>
</w:tcPr></w:tblStylePr>
</w:style>
</w:styles>"""
LOOK = '<w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0"/>'


def run(*texts):
    """Runs of `texts`, a line break between two of them."""
    return "<w:r><w:br/></w:r>".join(
        f"<w:r><w:t>{text}</w:t></w:r>" for text in texts
    )


def p(*texts, style=None, ppr=""):
    """A paragraph of `texts`, one line each."""
    own = f'<w:pStyle w:val="{style}"/>' if style else ""
    return f"<w:p><w:pPr>{own}{ppr}</w:pPr>{run(*texts)}</w:p>"


def tc(*paragraphs, tcpr=""):
    """A cell of `paragraphs`, each a text or a paragraph's XML; an empty
    cell where none is given."""
    body = "".join(
        item if item.startswith("<") else p(item, style="Compact")
        for item in paragraphs or (p(style="Compact"),)
    )
    return f"<w:tc><w:tcPr>{tcpr}</w:tcPr>{body}</w:tc>"


def tr(*cells, trpr=""):
    """A row of `cells`, each a text or a cell's XML."""
    body = "".join(
        cell if cell.startswith("<") else tc(cell) for cell in cells
    )
    return f"<w:tr><w:trPr>{trpr}</w:trPr>{body}</w:tr>"


def tbl(*rows, look=LOOK):
    """A table of style Table of `rows`, each a list of texts or a row's
    XML."""
    body = "".join(
        row if isinstance(row, str) else tr(*row) for row in rows
    )
    return (
        f'<w:tbl><w:tblPr><w:tblStyle w:val="Table"/>{look}</w:tblPr>'
        f"{body}</w:tbl>"
    )


# A separator between two tables: 9.5 pt before and an exact 0.7 pt line.
SEPARATOR = p(
    ppr='<w:spacing w:before="190" w:after="0" w:line="14" '
    'w:lineRule="exact"/>'
)


class Built(unittest.TestCase):
    """The model on DOCX built from a body's XML, with the styles above."""

    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)

    def lines(self, *blocks, height=16838):
        """The model's lines with text for a body of `blocks`, on pages
        `height` twips high with margins of 72 pt."""
        path = Path(self.folder.name) / "probe.docx"
        sect = (
            f'<w:sectPr><w:pgSz w:w="11906" w:h="{height}"/>'
            '<w:pgMar w:top="1440" w:bottom="1440" w:left="1440" '
            'w:right="1440"/></w:sectPr>'
        )
        document = (
            f'<w:document {NS}><w:body>{"".join(blocks)}{sect}'
            "</w:body></w:document>"
        )
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("word/document.xml", document)
            archive.writestr("word/styles.xml", STYLES)
        _, lines = word.model(path, FONT)
        return [line for line in lines if line["text"]]

    def gaps(self, lines):
        """{(upper text, lower text): baseline gap} for neighbouring lines
        of one segment and page."""
        found = {}
        for upper, lower in zip(lines, lines[1:]):
            same = (
                upper["segment"] == lower["segment"]
                and upper["page"] == lower["page"]
            )
            if same:
                found[upper["text"], lower["text"]] = lower["y"] - upper["y"]
        return found

    def assertGaps(self, lines, expected):
        """`lines` are the lines that `expected`, a list of ((upper text,
        lower text), gap), names in order, at those gaps."""
        found = self.gaps(lines)
        self.assertEqual(
            [line["text"] for line in lines], self.texts(expected)
        )
        for pair, gap in expected:
            self.assertAlmostEqual(found[pair], gap, places=6, msg=pair)

    @staticmethod
    def texts(expected):
        """The texts that the pairs of `expected` name, in order."""
        texts = [expected[0][0][0]]
        for (upper, lower), _ in expected:
            if upper != texts[-1]:
                texts.append(upper)
            texts.append(lower)
        return texts


class Rows(Built):
    def test_header_rows_and_rules(self):
        """Nothing collapses at the table's edges, each rule adds its whole
        width, each cell its spaces before and after (T1 to T4)."""
        lines = self.lines(
            p("P1"),
            tbl(["H1", "H2"], ["R1", "R2"], ["S1", "S2"]),
            p("P2"),
        )
        self.assertGaps(lines, [
            (("P1", "H1 H2"), BELOW + 10 + 1 + 2 + ABOVE),
            (("H1 H2", "R1 R2"), BELOW + 2 + 0.5 + 2 + ABOVE),
            (("R1 R2", "S1 S2"), BELOW + 2 + 2 + ABOVE),
            (("S1 S2", "P2"), BELOW + 2 + 1 + ABOVE),
        ])
        self.assertEqual(lines[1]["style"], "Compact")

    def test_header_only(self):
        """A table of one row: the header's rule replaces the bottom
        rule."""
        lines = self.lines(p("P1"), tbl(["H1", "H2"]), p("P2"))
        self.assertGaps(lines, [
            (("P1", "H1 H2"), BELOW + 10 + 1 + 2 + ABOVE),
            (("H1 H2", "P2"), BELOW + 2 + 0.5 + ABOVE),
        ])

    def test_header_off(self):
        """`w:tblLook` without the first row: no header rule."""
        look = '<w:tblLook w:val="04A0" w:firstRow="0"/>'
        lines = self.lines(tbl(["H1"], ["R1"], look=look))
        self.assertGaps(lines, [(("H1", "R1"), BELOW + 2 + 2 + ABOVE)])

    def test_cell_borders(self):
        """A cell's own border replaces the table's, and the widest given
        at an edge counts."""
        thick = (
            '<w:tcBorders><w:top w:val="single" w:sz="24"/></w:tcBorders>'
        )
        lines = self.lines(
            p("P1"),
            tbl(["H1", "H2"], tr("R1", tc("R2", tcpr=thick))),
        )
        self.assertGaps(lines, [
            (("P1", "H1 H2"), BELOW + 10 + 1 + 2 + ABOVE),
            (("H1 H2", "R1 R2"), BELOW + 2 + 3 + 2 + ABOVE),
        ])

    def test_two_tables(self):
        """Between two tables: the separator's space before and its exact
        line, and both rules (T6)."""
        lines = self.lines(
            tbl(["H1"], ["R1"]), SEPARATOR, tbl(["K1"], ["S1"])
        )
        self.assertGaps(lines, [
            (("H1", "R1"), BELOW + 2 + 0.5 + 2 + ABOVE),
            (("R1", "K1"), BELOW + 2 + 1 + 9.5 + 0.7 + 1 + 2 + ABOVE),
            (("K1", "S1"), BELOW + 2 + 0.5 + 2 + ABOVE),
        ])

    def test_table_opening_the_body(self):
        """A separator before a table that opens the document holds its
        space before on page 1, and the first row is still the page's
        first line, which the harness compares from the page top (C38)."""
        lines = self.lines(SEPARATOR, tbl(["H1"], ["R1"]))
        self.assertEqual([line["text"] for line in lines], ["H1", "R1"])
        self.assertEqual([line["first"] for line in lines], [True, False])
        self.assertAlmostEqual(
            lines[0]["y"], 72 + 9.5 + 0.7 + 1 + 2 + ABOVE, places=6
        )


class Cells(Built):
    def test_two_line_cell(self):
        """A cell's second line is a line of its own; the row is as high as
        that cell."""
        lines = self.lines(tbl(
            ["H1", "H2"], tr("R1", tc(p("R2", "R3", style="Compact"))),
            ["S1", "S2"]
        ))
        self.assertGaps(lines, [
            (("H1 H2", "R1 R2"), BELOW + 2 + 0.5 + 2 + ABOVE),
            (("R1 R2", "R3"), BELOW + ABOVE),
            (("R3", "S1 S2"), BELOW + 2 + 2 + ABOVE),
        ])

    def test_empty_cells(self):
        """An empty cell is its paragraph mark's line: the row's line is the
        next cell's text, and a row of empty cells only takes its
        height."""
        lines = self.lines(tbl(
            ["H1", "H2"], tr(tc(), "R2"), tr(tc(), tc()), ["S1", "S2"]
        ))
        row = 2 + BELOW + ABOVE + 2
        self.assertGaps(lines, [
            (("H1 H2", "R2"), BELOW + 2 + 0.5 + 2 + ABOVE),
            (("R2", "S1 S2"), BELOW + 2 + row + 2 + ABOVE),
        ])

    def test_vertical_alignment(self):
        """`w:vAlign` moves a lower cell's lines down: at the bottom its
        line joins the other cell's second; centred it overlaps neither by
        half and is a line of its own."""
        two = tc(p("A1", style="Compact"), p("A2", style="Compact"))
        for align, expected in (
            ("bottom", [(("A1", "A2 B1"), BELOW + 2 + ABOVE)]),
            ("center", [
                (("A1", "B1"), 7.0),
                (("B1", "A2"), BELOW + 2 + ABOVE - 7.0),
            ]),
        ):
            with self.subTest(align=align):
                cell = tc("B1", tcpr=f'<w:vAlign w:val="{align}"/>')
                lines = self.lines(tbl(["H1", "H2"], tr(two, cell)))
                self.assertGaps(lines, [
                    (("H1 H2", "A1"), BELOW + 2 + 0.5 + 2 + ABOVE),
                ] + expected)

    def test_header_cells_at_the_bottom(self):
        """The header row's cells sit at its bottom (the style's
        `firstRow`): a one-line cell beside a two-line one shares the
        second line."""
        lines = self.lines(
            p("P1"), tbl(tr("H1", tc(p("H2", "H3", style="Compact"))))
        )
        self.assertGaps(lines, [
            (("P1", "H2"), BELOW + 10 + 1 + 2 + ABOVE),
            (("H2", "H1 H3"), BELOW + ABOVE),
        ])


class Opaque(Built):
    def test_unmodelled_tables(self):
        """An equation in a cell, a nested table or a row of set height:
        the lines after the table start a new segment."""
        equation = (
            '<w:p><m:oMath><m:r><m:t>x</m:t></m:r></m:oMath></w:p>'
        )
        for name, table in (
            ("equation", tbl(["H1"], tr(tc(equation)))),
            ("nested", tbl(["H1"], tr(tc(tbl(["N1"]), "<w:p/>")))),
            ("height", tbl(["H1"], tr(
                "R1", trpr='<w:trHeight w:val="600"/>'
            ))),
        ):
            with self.subTest(table=name):
                lines = self.lines(p("P1"), table, p("P2"))
                self.assertEqual(lines[0]["text"], "P1")
                self.assertEqual(lines[-1]["text"], "P2")
                self.assertNotEqual(
                    lines[0]["segment"], lines[-1]["segment"]
                )
                self.assertFalse(lines[-1]["anchored"])

    def test_row_on_a_new_page(self):
        """A row that would cross the bottom margin moves whole to the next
        page, without the rule above it."""
        # P1 at 72 + 10; the third row's lowest line box would end at
        # 141.5 pt, below the bottom margin at 212 - 72 = 140 pt.
        lines = self.lines(
            p("P1"), tbl(["H1"], ["R1"], ["S1"]), p("P2"), height=4240
        )
        pages = [(line["text"], line["page"]) for line in lines]
        self.assertEqual(
            pages, [("P1", 1), ("H1", 1), ("R1", 1), ("S1", 2), ("P2", 2)]
        )
        self.assertAlmostEqual(lines[3]["y"], 72 + 2 + ABOVE, places=6)
        self.assertTrue(lines[3]["first"])
        self.assertAlmostEqual(
            lines[4]["y"] - lines[3]["y"], BELOW + 2 + 1 + ABOVE, places=6
        )


class Look(unittest.TestCase):
    def test_bits_and_attributes(self):
        """`w:tblLook`'s attributes win over the bits of its `w:val`."""
        for xml, expected in (
            ('<w:tblLook w:val="04A0"/>', (True, False)),
            ('<w:tblLook w:val="0060"/>', (True, True)),
            ('<w:tblLook w:val="04A0" w:firstRow="0"/>', (False, False)),
            ('<w:tblLook w:firstRow="1" w:lastRow="1"/>', (True, True)),
            ("", (False, False)),
        ):
            with self.subTest(xml=xml):
                properties = word.ET.fromstring(
                    f"<w:tblPr {NS}>{xml}</w:tblPr>"
                )
                flags = word.look(properties)
                self.assertEqual(
                    (flags["firstRow"], flags["lastRow"]), expected
                )


class Record(unittest.TestCase):
    """T103's table readings (docs/dev/word-record): the model gives the
    predicted gaps, and those are within 0.3 pt of Word's (C)."""

    # Reading: document, upper line, lower line, predicted gap.
    ROWS = {
        "T1": ("w11-tables", "HA1", "HB1", 27.88),
        "T2": ("w11-tables", "HB1", "HC1", 18.98),
        "T3": ("w11-tables", "HC1", "HD1", 18.48),
        "T4": ("w11-tables", "HD1", "HE1", 17.68),
        "T5": ("w11-tables", "HG1", "HH1", 45.56),
        "T6": ("w11-tables", "HN1", "HP1", 30.68),
        "T7": ("w11-tables", "HR1", "HS1", 29.88),
        "T8": ("w11-tables", "HS1", "HT1", 19.98),
        "T9": ("w11-tables", "HU1", "HV1", 19.68),
        "T10": ("w11-tables", "HX1", "HY1", 27.88),
        "C6": ("w13-captions", "HT1", "HC1", 17.68),
        "D26": ("w15-defaults-blocks", "HU1", "HV1", 23.57),
        "D27": ("w15-defaults-blocks", "HV1", "HW1", 18.87),
        "D28": ("w15-defaults-blocks", "HW1", "HY1", 18.37),
        "D29": ("w15-defaults-blocks", "HY1", "HZ1", 23.57),
    }

    def test_readings(self):
        readings = json.loads((RECORD / "readings.json").read_text())
        baselines = {}
        for key, (name, upper, lower, predicted) in self.ROWS.items():
            if name not in baselines:
                path = RECORD / f"{name}.docx"
                known = {
                    family: metrics.KNOWN[family]
                    for family in word.families(path)
                    if family in metrics.KNOWN
                }
                _, lines = word.model(path, known)
                baselines[name] = {
                    line["text"].split()[0]: line
                    for line in lines if line["text"]
                }
            with self.subTest(reading=key):
                top = baselines[name][upper]
                bottom = baselines[name][lower]
                self.assertEqual(top["segment"], bottom["segment"])
                gap = bottom["y"] - top["y"]
                self.assertAlmostEqual(gap, predicted, delta=0.01)
                word_c = float(readings[key].split(";")[0].split()[1])
                self.assertLess(abs(gap - word_c), 0.3)


if __name__ == "__main__":
    unittest.main()
