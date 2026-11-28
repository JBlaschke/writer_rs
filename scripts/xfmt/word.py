"""Word's baselines for a DOCX, computed from its XML by the model of
design.md §0.3 and R12 §2 (Word's figures marked (u) in R13); Word itself is
not run.

- A line is a box. An exact pitch h (`w:lineRule="exact"`) puts 0.8 h above
  the baseline and 0.2 h below. A multiple L = w:line / 240 of the single
  line (`auto`) makes the box L times the line's natural height, the largest
  A * size above the baseline plus the largest (s - A) * size below it over
  the line's runs, and puts min(1, L) of the ascent above the baseline.
  `atLeast` is modelled only where the pitch does not exceed the natural
  height (T103 measures the rest).
- Between two paragraphs the larger of the upper one's space after and the
  lower one's space before holds; `w:contextualSpacing` drops a space
  between two paragraphs of one style.
- The first line of the document sits its space before and its ascent below
  the top margin. A forced page break (`w:br w:type="page"`,
  `w:pageBreakBefore`) or a line whose box would cross the bottom margin
  starts a new page, where the first block loses its space before (R12
  §2.4). Widow control and keep rules are not modelled, nor a footer that
  reaches above the bottom margin, where Word ends the body (p10's Figure
  1 moves to page 2 in Word, T114's Word record; docs/dev/xfmt-harness.md).
- A line's runs are its text runs, the run of a line break that ends it,
  and, on the last line, the paragraph mark. A numbered paragraph's first
  line also holds its number's run: the paragraph mark's properties under
  the level's `w:rPr` (`word/numbering.xml`).
- A paragraph's top border (`w:pBdr/w:top`) adds its `w:space` (pt) and
  its width (`w:sz`, eighths of a point) above the first line, its bottom
  border the same below the last line, before the space after; at the top
  of a page, forced or not, the top border stays where the space before
  goes. Word's grouping of adjacent paragraphs with equal borders is not
  modelled (writer's code boxes alternate their borders so that Word
  never groups two of them).
- A paragraph that holds one inline picture (`wp:inline`) and no text, at
  an `auto` line rule, is one line whose box is the picture's height plus
  (L - 1) times the paragraph mark's natural height. T103 read 71.45 and
  73.35 pt for 72 pt images at L = 0.95 and 1.1 (docs/dev/word-record,
  readings C2 and D31); this gives 71.22 and 73.34. The line has no text
  to match.
- A table (T114) is laid out row by row, and nothing collapses at its
  edges (T103's T1 to T10, D26 to D29): the paragraph above keeps its
  whole space after, then the rule above the first row, each cell's top
  margin (`w:tblCellMar`, `w:tcMar`), its paragraphs' spaces before, line
  boxes and spaces after as in the body, its bottom margin; between two
  rows the rule between them; after the last row the bottom rule, then
  the next paragraph's whole space before. A rule adds its whole width
  (`w:sz` / 8; `w:space` does not apply to table borders): the cells'
  own borders (`w:tcBorders`, direct, else the style's `firstRow` or
  `lastRow` where `w:tblLook` turns it on) where any is given, else the
  table's (`w:tblBorders`: `top`, `insideH`, `bottom`), of its style
  chain (the default table style without `w:tblStyle`) and its own; the
  widest of those given at an edge. A row is as high as its highest cell;
  `w:vAlign` moves a lower cell's lines down. Lines of the row's cells
  whose boxes overlap by half form one line, their texts joined in cell
  order (as the PDF and HTML read a row), at the first cell's baseline
  that has text; an empty cell is its paragraph mark's line, and a row
  of empty cells only takes its height. A row whose lines would cross
  the bottom margin moves whole to the next page, where it keeps its
  cells' spaces before and has no rule above it (not read in Word); head
  rows are not repeated there (`w:tblHeader`). A table that holds a
  nested table, a drawing, an equation or a frame, or a row of set height
  (`w:trHeight`), is opaque, as below. A cell's text is not wrapped.
- Any other drawing, an equation or a frame has no modelled height: the
  lines after it get positions relative to each other again only, until
  the next page starts.

Fonts: s and A of each family come from `metrics`, a dict family (lower
case) -> (s, A)."""
import zipfile
import xml.etree.ElementTree as ET

