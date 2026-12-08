//! Document body and block rendering (docx-output.md §4.1–§4.7).
//! Owner: T40.

use crate::design::{
    Design, FrameAnchor, Pt, Style, defaults, normalise_style_key,
};
use crate::docx::design::{
    design_style, face_run, half_points, hex, palette, twips,
};
use crate::html::highlight::{SyntaxChoice, resolve_syntax};
use crate::ir::{
    Attrs, Block, Cell, DefinitionItem, Document, FigureKind, Inline, ListItem,
    ListKind, OutputKind,
};
use crate::markdown::code::CodeAttrs;
use crate::resolve::{Term, term};

use super::code::{self, CodeBox};
use super::styles::StyleTable;
use super::tables::TableLook;
use super::xml::{self, ParaProps, RunProps};
use super::{Container, Emitter, StyleKind};

pub use super::code::SCOPE_TOKENS;

/// Context that is temporarily replaced when emitting a footnote part.
#[derive(Default)]
pub(crate) struct BodyState {
    lists: Vec<ListFrame>,
    in_abstract: bool,
    /// A page break that the next paragraph's properties carry.
    pending_page_break: bool,
    /// The open divs of design styles with a space key, innermost last.
    divs: Vec<DivBlock>,
    /// The open blocks (divs, quotes, callouts) whose design style has a
    /// keep key, innermost last: whether each keeps its block with the next
    /// (C70).
    keeps: Vec<bool>,
    /// The space after (twips) of the listing figure whose code comes
    /// next, which that code paragraph carries (design.md §8.5).
    pub(crate) listing_after: Option<u32>,
    /// The space before (twips) of an uncaptioned listing figure whose
    /// code comes next, which that code paragraph carries, at least.
    pub(crate) listing_before: Option<u32>,
    /// The space after (twips) of the table figure just written, which the
    /// next paragraph carries as its space before (design.md §8.5).
    pub(crate) table_after: Option<u32>,
    /// The space before (twips) of the sub-figure group whose first
    /// paragraph comes next, which that paragraph carries, at least
    /// (design.md §8.5).
    pub(crate) figure_before: Option<u32>,
    /// The style of the rule paragraph just written, whose exact line the
    /// next paragraph's space before gives up when it is the larger space
    /// (C8; `rule_line_space`).
    rule_before: Option<String>,
    /// The space before (twips) of the outermost block quote or spaced
    /// design div whose first block at any depth comes next, where that
    /// block writes a paragraph of a style of its own or a callout
    /// ([`top_block`]): it takes the space in place of its own (C9, C74,
    /// C147; `styled_blocks`).
    quote_top: Option<u32>,
    /// Where the last paragraph's properties start in its buffer (just
    /// after `<w:p>`) and what they are, so a sub-figure group can lay its
    /// space after on its last block (design.md §8.5).
    last_paragraph: Option<(usize, ParaProps)>,
    /// The last paragraph is the text of a tight list's item, with List
    /// Item's spaces (its style's, or direct ones in a container's style).
    last_tight: bool,
    /// The styles of the open callouts, innermost last, whose bar a
    /// paragraph of another style inside them carries (C20).
    callouts: Vec<String>,
    /// The bottom padding and the space after (twips) of the callout just
    /// written: the next paragraph's space before, where larger than the
    /// space after, holds the padding too (C21).
    callout_below: Option<(u32, u32)>,
    /// The next code box takes the alternate borders, so that two adjacent
    /// boxes never form one Word border group ([`CodeBox::borders`]).
    code_parity: bool,
    /// The callout just written ends with a table, which cannot hold the
    /// space below the callout: the next paragraph holds the bottom padding
    /// and the larger of the callout's space after and its own (C39).
    callout_table: bool,
    /// The paragraphs started so far, to tell a table at a container's top
    /// edge: none started since the container's content began.
    paragraphs: usize,
    /// The open containers whose own spaces hold at their edges, innermost
    /// last (C39).
    edges: Vec<Edge>,
    /// The alignment (`w:jc`) and size (half-points) that the open styled
    /// containers which set one give the blocks inside them, innermost last
    /// (C69): a paragraph whose own style sets neither takes the innermost
    /// of each, as HTML's and the PDF's blocks inherit them.
    looks: Vec<(Option<&'static str>, Option<u32>)>,
    /// The size (half-points) the open paragraph's runs take from
    /// [`Self::looks`], where neither the run nor its character style sets
    /// one.
    pub(crate) run_size: Option<u32>,
    /// The face the open paragraph's style was looked up in, where it sets
    /// a weight (C77), which Strong inside it looks up 300 heavier (C78).
    /// A table's cell paragraphs, which `start_paragraph` does not write,
    /// set it too.
    pub(crate) paragraph_face: Option<super::lines::FaceQuery>,
}

impl BodyState {
    /// The style of the paragraph last started, which a run is written
    /// into while it is open.
    pub(crate) fn paragraph_style(&self) -> Option<&str> {
        self.last_paragraph.as_ref()?.1.style.as_deref()
    }

    /// Whether a block whose design style has a keep key is open: its
    /// paragraphs and table rows keep together and with the next (C70).
    pub(crate) fn kept(&self) -> bool {
        !self.keeps.is_empty()
    }
}

/// The content of an open container whose own spaces hold at its edges
/// (C39): a block quote, a design div, a notebook cell's output.
#[derive(Clone, Copy)]
struct Edge {
    /// [`BodyState::paragraphs`] when the content began.
    paragraphs: usize,
    /// The container's space before (twips), which the paragraph above
    /// holds, at least, when a table starts the content; `None` keeps that
    /// paragraph's own (a notebook output, a block P from the cell's other
    /// parts).
    before: Option<u32>,
}

/// An open div of a design style with a space key (design.md §8.5).
struct DivBlock {
    /// The div's paragraph style identifier.
    style: String,
    /// The space before and after (twips) its paragraphs keep between
    /// themselves.
    inner: (u32, u32),
    /// [`BodyState::paragraphs`] when the div began.
    start: usize,
    /// A table has been written in it, which [`BodyState::paragraphs`]
    /// does not count (`separate_table`).
    tabled: bool,
    /// The paragraphs written with the div's style so far.
    paragraphs: Vec<DivParagraph>,
}

/// One paragraph of an open [`DivBlock`], as `start_paragraph` wrote it.
struct DivParagraph {
    /// Offset of its `w:pPr` in the part's buffer.
    at: usize,
    /// [`BodyState::paragraphs`] once it started: its number in the part.
    number: usize,
    /// It is an item of a tight list inside the div.
    tight: bool,
    /// It is the last paragraph of a tight list that ends with P below
    /// ([`Emitter::end_tight_list`]).
    list_end: bool,
    props: ParaProps,
}

/// The parts of the title block, to find the last one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TitlePart {
    Title,
    Subtitle,
    Author(usize),
    Date,
}

struct ListFrame {
    level: u8,
    number: u32,
    first: bool,
    checked: Option<bool>,
    /// The list this item belongs to is tight.
    tight: bool,
    /// The item is its list's first.
    opening: bool,
}

