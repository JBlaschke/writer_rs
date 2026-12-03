"""The Word model's tables (T114), footnotes (T115), headers and footers
(T116), keep rules (T117) and kerning (T118): T103's Word readings and
DOCX built here.

Run from the repository root:
    python3 -B -I -m unittest discover -s scripts/xfmt -p 'test_*.py'
"""
import json
from pathlib import Path
import re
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
    'xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" '
    'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/'
    'relationships" '
    'xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/'
    'wordprocessingDrawing"'
)
RELS = "http://schemas.openxmlformats.org/package/2006/relationships"
PART = (
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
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
<w:style w:type="paragraph" w:styleId="Note">
<w:pPr><w:spacing w:before="60" w:after="100"/></w:pPr>
</w:style>
<w:style w:type="paragraph" w:styleId="Entry">
<w:pPr><w:spacing w:before="0" w:after="0"/></w:pPr>
<w:rPr><w:sz w:val="20"/></w:rPr>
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


# The separator footnote: 5 pt before, an exact 1 pt line and below it a
# border 1 pt wide, 2 pt below the line box, 72 pt short of the text
# width.
RULE = (
    '<w:footnote w:type="separator" w:id="-1"><w:p><w:pPr>'
    '<w:pBdr><w:bottom w:val="single" w:sz="8" w:space="2" '
    'w:color="C8C9C3"/></w:pBdr>'
    '<w:spacing w:before="100" w:after="0" w:line="20" '
    'w:lineRule="exact"/>'
    '<w:ind w:right="1440"/></w:pPr></w:p></w:footnote>'
)
# Its line box ends 6 pt below the area's top, the rule's centre 2.5 pt
# lower, the border 0.5 pt lower still.
RULE_HEIGHT = 9.0


# A note's number and a space after it.
MARK = (
    '<w:r><w:footnoteRef/></w:r>'
    '<w:r><w:t xml:space="preserve"> </w:t></w:r>'
)
# The separator on a page that goes on with a note from the page before:
# no space before, an exact 1 pt line and below it a black border 1 pt
# wide, 2 pt below the line box, the text width long: 4 pt high.
CONTINUED = (
    '<w:footnote w:type="continuationSeparator" w:id="0"><w:p><w:pPr>'
    '<w:pBdr><w:bottom w:val="single" w:sz="8" w:space="2" '
    'w:color="000000"/></w:pBdr>'
    '<w:spacing w:before="0" w:after="0" w:line="20" '
    'w:lineRule="exact"/></w:pPr></w:p></w:footnote>'
)


def note(number, *paragraphs, ppr="", style="Note", mark=MARK):
    """Footnote `number` of `paragraphs`, each a list of texts (one line
    each) of style `style` and properties `ppr`; the first starts with
    the note's number, `mark`."""
    body = ""
    for index, texts in enumerate(paragraphs):
        own = f'<w:pStyle w:val="{style}"/>{ppr}'
        body += (
            f"<w:p><w:pPr>{own}</w:pPr>{mark if index == 0 else ''}"
            f"{run(*texts)}</w:p>"
        )
    return f'<w:footnote w:id="{number}">{body}</w:footnote>'


def ref(number):
    """The run of a reference to footnote `number`."""
    return f'<w:r><w:footnoteReference w:id="{number}"/></w:r>'


class Built(unittest.TestCase):
    """The model on DOCX built from a body's XML, with the styles above."""

    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)

    def lines(self, *blocks, height=16838, **parts):
        """The model's lines with text for a body of `blocks`, on pages
        `height` twips high with margins of 72 pt."""
        return self.model(*blocks, height=height, **parts)[1]

    def model(
                self, *blocks, height=16838, notes=None, styles=STYLES,
                measure=None, margin=1440, parts=None, header=720,
                footer=720, title=False, even=False, keep=False, wrap=None
            ):
        """The page geometry and the lines with text of `lines`; `notes`
        is the body of word/footnotes.xml, `margin` the margins in
        twips. `parts` maps "header" and "footer" to their parts, each a
        type ("default", "first", "even") and its paragraphs' XML;
        `header` and `footer` are `w:header` and `w:footer` in twips,
        `title` sets `w:titlePg`, `even` settings.xml's
        `w:evenAndOddHeaders`. `keep` lays out by `word.model_keep`,
        `wrap` is the model's."""
        path = Path(self.folder.name) / "probe.docx"
        refs = ""
        files = {}
        rels = ""
        for kind, variants in (parts or {}).items():
            tag = "hdr" if kind == "header" else "ftr"
            for variant, body in variants.items():
                rid = f"{kind}-{variant}"
                refs += (
                    f'<w:{kind}Reference w:type="{variant}" r:id="{rid}"/>'
                )
                files[f"word/{rid}.xml"] = f"<w:{tag} {NS}>{body}</w:{tag}>"
                rels += (
                    f'<Relationship Id="{rid}" Type="{PART}{kind}" '
                    f'Target="{rid}.xml"/>'
                )
        sect = (
            f'<w:sectPr>{refs}<w:pgSz w:w="11906" w:h="{height}"/>'
            f'<w:pgMar w:top="{margin}" w:bottom="{margin}" '
            f'w:left="{margin}" w:right="{margin}" w:header="{header}" '
            f'w:footer="{footer}"/>{"<w:titlePg/>" if title else ""}'
            "</w:sectPr>"
        )
        document = (
            f'<w:document {NS}><w:body>{"".join(blocks)}{sect}'
            "</w:body></w:document>"
        )
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("word/document.xml", document)
            archive.writestr("word/styles.xml", styles)
            if notes is not None:
                archive.writestr(
                    "word/footnotes.xml",
                    f"<w:footnotes {NS}>{notes}</w:footnotes>"
                )
            for name, xml in files.items():
                archive.writestr(name, xml)
            if rels:
                archive.writestr(
                    "word/_rels/document.xml.rels",
                    f'<Relationships xmlns="{RELS}">{rels}</Relationships>'
                )
            if even:
                archive.writestr(
                    "word/settings.xml",
                    f"<w:settings {NS}><w:evenAndOddHeaders/></w:settings>"
                )
        known = {**FONT, **metrics.KNOWN}
        if keep:
            page, lines, _ = word.model_keep(path, known, wrap, measure)
        else:
            page, lines = word.model(path, known, wrap, measure)
        return page, [line for line in lines if line["text"]]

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