W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
M = "{http://schemas.openxmlformats.org/officeDocument/2006/math}"
WP = "{http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing}"
EMU = 1 / 12700
TWIP = 1 / 20
OPAQUE = (
    W + "drawing", W + "pict", W + "object", M + "oMath", M + "oMathPara"
)
# What `model` keeps as the style of a block that is a table: no
# paragraph's style, so no contextual spacing across a table's edge.
TABLE = object()


def attr(element, name):
    return None if element is None else element.get(W + name)


def flag(element):
    """A toggle property: present and not switched off."""
    if element is None:
        return None
    return attr(element, "val") not in ("0", "false", "off")


def border(side, current):
    """The pt a border side adds outside the text: its space and its width;
    `current` where the side is not given, 0 where it is switched off."""
    if side is None:
        return current
    if attr(side, "val") in ("nil", "none"):
        return 0.0
    return int(attr(side, "space") or 0) + int(attr(side, "sz") or 0) / 8


class Props:
    """Resolved paragraph and run properties, in twips and half points."""

    def __init__(self):
        self.before = 0
        self.after = 0
        self.line = None
        self.rule = "auto"
        self.contextual = False
        self.break_before = False
        self.frame = False
        self.border_top = 0.0
        self.border_bottom = 0.0
        self.size = 20
        self.family = None

    def copy(self):
        other = Props()
        other.__dict__.update(self.__dict__)
        return other

    def apply_ppr(self, ppr):
        if ppr is None:
            return
        spacing = ppr.find(W + "spacing")
        if spacing is not None:
            for name in ("before", "after", "line"):
                value = attr(spacing, name)
                if value is not None:
                    setattr(self, name, int(value))
            self.rule = attr(spacing, "lineRule") or self.rule
        toggles = (
            ("contextual", "contextualSpacing"),
            ("break_before", "pageBreakBefore"),
        )
        for name, tag in toggles:
            value = flag(ppr.find(W + tag))
            if value is not None:
                setattr(self, name, value)
        if ppr.find(W + "framePr") is not None:
            self.frame = True
        borders = ppr.find(W + "pBdr")
        if borders is not None:
            self.border_top = border(borders.find(W + "top"), self.border_top)
            self.border_bottom = border(
                borders.find(W + "bottom"), self.border_bottom
            )

    def apply_rpr(self, rpr):
        if rpr is None:
            return
        size = attr(rpr.find(W + "sz"), "val")
        if size is not None:
            self.size = int(size)
        fonts = rpr.find(W + "rFonts")
        family = attr(fonts, "ascii") or attr(fonts, "hAnsi")
        if family:
            self.family = family


class Numbering:
    """The levels' run properties of `word/numbering.xml`."""

    def __init__(self, xml):
        root = ET.fromstring(xml) if xml else None
        self.abstracts = {}
        self.nums = {}
        if root is None:
            return
        for abstract in root.findall(W + "abstractNum"):
            self.abstracts[attr(abstract, "abstractNumId")] = abstract
        for num in root.findall(W + "num"):
            self.nums[attr(num, "numId")] = num

    def rpr(self, num_id, level):
        """The `w:rPr` of level `level` of list `num_id`, an override's
        first, or None."""
        num = self.nums.get(num_id)
        if num is None:
            return None
        for override in num.findall(W + "lvlOverride"):
            lvl = override.find(W + "lvl")
            if attr(override, "ilvl") == level and lvl is not None:
                return lvl.find(W + "rPr")
        abstract_id = attr(num.find(W + "abstractNumId"), "val")
        abstract = self.abstracts.get(abstract_id)
        for lvl in abstract.findall(W + "lvl") if abstract is not None else []:
            if attr(lvl, "ilvl") == level:
                return lvl.find(W + "rPr")
        return None


