"""The font files the harness measures a family by: Word names a face by
its legacy family, name 1 ("Source Sans 3 SemiBold"), where Typst and CSS
name its typographic family, name 16 (T117).

Run from the repository root:
    python3 -B -I -m unittest discover -s scripts/xfmt -p 'test_*.py'
"""
from pathlib import Path
import sys
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import metrics  # noqa: E402

FONTS = HERE.parents[1] / "tests" / "xfmt" / "r12" / "theme" / "assets"
FONTS = FONTS / "fonts"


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


if __name__ == "__main__":
    unittest.main()