impl Emitter<'_> {
    /// Writes metadata before the body in the fixed title-block order.
    pub(crate) fn document(&mut self) {
        let doc = self.doc;
        let meta = &doc.meta;
        let beside = self.content.beside_title.clone();
        // The rule that closes the title block goes under its last part.
        let last = if meta.date.is_some() {
            TitlePart::Date
        } else if !meta.authors.is_empty() {
            TitlePart::Author(meta.authors.len() - 1)
        } else if meta.subtitle.is_some() {
            TitlePart::Subtitle
        } else {
            TitlePart::Title
        };
        if let Some(title) = &meta.title {
            self.title_part(title, "Title", last == TitlePart::Title);
            for &index in &beside {
                self.moved_block(&doc.blocks[index]);
            }
        }
        if let Some(subtitle) = &meta.subtitle {
            self.title_part(subtitle, "Subtitle", last == TitlePart::Subtitle);
        }
        let block = &self.design.title_block;
        // The name's face, in the Author paragraphs' family (C77).
        let name = match block.name_weight {
            Some(weight) if !meta.authors.is_empty() => {
                let id = self.styles.ensure("Author", StyleKind::Paragraph);
                let family = self.styles.family_of(&id);
                let italic = self.styles.italic_of(&id);
                face_run(self.styles.lines(), family, weight, italic)
            }
            _ => RunProps::default(),
        };
        let contact = RunProps {
            size: block.affiliation_size.map(half_points),
            color: block.affiliation_color.map(hex),
            ..Default::default()
        };
        for (index, author) in meta.authors.iter().enumerate() {
            let style = self.styles.ensure("Author", StyleKind::Paragraph);
            let mut props =
                ParaProps { style: Some(style), ..Default::default() };
            if last == TitlePart::Author(index) {
                self.close_title(&mut props);
            }
            // A last line of contact details is set in their size, as the
            // PDF and HTML set it: Word's paragraph mark joins that line,
            // an id's alone too (D57).
            if author.affiliation.is_some()
                || author.email.is_some()
                || author.id.is_some()
            {
                props.mark =
                    Some(contact.to_xml()).filter(|xml| !xml.is_empty());
            }
            self.start_paragraph(props);
            self.body_text(&author.name, &name);
            // A break joins the line it ends, so it takes that line's size.
            let break_after = |line: &RunProps| {
                format!("<w:r>{}<w:br/></w:r>", line.to_xml())
            };
            if let Some(affiliation) = &author.affiliation {
                let line = break_after(&name);
                self.buffer().push_str(&line);
                self.body_text(affiliation, &contact);
            }
            if let Some(email) = &author.email {
                let line = if author.affiliation.is_some() {
                    break_after(&contact)
                } else {
                    break_after(&name)
                };
                self.buffer().push_str(&line);
                self.inlines(
                    &[Inline::Link {
                        url: format!("mailto:{email}"),
                        title: None,
                        inlines: vec![Inline::Text { text: email.clone() }],
                        attrs: Attrs {
                            classes: vec!["author-email".into()],
                            ..Attrs::default()
                        },
                    }],
                    &contact,
                );
            }
            // The id is plain text on a line of its own (D57).
            if let Some(id) = &author.id {
                let line =
                    if author.affiliation.is_some() || author.email.is_some() {
                        break_after(&contact)
                    } else {
                        break_after(&name)
                    };
                self.buffer().push_str(&line);
                self.body_text(id, &contact);
            }
            self.end_paragraph();
        }
        if let Some(date) = &meta.date {
            self.title_part(date, "Date", last == TitlePart::Date);
        }
        if let Some(blocks) = &meta.abstract_ {
            let title = meta
                .vars
                .get("abstract-title")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| term(&self.lang, Term::Abstract));
            self.body_text_paragraph(&title, "Abstract Title");
            let style = self.styles.ensure("Abstract", StyleKind::Paragraph);
            self.containers.push(Container::Style(style));
            self.content.body.in_abstract = true;
            self.blocks(blocks);
            self.content.body.in_abstract = false;
            self.containers.pop();
        }
        let columns = self.column_start();
        self.sibling_blocks(&doc.blocks, columns, &beside);
        // Taking back a trailing break can leave the body ending in a
        // table, which the block sequence then closes.
        self.finish_sections();
        self.finish_block_sequence();
    }

    /// Writes a top-level block away from its place in the body.
    fn moved_block(&mut self, block: &Block) {
        let previous_span = self.content.span.clone();
        if let Some(span) = block.span() {
            self.content.span = Some(span.clone());
        }
        self.block(block, false);
        self.content.span = previous_span;
    }

    /// Writes siblings, preserving paragraph adjacency across raw blocks.
    pub(crate) fn blocks(&mut self, blocks: &[Block]) {
        self.sibling_blocks(blocks, None, &[]);
    }

    /// [`Self::blocks`]; for the body's top level, `columns` is the index of
    /// the first block of a multi-column body (columns.rs), and `skip` holds
    /// the indices of blocks already written beside the title.
    fn sibling_blocks(
        &mut self, blocks: &[Block], columns: Option<usize>, skip: &[usize],
    ) {
        let mut preceding_paragraph = false;
        for (index, block) in blocks.iter().enumerate() {
            if skip.contains(&index) {
                continue;
            }
            if columns.is_some_and(|start| index >= start) {
                self.column_section_for(block);
            }
            let previous_span = self.content.span.clone();
            if let Some(span) = block.span() {
                self.content.span = Some(span.clone());
            }
            // Blocks written beside the title are not next in the body.
            let rest = blocks
                .iter()
                .enumerate()
                .skip(index + 1)
                .filter(|(at, _)| !skip.contains(at))
                .map(|(_, block)| block);
            let page_break = matches!(block, Block::PageBreak { .. });
            if page_break
                && !skip.is_empty()
                && rest.clone().all(writes_nothing)
            {
                // Before only the divs written beside the title, the break
                // ends Word's body and would make an empty page (D66, C99).
            } else if page_break
                && !self.body.is_empty()
                && next_starts_own_paragraph(rest)
            {
                // Once the body has begun. A break that opens it stays a
                // paragraph of its own (`block`), which makes a blank first
                // page as the PDF and HTML do, where the first paragraph
                // would ignore `w:pageBreakBefore` (C114).
                self.content.body.pending_page_break = true;
                // A table's space below ends with its page (C38).
                self.content.body.table_after = None;
            } else {
                self.block(block, preceding_paragraph);
            }
            self.content.span = previous_span;
            if !matches!(block, Block::Raw { .. }) {
                preceding_paragraph = matches!(block, Block::Paragraph { .. });
            }
        }
    }

    fn block(&mut self, block: &Block, preceding_paragraph: bool) {
        match block {
            Block::Paragraph { inlines, .. } => {
                if !inlines.is_empty() {
                    let style = self.paragraph_style(preceding_paragraph);
                    self.inline_paragraph(inlines, style, false);
                }
            }
            Block::Heading { level, inlines, attrs, number, .. } => {
                self.heading(*level, inlines, attrs, number.as_deref());
            }
            Block::BlockQuote { blocks, .. } => {
                let style = if self.containers.contains(&Container::Footnote) {
                    "Footnote Block Text"
                } else {
                    "Block Text"
                };
                self.styled_blocks(blocks, style, false);
            }
            Block::List { kind, tight, items, .. } => {
                self.list(kind, *tight, items);
            }
            Block::DefinitionList { items, .. } => self.definitions(items),
            Block::CodeBlock { lang, text, attrs, .. } => {
                let bookmark =
                    attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
                self.code_block(lang.as_deref(), text, attrs);
                self.end_bookmark(bookmark);
            }
            Block::Callout { kind, title, blocks, attrs, .. } => {
                self.callout(kind, title.as_deref(), blocks, attrs);
            }
            Block::Div { blocks, attrs, .. } => self.div(blocks, attrs),
            Block::Cell(cell) => self.cell(cell),
            Block::Raw { format, text, .. } if format == "openxml" => {
                self.raw_openxml(text, false);
            }
            Block::Raw { .. } => {}
            Block::ThematicBreak { .. } => {
                let style =
                    self.styles.ensure("Horizontal Rule", StyleKind::Paragraph);
                self.start_paragraph(ParaProps {
                    style: Some(style.clone()),
                    ..Default::default()
                });
                self.end_paragraph();
                self.content.body.rule_before = Some(style);
            }
            // Only before a block without a paragraph of its own; `blocks`
            // defers the other breaks onto the next paragraph's properties.
            Block::PageBreak { .. } => {
                // A table's space below ends with its page (C38).
                self.content.body.table_after = None;
                self.start_paragraph(ParaProps::default());
                self.buffer().push_str("<w:r><w:br w:type=\"page\"/></w:r>");
                self.end_paragraph();
            }
            Block::Figure { .. } => self.figure(block),
            Block::Table { attrs, .. } => {
                let bookmark =
                    attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
                let before = TableLook::of(self.design).before;
                self.separate_table(Some(before));
                self.table(block, None);
                self.end_bookmark(bookmark);
            }
            Block::Math { .. } => self.math_block(block),
            Block::Toc { depth, .. } => self.toc(*depth),
            Block::Bibliography { .. } => self.bibliography(),
        }
    }

    fn paragraph_style(&mut self, preceding_paragraph: bool) -> String {
        for container in self.containers.iter().rev() {
            let name = match container {
                Container::Style(style) => return style.clone(),
                Container::Footnote => "Footnote Text",
                Container::TableCell => "Compact",
                Container::TightList
                | Container::LooseList
                | Container::CellOutput => continue,
            };
            return self.styles.ensure(name, StyleKind::Paragraph);
        }
        let name = if self.in_tight_list() {
            "List Item"
        } else if preceding_paragraph {
            "Body Text"
        } else {
            "First Paragraph"
        };
        self.styles.ensure(name, StyleKind::Paragraph)
    }

    fn heading(
        &mut self, level: u8, inlines: &[Inline], attrs: &Attrs,
        number: Option<&str>,
    ) {
        let unlisted = self.content.body.in_abstract
            || attrs.classes.iter().any(|c| c == "notoc" || c == "unlisted");
        let name = if unlisted {
            format!("Heading {level} Unlisted")
        } else {
            format!("heading {level}")
        };
        let style = self.styles.ensure(&name, StyleKind::Paragraph);
        self.start_paragraph(ParaProps {
            style: Some(style),
            ..Default::default()
        });
        let bookmark =
            attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
        if let Some(number) = number {
            let style =
                self.styles.ensure("Section Number", StyleKind::Character);
            self.body_text(
                number,
                &RunProps { style: Some(style), ..Default::default() },
            );
            self.buffer().push_str("<w:r><w:tab/></w:r>");
        }
        self.inlines(inlines, &RunProps::default());
        self.end_bookmark(bookmark);
        self.end_paragraph();
    }

    fn inline_paragraph(
        &mut self, inlines: &[Inline], style: String, keep_next: bool,
    ) {
        self.start_paragraph(ParaProps {
            style: Some(style),
            keep_next,
            ..Default::default()
        });
        self.inlines(inlines, &RunProps::default());
        if matches!(inlines, [Inline::Math { .. }]) {
            self.body_text("\u{200b}", &RunProps::default());
        }
        self.end_paragraph();
    }

    fn body_text(&mut self, text: &str, props: &RunProps) {
        self.inlines(&[Inline::Text { text: text.into() }], props);
    }

    /// One part of the title block; the last one carries the closing rule.
    fn title_part(&mut self, text: &str, name: &str, last: bool) {
        let style = self.styles.ensure(name, StyleKind::Paragraph);
        let mut props = ParaProps { style: Some(style), ..Default::default() };
        if last {
            self.close_title(&mut props);
        }
        self.start_paragraph(props);
        self.body_text(text, &RunProps::default());
        self.end_paragraph();
    }

    /// The rule that closes the title block (`[design.title_block]`): a
    /// bottom border `rule_gap` below the last part's last line, and
    /// `space_after` below it as the paragraph's space after. Word puts a
    /// paragraph's space after outside its border. Without a rule the two
    /// spaces add up.
    fn close_title(&self, props: &mut ParaProps) {
        let block = &self.design.title_block;
        let width = block.rule_width.filter(|width| width.0 > 0.0);
        if let Some(width) = width {
            props.border = Some(crate::docx::design::paragraph_border(
                &crate::design::Border {
                    side: crate::design::BorderSide::Bottom,
                    width: Some(width),
                    color: block.rule_color,
                    gap: block.rule_gap,
                },
                None,
            ));
        }
        let gap = block.rule_gap.filter(|_| width.is_none());
        let after = match (block.space_after, gap) {
            (Some(after), Some(gap)) => Some(Pt(after.0 + gap.0)),
            (after, gap) => after.or(gap),
        };
        if let Some(after) = after {
            props.spacing =
                Some(format!("<w:spacing w:after=\"{}\"/>", twips(after)));
        }
    }

    fn body_text_paragraph(&mut self, text: &str, name: &str) {
        let style = self.styles.ensure(name, StyleKind::Paragraph);
        self.inline_paragraph(
            &[Inline::Text { text: text.into() }],
            style,
            false,
        );
    }

    fn styled_blocks(&mut self, blocks: &[Block], name: &str, custom: bool) {
        let style = if custom {
            self.styles.div_style(name)
        } else {
            self.styles.ensure(name, StyleKind::Paragraph)
        };
        // A design div, or a block quote whose Block Text has space keys
        // (C9).
        let inner = self.styles.block_spacing(&style);
        // T42: a display equation takes the style of a `custom-style` div
        // that names no design style, or of a spaced design div, whose
        // paragraphs carry its edges (C9, C74); any other design div (the
        // layer-0 classes) leaves it `Equation`, as HTML and the PDF do,
        // with C69's alignment and size.
        let previous = self.math_state.custom_div_style.clone();
        if custom {
            let reference = !self.design.styles.contains_key(name);
            self.math_state.custom_div_style =
                (reference || inner.is_some()).then(|| style.clone());
        }
        if let Some(inner) = inner {
            self.content.body.divs.push(DivBlock {
                style: style.clone(),
                inner,
                start: self.content.body.paragraphs,
                tabled: false,
                paragraphs: Vec::new(),
            });
        }
        // C70: every paragraph inside a block with a keep key, of any style
        // and at any depth, keeps its lines and the next paragraph; the
        // outermost such block releases its last unless it keeps with the
        // next too (design.md rows 5.8, 5.9).
        let keeps = self.styles.block_keeps(&style);
        if let Some((with_next, _)) = keeps {
            self.content.body.keeps.push(with_next);
        }
        // C69: what the style aligns or sizes, the blocks inside it take,
        // a design div's or a quote's; a `custom-style` that names no design
        // style is the reference's alone, which HTML and the PDF ignore.
        let look = (!custom || self.design.styles.contains_key(name))
            .then(|| self.look_of(&style))
            .flatten();
        if let Some(look) = look {
            self.content.body.looks.push(look);
        }
        // C9, C74: a quote's spaces and a spaced design div's are its outer
        // spaces, and its first and last blocks give way to them, as HTML's
        // `blockquote > :first-child` and `:last-child` and Typst's block
        // do. A heading, a rule or code there keeps its style and takes the
        // container's space as direct formatting; the div's own paragraphs
        // take it from `space_div`. C147: so does whatever else opens it at
        // any depth with a paragraph of its own style or a callout (a
        // caption, a term, an image, display math), and the outermost
        // container's space wins, as Typst drops an inner block's above at
        // an outer top. C39: those spaces hold at its edges, a table's
        // there too.
        let quote =
            !custom && matches!(name, "Block Text" | "Footnote Block Text");
        let edge =
            (quote || inner.is_some()).then(|| self.styles.spacing_of(&style));
        if let Some((before, _)) = edge
            && first_leaf(self.design, blocks).is_some_and(top_block)
            && self.content.body.quote_top.is_none()
        {
            self.content.body.quote_top = Some(before);
        }
        let since = self.buffer().len();
        if let Some((before, _)) = edge {
            self.content.body.edges.push(Edge {
                paragraphs: self.content.body.paragraphs,
                before: Some(before),
            });
        }
        self.containers.push(Container::Style(style));
        self.blocks(blocks);
        self.containers.pop();
        self.content.body.quote_top = None;
        if look.is_some() {
            self.content.body.looks.pop();
        }
        if let Some((_, after)) = edge {
            self.content.body.edges.pop();
            self.container_bottom(since, after, last_leaf(self.design, blocks));
        }
        if inner.is_some()
            && let Some(block) = self.content.body.divs.pop()
        {
            self.space_div(block);
        }
        if keeps.is_some() {
            self.end_keep(since);
        }
        self.math_state.custom_div_style = previous;
    }

    /// Closes the innermost block with a keep key, written since `since`
    /// (C70): the outermost one that keeps together only lets its last
    /// block go with the next.
    fn end_keep(&mut self, since: usize) {
        let with_next = self.content.body.keeps.pop();
        if with_next == Some(false) && !self.content.body.kept() {
            self.release_last(since);
        }
    }

    /// Takes the keep with the next off the last block of a keep_together
    /// block written since `since` (C70): its last paragraph's, or that of
    /// every paragraph in its last table's last row. Only a direct
    /// `w:keepNext` goes, the frame's or the paragraph's own: a last
    /// paragraph whose style keeps with the next (a heading) still does,
    /// and takes the block with it, as printed HTML's `break-after: avoid`
    /// on a last child does.
    fn release_last(&mut self, since: usize) {
        const KEEP: &str = "<w:keepNext/>";
        if last_element_is_table(self.written_since(since)) {
            let buffer = self.buffer();
            let row = buffer.rfind("<w:tr>").max(buffer.rfind("<w:tr "));
            let Some(row) = row.filter(|&row| row >= since) else {
                return;
            };
            let removed = buffer[row..].matches(KEEP).count() * KEEP.len();
            let rest = buffer[row..].replace(KEEP, "");
            buffer.replace_range(row.., &rest);
            self.body_shrank(row, removed);
            // The last cell's paragraph, which the table's end may follow.
            if let Some((at, props)) = &mut self.content.body.last_paragraph
                && *at > row
            {
                let own = KEEP.len() * usize::from(props.keep_next);
                *at -= removed - own;
                props.keep_next = false;
            }
            return;
        }
        let Some((at, props)) = self.content.body.last_paragraph.clone() else {
            return;
        };
        if at < since || !props.keep_next {
            return;
        }
        let new_props = ParaProps { keep_next: false, ..props.clone() };
        let old = props.to_xml();
        let new = new_props.to_xml();
        let range = at..at + old.len();
        if self.buffer().get(range.clone()) != Some(old.as_str()) {
            return;
        }
        self.buffer().replace_range(range, &new);
        self.body_shrank(at, old.len() - new.len());
        for block in &mut self.content.body.divs {
            for paragraph in &mut block.paragraphs {
                if paragraph.at == at {
                    paragraph.props = new_props.clone();
                }
            }
        }
        self.content.body.last_paragraph = Some((at, new_props));
    }

    /// The alignment and size that the paragraph style `id` gives what an
    /// open container of it holds (C69), when it sets either.
    fn look_of(&self, id: &str) -> Option<(Option<&'static str>, Option<u32>)> {
        let (jc, size) = self.styles.own_look(id, &self.text_bases());
        let jc = jc.and_then(|jc| {
            ["left", "center", "right", "both", "start", "end", "distribute"]
                .into_iter()
                .find(|known| *known == jc)
        });
        (jc.is_some() || size.is_some()).then_some((jc, size))
    }

    /// The styles whose look an aligned or sized container's replaces in
    /// the paragraphs inside it: the body's text (Normal, Body Text) and a
    /// note's (Footnote Text).
    fn text_bases(&self) -> Vec<String> {
        ["Normal", "Body Text", "Footnote Text"]
            .into_iter()
            .filter_map(|name| self.styles.id_for(name, StyleKind::Paragraph))
            .map(str::to_owned)
            .collect()
    }

    /// A div in a note whose design style only aligns or sizes its text
    /// (`center`, `small`, ...): its paragraphs keep the note's Footnote
    /// Text and take the alignment and the size as direct formatting (C69),
    /// as the PDF's and HTML's keep the note's size and gap. Returns
    /// whether `name` is such a style there.
    fn note_div(&mut self, blocks: &[Block], name: &str) -> bool {
        let carried = self.containers.contains(&Container::Footnote)
            && self.design.styles.get(name).is_some_and(|style| {
                let rest = Style { align: None, size: None, ..style.clone() };
                rest == Style::default()
            });
        if !carried {
            return false;
        }
        let style = self.styles.div_style(name);
        let look = self.look_of(&style);
        if let Some(look) = look {
            self.content.body.looks.push(look);
        }
        self.blocks(blocks);
        if look.is_some() {
            self.content.body.looks.pop();
        }
        true
    }

    /// C69: a paragraph inside an aligned or sized container whose own
    /// style sets no alignment takes the innermost container's as a direct
    /// `w:jc`, code excepted, which stays at the start in all three; one
    /// whose own style sets no size takes the innermost container's on its
    /// mark and, through [`Self::sized`], its runs. Its own style is the
    /// chain short of the text styles the container replaces
    /// ([`Self::text_bases`]). C104: a heading is never justified (D64), so
    /// it takes the innermost container's alignment that is not `both`,
    /// and its own style's only where the design aligns that style (C110),
    /// not the `left` painted under justified text.
    pub(crate) fn inherit_look(&mut self, props: &mut ParaProps) {
        self.content.body.run_size = None;
        if self.content.body.looks.is_empty() {
            return;
        }
        let style = props.style.as_deref();
        let heading = style.and_then(|style| self.heading_aligned(style));
        let looks = &self.content.body.looks;
        let jc = looks.iter().rev().find_map(|(jc, _)| {
            jc.filter(|jc| heading.is_none() || *jc != "both")
        });
        let size = looks.iter().rev().find_map(|(_, size)| *size);
        if jc.is_none() && size.is_none() {
            return;
        }
        let (own_jc, own_size) = style.map_or((None, None), |style| {
            self.styles.own_look(style, &self.text_bases())
        });
        let own_jc = own_jc.filter(|_| heading != Some(false));
        let code = style.is_some_and(|style| {
            ["Source Code", "Cell Output"].into_iter().any(|name| {
                self.styles.id_for(name, StyleKind::Paragraph) == Some(style)
            })
        });
        if props.jc.is_none() && own_jc.is_none() && !code {
            props.jc = jc;
        }
        if let Some(size) = size.filter(|_| own_size.is_none()) {
            self.content.body.run_size = Some(size);
            props.mark.get_or_insert_with(|| {
                format!(
                    "<w:rPr><w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/></w:rPr>"
                )
            });
        }
    }

    /// Whether paragraph style `id` is a heading's (Heading 1-6, their
    /// unlisted variants or `TOC Heading`) that the design aligns itself,
    /// along its `basedOn` chain; `None` for any other style.
    fn heading_aligned(&self, id: &str) -> Option<bool> {
        let id_of = |name: &str| self.styles.id_for(name, StyleKind::Paragraph);
        let aligned = |names: &[&str]| {
            names.iter().any(|name| {
                design_style(self.design, &normalise_style_key(name))
                    .is_some_and(|style| style.align.is_some())
            })
        };
        if id_of("TOC Heading") == Some(id) {
            return Some(aligned(&["TOC Heading", "Heading 1"]));
        }
        (1..=6).find_map(|level| {
            let heading = format!("Heading {level}");
            let unlisted = format!("Heading {level} Unlisted");
            if id_of(&heading) == Some(id) {
                Some(aligned(&[&heading]))
            } else if id_of(&unlisted) == Some(id) {
                Some(aligned(&[&unlisted, &heading]))
            } else {
                None
            }
        })
    }

    /// [`Self::inherit_look`] for a table cell's paragraph, which keeps its
    /// column's alignment and takes a container's size (C69).
    pub(crate) fn inherit_cell_look(&mut self, props: &mut ParaProps) {
        let jc = props.jc;
        self.inherit_look(props);
        props.jc = jc;
    }

    /// `props` with the size the open paragraph takes from its container
    /// (C69, [`Self::inherit_look`]), where neither they nor their character
    /// style set one; `None` where they keep their own.
    pub(crate) fn sized(&self, props: &RunProps) -> Option<RunProps> {
        let size = self.content.body.run_size?;
        let styled = props
            .style
            .as_deref()
            .is_some_and(|style| self.styles.sets_size(style));
        (props.size.is_none() && !styled)
            .then(|| RunProps { size: Some(size), ..props.clone() })
    }

    /// The end of a block quote or a spaced design div written since
    /// `since`, whose last block at any depth is `last` ([`last_leaf`]):
    /// its own space after, `after` twips, replaces its last block's,
    /// whatever that block is, as the PDF and HTML drop that block's (C9,
    /// C39, C129). A callout that ends it keeps its bottom padding under
    /// its last paragraph, to which the container's space after adds
    /// (C21); after a table the next paragraph holds the space (C38); a
    /// heading, a rule or code takes it as direct formatting, and so does
    /// a rule written last at any depth, a list item's or a definition's
    /// (`quote_bottom`); any other last paragraph (a list's, a definition
    /// list's, an image figure's, a nested container's) takes it where its
    /// own differs.
    fn container_bottom(
        &mut self, since: usize, after: u32, last: Option<&Block>,
    ) {
        // A callout just written: no paragraph has started since.
        if let Some((padding, _)) = self.content.body.callout_below {
            self.content.body.callout_below = Some((padding, after));
            if !self.content.body.callout_table {
                self.set_last_after(since, |_| padding + after);
            }
        } else if last_element_is_table(self.written_since(since)) {
            self.content.body.table_after = Some(after);
        } else if last.is_some_and(edge_block)
            || self.content.body.rule_before.is_some()
            || self.previous_after() != after
        {
            self.quote_bottom(since, after);
        }
    }

    /// The space after of the last paragraph of a block quote or a spaced
    /// design div written since `since`: the container's, `after` twips,
    /// less the exact line of a rule written last, at any depth, which
    /// Word adds under the stroke (C8, C9).
    fn quote_bottom(&mut self, since: usize, after: u32) {
        let line = self.rule_line();
        self.set_last_after(since, |_| after.saturating_sub(line));
    }

    /// The exact line (twips) of the rule written last, which Word adds
    /// under the rule's stroke and its space after (C8); 0 when the last
    /// paragraph is no rule.
    fn rule_line(&self) -> u32 {
        let rule = self.content.body.rule_before.as_deref();
        rule.and_then(|rule| self.styles.exact_line_of(rule)).unwrap_or(0)
    }

    /// Whether the innermost list inside the innermost style container (a
    /// quote, a definition, a div) is tight: a loose list in a tight item
    /// has body paragraphs (R13 §3.4 M4).
    fn in_tight_list(&self) -> bool {
        self.containers
            .iter()
            .rev()
            .take_while(|container| !matches!(container, Container::Style(_)))
            .find(|container| {
                matches!(container, Container::TightList | Container::LooseList)
            })
            == Some(&Container::TightList)
    }

    /// Notes a paragraph about to be written with the open div's style, so
    /// [`Self::space_div`] can space the div's paragraphs when it ends. One
    /// with direct spacing is left as it is, unless its only direct spacing
    /// is a space before that [`Self::start_paragraph`] gave it (`placed`):
    /// a table's above it (C38), a sub-figure group's, a callout's or a
    /// rule's (C8), which it keeps beside the div's space after.
    fn record_div_paragraph(&mut self, props: &ParaProps, placed: bool) {
        let at = self.buffer().len() + "<w:p>".len();
        let tight = self.in_tight_list();
        if let Some(block) = self.content.body.divs.last_mut()
            && props.style.as_deref() == Some(block.style.as_str())
            && (props.spacing.is_none() || placed)
        {
            block.paragraphs.push(DivParagraph {
                at,
                number: self.content.body.paragraphs,
                tight,
                list_end: false,
                props: props.clone(),
            });
        }
    }

    /// Spaces the paragraphs of a design div that has ended (design.md
    /// §8.5).
    ///
    /// The style's space keys are the div's outer margins: its first
    /// paragraph keeps the style's space before and its last the style's
    /// space after. Between themselves the paragraphs keep the space they
    /// have outside a div (Body Text's, or List Item's in a tight list,
    /// with Body Text's after the list's last item), as direct formatting,
    /// written here because only now is the last paragraph known. A first
    /// paragraph that does not open the div, after a heading or code there,
    /// takes the space between too, as a last one that does not close it
    /// does (C74): the block at the edge takes the div's space
    /// (`styled_blocks`). A div of one paragraph, which opens and closes
    /// it, needs none.
    fn space_div(&mut self, block: DivBlock) {
        let Some(first) = block.paragraphs.first() else {
            return;
        };
        let opens = first.number == block.start + 1;
        let closes = block
            .paragraphs
            .last()
            .is_some_and(|last| last.number == self.content.body.paragraphs);
        let last = block.paragraphs.len() - 1;
        if last == 0 && opens && closes {
            return;
        }
        let item = block.paragraphs.iter().any(|p| p.tight).then(|| {
            let id = self.styles.ensure("List Item", StyleKind::Paragraph);
            self.styles.spacing_of(&id)
        });
        // Last first, so the offsets of the paragraphs before stay valid.
        for (index, paragraph) in block.paragraphs.iter().enumerate().rev() {
            let (before, after) = match item {
                Some(item) if paragraph.tight => (
                    item.0,
                    if paragraph.list_end {
                        block.inner.1
                    } else {
                        item.1
                    },
                ),
                _ => block.inner,
            };
            // A sub-figure group's last paragraph keeps the space after
            // `set_last_after` gave it, and a paragraph after a table, a
            // group, a callout or a rule the space before `start_paragraph`
            // gave it.
            let mut spacing = paragraph.props.spacing.clone();
            if (index > 0 || !opens)
                && spacing_value(spacing.as_deref(), "w:before").is_none()
            {
                spacing =
                    Some(respaced(spacing.as_deref(), "w:before", before));
            }
            if (index < last || !closes)
                && spacing_value(spacing.as_deref(), "w:after").is_none()
            {
                spacing = Some(respaced(spacing.as_deref(), "w:after", after));
            }
            let old = paragraph.props.to_xml();
            let mut props = paragraph.props.clone();
            props.spacing = spacing;
            let new = props.to_xml();
            let range = paragraph.at..paragraph.at + old.len();
            if self.buffer().get(range.clone()) != Some(old.as_str()) {
                debug_assert!(false, "a div paragraph moved in its buffer");
                continue;
            }
            self.buffer().replace_range(range, &new);
            self.body_grew(paragraph.at, new.len() - old.len());
            if let Some((at, last)) = &mut self.content.body.last_paragraph {
                if *at == paragraph.at {
                    *last = props;
                } else if *at > paragraph.at {
                    *at += new.len() - old.len();
                }
            }
        }
    }

    /// The end of a sub-figure group's body, written since `since` in the
    /// buffer (design.md §8.5). Under the group's caption its last block
    /// keeps no space after: the caption's space before is the whole gap,
    /// as in the PDF and HTML. Without a caption the group's space after,
    /// `figure_after` twips, holds there, at least. A table cannot hold a
    /// space after, so the next paragraph's space before takes it.
    pub(crate) fn end_figure_group(
        &mut self, since: usize, captioned: bool, figure_after: Option<u32>,
    ) {
        if last_element_is_table(self.written_since(since)) {
            self.content.body.table_after = if captioned {
                None
            } else {
                self.content.body.table_after.max(figure_after)
            };
        } else if captioned {
            self.set_last_after(since, |_| 0);
        } else if let Some(space) = figure_after {
            self.set_last_after(since, |own| own.max(space));
        }
    }

    /// Sets the space after of the last paragraph, if it started at or
    /// after `since` in the buffer, to `after` of its own (its direct or
    /// its style's), as direct formatting over its other spacing. Returns
    /// whether it did.
    fn set_last_after(
        &mut self, since: usize, after: impl FnOnce(u32) -> u32,
    ) -> bool {
        let Some((at, props)) = self.content.body.last_paragraph.clone() else {
            return false;
        };
        if at < since {
            return false;
        }
        let own = spacing_value(props.spacing.as_deref(), "w:after")
            .unwrap_or_else(|| {
                props
                    .style
                    .as_deref()
                    .map_or(0, |style| self.styles.spacing_of(style).1)
            });
        let mut new_props = props.clone();
        new_props.spacing =
            Some(respaced(props.spacing.as_deref(), "w:after", after(own)));
        let old = props.to_xml();
        let new = new_props.to_xml();
        let range = at..at + old.len();
        // A section break may have joined the paragraph's properties since;
        // it then keeps its spacing.
        if self.buffer().get(range.clone()) != Some(old.as_str()) {
            return false;
        }
        self.buffer().replace_range(range, &new);
        if new.len() >= old.len() {
            self.body_grew(at, new.len() - old.len());
        } else {
            self.body_shrank(at, old.len() - new.len());
        }
        // A div's record of the paragraph follows, so that `space_div`
        // finds it and keeps this space after (it is the last paragraph).
        for block in &mut self.content.body.divs {
            for paragraph in &mut block.paragraphs {
                if paragraph.at == at {
                    paragraph.props = new_props.clone();
                }
            }
        }
        self.content.body.last_paragraph = Some((at, new_props));
        true
    }

    /// The buffer from `since`, a length it had, moved back to a
    /// character's start: a callout's neighbour before `since` may have had
    /// its spacing rewritten since (C21; `callout`, `callout_gap`), which
    /// shifts what follows. Read for its end only.
    fn written_since(&mut self, since: usize) -> &str {
        let buffer = self.buffer();
        let mut start = since.min(buffer.len());
        while !buffer.is_char_boundary(start) {
            start -= 1;
        }
        &buffer[start..]
    }

    /// Where the last paragraph starts in the buffer, when it is the last
    /// block written: no other paragraph, table or content control since,
    /// so that the block about to start follows it in the same flow.
    fn last_in_flow(&mut self) -> Option<usize> {
        let at = self.content.body.last_paragraph.as_ref()?.0;
        let rest = self.buffer().get(at..)?;
        let alone = rest.matches("</w:p>").count() == 1
            && ["<w:tbl", "</w:tbl>", "<w:tc", "</w:tc>", "<w:sdt"]
                .iter()
                .all(|tag| !rest.contains(tag));
        alone.then_some(at)
    }

    /// The paragraph after a callout, `props`, takes the space below the
    /// callout from its last paragraph, which keeps the bottom padding
    /// only (C21): Word draws the callout's bar through that paragraph's
    /// whole space after, and it ends with the padding in HTML and the PDF
    /// (docs/dev/docx-validation.md, "T113 Word record"). Word keeps the
    /// larger of the two spaces, so the gap stays. A table or another
    /// block written in between leaves the space where it is. Returns
    /// whether it gave `props` a space before.
    fn callout_gap(&mut self, props: &mut ParaProps, padding: u32) -> bool {
        let Some(at) = self.last_in_flow() else {
            return false;
        };
        let gap = self.previous_after();
        if gap <= padding || !self.set_last_after(at, |_| padding) {
            return false;
        }
        // Its own, a design div's inner one included (`space_div`).
        let own = self.own_spacing(props).0;
        props.spacing =
            Some(respaced(props.spacing.as_deref(), "w:before", gap.max(own)));
        true
    }

    fn definitions(&mut self, items: &[DefinitionItem]) {
        for (index, item) in items.iter().enumerate() {
            let style =
                self.styles.ensure("Definition Term", StyleKind::Paragraph);
            let term = self.buffer().len();
            self.inline_paragraph(&item.term, style, false);
            // C158: Word has no block for a description, so `Definition`'s
            // space before reaches only a paragraph of that style. Where
            // something else opens it (a quote, a div, a callout, a list,
            // code, a figure), the term holds that space as its space
            // after, at least, and Word stands the larger of it and the
            // opening block's own, as the PDF's separator and HTML's `dd`
            // margin collapse with the description's top.
            let first = item.definitions.first().and_then(|blocks| {
                blocks.iter().find(|b| !writes_no_block(self.design, b))
            });
            if first.is_some_and(|b| !matches!(b, Block::Paragraph { .. })) {
                let id = self.styles.ensure("Definition", StyleKind::Paragraph);
                let under = self.styles.spacing_of(&id).0;
                if self.previous_after() < under {
                    self.set_last_after(term, |_| under);
                }
            }
            let start = self.buffer().len();
            for blocks in &item.definitions {
                self.styled_blocks(blocks, "Definition", false);
            }
            if index + 1 < items.len() {
                let id = self.styles.ensure("Definition", StyleKind::Paragraph);
                self.item_bottom(start, self.styles.spacing_of(&id).1);
            }
        }
    }

    /// The end of a loose list's item or a definition written since
    /// `since`, which another follows `space` twips below at least (R13
    /// §3.4 M4): a last paragraph whose own space after is less, the last
    /// of a div or a quote whose space after is (C129), takes `space`, as
    /// the PDF's item and terms spacing and HTML's loose `li+li` and
    /// `dd:has(+dt)` give the larger (C136, C148–C150). Whatever block ends
    /// the item (C151): after a callout the next paragraph stands its
    /// padding and the larger space below it (C21, C39), after a table the
    /// next paragraph holds the space (C38), and a rule's space after is
    /// the space less its line (C8). A note's and a cell's lists keep their
    /// container's spaces.
    fn item_bottom(&mut self, since: usize, space: u32) {
        let contained = self.containers.iter().any(|container| {
            matches!(container, Container::Footnote | Container::TableCell)
        });
        if contained {
            return;
        }
        if let Some((padding, after)) = self.content.body.callout_below {
            if after < space {
                self.content.body.callout_below = Some((padding, space));
                if !self.content.body.callout_table {
                    self.set_last_after(since, |_| padding + space);
                }
            }
        } else if last_element_is_table(self.written_since(since)) {
            let body = &mut self.content.body;
            body.table_after = body.table_after.max(Some(space));
        } else if self.content.body.rule_before.is_some() {
            let space = space.saturating_sub(self.rule_line());
            if self.last_own_after() < space {
                self.set_last_after(since, |_| space);
            }
        } else if self.last_own_after() < space {
            self.set_last_after(since, |_| space);
        }
    }

    /// Starts a paragraph, including deferred list and footnote markers.
    pub(crate) fn start_paragraph(&mut self, mut props: ParaProps) {
        props.page_break_before |=
            std::mem::take(&mut self.content.body.pending_page_break);
        // The paragraph that opens a quote or a spaced design div at any
        // depth ([`top_block`]) has the outermost container's space before
        // in place of its own (C9, C74, C147; `styled_blocks`).
        let top = self.content.body.quote_top.take();
        // Whether the paragraph comes with direct spacing of its own, before
        // this function gives it a space before.
        let spaced = props.spacing.is_some();
        // A table cannot hold a space after, so the paragraph after a table
        // holds the table's, or a table figure's, at least, as its space
        // before (C38). Its own is the one inside a design div, which
        // `space_div` would give it.
        if let Some(space) = self.content.body.table_after.take() {
            let direct = spacing_value(props.spacing.as_deref(), "w:before");
            let own =
                direct.or(top).unwrap_or_else(|| self.own_spacing(&props).0);
            let before = space.max(own);
            props.spacing =
                Some(respaced(props.spacing.as_deref(), "w:before", before));
        } else if let Some(before) = top {
            props.spacing =
                Some(respaced(props.spacing.as_deref(), "w:before", before));
        }
        // A sub-figure group's first paragraph holds the group's space
        // before, at least: Word has no block around the group. At a
        // container's top it holds the container's alone (C147).
        let figure_before = self.content.body.figure_before.take();
        if let Some(space) = figure_before.filter(|_| top.is_none()) {
            let own = spacing_value(props.spacing.as_deref(), "w:before")
                .unwrap_or_else(|| {
                    props
                        .style
                        .as_deref()
                        .map_or(0, |style| self.styles.spacing_of(style).0)
                });
            if space > own {
                props.spacing =
                    Some(respaced(props.spacing.as_deref(), "w:before", space));
            }
        }
        // After a callout, a space before larger than the callout's space
        // after holds the callout's bottom padding too (C21); after one that
        // ends with a table, the padding and the larger space (C39).
        let below = self.content.body.callout_below.take();
        let tabled = std::mem::take(&mut self.content.body.callout_table);
        if let Some((padding, after)) = below {
            // Its own, a design div's inner one included (`space_div`).
            let own = self.own_spacing(&props).0;
            if tabled {
                props.spacing = Some(respaced(
                    props.spacing.as_deref(),
                    "w:before",
                    padding + after.max(own),
                ));
            } else if own > after {
                props.spacing = Some(respaced(
                    props.spacing.as_deref(),
                    "w:before",
                    own + padding,
                ));
            }
        }
        if let Some(rule) = self.content.body.rule_before.take() {
            self.rule_line_space(&rule, &mut props);
        }
        // Its only direct spacing is a space before given here: a table's
        // (C38), a sub-figure group's, a callout's or a rule's (C8).
        let placed = !spaced && props.spacing.is_some();
        if props.style.as_deref().is_some_and(|style| {
            self.styles.id_for("heading 1", StyleKind::Paragraph) == Some(style)
        }) {
            self.heading_one();
        }
        self.quote_bar(&mut props);
        let marker = self.place_paragraph(&mut props);
        // A callout's gap is a space before given here too.
        let gapped = below
            .filter(|_| !tabled)
            .is_some_and(|(padding, _)| self.callout_gap(&mut props, padding));
        let placed = placed || (gapped && !spaced);
        // A note's first paragraph, which takes its number.
        if !self.content.paragraph_prefix.is_empty() {
            if let Some(indent) = self.content.prefix_indent.take() {
                props.ind.get_or_insert(indent);
            }
            if let Some(before) = self.content.prefix_before.take() {
                props.spacing = Some(respaced(
                    props.spacing.as_deref(),
                    "w:before",
                    before,
                ));
            }
        }
        self.inherit_look(&mut props);
        if self.content.body.kept() {
            props.keep_next = true;
            props.keep_lines = true;
        }
        self.content.body.paragraphs += 1;
        self.mark_paragraph_start();
        self.record_div_paragraph(&props, placed);
        let at = self.buffer().len() + "<w:p>".len();
        self.content.body.paragraph_face = props
            .style
            .as_deref()
            .and_then(|style| self.styles.face_query(style));
        self.content.body.last_paragraph = Some((at, props.clone()));
        self.buffer().push_str(&format!("<w:p>{}", props.to_xml()));
        let prefix = std::mem::take(&mut self.content.paragraph_prefix);
        self.buffer().push_str(&prefix);
        if let Some(checked) = marker {
            // D25: the box sits where a bullet sits, right-aligned at the
            // tab the gap before the text. Segoe UI Symbol's ascent (1.08
            // em) is taller than the body fonts' (Libertinus Serif 0.89,
            // Calibri 0.95, Source Sans 3 1.02); at 4/5 of the body size
            // (0.86 em) the box adds nothing to Word's line box.
            let size =
                self.design.text.size.unwrap_or_else(defaults::text_size);
            let props = RunProps {
                fonts: Some(
                    concat!(
                        "<w:rFonts w:ascii=\"Segoe UI Symbol\" ",
                        "w:hAnsi=\"Segoe UI Symbol\"/>"
                    )
                    .into(),
                ),
                size: Some(half_points(Pt(size.0 * 0.8))),
                ..Default::default()
            };
            self.buffer().push_str("<w:r><w:tab/></w:r>");
            self.body_text(if checked { "☒" } else { "☐" }, &props);
            self.buffer().push_str("<w:r><w:tab/></w:r>");
        }
    }

    /// The left of the text that the containers give a paragraph: the sum
    /// of the left indents of the open styles (a block quote, a definition,
    /// a div), as HTML and the PDF nest their insets.
    fn container_left(&self) -> i64 {
        self.containers
            .iter()
            .filter_map(|container| match container {
                Container::Style(style) => Some(self.styles.indent_of(style)),
                _ => None,
            })
            .sum()
    }

    /// The style of the innermost open style container.
    fn innermost_style(&self) -> Option<String> {
        self.containers.iter().rev().find_map(|container| match container {
            Container::Style(style) => Some(style.clone()),
            _ => None,
        })
    }

    /// Places a paragraph about to start: its list marker, its indents and
    /// a tight item's spaces (R13 §3.4 M4 and M11). Returns the task box to
    /// draw, `Some(checked)`, on a task item's first paragraph.
    fn place_paragraph(&mut self, props: &mut ParaProps) -> Option<bool> {
        let base = self.container_left();
        let innermost = self.innermost_style();
        let own = innermost.is_some() && props.style == innermost;
        let item_style = self.styles.id_for("List Item", StyleKind::Paragraph);
        self.content.body.last_tight =
            props.style.is_some() && props.style.as_deref() == item_style;
        let depth = self.content.body.lists.len();
        let Some(frame) = self.content.body.lists.last_mut() else {
            // C5: a paragraph inside a quote, a definition or a div sits at
            // the insets of all of them, as HTML's and the PDF's boxes nest.
            // A paragraph of the innermost container's style has that inset
            // already; one of another style (a term, a rule, code) adds its
            // own left to theirs.
            let own_left = props
                .style
                .as_deref()
                .map_or(0, |id| self.styles.indent_of(id));
            let left = if own { base } else { base + own_left };
            if left != own_left && props.ind.is_none() {
                props.ind = Some(format!("<w:ind w:left=\"{left}\"/>"));
            }
            return None;
        };
        // The paragraph that opens a list, not one nested in an item.
        let opens = frame.first && frame.opening && depth == 1;
        let geometry = self.numbering.geometry();
        let left = base + i64::from(geometry.left(frame.level));
        let (indent, gap) = (geometry.indent, geometry.gap);
        let mut marker = None;
        if frame.first {
            frame.first = false;
            if let Some(checked) = frame.checked {
                // D25: the box takes the marker's place, right-aligned the
                // gap before the text; the first line starts at the parent's
                // text.
                props.ind = Some(format!(
                    "<w:ind w:left=\"{left}\" w:hanging=\"{indent}\"/>"
                ));
                // With a gap of 0 the box still ends before the text: a tab
                // moves the pen to a stop past it, and a box ending at the
                // text's stop would send the text to the next default stop.
                let tab = left - i64::from(gap.max(1));
                props
                    .tabs
                    .push(format!("<w:tab w:val=\"right\" w:pos=\"{tab}\"/>"));
                marker = Some(checked);
            } else {
                props.num.get_or_insert((frame.level, frame.number));
                // C10: inside a quote, a definition or a div the item's
                // text sits at the container's left plus the list's.
                if base != 0 && props.ind.is_none() {
                    props.ind = Some(format!(
                        "<w:ind w:left=\"{left}\" w:hanging=\"{gap}\"/>"
                    ));
                    let number = geometry.left(frame.level);
                    if i64::from(number) != left {
                        props.tabs.push(format!(
                            "<w:tab w:val=\"clear\" w:pos=\"{number}\"/>"
                        ));
                        props.tabs.push(format!(
                            "<w:tab w:val=\"num\" w:pos=\"{left}\"/>"
                        ));
                    }
                }
            }
        } else if props.num.is_none() && props.ind.is_none() {
            props.ind =
                Some(format!("<w:ind w:left=\"{left}\" w:firstLine=\"0\"/>"));
        }
        // C10: a tight item that takes its container's style keeps List
        // Item's spaces, unless a design div spaces its paragraphs.
        let tight = self.in_tight_list();
        let div = self.content.body.divs.last().is_some_and(|block| {
            innermost.as_deref() == Some(block.style.as_str())
        });
        if tight && own && !div && props.spacing.is_none() {
            let id = self.styles.ensure("List Item", StyleKind::Paragraph);
            let (before, after) = self.styles.spacing_of(&id);
            props.spacing = Some(format!(
                "<w:spacing w:before=\"{before}\" w:after=\"{after}\"/>"
            ));
            self.content.body.last_tight = true;
        }
        // D33: in a note a tight list is the note's gap from the paragraph
        // before it and after it (Footnote Text's space before), and its
        // items are S apart, List Item's space after, as the PDF's and
        // HTML's take S from the body's lists.
        if tight && !opens && props.spacing.is_none() && self.note_text(props) {
            let id = self.styles.ensure("List Item", StyleKind::Paragraph);
            let item = self.styles.spacing_of(&id).1;
            props.spacing =
                Some(format!("<w:spacing w:before=\"{item}\" w:after=\"0\"/>"));
        }
        marker
    }

    /// The paragraph is a note's own text: in `Footnote Text`, with no
    /// style container or table cell between it and its note.
    fn note_text(&self, props: &ParaProps) -> bool {
        let note = self.containers.iter().rev().find_map(|open| match open {
            Container::Footnote => Some(true),
            Container::Style(_) | Container::TableCell => Some(false),
            Container::TightList
            | Container::LooseList
            | Container::CellOutput => None,
        });
        let text = self.styles.id_for("Footnote Text", StyleKind::Paragraph);
        note == Some(true) && text.is_some() && props.style.as_deref() == text
    }

    /// Closes the current paragraph.
    pub(crate) fn end_paragraph(&mut self) {
        self.buffer().push_str("</w:p>");
        self.content.body.paragraph_face = None;
        self.mark_paragraph_end();
    }

    /// The quote's bar on a paragraph of another style inside a block
    /// quote, one with no border of its own (a term, a description, code, a
    /// heading): Word draws a border per paragraph, at the paragraph's own
    /// indent, so such a paragraph carries the quote style's left border as
    /// its own (design.md §0.4, exception 7). A rule keeps its own border,
    /// and a table cell's paragraphs stay out of the quote's.
    fn quote_bar(&self, props: &mut ParaProps) {
        let Some(style) = props.style.as_deref() else {
            return;
        };
        if props.border.is_some() {
            return;
        }
        // A callout's bar is drawn as a quote's is (C20).
        let Some(quote) = self.bar_container(Some(style)) else {
            return;
        };
        if self.styles.bordered(style) {
            return;
        }
        if let Some(left) = self.styles.border_side(&quote, "w:left") {
            // Word draws `w:pBdr`'s sides where they say, also in a
            // right-to-left paragraph, so the bar moves to its start
            // there, as the quote style's own does (D62, T118's Word
            // record).
            let bar = if self.lang.is_rtl() {
                super::styles::mirrored_side(&left)
            } else {
                left
            };
            props.border = Some(format!("<w:pBdr>{bar}</w:pBdr>"));
        }
    }

    /// The space before of the paragraph `props` after a rule in style
    /// `rule`, less the rule's exact line where it is larger than the rule's
    /// space after (C8). Word adds that line, under the stroke, to the
    /// larger of the two spaces, while HTML and the PDF hold the larger of
    /// the design's space after, which the line is taken out of, and the
    /// space before: a heading's 41 pt would otherwise sit 1 pt lower.
    ///
    /// The rule's space after is the one it was written with (a quote it
    /// ends gives it the quote's), and the paragraph's space before the one
    /// it will have: its direct one, the space a design div keeps between
    /// its paragraphs ([`Self::space_div`]) after the div's first, or its
    /// style's.
    fn rule_line_space(&mut self, rule: &str, props: &mut ParaProps) {
        let Some(line) = self.styles.exact_line_of(rule) else {
            return;
        };
        let after = self
            .content
            .body
            .last_paragraph
            .as_ref()
            .filter(|(_, last)| last.style.as_deref() == Some(rule))
            .and_then(|(_, last)| {
                spacing_value(last.spacing.as_deref(), "w:after")
            })
            .unwrap_or_else(|| self.styles.spacing_of(rule).1);
        let before = spacing_value(props.spacing.as_deref(), "w:before")
            .or_else(|| self.div_before(props))
            .unwrap_or_else(|| {
                props
                    .style
                    .as_deref()
                    .map_or(0, |style| self.styles.spacing_of(style).0)
            });
        if before > after {
            props.spacing = Some(respaced(
                props.spacing.as_deref(),
                "w:before",
                before.saturating_sub(line).max(after),
            ));
        }
    }

    /// The space before [`Self::space_div`] gives a paragraph about to be
    /// written in the open div's style, when the div has paragraphs before
    /// it: List Item's for a tight list's item, the div's inner space
    /// before otherwise.
    fn div_before(&mut self, props: &ParaProps) -> Option<u32> {
        let block = self.content.body.divs.last()?;
        if props.style.as_deref() != Some(block.style.as_str())
            || block.paragraphs.is_empty()
        {
            return None;
        }
        let inner = block.inner.0;
        if self.in_tight_list() {
            let id = self.styles.ensure("List Item", StyleKind::Paragraph);
            return Some(self.styles.spacing_of(&id).0);
        }
        Some(inner)
    }

    fn list(&mut self, kind: &ListKind, tight: bool, items: &[ListItem]) {
        // A nested list still needs its parent's otherwise-empty marker.
        self.ensure_list_marker();
        let depth = self.content.body.lists.len();
        if depth > 8 {
            self.content_warning(
                "unsupported-construct",
                "DOCX list nesting is capped at nine levels",
            );
        }
        let level = depth.min(8) as u8;
        let mut number = match kind {
            ListKind::Bullet => self.numbering.bullet(),
            ListKind::Ordered { start } => self.numbering.ordered(*start),
        };
        let since = self.buffer().len();
        self.containers.push(if tight {
            Container::TightList
        } else {
            Container::LooseList
        });
        for (index, item) in items.iter().enumerate() {
            // D25: a task item draws its box and no number, and Word counts
            // only the paragraphs that carry the numbering, so an ordered
            // item after a task item restarts the count at its own ordinal.
            if let ListKind::Ordered { start } = kind
                && item.checked.is_none()
                && index > 0
                && items[index - 1].checked.is_some()
            {
                number = self.numbering.ordered(*start + index as u64);
            }
            self.content.body.lists.push(ListFrame {
                level,
                number,
                first: true,
                checked: item.checked,
                tight,
                opening: index == 0,
            });
            let start = self.buffer().len();
            self.blocks(&item.blocks);
            self.ensure_list_marker();
            if !tight && index + 1 < items.len() {
                let id = self.styles.ensure("Body Text", StyleKind::Paragraph);
                self.item_bottom(start, self.styles.spacing_of(&id).1);
            }
            self.content.body.lists.pop();
        }
        self.containers.pop();
        // M4: a list is a block with P below, except in a tight list's item,
        // where the next item is S below it; a loose list's items are P
        // apart, and its last item's paragraph keeps P below in a tight item
        // too.
        if tight
            && self.content.body.lists.last().is_none_or(|item| !item.tight)
        {
            self.end_tight_list(since);
        }
    }

    /// The end of a tight list written since `since` in the buffer, at the
    /// top level or in a loose list's item (R13 §3.4 M4): the list is a
    /// block with a paragraph's space after, P, which replaces List Item's
    /// S on its last item's text; any other last paragraph keeps the larger
    /// of its own and P. In a design div `space_div` writes it; a table
    /// cannot hold it, so the next paragraph's space before does. Lists in
    /// a footnote or a table cell keep their container's spaces.
    fn end_tight_list(&mut self, since: usize) {
        let mut container = None;
        for open in self.containers.iter().rev() {
            match open {
                Container::Style(style) => {
                    container = Some(style.clone());
                    break;
                }
                Container::Footnote | Container::TableCell => return,
                Container::TightList
                | Container::LooseList
                | Container::CellOutput => {}
            }
        }
        if let Some(block) = self.content.body.divs.last_mut()
            && container.as_deref() == Some(block.style.as_str())
        {
            if let Some(last) = block.paragraphs.last_mut()
                && last.at >= since
            {
                last.list_end = true;
            }
            return;
        }
        let style = container.unwrap_or_else(|| {
            self.styles.ensure("Body Text", StyleKind::Paragraph)
        });
        let after = self.styles.spacing_of(&style).1;
        if last_element_is_table(self.written_since(since)) {
            self.content.body.table_after =
                self.content.body.table_after.max(Some(after));
        } else if self.content.body.last_tight {
            self.set_last_after(since, |_| after);
        } else {
            self.set_last_after(since, |own| own.max(after));
        }
    }

    /// Writes the marker of a list item whose first block has no paragraph
    /// to carry it (a table, raw OpenXML) on an empty paragraph of the
    /// item's style; returns whether it did.
    fn ensure_list_marker(&mut self) -> bool {
        if !self.content.body.lists.last().is_some_and(|frame| frame.first) {
            return false;
        }
        let style = self.paragraph_style(false);
        self.start_paragraph(ParaProps {
            style: Some(style),
            ..Default::default()
        });
        self.end_paragraph();
        true
    }

    fn div(&mut self, blocks: &[Block], attrs: &Attrs) {
        let bookmark =
            attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
        // A div that writes nothing is no block (C141, C145): it takes no
        // style and leaves an outer container's top to the block after it.
        if crate::design::holds_nothing(self.design, blocks, "openxml") {
            self.blocks(blocks);
        } else if let Some(name) = crate::design::style_for(self.design, attrs)
        {
            if !self.note_div(blocks, name) {
                self.styled_blocks(blocks, name, true);
            }
        } else if let Some(name) = crate::design::custom_style(attrs) {
            self.styled_blocks(blocks, name, true);
        } else {
            self.blocks(blocks);
        }
        self.end_bookmark(bookmark);
    }

    fn callout(
        &mut self, kind: &str, title: Option<&[Inline]>, blocks: &[Block],
        attrs: &Attrs,
    ) {
        let bookmark =
            attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
        let name = capitalized(kind);
        let style_name = format!("Callout {name}");
        let localized = match kind {
            "note" => Some(Term::Note),
            "tip" => Some(Term::Tip),
            "important" => Some(Term::Important),
            "warning" => Some(Term::Warning),
            "caution" => Some(Term::Caution),
            _ => None,
        };
        let style = if localized.is_some() {
            self.styles.ensure(&style_name, StyleKind::Paragraph)
        } else {
            self.styles.custom(
                &style_name,
                StyleKind::Paragraph,
                Some("Callout"),
            )
        };
        let spaces = callout_spaces(self.design);
        // C147: at the top of a quote or a spaced design div the
        // container's space before replaces the callout's own.
        let space = self.content.body.quote_top.take().unwrap_or(spaces.before);
        // C21: the padding is direct spacing. Above the title, the padding
        // and the larger of the callout's space before and the previous
        // paragraph's after, which this before then holds; a rule's line
        // comes out of it (`rule_line_space`, C8).
        let below = self.content.body.callout_below.take();
        let tabled = std::mem::take(&mut self.content.body.callout_table);
        // A rule's space after is short of its line (C8), which the rule's
        // space below in the other formats includes.
        let line = self.rule_line();
        // After a table, the table's space below, and after a callout that
        // ends with one, that callout's padding and space after (C38, C39);
        // else the previous paragraph's own, a design div's inner one for a
        // paragraph of the div's style (`space_div`), not its style's.
        let (padding, previous) =
            match (self.content.body.table_after.take(), below) {
                (Some(space), _) => (0, space),
                (None, Some((padding, after))) if tabled => (padding, after),
                _ => (0, self.last_own_after() + line),
            };
        let before = spaces.top + padding + space.max(previous);
        // Word draws the bar through the part of the title's space before
        // that exceeds the previous paragraph's space after (T113's Word
        // record), so that paragraph holds the space between them, at
        // least, and the bar starts at the top padding, as the box does in
        // HTML and the PDF. After a rule `rule_line_space` shares them out.
        if self.content.body.rule_before.is_none()
            && previous < space
            && let Some(at) = self.last_in_flow()
        {
            self.set_last_after(at, |_| space);
        }
        let since = self.buffer().len();
        // C70: the Callout style's keeps are the whole callout's.
        let keeps = self
            .styles
            .id_for("Callout", StyleKind::Paragraph)
            .and_then(|id| self.styles.block_keeps(id));
        if let Some((with_next, _)) = keeps {
            self.content.body.keeps.push(with_next);
        }
        self.containers.push(Container::Style(style.clone()));
        self.content.body.callouts.push(style.clone());
        self.start_paragraph(ParaProps {
            style: Some(style),
            keep_next: true,
            spacing: Some(format!(
                "<w:spacing w:before=\"{before}\" w:after=\"{}\"/>",
                spaces.title
            )),
            ..Default::default()
        });
        let title_style =
            self.styles.ensure("Callout Title", StyleKind::Character);
        let props = RunProps { style: Some(title_style), ..Default::default() };
        if let Some(title) = title {
            self.inlines(title, &props);
        } else {
            let title = localized.map_or(name, |term_| term(&self.lang, term_));
            self.body_text(&title, &props);
        }
        self.end_paragraph();
        self.blocks(blocks);
        // Below the last paragraph, the padding and the callout's space
        // after; the next paragraph's space before, where larger, adds the
        // padding to its own (`start_paragraph`). A callout that ends this
        // one (its `callout_below` still set: no paragraph has started
        // since) keeps its own bottom padding inside this one's, as the
        // boxes nest in HTML and the PDF.
        let inner = self.content.body.callout_below.take();
        let padding = spaces.bottom + inner.map_or(0, |(inner, _)| inner);
        // A callout that ends with a table: the paragraph above the table
        // keeps its space, and the next paragraph holds the callout's, not
        // the table's (C39; `start_paragraph`).
        let tabled = last_element_is_table(self.written_since(since));
        if tabled {
            self.content.body.table_after = None;
        } else {
            self.set_last_after(since, |_| padding + spaces.after);
        }
        if keeps.is_some() {
            self.end_keep(since);
        }
        self.content.body.callouts.pop();
        self.containers.pop();
        self.content.body.callout_below = Some((padding, spaces.after));
        self.content.body.callout_table = tabled;
        self.end_bookmark(bookmark);
    }

    /// The space after (twips) of the paragraph written last: its direct
    /// one, else its style's; 0 before the first.
    pub(crate) fn previous_after(&self) -> u32 {
        self.content.body.last_paragraph.as_ref().map_or(0, |(_, props)| {
            spacing_value(props.spacing.as_deref(), "w:after").unwrap_or_else(
                || {
                    props
                        .style
                        .as_deref()
                        .map_or(0, |style| self.styles.spacing_of(style).1)
                },
            )
        })
    }

    /// A notebook cell (C22, D29): the prompt, the input and the outputs,
    /// each part a block P from the next, as code blocks are.
    fn cell(&mut self, cell: &Cell) {
        let bookmark =
            cell.attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
        if cell.show_input {
            if self.config.notebook.show_prompts {
                self.cell_prompt("In", cell.execution_count);
            }
            let language =
                (!cell.language.is_empty()).then_some(cell.language.as_str());
            // The outer cell already owns this label's bookmark.
            let mut attrs = cell.attrs.clone();
            attrs.id = None;
            self.code_block(language, &cell.source, &attrs);
        }
        if cell.show_output {
            self.containers.push(Container::CellOutput);
            for output in &cell.outputs {
                if self.config.notebook.show_prompts
                    && matches!(output.kind, OutputKind::Result)
                    && output.execution_count.is_some()
                {
                    self.cell_prompt("Out", output.execution_count);
                }
                // C39: the cell's own spaces hold at an output's edges, P
                // from the cell's other parts, not a table's.
                let since = self.buffer().len();
                self.content.body.edges.push(Edge {
                    paragraphs: self.content.body.paragraphs,
                    before: None,
                });
                self.blocks(output.pick("docx"));
                self.content.body.edges.pop();
                if last_element_is_table(self.written_since(since)) {
                    self.content.body.table_after = Some(self.cell_space());
                }
            }
            self.containers.pop();
        }
        self.end_bookmark(bookmark);
    }

    /// P, the space between a notebook cell's parts (D29).
    fn cell_space(&self) -> u32 {
        self.design
            .text
            .paragraph_spacing
            .or(defaults::builtin().text.paragraph_spacing)
            .map_or(0, twips)
    }

    fn cell_prompt(&mut self, name: &str, count: Option<i64>) {
        let count = count.map_or_else(|| " ".into(), |n| n.to_string());
        self.body_text_paragraph(&format!("{name} [{count}]:"), "Cell Prompt");
    }

    fn code_block(&mut self, lang: Option<&str>, text: &str, attrs: &Attrs) {
        let code = CodeAttrs::from_attrs(attrs);
        let output = self.containers.contains(&Container::CellOutput);
        let unhighlighted = output
            || attrs.classes.iter().any(|class| {
                class == "output-text"
                    || class.starts_with("output-stream-")
                    || class == "output-error"
                    || class == "output-json"
            });
        // A standard error or error output takes the error box (C23).
        let error = attrs.classes.iter().any(|class| {
            class == "output-stream-stderr" || class == "output-error"
        });
        let lines = if let Some(pair) = attrs.pairs.get("ansi") {
            self.ansi_lines(pair)
        } else {
            let syntax = resolve_syntax(lang, code.plain || unhighlighted);
            self.token_lines(syntax, text)
        };
        let frame = if error {
            CodeBox::error(self.design)
        } else {
            CodeBox::of(self.design)
        };
        let name = if output { "Cell Output" } else { "Source Code" };
        self.code_lines(name, &lines, &code, &frame);
    }

    /// The runs of each line of `text`: the token runs of its grammar in
    /// the design's theme, else one plain run (C17, C18).
    fn token_lines(&mut self, syntax: SyntaxChoice, text: &str) -> CodeLines {
        let normalized = text.replace("\r\n", "\n");
        let text = normalized.strip_suffix('\n').unwrap_or(&normalized);
        let theme = code::theme(self.design);
        let highlighted = match (syntax, theme) {
            (SyntaxChoice::Syntax(syntax), Some(theme)) => {
                code::highlight(syntax, text, theme).map(|lines| (lines, theme))
            }
            _ => None,
        };
        let Some((lines, theme)) = highlighted else {
            return text
                .split('\n')
                .map(|line| vec![(line.to_owned(), RunProps::default())])
                .collect();
        };
        // C18: a run takes its token style, and as direct formatting what
        // its own scopes give it that the style does not.
        let text_color = palette(self.design, "text");
        let mut looks = std::collections::BTreeMap::new();
        let mut result = Vec::with_capacity(lines.len());
        for tokens in lines {
            let mut runs = Vec::with_capacity(tokens.len());
            for token in tokens {
                let own = *looks
                    .entry(token.style)
                    .or_insert_with(|| code::token_look(theme, token.style));
                let look = token.look;
                let style =
                    self.styles.ensure(token.style, StyleKind::Character);
                let color = (look.color != own.color).then(|| {
                    look.color.map_or_else(|| text_color.clone(), hex)
                });
                let props = RunProps {
                    style: Some(style),
                    color,
                    bold: look.bold && !own.bold,
                    bold_off: !look.bold && own.bold,
                    italic: look.italic && !own.italic,
                    italic_off: !look.italic && own.italic,
                    underline: look.underline && !own.underline,
                    ..Default::default()
                };
                runs.push((token.text, props));
            }
            result.push(runs);
        }
        result
    }

    /// The runs of each line of an ANSI-coloured output, in the code's own
    /// font: no character style, the terminal's colours and effects.
    fn ansi_lines(&mut self, pair: &str) -> CodeLines {
        use crate::notebook::ansi;

        let spans = ansi::parse(pair);
        let mut lines = vec![Vec::new()];
        for span in &spans {
            for (index, text) in span.text.split('\n').enumerate() {
                if index > 0 {
                    lines.push(Vec::new());
                }
                if !text.is_empty() {
                    // The initial line exists; subsequent lines are pushed
                    // above.
                    lines
                        .last_mut()
                        .expect("output line exists")
                        .push((span.style, text));
                }
            }
        }
        if spans.last().is_some_and(|span| span.text.ends_with('\n')) {
            lines.pop();
        }
        // ANSI inverse without colours swaps the text and the background.
        let inverse =
            [palette(self.design, "text"), palette(self.design, "background")];
        lines
            .iter()
            .map(|segments| {
                segments
                    .iter()
                    .map(|(style, text)| {
                        ((*text).to_owned(), ansi_run_props(style, &inverse))
                    })
                    .collect()
            })
            .collect()
    }

    /// Forgets the callout just written, for a block that starts no
    /// paragraph through [`Emitter::start_paragraph`] (a numbered
    /// equation's frame).
    pub(crate) fn clear_callout_below(&mut self) {
        self.content.body.callout_below = None;
    }

    /// Whether the next code box takes the alternate borders; every box
    /// flips it ([`CodeBox::borders`]).
    pub(crate) fn alternate_code_box(&mut self) -> bool {
        let alternate = self.content.body.code_parity;
        self.content.body.code_parity = !alternate;
        alternate
    }

    /// Writes a code block's lines, one paragraph each, in style `name`
    /// (Source Code, or Cell Output), with `frame`'s box (T113).
    ///
    /// Every line draws the box's sides and the first and last its top and
    /// bottom, as direct borders, and every other box splits its top and
    /// bottom the other way: Word then groups no two blocks. Line one
    /// and line n-1 keep with the next (C26), as the one paragraph's
    /// widow and orphan control kept a block's ends together. A numbered
    /// line hangs its number, right-aligned in its column, before a tab to
    /// the code; a highlighted line is shaded across the box.
    fn code_lines(
        &mut self, name: &str, lines: &CodeLines, code: &CodeAttrs,
        frame: &CodeBox,
    ) {
        let style = self.styles.ensure(name, StyleKind::Paragraph);
        // The code of a listing figure follows its caption, whose space
        // after is the gap, or opens an uncaptioned figure, whose space
        // before it holds, at least; it ends the figure, whose space after
        // it holds, at least.
        let (own_before, own_after) = self.styles.spacing_of(&style);
        let listing_before = self.content.body.listing_before.take();
        let listing = self.content.body.listing_after.take().map(|space| {
            let before =
                listing_before.map_or(0, |space| space.max(own_before));
            (before, space.max(own_after))
        });
        let (left, right, bar) = self.code_columns(frame);
        let count = lines.len().max(1);
        let numbers = code.numbered.then(|| {
            let last = code.start.saturating_add(count as u64 - 1);
            let digits = last.to_string().len();
            let size = code::code_size(self.design);
            (digits.max(3), code::number_column(digits, size))
        });
        // A highlighted line is filled across the box (C12), its sides
        // drawn in its fill.
        let lit = CodeBox {
            fill: palette(self.design, "highlight"),
            ..frame.clone()
        };
        let alternate = self.alternate_code_box();
        let empty = Vec::new();
        for index in 0..count {
            let runs = lines.get(index).unwrap_or(&empty);
            let (first, last) = (index == 0, index + 1 == count);
            let number = code.start.saturating_add(index as u64);
            let mut spacing = Vec::new();
            if first && let Some((before, _)) = listing {
                spacing.push(format!("w:before=\"{before}\""));
            }
            if !last {
                spacing.push("w:after=\"0\"".to_owned());
            } else if let Some((_, after)) = listing {
                spacing.push(format!("w:after=\"{after}\""));
            }
            let spacing = (!spacing.is_empty())
                .then(|| format!("<w:spacing {}/>", spacing.join(" ")));
            let (ind, tabs) = match numbers {
                Some((_, hanging)) => {
                    let text = left + hanging;
                    (
                        format!(
                            "<w:ind w:left=\"{text}\" w:right=\"{right}\" w:hanging=\"{hanging}\"/>"
                        ),
                        vec![format!(
                            "<w:tab w:val=\"left\" w:pos=\"{text}\"/>"
                        )],
                    )
                }
                None => (
                    format!("<w:ind w:left=\"{left}\" w:right=\"{right}\"/>"),
                    Vec::new(),
                ),
            };
            let (line, shading) = if code.is_highlighted(number) {
                (&lit, Some(lit.shading()))
            } else {
                (frame, frame.rule.is_some().then(|| frame.shading()))
            };
            self.start_paragraph(ParaProps {
                style: Some(style.clone()),
                keep_next: count > 1 && (first || index + 2 == count),
                border: Some(line.borders(
                    first,
                    last,
                    bar.as_deref(),
                    alternate,
                )),
                shading,
                tabs,
                spacing,
                ind: Some(ind),
                ..Default::default()
            });
            if let Some((width, _)) = numbers {
                let style = self
                    .styles
                    .ensure("Code Line Number", StyleKind::Character);
                self.code_run(
                    &format!("{number:>width$}"),
                    &RunProps { style: Some(style), ..Default::default() },
                );
                self.buffer().push_str("<w:r><w:tab/></w:r>");
            }
            let mut column = 0;
            for (text, props) in runs {
                let text = code::expand_tabs(text, &mut column);
                self.code_run(&text, props);
            }
            self.end_paragraph();
        }
    }

    /// The left and right indents (twips) of a code line among the open
    /// containers, and the left border of a quote or callout around it.
    ///
    /// The code's text sits its padding inside the container's text (C12).
    /// Inside a quote or a callout the container's bar is the line's left
    /// border (C20): it stays where the container draws it, so its space
    /// grows by the padding, which Word holds in whole points; the indent
    /// takes the same whole points.
    fn code_columns(&self, frame: &CodeBox) -> (i64, i64, Option<String>) {
        let text = self.text_left();
        let right = self.container_right() + frame.inset_right();
        let Some(bar) = self.container_bar() else {
            return (text + frame.inset_left(), right, None);
        };
        let space = attribute(&bar, "w:space")
            .and_then(|space| space.parse::<u32>().ok())
            .unwrap_or(0);
        let pad =
            (frame.left.0.round() as u32).min(31u32.saturating_sub(space));
        let bar = with_attribute(&bar, "w:space", &(space + pad).to_string());
        (text + i64::from(pad) * 20, right, Some(bar))
    }

    /// The left of the text of a paragraph among the open containers: the
    /// containers' insets and, in a list, the item's text.
    pub(crate) fn text_left(&self) -> i64 {
        let base = self.container_left();
        match self.content.body.lists.last() {
            Some(frame) => {
                base + i64::from(self.numbering.geometry().left(frame.level))
            }
            None => base,
        }
    }

    /// The sum of the right indents of the open styles.
    pub(crate) fn container_right(&self) -> i64 {
        self.containers
            .iter()
            .filter_map(|container| match container {
                Container::Style(style) => {
                    Some(self.styles.right_indent_of(style))
                }
                _ => None,
            })
            .sum()
    }

    /// The left border of the innermost quote or callout the next
    /// paragraph is in, outside a table cell or a cell output.
    fn container_bar(&self) -> Option<String> {
        let bar = self.bar_container(None)?;
        self.styles.border_side(&bar, "w:left")
    }

    /// The innermost open quote or callout, other than style `own`, inside
    /// any table cell or notebook output (exception 7, C20).
    fn bar_container(&self, own: Option<&str>) -> Option<String> {
        let quotes = ["Block Text", "Footnote Block Text"]
            .map(|name| self.styles.id_for(name, StyleKind::Paragraph));
        self.containers
            .iter()
            .rev()
            .take_while(|container| {
                !matches!(
                    container,
                    Container::TableCell | Container::CellOutput
                )
            })
            .find_map(|container| match container {
                Container::Style(id)
                    if quotes.contains(&Some(id.as_str()))
                        || self.content.body.callouts.contains(id) =>
                {
                    Some(id.clone())
                }
                _ => None,
            })
            .filter(|bar| Some(bar.as_str()) != own)
    }

    fn code_run(&mut self, text: &str, props: &RunProps) {
        if text.is_empty() {
            return;
        }
        self.buffer().push_str(&format!(
            "<w:r>{}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
            props.to_xml(),
            xml::escape(text),
        ));
    }

    /// Inserts a well-formed raw fragment, validating against the output root.
    pub(crate) fn raw_openxml(&mut self, text: &str, inline: bool) {
        let tag = if inline { "w:p" } else { "w:body" };
        let namespaces = super::document_namespaces(None);
        let wrapped = format!("<{tag}{namespaces}>{text}</{tag}>");
        match super::validate::parse_xml(&wrapped) {
            Ok(tree) => {
                if !inline {
                    self.content.body.rule_before = None;
                    self.ensure_list_marker();
                    if tree
                        .children
                        .iter()
                        .find(|node| {
                            !matches!(
                                node.name.as_str(),
                                "w:bookmarkStart" | "w:bookmarkEnd"
                            )
                        })
                        .is_some_and(|node| node.name == "w:tbl")
                    {
                        self.separate_table(None);
                    }
                }
                self.buffer().push_str(text);
            }
            Err(error) => self.content_warning(
                "docx-raw-invalid",
                format!("invalid raw OpenXML: {error}"),
            ),
        }
    }

    /// Readies the flow for a table about to start (C38 to C40). A table
    /// holds no space of its own, so its neighbours do, by Word's
    /// larger-of rule: the paragraph above takes the larger of its own
    /// space after and `before` twips, and the next paragraph the table's
    /// space below (`table_after`). `None` keeps the paragraph's own: under
    /// a table's caption, above an equation's frame or raw OpenXML. Right
    /// after another table a separator paragraph's space before and exact
    /// line make up the larger of the two tables' spaces, as they make up
    /// the table's own space before a table that opens the document.
    ///
    /// At a quote's or a design div's top edge the paragraph above takes
    /// the container's space before instead, and at a notebook output's
    /// keeps its own; so does a tight list's item (C4) and the marker
    /// paragraph of a list item that the table starts (C40).
    pub(crate) fn separate_table(&mut self, before: Option<u32>) {
        self.space_above_table(before);
        // Every open div's content has begun (`div_inner`, C152).
        for block in &mut self.content.body.divs {
            block.tabled = true;
        }
    }

    /// The space above a table about to be written ([`Self::separate_table`]).
    fn space_above_table(&mut self, before: Option<u32>) {
        if self.ensure_list_marker() {
            return;
        }
        let body = &mut self.content.body;
        let previous = body.table_after.take();
        // A table holds no space before: the rule's space after stands,
        // short of the rule's line (C8).
        let rule = body.rule_before.take();
        // A group that starts with a table has no first paragraph to hold
        // its space before.
        body.figure_before = None;
        let below = body.callout_below.take();
        body.callout_table = false;
        let edge = body
            .edges
            .last()
            .filter(|edge| edge.paragraphs == body.paragraphs)
            .map(|edge| edge.before);
        let before = match edge {
            Some(edge) if before.is_some() => edge,
            _ => before,
        };
        let padding = below.map_or(0, |(padding, _)| padding);
        if last_element_is_table(self.buffer()) {
            let above = previous.or(below.map(|(_, after)| after));
            let space = padding + above.unwrap_or(0).max(before.unwrap_or(0));
            self.separator(space);
            return;
        }
        let Some(space) = before else {
            return;
        };
        if self.in_tight_list() {
            return;
        }
        let Some(at) = self.last_in_flow() else {
            // A table that opens the document keeps its space before on
            // page 1 (design.md §0.3, "Page tops"), as in the PDF and HTML:
            // a separator paragraph holds it (C38).
            if space > 0 && self.opens_body() {
                self.separator(padding + space);
            }
            return;
        };
        // A page break's paragraph ends on the next page, where the table
        // starts at the top, as it does in the PDF.
        if self.buffer()[at..].contains("<w:br w:type=\"page\"/>") {
            return;
        }
        let line = rule
            .as_deref()
            .and_then(|rule| self.styles.exact_line_of(rule))
            .unwrap_or(0);
        let space = (padding + space).saturating_sub(line);
        // Its own, as `space_div` will leave it.
        if space > self.last_own_after() {
            self.set_last_after(at, |_| space);
        }
    }

    /// Whether nothing precedes the next block in the document's body: no
    /// paragraph, table or content control (a footnote starts with its
    /// paragraph, a table's cell inside its table).
    fn opens_body(&mut self) -> bool {
        if self.part != super::Part::Document
            || self.content.body.last_paragraph.is_some()
        {
            return false;
        }
        let buffer = self.buffer();
        ["<w:p>", "<w:p ", "<w:tbl", "<w:sdt"]
            .iter()
            .all(|tag| !buffer.contains(tag))
    }

    /// Whether the last block written is a table, which a block that
    /// starts with a table follows with a separator paragraph.
    pub(crate) fn follows_table(&mut self) -> bool {
        last_element_is_table(self.buffer())
    }

    /// A paragraph between two tables, before a table that opens the body,
    /// or after a table that ends the body, a footnote or a cell: its space
    /// before and its exact line, Word's least (0.7 pt), make `space` twips,
    /// or the line alone (C38).
    fn separator(&mut self, space: u32) {
        let before = space.saturating_sub(SEPARATOR_LINE);
        // Inside a block with a keep key it keeps with the table after
        // (C70).
        let keeps = if self.content.body.kept() {
            "<w:keepNext/><w:keepLines/>"
        } else {
            ""
        };
        self.buffer().push_str(&format!(
            concat!(
                "<w:p><w:pPr>{}<w:spacing w:before=\"{}\" w:after=\"0\" ",
                "w:line=\"{}\" w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"2\"/>",
                "<w:szCs w:val=\"2\"/></w:rPr></w:pPr></w:p>"
            ),
            keeps, before, SEPARATOR_LINE,
        ));
    }

    /// The space before and after (twips) that a paragraph of style `style`
    /// keeps inside the innermost open design div, when it is that div's
    /// style ([`Self::space_div`]), once the div's content has begun with a
    /// paragraph or a table (C152): the paragraph that opens it keeps the
    /// style's space before, as `space_div` leaves it, and one written
    /// before it is outside it.
    fn div_inner(&self, style: Option<&str>) -> Option<(u32, u32)> {
        let block = self.content.body.divs.last()?;
        let innermost = self.innermost_style();
        let begun = block.tabled || self.content.body.paragraphs > block.start;
        (begun
            && style == Some(block.style.as_str())
            && innermost.as_deref() == Some(block.style.as_str()))
        .then_some(block.inner)
    }

    /// The space before and after (twips) of a paragraph with `props`, as
    /// [`Self::space_div`] will leave them: its direct ones, else the open
    /// design div's inner ones for a paragraph of the div's style
    /// ([`Self::div_inner`]), else its style's.
    fn own_spacing(&self, props: &ParaProps) -> (u32, u32) {
        let style = props.style.as_deref();
        let base = self.div_inner(style).unwrap_or_else(|| {
            style.map_or((0, 0), |style| self.styles.spacing_of(style))
        });
        let direct = |key| spacing_value(props.spacing.as_deref(), key);
        (
            direct("w:before").unwrap_or(base.0),
            direct("w:after").unwrap_or(base.1),
        )
    }

    /// The space after (twips) of the paragraph written last, as
    /// [`Self::space_div`] will leave it: the innermost open div's inner
    /// one when that div recorded it ([`Self::own_spacing`]), else its
    /// direct one or its style's ([`Self::previous_after`]), as for the
    /// last paragraph of a nested div of the same style, since closed,
    /// which `space_div` leaves alone (C152); 0 before the first.
    fn last_own_after(&self) -> u32 {
        let Some((at, props)) = self.content.body.last_paragraph.as_ref()
        else {
            return 0;
        };
        let recorded = self.content.body.divs.last().is_some_and(|block| {
            block.paragraphs.iter().any(|paragraph| paragraph.at == *at)
        });
        if recorded {
            self.own_spacing(props).1
        } else {
            self.previous_after()
        }
    }

    /// A callout that ends the body or a footnote keeps its bottom padding
    /// alone as its last paragraph's space after, so that Word's bar ends
    /// with the padding there too (C21; [`Self::callout_gap`]).
    fn end_callout_space(&mut self) {
        let Some((padding, _)) = self.content.body.callout_below.take() else {
            return;
        };
        if let Some(at) = self.last_in_flow() {
            self.set_last_after(at, |_| padding);
        }
    }

    /// OOXML bodies, footnotes and cells must not end with a table.
    pub(crate) fn finish_block_sequence(&mut self) {
        debug_assert!(!self.content.body.pending_page_break);
        self.end_callout_space();
        self.content.body.table_after = None;
        self.content.body.rule_before = None;
        self.content.body.callout_table = false;
        // No space past the container's edge, and no blank page (C38).
        if last_element_is_table(self.buffer()) {
            self.separator(0);
        }
    }
}