def numbered(paragraph, styles, sid):
    """The (numId, ilvl) of the paragraph's number, from its own `w:numPr`
    or its style's, or None (numId 0 removes it)."""
    found = {}
    for name in styles.chain(sid or styles.default):
        ppr = styles.styles[name].find(W + "pPr")
        numpr = ppr.find(W + "numPr") if ppr is not None else None
        if numpr is not None:
            found.update(numpr_values(numpr))
    ppr = paragraph.find(W + "pPr")
    numpr = ppr.find(W + "numPr") if ppr is not None else None
    if numpr is not None:
        found.update(numpr_values(numpr))
    if found.get("num") in (None, "0"):
        return None
    return found["num"], found.get("level", "0")


def numpr_values(numpr):
    values = {}
    num = attr(numpr.find(W + "numId"), "val")
    level = attr(numpr.find(W + "ilvl"), "val")
    if num is not None:
        values["num"] = num
    if level is not None:
        values["level"] = level
    return values


class Styles:
    def __init__(self, xml):
        root = ET.fromstring(xml) if xml else None
        self.base = Props()
        self.styles = {}
        self.default = None
        self.default_table = None
        if root is None:
            return
        defaults = root.find(W + "docDefaults")
        if defaults is not None:
            self.base.apply_rpr(defaults.find(f"{W}rPrDefault/{W}rPr"))
            self.base.apply_ppr(defaults.find(f"{W}pPrDefault/{W}pPr"))
        for style in root.findall(W + "style"):
            sid = attr(style, "styleId")
            self.styles[sid] = style
            if attr(style, "default") not in ("1", "true"):
                continue
            if attr(style, "type") == "paragraph":
                self.default = sid
            elif attr(style, "type") == "table":
                self.default_table = sid

    def chain(self, sid):
        seen = []
        while sid in self.styles and sid not in seen:
            seen.append(sid)
            sid = attr(self.styles[sid].find(W + "basedOn"), "val")
        return reversed(seen)

    def paragraph(self, sid):
        props = self.base.copy()
        for name in self.chain(sid or self.default):
            style = self.styles[name]
            props.apply_ppr(style.find(W + "pPr"))
            props.apply_rpr(style.find(W + "rPr"))
        return props

    def character(self, props, sid):
        for name in self.chain(sid):
            props.apply_rpr(self.styles[name].find(W + "rPr"))


def section(root):
    """Page height and the top and bottom margins, in pt."""
    sect = root.find(f"{W}body/{W}sectPr")
    size = sect.find(W + "pgSz") if sect is not None else None
    margin = sect.find(W + "pgMar") if sect is not None else None
    height = int(attr(size, "h") or 16838) * TWIP
    width = int(attr(size, "w") or 11906) * TWIP
    top = abs(int(attr(margin, "top") or 1440)) * TWIP
    bottom = abs(int(attr(margin, "bottom") or 1440)) * TWIP
    left = int(attr(margin, "left") or 1440) * TWIP
    right = int(attr(margin, "right") or 1440) * TWIP
    return {
        "height": height, "width": width, "top": top, "bottom": bottom,
        "text_width": width - left - right
    }


def geometry(path):
    """The page geometry of the DOCX at `path`, as `section` gives it."""
    with zipfile.ZipFile(path) as archive:
        return section(ET.fromstring(archive.read("word/document.xml")))


def blocks(body, tags=(W + "p", W + "tbl")):
    """The body's paragraphs and tables in order (or, with `tags`, its
    rows or cells), through content controls and custom XML."""
    for child in body:
        if child.tag in tags:
            yield child
        elif child.tag in (W + "sdt", W + "customXml"):
            content = child.find(W + "sdtContent")
            yield from blocks(
                content if content is not None else child, tags
            )


