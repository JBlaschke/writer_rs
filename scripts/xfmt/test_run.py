"""The table's x rows of lines that a design div centres or right-aligns,
and of code in such a div; Word's model on another page than the PDF, and
a line's wrap across a page turn (T117). Word's widths with the font's
kerning pairs (T118).

A PDF span's right end at its last glyph that is not a space (D71).

Run from the repository root:
    python3 -B -I -m unittest discover -s scripts/xfmt -p 'test_*.py'
"""
from pathlib import Path
import sys
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run  # noqa: E402

EDGE = 70.866
FONTS = HERE.parents[1] / "vendor" / "typst-assets" / "files" / "fonts"
ALIGNS = {"center": "center", "left": "left", "right": "right"}


def pdf_line(text, y, left, right):
    """A line of the PDF or the print, `left` and `right` from the text
    edge; a print's `y` on the 0.75 pt grid."""
    return {
        "page": 1, "y": y, "text": text, "size": 11.0, "key": run.key(text),
        "full": run.squash(text), "left": EDGE + left, "right": EDGE + right,
        "parts": [(EDGE + left, text)],
    }


def screen_line(
            text, y, left, right, block="p", styled=None, note=False
        ):
    """A line of the screen layout, `left` and `right` from its content
    edge."""
    return {
        "page": None, "y": y, "text": text, "offset": 0.0, "style": styled,
        "key": run.key(text), "full": run.squash(text), "left": left,
        "right": right, "parts": [(left, text)], "block": block,
        "styled": styled, "note": note,
    }


def rows(screen, pdf=None, printed=None, aligns=ALIGNS):
    """The x rows and the summary line of a table of those lines."""
    sources = {"pdf": pdf, "screen": screen, "print": printed}
    out, checked, outside = run.table(
        "t", {kind: lines for kind, lines in sources.items() if lines},
        edge=EDGE, aligns=aligns
    )
    return [line for line in out if " x: " in line], checked, outside


class Aligned(unittest.TestCase):
    def test_which_row(self):
        """A centred paragraph's or heading's line its middle, a
        right-aligned one its end, code its start; a list item, a cell, a
        left-aligned or unaligned div and no div none."""
        for block, styled, expected in (
            ("p", "center", "middle"), ("h2", "Center", "middle"),
            ("p", "right", "end"), ("code", "center", "start"),
            ("pre", "right", "start"), ("li", "center", None),
            ("td", "center", None), ("p", "left", None),
            ("p", "small", None), ("p", None, None),
        ):
            with self.subTest(block=block, styled=styled):
                line = screen_line("AA1", 0.0, 0.0, 1.0, block, styled)
                self.assertEqual(run.aligned(line, ALIGNS), expected)

    def test_positions(self):
        line = {"left": 100.0, "right": 140.0}
        self.assertEqual(run.aligned_x(line, "start", 70.0), 30.0)
        self.assertEqual(run.aligned_x(line, "middle", 70.0), 50.0)
        self.assertEqual(run.aligned_x(line, "end", 70.0), 70.0)
        self.assertIsNone(run.aligned_x(None, "end", 70.0))


class Spans(unittest.TestCase):
    def test_a_trailing_space_is_not_the_end(self):
        """Typst's space after a wrapped line's last word is a glyph past
        the line's end: a span that ends in one ends at its last other
        glyph, one of spaces alone at its left end; others keep their
        box."""
        out = "\n".join([
            '<page>',
            '<span bbox="9796 40117 10893 40117" font="AB+Serif-Bold"'
            ' size="16.0000">',
            '<char bbox="9796 40117 10293 40117" c="a"/>',
            '<char bbox="10293 40117 10493 40117" c="b"/>',
            '<char bbox="10493 40117 10893 40117" c=" "/>',
            '</span>',
            '<span bbox="10900 40117 11300 40117" font="AB+Serif-Bold"'
            ' size="16.0000">',
            '<char bbox="10900 40117 11300 40117" c=" "/>',
            '</span>',
            '<span bbox="7087 42117 7700 42117" font="AB+Serif-Bold"'
            ' size="16.0000">',
            '<char bbox="7087 42117 7700 42117" c="c"/>',
            '</span>',
            '</page>',
        ])
        self.assertEqual(run.baselines.parse(out), [
            [1, 401.17, 97.96, 104.93, 16.0, "Serif-Bold", "ab "],
            [1, 401.17, 109.0, 109.0, 16.0, "Serif-Bold", " "],
            [1, 421.17, 70.87, 77.0, 16.0, "Serif-Bold", "c"],
        ])


