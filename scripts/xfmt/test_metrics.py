"""The font files the harness measures a family by: Word names a face by
its legacy family, name 1 ("Source Sans 3 SemiBold"), where Typst and CSS
name its typographic family, name 16 (T117). The kerning pairs read from
a font's GPOS or legacy `kern` table (T118).

Run from the repository root:
    python3 -B -I -m unittest discover -s scripts/xfmt -p 'test_*.py'
"""
from pathlib import Path
import struct
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import metrics  # noqa: E402

FONTS = HERE.parents[1] / "tests" / "xfmt" / "r12" / "theme" / "assets"
FONTS = FONTS / "fonts"
VENDOR = HERE.parents[1] / "vendor" / "typst-assets" / "files" / "fonts"
LIBERTINUS = str(VENDOR / "LibertinusSerif-Regular.otf")


class FamilyNames(unittest.TestCase):
    def test_a_face_has_its_typographic_family_and_its_word_family(self):
        self.assertEqual(
            metrics.families_of(str(FONTS / "SourceSans3-SemiBold.ttf")),
            ["Source Sans 3", "Source Sans 3 SemiBold"],
        )
        self.assertEqual(
            metrics.families_of(str(FONTS / "SourceSans3-Bold.ttf")),
            ["Source Sans 3"],
        )
        self.assertEqual(
            metrics.family_of(str(FONTS / "SourceSans3-SemiBold.ttf")),
            "Source Sans 3",
        )

    def test_files_finds_a_face_by_the_name_word_writes(self):
        found = metrics.files(
            ["Source Sans 3", "Source Sans 3 SemiBold"], [str(FONTS)]
        )
        self.assertEqual(
            {name: Path(path).name for name, path in found.items()},
            {
                "source sans 3": "SourceSans3-Regular.ttf",
                "source sans 3 semibold": "SourceSans3-SemiBold.ttf",
            },
        )
        semibold = metrics.read(found["source sans 3 semibold"])
        self.assertEqual(semibold["family"], "Source Sans 3")


def font(tables):
    """A font file's bytes with `tables`, {tag: bytes}, and no others."""
    head = struct.pack(">IHHHH", 0x00010000, len(tables), 0, 0, 0)
    offset = 12 + 16 * len(tables)
    directory = b""
    body = b""
    for tag, data in tables.items():
        directory += struct.pack(
            ">4sIII", tag.encode(), 0, offset + len(body), len(data)
        )
        body += data + b"\0" * (-len(data) % 4)
    return head + directory + body


def legacy_font(pairs, coverage=1):
    """A font with units of 1000 per em, A to Z as glyphs 1 to 26 (a cmap
    of format 4) and a legacy `kern` table of format 0 with `pairs`,
    {(first, second): units}, whose subtable has `coverage` (1, a
    horizontal format 0 subtable)."""
    head = bytearray(54)
    head[18:20] = struct.pack(">H", 1000)
    segments = [(0x41, 0x5A, 1 - 0x41), (0xFFFF, 0xFFFF, 1)]
    count = len(segments)
    cmap4 = struct.pack(">HHHHHHH", 4, 0, 0, 2 * count, 4, 1, 0)
    cmap4 += b"".join(struct.pack(">H", last) for _, last, _ in segments)
    cmap4 += b"\0\0"
    cmap4 += b"".join(struct.pack(">H", first) for first, _, _ in segments)
    cmap4 += b"".join(
        struct.pack(">H", delta & 0xFFFF) for _, _, delta in segments
    )
    cmap4 += b"\0\0" * count
    cmap4 = cmap4[:2] + struct.pack(">H", len(cmap4)) + cmap4[4:]
    cmap = struct.pack(">HHHHI", 0, 1, 3, 1, 12) + cmap4
    records = b"".join(
        struct.pack(">HHh", ord(a) - 0x40, ord(b) - 0x40, units)
        for (a, b), units in sorted(pairs.items())
    )
    table = struct.pack(">HHHH", len(pairs), 6, 0, 0) + records
    table = struct.pack(">HHH", 0, 6 + len(table), coverage) + table
    kern = struct.pack(">HH", 0, 1) + table
    return font({"head": bytes(head), "cmap": cmap, "kern": kern})