def picture(paragraph):
    """The height in pt of the one inline picture a paragraph holds, else
    None: for a paragraph with text, another picture, an anchored drawing
    or anything else opaque."""
    drawings = list(paragraph.iter(W + "drawing"))
    others = (
        next(paragraph.iter(tag), None) is not None
        for tag in OPAQUE if tag != W + "drawing"
    )
    text = "".join(t.text or "" for t in paragraph.iter(W + "t"))
    if len(drawings) != 1 or any(others) or text.strip():
        return None
    inline = drawings[0].find(WP + "inline")
    extent = inline.find(WP + "extent") if inline is not None else None
    if extent is None or extent.get("cy") is None:
        return None
    return int(extent.get("cy")) * EMU


def paragraph_lines(paragraph, styles, numbering=None):
    """The paragraph's properties and its lines: each a dict with `text`,
    `fonts` (family, size in pt) and `page_break` (a forced break follows
    the line)."""
    ppr = paragraph.find(W + "pPr")
    sid = attr(ppr.find(W + "pStyle"), "val") if ppr is not None else None
    props = styles.paragraph(sid)
    props.apply_ppr(ppr)
    mark = props.copy()
    if ppr is not None:
        mark.apply_rpr(ppr.find(W + "rPr"))
    opaque = any(
        next(paragraph.iter(tag), None) is not None for tag in OPAQUE
    )
    lines = [{"text": "", "fonts": [], "page_break": False}]
    for run in paragraph.iter(W + "r"):
        rprops = props.copy()
        rpr = run.find(W + "rPr")
        if rpr is not None:
            styles.character(rprops, attr(rpr.find(W + "rStyle"), "val"))
            rprops.apply_rpr(rpr)
        font = (rprops.family, rprops.size / 2)
        for item in run:
            line = lines[-1]
            if item.tag == W + "t":
                line["text"] += item.text or ""
                line["fonts"].append(font)
            elif item.tag in (W + "tab", W + "noBreakHyphen", W + "sym"):
                line["text"] += " " if item.tag == W + "tab" else "-"
                line["fonts"].append(font)
            elif item.tag in (W + "br", W + "cr"):
                line["fonts"].append(font)
                kind = attr(item, "type")
                if kind == "page":
                    line["page_break"] = True
                if kind != "column":
                    lines.append({"text": "", "fonts": [], "page_break": False})
    lines[-1]["fonts"].append((mark.family, mark.size / 2))
    number = numbered(paragraph, styles, sid)
    if number is not None:
        marker = mark.copy()
        if numbering is not None:
            marker.apply_rpr(numbering.rpr(*number))
        lines[0]["fonts"].append((marker.family, marker.size / 2))
    # A break that ends the paragraph leaves no line of its own after it.
    if len(lines) > 1 and not lines[-1]["text"].strip():
        tail = lines.pop()
        lines[-1]["fonts"].extend(tail["fonts"])
    return props, lines, opaque


def box(props, fonts, metrics):
    """(above, below) the baseline in pt, or None where the model has none
    (a font whose metrics are unknown, or `atLeast` above the natural
    height)."""
    if props.line is not None and props.rule == "exact":
        pitch = props.line * TWIP
        return 0.8 * pitch, 0.2 * pitch
    ascent = descent = 0.0
    for family, size in fonts:
        known = metrics.get((family or "").lower())
        if known is None:
            return None
        single, above = known
        ascent = max(ascent, above * size)
        descent = max(descent, (single - above) * size)
    natural = ascent + descent
    if props.line is None or props.rule == "auto":
        multiple = (props.line or 240) / 240
        top = min(1.0, multiple) * ascent
        return top, multiple * natural - top
    pitch = props.line * TWIP
    if pitch <= natural:
        return ascent, descent
    return None