/// Word's least exact line (twips), 0.7 pt: a separator paragraph's
/// (`docx/furniture.rs`).
pub(crate) const SEPARATOR_LINE: u32 = 14;

/// Whether a block at the edge of a quote or a spaced design div writes its
/// paragraphs in a style of its own, which takes the container's space
/// there (C9, C74): a heading, a rule or code.
fn edge_block(block: &Block) -> bool {
    matches!(
        block,
        Block::Heading { .. }
            | Block::ThematicBreak { .. }
            | Block::CodeBlock { .. }
    )
}

/// Whether a block at the top of a quote or a spaced design div takes the
/// container's space before in place of its own (C147): an edge block
/// ([`edge_block`]), a figure whose first paragraph is its caption, its
/// image or its code, a callout, a definition list's first term or display
/// math. A table that opens a figure takes it as a table does (C39), and
/// a numbered equation's frame is a table.
fn top_block(block: &Block) -> bool {
    match block {
        Block::Figure { .. } => !opens_with_table(block),
        Block::Callout { .. } | Block::DefinitionList { .. } => true,
        Block::Math { number, .. } => number.is_none(),
        _ => edge_block(block),
    }
}

/// Whether `block` starts with a table: a table, an uncaptioned table
/// figure, or a sub-figure group whose first block does.
fn opens_with_table(block: &Block) -> bool {
    match block {
        Block::Table { .. } => true,
        Block::Figure { kind, caption, number, body, .. } => match kind {
            FigureKind::Table => caption.is_none() && number.is_none(),
            FigureKind::Other => body.first().is_some_and(opens_with_table),
            FigureKind::Image | FigureKind::Listing => false,
        },
        _ => false,
    }
}

