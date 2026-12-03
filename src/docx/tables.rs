//! DOCX table rendering (docx-output.md §4.12).

use crate::design::{Design, Pt, TableWidth, defaults};
use crate::ir::{Align, Block, ColumnSpec, Row, TableCell, plain_text};

use super::design::{eighths, face_run, hex, palette, twips};
use super::lines::FaceQuery;
use super::styles::StyleKind;
use super::{Container, Emitter, xml};

/// `[design.table]` as Word writes it (R13 §3.4 M10; T114): each key the
/// design's, else layer 0's.
pub(crate) struct TableLook {
    /// The outer rules' width in eighths of a point (`w:sz`), 0 for none.
    pub(crate) outer: u32,
    /// The header rule's width in eighths of a point, 0 for none.
    pub(crate) header: u32,
    /// The rules' colour, Word's hex.
    pub(crate) colour: String,
    /// A cell's left and right margin, twips.
    pub(crate) inset: u32,
    /// The head rows and the header cells are bold.
    pub(crate) bold: bool,
    /// The head rows' fill, Word's hex.
    pub(crate) fill: Option<String>,
    /// How wide a table is whose columns have no width of their own.
    pub(crate) width: TableWidth,
    /// The space above and below a table that no caption heads, twips
    /// (C31).
    pub(crate) before: u32,
    /// See [`Self::before`].
    pub(crate) after: u32,
}

impl TableLook {
    pub(crate) fn of(design: &Design) -> Self {
        let (own, layer) = (&design.table, &defaults::builtin().table);
        // Word draws a line border from 0.25 to 12 pt (`w:sz` 2 to 96).
        let rule = |width: Option<Pt>| match width {
            Some(width) if width.0 > 0.0 => eighths(width).clamp(2, 96),
            _ => 0,
        };
        let space =
            |own: Option<Pt>, layer: Option<Pt>| own.or(layer).map_or(0, twips);
        Self {
            outer: rule(own.rules.outer.or(layer.rules.outer)),
            header: rule(own.rules.header.or(layer.rules.header)),
            colour: own
                .rule_color
                .or(layer.rule_color)
                .map_or_else(|| palette(design, "text"), hex),
            inset: space(own.inset_x, layer.inset_x),
            bold: own
                .header_weight
                .or(layer.header_weight)
                .is_some_and(|weight| weight.0 >= 600),
            fill: own.header_fill.or(layer.header_fill).map(hex),
            width: own.width.or(layer.width).unwrap_or(TableWidth::Full),
            before: space(own.space_before, layer.space_before),
            after: space(own.space_after, layer.space_after),
        }
    }

    /// A border on `side` of `sz` eighths in the rules' colour, `nil` for
    /// none.
    pub(crate) fn border(&self, side: &str, sz: u32) -> String {
        if sz == 0 {
            return format!("<w:{side} w:val=\"nil\"/>");
        }
        format!(
            "<w:{side} w:val=\"single\" w:sz=\"{sz}\" w:space=\"0\" w:color=\"{}\"/>",
            self.colour
        )
    }

    /// The head rows' fill as a `w:shd`.
    pub(crate) fn shading(&self) -> Option<String> {
        self.fill.as_ref().map(|fill| {
            format!(
                "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{fill}\"/>"
            )
        })
    }
}

#[derive(Clone, Copy)]
struct Merge {
    colspan: usize,
    remaining: u32,
}

#[derive(Clone, Copy)]
enum CellContent<'a> {
    Source(&'a TableCell),
    Continuation,
    Empty,
}

struct Cell<'a> {
    column: usize,
    colspan: usize,
    content: CellContent<'a>,
}

struct PlannedRow<'a> {
    head: bool,
    body: bool,
    cells: Vec<Cell<'a>>,
}

#[derive(Default)]
struct Plan<'a> {
    rows: Vec<PlannedRow<'a>>,
    dropped: usize,
}

