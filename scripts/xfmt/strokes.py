"""List the horizontal strokes of a PDF's pages: page, y (pt from the top
of the page), the stroke's left and right ends, its width and its colour.
usage: strokes.py <a.pdf> [...]

The page tree and each page's content streams are read from the file
(uncompressed or FlateDecode; no object streams, no form XObjects), and
the streams are run through a small interpreter of PDF's graphics state
(q, Q, cm), stroke state (w and the stroking colour) and path operators
(m, l, h, re, the curves and the painting operators). A stroked segment
whose ends lie at the same height on the page is a horizontal stroke. T115
reads the footnote separator with it (docs/dev/xfmt-harness.md)."""
import re
import sys
import zlib

HEADER = re.compile(rb"(\d+)\s+(\d+)\s+obj\b")
REF = re.compile(rb"(\d+)\s+\d+\s+R")
TOKEN = re.compile(
    rb"\((?:\\.|[^\\()]|\((?:\\.|[^\\()])*\))*\)"  # a literal string
    rb"|<<|>>"
    rb"|<[0-9A-Fa-f\s]*>"  # a hex string
    rb"|/[^\s/\[\]()<>{}%]*"  # a name
    rb"|[\[\]{}]"
    rb"|[-+]?(?:\d+\.?\d*|\.\d+)"  # a number
    rb"|%[^\r\n]*"  # a comment
    rb"|[^\s/\[\]()<>{}%]+"  # an operator
)
NUMBER = re.compile(rb"[-+]?(?:\d+\.?\d*|\.\d+)$")
PAINT = {
    b"S": (True, False), b"s": (True, True), b"B": (True, False),
    b"B*": (True, False), b"b": (True, True), b"b*": (True, True),
    b"f": (False, False), b"F": (False, False), b"f*": (False, False),
    b"n": (False, False),
}


def dictionary(data, start):
    """The bytes of the dictionary that opens at `start` (`<<`), up to its
    matching `>>`."""
    depth = 0
    for match in re.finditer(rb"<<|>>", data[start:]):
        depth += 1 if match.group() == b"<<" else -1
        if depth == 0:
            return data[start:start + match.end()]
    return data[start:]


def objects(data):
    """{number: (dictionary bytes, stream bytes or None)} of the file's
    objects; a later definition of a number replaces an earlier one."""
    found = {}
    for match in HEADER.finditer(data):
        at = match.end()
        while data[at:at + 1].isspace():
            at += 1
        if data[at:at + 2] != b"<<":
            continue
        head = dictionary(data, at)
        stream = None
        rest = at + len(head)
        opening = re.match(rb"\s*stream\r?\n", data[rest:rest + 20])
        if opening:
            begin = rest + opening.end()
            length = re.search(rb"/Length\s+(\d+)(?!\s+\d+\s+R)", head)
            end = begin + int(length.group(1)) if length else None
            if end is None or data[end:end + 30].find(b"endstream") < 0:
                end = data.find(b"endstream", begin)
            stream = data[begin:end]
            if b"/FlateDecode" in head:
                try:
                    stream = zlib.decompress(stream)
                except zlib.error:
                    stream = None
        found[int(match.group(1))] = (head, stream)
    return found


def value(head, key):
    """The bytes after `/key` in a dictionary, to its next key at the same
    level (roughly: enough for refs, arrays of refs and numbers)."""
    match = re.search(
        rb"/" + key + rb"(?![A-Za-z])\s*(\[[^\]]*\]|[^/>]*)", head
    )
    return match.group(1) if match else None


def pages(data):
    """The pages in order: (height in pt, content stream bytes)."""
    found = objects(data)
    roots = [
        number for number, (head, _) in found.items()
        if re.search(rb"/Type\s*/Pages\b", head)
        and value(head, b"Parent") is None
    ]
    result = []

    def walk(number, box):
        head, _ = found.get(number, (b"", None))
        own = value(head, b"MediaBox")
        if own:
            box = [float(x) for x in re.findall(rb"[-+]?[\d.]+", own)]
        if re.search(rb"/Type\s*/Pages\b", head):
            for kid in REF.findall(value(head, b"Kids") or b""):
                walk(int(kid), box)
            return
        streams = []
        for ref in REF.findall(value(head, b"Contents") or b""):
            stream = found.get(int(ref), (b"", None))[1]
            if stream is not None:
                streams.append(stream)
        height = box[3] - box[1] if box else 0.0
        result.append((height, box[1] if box else 0.0, b"\n".join(streams)))

    for root in roots:
        walk(root, None)
    return result