/// Whether Word writes nothing for `block`: a raw block of another format,
/// or a div that holds nothing (C141).
fn writes_no_block(design: &Design, block: &Block) -> bool {
    crate::design::holds_nothing(design, std::slice::from_ref(block), "openxml")
}

/// The first of `blocks` that Word writes, or where that is a quote or a
/// div, its first at any depth: the block that opens them all (C147).
fn first_leaf<'a>(design: &Design, blocks: &'a [Block]) -> Option<&'a Block> {
    let mut first = blocks.iter().find(|b| !writes_no_block(design, b))?;
    while let Block::BlockQuote { blocks, .. } | Block::Div { blocks, .. } =
        first
        && let Some(inner) = blocks.iter().find(|b| !writes_no_block(design, b))
    {
        first = inner;
    }
    Some(first)
}

/// The last of `blocks` that Word writes, or where that is a quote or a
/// div, its last at any depth: the block that ends them all.
fn last_leaf<'a>(design: &Design, blocks: &'a [Block]) -> Option<&'a Block> {
    let mut last = blocks.iter().rev().find(|b| !writes_no_block(design, b))?;
    while let Block::BlockQuote { blocks, .. } | Block::Div { blocks, .. } =
        last
        && let Some(inner) =
            blocks.iter().rev().find(|b| !writes_no_block(design, b))
    {
        last = inner;
    }
    Some(last)
}

