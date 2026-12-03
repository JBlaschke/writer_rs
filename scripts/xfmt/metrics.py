"""Print the line metrics of font files: units per em, hhea, typo and win
metrics, and Word's single line s and ascent A in em (design.md §7.4).
usage: metrics.py <font.ttf|otf|ttc> [...]

s and A follow src/docx/lines.rs (`sfnt_line_metrics`): s is (winAscent +
winDescent + max(0, hhea lineGap - (winAscent + winDescent - hhea ascender -
|hhea descender|))) / unitsPerEm, or the hhea ascender, descender and line
gap without an OS/2 table; A is s less the hhea descender."""
import os
import re
import struct
import sys

# s and A of families whose files may be missing on the machine, from R12
# §2.1 and R13 §0.3. Calibri's A is computed from the font tables, not
# measured (R13 §6.4); so are Consolas's (Consola.ttf, which comes with
# Microsoft Word on macOS: win 1884 + 514, hhea descender 527, gap 350).
KNOWN = {
    "source sans 3": (1.424, 1.024),
    "libertinus serif": (1.14, 0.894),
    "dejavu sans mono": (2384 / 2048, 1901 / 2048),
    "calibri": (2500 / 2048, 1950 / 2048),
    "consolas": (2398 / 2048, 1871 / 2048),
}


def tables(data, start):
    count = struct.unpack(">H", data[start + 4:start + 6])[0]
    found = {}
    for index in range(count):
        at = start + 12 + 16 * index
        tag, _, offset, length = struct.unpack(">4sIII", data[at:at + 16])
        found[tag.decode("latin1")] = (offset, length)
    return found


def family_names(data, table):
    """The typographic family (name 16) and the family (name 1), each once,
    in that order: Typst and CSS name a face's family by name 16 ("Source
    Sans 3"), Word by name 1 ("Source Sans 3 SemiBold", T117)."""
    if "name" not in table:
        return []
    base = table["name"][0]
    count, strings = struct.unpack(">HH", data[base + 2:base + 6])
    names = {}
    for index in range(count):
        at = base + 6 + 12 * index
        platform, encoding, _, name, length, offset = struct.unpack(
            ">HHHHHH", data[at:at + 12]
        )
        if name not in (1, 16):
            continue
        raw = data[base + strings + offset:base + strings + offset + length]
        if platform in (0, 3):
            text = raw.decode("utf-16-be", "replace")
        elif platform == 1 and encoding == 0:
            text = raw.decode("mac_roman", "replace")
        else:
            continue
        names.setdefault(name, text)
    return list(dict.fromkeys(
        text for text in (names.get(16), names.get(1)) if text
    ))


def family(data, table):
    """The typographic family (name 16), else the family (name 1)."""
    found = family_names(data, table)
    return found[0] if found else None


def read(path, index=0):
    """The metrics of face `index` in the font file at `path`, as a dict."""
    with open(path, "rb") as handle:
        data = handle.read()
    start = 0
    if data[:4] == b"ttcf":
        start = struct.unpack(">I", data[12 + 4 * index:16 + 4 * index])[0]
    table = tables(data, start)
    head = table["head"][0]
    units = struct.unpack(">H", data[head + 18:head + 20])[0]
    at = table["hhea"][0]
    ascent, descent, gap = struct.unpack(">hhh", data[at + 4:at + 10])
    result = {
        "family": family(data, table), "units": units,
        "hhea": (ascent, descent, gap),
    }
    descent = -descent
    height = ascent + descent + max(gap, 0)
    if "OS/2" in table:
        at = table["OS/2"][0]
        selection = struct.unpack(">H", data[at + 62:at + 64])[0]
        typo = struct.unpack(">hhh", data[at + 68:at + 74])
        win = struct.unpack(">HH", data[at + 74:at + 78])
        windows = sum(win)
        height = windows + max(0, max(gap, 0) - (windows - ascent - descent))
        result.update(
            typo=typo, win=win, use_typo=bool(selection & 128)
        )
    result["single"] = height / units
    result["ascent"] = (height - descent) / units
    return result