class Rows(unittest.TestCase):
    def test_centred_right_aligned_and_code(self):
        """case-y's rows: the PDF's from the text edge, the screen's from
        its content edge, the print's from the text edge."""
        pdf = [
            pdf_line("YA1 EFH", 99.75, 0.0, 40.0),
            pdf_line("YB1 EFH", 129.75, 206.70, 246.84),
            pdf_line("YD1 EFH", 159.75, 412.27, 453.54),
            pdf_line("YQ1 EFH", 189.75, 9.50, 49.53),
        ]
        screen = [
            screen_line("YA1 EFH", 99.75, 0.0, 40.0),
            screen_line("YB1 EFH", 129.75, 206.80, 246.94, "p", "center"),
            screen_line("YD1 EFH", 159.75, 412.37, 453.75, "p", "right"),
            screen_line("YQ1 EFH", 189.75, 9.49, 49.51, "code", "center"),
        ]
        printed = [
            pdf_line("YA1 EFH", 99.75, 0.0, 40.0),
            pdf_line("YB1 EFH", 129.75, 206.43, 246.57),
            pdf_line("YD1 EFH", 159.75, 412.0, 453.38),
            pdf_line("YQ1 EFH", 189.75, 9.12, 49.14),
        ]
        found, checked, outside = rows(screen, pdf, printed)
        self.assertEqual(len(found), 3)
        self.assertIn("226.77  226.87       -  226.50  ok", found[0])
        self.assertTrue(found[0].endswith("x: YB1 EFH (middle)"))
        self.assertIn("453.54  453.75       -  453.38  ok", found[1])
        self.assertTrue(found[1].endswith("x: YD1 EFH (end)"))
        self.assertIn("9.50    9.49       -    9.12  ok", found[2])
        self.assertTrue(found[2].endswith("x: YQ1 EFH (start)"))
        # The three x rows; without Word's model, the gaps compare nothing
        # (the print's are only averaged over eight or more).
        self.assertEqual((checked, outside), (3, 0))

    def test_tolerance(self):
        """The screen's and the print's x within 0.5 pt of the PDF's."""
        for shift, verdict in (
            (0.45, "ok"), (-0.45, "ok"), (0.6, "H+0.60 Pr+0.60"),
            (-0.6, "H-0.60 Pr-0.60"),
        ):
            with self.subTest(shift=shift):
                pdf = [pdf_line("CA1 EFH", 99.75, 200.0, 240.0)]
                screen = [screen_line(
                    "CA1 EFH", 99.75, 200.0 + shift, 240.0 + shift,
                    "p", "center"
                )]
                printed = [pdf_line(
                    "CA1 EFH", 99.75, 200.0 + shift, 240.0 + shift
                )]
                found, _, outside = rows(screen, pdf, printed)
                self.assertEqual(len(found), 1)
                self.assertIn(f"  {verdict:<18} x: CA1 EFH", found[0])
                self.assertEqual(outside, verdict != "ok")

    def test_no_rows(self):
        """No row for a note's line (HTML's endnotes are an indented list),
        without the design's alignments, without the PDF, or for a line
        the screen does not have."""
        pdf = [pdf_line("NB1 EFH", 99.75, 207.9, 245.64)]
        note = [screen_line(
            "NB1 EFH", 99.75, 223.12, 260.86, "p", "center", note=True
        )]
        self.assertEqual(rows(note, pdf)[0], [])
        centred = [screen_line("NB1 EFH", 99.75, 207.9, 245.64, "p", "center")]
        self.assertEqual(rows(centred, pdf, aligns={})[0], [])
        self.assertEqual(rows(centred)[0], [])
        other = [screen_line("XX1 EFH", 99.75, 207.9, 245.64, "p", "center")]
        self.assertEqual(rows(other, pdf)[0], [])


def word_line(text, page, y):
    """A line of Word's model, anchored, at `y` from its page's top."""
    return {
        "page": page, "y": y, "text": text, "key": run.key(text),
        "full": run.squash(text), "anchored": True, "first": False,
        "segment": page, "above": 8.0, "note": None,
    }