class Notes(Built):
    """Footnotes at the page's foot (T115)."""

    def test_stack_from_the_bottom_margin(self):
        page, lines = self.model(
            f"<w:p>{run('TA1')}{ref(1)}{ref(2)}</w:p>",
            notes=RULE + note(1, ["NA1"]) + note(2, ["NB1", "NB2"])
        )
        self.assertEqual(
            [line["text"] for line in lines],
            ["TA112", "1 NA1", "2 NB1", "NB2"]
        )
        self.assertEqual(
            [line["note"] for line in lines], [None, "1", "2", "2"]
        )
        self.assertEqual(lines[1]["segment"], lines[0]["segment"])
        # The last note's space after (5 pt) stays above the bottom
        # margin (769.9): T103's N3.
        bottom = page["height"] - 72
        self.assertAlmostEqual(lines[3]["y"], bottom - 5 - BELOW)
        # Separator 9, note before 3, note 1's line 12, the larger of 5
        # after and 3 before, two lines of 12, 5 after.
        top = bottom - (RULE_HEIGHT + 3 + 12 + 5 + 24 + 5)
        self.assertAlmostEqual(lines[1]["y"], top + RULE_HEIGHT + 3 + ABOVE)
        self.assertGaps(lines[1:], [
            (("1 NA1", "2 NB1"), BELOW + 5 + ABOVE),
            (("2 NB1", "NB2"), BELOW + ABOVE),
        ])

    def test_larger_space_between_notes(self):
        # Note 2's own 8 pt before beats note 1's 5 pt after.
        before = '<w:spacing w:before="160"/>'
        lines = self.lines(
            f"<w:p>{run('TA1')}{ref(1)}{ref(2)}</w:p>",
            notes=RULE + note(1, ["NA1"]) + note(2, ["NB1"], ppr=before)
        )
        self.assertGaps(lines[1:], [(("1 NA1", "2 NB1"), BELOW + 8 + ABOVE)])

    def test_separator_rule(self):
        page, lines = self.model(
            f"<w:p>{run('TA1')}{ref(1)}</w:p>",
            notes=RULE + note(1, ["NA1"])
        )
        top = page["height"] - 72 - (RULE_HEIGHT + 3 + 12 + 5)
        [rule] = page["rules"]
        self.assertEqual(rule["page"], 1)
        self.assertAlmostEqual(rule["y"], top + 5 + 1 + 2 + 0.5)
        self.assertAlmostEqual(rule["length"], page["text_width"] - 72)
        self.assertAlmostEqual(rule["width"], 1.0)
        self.assertEqual(rule["color"], "C8C9C3")
        self.assertAlmostEqual(
            lines[1]["y"] - rule["y"], 0.5 + 3 + ABOVE
        )

    def test_body_ends_above_the_notes(self):
        # Ten lines of 12 pt from 72 pt: on a page whose text area ends
        # at 193 pt all fit, but the notes area (29 pt) of a note
        # referenced in the ninth sends it to the next page with its
        # note.
        texts = [f"L{index}" for index in range(1, 11)]

        def body(at):
            runs = "<w:r><w:br/></w:r>".join(
                f"<w:r><w:t>{text}</w:t></w:r>"
                + (ref(1) if index == at else "")
                for index, text in enumerate(texts, 1)
            )
            return f'<w:p><w:pPr><w:pStyle w:val="Entry"/></w:pPr>{runs}</w:p>'

        notes = RULE + note(1, ["NA1"])
        lines = self.lines(body(None), height=5300, notes=notes)
        self.assertEqual({line["page"] for line in lines}, {1})
        lines = self.lines(body(9), height=5300, notes=notes)
        pages = {line["text"]: line["page"] for line in lines}
        self.assertEqual(pages["L8"], 1)
        self.assertEqual(pages["L91"], 2)
        self.assertEqual(pages["L10"], 2)
        self.assertEqual(pages["1 NA1"], 2)
        found = {line["text"]: line["y"] for line in lines}
        self.assertAlmostEqual(found["L91"], 72 + ABOVE)
        self.assertAlmostEqual(
            found["1 NA1"], 193 - 29 + RULE_HEIGHT + 3 + ABOVE
        )

    def test_numbers_in_reference_order(self):
        lines = self.lines(
            f"<w:p>{run('TA1')}{ref(7)}</w:p>",
            f"<w:p>{run('TB1')}{ref(3)}</w:p>",
            notes=RULE + note(3, ["NC1"]) + note(7, ["NG1"])
        )
        self.assertEqual(
            [line["text"] for line in lines],
            ["TA11", "TB12", "1 NG1", "2 NC1"]
        )

    def test_c49_design(self):
        # C49's Word separator and Footnote Text with Libertinus Serif on
        # A4 at 1417 twips' margins: the numbers T115's design was
        # measured against (C57).
        styles = STYLES.replace("Probe", "Libertinus Serif").replace(
            "</w:styles>",
            '<w:style w:type="paragraph" w:styleId="FootnoteText">'
            '<w:pPr><w:spacing w:before="110" w:after="0" w:line="337" '
            'w:lineRule="auto"/></w:pPr>'
            '<w:rPr><w:sz w:val="20"/></w:rPr></w:style></w:styles>'
        )
        separator = (
            '<w:footnote w:type="separator" w:id="-1"><w:p><w:pPr>'
            '<w:pBdr><w:bottom w:val="single" w:sz="4" w:space="0" '
            'w:color="C8C9C3"/></w:pBdr>'
            '<w:spacing w:before="196" w:after="0" w:line="14" '
            'w:lineRule="exact"/><w:ind w:right="6078"/>'
            '<w:rPr><w:sz w:val="2"/></w:rPr></w:pPr></w:p></w:footnote>'
        )
        notes = separator + "".join(
            note(number, [f"H{letter}{line}" for line in (1, 2, 3)],
                 style="FootnoteText")
            for number, letter in ((1, "N"), (2, "P"))
        )
        page, lines = self.model(
            f"<w:p>{run('HA1')}{ref(1)}</w:p>",
            f"<w:p>{run('HB1')}{ref(2)}</w:p>",
            notes=notes, styles=styles, margin=1417
        )
        found = [line for line in lines if line["note"]]
        self.assertEqual(found[0]["text"], "1 HN1")
        self.assertEqual(found[3]["text"], "2 HP1")
        gaps = [
            lower["y"] - upper["y"] for upper, lower in zip(found, found[1:])
        ]
        for index in (0, 1, 3, 4):
            self.assertAlmostEqual(gaps[index], 16.0075, places=3)
        self.assertAlmostEqual(gaps[2], 21.5075, places=3)
        self.assertAlmostEqual(found[0]["y"], 678.445, places=3)
        self.assertAlmostEqual(found[-1]["y"], 763.9825, places=3)
        [rule] = page["rules"]
        self.assertAlmostEqual(rule["y"], 663.755, places=3)
        self.assertAlmostEqual(rule["length"], 149.7, places=3)
        self.assertAlmostEqual(rule["width"], 0.5)
        # The rule's centre, half its width, the first note's 5.5 pt and
        # the line's 8.94 pt above its baseline (Word read 14.80).
        self.assertAlmostEqual(found[0]["y"] - rule["y"], 14.69, places=3)

    def test_separator_space_after_adds(self):
        # The separator's 4 pt after and note 1's 3 pt before add (T115's
        # follow-up Word reading: 20.40 pt from the rule's centre to the
        # first note's baseline with 5.5 pt and 5.5 pt, 14.80 with none
        # after); between two notes the larger space holds.
        after = RULE.replace('w:after="0"', 'w:after="80"')
        page, lines = self.model(
            f"<w:p>{run('TA1')}{ref(1)}{ref(2)}</w:p>",
            notes=after + note(1, ["NA1"]) + note(2, ["NB1"])
        )
        [rule] = page["rules"]
        self.assertAlmostEqual(
            lines[1]["y"] - rule["y"], 0.5 + 4 + 3 + ABOVE
        )
        self.assertGaps(lines[1:], [(("1 NA1", "2 NB1"), BELOW + 5 + ABOVE)])
        bottom = page["height"] - 72
        self.assertAlmostEqual(lines[2]["y"], bottom - 5 - BELOW)

    def test_raised_number_and_text_x(self):
        # A number raised 4 pt with no space after it: its line's box
        # reaches 14 pt above the baseline, and the text starts after the
        # number's own advance (6 pt a character here).
        raised = (
            '<w:r><w:rPr><w:position w:val="8"/></w:rPr>'
            "<w:footnoteRef/></w:r>"
        )
        page, lines = self.model(
            f"<w:p>{run('TA1')}{ref(1)}</w:p>",
            notes=RULE + note(1, ["NA1", "NA2"], mark=raised),
            measure=lambda pieces: sum(6.0 * len(t) for t, _ in pieces)
        )
        self.assertEqual(
            [line["text"] for line in lines], ["TA11", "1NA1", "NA2"]
        )
        bottom = page["height"] - 72
        top = bottom - (RULE_HEIGHT + 3 + 14 + BELOW + 12 + 5)
        self.assertAlmostEqual(lines[1]["y"], top + RULE_HEIGHT + 3 + 14)
        self.assertAlmostEqual(lines[2]["y"], bottom - 5 - BELOW)
        self.assertEqual([line["lift"] for line in lines], [0.0, 4.0, 0.0])
        self.assertAlmostEqual(lines[1]["text_x"], 6.0)
        self.assertIsNone(lines[2]["text_x"])
        # Without a measure no text x.
        lines = self.lines(
            f"<w:p>{run('TA1')}{ref(1)}</w:p>",
            notes=RULE + note(1, ["NA1"], mark=raised)
        )
        self.assertIsNone(lines[1]["text_x"])

    def test_gap_after_the_number(self):
        # writer's gap (T115's follow-up Word reading): a hair space after
        # the number adds its advance (6 pt a character here) and its
        # spacing, 5 twips; Word applies none to the number's own run. A
        # zero-width space is no white space and gives no gap.
        def mark(char, spacing=5):
            return (
                '<w:r><w:rPr><w:spacing w:val="40"/></w:rPr>'
                "<w:footnoteRef/></w:r>"
                f'<w:r><w:rPr><w:spacing w:val="{spacing}"/></w:rPr>'
                f'<w:t xml:space="preserve">{char}</w:t></w:r>'
            )

        def measure(pieces):
            return sum(6.0 * len(text) for text, _ in pieces)

        for char, spacing, text_x in (
            ("\u200a", 5, 12.25), ("\u200a", -20, 11.0),
            ("\u200b", 5, 6.0),
        ):
            lines = self.lines(
                f"<w:p>{run('TA1')}{ref(1)}</w:p>",
                notes=RULE + note(1, ["NA1"], mark=mark(char, spacing)),
                measure=measure
            )
            self.assertEqual(
                re.sub(r"[\s\u200b]+", "", lines[1]["text"]), "1NA1",
                repr(char)
            )
            self.assertAlmostEqual(lines[1]["text_x"], text_x, msg=repr(char))

    def test_split_note(self):
        # The text area ends at 150 pt. L2's box ends at 96 pt: below the
        # whole note (89 pt high) but above its first three lines (48 pt,
        # cut with no space after), so the page takes those and no more
        # body lines. The rest opens the next page's notes area under the
        # separator, with no space before: Word draws the separator there,
        # not the continuation separator (T115's follow-up Word reading).
        body = (
            '<w:p><w:pPr><w:pStyle w:val="Entry"/></w:pPr>'
            f"{run('L1', 'L2')}{ref(1)}<w:r><w:br/></w:r>"
            f"{run('L3', 'L4')}</w:p>"
        )
        texts = [f"NA{index}" for index in range(1, 7)]
        page, lines = self.model(
            body, height=4440, notes=RULE + CONTINUED + note(1, texts)
        )
        found = {line["text"]: (line["page"], line["y"]) for line in lines}
        self.assertEqual(
            [line["text"] for line in lines],
            ["L1", "L21", "1 NA1", "NA2", "NA3", "L3", "L4"] + texts[3:]
        )
        self.assertEqual(found["L21"], (1, 96 - BELOW))
        self.assertEqual(found["1 NA1"], (1, 150 - 48 + 12 + ABOVE))
        self.assertEqual(found["NA3"], (1, 150 - BELOW))
        self.assertEqual(found["L3"], (2, 72 + ABOVE))
        top = 150 - (RULE_HEIGHT + 36 + 5)
        self.assertEqual(found["NA4"], (2, top + RULE_HEIGHT + ABOVE))
        self.assertEqual(found["NA6"], (2, 150 - 5 - BELOW))
        first, second = page["rules"]
        self.assertEqual((first["page"], first["color"]), (1, "C8C9C3"))
        self.assertAlmostEqual(first["y"], 150 - 48 + 5 + 1 + 2 + 0.5)
        self.assertEqual((second["page"], second["color"]), (2, "C8C9C3"))
        self.assertAlmostEqual(second["y"], top + 5 + 1 + 2 + 0.5)
        self.assertAlmostEqual(second["length"], page["text_width"] - 72)
        # Without a continuation separator the same.
        page, lines = self.model(
            body, height=4440, notes=RULE + note(1, texts)
        )
        found = {line["text"]: (line["page"], line["y"]) for line in lines}
        self.assertEqual(found["NA4"], (2, top + RULE_HEIGHT + ABOVE))