def picture_box(props, fonts, metrics, height):
    """(above, below) the baseline in pt of a line that holds only an
    inline picture `height` pt high, or None at a rule other than `auto`:
    the picture's height plus (L - 1) times the paragraph mark's natural
    height (T103, C2 and D31)."""
    if props.line is not None and props.rule != "auto":
        return None
    edges = box(props, fonts, metrics)
    if edges is None:
        return None
    multiple = (props.line or 240) / 240
    extra = (multiple - 1) * sum(edges) / multiple
    return height + min(extra, 0.0), max(extra, 0.0)


def rule(side):
    """A table border's width in pt: Word adds the whole of it to the
    row (T103, T7 to T9); `w:space` does not apply to table borders."""
    if attr(side, "val") in ("nil", "none"):
        return 0.0
    return int(attr(side, "sz") or 0) / 8


def sides(borders, names, found):
    """`found` updated with the width of each side of `names` that the
    borders `borders` (`w:tblBorders`, `w:tcBorders`) give."""
    for name in names:
        side = borders.find(W + name) if borders is not None else None
        if side is not None:
            found[name] = rule(side)
    return found


def margins(cell_margins, found):
    """`found` updated with the top and bottom cell margins in pt that
    `cell_margins` (`w:tblCellMar`, `w:tcMar`) gives."""
    for name in ("top", "bottom"):
        side = None
        if cell_margins is not None:
            side = cell_margins.find(W + name)
        if side is None:
            continue
        width = 0 if attr(side, "type") == "nil" else attr(side, "w")
        found[name] = int(width or 0) * TWIP
    return found


def look(properties):
    """Whether a table's first and last rows take their conditional
    formatting: `w:tblLook`'s attributes, else the bits of its `w:val`."""
    element = properties.find(W + "tblLook")
    try:
        bits = int(attr(element, "val") or "0", 16)
    except ValueError:
        bits = 0
    flags = {}
    for name, bit in (("firstRow", 0x20), ("lastRow", 0x40)):
        value = attr(element, name)
        flags[name] = (
            bool(bits & bit) if value is None
            else value in ("1", "true", "on")
        )
    return flags


class TableFormat:
    """A table's borders (`top`, `insideH`, `bottom`), cell margins and
    conditional cell formatting (`firstRow`, `lastRow`), from its style
    chain (the default table style without `w:tblStyle`), then its own
    `w:tblPr`."""

    def __init__(self, tbl, styles):
        own = tbl.find(W + "tblPr")
        if own is None:
            own = ET.Element(W + "tblPr")
        sid = attr(own.find(W + "tblStyle"), "val") or styles.default_table
        self.borders = {}
        self.margins = {"top": 0.0, "bottom": 0.0}
        self.conditions = {}
        for name in styles.chain(sid):
            style = styles.styles[name]
            self.read(style.find(W + "tblPr"))
            for conditional in style.findall(W + "tblStylePr"):
                cell = conditional.find(W + "tcPr")
                if cell is None:
                    continue
                kind = self.conditions.setdefault(
                    attr(conditional, "type"), {"borders": {}, "align": None}
                )
                sides(
                    cell.find(W + "tcBorders"), ("top", "bottom"),
                    kind["borders"]
                )
                align = attr(cell.find(W + "vAlign"), "val")
                kind["align"] = align or kind["align"]
        self.read(own)
        self.look = look(own)

    def read(self, properties):
        if properties is None:
            return
        sides(
            properties.find(W + "tblBorders"), ("top", "insideH", "bottom"),
            self.borders
        )
        margins(properties.find(W + "tblCellMar"), self.margins)

    def cell(self, tc, index, count):
        """The borders above and below that cell `tc` of row `index` of
        `count` gives itself (direct, else conditional; pt), its top and
        bottom margins and its vertical alignment."""
        borders = {}
        align = None
        kinds = []
        if self.look["firstRow"] and index == 0:
            kinds.append("firstRow")
        if self.look["lastRow"] and index == count - 1:
            kinds.append("lastRow")
        for kind in kinds:
            found = self.conditions.get(kind)
            if found is not None:
                borders.update(found["borders"])
                align = found["align"] or align
        cell_margins = dict(self.margins)
        properties = tc.find(W + "tcPr")
        if properties is not None:
            sides(properties.find(W + "tcBorders"), ("top", "bottom"), borders)
            margins(properties.find(W + "tcMar"), cell_margins)
            align = attr(properties.find(W + "vAlign"), "val") or align
        return borders, cell_margins, align