class Ligatures(unittest.TestCase):
    def test_libertinus_forms_the_standard_ligatures(self):
        # In 1/1000 em, without and with GSUB `liga` (T118's Word record:
        # office, fluffy and fifty, 0.5 to 1.0 pt wider at 11 pt in Word
        # without `w14:ligatures`).
        shape = metrics.shaper(LIBERTINUS)
        for word, plain, ligated in [
            ("office", 2270, 2208), ("fluffy", 2240, 2168),
            ("fifty", 1722, 1671), ("FA1", 1645, 1645)
        ]:
            with self.subTest(word=word):
                self.assertEqual(round(shape(word) * 1000, 6), plain)
                self.assertEqual(
                    round(shape(word, False, True) * 1000, 6), ligated
                )

    def test_kerning_takes_the_glyphs_after_the_ligatures(self):
        # fluffy kerns +40/1000 em as letters, not at all as ligatures.
        shape = metrics.shaper(LIBERTINUS)
        self.assertEqual(round(shape("fluffy", True) * 1000, 6), 2280)
        self.assertEqual(round(shape("fluffy", True, True) * 1000, 6), 2168)
        self.assertEqual(round(shape("FA1", True, True) * 1000, 6), 1586)


class Kerning(unittest.TestCase):
    def written(self, data):
        """`data` in a font file that the test removes, and its path."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = Path(folder.name) / "legacy.ttf"
        path.write_bytes(data)
        return str(path)

    def test_libertinus_kerns_the_pairs_typst_and_chrome_apply(self):
        # The pairs before T118's note marks (t115-foot FA1, case-t TA1),
        # in 1/1000 em, and a pair that opens up.
        kern = metrics.kerning(LIBERTINUS)
        self.assertEqual(round(kern("F", "A") * 1000, 6), -59)
        self.assertEqual(round(kern("T", "A") * 1000, 6), -49)
        self.assertEqual(round(kern("o", "d") * 1000, 6), 7)

    def test_labels_and_letters_without_a_pair_are_not_kerned(self):
        # A note's number and a list's or the bibliography's label, whose
        # widths the harness models, have no pair in the built-in font.
        kern = metrics.kerning(LIBERTINUS)
        for pair in ["12", "[1", "1]", "1.", "EF", "FH", "A "]:
            self.assertEqual(kern(*pair), 0, pair)
        self.assertEqual(kern("F", chr(0x10FFFD)), 0)

    def test_extension_lookups_and_both_pair_formats(self):
        # Source Sans 3 keeps its pairs behind extension lookups: a glyph
        # pair (format 1) and a class pair (format 2).
        kern = metrics.kerning(str(FONTS / "SourceSans3-Regular.ttf"))
        self.assertEqual(round(kern("x", ",") * 1000, 6), 7)
        self.assertEqual(round(kern("L", "T") * 1000, 6), -120)
        self.assertEqual(round(kern("T", ".") * 1000, 6), -106)

    def test_a_character_the_face_lacks(self):
        shape = metrics.shaper(LIBERTINUS)
        self.assertIsNone(shape("a" + chr(0x10FFFD), True, True))

    def test_a_monospaced_font_has_no_pairs(self):
        kern = metrics.kerning(str(VENDOR / "DejaVuSansMono.ttf"))
        self.assertEqual(kern("A", "V"), 0)
        self.assertEqual(kern("T", "A"), 0)

    def test_a_legacy_kern_table_without_gpos(self):
        kern = metrics.kerning(self.written(
            legacy_font({("A", "V"): -80, ("V", "A"): -70})
        ))
        self.assertEqual(kern("A", "V"), -0.08)
        self.assertEqual(kern("V", "A"), -0.07)
        self.assertEqual(kern("A", "A"), 0)
        self.assertEqual(kern("a", "v"), 0)

    def test_a_cross_stream_legacy_subtable_is_left_out(self):
        path = self.written(legacy_font({("A", "V"): -80}, coverage=0))
        self.assertEqual(metrics.kerning(path)("A", "V"), 0)


if __name__ == "__main__":
    unittest.main()