class Raised(Built):
    """A run raised by `w:position` grows its line's box above the
    baseline in Word to its raise plus its ascent (T115's Word record)."""

    @staticmethod
    def raised(text, half_points, size=20):
        return (
            f'<w:r><w:rPr><w:position w:val="{half_points}"/>'
            f'<w:sz w:val="{size}"/></w:rPr><w:t>{text}</w:t></w:r>'
        )

    def test_growth_on_the_line_alone(self):
        lines = self.lines(
            f"<w:p>{run('L1', 'L2')}{self.raised('R', 8)}"
            f"<w:r><w:br/></w:r>{run('L3')}</w:p>"
        )
        self.assertGaps(lines, [
            (("L1", "L2R"), BELOW + 4 + ABOVE),
            (("L2R", "L3"), BELOW + ABOVE),
        ])
        self.assertEqual([line["lift"] for line in lines], [0.0, 4.0, 0.0])

    def test_a_lowered_run_grows_the_line_below(self):
        # 10 pt type lowered 1.5 pt reaches 3.5 pt below the baseline,
        # 1.5 pt past the line's 2 pt (T118's Word record); above, the
        # line stays.
        lines = self.lines(
            f"<w:p>{run('L1', 'L2')}{self.raised('R', -3)}"
            f"<w:r><w:br/></w:r>{run('L3')}</w:p>"
        )
        self.assertGaps(lines, [
            (("L1", "L2R"), BELOW + ABOVE),
            (("L2R", "L3"), BELOW + 1.5 + ABOVE),
        ])
        self.assertEqual([line["lift"] for line in lines], [0.0] * 3)

    def test_d54_subscripts(self):
        # D54's 7 pt subscript lowered 1.5 pt in 11 pt Libertinus Serif
        # body text grows its line by 0.52 pt (Word read 0.54), H1's 13.5
        # pt one lowered 3 pt in 20.5 pt type by 1.28 (read 1.03).
        known = {"libertinus serif": (1.14, 0.894)}
        family = "Libertinus Serif"
        for size, script, lower, growth in [
            (11.0, 7.0, 1.5, 0.516), (20.5, 13.5, 3.0, 1.278)
        ]:
            with self.subTest(size=size):
                fonts = [(family, size), (family, script)]
                plain = word.box(word.Props(), fonts, known)
                grown = word.box(
                    word.Props(), fonts, known, [(family, script, -lower)]
                )
                self.assertEqual(grown[0], plain[0])
                self.assertAlmostEqual(grown[1] - plain[1], growth, 3)

    def test_within_the_line(self):
        # 4 pt type raised 4 pt reaches 8 pt, inside the 10 pt above.
        lines = self.lines(
            f"<w:p>{run('L1', 'L2')}{self.raised('R', 8, size=8)}</w:p>"
        )
        self.assertGaps(lines, [(("L1", "L2R"), BELOW + ABOVE)])
        self.assertEqual(lines[1]["lift"], 0.0)

    def test_c44_marks(self):
        # Libertinus Serif, 11 pt body on single lines and Footnote Text
        # of 10 pt on 337 twips: a mark of 8.5 pt raised 4 pt lifts the
        # body's line by 1.77 pt (Word read +1.74 to +1.94), the note's
        # number raised 3.5 pt its first line by 2.16 pt (+2.09 to
        # +2.29).
        styles = STYLES.replace(
            '<w:rFonts w:ascii="Probe" w:hAnsi="Probe"/><w:sz w:val="20"/>',
            '<w:rFonts w:ascii="Libertinus Serif" '
            'w:hAnsi="Libertinus Serif"/><w:sz w:val="22"/>'
        ).replace(
            "</w:styles>",
            '<w:style w:type="paragraph" w:styleId="FootnoteText">'
            '<w:pPr><w:spacing w:before="110" w:after="0" w:line="337" '
            'w:lineRule="auto"/></w:pPr>'
            '<w:rPr><w:sz w:val="20"/></w:rPr></w:style>'
            '<w:style w:type="character" w:styleId="FootnoteReference">'
            '<w:rPr><w:position w:val="8"/><w:sz w:val="17"/></w:rPr>'
            "</w:style></w:styles>"
        )
        mark = (
            '<w:r><w:rPr><w:rStyle w:val="FootnoteReference"/>'
            '<w:position w:val="7"/></w:rPr><w:footnoteRef/></w:r>'
        )
        reference = (
            '<w:r><w:rPr><w:rStyle w:val="FootnoteReference"/></w:rPr>'
            '<w:footnoteReference w:id="1"/></w:r>'
        )
        lines = self.lines(
            f"<w:p>{run('HA1')}{reference}</w:p>",
            notes=RULE + note(1, ["HN1"], style="FootnoteText", mark=mark),
            styles=styles
        )
        self.assertEqual([line["text"] for line in lines], ["HA11", "1HN1"])
        self.assertAlmostEqual(lines[0]["lift"], 1.765, places=6)
        self.assertAlmostEqual(lines[1]["lift"], 2.159, places=6)
        # D36: a mark of 7 pt raised 3 pt and a number raised 2.5 pt stay
        # inside their lines (6.26 + 3 < 9.83 and 6.26 + 2.5 < 8.94), as
        # the follow-up reading found.
        styles = styles.replace(
            '<w:position w:val="8"/><w:sz w:val="17"/>',
            '<w:position w:val="6"/><w:sz w:val="14"/>'
        )
        lines = self.lines(
            f"<w:p>{run('HA1')}{reference}</w:p>",
            notes=RULE + note(
                1, ["HN1"], style="FootnoteText",
                mark=mark.replace('w:val="7"', 'w:val="5"')
            ),
            styles=styles
        )
        self.assertEqual([line["lift"] for line in lines], [0.0, 0.0])

    def test_d36_at_other_sizes(self):
        # D36's 0.5 pt rounding at other sizes (design.md exception 36):
        # with 10 pt text a 6.5 pt number raised 2.5 pt in a 9 pt note
        # reaches 2.5 + 5.811 = 8.311 against 8.046 and lifts the note's
        # first line 0.265 pt; with 12 pt text an 8 pt number raised 3 pt
        # in an 11 pt note lifts it 0.318 pt, and with 9 pt notes in 11 pt
        # text a 7 pt number raised 2.5 pt 0.712 pt. The body's marks
        # (raised 2.5 and 3 pt) stay inside their lines.
        for body, note_size, mark_size, body_raise, number_raise, lift in [
            (20, 18, 13, 5, 5, 0.265), (24, 22, 16, 6, 6, 0.318),
            (22, 18, 14, 6, 5, 0.712)
        ]:
            with self.subTest(body=body):
                styles = STYLES.replace(
                    '<w:rFonts w:ascii="Probe" w:hAnsi="Probe"/>'
                    '<w:sz w:val="20"/>',
                    '<w:rFonts w:ascii="Libertinus Serif" '
                    f'w:hAnsi="Libertinus Serif"/><w:sz w:val="{body}"/>'
                ).replace(
                    "</w:styles>",
                    '<w:style w:type="paragraph" w:styleId="FootnoteText">'
                    '<w:pPr><w:spacing w:before="110" w:after="0" '
                    'w:line="337" w:lineRule="auto"/></w:pPr>'
                    f'<w:rPr><w:sz w:val="{note_size}"/></w:rPr></w:style>'
                    '<w:style w:type="character" '
                    'w:styleId="FootnoteReference"><w:rPr>'
                    f'<w:position w:val="{body_raise}"/>'
                    f'<w:sz w:val="{mark_size}"/></w:rPr>'
                    "</w:style></w:styles>"
                )
                mark = (
                    '<w:r><w:rPr><w:rStyle w:val="FootnoteReference"/>'
                    f'<w:position w:val="{number_raise}"/></w:rPr>'
                    "<w:footnoteRef/></w:r>"
                )
                reference = (
                    '<w:r><w:rPr><w:rStyle w:val="FootnoteReference"/>'
                    '</w:rPr><w:footnoteReference w:id="1"/></w:r>'
                )
                lines = self.lines(
                    f"<w:p>{run('HA1')}{reference}</w:p>",
                    notes=RULE + note(
                        1, ["HN1"], style="FootnoteText", mark=mark
                    ),
                    styles=styles
                )
                self.assertEqual(lines[0]["lift"], 0.0)
                self.assertAlmostEqual(lines[1]["lift"], lift, places=6)