def multiply(m, n):
    """The matrix m × n of PDF's [a b c d e f] form."""
    a, b, c, d, e, f = m
    p, q, r, s, t, u = n
    return (
        a * p + b * r, a * q + b * s, c * p + d * r, c * q + d * s,
        e * p + f * r + t, e * q + f * s + u
    )


def colour(values):
    """A stroking colour's operands as #rrggbb (gray, RGB or CMYK)."""
    if len(values) == 1:
        values = values * 3
    elif len(values) == 4:
        c, m, y, k = values
        values = [(1 - c) * (1 - k), (1 - m) * (1 - k), (1 - y) * (1 - k)]
    elif len(values) != 3:
        return None
    return "#" + "".join(f"{round(255 * v):02x}" for v in values)


def segments(content):
    """The stroked straight segments of a content stream: ((x0, y0), (x1,
    y1), width, colour, rect) in default user space."""
    ctm = (1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
    width = 1.0
    stroke = "#000000"
    stack = []
    operands = []
    path = []
    start = current = None
    found = []

    def point(x, y):
        a, b, c, d, e, f = ctm
        return (a * x + c * y + e, b * x + d * y + f)

    for token in TOKEN.findall(content):
        if NUMBER.match(token):
            operands.append(float(token))
            continue
        if token[:1] in b"(</[]{%" or token in (b">>",):
            operands.append(token)
            continue
        numbers = [x for x in operands if isinstance(x, float)]
        if token == b"q":
            stack.append((ctm, width, stroke))
        elif token == b"Q" and stack:
            ctm, width, stroke = stack.pop()
        elif token == b"cm" and len(numbers) >= 6:
            ctm = multiply(tuple(numbers[-6:]), ctm)
        elif token == b"w" and numbers:
            width = numbers[-1]
        elif token in (b"RG", b"G", b"K", b"SC", b"SCN") and numbers:
            stroke = colour(numbers) or stroke
        elif token == b"m" and len(numbers) >= 2:
            start = current = point(*numbers[-2:])
        elif token == b"l" and len(numbers) >= 2 and current is not None:
            end = point(*numbers[-2:])
            path.append((current, end, False))
            current = end
        elif token in (b"c", b"v", b"y") and len(numbers) >= 4:
            current = point(*numbers[-2:])
        elif token == b"h" and current is not None and start is not None:
            path.append((current, start, False))
            current = start
        elif token == b"re" and len(numbers) >= 4:
            x, y, w, h = numbers[-4:]
            corners = [point(x, y), point(x + w, y), point(x + w, y + h),
                       point(x, y + h)]
            for index in range(4):
                path.append((corners[index], corners[(index + 1) % 4], True))
            start = current = corners[0]
        elif token in PAINT:
            stroked, closing = PAINT[token]
            if closing and current is not None and start is not None:
                path.append((current, start, False))
            if stroked:
                a, b, c, d, _, _ = ctm
                scale = abs(a * d - b * c) ** 0.5
                for begin, end, rect in path:
                    found.append((begin, end, width * scale, stroke, rect))
            path = []
            start = current = None
        operands = []
    return found


def horizontal(pdf):
    """Every horizontal stroke: dicts with `page` (from 1), `y` (pt from the
    top of the page), `x0` < `x1`, `width`, `color` and `rect` (an edge of
    a stroked rectangle), sorted by page and y."""
    data = open(pdf, "rb").read()
    found = []
    for number, (height, bottom, content) in enumerate(pages(data), 1):
        for (x0, y0), (x1, y1), width, color, rect in segments(content):
            if abs(y0 - y1) > 0.01 or abs(x1 - x0) <= 0.01:
                continue
            found.append({
                "page": number, "y": height - (y0 - bottom),
                "x0": min(x0, x1), "x1": max(x0, x1), "width": width,
                "color": color, "rect": rect,
            })
    return sorted(found, key=lambda stroke: (stroke["page"], stroke["y"]))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        for stroke in horizontal(path):
            kind = " rect" if stroke["rect"] else ""
            print(
                f"p{stroke['page']} y {stroke['y']:8.2f} x {stroke['x0']:7.2f}"
                f" to {stroke['x1']:7.2f} ({stroke['x1'] - stroke['x0']:.2f})"
                f" width {stroke['width']:.2f} {stroke['color']}{kind}"
            )