FONT_DIRS = (
    "~/Library/Fonts", "/Library/Fonts", "/System/Library/Fonts",
    "/System/Library/Fonts/Supplemental",
    "/Applications/Microsoft Word.app/Contents/Resources/DFonts",
    "/usr/share/fonts", "~/.local/share/fonts", "~/.fonts",
    "C:/Windows/Fonts",
)
STYLED = re.compile(
    r"bold|italic|light|black|medium|semi|extra|thin|heavy"
    r"|condensed|narrow|oblique|[a-z]b\.|[a-z][iz]\.",
    re.I
)


def family_of(path):
    """The family name of the first face in a font file, reading only its
    table directory and name table."""
    found = families_of(path)
    return found[0] if found else None


def families_of(path):
    """The family names of the first face in a font file (`family_names`),
    reading only its table directory and name table."""
    with open(path, "rb") as handle:
        head = handle.read(12)
        start = 0
        if head[:4] == b"ttcf":
            start = struct.unpack(">I", handle.read(4))[0]
            handle.seek(start)
            head = handle.read(12)
        count = struct.unpack(">H", head[4:6])[0]
        directory = handle.read(16 * count)
        for index in range(count):
            tag, _, offset, length = struct.unpack(
                ">4sIII", directory[16 * index:16 * index + 16]
            )
            if tag == b"name":
                handle.seek(offset)
                name = handle.read(length)
                return family_names(name, {"name": (0, length)})
    return []


def styled(path):
    """Whether a font file's name marks a weight or a style."""
    return bool(STYLED.search(os.path.basename(path)))


def files(names, dirs=()):
    """The font file of each family in `names` (lower case): the first file
    of that family, by name 16 or name 1 (`family_names`), under `dirs` and
    then FONT_DIRS, preferring a file whose name marks no weight or style.
    Families found nowhere are left out."""
    wanted = {name.lower() for name in names}
    found = {}
    for root in [*dirs, *FONT_DIRS]:
        root = os.path.expanduser(root)
        if not wanted - found.keys() or not os.path.isdir(root):
            continue
        paths = []
        for folder, _, names_here in os.walk(root):
            paths += [
                os.path.join(folder, name) for name in names_here
                if name.lower().endswith((".ttf", ".otf", ".ttc"))
            ]
        paths.sort(key=lambda path: (styled(path), path))
        for path in paths:
            try:
                names_of = [name.lower() for name in families_of(path)]
            except (OSError, struct.error):
                continue
            for name in names_of:
                if name in wanted and name not in found:
                    found[name] = path
    return found


def lookup(names, dirs=()):
    """s and A for each family in `names` (lower case): from its font file
    (`files`), else from KNOWN. Families found nowhere are left out."""
    wanted = {name.lower() for name in names}
    found = {}
    for name, path in files(wanted, dirs).items():
        metrics = read(path)
        found[name] = (metrics["single"], metrics["ascent"])
    for name in wanted - found.keys():
        if name in KNOWN:
            found[name] = KNOWN[name]
    return found


def face(path, index=0):
    """The bytes of the font file at `path` and the table directory of its
    face `index`."""
    with open(path, "rb") as handle:
        data = handle.read()
    start = 0
    if data[:4] == b"ttcf":
        start = struct.unpack(">I", data[12 + 4 * index:16 + 4 * index])[0]
    return data, tables(data, start)


def u16(data, at):
    return struct.unpack(">H", data[at:at + 2])[0]


def s16(data, at):
    return struct.unpack(">h", data[at:at + 2])[0]