class Labels(Built):
    """A bibliography entry's label, its tab and its lines' x (T115)."""

    @staticmethod
    def measure(pieces):
        """6 pt a character."""
        return sum(6.0 * len(text) for text, _ in pieces)

    def entry(self, label, ppr):
        """The lines of an entry: `label`, a tab, then two lines."""
        _, lines = self.model(
            f'<w:p><w:pPr><w:pStyle w:val="Entry"/>{ppr}</w:pPr>'
            f"<w:r><w:t>{label}</w:t></w:r><w:r><w:tab/></w:r>"
            f"{run('EA1 EFH', 'EA2 EFH')}</w:p>",
            measure=self.measure
        )
        return lines

    def test_label_column(self):
        hanging = (
            '<w:tabs><w:tab w:val="left" w:pos="720"/></w:tabs>'
            '<w:ind w:left="720" w:hanging="720"/>'
        )
        first, second = self.entry("[1]", hanging)
        self.assertEqual(first["label"], "[1]")
        self.assertAlmostEqual(first["x"], 0.0)
        self.assertAlmostEqual(first["tab_x"], 36.0)
        self.assertTrue(first["para_first"])
        self.assertFalse(second["para_first"])
        self.assertAlmostEqual(second["x"], 36.0)
        self.assertIsNone(second["label"])
        # A label wider than the column goes on to the next default stop.
        first, _ = self.entry("[10000]", hanging)
        self.assertAlmostEqual(first["tab_x"], 72.0)

    def test_hanging_indent_alone(self):
        first, second = self.entry(
            "[1]", '<w:ind w:left="480" w:hanging="480"/>'
        )
        self.assertAlmostEqual(first["tab_x"], 24.0)
        self.assertAlmostEqual(second["x"], 24.0)

    def test_default_stops(self):
        first, second = self.entry("[1]", "")
        self.assertAlmostEqual(first["tab_x"], 36.0)
        self.assertAlmostEqual(second["x"], 0.0)