def cell_lines(tc, styles, numbering, metrics, cell_margins):
    """A cell's lines, each a dict with `y` (its baseline below the top of
    the cell), `above`, `below`, `text` and `style`, and the cell's height:
    its margins, its paragraphs' spaces and line boxes, the larger of two
    spaces between paragraphs, as in the body; None where the model has no
    layout for it."""
    lines = []
    y = cell_margins["top"]
    last = None
    for paragraph in blocks(tc):
        if paragraph.tag != W + "p":
            return None
        props, found, opaque = paragraph_lines(paragraph, styles, numbering)
        if opaque or props.frame:
            return None
        ppr = paragraph.find(W + "pPr")
        sid = attr(ppr.find(W + "pStyle"), "val") if ppr is not None else None
        sid = sid or styles.default
        space = props.before * TWIP
        if last is not None:
            after = last[0].after * TWIP
            if props.contextual and last[1] == sid:
                space = 0.0
            if last[0].contextual and last[1] == sid:
                after = 0.0
            space = max(after, space)
        space += props.border_top
        for line in found:
            edges = box(props, line["fonts"], metrics)
            if edges is None:
                return None
            y += space + edges[0]
            lines.append({
                "y": y, "above": edges[0], "below": edges[1],
                "text": " ".join(line["text"].split()), "style": sid
            })
            y += edges[1]
            space = 0.0
        y += props.border_bottom
        last = (props, sid)
    if last is None:
        return None
    return lines, y + last[0].after * TWIP + cell_margins["bottom"]


def join_cells(cells):
    """A row from its cells, each its `cell_lines` and its `w:vAlign`: the
    row's height (its highest cell's), `fit` (the bottom of its lowest line
    box) and its lines. Lines of different cells whose boxes overlap by at
    least half form one line, their texts joined in cell order, at the
    baseline of the first of them that has text; a line without text is
    left out."""
    height = max(cell[0][1] for cell in cells)
    groups = []
    fit = 0.0
    for column, ((lines, tall), align) in enumerate(cells):
        share = {"bottom": 1.0, "center": 0.5}.get(align, 0.0)
        shift = share * (height - tall)
        for line in lines:
            top = line["y"] + shift - line["above"]
            end = line["y"] + shift + line["below"]
            fit = max(fit, end)
            for group in groups:
                overlap = min(group["end"], end) - max(group["top"], top)
                least = min(group["end"] - group["top"], end - top)
                if column not in group["columns"] and overlap >= least / 2:
                    break
            else:
                group = {"top": top, "end": end, "columns": set(), "parts": []}
                groups.append(group)
            group["columns"].add(column)
            group["parts"].append(dict(line, y=line["y"] + shift))
    joined = []
    for group in groups:
        parts = [part for part in group["parts"] if part["text"]]
        if parts:
            joined.append({
                "y": parts[0]["y"], "above": parts[0]["above"],
                "style": parts[0]["style"],
                "text": " ".join(part["text"] for part in parts),
            })
    joined.sort(key=lambda line: line["y"])
    return {"lines": joined, "fit": fit, "height": height}