class Pages(unittest.TestCase):
    def test_word_on_another_page(self):
        """A `W page N` fault where Word's model starts a page at another
        line than the PDF, once, until they agree again (C80)."""
        pdf = [
            pdf_line("KA1 EFH", 700.0, 0.0, 40.0),
            pdf_line("KA2 EFH", 720.0, 0.0, 40.0),
            pdf_line("KB1 EFH", 80.0, 0.0, 40.0),
            pdf_line("KB2 EFH", 100.0, 0.0, 40.0),
        ]
        pdf[2]["page"] = pdf[3]["page"] = 2
        word = [
            word_line("KA1 EFH", 1, 700.0), word_line("KA2 EFH", 2, 80.0),
            word_line("KB1 EFH", 2, 100.0), word_line("KB2 EFH", 2, 120.0),
        ]
        out, _, outside = run.table("t", {"pdf": pdf, "word": word})
        faults = [line for line in out if "W page" in line]
        self.assertEqual(len(faults), 2)
        self.assertIn("W page 2", faults[0])
        self.assertTrue(faults[0].endswith("KA2 EFH"))
        self.assertIn("W page 2", faults[1])
        self.assertTrue(faults[1].endswith("KB1 EFH"))
        self.assertGreaterEqual(outside, 2)

    def test_same_pages(self):
        """No fault where Word's model breaks where the PDF does."""
        pdf = [pdf_line("KA1 EFH", 700.0, 0.0, 40.0)]
        pdf.append(dict(pdf_line("KB1 EFH", 80.0, 0.0, 40.0), page=2))
        word = [word_line("KA1 EFH", 1, 700.0), word_line("KB1 EFH", 2, 80.0)]
        out, _, _ = run.table("t", {"pdf": pdf, "word": word})
        self.assertFalse(any("W page" in line for line in out))

    def test_wrap_across_a_page_turn(self):
        """A text the reference breaks across a page turn: the lines
        between, the page's footer and the table's repeated head, are
        passed over."""
        reference = [
            pdf_line("TL1 TL2", 700.0, 0.0, 40.0),
            pdf_line("1", 780.0, 0.0, 5.0),
            dict(pdf_line("TA1 EFH Head", 80.0, 0.0, 40.0), page=2),
            dict(pdf_line("TL3 TL4", 100.0, 0.0, 40.0), page=2),
            dict(pdf_line("TB04", 120.0, 0.0, 40.0), page=2),
        ]
        wrap = run.wrapper(reference)
        self.assertEqual(
            wrap("TL1 TL2 TL3 TL4"), ["TL1 TL2", "TL3 TL4"]
        )
        self.assertIsNone(wrap("TL1 TL2"))
        self.assertIsNone(wrap("TL1 TL2 TB04 TL3"))

    def test_wrap_on_one_page(self):
        """On one page the reference's lines must follow each other."""
        reference = [
            pdf_line("TL1 TL2", 700.0, 0.0, 40.0),
            pdf_line("XX1", 712.0, 0.0, 40.0),
            pdf_line("TL3 TL4", 724.0, 0.0, 40.0),
        ]
        self.assertIsNone(run.wrapper(reference)("TL1 TL2 TL3 TL4"))


class Measure(unittest.TestCase):
    """`measurer`'s widths of Libertinus Serif at 11 pt, whose F,A pair
    kerns by -59/1000 em and T,A by -49/1000 (test_metrics.py)."""

    def setUp(self):
        self.measure = run.measurer({
            "libertinus serif": str(FONTS / "LibertinusSerif-Regular.otf")
        })

    def test_a_kerned_piece_takes_its_pairs(self):
        plain = self.measure([("FA1 TA1", ("Libertinus Serif", 11.0))])
        unkerned = self.measure([
            ("FA1 TA1", ("Libertinus Serif", 11.0, False))
        ])
        kerned = self.measure([
            ("FA1 TA1", ("Libertinus Serif", 11.0, True))
        ])
        self.assertEqual(plain, unkerned)
        self.assertAlmostEqual(kerned - unkerned, -(59 + 49) * 0.011)

    def test_a_ligated_piece_takes_its_ligatures(self):
        # ffi is one glyph 62/1000 em narrower than f, f and i (T118's
        # Word record: Word equals the PDF within 0.1 pt with
        # `w14:ligatures`), and the pairs are the ligatures' glyphs'.
        font = ("Libertinus Serif", 11.0, False, False)
        plain = self.measure([("office", font)])
        ligated = self.measure([("office", font[:2] + (False, True))])
        self.assertAlmostEqual(plain - ligated, 62 * 0.011)
        both = self.measure([("office FA", font[:2] + (True, True))])
        alone = self.measure([("office FA", font[:2] + (False, True))])
        self.assertAlmostEqual(both - alone, -59 * 0.011)

    def test_small_caps_set_the_rest_smaller(self):
        font = ("Libertinus Serif", 11.0)
        small = self.measure([("Ab c", font + (False, False, True))])
        parts = self.measure([
            ("A", font), ("B C", ("Libertinus Serif", 9.0))
        ])
        self.assertAlmostEqual(small, parts)

    def test_no_pair_across_pieces(self):
        font = ("Libertinus Serif", 11.0, True)
        whole = self.measure([("FA", font)])
        split = self.measure([("F", font), ("A", font)])
        self.assertAlmostEqual(split - whole, 59 * 0.011)

    def test_a_family_or_character_it_lacks(self):
        font = ("Libertinus Serif", 11.0, True)
        self.assertIsNone(self.measure([("FA", ("Arial", 11.0, True))]))
        self.assertIsNone(self.measure([("F" + chr(0x10FFFD), font)]))


if __name__ == "__main__":
    unittest.main()