def field(instruction, shown="1"):
    """A complex field `instruction` showing `shown`."""
    return (
        '<w:r><w:fldChar w:fldCharType="begin"/></w:r>'
        f'<w:r><w:instrText xml:space="preserve"> {instruction} '
        "</w:instrText></w:r>"
        '<w:r><w:fldChar w:fldCharType="separate"/></w:r>'
        f"<w:r><w:t>{shown}</w:t></w:r>"
        '<w:r><w:fldChar w:fldCharType="end"/></w:r>'
    )


def on_new_page(text):
    """A paragraph of style Entry (no spaces, 10 pt above the baseline and
    2 pt below) on a new page."""
    return p(text, style="Entry", ppr="<w:pageBreakBefore/>")


# An A4 page is 841.9 pt high; its margins are 72 pt.
HEIGHT = 16838 / 20
BOTTOM = HEIGHT - 72


class Parts(Built):
    """Headers and footers (T116)."""

    def placed(self, *blocks, **parts):
        """The page geometry, the body's lines and the furniture's lines
        by (page, text)."""
        page, lines = self.model(*blocks, **parts)
        found = {
            (line["page"], line["text"]): line for line in page["furniture"]
        }
        return page, lines, found

    def test_footer_from_the_bottom_edge(self):
        # w:footer 36 pt: the block (12 pt) ends 36 pt above the edge.
        page, _, found = self.placed(
            p("WA1", style="Entry"),
            parts={"footer": {"default": p("F1", style="Entry")}},
        )
        line = found[1, "F1"]
        self.assertEqual(line["kind"], "footer")
        self.assertAlmostEqual(line["y"], HEIGHT - 36 - BELOW)
        self.assertAlmostEqual(page["footer"], 36.0)

    def test_header_at_its_offset(self):
        _, lines, found = self.placed(
            p("WA1", style="Entry"),
            parts={"header": {"default": p("H1", "H2", style="Entry")}},
        )
        self.assertAlmostEqual(found[1, "H1"]["y"], 36 + ABOVE)
        self.assertAlmostEqual(found[1, "H2"]["y"], 36 + 12 + ABOVE)
        self.assertEqual(found[1, "H1"]["kind"], "header")
        # The header ends above the top margin: the body stays.
        self.assertAlmostEqual(lines[0]["y"], 72 + ABOVE)

    def test_footer_over_the_margin_ends_the_body(self):
        # 58 lines of 12 pt from 72 pt end at 768, inside the margin
        # (769.9); a footer 65 pt from the edge starts at 764.9 and sends
        # the last of them to the next page.
        texts = [f"L{index}" for index in range(1, 59)]
        body = p(*texts, style="Entry")
        lines = self.lines(body)
        self.assertEqual({line["page"] for line in lines}, {1})
        footer = {"footer": {"default": p("F1", style="Entry")}}
        page, lines, found = self.placed(body, parts=footer, footer=1300)
        pages = {line["text"]: line for line in lines}
        self.assertEqual(pages["L57"]["page"], 1)
        self.assertEqual(pages["L58"]["page"], 2)
        self.assertAlmostEqual(pages["L58"]["y"], 72 + ABOVE)
        self.assertAlmostEqual(found[2, "F1"]["y"], HEIGHT - 65 - BELOW)

    def test_header_over_the_margin_starts_the_body_below_it(self):
        # w:header 65 pt: the block ends at 77, below the 72 pt margin.
        _, lines, _ = self.placed(
            p("WA1", style="Entry"), on_new_page("WB1"),
            parts={"header": {"default": p("H1", style="Entry")}},
            header=1300,
        )
        self.assertEqual([line["page"] for line in lines], [1, 2])
        for line in lines:
            self.assertAlmostEqual(line["y"], 65 + 12 + ABOVE)

    def test_notes_end_above_a_footer_over_the_margin(self):
        footer = {"footer": {"default": p("F1", style="Entry")}}
        _, lines, _ = self.placed(
            f"<w:p>{run('TA1')}{ref(1)}</w:p>",
            notes=RULE + note(1, ["NA1"]), parts=footer, footer=1300,
        )
        self.assertEqual(lines[1]["text"], "1 NA1")
        # The note's 5 pt after stays above the footer's top.
        top = HEIGHT - 65 - 12
        self.assertAlmostEqual(lines[1]["y"], top - 5 - BELOW)
        # A footer inside the margin leaves the notes on the margin.
        _, lines, _ = self.placed(
            f"<w:p>{run('TA1')}{ref(1)}</w:p>",
            notes=RULE + note(1, ["NA1"]), parts=footer,
        )
        self.assertAlmostEqual(lines[1]["y"], BOTTOM - 5 - BELOW)

    def test_first_even_and_default_parts(self):
        parts = {"header": {
            "first": p("HF1", style="Entry"),
            "even": p("HE1", style="Entry"),
            "default": p("HD1", style="Entry"),
        }}
        blocks = (
            p("WA1", style="Entry"), on_new_page("WB1"), on_new_page("WC1")
        )
        _, _, found = self.placed(
            *blocks, parts=parts, title=True, even=True
        )
        self.assertEqual(
            sorted(found), [(1, "HF1"), (2, "HE1"), (3, "HD1")]
        )
        # Without w:titlePg and w:evenAndOddHeaders, every page shows the
        # default part; a page whose part is missing shows none.
        _, _, found = self.placed(*blocks, parts=parts)
        self.assertEqual(
            sorted(found), [(1, "HD1"), (2, "HD1"), (3, "HD1")]
        )
        _, _, found = self.placed(
            *blocks, parts={"header": {"first": p("HF1")}}, title=True
        )
        self.assertEqual(sorted(found), [(1, "HF1")])

    def test_page_fields(self):
        footer = (
            '<w:p><w:pPr><w:pStyle w:val="Entry"/></w:pPr>'
            f"<w:r><w:t xml:space=\"preserve\">Page </w:t></w:r>"
            f"{field('PAGE')}<w:r><w:t xml:space=\"preserve\"> of </w:t>"
            f"</w:r>{field('NUMPAGES')}</w:p>"
            '<w:p><w:pPr><w:pStyle w:val="Entry"/></w:pPr>'
            '<w:fldSimple w:instr=" PAGE "><w:r><w:t>1</w:t></w:r>'
            "</w:fldSimple></w:p>"
        )
        _, _, found = self.placed(
            p("WA1", style="Entry"), on_new_page("WB1"), on_new_page("WC1"),
            parts={"footer": {"default": footer}},
        )
        self.assertEqual(
            sorted(found),
            [
                (1, "1"), (1, "Page 1 of 3"), (2, "2"), (2, "Page 2 of 3"),
                (3, "3"), (3, "Page 3 of 3"),
            ]
        )

    def test_anchor_picture_and_rule(self):
        # A page background's paragraph: an exact 0.7 pt line whose only
        # run holds an anchored drawing, which takes no room.
        anchored = (
            '<w:p><w:pPr><w:pStyle w:val="Entry"/><w:spacing w:line="14" '
            'w:lineRule="exact"/></w:pPr><w:r><w:drawing><wp:anchor '
            'behindDoc="1"><wp:extent cx="7560310" cy="10692130"/>'
            "</wp:anchor></w:drawing></w:r></w:p>"
        )
        # A 20 pt inline picture, then a line with a bottom border 1 pt
        # below its box, 0.5 pt wide.
        inline = (
            '<w:p><w:pPr><w:pStyle w:val="Entry"/></w:pPr><w:r><w:drawing>'
            '<wp:inline><wp:extent cx="1270000" cy="254000"/></wp:inline>'
            "</w:drawing></w:r></w:p>"
        )
        border = (
            '<w:pBdr><w:bottom w:val="single" w:sz="4" w:space="1" '
            'w:color="FF0000"/></w:pBdr>'
        )
        header = anchored + inline + p("H1", style="Entry", ppr=border)
        page, _, found = self.placed(
            p("WA1", style="Entry"), parts={"header": {"default": header}}
        )
        line = found[1, "H1"]
        self.assertAlmostEqual(line["y"], 36 + 0.7 + 20 + ABOVE)
        [rule] = page["furniture_rules"]
        self.assertEqual((rule["page"], rule["kind"]), (1, "header"))
        self.assertAlmostEqual(rule["y"], line["y"] + BELOW + 1 + 0.25)
        self.assertAlmostEqual(rule["width"], 0.5)
        self.assertEqual(rule["color"], "FF0000")

    def test_rule_ends_past_the_text(self):
        # Word draws a furniture border 1.55 pt past each end of its
        # paragraph's text (T116's Word record): from -1.55 to 452.85 on
        # the 451.3 pt text, and past the indents of an indented one.
        top = (
            '<w:pBdr><w:top w:val="single" w:sz="4" w:space="2" '
            'w:color="000000"/></w:pBdr>'
        )
        bottom = (
            '<w:pBdr><w:bottom w:val="single" w:sz="4" w:space="2" '
            'w:color="000000"/></w:pBdr><w:ind w:left="200" w:right="100"/>'
        )
        footer = (
            p("F1", style="Entry", ppr=top)
            + p("F2", style="Entry", ppr=bottom)
        )
        page, _, _ = self.placed(
            p("WA1", style="Entry"), parts={"footer": {"default": footer}}
        )
        above, below = page["furniture_rules"]
        self.assertAlmostEqual(above["x"], -1.55)
        self.assertAlmostEqual(above["x"] + above["length"], 452.85)
        self.assertAlmostEqual(below["x"], 10 - 1.55)
        self.assertAlmostEqual(below["x"] + below["length"], 451.3 - 5 + 1.55)


