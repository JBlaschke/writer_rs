"""T118's page reader: Word's window captures (wordx.py's c and r
captures) stitched into whole pages, and a PDF rendered by Ghostscript at
the same scale, read alike: the text lines (bands of inked rows) and, per
line, the runs of inked columns (segments), in pt from the page's top and
left edges.

The captures here came from a 1x display (wordx.py's `scale` 1): at
500 % a pixel is 0.2 pt, the page's outline is 1 px of grey 191 on its
outermost pixels and the window shows 380 pt of the page's 595.3, so the
left part comes from the c captures (scrolled fully left, placed by the
left outline; a capture without it, such as an RTL document's first, is
placed by matching it with its r capture) and the right part from the r
captures (scrolled fully right, placed by the right outline). Captures
are placed vertically by the expected scroll (8 small scrolls of 12 pt),
each shift checked against the ink profile of the rows the pair shares;
page tops come from the top outline in the r captures.

  sheet.py <wordx out> [<pdf> ...]   prints each page's lines and
  segments (Word, then each PDF)."""
import hashlib
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "tools"))
import wordcap  # noqa: E402

CLICK = 12.0
PAGE_W = 595.3
PAGE_H = 841.9
OUTLINE = 191


class Grey:
    def __init__(self, width, height, raw):
        self.width, self.height, self.raw = width, height, raw

    @classmethod
    def load(cls, path):
        return cls(*wordcap.load(str(path)))

    def __call__(self, x, y):
        return self.raw[y * self.width + x]

    def row(self, y, x0, x1):
        return self.raw[y * self.width + x0:y * self.width + x1]


def table(paper, level):
    """bytes.translate table: 1 where a grey is `level` from paper."""
    return bytes(1 if abs(v - paper) > level else 0 for v in range(256))