def table_rows(tbl, styles, numbering, metrics):
    """A table's rows and the rule below it (pt), or None where the model
    has no layout for it (a nested table, a drawing, an equation or a
    frame in a cell, a row of set height, a font without metrics). Each row
    is `join_cells`'s with `edge`, the rule above it: the widest of the
    borders its cells and the cells above give at that edge, else the
    table's `top` or `insideH`; below the last row, the widest its cells
    give, else the table's `bottom`."""
    table = TableFormat(tbl, styles)
    rows = list(blocks(tbl, (W + "tr",)))
    laid = []
    given = []
    for index, row in enumerate(rows):
        if row.find(f"{W}trPr/{W}trHeight") is not None:
            return None
        cells = []
        tops = []
        bottoms = []
        for tc in blocks(row, (W + "tc",)):
            borders, cell_margins, align = table.cell(tc, index, len(rows))
            found = cell_lines(tc, styles, numbering, metrics, cell_margins)
            if found is None:
                return None
            cells.append((found, align))
            if "top" in borders:
                tops.append(borders["top"])
            if "bottom" in borders:
                bottoms.append(borders["bottom"])
        if not cells:
            return None
        laid.append(join_cells(cells))
        given.append((tops, bottoms))
    if not laid:
        return None
    for index, row in enumerate(laid):
        if index == 0:
            edge = given[0][0]
            row["edge"] = max(edge) if edge else table.borders.get("top", 0.0)
        else:
            edge = given[index - 1][1] + given[index][0]
            row["edge"] = (
                max(edge) if edge else table.borders.get("insideH", 0.0)
            )
    edge = given[-1][1]
    return laid, max(edge) if edge else table.borders.get("bottom", 0.0)