def glyph_ids(data, table):
    """Each character's glyph id, {character: id}, from the Unicode cmap
    (format 12, else format 4) of a face's tables (`face`)."""
    base = table["cmap"][0]
    subtables = {}
    for number in range(u16(data, base + 2)):
        platform, encoding, offset = struct.unpack(
            ">HHI", data[base + 4 + 8 * number:base + 12 + 8 * number]
        )
        kind = u16(data, base + offset)
        if platform == 0 or (platform == 3 and encoding in (1, 10)):
            subtables.setdefault(kind, base + offset)
    found = {}
    if 12 in subtables:
        at = subtables[12]
        groups = struct.unpack(">I", data[at + 12:at + 16])[0]
        for number in range(groups):
            first, last, glyph = struct.unpack(
                ">III", data[at + 16 + 12 * number:at + 28 + 12 * number]
            )
            for code in range(first, min(last, 0x2FFFF) + 1):
                found[chr(code)] = glyph + code - first
    elif 4 in subtables:
        at = subtables[4]
        segments = u16(data, at + 6) // 2

        def word(array, number):
            # endCode, then a reserved word, startCode, idDelta and
            # idRangeOffset, each `segments` words long.
            where = at + 14 + 2 * segments * array + 2 * number
            where += 2 if array else 0
            return u16(data, where), where

        for number in range(segments):
            last = word(0, number)[0]
            first = word(1, number)[0]
            delta = word(2, number)[0]
            offset, where = word(3, number)
            for code in range(first, last + 1):
                if code == 0xFFFF:
                    continue
                glyph = (code + delta) & 0xFFFF
                if offset:
                    glyph = u16(data, where + offset + 2 * (code - first))
                    glyph = (glyph + delta) & 0xFFFF if glyph else 0
                found[chr(code)] = glyph
    return found


def advances(path, index=0):
    """Each character's advance width in em, {character: em}, from the
    Unicode cmap (format 12, else format 4) and the hmtx table of face
    `index` in the font file at `path`. Kerning is left out (`kerning`)."""
    data, table = face(path, index)
    units = u16(data, table["head"][0] + 18)
    count = u16(data, table["hhea"][0] + 34)
    hmtx = table["hmtx"][0]

    def advance(glyph):
        return u16(data, hmtx + 4 * min(glyph, count - 1)) / units

    return {
        char: advance(glyph)
        for char, glyph in glyph_ids(data, table).items()
    }


# Kerning (T118): the pairs that Typst and Chrome apply, and Word where
# `w:kern` asks for it. GPOS (OpenType's glyph positioning) and the legacy
# `kern` table are read with the standard library alone.

def coverage(data, at):
    """A coverage table's glyphs, {glyph: coverage index}."""
    found = {}
    if u16(data, at) == 1:
        for number in range(u16(data, at + 2)):
            found[u16(data, at + 4 + 2 * number)] = number
        return found
    for number in range(u16(data, at + 2)):
        first, last, index = struct.unpack(
            ">HHH", data[at + 4 + 6 * number:at + 10 + 6 * number]
        )
        for glyph in range(first, last + 1):
            found[glyph] = index + glyph - first
    return found


def classes(data, at):
    """A class definition table, {glyph: class}; a glyph it does not list
    is in class 0."""
    found = {}
    if u16(data, at) == 1:
        first = u16(data, at + 2)
        for number in range(u16(data, at + 4)):
            found[first + number] = u16(data, at + 6 + 2 * number)
        return found
    for number in range(u16(data, at + 2)):
        first, last, value = struct.unpack(
            ">HHH", data[at + 4 + 6 * number:at + 10 + 6 * number]
        )
        for glyph in range(first, last + 1):
            found[glyph] = value
    return found


def value_size(fmt):
    """The bytes of a value record of format `fmt`."""
    return 2 * bin(fmt & 0xFF).count("1")


def x_advance(data, at, fmt):
    """The XAdvance of the value record of format `fmt` at `at`, 0 when the
    format has none."""
    if not fmt & 0x4:
        return 0
    return s16(data, at + 2 * bin(fmt & 0x3).count("1"))


def pair_subtable(data, at):
    """A function (first, second) -> the XAdvance of the first glyph's
    value record, in font units, of the pair adjustment subtable (format 1,
    glyph pairs, or format 2, class pairs) at `at`, or None where the
    subtable does not apply to the pair, so that the lookup's next one
    may."""
    fmt = u16(data, at)
    covered = coverage(data, at + u16(data, at + 2))
    first_format, second_format = u16(data, at + 4), u16(data, at + 6)
    record = value_size(first_format) + value_size(second_format)
    if fmt == 1:
        sets = {}

        def pair(first, second):
            index = covered.get(first)
            if index is None:
                return None
            if index not in sets:
                where = at + u16(data, at + 10 + 2 * index)
                sets[index] = {
                    u16(data, rec): x_advance(data, rec + 2, first_format)
                    for rec in (
                        where + 2 + (2 + record) * number
                        for number in range(u16(data, where))
                    )
                }
            return sets[index].get(second)

        return pair
    first_classes = classes(data, at + u16(data, at + 8))
    second_classes = classes(data, at + u16(data, at + 10))
    second_count = u16(data, at + 14)

    def pair(first, second):
        if first not in covered:
            return None
        row = first_classes.get(first, 0) * second_count
        rec = at + 16 + (row + second_classes.get(second, 0)) * record
        return x_advance(data, rec, first_format)

    return pair


