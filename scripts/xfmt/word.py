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
- A run raised by `w:position` (a footnote's mark or number) lifts its
  line at an `auto` or `atLeast` rule: the box reaches at least the raise
  plus the run's A * size above the baseline, and its part below stays.
  T115's Word record read +1.74..+1.94 pt on the pitch into an 11 pt line
  holding an 8.5 pt mark raised 4 pt (this gives 1.77) and +2.09..+2.29
  pt into a 10 pt note's first line, its 8.5 pt number raised 3.5 pt
  (2.16); `w:noSpaceRaiseLower` changes nothing. D36's 7 pt mark raised
  3 pt and number raised 2.5 pt stay inside their lines' boxes, as the
  follow-up reading found (lift 0). A run lowered by a negative
  `w:position` (D54's subscript, T118: 7 pt lowered 1.5 pt in the body)
  reaches its lowering plus its (s - A) * size below the baseline, and
  what that passes the line's descent is added below, after the line's
  multiple (`box`; T118's Word record, exception 36: t118/l2's nine rows
  outside tolerance). `w:vertAlign` is not modelled (Word grows a line
  holding a superscript too, unevenly: T115's case-t-sup).
- Between two paragraphs the larger of the upper one's space after and the
  lower one's space before holds; `w:contextualSpacing` drops a space
  between two paragraphs of one style.
- The first line of the document sits its space before and its ascent below
  the top margin. A forced page break (`w:br w:type="page"`,
  `w:pageBreakBefore`) or a line whose box would cross the bottom margin
  starts a new page, where the first block loses its space before (R12
  §2.4).
- Keep rules (T117, C80; not read in Word) are `model_keep`'s, over the
  lines `model` places: `w:keepNext` keeps a paragraph's last line with
  the next block's first, `w:keepLines` a paragraph's lines together, and
  widow control, on unless `w:widowControl` turns it off, keeps a
  paragraph's first two lines and its last two together. Where a page
  ends where they forbid, it ends at the latest allowed place above on
  that page instead, or where it did when there is none: Word gives up
  the keeps of a chain that fills a page.
- Headers and footers (T116). The section's `w:headerReference` and
  `w:footerReference` give each page its part: `first` on page 1 under
  `w:titlePg`, `even` on even pages under settings.xml's
  `w:evenAndOddHeaders`, else `default`; a page whose part is missing has
  none. A part's paragraphs stack as a table cell's do: each paragraph's
  space before, its line boxes, its borders (space and width), the larger
  of two spaces between paragraphs (contextual spacing as in the body),
  the last one's space after. A line that holds only an inline picture is
  `picture_box`'s; an anchored drawing (`wp:anchor`, the page background)
  takes no room. A PAGE field shows the page's number, a NUMPAGES field
  the page count. The header's block starts `w:header` below the page's
  top edge, its first line box's top there; the footer's block ends
  `w:footer` above the page's bottom edge, its last line box's bottom (or
  its bottom border) there. Where a header's block reaches below the top
  margin the body starts below it, and where a footer's block reaches
  above the bottom margin the body and the page's notes area end above it,
  as Word does (T114's Word record: p10's Figure 1 moves to page 2;
  design.md exception 37). A part that holds a table, a frame or another
  drawing has no modelled lines and moves nothing. A paragraph border's
  centre gives a furniture rule: a bottom border `w:space` below the last
  line box, a top border above the first line box by its space and width.
  Word draws such a border 1.55 pt past each end of the paragraph's text
  (its indents; T116's Word record: case-x2's and case-x4's rules at
  -1.55 and 455.15 pt with the text 453.60 wide, design.md exception
  22), so a rule starts there and is that much longer at both ends.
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
  the bottom margin splits there, its lines that fit on the page and the
  rest on the next, when two of them fit and two go on and the row has
  no `w:cantSplit` (D47); else it moves whole to the next page. There it
  keeps its cells' spaces before and has no rule above it, and the
  table's head rows (`w:tblHeader` on its first rows) are repeated above
  it, each with its own rule above (C80; not read in Word). A row keeps
  with the next where a paragraph in it has a direct `w:keepNext`, and a
  `w:cantSplit` row's lines stay together (`forbidden`). A table that
  holds a nested table, a drawing, an equation or a frame, or a row of
  set height (`w:trHeight`), is opaque, as below. A cell's text wraps by
  `wrap`, as a paragraph's (below), which finds it only where the other
  format's line holds the cell's text alone: in a table of one column.
- Any other drawing, an equation or a frame has no modelled height: the
  lines after it get positions relative to each other again only, until
  the next page starts.
- Footnotes (T115, `word/footnotes.xml`) stand at the foot of the page of
  their reference, in the order of their references, numbered 1, 2, ...
  in the body's order. A page's notes area is the separator footnote's
  paragraphs (`w:type="separator"`) followed by each note's paragraphs,
  laid out as one run as in a table cell: each paragraph's space before
  (the separator's first included), the larger of two spaces between
  paragraphs, line boxes and borders; the separator's space after and the
  first note's space before add (T115's follow-up Word reading: 20.40 pt
  from the rule's centre to the first note's baseline with 5.5 pt after
  and 5.5 pt before, 14.80 with none after). It ends on the bottom
  margin with the last paragraph's space after kept above it (T103, N3),
  so its top is the bottom margin less its height, and the body's lines
  must end above that top: a line whose own notes would not fit with it
  moves to the next page with them. A note's number (`w:footnoteRef`) and a
  reference (`w:footnoteReference`) count as text, so that a note's first
  line reads as the PDF's (`1NA1 EFH`); their size does not enter the
  line's box, their raise lifts it (above). Word applies no character
  spacing (`w:spacing`) on the number's run (T115's Word record); a white
  space after it, writer's hair space, adds its advance and its spacing
  (the follow-up reading: 0.44 pt for a hair space of 5 twips at 10 pt in
  Libertinus Serif). `text_x` on a note's first line is the line's start
  plus the number's advance and that gap, when `measure` gives them. A
  separator paragraph's top or bottom border gives the page's rule:
  its centre's height, its length (the text width less the paragraph's
  side indents), its width and its colour. Word draws footnotes.xml's
  separators only where settings.xml names them (`w:footnotePr`), which
  writer writes since T115's follow-up; without that it draws its own
  2-inch line, 0.4 pt in the text's colour, with the first note's space
  before kept below it (T115's Word record), which the model does not
  lay out: its rule is always footnotes.xml's. The follow-up reading drew
  footnotes.xml's rule 151.00 pt long where the model gives 149.70; the
  1.30 pt is not explained and not modelled.
- A note that does not fit whole below its reference splits, as in Word
  and the PDF (T115's Word record, t115-split): the reference's line stays
  on its page when it fits there with at least the note's first line,
  the page takes as many of the note's lines as fit and no more body
  lines, and the rest of the note opens the next page's notes area, under
  the separator footnote (Word draws `w:id="-1"` there, not the
  continuation separator, T115's follow-up Word reading) and without its
  paragraph's space before. That reading split a note 21/7 where the
  model and the PDF split it 22/6, which is not modelled. Only the
  last note a line references splits; widow control is not modelled, and
  a rest taller than its page is not split again. A note that holds a
  table, a drawing, an equation or a frame, or a note referenced from a
  table, is not modelled: its page's notes area is then taken as empty.
- Each line also has its start (`x`, pt from the text area's left edge):
  the paragraph's left indent, plus its first-line indent or less its
  hanging indent on the paragraph's first line. On a first line with a
  tab, `label` is the text before the first tab and `tab_x` the stop the
  tab reaches, when `measure` gives the label's width: the first custom
  stop (`w:tabs`) or the hanging indent beyond the label's end, else the
  next default stop (`w:defaultTabStop`) beyond it and beyond the last
  custom stop. Tab alignments other than left are not modelled.
- Widths are `measure`'s. Each piece of text says whether Word kerns it
  (`w:kern` is the smallest size, in half points, that Word kerns a run
  at, and none or 0 means no kerning), forms its standard ligatures
  (`w14:ligatures`) and sets it in small capitals (`w:smallCaps`, drawn
  as `small_caps` does) (T118); `measure` then shapes the piece so.

Fonts: s and A of each family come from `metrics`, a dict family (lower
case) -> (s, A)."""
import copy
import re
import zipfile
import xml.etree.ElementTree as ET

W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
W14 = "{http://schemas.microsoft.com/office/word/2010/wordml}"
M = "{http://schemas.openxmlformats.org/officeDocument/2006/math}"
WP = "{http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing}"
R = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
PR = "{http://schemas.openxmlformats.org/package/2006/relationships}"
EMU = 1 / 12700
TWIP = 1 / 20
OPAQUE = (
    W + "drawing", W + "pict", W + "object", M + "oMath", M + "oMathPara"
)
# What `model` keeps as the style of a block that is a table: no
# paragraph's style, so no contextual spacing across a table's edge.
TABLE = object()
# How far past each end of its paragraph's text Word draws a header's or
# footer's top or bottom border, in pt (T116's Word record).
OVERHANG = 1.55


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
        self.keep_next = False
        self.keep_lines = False
        self.widow = True
        self.frame = False
        self.border_top = 0.0
        self.border_bottom = 0.0
        # Each border side's (space, width, colour), the space and width
        # in pt: what the page's footnote rule is read from.
        self.rules = {}
        # Indents in twips: left, right, and the first line's (negative:
        # a hanging indent); custom tab stops in twips.
        self.left = 0
        self.right = 0
        self.first = 0
        self.tabs = ()
        self.size = 20
        self.family = None
        # A run's raise (`w:position`), in half points, and its character
        # spacing (`w:spacing` in `w:rPr`), in twips.
        self.position = 0
        self.spacing = 0
        # The smallest size Word kerns a run at (`w:kern`), in half
        # points; None (or 0, as Word writes to turn it off) without it.
        self.kern = None
        # Whether Word forms the standard ligatures (`w14:ligatures`) and
        # sets the run in small capitals (`w:smallCaps`).
        self.ligatures = False
        self.small_caps = False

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
            ("keep_next", "keepNext"),
            ("keep_lines", "keepLines"),
            ("widow", "widowControl"),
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
            for name in ("top", "bottom"):
                side = borders.find(W + name)
                if side is None:
                    continue
                self.rules = dict(self.rules)
                if attr(side, "val") in ("nil", "none"):
                    self.rules.pop(name, None)
                else:
                    self.rules[name] = (
                        int(attr(side, "space") or 0),
                        int(attr(side, "sz") or 0) / 8,
                        attr(side, "color") or "auto",
                    )
        indent = ppr.find(W + "ind")
        if indent is not None:
            for name, keys in (("left", "left start"), ("right", "right end")):
                for key in keys.split():
                    if attr(indent, key) is not None:
                        setattr(self, name, int(attr(indent, key)))
                        break
            if attr(indent, "hanging") is not None:
                self.first = -int(attr(indent, "hanging"))
            elif attr(indent, "firstLine") is not None:
                self.first = int(attr(indent, "firstLine"))
        tabs = ppr.find(W + "tabs")
        if tabs is not None:
            stops = set(self.tabs)
            for tab in tabs.findall(W + "tab"):
                position = int(attr(tab, "pos") or 0)
                if attr(tab, "val") == "clear":
                    stops.discard(position)
                elif attr(tab, "val") != "bar":
                    stops.add(position)
            self.tabs = tuple(sorted(stops))

    def apply_rpr(self, rpr):
        if rpr is None:
            return
        size = attr(rpr.find(W + "sz"), "val")
        if size is not None:
            self.size = int(size)
        position = attr(rpr.find(W + "position"), "val")
        if position is not None:
            self.position = int(position)
        spacing = attr(rpr.find(W + "spacing"), "val")
        if spacing is not None:
            self.spacing = int(spacing)
        kern = attr(rpr.find(W + "kern"), "val")
        if kern is not None:
            self.kern = int(kern)
        ligatures = rpr.find(W14 + "ligatures")
        if ligatures is not None:
            value = ligatures.get(W14 + "val") or ""
            self.ligatures = "standard" in value.lower() or value == "all"
        small_caps = flag(rpr.find(W + "smallCaps"))
        if small_caps is not None:
            self.small_caps = small_caps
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
    """Page height and width, the margins, the text width, and the header's
    and footer's distances from the page's edges (`w:header`, `w:footer`),
    in pt; `title_page` whether page 1 has its own parts (`w:titlePg`)."""
    sect = root.find(f"{W}body/{W}sectPr")
    size = sect.find(W + "pgSz") if sect is not None else None
    margin = sect.find(W + "pgMar") if sect is not None else None
    height = int(attr(size, "h") or 16838) * TWIP
    width = int(attr(size, "w") or 11906) * TWIP
    top = abs(int(attr(margin, "top") or 1440)) * TWIP
    bottom = abs(int(attr(margin, "bottom") or 1440)) * TWIP
    left = int(attr(margin, "left") or 1440) * TWIP
    right = int(attr(margin, "right") or 1440) * TWIP
    title = sect.find(W + "titlePg") if sect is not None else None
    return {
        "height": height, "width": width, "top": top, "bottom": bottom,
        "text_width": width - left - right,
        "header": int(attr(margin, "header") or 720) * TWIP,
        "footer": int(attr(margin, "footer") or 720) * TWIP,
        "title_page": bool(flag(title)),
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


def squash(text):
    return re.sub(r"\s+", "", text)


def new_line():
    return {
        "text": "", "fonts": [], "page_break": False, "pieces": [],
        "spacing": [], "refs": [], "raised": []
    }


def paragraph_lines(paragraph, styles, numbering=None, notes=None, own=None):
    """The paragraph's properties and its lines: each a dict with `text`,
    `fonts` (family, size in pt), `page_break` (a forced break follows
    the line), `pieces` (its texts, a tab as "\t", each with its font
    and how Word sets it: family, size in pt, kerned, ligatures and small
    caps, T118), `spacing` (each piece's character spacing in pt), `refs`
    (the footnotes it references: each the note's id and where its number
    starts in the line's text without spaces) and `raised` (its runs
    raised or lowered by `w:position`: family, size and raise in pt,
    negative when lowered, and where the run starts in the line's text
    without spaces).

    `notes` maps a footnote's id to the number its reference shows, `own`
    is the number of the footnote the paragraph is in (its `w:footnoteRef`
    shows it): text whose font is not in `fonts`, so that only its raise
    changes the line's box."""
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
    lines = [new_line()]
    for run in paragraph.iter(W + "r"):
        rprops = props.copy()
        rpr = run.find(W + "rPr")
        if rpr is not None:
            styles.character(rprops, attr(rpr.find(W + "rStyle"), "val"))
            rprops.apply_rpr(rpr)
        font = (rprops.family, rprops.size / 2)
        # A piece's font also says whether Word kerns it (T118), forms its
        # ligatures and sets it in small capitals (T118's Word record).
        kerned = bool(rprops.kern) and rprops.size >= rprops.kern
        piece = (*font, kerned, rprops.ligatures, rprops.small_caps)
        raise_ = rprops.position / 2
        spacing = rprops.spacing * TWIP
        for item in run:
            line = lines[-1]
            # A raised or lowered run's family, size, raise (negative:
            # lowered) and place in the line.
            lift = (*font, raise_, len(squash(line["text"])))
            if item.tag == W + "t":
                line["text"] += item.text or ""
                line["fonts"].append(font)
                line["pieces"].append((item.text or "", piece))
                line["spacing"].append(spacing)
                if raise_ != 0:
                    line["raised"].append(lift)
            elif item.tag in (W + "tab", W + "noBreakHyphen", W + "sym"):
                tab = item.tag == W + "tab"
                line["text"] += " " if tab else "-"
                line["fonts"].append(font)
                line["pieces"].append(("\t" if tab else "-", piece))
                line["spacing"].append(spacing)
            elif item.tag in (W + "br", W + "cr"):
                line["fonts"].append(font)
                kind = attr(item, "type")
                if kind == "page":
                    line["page_break"] = True
                if kind != "column":
                    lines.append(new_line())
            elif item.tag == W + "footnoteReference" and notes is not None:
                number = notes.get(attr(item, "id"))
                if number is not None:
                    at = len(squash(line["text"]))
                    line["refs"].append((attr(item, "id"), at))
                    line["text"] += number
                    line["pieces"].append((number, piece))
                    line["spacing"].append(spacing)
                    if raise_ > 0:
                        line["raised"].append(lift)
            elif item.tag == W + "footnoteRef" and own is not None:
                line["text"] += own
                line["pieces"].append((own, piece))
                line["spacing"].append(spacing)
                if raise_ > 0:
                    line["raised"].append(lift)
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
        end = len(squash(lines[-1]["text"]))
        lines[-1]["raised"].extend(run[:3] + (end,) for run in tail["raised"])
    return props, lines, opaque


def box(props, fonts, metrics, raised=()):
    """(above, below) the baseline in pt, or None where the model has none
    (a font whose metrics are unknown, or `atLeast` above the natural
    height). `raised` are the line's raised and lowered runs (family, size,
    raise, negative when lowered): a raised run reaches its raise plus its
    ascent above the baseline, a lowered run its lowering plus its descent
    below it, and what that passes the line's descent adds below, after
    the line's multiple (T118's Word record)."""
    if props.line is not None and props.rule == "exact":
        pitch = props.line * TWIP
        return 0.8 * pitch, 0.2 * pitch
    ascent = descent = lifted = sunk = 0.0
    for family, size in fonts:
        known = metrics.get((family or "").lower())
        if known is None:
            return None
        single, above = known
        ascent = max(ascent, above * size)
        descent = max(descent, (single - above) * size)
    for family, size, raise_, *_ in raised:
        known = metrics.get((family or "").lower())
        if known is None:
            return None
        single, above = known
        if raise_ > 0:
            lifted = max(lifted, raise_ + above * size)
        else:
            sunk = max(sunk, -raise_ + (single - above) * size)
    natural = ascent + descent
    grown = max(0.0, sunk - descent)
    if props.line is None or props.rule == "auto":
        multiple = (props.line or 240) / 240
        top = min(1.0, multiple) * ascent
        return max(top, lifted), multiple * natural - top + grown
    pitch = props.line * TWIP
    if pitch <= natural:
        return max(ascent, lifted), descent + grown
    return None


def small_caps(text, size):
    """Word's small capitals (`w:smallCaps`), which it draws synthetically
    (T118's Word record: Libertinus Serif's own small capitals are not
    used): the characters that are not capitals, spaces among them, as
    capitals at 0.8 of the run's size rounded to a half point (9 pt at
    11 pt). [(text, size in pt)] in the run's order."""
    small = int(size * 0.8 * 2 + 0.5) / 2
    parts = []
    for char in text:
        part = (char, size) if char.isupper() else (char.upper(), small)
        if parts and parts[-1][1] == part[1]:
            parts[-1] = (parts[-1][0] + part[0], part[1])
        else:
            parts.append(part)
    return parts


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


def cell_lines(
            tc, styles, numbering, metrics, cell_margins, notes=None,
            wrap=None
        ):
    """A cell's lines, each a dict with `y` (its baseline below the top of
    the cell), `above`, `below`, `text` and `style`, and the cell's height:
    its margins, its paragraphs' spaces and line boxes, the larger of two
    spaces between paragraphs, as in the body; None where the model has no
    layout for it. A footnote reference shows its number (`notes`), but
    the note is not placed. `wrap` breaks a line as `model`'s does, which
    finds a cell's text alone in a table of one column (T117)."""
    lines = []
    y = cell_margins["top"]
    last = None
    for paragraph in blocks(tc):
        if paragraph.tag != W + "p":
            return None
        props, found, opaque = paragraph_lines(
            paragraph, styles, numbering, notes
        )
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
            edges = box(props, line["fonts"], metrics, line["raised"])
            if edges is None:
                return None
            for part, _, _ in parts_of(line, wrap):
                y += space + edges[0]
                lines.append({
                    "y": y, "above": edges[0], "below": edges[1],
                    "text": part, "style": sid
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
                "below": parts[0]["below"], "style": parts[0]["style"],
                "text": " ".join(part["text"] for part in parts),
            })
    joined.sort(key=lambda line: line["y"])
    return {"lines": joined, "fit": fit, "height": height}


def table_rows(tbl, styles, numbering, metrics, notes=None, wrap=None):
    """A table's rows and the rule below it (pt), or None where the model
    has no layout for it (a nested table, a drawing, an equation or a
    frame in a cell, a row of set height, a font without metrics). Each row
    is `join_cells`'s with `edge`, the rule above it: the widest of the
    borders its cells and the cells above give at that edge, else the
    table's `top` or `insideH`; below the last row, the widest its cells
    give, else the table's `bottom`. A row also has `keep_next`,
    `cant_split` and `header` (T117, C80). `wrap` is `cell_lines`'."""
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
            found = cell_lines(
                tc, styles, numbering, metrics, cell_margins, notes, wrap
            )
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
        # C80: a row keeps with the next when a paragraph in it has a
        # direct `w:keepNext` (writer writes no style's there); a head row
        # (`w:tblHeader`) of the table's first rows is repeated at the top
        # of each page the table goes on to.
        laid[-1]["keep_next"] = any(
            p.find(f"{W}pPr/{W}keepNext") is not None
            for p in row.iter(W + "p")
        )
        laid[-1]["header"] = (
            flag(row.find(f"{W}trPr/{W}tblHeader")) is True
            and all(above["header"] for above in laid[:-1])
        )
        laid[-1]["cant_split"] = (
            flag(row.find(f"{W}trPr/{W}cantSplit")) is True
        )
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


def starts(props, first):
    """Where a line of a paragraph of `props` starts, in pt from the text
    area's left edge: the left indent, with the first-line or hanging
    indent on the paragraph's first line."""
    return (props.left + (props.first if first else 0)) * TWIP


def tab_stop(position, props, default):
    """The stop, in pt from the text area's left edge, that a tab after
    text ending at `position` reaches: the nearest beyond it of the custom
    stops, the hanging indent's stop at the left indent and the default
    stops (every `default` twips) beyond the last custom stop."""
    stops = [stop * TWIP for stop in props.tabs]
    found = [stop for stop in stops if stop > position + 0.01]
    if props.first < 0 and props.left * TWIP > position + 0.01:
        found.append(props.left * TWIP)
    step = default * TWIP
    if step > 0:
        last = max(stops + [position])
        found.append(step * (int(last / step + 1e-6) + 1))
    return min(found) if found else None


def label_of(line, props, measure, default):
    """The text before a paragraph's first tab on its first line and the
    stop that tab reaches, or (None, None): without a tab, without
    `measure` or where it has no width for the text."""
    texts = [text for text, _ in line["pieces"]]
    if measure is None or "\t" not in texts:
        return None, None
    width = measure(line["pieces"][:texts.index("\t")])
    if width is None:
        return None, None
    label = " ".join("".join(texts[:texts.index("\t")]).split())
    return label, tab_stop(starts(props, True) + width, props, default)


def parts_of(line, wrap):
    """A line's texts after `wrap` (one or more), each with the ids of
    the footnotes referenced in it and its raised and lowered runs
    (family, size, raise)."""
    text = " ".join(line["text"].split())
    parts = (wrap(text) if wrap else None) or [text]
    found = []
    start = 0
    for index, part in enumerate(parts):
        end = start + len(squash(part))
        last = index == len(parts) - 1
        found.append((
            part,
            [note for note, at in line["refs"] if within(at, start, end, last)],
            [
                run[:3] for run in line["raised"]
                if within(run[3], start, end, last)
            ],
        ))
        start = end
    return found


def within(at, start, end, last):
    """Whether the place `at` of a line's squashed text falls in its part
    from `start` to `end`, the last part taking whatever follows."""
    return start <= at and (at < end or last)


def note_stack(
            separator, notes, styles, numbering, metrics, text_width,
            wrap=None, measure=None
        ):
    """A page's notes area: (lines, rule, height), or None where the model
    has no layout for it (a note that holds a table, a drawing, an equation
    or a frame, a font without metrics, a note not in footnotes.xml).

    `notes` are the page's notes in order, each (id, its `w:footnote`, its
    number, skip, take): the note's lines from its `skip`th on (those
    before stand on earlier pages), `take` of them or, for None, all. The
    separator's paragraphs (`separator`, a `w:footnote`, or None) and the
    notes' are laid out as in a table cell: each paragraph's space before,
    the larger of two spaces between paragraphs (but the separator's space
    after and the first note's space before, which add), borders and line
    boxes;
    `height` adds the last paragraph's space after. A part that goes on
    from an earlier page has no space before of its own, and a part cut
    short ends at its last line. Each line is a dict with `note` (its id),
    `y` (its baseline below the area's top), `above`, `lift` (what its
    raised runs add to `above`), `below`, `text`, `style` and `x`, and on
    a note's first line `text_x`, where its text
    starts after the number (with `measure`, else None); the separator's
    lines are left out. `rule`, from the first border (top or bottom) of a
    separator paragraph, is a dict with `y` (its centre below the area's
    top), `x`, `length`, `width` and `color`, or None."""
    paragraphs = []
    if separator is not None:
        paragraphs += [
            (block, None, None, 0, None) for block in blocks(separator)
        ]
    for note, element, number, skip, take in notes:
        if element is None:
            return None
        paragraphs += [
            (block, note, number, skip, take) for block in blocks(element)
        ]
    lines = []
    rule = None
    y = 0.0
    last = None
    counts = {}
    cut = False
    for paragraph, note, number, skip, take in paragraphs:
        if paragraph.tag != W + "p":
            return None
        props, found, opaque = paragraph_lines(
            paragraph, styles, numbering, own=number
        )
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
            if last[2] is None and note is not None:
                # Word adds the separator's space after to the first
                # note's space before (T115's follow-up Word reading).
                space = after + space
            else:
                space = max(after, space)
        edge = {
            "x": props.left * TWIP,
            "length": text_width - (props.left + props.right) * TWIP,
        }
        if note is None and rule is None and "top" in props.rules:
            _, width, color = props.rules["top"]
            rule = dict(edge, y=y + space + width / 2, width=width, color=color)
        space += props.border_top
        first = True
        shown = dropped = False
        for line in found:
            for part, _, raised in parts_of(line, wrap):
                index = counts.get(note, 0)
                counts[note] = index + 1
                if note is not None and (
                    index < skip
                    or (take is not None and index >= skip + take)
                ):
                    dropped = dropped or index >= skip
                    first = False
                    continue
                if note is not None and index == skip > 0:
                    # Gone on from an earlier page: no space before.
                    space = last[0].after * TWIP if last else 0.0
                edges = box(props, line["fonts"], metrics, raised)
                plain = box(props, line["fonts"], metrics)
                if edges is None or plain is None:
                    return None
                y += space + edges[0]
                if note is not None:
                    end = number_end(line, number, measure)
                    lines.append({
                        "note": note, "y": y, "above": edges[0],
                        "lift": edges[0] - plain[0],
                        "below": edges[1], "text": part, "style": sid,
                        "x": starts(props, first),
                        "text_x": (
                            starts(props, True) + end
                            if index == 0 and end is not None else None
                        ),
                    })
                y += edges[1]
                space = 0.0
                first = False
                shown = True
        if note is not None and not shown:
            continue
        if note is None and rule is None and "bottom" in props.rules:
            gap, width, color = props.rules["bottom"]
            rule = dict(edge, y=y + gap + width / 2, width=width, color=color)
        cut = dropped
        if not dropped:
            y += props.border_bottom
        last = (props, sid, note)
    if last is None:
        return None
    return lines, rule, y + (0.0 if cut else last[0].after * TWIP)


def number_end(line, number, measure):
    """The advance of a note's number at the start of its first line, with
    no character spacing (Word applies none to a `w:footnoteRef` run,
    T115's Word record), and where the next piece is white space with an
    advance, that advance and its character spacing (writer's hair space,
    T115's follow-up Word reading; Word gives a zero-width space, which is
    no white space here, no gap). None without `measure`, where the number
    has no width, or where the line does not start with the number."""
    pieces = line["pieces"]
    if measure is None or not pieces or pieces[0][0] != number:
        return None
    end = measure(pieces[:1])
    if end is None or len(pieces) < 2:
        return end
    text = pieces[1][0]
    if text and not text.strip():
        gap = measure(pieces[1:2])
        if gap:
            spacing = line.get("spacing") or [0.0] * len(pieces)
            end += gap + spacing[1]
    return end


# Headers and footers (T116) ----------------------------------------------

def strip_anchors(root):
    """A copy of `root` without its runs that hold an anchored drawing: a
    page background takes no room in its part."""
    root = copy.deepcopy(root)
    for parent in root.iter():
        for run in list(parent):
            if run.tag != W + "r":
                continue
            drawing = run.find(W + "drawing")
            if drawing is not None and drawing.find(WP + "anchor") is not None:
                parent.remove(run)
    return root


def fill_fields(root, page, pages):
    """A copy of `root` whose PAGE and NUMPAGES fields (complex or simple)
    show `page` and `pages`."""
    root = copy.deepcopy(root)
    values = {"PAGE": str(page), "NUMPAGES": str(pages)}

    def name(instruction):
        words = instruction.split()
        return words[0].upper() if words else ""

    for simple in root.iter(W + "fldSimple"):
        value = values.get(name(attr(simple, "instr") or ""))
        texts = list(simple.iter(W + "t"))
        if value is not None and texts:
            texts[0].text = value
            for text in texts[1:]:
                text.text = ""
    for paragraph in root.iter(W + "p"):
        state = None
        instruction = ""
        first = True
        for run in paragraph.iter(W + "r"):
            for item in run:
                if item.tag == W + "fldChar":
                    kind = attr(item, "fldCharType")
                    if kind == "begin":
                        state = "instruction"
                        instruction = ""
                    elif kind == "separate":
                        state = "result"
                        first = True
                    elif kind == "end":
                        state = None
                elif item.tag == W + "instrText" and state == "instruction":
                    instruction += item.text or ""
                elif item.tag == W + "t" and state == "result":
                    value = values.get(name(instruction))
                    if value is not None:
                        item.text = value if first else ""
                        first = False
    return root


def part_stack(root, styles, numbering, metrics, text_width):
    """A header's or footer's paragraphs laid out as a table cell's: (lines,
    rules, height), `y` below the block's top, or None where the model has
    none (a table, a frame, a drawing that is not one inline picture, a
    font without metrics). Each line is a dict with `y`, `above`, `below`,
    `text` and `style`; each rule (a paragraph border) with `y` (its
    centre), `x` (its left end, pt from the text area's left edge),
    `length`, `width` and `color`: Word's ends, `OVERHANG` past the
    paragraph's indents within `text_width`. `height` adds the last
    paragraph's space after."""
    lines = []
    rules = []
    y = 0.0
    last = None
    for paragraph in blocks(root):
        if paragraph.tag != W + "p":
            return None
        props, found, opaque = paragraph_lines(paragraph, styles, numbering)
        height = picture(paragraph)
        if (opaque and height is None) or props.frame:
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
        # Where Word draws this paragraph's borders: OVERHANG past both
        # ends of its text.
        edge = {
            "x": props.left * TWIP - OVERHANG,
            "length": (
                text_width - (props.left + props.right) * TWIP + 2 * OVERHANG
            ),
        }
        if "top" in props.rules:
            _, width, color = props.rules["top"]
            rules.append(dict(
                edge, y=y + space + width / 2, width=width, color=color
            ))
        space += props.border_top
        for line in found:
            if height is not None:
                edges = picture_box(props, line["fonts"], metrics, height)
            else:
                edges = box(props, line["fonts"], metrics, line["raised"])
            if edges is None:
                return None
            y += space + edges[0]
            lines.append({
                "y": y, "above": edges[0], "below": edges[1],
                "text": " ".join(line["text"].split()), "style": sid,
            })
            y += edges[1]
            space = 0.0
        if "bottom" in props.rules:
            gap, width, color = props.rules["bottom"]
            rules.append(dict(
                edge, y=y + gap + width / 2, width=width, color=color
            ))
        y += props.border_bottom
        last = (props, sid)
    if last is None:
        return [], [], 0.0
    return lines, rules, y + last[0].after * TWIP


class Furniture:
    """The headers and footers of a DOCX's (last) section, from the open
    `archive` and its parsed `document`, `settings` (or None), `styles`
    and `numbering`."""

    def __init__(
                self, archive, document, settings, styles, numbering,
                metrics
            ):
        self.styles = styles
        self.numbering = numbering
        self.metrics = metrics
        self.page = section(document)
        names = archive.namelist()
        targets = {}
        rels = "word/_rels/document.xml.rels"
        if rels in names:
            for rel in ET.fromstring(archive.read(rels)).iter(
                PR + "Relationship"
            ):
                target = rel.get("Target") or ""
                if not target.startswith("/"):
                    target = "word/" + target
                targets[rel.get("Id")] = target.lstrip("/")
        sect = document.find(f"{W}body/{W}sectPr")
        self.parts = {"header": {}, "footer": {}}
        for kind in ("header", "footer"):
            found = [] if sect is None else sect.findall(f"{W}{kind}Reference")
            for ref in found:
                target = targets.get(ref.get(R + "id"))
                if target in names:
                    self.parts[kind][attr(ref, "type") or "default"] = (
                        strip_anchors(ET.fromstring(archive.read(target)))
                    )
        self.even = settings is not None and bool(
            flag(settings.find(W + "evenAndOddHeaders"))
        )
        self.cache = {}

    def part(self, kind, page):
        """The `kind` part ("header" or "footer") page `page` shows, or
        None."""
        if page == 1 and self.page["title_page"]:
            return self.parts[kind].get("first")
        if page % 2 == 0 and self.even:
            return self.parts[kind].get("even")
        return self.parts[kind].get("default")

    def block(self, kind, page, pages=1):
        """The `kind` part on page `page` of `pages`: (lines, rules, top,
        bottom), `y`s from the page's top edge, or None where it has no
        part or the model has no layout for it."""
        root = self.part(kind, page)
        if root is None:
            return None
        key = (kind, id(root), page, pages)
        if key not in self.cache:
            found = part_stack(
                fill_fields(root, page, pages), self.styles, self.numbering,
                self.metrics, self.page["text_width"]
            )
            if found is not None:
                lines, rules, height = found
                if kind == "header":
                    top = self.page["header"]
                else:
                    top = self.page["height"] - self.page["footer"] - height
                found = (
                    [dict(line, y=top + line["y"]) for line in lines],
                    [dict(rule, y=top + rule["y"]) for rule in rules],
                    top, top + height
                )
            self.cache[key] = found
        return self.cache[key]

    def limits(self, page):
        """The body's (top, bottom) on page `page`, pt from the page's top:
        the margins, or the header's block bottom and the footer's block
        top where they reach past them."""
        top = self.page["top"]
        bottom = self.page["height"] - self.page["bottom"]
        header = self.block("header", page)
        footer = self.block("footer", page)
        if header is not None:
            top = max(top, header[3])
        if footer is not None:
            bottom = min(bottom, footer[2])
        return top, bottom

    def placed(self, pages):
        """Every page's header and footer lines and rules, each a dict with
        `page` and `kind` ("header" or "footer") added."""
        lines = []
        rules = []
        for page in range(1, pages + 1):
            for kind in ("header", "footer"):
                found = self.block(kind, page, pages)
                if found is None:
                    continue
                lines += [
                    dict(line, page=page, kind=kind) for line in found[0]
                ]
                rules += [
                    dict(rule, page=page, kind=kind) for rule in found[1]
                ]
        return lines, rules


def model(path, metrics, wrap=None, measure=None, breaks=frozenset()):
    """Word's lines for the DOCX at `path`: (page geometry, lines), each line
    a dict with `text`, `style`, `page`, `segment`, `y` (pt, from the page
    top when `anchored`, else relative within the segment), `above` (pt of
    the box above the baseline), `first` (first line on its page), `note`
    (the footnote it belongs to, else None) and, but on a table's lines,
    `x` (pt from the text area's left edge) and `lift` (the part of
    `above` that raised runs add). A note's first line also has `text_x`
    (`note_stack`). A body paragraph's lines also
    have `para` (its index in the body) and `para_first` (its first line),
    and `label` and `tab_x` (on its first line, its text before its first
    tab and the stop the tab reaches, else None). For `model_keep` (T117)
    a body line also has `block` (its paragraph's or table's index in the
    body), `kind` ("p" or "table"), `line_no` (its line in the paragraph,
    or its row in the table), `keep_next`, `keep_lines` and `widow` (its
    paragraph's or row's keeps) and `forced` (the first on a page a forced
    break started); a table's line has `row` and `cant_split`, and a head
    row's line repeated on a later page `repeat`.
    The geometry's `rules` are the footnote separators' rules, each a dict
    with `page`, `y` (pt from the page top), `x`, `length`, `width` and
    `color`; its `furniture` the header and footer lines of every page,
    each a dict with `page`, `kind` ("header" or "footer"), `y`, `above`,
    `below`, `text` and `style`; its `furniture_rules` their paragraph
    borders, each with `page`, `kind`, `y` (the centre), `x` and `length`
    (Word's ends, `part_stack`), `width` and `color`.

    The model does not break text into lines. `wrap(text)`, when given,
    returns the texts of the lines a line of `text` takes (from another
    format's layout), else None for one line; each gets the same box.
    `measure(pieces)` gives the width in pt of a list of (text, (family,
    size in pt, kerned, ligatures, small caps)), or None; without it
    labels have no tab stop. `breaks` are places, each (block, line_no),
    where a page ends early whatever fits (`model_keep`'s).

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
        footnotes = None
        if "word/footnotes.xml" in names:
            footnotes = ET.fromstring(archive.read("word/footnotes.xml"))
        settings = None
        if "word/settings.xml" in names:
            settings = ET.fromstring(archive.read("word/settings.xml"))
        furniture = Furniture(
            archive, document, settings, styles, numbering, metrics
        )
    separators = {}
    notes = {}
    listed = footnotes.findall(W + "footnote") if footnotes is not None else []
    for note in listed:
        kind = attr(note, "type")
        if kind in ("separator", "continuationSeparator"):
            separators[kind] = note
        elif kind in (None, "normal"):
            notes[attr(note, "id")] = note
    # Word draws the separator footnote above a note gone on from the page
    # before too (T115's follow-up Word reading).
    separator = separators.get("separator")
    default_tab = attr(
        settings.find(W + "defaultTabStop") if settings is not None else None,
        "val"
    )
    default_tab = int(default_tab or 720)
    # Footnotes are numbered in the order of their first references.
    numbers = {}
    for reference in document.iter(W + "footnoteReference"):
        if attr(reference, "id") not in numbers:
            numbers[attr(reference, "id")] = str(len(numbers) + 1)
    page = section(document)
    page["rules"] = []
    result = []
    # A page's notes: `notes` its own, whole but for `cut` (the last of
    # them and the lines of it the page takes), after `carry` (a note gone
    # on from the page before and the lines of it placed there); a page
    # with a cut note is `full` and takes no more body lines.
    state = {
        "page": 1, "segment": 0, "y": furniture.limits(1)[0],
        "anchored": True, "fresh": True, "start": True, "blank": True,
        "notes": [], "carry": None, "cut": None, "full": False,
        "block": None, "kind": None, "keep_next": False,
        "keep_lines": False, "widow": True, "line_no": 0, "forced": True
    }
    stacks = {}

    def bottom():
        """Where the body and the notes area of the page end: the bottom
        margin, or the top of a footer that reaches above it."""
        return furniture.limits(state["page"])[1]

    def stack(ids, cut=None):
        """The notes area of the page's carried note and the notes `ids`,
        the last cut to `cut`'s lines (`note_stack`), or None."""
        key = (state["carry"], tuple(ids), cut)
        if not ids and state["carry"] is None:
            return None
        if key not in stacks:
            entries = []
            if state["carry"] is not None:
                note, skip = state["carry"]
                entries.append(
                    (note, notes.get(note), numbers[note], skip, None)
                )
            for note in ids:
                take = cut[1] if cut and cut[0] == note else None
                entries.append((note, notes.get(note), numbers[note], 0, take))
            stacks[key] = note_stack(
                separator, entries, styles, numbering, metrics,
                page["text_width"], wrap, measure
            )
        return stacks[key]

    def with_notes(refs):
        """The page's notes with the notes `refs` added after them."""
        ids = list(state["notes"])
        for note in refs:
            if note not in ids:
                ids.append(note)
        return ids

    def flush():
        """Places the page's notes at its foot."""
        found = stack(state["notes"], state["cut"])
        state["notes"] = []
        if found is None:
            return
        lines, rule, height = found
        top = bottom() - height
        segment = state["segment"]
        if not state["anchored"]:
            segment = ("notes", state["page"])
        for line in lines:
            result.append({
                "text": line["text"], "style": line["style"],
                "page": state["page"], "segment": segment,
                "y": top + line["y"], "above": line["above"],
                "lift": line["lift"], "anchored": True, "first": False,
                "note": line["note"], "x": line["x"],
                "text_x": line["text_x"],
            })
        if rule is not None:
            page["rules"].append(
                dict(rule, page=state["page"], y=top + rule["y"])
            )

    def new_page(forced=False):
        flush()
        state["forced"] = forced
        state.update(
            page=state["page"] + 1, segment=state["segment"] + 1,
            y=furniture.limits(state["page"] + 1)[0], anchored=True,
            fresh=True, blank=True, carry=state["cut"], cut=None, full=False
        )

    def lose():
        state.update(
            segment=state["segment"] + 1, y=0.0, anchored=False, fresh=False,
            blank=False
        )

    def crosses(y, refs=()):
        """Whether a box ending at `y`, whose line references the notes
        `refs`, starts a new page: the page is full, or the box ends below
        the bottom margin less the page's notes area with those notes."""
        found = stack(with_notes(refs))
        limit = bottom() - (found[2] if found else 0.0)
        return (
            state["anchored"] and not state["fresh"]
            and (state["full"] or y > limit + 0.01)
        )

    def split(y, refs):
        """The cut (note, lines) that keeps a box ending at `y`, whose
        line references the notes `refs`, on the page: the last of them,
        new on the page, gives the page as many of its lines as fit, one
        at least; or None."""
        ids = with_notes(refs)
        if state["full"] or not ids or ids[-1] in state["notes"]:
            return None
        whole = stack(ids)
        if whole is None:
            return None
        count = sum(line["note"] == ids[-1] for line in whole[0])
        for take in range(count - 1, 0, -1):
            found = stack(ids, (ids[-1], take))
            if found is not None and y <= bottom() - found[2] + 0.01:
                return ids[-1], take
        return None

    def record(text, sid, y, above, info=None):
        result.append(dict(
            info or {}, text=text, style=sid, page=state["page"],
            segment=state["segment"], y=y, above=above,
            anchored=state["anchored"],
            first=state["fresh"] or state["blank"], note=None,
            block=state["block"], kind=state["kind"],
            keep_next=state["keep_next"], keep_lines=state["keep_lines"],
            widow=state["widow"], line_no=state["line_no"],
            forced=state["forced"] and (state["fresh"] or state["blank"]),
        ))
        state["line_no"] += 1

    def place(
                text, edges, sid, below, space, keep=True, top=0.0, refs=(),
                info=None
            ):
        """Places one line; returns the part of its box below the
        baseline. A line not kept (a picture's) only takes its space.
        `top` is the part of `below` that is the paragraph's own top
        border, which a line moved to a new page keeps, as at a forced
        break. `refs` are the notes the line references, which go to the
        foot of its page; `info` goes into its record."""
        above, down = edges
        y = state["y"] + below + space + above
        cut = None
        if (state["block"], state["line_no"]) in breaks and not state["fresh"]:
            new_page(True)
            y = state["y"] + top + above
        elif crosses(y + down, refs):
            cut = split(y + down, refs)
            if cut is None:
                new_page()
                y = state["y"] + top + above
        if keep:
            record(text, sid, y, above, info)
        state["notes"] = with_notes(refs)
        if cut is not None:
            state.update(cut=cut, full=True)
        blank = state["blank"] and keep and not text.strip()
        state.update(y=y, fresh=False, start=False, blank=blank)
        return down

    def place_table(rows, rule, last):
        """Places a table's rows (`table_rows`) below the block `last`
        and returns what follows it as a block: no space after, its
        bottom `rule` below. A row that crosses the bottom margin moves
        to the next page, or, unless it has `w:cantSplit`, splits there
        when two of its lines fit and two go on, as widow control has it
        (D47; not read in Word). A body row that goes on to a new page has
        the head rows repeated above it (`w:tblHeader`, C80)."""
        below = space = 0.0
        if last is not None:
            below = last[2]
            space = last[0].after * TWIP
        if state["fresh"] and not state["start"]:
            below = space = 0.0
        edge = state["y"] + below + space
        heads = [row for row in rows if row["header"]]

        def place_lines(index, row, lines, top, info=None):
            state["keep_next"] = row["keep_next"]
            for line in lines:
                state["line_no"] = index
                record(
                    line["text"], line["style"], top + line["y"],
                    line["above"],
                    dict(info or {}, row=index, cant_split=row["cant_split"])
                )
            state.update(fresh=False, start=False, blank=False)

        def turn(index, moved=False):
            """Starts a new page in the table before row `index` (or the
            rest of it) and returns where that row's top goes."""
            new_page(moved)
            if index < len(heads) or not heads:
                return state["y"] + (rows[0]["edge"] if index == 0 else 0.0)
            top = state["y"]
            for head, repeated in enumerate(heads):
                top += repeated["edge"]
                place_lines(head, repeated, repeated["lines"], top, {
                    "repeat": True
                })
                top += repeated["height"]
            return top + rows[len(heads)]["edge"]

        for index, row in enumerate(rows):
            top = edge + row["edge"]
            state["line_no"] = index
            if (state["block"], index) in breaks and not state["fresh"]:
                top = turn(index, True)
            elif crosses(top + row["fit"]):
                lines = row["lines"]
                fit = 0
                while fit < len(lines) and not crosses(
                    top + lines[fit]["y"] + lines[fit]["below"]
                ):
                    fit += 1
                if row["cant_split"] or fit < 2 or len(lines) - fit < 2:
                    top = turn(index)
                else:
                    place_lines(index, row, lines[:fit], top)
                    first = lines[fit]
                    top = turn(index) - (first["y"] - first["above"])
                    lines = lines[fit:]
                    place_lines(index, row, lines, top)
                    edge = top + row["height"]
                    continue
            place_lines(index, row, row["lines"], top)
            edge = top + row["height"]
        state.update(y=edge + rule)
        after = Props()
        after.after = 0
        return after, TABLE, 0.0

    last = None
    body = document.find(W + "body")
    for para, paragraph in enumerate(blocks(body)):
        state.update(block=para, line_no=0)
        if paragraph.tag == W + "tbl":
            state.update(kind="table", keep_next=False, keep_lines=False)
            layout = table_rows(
                paragraph, styles, numbering, metrics, numbers, wrap
            )
            if layout is None:
                lose()
                last = None
            else:
                last = place_table(*layout, last)
            continue
        props, lines, opaque = paragraph_lines(
            paragraph, styles, numbering, numbers
        )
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
        state.update(
            kind="p", keep_next=props.keep_next,
            keep_lines=props.keep_lines, widow=props.widow
        )
        if props.break_before and not state["fresh"]:
            new_page(True)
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
        for number, line in enumerate(lines):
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
            plain = box(props, line["fonts"], metrics)
            if box(props, line["fonts"], metrics, line["raised"]) is None:
                lose()
                below = space = top = 0.0
                continue
            label = tab_x = None
            if number == 0:
                label, tab_x = label_of(line, props, measure, default_tab)
            parts = parts_of(line, wrap)
            for index, (part, refs, raised) in enumerate(parts):
                edges = box(props, line["fonts"], metrics, raised)
                first = number == 0 and index == 0
                info = {
                    "lift": edges[0] - plain[0],
                    "x": starts(props, first), "para": para,
                    "para_first": first, "label": label if first else None,
                    "tab_x": tab_x if first else None,
                }
                below = place(
                    part, edges, sid, below, space, top=top, refs=refs,
                    info=info
                )
                space = top = 0.0
            if line["page_break"]:
                new_page(True)
                below = 0.0
        below += props.border_bottom
        last = (props, sid, below) if not state["fresh"] else None
    # A note cut on the last page goes on on a page of its own.
    if state["cut"] is not None:
        new_page()
    flush()
    page["furniture"], page["furniture_rules"] = furniture.placed(
        state["page"]
    )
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
    for line in page["furniture"]:
        out.append(
            f"p{line['page']} {line['kind']:>6} {line['y']:8.2f} "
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


def forbidden(a, b):
    """Whether Word may not end a page between body lines `a` and `b`, b
    following a (T117, C80): inside a table row with `w:cantSplit`, after
    a row that keeps with the next (a direct `w:keepNext` in it); inside a
    paragraph under `w:keepLines`, or under widow control after its first
    line or before its last; after a `w:keepNext` paragraph's last line.
    A row the model splits keeps two lines on each side already; a head
    row repeated on the next page follows the row before it there."""
    if a["kind"] == "table":
        same = a["block"] == b["block"] and a["line_no"] == b["line_no"]
        if same and not b.get("repeat"):
            return a["cant_split"]
        return a["keep_next"]
    if a["block"] == b["block"]:
        if a["keep_lines"]:
            return True
        return a["widow"] and (a["line_no"] == 0 or b["last"])
    return a["keep_next"]


def model_keep(path, metrics, wrap=None, measure=None, rounds=200):
    """`model` with Word's keep rules (T117, C80): `w:keepNext`,
    `w:keepLines` and widow control, which is on unless `w:widowControl`
    turns it off, as in Word's own Normal style (not read in Word). Where
    a page ends at a place `forbidden` forbids, the page ends instead at
    the latest allowed place above it on the same page, and where there is
    none, where it did: Word gives up the keeps of a chain that fills a
    page. A page that starts at a forced break (`w:pageBreakBefore`, a
    page break, or one of these) is not moved. Returns (page geometry,
    lines, breaks): `breaks` are the places, each (block, line), where the
    model ended a page early."""
    breaks = set()
    for _ in range(rounds):
        page, lines = model(path, metrics, wrap, measure, frozenset(breaks))
        found = keep_break(lines)
        if found is None or found in breaks:
            return page, lines, breaks
        breaks.add(found)
    raise RuntimeError("keep rules did not settle")


def keep_break(lines):
    """The first page end among the body lines `lines` that the keep rules
    forbid, moved up to the latest allowed place on its page, as (block,
    line) of the line that then starts the next page; or None."""
    body = [
        line for line in lines
        if line.get("note") is None and line.get("block") is not None
        and line["anchored"]
    ]
    for index, line in enumerate(body):
        after = body[index + 1] if index + 1 < len(body) else None
        line["last"] = (
            after is None or after["block"] != line["block"]
            or line["kind"] == "table"
        )
    for index in range(1, len(body)):
        a, b = body[index - 1], body[index]
        if b["page"] == a["page"] or b["forced"] or not forbidden(a, b):
            continue
        for back in range(index - 1, 0, -1):
            x, y = body[back - 1], body[back]
            if x["page"] != a["page"] or y["page"] != a["page"]:
                break
            # A repeated head row stands only where a page starts.
            if not y.get("repeat") and not forbidden(x, y):
                return y["block"], y["line_no"]
    return None