class Sheet:
    """Word's pages from one reading's captures."""

    def __init__(self, out):
        self.out = pathlib.Path(out)
        self.params = json.loads((self.out / "params.json").read_text())
        self.per_pt = self.params["zoom"] / 100 * self.params["scale"]
        self.scale = self.params["scale"]
        self.lefts = self.shots("c")
        self.rights = self.shots("r")
        image = self.rights[0] if self.rights else self.lefts[0]
        self.view = (150 * self.scale, image.height - 50 * self.scale)
        middle = image.height // 2
        # The canvas left of the page in a c capture scrolled fully left
        # (the first may be scrolled elsewhere).
        self.canvas = self.lefts[min(1, len(self.lefts) - 1)](5, middle)
        self.paper = None
        self.width_px = round(PAGE_W * self.per_pt)
        self.redge = [self.right_outline(shot) for shot in self.rights]
        if self.rights:
            edge = self.redge[0]
            self.paper = image(edge - 40, middle)
        self.ledge = [self.left_outline(shot) for shot in self.lefts]
        if self.paper is None:
            self.paper = self.lefts[0](self.ledge[0] + 40, middle)
        self.ink = table(self.paper, 60)
        self.offsets = self.place()
        self.tops = self.page_tops()
        for k, edge in enumerate(self.ledge):
            if edge is None and self.rights:
                self.ledge[k] = self.match_left(k)

    def shots(self, prefix):
        paths = sorted(
            (p for p in self.out.glob(f"{prefix}*.png")
             if p.stem[1:].isdigit()),
            key=lambda p: int(p.stem[1:])
        )
        return [Grey.load(p) for p in paths]

    def right_outline(self, shot):
        for y in range(shot.height // 2, shot.height // 2 + 200, 20):
            for x in range(shot.width - 20, 0, -1):
                if abs(shot(x, y) - OUTLINE) <= 12 \
                        and abs(shot(x + 1, y) - shot(x + 4, y)) <= 4:
                    return x
        return None

    def left_outline(self, shot):
        middle = shot.height // 2
        for y in range(middle, middle + 200, 20):
            for x in range(2, 400):
                if abs(shot(x, y) - OUTLINE) <= 12 \
                        and abs(shot(x - 1, y) - self.canvas) <= 6:
                    return x
        return None

    def profile(self, shot, x0, x1):
        return [
            shot.row(y, x0, x1).translate(self.ink).count(1)
            for y in range(shot.height)
        ]

    def place(self):
        """Each capture's offset (px) from the first: the expected
        scroll, or for a pair that does not match there (the last
        captures, which Word stops short at the document's end) the
        best shift found."""
        shots = self.rights or self.lefts
        x0, x1 = 300, shots[0].width - 120
        profiles = [self.profile(shot, x0, x1) for shot in shots]
        step = round(self.params["step"] * CLICK * self.per_pt)
        lo, hi = self.view[0] + 4, self.view[1] - 4
        offsets = [0]
        self.shifts = []

        def error(k, shift):
            rows = [y for y in range(lo, hi) if lo <= y + shift < hi]
            if len(rows) < 40:
                return None
            ink = sum(profiles[k][y] for y in rows)
            if ink < 200:
                return None
            return sum(
                abs(profiles[k - 1][y + shift] - profiles[k][y])
                for y in rows
            ) / len(rows)

        for k in range(1, len(shots)):
            near = {
                s: e for s in range(step - 3, step + 4)
                if (e := error(k, s)) is not None
            }
            best = step
            if near:
                best = min(near, key=near.get)
                # Whole scrolls (T115): the expected shift unless it
                # matches clearly worse than the best near it.
                if step in near and near[step] <= 1.5 * near[best] + 0.5:
                    best = step
                if near[best] > 2:
                    wide = {
                        s: e for s in range(0, step + 4)
                        if (e := error(k, s)) is not None
                    }
                    best = min(wide, key=wide.get)
            self.shifts.append(best)
            offsets.append(offsets[-1] + best)
        return offsets

    def page_tops(self):
        """Page top outline rows (doc px), from the r captures' column 30
        px inside the right outline (or the c captures' inside the
        left)."""
        found = set()
        pairs = (
            [(s, e - 30) for s, e in zip(self.rights, self.redge)]
            if self.rights else
            [(s, e + 30) for s, e in zip(self.lefts, self.ledge)]
        )
        for k, (shot, col) in enumerate(pairs):
            for y in range(self.view[0] + 1, self.view[1]):
                if abs(shot(col, y) - OUTLINE) <= 14 \
                        and abs(shot(col, y - 1) - self.canvas) <= 6:
                    found.add(self.offsets[k] + y)
        tops = sorted(found)
        pages = {}
        pitch = round((PAGE_H + 10.9) * self.per_pt)
        first = tops[0]
        for top in tops:
            pages.setdefault(1 + round((top - first) / pitch), top)
        if 1 not in pages and 2 in pages:
            pages[1] = pages[2] - pitch
        self.pitch = pitch
        return pages

    def match_left(self, k):
        """A c capture without the left outline: its page column 0, from
        the shift that best matches its columns' ink counts with the r
        capture's (rows of the view)."""
        c, r = self.lefts[k], self.rights[k]
        edge = self.redge[k]
        y0, y1 = self.view[0] + 10, self.view[1] - 10

        def columns(shot):
            counts = [0] * shot.width
            for y in range(y0, y1):
                for x, v in enumerate(shot.row(y, 0, shot.width)):
                    if self.ink[v]:
                        counts[x] += 1
            return counts

        cc, rc = columns(c), columns(r)
        best = None
        for left in range(-2500, 80):
            diff = 0
            count = 0
            for col in range(max(0, left + 1), c.width - 30):
                at = edge - (self.width_px - 1 - (col - left))
                if 0 <= at < r.width - 30:
                    diff += abs(cc[col] - rc[at])
                    count += 1
            if count > 300 and (best is None or diff / count < best[0]):
                best = (diff / count, left)
        return best[1]

    def locate(self, page, y):
        """(capture, row) showing page y (pt), or None."""
        doc = self.tops[page] + y * self.per_pt
        for k, offset in enumerate(self.offsets):
            row = round(doc - offset)
            if self.view[0] + 3 <= row <= self.view[1] - 3:
                return k, row
        return None

    def pixel_row(self, page, y):
        """Page row at y (pt) as a list over page px 0..W-1 (None where
        no capture shows it)."""
        at = self.locate(page, y)
        if at is None:
            return None
        k, row = at
        values = [None] * self.width_px
        # The page's outline (1 px each side) is not ink: from 1 px in.
        if self.lefts:
            left = self.ledge[k]
            shot = self.lefts[k]
            for p in range(2, self.width_px - 2):
                col = left + p
                if 0 <= col < shot.width - 30:
                    values[p] = shot(col, row)
        if self.rights:
            edge = self.redge[k]
            shot = self.rights[k]
            for p in range(2, self.width_px - 2):
                if values[p] is not None:
                    continue
                col = edge - (self.width_px - 1 - p)
                if 0 <= col < shot.width:
                    values[p] = shot(col, row)
        return values

    def rows(self, page):
        """The page's rows (pt step 1/per_pt) as ink-count profiles."""
        result = []
        steps = int(PAGE_H * self.per_pt)
        for i in range(steps):
            y = i / self.per_pt
            values = self.pixel_row(page, y)
            result.append(values)
        return result


class Rendered:
    """A PDF page rendered by Ghostscript at the captures' scale (grey,
    dark ink on white)."""

    def __init__(self, pdf, page, per_pt, scratch):
        scratch = pathlib.Path(scratch)
        scratch.mkdir(parents=True, exist_ok=True)
        # Keyed on the PDF's path and change time, not its stem alone: two
        # builds' print.pdf share a stem.
        source = pathlib.Path(pdf).resolve()
        key = hashlib.sha1(
            f"{source}:{source.stat().st_mtime_ns}".encode()
        ).hexdigest()[:10]
        path = scratch / f"{source.stem}-{key}-{page}-{per_pt}.png"
        if not path.exists():
            subprocess.run([
                "gs", "-q", "-dNOPAUSE", "-dBATCH", "-sDEVICE=pnggray",
                f"-r{72 * per_pt}", f"-dFirstPage={page}",
                f"-dLastPage={page}", "-o", str(path), str(pdf)
            ], check=True, timeout=300)
        self.image = Grey.load(path)
        self.per_pt = per_pt
        self.paper = 255
        self.ink = table(255, 60)

    def pixel_row(self, y):
        row = round(y * self.per_pt)
        if not 0 <= row < self.image.height:
            return None
        return list(self.image.row(row, 0, self.image.width))


def lines_of(get_row, per_pt, paper, level=60, merge=2.0):
    """Bands of inked rows: [(y0, y1)] in pt, rows closer than `merge`
    pt joined."""
    inked = []
    steps = int(PAGE_H * per_pt)
    for i in range(steps):
        values = get_row(i / per_pt)
        count = 0
        if values is not None:
            count = sum(
                1 for v in values if v is not None and abs(v - paper) > level
            )
        inked.append(count)
    bands = []
    for i, count in enumerate(inked):
        if count:
            y = i / per_pt
            if bands and y - bands[-1][1] <= merge:
                bands[-1][1] = y + 1 / per_pt
            else:
                bands.append([y, y + 1 / per_pt])
    return bands, inked


def segments(get_row, per_pt, paper, y0, y1, level=60, gap=2.0):
    """Runs of inked columns in the band y0..y1 (pt), joined across gaps
    up to `gap` pt: [(x0, x1, peak)] with half-peak edges (pt)."""
    columns = None
    y = y0
    while y < y1:
        values = get_row(y)
        if values is not None:
            strength = [
                abs(v - paper) if v is not None else 0 for v in values
            ]
            if columns is None:
                columns = strength
            else:
                columns = [max(a, b) for a, b in zip(columns, strength)]
        y += 1 / per_pt
    if columns is None:
        return []
    runs = []
    for p, value in enumerate(columns):
        if value > level:
            if runs and (p - runs[-1][1]) / per_pt <= gap:
                runs[-1][1] = p
            else:
                runs.append([p, p])
    found = []
    for p0, p1 in runs:
        peak = max(columns[p0:p1 + 1])
        half = peak / 2
        left = p0
        while left > 0 and columns[left - 1] > half:
            left -= 1
        # Edge at the half-peak crossing, interpolated.
        a, b = columns[left - 1] if left else 0, columns[left]
        x0 = left - (b - half) / (b - a) if b != a and left else left
        right = p1
        while right + 1 < len(columns) and columns[right + 1] > half:
            right += 1
        a = columns[right]
        b = columns[right + 1] if right + 1 < len(columns) else 0
        x1 = right + 1 - (half - b) / (a - b) if a != b else right + 1
        found.append((x0 / per_pt, x1 / per_pt, peak))
    return found


def main():
    out = pathlib.Path(sys.argv[1])
    sheet = Sheet(out)
    print(
        "offsets", sheet.offsets, "tops", sheet.tops, "ledge", sheet.ledge,
        "redge", sheet.redge[:3], "paper", sheet.paper
    )


if __name__ == "__main__":
    main()