/// The value of attribute `key` of a `w:spacing` element.
fn spacing_value(spacing: Option<&str>, key: &str) -> Option<u32> {
    let spacing = spacing?;
    let start = spacing.find(&format!(" {key}=\""))? + key.len() + 3;
    let end = start + spacing[start..].find('"')?;
    spacing[start..end].parse().ok()
}

/// A `w:spacing` element, `spacing`'s or a new one, with attribute `key`
/// set to `value` and its other attributes kept.
fn respaced(spacing: Option<&str>, key: &str, value: u32) -> String {
    let set = format!("{key}=\"{value}\"");
    let mut attrs: Vec<String> = spacing
        .map(|s| s.trim_start_matches("<w:spacing").trim_end_matches("/>"))
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    match attrs.iter_mut().find(|a| a.starts_with(&format!("{key}="))) {
        Some(attr) => *attr = set,
        None if key == "w:before" => attrs.insert(0, set),
        None => attrs.push(set),
    }
    format!("<w:spacing {}/>", attrs.join(" "))
}

/// Whether the first element the remaining blocks write is a paragraph of
/// their own, which can carry a page break as `w:pageBreakBefore`.
///
/// Word renders a break paragraph that lands at the top of a page as a blank
/// page, while a paragraph that already starts a page ignores the property.
fn next_starts_own_paragraph<'b>(
    mut blocks: impl Iterator<Item = &'b Block>,
) -> bool {
    match blocks.find(|block| !writes_nothing(block)) {
        Some(Block::Paragraph { inlines, .. }) => !inlines.is_empty(),
        Some(Block::Heading { .. }) => true,
        _ => false,
    }
}