# A paragraph without widow control.
LONE = '<w:widowControl w:val="0"/>'


class Keeps(Built):
    """`model_keep`'s keep rules (T117, C80; not read in Word) on pages
    with margins of 72 pt: P0's line box ends at 84 pt, a paragraph after
    it starts its 12 pt lines at 104 pt."""

    def pages(self, *blocks, height, keep=True, wrap=None):
        """(text, page) of each line, the model's with the keep rules
        when `keep`, on pages `height` twips high."""
        lines = self.model(*blocks, height=height, keep=keep, wrap=wrap)[1]
        return [(line["text"], line["page"]) for line in lines]

    def test_keep_next(self):
        """A paragraph under `w:keepNext` goes on to the next page with
        the paragraph after it."""
        # C's line box would end at 128 pt, below the margin at 120 pt.
        blocks = (p("A"), p("B", ppr="<w:keepNext/>"), p("C"))
        self.assertEqual(
            self.pages(*blocks, height=3840, keep=False),
            [("A", 1), ("B", 1), ("C", 2)]
        )
        self.assertEqual(
            self.pages(*blocks, height=3840), [("A", 1), ("B", 2), ("C", 2)]
        )

    def test_widow_control_and_keep_lines(self):
        """Three of four lines fit above the margin at 140 pt: without
        widow control the page takes them, with it two, as Word's Normal
        does; under `w:keepLines` the paragraph goes on whole."""
        texts = ("L1", "L2", "L3", "L4")
        for ppr, split in ((LONE, 3), ("", 2), ("<w:keepLines/>", 0)):
            with self.subTest(ppr=ppr):
                found = self.pages(p("P0"), p(*texts, ppr=ppr), height=4240)
                self.assertEqual(
                    found,
                    [("P0", 1)] + [
                        (text, 1 if index < split else 2)
                        for index, text in enumerate(texts)
                    ]
                )

    def test_a_chain_that_fills_a_page(self):
        """Where every paragraph keeps with the next, the page ends where
        it fills: Word gives up the chain's keeps."""
        chain = [p(f"K{index}", ppr="<w:keepNext/>") for index in range(6)]
        self.assertEqual(
            self.pages(*chain, height=4240),
            [(f"K{index}", 1 if index < 3 else 2) for index in range(6)]
        )

    def test_row_splits_unless_it_cannot(self):
        """A row of four lines that crosses the margin splits two and two
        (D47), and goes on whole under `w:cantSplit`; with three lines
        above the margin it goes on whole, as widow control has it."""
        cell = tc(p("R1", "R2", "R3", "R4", style="Compact", ppr=LONE))
        for trpr, height, split in (
            ("", 4240, 2), ("<w:cantSplit/>", 4240, 0), ("", 4600, 0)
        ):
            with self.subTest(trpr=trpr, height=height):
                found = self.pages(
                    p("P1"), tbl(["H1"], tr(cell, trpr=trpr)), p("P2"),
                    height=height
                )
                self.assertEqual(
                    found,
                    [("P1", 1), ("H1", 1)] + [
                        (f"R{index + 1}", 1 if index < split else 2)
                        for index in range(4)
                    ] + [("P2", 2)]
                )

    def test_split_row_goes_on_at_the_margin(self):
        """The rest of a split row starts its first line box at the top
        margin."""
        cell = tc(p("R1", "R2", "R3", "R4", style="Compact", ppr=LONE))
        lines = self.model(
            p("P1"), tbl(["H1"], tr(cell)), p("P2"), height=4240, keep=True
        )[1]
        rest = next(line for line in lines if line["text"] == "R3")
        self.assertAlmostEqual(rest["y"], 72 + ABOVE, places=6)
        self.assertTrue(rest["first"])

    def test_head_rows_repeat(self):
        """A table's head row (`w:tblHeader`) is repeated above the rows
        that go on to the next page, with its rule above (C80)."""
        head = tr("H1", trpr="<w:tblHeader/>")
        lines = self.model(
            p("P1"), tbl(head, ["R1"], ["S1"], ["T1"]), p("P2"),
            height=4240, keep=True
        )[1]
        self.assertEqual(
            [(line["text"], line["page"]) for line in lines],
            [
                ("P1", 1), ("H1", 1), ("R1", 1), ("H1", 2), ("S1", 2),
                ("T1", 2), ("P2", 2)
            ]
        )
        repeated = lines[3]
        self.assertTrue(repeated.get("repeat"))
        # The table's top rule (1 pt) and the cell's space before (2 pt).
        self.assertAlmostEqual(repeated["y"], 72 + 1 + 2 + ABOVE, places=6)
        self.assertNotIn("repeat", lines[1])

    def test_head_row_keeps_with_the_first_body_row(self):
        """A head row under a direct `w:keepNext` goes on with the first
        body row rather than stand alone above the margin."""
        head = tr(
            tc(p("H1", style="Compact", ppr="<w:keepNext/>")),
            trpr="<w:tblHeader/>"
        )
        blocks = (p("P1"), p("P2"), tbl(head, ["R1"]))
        self.assertEqual(
            self.pages(*blocks, height=4240, keep=False),
            [("P1", 1), ("P2", 1), ("H1", 1), ("H1", 2), ("R1", 2)]
        )
        self.assertEqual(
            self.pages(*blocks, height=4240),
            [("P1", 1), ("P2", 1), ("H1", 2), ("R1", 2)]
        )

    def test_cell_wraps(self):
        """A cell's text wraps by `wrap`, a line box each (T117)."""
        def wrap(text):
            if text == "CA1 CA2 CA3 CA4":
                return ["CA1 CA2", "CA3 CA4"]
            return None

        lines = self.model(
            tbl([tc(p("CA1 CA2 CA3 CA4", style="Compact"))]), wrap=wrap
        )[1]
        self.assertEqual(
            [line["text"] for line in lines], ["CA1 CA2", "CA3 CA4"]
        )
        self.assertAlmostEqual(
            lines[1]["y"] - lines[0]["y"], ABOVE + BELOW, places=6
        )

    def test_forbidden(self):
        """Where a page may not end between two lines."""
        def line(kind="p", block=0, line_no=0, **flags):
            found = {
                "kind": kind, "block": block, "line_no": line_no,
                "keep_next": False, "keep_lines": False, "widow": True,
                "cant_split": False, "last": False,
            }
            found.update(flags)
            return found

        for a, b, expected in (
            (line(widow=False), line(line_no=1), False),
            (line(), line(line_no=1), True),
            (line(line_no=1), line(line_no=2), False),
            (line(line_no=1), line(line_no=2, last=True), True),
            (line(line_no=1, keep_lines=True), line(line_no=2), True),
            (line(), line(block=1), False),
            (line(keep_next=True), line(block=1), True),
            (line("table"), line("table", line_no=1), False),
            (line("table", keep_next=True), line("table", line_no=1), True),
            (line("table"), line("table"), False),
            (line("table", cant_split=True), line("table"), True),
            (
                line("table", cant_split=True),
                line("table", repeat=True), False
            ),
        ):
            with self.subTest(a=a, b=b):
                self.assertEqual(word.forbidden(a, b), expected)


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

    # Reading: document, upper line, lower line, predicted gap; without
    # an upper line, the lower line's baseline from the page's top edge.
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
        "N1": ("w12-footnotes", "HN2", "HN3", 12.18),
        "N2": ("w12-footnotes", "HN3", "HP2", 27.35),
        "N3": ("w12-footnotes", None, "HP3", 750.43),
        "N4": ("w12-footnotes", "HN2", "HP2", 39.53),
        "D24": ("w14-defaults", "HN2", "HN3", 12.08),
        "D25": ("w14-defaults", "HN3", "HO2", 27.17),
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
                # A note's first line starts with its number.
                baselines[name] = {
                    re.sub(r"^\d+ ", "", line["text"]).split()[0]: line
                    for line in lines if line["text"]
                }
            with self.subTest(reading=key):
                bottom = baselines[name][lower]
                gap = bottom["y"]
                if upper is not None:
                    top = baselines[name][upper]
                    self.assertEqual(top["segment"], bottom["segment"])
                    gap -= top["y"]
                self.assertAlmostEqual(gap, predicted, delta=0.01)
                word_c = float(readings[key].split(";")[0].split()[1])
                self.assertLess(abs(gap - word_c), 0.3)