def feature_subtables(data, table, name, script, tag):
    """The subtables of each lookup of feature `tag` of the GPOS or GSUB
    table `name` in `script`'s default language system (else DFLT's), in
    lookup order: a list of lists of (lookup type, offset), an extension
    subtable (GPOS's type 9, GSUB's 7) resolved to its own."""
    if name not in table:
        return []
    base = table[name][0]
    extension = 9 if name == "GPOS" else 7
    scripts = base + u16(data, base + 4)
    features = base + u16(data, base + 6)
    lookups = base + u16(data, base + 8)
    found = {}
    for number in range(u16(data, scripts)):
        rec = scripts + 2 + 6 * number
        found[data[rec:rec + 4]] = scripts + u16(data, rec + 4)
    where = found.get(script) or found.get(b"DFLT")
    if where is None or not u16(data, where):
        return []
    system = where + u16(data, where)
    indices = set()
    for number in range(u16(data, system + 4)):
        rec = features + 2 + 6 * u16(data, system + 6 + 2 * number)
        if data[rec:rec + 4] != tag:
            continue
        feature = features + u16(data, rec + 4)
        for step in range(u16(data, feature + 2)):
            indices.add(u16(data, feature + 4 + 2 * step))
    result = []
    for index in sorted(indices):
        lookup = lookups + u16(data, lookups + 2 + 2 * index)
        kind = u16(data, lookup)
        subtables = []
        for number in range(u16(data, lookup + 4)):
            sub = lookup + u16(data, lookup + 6 + 2 * number)
            sub_kind = kind
            if kind == extension:
                # An extension subtable: its lookup type and a 32-bit
                # offset to the real subtable.
                sub_kind = u16(data, sub + 2)
                sub += struct.unpack(">I", data[sub + 4:sub + 8])[0]
            subtables.append((sub_kind, sub))
        result.append(subtables)
    return result


def kern_lookups(data, table, script):
    """The pair adjustment subtables of each lookup of the GPOS `kern`
    feature in `script`'s default language system (else DFLT's), in lookup
    order: a list of lists of `pair_subtable` functions."""
    return [
        [pair_subtable(data, at) for kind, at in subtables if kind == 2]
        for subtables in feature_subtables(data, table, "GPOS", script, b"kern")
    ]


def legacy_kern(data, table):
    """The pairs of a legacy `kern` table's first subtable when it is a
    horizontal format 0 one, {(first, second): font units}."""
    if "kern" not in table:
        return {}
    at = table["kern"][0]
    if u16(data, at) != 0 or not u16(data, at + 2):
        return {}
    sub = at + 4
    flags = u16(data, sub + 4)
    if flags >> 8 != 0 or not flags & 1:
        return {}
    return {
        (u16(data, rec), u16(data, rec + 2)): s16(data, rec + 4)
        for rec in (
            sub + 14 + 6 * number for number in range(u16(data, sub + 6))
        )
    }


def glyph_kerning(data, table, script):
    """A function (glyph, glyph) -> the pair's kerning in font units, as
    `kerning` sums it."""
    lookups = kern_lookups(data, table, script)
    legacy = {} if lookups else legacy_kern(data, table)

    def kern(left, right):
        total = legacy.get((left, right), 0)
        for subtables in lookups:
            for pair in subtables:
                value = pair(left, right)
                if value is not None:
                    total += value
                    break
        return total

    return kern


# Ligatures (T118): the standard ligatures (GSUB `liga`) that Typst and
# Chrome form, and Word under `w14:ligatures`.