/// Indices of the top-level divs written right after the title (design.md
/// §8.6): the document has a title, and the div's style has a frame anchored
/// to it that writer wrote (a reference style of the same name wins).
pub(crate) fn beside_title(
    doc: &Document, design: &Design, styles: &StyleTable,
) -> Vec<usize> {
    if doc.meta.title.is_none() {
        return Vec::new();
    }
    let anchored = |block: &Block| {
        let Block::Div { attrs, .. } = block else {
            return false;
        };
        crate::design::style_for(design, attrs).is_some_and(|name| {
            styles.framed(name)
                && design.styles[name]
                    .frame
                    .is_some_and(|frame| frame.anchor == FrameAnchor::Title)
        })
    };
    (0..doc.blocks.len())
        .filter(|&index| anchored(&doc.blocks[index]))
        .collect()
}

/// Raw blocks for other formats leave the DOCX body untouched.
fn writes_nothing(block: &Block) -> bool {
    match block {
        Block::Raw { format, .. } => format != "openxml",
        _ => false,
    }
}

fn capitalized(kind: &str) -> String {
    let mut chars = kind.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

pub(crate) fn last_element_is_table(mut text: &str) -> bool {
    loop {
        text = text.trim_end();
        if text.ends_with("-->") {
            let Some(start) = text.rfind("<!--") else {
                return false;
            };
            text = &text[..start];
            continue;
        }
        if text.ends_with("?>") {
            let Some(start) = text.rfind("<?") else {
                return false;
            };
            text = &text[..start];
            continue;
        }
        if !text.ends_with("/>") {
            return text.ends_with("</w:tbl>");
        }
        let Some(start) = text.rfind('<') else {
            return false;
        };
        let end = &text[start..];
        if empty_tag_is(end, "w:bookmarkEnd")
            || empty_tag_is(end, "w:bookmarkStart")
        {
            text = &text[..start];
        } else {
            return empty_tag_is(end, "w:tbl");
        }
    }
}

fn empty_tag_is(text: &str, name: &str) -> bool {
    text.strip_prefix('<').and_then(|text| text.strip_prefix(name)).is_some_and(
        |suffix| suffix.starts_with(|c: char| c.is_whitespace() || c == '/'),
    )
}

/// The lines of a code block, each its runs: the text and its properties.
type CodeLines = Vec<Vec<(String, RunProps)>>;

/// The spaces (twips) around a callout's paragraphs (C21, C24): the box's
/// top and bottom padding, the Callout style's space before and after, and
/// the space below the title, Callout Title's space after.
struct CalloutSpaces {
    top: u32,
    bottom: u32,
    before: u32,
    after: u32,
    title: u32,
}

/// The design's callout spaces, layer 0's for each key it leaves unset.
fn callout_spaces(design: &Design) -> CalloutSpaces {
    let builtin = defaults::builtin();
    let padding = |design: &Design| design.callout.padding.unwrap_or_default();
    let (own, layer) = (padding(design), padding(builtin));
    let style = |design: &'_ Design, name: &str| {
        let name = crate::design::normalise_style_key(name);
        design
            .styles
            .iter()
            .find(|(key, _)| crate::design::normalise_style_key(key) == name)
            .map(|(_, style)| (style.space_before, style.space_after))
    };
    // A style's space before, or with `after` its space after.
    let space = |name: &str, after: bool| {
        let pick = |(before, below): (Option<Pt>, Option<Pt>)| {
            if after { below } else { before }
        };
        style(design, name)
            .and_then(pick)
            .or_else(|| style(builtin, name).and_then(pick))
            .map_or(0, twips)
    };
    let pad =
        |own: Option<Pt>, layer: Option<Pt>| own.or(layer).map_or(0, twips);
    CalloutSpaces {
        top: pad(own.top, layer.top),
        bottom: pad(own.bottom, layer.bottom),
        before: space("callout", false),
        after: space("callout", true),
        title: space("callout title", true),
    }
}