impl<'a> Plan<'a> {
    fn section(
        &mut self, rows: &'a [Row], columns: usize, head: bool, body: bool,
    ) {
        // Rowspans belong to their row group, just as in the IR validator.
        let mut active = vec![None::<Merge>; columns];
        for row in rows {
            let mut occupied = vec![false; columns];
            let mut cells = Vec::new();
            let mut next = vec![None; columns];
            for (column, merge) in active.iter().enumerate() {
                let Some(merge) = merge else { continue };
                occupied[column..column + merge.colspan].fill(true);
                cells.push(Cell {
                    column,
                    colspan: merge.colspan,
                    content: CellContent::Continuation,
                });
                if merge.remaining > 1 {
                    next[column] = Some(Merge {
                        remaining: merge.remaining - 1,
                        ..*merge
                    });
                }
            }
            let mut cursor = 0;
            for cell in &row.cells {
                while cursor < columns && occupied[cursor] {
                    cursor += 1;
                }
                let span =
                    usize::try_from(cell.colspan.max(1)).unwrap_or(usize::MAX);
                let end = cursor.checked_add(span);
                let Some(end) = end.filter(|&end| end <= columns) else {
                    self.dropped += 1;
                    continue;
                };
                if occupied[cursor..end].iter().any(|&slot| slot) {
                    self.dropped += 1;
                    continue;
                }
                occupied[cursor..end].fill(true);
                cells.push(Cell {
                    column: cursor,
                    colspan: span,
                    content: CellContent::Source(cell),
                });
                if cell.rowspan > 1 {
                    next[cursor] = Some(Merge {
                        colspan: span,
                        remaining: cell.rowspan - 1,
                    });
                }
                cursor = end;
            }
            for (column, occupied) in occupied.into_iter().enumerate() {
                if !occupied {
                    cells.push(Cell {
                        column,
                        colspan: 1,
                        content: CellContent::Empty,
                    });
                }
            }
            cells.sort_by_key(|cell| cell.column);
            self.rows.push(PlannedRow { head, body, cells });
            active = next;
        }
    }
}

fn plan(block: &Block) -> Plan<'_> {
    let mut plan = Plan::default();
    if let Block::Table { columns, head, body, foot, .. } = block {
        plan.section(head, columns.len(), true, false);
        plan.section(body, columns.len(), false, true);
        plan.section(foot, columns.len(), false, false);
    }
    plan
}

/// Original cells retained by the exact grid plan used for emission.
///
/// The content prepass must not allocate notes or bookmarks from dropped cells.
pub(crate) fn rendered_cells(block: &Block) -> Vec<&TableCell> {
    plan(block)
        .rows
        .into_iter()
        .flat_map(|row| row.cells)
        .filter_map(|cell| match cell.content {
            CellContent::Source(source) => Some(source),
            CellContent::Continuation | CellContent::Empty => None,
        })
        .collect()
}

/// A table's column grid and widths.
struct Grid {
    /// The grid's columns, twips.
    columns: Vec<u32>,
    /// The complete `w:tblW`.
    width: String,
    /// The layout is fixed: every column has a width of its own.
    fixed: bool,
    /// Which columns have a width of their own; a cell that spans another
    /// takes Word's automatic width, which autofit gives it by content.
    given: Vec<bool>,
}

/// The grid of `columns` in `available` twips (D30, C37). Given widths are
/// kept: all given, the layout is fixed and the table is their sum wide (at
/// most the text width). Without widths a `full` table is the text width,
/// its columns shared by content (Word's autofit; the grid's equal shares
/// are a start), and a `content` table as wide as its content. Where some
/// columns have widths, the others share what they leave. Inside a
/// container (`dxa`) the table's width is in twips, since a percentage is
/// of the whole text width.
fn grid(
    columns: &[ColumnSpec], available: u32, mode: TableWidth, dxa: bool,
) -> Grid {
    let auto = || "<w:tblW w:w=\"0\" w:type=\"auto\"/>".to_owned();
    let share = |fraction: f64| {
        if dxa {
            let width = (fraction * f64::from(available)).round() as u32;
            format!("<w:tblW w:w=\"{width}\" w:type=\"dxa\"/>")
        } else {
            let percent = (fraction * 5000.0).round() as u32;
            format!("<w:tblW w:w=\"{percent}\" w:type=\"pct\"/>")
        }
    };
    let given: Vec<_> = columns.iter().map(|c| c.width.is_some()).collect();
    if columns.is_empty() {
        return Grid {
            columns: Vec::new(),
            width: auto(),
            fixed: false,
            given,
        };
    }
    let fractions: Vec<f64> = columns
        .iter()
        .map(|column| column.width.map_or(0.0, f64::from))
        .collect();
    let sum: f64 = fractions.iter().sum();
    let scale = if sum > 1.0 { 1.0 / sum } else { 1.0 };
    let mut grid: Vec<u32> = fractions
        .iter()
        .map(|fraction| {
            (fraction * scale * f64::from(available)).round() as u32
        })
        .collect();
    if given.iter().all(|&given| given) {
        let width = share(sum.min(1.0));
        return Grid { columns: grid, width, fixed: true, given };
    }
    let taken = grid.iter().copied().fold(0u32, u32::saturating_add);
    let rest = available.saturating_sub(taken);
    let open = given.iter().filter(|&&given| !given).count();
    let count = u32::try_from(open).unwrap_or(u32::MAX);
    let mut left = open;
    for (width, given) in grid.iter_mut().zip(&given) {
        if !given {
            left -= 1;
            *width = rest / count + if left == 0 { rest % count } else { 0 };
        }
    }
    let width = match mode {
        TableWidth::Full => share(1.0),
        TableWidth::Content => auto(),
    };
    Grid { columns: grid, width, fixed: false, given }
}