def ligature_subtable(data, at):
    """A ligature substitution subtable's ligatures, {first glyph: [(the
    other components, ligature glyph)]}, each glyph's in the font's order
    of preference."""
    covered = coverage(data, at + u16(data, at + 2))
    found = {}
    for glyph, index in covered.items():
        where = at + u16(data, at + 6 + 2 * index)
        entries = []
        for number in range(u16(data, where)):
            rec = where + u16(data, where + 2 + 2 * number)
            count = u16(data, rec + 2)
            others = tuple(
                u16(data, rec + 4 + 2 * step) for step in range(count - 1)
            )
            entries.append((others, u16(data, rec)))
        found[glyph] = entries
    return found


def ligatures(data, table, script):
    """The standard ligatures of the GSUB `liga` feature in `script`'s
    default language system (else DFLT's): for each lookup, in lookup
    order, its subtables' `ligature_subtable`s."""
    return [
        [ligature_subtable(data, at) for kind, at in subtables if kind == 4]
        for subtables in feature_subtables(data, table, "GSUB", script, b"liga")
    ]


def ligated(glyphs, lookups):
    """`glyphs` with `lookups`' ligatures (`ligatures`) formed, each lookup
    over the whole sequence in turn, as OpenType applies them."""
    for subtables in lookups:
        out = []
        at = 0
        while at < len(glyphs):
            # The first subtable that forms a ligature here applies.
            formed = None
            for subtable in subtables:
                for others, ligature in subtable.get(glyphs[at], ()):
                    if tuple(glyphs[at + 1:at + 1 + len(others)]) == others:
                        formed = (ligature, len(others) + 1)
                        break
                if formed is not None:
                    break
            if formed is None:
                out.append(glyphs[at])
                at += 1
            else:
                out.append(formed[0])
                at += formed[1]
        glyphs = out
    return glyphs


def shaper(path, index=0, script=b"latn"):
    """A function (text, kerned, ligated) -> the width in em of `text` set
    as one run in face `index` of the font file at `path`, or None where
    the face lacks a character: its glyphs' advances, after the standard
    ligatures (`ligatures`) when `ligated`, plus the kerning pairs between
    those glyphs (`glyph_kerning`) when `kerned`."""
    data, table = face(path, index)
    units = u16(data, table["head"][0] + 18)
    count = u16(data, table["hhea"][0] + 34)
    hmtx = table["hmtx"][0]
    glyphs = glyph_ids(data, table)
    kern = glyph_kerning(data, table, script)
    lookups = ligatures(data, table, script)

    def advance(glyph):
        return u16(data, hmtx + 4 * min(glyph, count - 1))

    def shape(text, kerned=False, ligate=False):
        ids = [glyphs.get(char) for char in text]
        if None in ids:
            return None
        if ligate:
            ids = ligated(ids, lookups)
        width = sum(advance(glyph) for glyph in ids)
        if kerned:
            width += sum(kern(a, b) for a, b in zip(ids, ids[1:]))
        return width / units

    return shape


def kerning(path, index=0, script=b"latn"):
    """A function (character, character) -> the pair's kerning in em, as
    Typst and Chrome apply it: the sum over the lookups of the GPOS `kern`
    feature (`kern_lookups`) of the first subtable's adjustment that applies
    to the pair, else, in a font without them, a legacy `kern` table's
    pair; 0 for a pair the font does not kern or a character it lacks."""
    data, table = face(path, index)
    units = u16(data, table["head"][0] + 18)
    glyphs = glyph_ids(data, table)
    pairs = glyph_kerning(data, table, script)
    cache = {}

    def kern(first, second):
        if (first, second) in cache:
            return cache[first, second]
        left, right = glyphs.get(first), glyphs.get(second)
        total = 0
        if left is not None and right is not None:
            total = pairs(left, right)
        cache[first, second] = total / units
        return cache[first, second]

    return kern


if __name__ == "__main__":
    for path in sys.argv[1:]:
        m = read(path)
        extra = ""
        if "win" in m:
            extra = (
                f" typo {m['typo'][0]} {m['typo'][1]} {m['typo'][2]}"
                f" win {m['win'][0]} {m['win'][1]}"
                f" useTypo {m['use_typo']}"
            )
        print(
            f"{path.split('/')[-1]}: {m['family']!r} upm {m['units']}"
            f" hhea {m['hhea'][0]} {m['hhea'][1]} {m['hhea'][2]}{extra}"
            f" s={m['single']:.4f} A={m['ascent']:.4f}"
        )