/// The value of attribute `name` in the start tag of `element`.
fn attribute<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = element.find(&key)? + key.len();
    let end = element[start..].find('"')? + start;
    Some(&element[start..end])
}

/// `element` with attribute `name` set to `value`, appended if absent.
fn with_attribute(element: &str, name: &str, value: &str) -> String {
    let key = format!(" {name}=\"");
    if let Some(start) = element.find(&key).map(|at| at + key.len())
        && let Some(end) = element[start..].find('"').map(|at| at + start)
    {
        return format!("{}{value}{}", &element[..start], &element[end..]);
    }
    let end = element.rfind("/>").unwrap_or(element.len());
    format!("{} {name}=\"{value}\"{}", &element[..end], &element[end..])
}

/// The run properties of ANSI-styled output text; `swap` is the text and
/// background colours an ANSI inverse without its own colours takes for its
/// background and its text.
fn ansi_run_props(style: &anstyle::Style, swap: &[String; 2]) -> RunProps {
    use crate::notebook::ansi;
    use anstyle::Effects;

    let effects = style.get_effects();
    let inverse = effects.contains(Effects::INVERT);
    let color = |color: Option<anstyle::Color>, default: &str| {
        color
            .map(|color| {
                let (red, green, blue) = ansi::rgb(color);
                format!("{red:02X}{green:02X}{blue:02X}")
            })
            .or_else(|| inverse.then(|| default.to_owned()))
    };
    let (foreground, background) = ansi::colors(style);
    RunProps {
        bold: effects.contains(Effects::BOLD),
        italic: effects.contains(Effects::ITALIC),
        strike: effects.contains(Effects::STRIKETHROUGH),
        color: color(foreground, &swap[1]),
        underline: effects.contains(Effects::UNDERLINE),
        shading: color(background, &swap[0]).map(|fill| code::shading(&fill)),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::MathDialect;

    fn math(number: Option<&str>) -> Block {
        Block::Math {
            source: "x".into(),
            dialect: MathDialect::Latex,
            attrs: Attrs::default(),
            number: number.map(str::to_owned),
            span: None,
        }
    }

    fn figure(kind: FigureKind, caption: bool, body: Vec<Block>) -> Block {
        Block::Figure {
            kind,
            caption: caption.then(|| vec![Inline::text("C")]),
            body,
            attrs: Attrs::default(),
            number: None,
            span: None,
        }
    }

    fn table() -> Block {
        Block::Table {
            columns: Vec::new(),
            head: Vec::new(),
            body: Vec::new(),
            foot: Vec::new(),
            attrs: Attrs::default(),
            span: None,
        }
    }

    #[test]
    fn a_top_block_writes_a_paragraph_of_its_own_style_or_a_callout() {
        // C147: display math is a paragraph of `Equation`, a numbered
        // equation a frame, which is a table.
        assert!(top_block(&math(None)));
        assert!(!top_block(&math(Some("1"))));
        let image = figure(FigureKind::Image, false, Vec::new());
        assert!(top_block(&image));
        assert!(top_block(&figure(FigureKind::Table, true, vec![table()])));
        assert!(!top_block(&figure(FigureKind::Table, false, vec![table()])));
        let tables = figure(FigureKind::Table, false, vec![table()]);
        assert!(!top_block(&figure(FigureKind::Other, false, vec![tables])));
        assert!(top_block(&figure(FigureKind::Other, false, vec![image])));
        assert!(top_block(&Block::DefinitionList {
            items: Vec::new(),
            span: None
        }));
        assert!(!top_block(&Block::paragraph(vec![Inline::text("P")])));
    }

    #[test]
    fn the_first_and_last_leaves_skip_what_word_does_not_write() {
        // C141: a raw block of another format and an empty div are no
        // block in Word.
        let design = Design::default();
        let raw = Block::Raw {
            format: "latex".into(),
            text: "\\relax".into(),
            span: None,
        };
        let empty = Block::Div {
            attrs: Attrs::default(),
            blocks: vec![raw.clone()],
            span: None,
        };
        let rule = Block::ThematicBreak { span: None };
        let blocks = vec![
            empty.clone(),
            Block::BlockQuote {
                blocks: vec![raw.clone(), math(None), rule.clone(), raw],
                span: None,
            },
            empty,
        ];
        assert_eq!(first_leaf(&design, &blocks), Some(&math(None)));
        assert_eq!(last_leaf(&design, &blocks), Some(&rule));
        assert_eq!(first_leaf(&design, &blocks[..1]), None);
    }

    #[test]
    fn ansi_properties_use_rpr_order_and_rendered_colours() {
        let inverse = ["23262B".to_owned(), "FAFAF7".to_owned()];
        let span = &crate::notebook::ansi::parse("\x1b[1;2;3;4;7;8;9;31mX")[0];
        assert_eq!(
            ansi_run_props(&span.style, &inverse).to_xml(),
            concat!(
                "<w:rPr><w:b/><w:bCs/>",
                "<w:i/><w:iCs/><w:strike/><w:color w:val=\"FAFAF7\"/>",
                "<w:u w:val=\"single\"/><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"B22B31\"/></w:rPr>",
            )
        );
        let span = &crate::notebook::ansi::parse("\x1b[7mX")[0];
        let props = ansi_run_props(&span.style, &inverse);
        assert_eq!(props.color.as_deref(), Some("FAFAF7"));
        assert!(props.shading.unwrap().contains("w:fill=\"23262B\""));
        let span = &crate::notebook::ansi::parse("\x1b[38;2;10;20;30mX")[0];
        let props = ansi_run_props(&span.style, &inverse);
        assert_eq!(props.color.as_deref(), Some("0A141E"));
        assert_eq!(props.shading, None);
    }

    #[test]
    fn attributes_are_read_and_replaced_in_a_start_tag() {
        let bar = "<w:left w:val=\"single\" w:sz=\"12\" w:space=\"12\"/>";
        assert_eq!(attribute(bar, "w:space"), Some("12"));
        assert_eq!(
            with_attribute(bar, "w:space", "22"),
            "<w:left w:val=\"single\" w:sz=\"12\" w:space=\"22\"/>"
        );
        assert_eq!(
            with_attribute("<w:left w:val=\"single\"/>", "w:space", "3"),
            "<w:left w:val=\"single\" w:space=\"3\"/>"
        );
    }

    #[test]
    fn table_boundary_ignores_bookmarks_comments_and_processing_instructions() {
        for suffix in [
            "",
            " ",
            "<w:bookmarkEnd w:id=\"1\"/>",
            "<w:bookmarkStart\nw:id=\"2\" w:name=\"x\"/>",
            "<!-- kept --><w:bookmarkEnd w:id=\"1\"/><?kept data?>",
        ] {
            assert!(last_element_is_table(&format!(
                "<w:tbl><w:tr/></w:tbl>{suffix}"
            )));
        }
        assert!(last_element_is_table("<w:tbl\n/>"));
        for xml in [
            "",
            "<w:p/>",
            "<w:tbl><w:tr/></w:tbl><w:p/>",
            "<w:tbl><w:tr/></w:tbl><w:tblPr/>",
        ] {
            assert!(!last_element_is_table(xml));
        }
    }
}