class Kerned(unittest.TestCase):
    """Whether Word kerns a run's pieces: `w:kern` is the smallest size,
    in half points, it kerns a run at, and 0 turns kerning off (T118)."""

    @staticmethod
    def flags(default, *runs):
        """The kerned flag of each piece of a paragraph of `runs`, each its
        `w:rPr` children, under docDefaults' `default`."""
        old = '<w:sz w:val="20"/>\n</w:rPr></w:rPrDefault>'
        new = f'<w:sz w:val="20"/>{default}\n</w:rPr></w:rPrDefault>'
        styles = word.Styles(STYLES.replace(old, new))
        body = "".join(
            f"<w:r><w:rPr>{rpr}</w:rPr><w:t>FA1</w:t></w:r>" for rpr in runs
        )
        paragraph = word.ET.fromstring(f"<w:p {NS}>{body}</w:p>")
        _, lines, _ = word.paragraph_lines(paragraph, styles)
        return [font[2] for _, font in lines[0]["pieces"]]

    def test_writers_default_kerns_every_size(self):
        self.assertEqual(
            self.flags('<w:kern w:val="2"/>', "", '<w:sz w:val="8"/>'),
            [True, True]
        )

    def test_no_kerning_without_w_kern_or_at_zero(self):
        self.assertEqual(self.flags("", ""), [False])
        self.assertEqual(self.flags('<w:kern w:val="0"/>', ""), [False])
        self.assertEqual(
            self.flags('<w:kern w:val="2"/>', '<w:kern w:val="0"/>'),
            [False]
        )

    def test_a_run_below_the_threshold(self):
        self.assertEqual(
            self.flags('<w:kern w:val="24"/>', "", '<w:sz w:val="24"/>'),
            [False, True]
        )