/// The `w:jc` that puts a cell's text on `align`'s physical side, as the
/// PDF and HTML do: Word reads left and right as start and end in a
/// right-to-left paragraph (T118's Word record). A column without an
/// alignment keeps its style's, the start side.
fn alignment(align: Align, rtl: bool) -> Option<&'static str> {
    match (align, rtl) {
        (Align::Default, _) => None,
        (Align::Left, false) | (Align::Right, true) => Some("left"),
        (Align::Center, _) => Some("center"),
        (Align::Right, false) | (Align::Left, true) => Some("right"),
    }
}

impl Emitter<'_> {
    /// Emits editable rows, including explicit grid-span and merge cells.
    ///
    /// The Table style draws `[design.table]`'s rules on the first head row
    /// (`firstRow`); the other head rows take its look as direct formatting,
    /// the rule under the last (D31, C36). Inside a list item, a quote, a
    /// callout or a design div the table starts at the container's text
    /// (`w:tblInd`, C39). The space around it is its neighbours'
    /// ([`Self::separate_table`], `table_after`; C38).
    pub(crate) fn table(&mut self, block: &Block, figure: Option<&Block>) {
        let Block::Table { columns, head, foot, attrs, span, .. } = block
        else {
            return;
        };
        let (figure_attrs, caption) = match figure {
            Some(Block::Figure { attrs, caption, .. }) => (
                Some(attrs),
                caption.as_ref().map(|caption| plain_text(caption)),
            ),
            _ => (None, None),
        };
        let custom = attrs.pairs.get("custom-style").or_else(|| {
            figure_attrs.and_then(|attrs| attrs.pairs.get("custom-style"))
        });
        let ours = custom.is_none();
        let style = match custom {
            Some(name) => self.styles.custom(name, StyleKind::Table, None),
            None => self.styles.ensure("Table", StyleKind::Table),
        };
        let look = TableLook::of(self.design);
        // The table's edge is where the container's text starts; in
        // compatibility mode 15 `w:tblInd` measures to that edge.
        let left = u32::try_from(self.text_left()).unwrap_or(0);
        let right = u32::try_from(self.container_right()).unwrap_or(0);
        let available = self
            .available_width_twips()
            .saturating_sub(left.saturating_add(right))
            .max(1);
        let grid = grid(columns, available, look.width, left + right > 0);
        let flags = (u8::from(!head.is_empty()) * 0x20)
            | (u8::from(!foot.is_empty()) * 0x40);
        let properties = xml::TableProps {
            style: Some(style),
            width: Some(grid.width.clone()),
            indent: (left > 0)
                .then(|| format!("<w:tblInd w:w=\"{left}\" w:type=\"dxa\"/>")),
            layout_fixed: grid.fixed,
            look: Some(format!(
                "<w:tblLook w:firstRow=\"{}\" w:lastRow=\"{}\" w:firstColumn=\"0\" w:lastColumn=\"0\" w:noHBand=\"0\" w:noVBand=\"0\" w:val=\"{flags:04X}\"/>",
                u8::from(!head.is_empty()),
                u8::from(!foot.is_empty()),
            )),
            caption: caption.map(|caption| {
                format!("<w:tblCaption w:val=\"{}\"/>", xml::escape(&caption),)
            }),
            bidi_visual: self.lang.is_rtl(),
            ..Default::default()
        };
        let plan = plan(block);
        for _ in 0..plan.dropped {
            let diagnostic = self.diagnostics.warn(
                "unsupported-construct",
                "table cell exceeds the column grid or overlaps a rowspan; cell dropped",
            );
            diagnostic.span =
                span.clone().or_else(|| self.content.span.clone());
            diagnostic.path = Some(
                diagnostic
                    .span
                    .as_ref()
                    .and_then(|span| span.file.clone())
                    .unwrap_or_else(|| self.doc.source.path.clone()),
            );
        }
        // A cell's text is its width less the margins: the Table style's
        // inset, else Normal Table's 108 twips a side.
        let margins = if ours { 2 * look.inset } else { 216 };
        let heads = plan.rows.iter().filter(|row| row.head).count();
        let rows = plan.rows.len();
        self.buffer().push_str("<w:tbl>");
        self.buffer().push_str(&properties.to_xml());
        self.buffer().push_str("<w:tblGrid>");
        for width in &grid.columns {
            self.buffer().push_str(&format!("<w:gridCol w:w=\"{width}\"/>"));
        }
        self.buffer().push_str("</w:tblGrid>");
        let compact = self.styles.ensure("Compact", StyleKind::Paragraph);
        // The head rows' and the header cells' face, as the Table style's
        // `firstRow` sets the first head row in (`paint_table`, C77); with
        // no family to look it up in, bold from 600 up, as there.
        let head = match super::design::table_head(self.design) {
            Some(FaceQuery { family, weight, italic }) => {
                face_run(self.styles.lines(), Some(family), weight, italic)
            }
            None => xml::RunProps { bold: look.bold, ..Default::default() },
        };
        // C70, D47: inside a block with a keep key every row stays whole
        // and with the next (`Emitter::release_last` lets the block's last
        // go); a head row stays with the row after it everywhere.
        let kept = self.content.body.kept();
        for (index, row) in plan.rows.into_iter().enumerate() {
            let (bottom, direct) = if ours && row.head {
                (head_rule(&look, index, heads, rows), index > 0)
            } else {
                (None, false)
            };
            self.buffer().push_str("<w:tr>");
            let properties =
                xml::RowProps { cant_split: kept, header: row.head };
            let keep_next = kept || (row.head && index + 1 < rows);
            self.buffer().push_str(&properties.to_xml());
            for cell in row.cells {
                let spanned = cell.column..cell.column + cell.colspan;
                let width = grid.columns[spanned.clone()]
                    .iter()
                    .copied()
                    .fold(0u32, u32::saturating_add);
                let source = match cell.content {
                    CellContent::Source(source) => Some(source),
                    _ => None,
                };
                let merge = match cell.content {
                    CellContent::Continuation => Some("continue"),
                    CellContent::Source(source) if source.rowspan > 1 => {
                        Some("restart")
                    }
                    _ => None,
                };
                let preferred = if grid.given[spanned].iter().all(|&g| g) {
                    format!("<w:tcW w:w=\"{width}\" w:type=\"dxa\"/>")
                } else {
                    "<w:tcW w:w=\"0\" w:type=\"auto\"/>".to_owned()
                };
                let properties = xml::CellProps {
                    width: Some(preferred),
                    grid_span: (cell.colspan > 1)
                        .then_some(cell.colspan as u32),
                    v_merge: merge,
                    borders: bottom.as_ref().map(|bottom| {
                        format!("<w:tcBorders>{bottom}</w:tcBorders>")
                    }),
                    shading: direct.then(|| look.shading()).flatten(),
                    ..Default::default()
                };
                self.buffer().push_str("<w:tc>");
                self.buffer().push_str(&properties.to_xml());
                let align = source
                    .and_then(|source| source.align)
                    .unwrap_or(columns[cell.column].align);
                let mut properties = xml::ParaProps {
                    style: Some(compact.clone()),
                    keep_next,
                    keep_lines: kept,
                    jc: alignment(align, self.lang.is_rtl()),
                    ..Default::default()
                };
                self.inherit_cell_look(&mut properties);
                self.buffer().push_str("<w:p>");
                self.buffer().push_str(&properties.to_xml());
                if let Some(source) = source {
                    // A head row's cells are in the head's face, the first
                    // by the style; so are header cells elsewhere (D31).
                    let weighted = ours && (row.head || source.header);
                    let props = if weighted && (direct || !row.head) {
                        head.clone()
                    } else {
                        let bold = !ours && source.header && row.body;
                        xml::RunProps { bold, ..Default::default() }
                    };
                    // Strong inside looks its face up from the cell's (C78).
                    self.content.body.paragraph_face = weighted
                        .then(|| head.face.clone())
                        .flatten()
                        .or_else(|| self.styles.face_query(&compact));
                    let previous_width = self.table_width_twips;
                    self.table_width_twips =
                        Some(width.saturating_sub(margins));
                    self.containers.push(Container::TableCell);
                    self.inlines(&source.inlines, &props);
                    self.containers.pop();
                    self.table_width_twips = previous_width;
                    self.content.body.paragraph_face = None;
                }
                self.buffer().push_str("</w:p></w:tc>");
            }
            self.buffer().push_str("</w:tr>");
        }
        self.buffer().push_str("</w:tbl>");
        // The space below a table the next paragraph holds (C38); a table
        // figure's is Figure's (`figure`).
        self.content.body.table_after = Some(look.after);
    }
}

/// The direct bottom border of head row `index` of `heads`, in a table of
/// `rows` (C36): the Table style's `firstRow` draws the header rule under
/// the first row, so with more head rows the first has none and the last
/// draws it; a table of head rows only ends with the outer rule, which the
/// first row's header rule would replace.
fn head_rule(
    look: &TableLook, index: usize, heads: usize, rows: usize,
) -> Option<String> {
    let last = index + 1 == heads;
    if last && heads == rows {
        // The table's own bottom border holds for a later row.
        return (index == 0 && look.header > 0)
            .then(|| look.border("bottom", look.outer));
    }
    if index == 0 {
        return (!last && look.header > 0).then(|| look.border("bottom", 0));
    }
    (last && look.header > 0).then(|| look.border("bottom", look.header))
}