def model(path, metrics, wrap=None):
    """Word's lines for the DOCX at `path`: (page geometry, lines), each line
    a dict with `text`, `style`, `page`, `segment`, `y` (pt, from the page
    top when `anchored`, else relative within the segment), `above` (pt of
    the box above the baseline) and `first` (first line on its page).

    The model does not break text into lines. `wrap(text)`, when given,
    returns the texts of the lines a line of `text` takes (from another
    format's layout), else None for one line; each gets the same box.

    A line is `first` when no line with text, picture or table row stands
    above it on its page: an empty paragraph (a separator before a table
    that opens the document, C38) leaves the next line first."""
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        document = ET.fromstring(archive.read("word/document.xml"))
        xml = None
        if "word/styles.xml" in names:
            xml = archive.read("word/styles.xml")
        styles = Styles(xml)
        xml = None
        if "word/numbering.xml" in names:
            xml = archive.read("word/numbering.xml")
        numbering = Numbering(xml)
    page = section(document)
    bottom = page["height"] - page["bottom"]
    result = []
    state = {
        "page": 1, "segment": 0, "y": page["top"], "anchored": True,
        "fresh": True, "start": True, "blank": True
    }

    def new_page():
        state.update(
            page=state["page"] + 1, segment=state["segment"] + 1,
            y=page["top"], anchored=True, fresh=True, blank=True
        )

    def lose():
        state.update(
            segment=state["segment"] + 1, y=0.0, anchored=False, fresh=False,
            blank=False
        )

    def crosses(y):
        """Whether a box ending at `y` starts a new page."""
        return (
            state["anchored"] and not state["fresh"]
            and y > bottom + 0.01
        )

    def record(text, sid, y, above):
        result.append({
            "text": text, "style": sid, "page": state["page"],
            "segment": state["segment"], "y": y, "above": above,
            "anchored": state["anchored"],
            "first": state["fresh"] or state["blank"],
        })

    def place(text, edges, sid, below, space, keep=True, top=0.0):
        """Places one line; returns the part of its box below the
        baseline. A line not kept (a picture's) only takes its space.
        `top` is the part of `below` that is the paragraph's own top
        border, which a line moved to a new page keeps, as at a forced
        break."""
        above, down = edges
        y = state["y"] + below + space + above
        if crosses(y + down):
            new_page()
            y = state["y"] + top + above
        if keep:
            record(text, sid, y, above)
        blank = state["blank"] and keep and not text.strip()
        state.update(y=y, fresh=False, start=False, blank=blank)
        return down

    def place_table(rows, rule, last):
        """Places a table's rows (`table_rows`) below the block `last`
        and returns what follows it as a block: no space after, its
        bottom `rule` below."""
        below = space = 0.0
        if last is not None:
            below = last[2]
            space = last[0].after * TWIP
        if state["fresh"] and not state["start"]:
            below = space = 0.0
        edge = state["y"] + below + space
        for index, row in enumerate(rows):
            top = edge + row["edge"]
            if crosses(top + row["fit"]):
                new_page()
                top = state["y"] + (row["edge"] if index == 0 else 0.0)
            for line in row["lines"]:
                record(
                    line["text"], line["style"], top + line["y"],
                    line["above"]
                )
            state.update(fresh=False, start=False, blank=False)
            edge = top + row["height"]
        state.update(y=edge + rule)
        after = Props()
        after.after = 0
        return after, TABLE, 0.0

    last = None
    body = document.find(W + "body")
    for paragraph in blocks(body):
        if paragraph.tag == W + "tbl":
            layout = table_rows(paragraph, styles, numbering, metrics)
            if layout is None:
                lose()
                last = None
            else:
                last = place_table(*layout, last)
            continue
        props, lines, opaque = paragraph_lines(paragraph, styles, numbering)
        if props.frame:
            continue
        height = picture(paragraph)
        if opaque and height is None:
            lose()
            last = None
            continue
        ppr = paragraph.find(W + "pPr")
        sid = attr(ppr.find(W + "pStyle"), "val") if ppr is not None else None
        sid = sid or styles.default
        if props.break_before and not state["fresh"]:
            new_page()
        space = props.before * TWIP
        if last is not None:
            after = last[0].after * TWIP
            if props.contextual and last[1] == sid:
                space = 0.0
            if last[0].contextual and last[1] == sid:
                after = 0.0
            space = max(after, space)
        elif not state["start"]:
            space = 0.0
        below = 0.0 if last is None else last[2]
        if state["fresh"] and not state["start"]:
            space = below = 0.0
        below += props.border_top
        top = props.border_top
        for line in lines:
            if height is not None:
                edges = picture_box(props, line["fonts"], metrics, height)
                if edges is None:
                    lose()
                    below = space = 0.0
                else:
                    below = place("", edges, sid, below, space, False, top)
                    space = 0.0
                top = 0.0
                continue
            edges = box(props, line["fonts"], metrics)
            if edges is None:
                lose()
                below = space = top = 0.0
                continue
            text = " ".join(line["text"].split())
            for part in (wrap(text) if wrap else None) or [text]:
                below = place(part, edges, sid, below, space, top=top)
                space = top = 0.0
            if line["page_break"]:
                new_page()
                below = 0.0
        below += props.border_bottom
        last = (props, sid, below) if not state["fresh"] else None
    return page, result


def describe(path, metrics):
    """The model's lines as text, for checking it by hand."""
    page, lines = model(path, metrics)
    out = [
        f"page {page['width']:.2f} x {page['height']:.2f} pt, "
        f"margins {page['top']:.2f} / {page['bottom']:.2f}"
    ]
    for line in lines:
        where = "abs" if line["anchored"] else f"seg{line['segment']}"
        out.append(
            f"p{line['page']} {where:>5} {line['y']:8.2f} "
            f"above {line['above']:5.2f}  {line['style'] or '':14} "
            f"{line['text'][:40]}"
        )
    return "\n".join(out)


def families(path):
    """Every font family the DOCX names, in lower case."""
    found = set()
    with zipfile.ZipFile(path) as archive:
        for name in ("word/styles.xml", "word/document.xml"):
            if name not in archive.namelist():
                continue
            for fonts in ET.fromstring(archive.read(name)).iter(W + "rFonts"):
                for key in ("ascii", "hAnsi"):
                    if attr(fonts, key):
                        found.add(attr(fonts, key).lower())
    return found