class Shaped(unittest.TestCase):
    """Whether Word forms a run's standard ligatures (`w14:ligatures`) and
    sets it in small capitals (`w:smallCaps`), and its small capitals'
    sizes (T118's Word record)."""

    @staticmethod
    def flags(default, *runs):
        """The ligated and small-caps flags of each piece of a paragraph
        of `runs`, each its `w:rPr` children, under docDefaults'
        `default`."""
        w14 = 'xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml"'
        old = '<w:sz w:val="20"/>\n</w:rPr></w:rPrDefault>'
        new = f'<w:sz w:val="20"/>{default}\n</w:rPr></w:rPrDefault>'
        styles = word.Styles(
            STYLES.replace(old, new).replace(NS, f"{NS} {w14}")
        )
        body = "".join(
            f"<w:r><w:rPr>{rpr}</w:rPr><w:t>office</w:t></w:r>"
            for rpr in runs
        )
        paragraph = word.ET.fromstring(f"<w:p {NS} {w14}>{body}</w:p>")
        _, lines, _ = word.paragraph_lines(paragraph, styles)
        return [font[3:] for _, font in lines[0]["pieces"]]

    def test_ligatures_and_small_caps_flags(self):
        standard = '<w14:ligatures w14:val="standardContextual"/>'
        self.assertEqual(
            self.flags(
                standard, "", '<w14:ligatures w14:val="none"/>',
                "<w:smallCaps/>", '<w:smallCaps w:val="0"/>'
            ),
            [(True, False), (False, False), (True, True), (True, False)]
        )
        self.assertEqual(self.flags("", ""), [(False, False)])

    def test_small_caps_parts(self):
        self.assertEqual(
            word.small_caps("Ab cD", 11.0),
            [("A", 11.0), ("B C", 9.0), ("D", 11.0)]
        )
        self.assertEqual(word.small_caps("x", 10.0), [("X", 8.0)])


if __name__ == "__main__":
    unittest.main()
