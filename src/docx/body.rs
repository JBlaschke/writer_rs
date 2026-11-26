//! Document body and block rendering (docx-output.md §4.1–§4.7).
//! Owner: T40.

use std::sync::LazyLock;

use syntect::easy::ScopeRegionIterator;
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference};
use syntect::util::LinesWithEndings;

use crate::design::{Design, FrameAnchor, Pt};
use crate::docx::design::{half_points, hex, palette, twips};
use crate::html::highlight::{SYNTAXES, SyntaxChoice, resolve_syntax};
use crate::ir::{
    Attrs, Block, Cell, DefinitionItem, Document, Inline, ListItem, ListKind,
    OutputKind,
};
use crate::markdown::code::CodeAttrs;
use crate::resolve::{Term, term};

use super::styles::StyleTable;
use super::xml::{self, ParaProps, RunProps};
use super::{Container, Emitter, StyleKind};

/// Ordered scope prefixes mapped to pandoc's character-style vocabulary.
/// Innermost matching scopes take priority, then rows in this order.
pub const SCOPE_TOKENS: &[(&str, &str)] = &[
    ("comment.block.documentation", "DocumentationTok"),
    ("comment.line.documentation", "DocumentationTok"),
    ("comment", "CommentTok"),
    ("string.regexp", "SpecialStringTok"),
    ("constant.character.escape", "SpecialCharTok"),
    ("constant.character", "CharTok"),
    ("string", "StringTok"),
    ("constant.numeric.float", "FloatTok"),
    ("constant.numeric.integer.hexadecimal", "BaseNTok"),
    ("constant.numeric.integer.octal", "BaseNTok"),
    ("constant.numeric.integer.binary", "BaseNTok"),
    ("constant.numeric", "DecValTok"),
    ("constant", "ConstantTok"),
    ("keyword.control.import", "ImportTok"),
    ("keyword.control.include", "ImportTok"),
    ("meta.import", "ImportTok"),
    ("meta.preprocessor", "PreprocessorTok"),
    ("keyword.control.directive", "PreprocessorTok"),
    ("keyword.control", "ControlFlowTok"),
    ("keyword.operator", "OperatorTok"),
    ("keyword", "KeywordTok"),
    ("storage.modifier", "KeywordTok"),
    ("entity.name.tag", "KeywordTok"),
    ("meta.annotation", "AnnotationTok"),
    ("meta.decorator", "AnnotationTok"),
    ("storage.type.annotation", "AnnotationTok"),
    ("storage.type", "DataTypeTok"),
    ("entity.name.type", "DataTypeTok"),
    ("entity.name.class", "DataTypeTok"),
    ("support.type", "DataTypeTok"),
    ("support.class", "DataTypeTok"),
    ("support.function.builtin", "BuiltInTok"),
    ("support.function", "FunctionTok"),
    ("entity.name.function", "FunctionTok"),
    ("entity.other.attribute-name", "AttributeTok"),
    ("variable", "VariableTok"),
    ("invalid", "ErrorTok"),
];

static TOKEN_SCOPES: LazyLock<Vec<(Scope, &'static str)>> =
    LazyLock::new(|| {
        SCOPE_TOKENS
            .iter()
            .map(|&(prefix, style)| {
                // The literal scope prefixes above are valid syntect scopes.
                (Scope::new(prefix).expect("valid built-in scope"), style)
            })
            .collect()
    });

/// Context that is temporarily replaced when emitting a footnote part.
#[derive(Default)]
pub(crate) struct BodyState {
    lists: Vec<ListFrame>,
    in_abstract: bool,
    /// A page break that the next paragraph's properties carry.
    pending_page_break: bool,
    /// The open divs of design styles with a space key, innermost last.
    divs: Vec<DivBlock>,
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
    /// Where the last paragraph's properties start in its buffer (just
    /// after `<w:p>`) and what they are, so a sub-figure group can lay its
    /// space after on its last block (design.md §8.5).
    last_paragraph: Option<(usize, ParaProps)>,
}

/// An open div of a design style with a space key (design.md §8.5).
struct DivBlock {
    /// The div's paragraph style identifier.
    style: String,
    /// The space before and after (twips) its paragraphs keep between
    /// themselves.
    inner: (u32, u32),
    /// The paragraphs written with the div's style so far.
    paragraphs: Vec<DivParagraph>,
}

/// One paragraph of an open [`DivBlock`], as `start_paragraph` wrote it.
struct DivParagraph {
    /// Offset of its `w:pPr` in the part's buffer.
    at: usize,
    /// It is an item of a tight list inside the div.
    tight: bool,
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
        let name = RunProps {
            bold: block.name_weight.is_some_and(|weight| weight.0 >= 600),
            ..Default::default()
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
            // PDF and HTML set it: Word's paragraph mark joins that line.
            if author.affiliation.is_some() || author.email.is_some() {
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
            if matches!(block, Block::PageBreak { .. })
                && next_starts_own_paragraph(rest)
            {
                self.content.body.pending_page_break = true;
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
                    style: Some(style),
                    ..Default::default()
                });
                self.end_paragraph();
            }
            // Only before a block without a paragraph of its own; `blocks`
            // defers the other breaks onto the next paragraph's properties.
            Block::PageBreak { .. } => {
                self.start_paragraph(ParaProps::default());
                self.buffer().push_str("<w:r><w:br w:type=\"page\"/></w:r>");
                self.end_paragraph();
            }
            Block::Figure { .. } => self.figure(block),
            Block::Table { attrs, .. } => {
                let bookmark =
                    attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
                self.separate_table();
                self.table(block, None);
                self.end_bookmark(bookmark);
            }
            Block::Math { .. } => self.math_block(block),
            Block::Toc { depth, .. } => self.toc(*depth),
            Block::Bibliography { .. } => self.bibliography(),
        }
    }

    fn paragraph_style(&mut self, preceding_paragraph: bool) -> String {
        let mut tight = false;
        for container in self.containers.iter().rev() {
            let name = match container {
                Container::Style(style) => return style.clone(),
                Container::Footnote => "Footnote Text",
                Container::TableCell => "Compact",
                Container::TightList => {
                    tight = true;
                    continue;
                }
                Container::CellOutput => continue,
            };
            return self.styles.ensure(name, StyleKind::Paragraph);
        }
        let name = if tight {
            "Compact"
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
            self.styles.custom(name, StyleKind::Paragraph, None)
        } else {
            self.styles.ensure(name, StyleKind::Paragraph)
        };
        let previous = self.math_state.custom_div_style.clone();
        if custom {
            self.math_state.custom_div_style = Some(style.clone());
        }
        let inner = custom.then(|| self.styles.block_spacing(&style)).flatten();
        if let Some(inner) = inner {
            self.content.body.divs.push(DivBlock {
                style: style.clone(),
                inner,
                paragraphs: Vec::new(),
            });
        }
        self.containers.push(Container::Style(style));
        self.blocks(blocks);
        self.containers.pop();
        if inner.is_some()
            && let Some(block) = self.content.body.divs.pop()
        {
            self.space_div(block);
        }
        self.math_state.custom_div_style = previous;
    }

    /// Notes a paragraph about to be written with the open div's style, so
    /// [`Self::space_div`] can space the div's paragraphs when it ends.
    fn record_div_paragraph(&mut self, props: &ParaProps) {
        let at = self.buffer().len() + "<w:p>".len();
        let tight = self
            .containers
            .iter()
            .rev()
            .take_while(|container| !matches!(container, Container::Style(_)))
            .any(|container| *container == Container::TightList);
        if let Some(block) = self.content.body.divs.last_mut()
            && props.style.as_deref() == Some(block.style.as_str())
            && props.spacing.is_none()
        {
            block.paragraphs.push(DivParagraph {
                at,
                tight,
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
    /// have outside a div (Body Text's, or Compact's in a tight list), as
    /// direct formatting, written here because only now is the last
    /// paragraph known. A div of one paragraph needs none.
    fn space_div(&mut self, block: DivBlock) {
        let last = block.paragraphs.len().saturating_sub(1);
        if last == 0 {
            return;
        }
        let compact = block.paragraphs.iter().any(|p| p.tight).then(|| {
            let id = self.styles.ensure("Compact", StyleKind::Paragraph);
            self.styles.spacing_of(&id)
        });
        // Last first, so the offsets of the paragraphs before stay valid.
        for (index, paragraph) in block.paragraphs.iter().enumerate().rev() {
            let (before, after) = match compact {
                Some(compact) if paragraph.tight => compact,
                _ => block.inner,
            };
            // A sub-figure group's last paragraph keeps the space after
            // `set_last_after` gave it.
            let mut spacing = paragraph.props.spacing.clone();
            if index > 0 {
                spacing =
                    Some(respaced(spacing.as_deref(), "w:before", before));
            }
            if index < last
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
        if last_element_is_table(&self.buffer()[since..]) {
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
    /// its style's), as direct formatting over its other spacing.
    fn set_last_after(&mut self, since: usize, after: impl FnOnce(u32) -> u32) {
        let Some((at, props)) = self.content.body.last_paragraph.clone() else {
            return;
        };
        if at < since {
            return;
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
            return;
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
    }

    fn definitions(&mut self, items: &[DefinitionItem]) {
        for item in items {
            let style =
                self.styles.ensure("Definition Term", StyleKind::Paragraph);
            self.inline_paragraph(&item.term, style, false);
            for blocks in &item.definitions {
                self.styled_blocks(blocks, "Definition", false);
            }
        }
    }

    /// Starts a paragraph, including deferred list and footnote markers.
    pub(crate) fn start_paragraph(&mut self, mut props: ParaProps) {
        props.page_break_before |=
            std::mem::take(&mut self.content.body.pending_page_break);
        // A table cannot hold a space after, so the paragraph after a
        // table figure holds the figure's, at least, as its space before.
        if let Some(space) = self.content.body.table_after.take()
            && props.spacing.is_none()
        {
            let own = props
                .style
                .as_deref()
                .map_or(0, |style| self.styles.spacing_of(style).0);
            let before = space.max(own);
            props.spacing = Some(format!("<w:spacing w:before=\"{before}\"/>"));
        }
        // A sub-figure group's first paragraph holds the group's space
        // before, at least: Word has no block around the group.
        if let Some(space) = self.content.body.figure_before.take() {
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
        if props.style.as_deref().is_some_and(|style| {
            self.styles.id_for("heading 1", StyleKind::Paragraph) == Some(style)
        }) {
            self.heading_one();
        }
        let marker = if let Some(frame) = self.content.body.lists.last_mut() {
            let left = 720 * (u32::from(frame.level) + 1);
            if frame.first {
                frame.first = false;
                if let Some(checked) = frame.checked {
                    props.ind = Some(format!(
                        "<w:ind w:left=\"{left}\" w:hanging=\"360\"/>"
                    ));
                    Some(checked)
                } else {
                    props.num.get_or_insert((frame.level, frame.number));
                    None
                }
            } else {
                if props.num.is_none() && props.ind.is_none() {
                    props.ind = Some(format!(
                        "<w:ind w:left=\"{left}\" w:firstLine=\"0\"/>"
                    ));
                }
                None
            }
        } else {
            None
        };
        self.mark_paragraph_start();
        self.record_div_paragraph(&props);
        let at = self.buffer().len() + "<w:p>".len();
        self.content.body.last_paragraph = Some((at, props.clone()));
        self.buffer().push_str(&format!("<w:p>{}", props.to_xml()));
        let prefix = std::mem::take(&mut self.content.paragraph_prefix);
        self.buffer().push_str(&prefix);
        if let Some(checked) = marker {
            let props = RunProps {
                fonts: Some(
                    concat!(
                        "<w:rFonts w:ascii=\"Segoe UI Symbol\" ",
                        "w:hAnsi=\"Segoe UI Symbol\"/>"
                    )
                    .into(),
                ),
                ..Default::default()
            };
            self.body_text(if checked { "☒" } else { "☐" }, &props);
            self.buffer().push_str("<w:r><w:tab/></w:r>");
        }
    }

    /// Closes the current paragraph.
    pub(crate) fn end_paragraph(&mut self) {
        self.buffer().push_str("</w:p>");
        self.mark_paragraph_end();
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
        let number = match kind {
            ListKind::Bullet => self.numbering.bullet(),
            ListKind::Ordered { start } => self.numbering.ordered(*start),
        };
        if tight {
            self.containers.push(Container::TightList);
        }
        for item in items {
            self.content.body.lists.push(ListFrame {
                level,
                number,
                first: true,
                checked: item.checked,
            });
            self.blocks(&item.blocks);
            self.ensure_list_marker();
            self.content.body.lists.pop();
        }
        if tight {
            self.containers.pop();
        }
    }

    fn ensure_list_marker(&mut self) {
        if self.content.body.lists.last().is_some_and(|frame| frame.first) {
            let style = self.paragraph_style(false);
            self.start_paragraph(ParaProps {
                style: Some(style),
                ..Default::default()
            });
            self.end_paragraph();
        }
    }

    fn div(&mut self, blocks: &[Block], attrs: &Attrs) {
        let bookmark =
            attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
        if let Some(name) = crate::design::style_for(self.design, attrs) {
            self.styled_blocks(blocks, name, true);
        } else if let Some(name) = attrs.pairs.get("custom-style") {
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
        self.containers.push(Container::Style(style.clone()));
        self.start_paragraph(ParaProps {
            style: Some(style),
            keep_next: true,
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
        self.containers.pop();
        self.end_bookmark(bookmark);
    }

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
                self.blocks(output.pick("docx"));
            }
            self.containers.pop();
        }
        self.end_bookmark(bookmark);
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
        let syntax = resolve_syntax(lang, code.plain || unhighlighted);
        let normalized = text.replace("\r\n", "\n");
        let text = normalized.strip_suffix('\n').unwrap_or(&normalized);
        let highlighted = match syntax {
            SyntaxChoice::Syntax(syntax) => highlight(syntax, text),
            _ => None,
        };
        let lines = highlighted.unwrap_or_else(|| {
            text.split('\n')
                .map(|line| vec![("Verbatim Char", line.to_owned())])
                .collect()
        });
        let name = if output { "Cell Output" } else { "Source Code" };
        let style = self.styles.ensure(name, StyleKind::Paragraph);
        // The code of a listing figure follows its caption, whose space
        // after is the gap, or opens an uncaptioned figure, whose space
        // before it holds, at least; it ends the figure, whose space after
        // it holds, at least.
        let (own_before, own_after) = self.styles.spacing_of(&style);
        let before = self.content.body.listing_before.take();
        let spacing = self.content.body.listing_after.take().map(|space| {
            let before = before.map_or(0, |space| space.max(own_before));
            let after = space.max(own_after);
            format!("<w:spacing w:before=\"{before}\" w:after=\"{after}\"/>")
        });
        self.start_paragraph(ParaProps {
            style: Some(style),
            spacing,
            ..Default::default()
        });
        if let Some(pair) = attrs.pairs.get("ansi") {
            self.ansi_code_lines(pair, &code);
        } else {
            self.code_lines(&lines, &code);
        }
        self.end_paragraph();
    }

    fn ansi_code_lines(&mut self, pair: &str, code: &CodeAttrs) {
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
        let last =
            code.start.saturating_add(lines.len().saturating_sub(1) as u64);
        let width = last.to_string().len();
        let style = self.styles.ensure("Verbatim Char", StyleKind::Character);
        // ANSI inverse without colours swaps the text and the background.
        let inverse =
            [palette(self.design, "text"), palette(self.design, "background")];
        for (index, segments) in lines.iter().enumerate() {
            if index > 0 {
                self.buffer().push_str("<w:r><w:br/></w:r>");
            }
            let number = code.start.saturating_add(index as u64);
            let highlight = code
                .is_highlighted(number)
                .then(|| highlight_shading(self.design));
            if code.numbered {
                let style = self
                    .styles
                    .ensure("Code Line Number", StyleKind::Character);
                self.code_run(
                    &format!("{number:>width$} "),
                    RunProps {
                        style: Some(style),
                        shading: highlight.clone(),
                        ..Default::default()
                    },
                );
            }
            for (ansi_style, text) in segments {
                self.code_run(
                    text,
                    ansi_run_props(
                        ansi_style,
                        &style,
                        highlight.clone(),
                        &inverse,
                    ),
                );
            }
        }
    }

    fn code_lines(&mut self, lines: &[Vec<(&str, String)>], code: &CodeAttrs) {
        let last =
            code.start.saturating_add(lines.len().saturating_sub(1) as u64);
        let width = last.to_string().len();
        for (index, tokens) in lines.iter().enumerate() {
            if index > 0 {
                self.buffer().push_str("<w:r><w:br/></w:r>");
            }
            let number = code.start.saturating_add(index as u64);
            let shading = code
                .is_highlighted(number)
                .then(|| highlight_shading(self.design));
            if code.numbered {
                let style = self
                    .styles
                    .ensure("Code Line Number", StyleKind::Character);
                self.code_run(
                    &format!("{number:>width$} "),
                    RunProps {
                        style: Some(style),
                        shading: shading.clone(),
                        ..Default::default()
                    },
                );
            }
            for (name, text) in tokens {
                let style = self.styles.ensure(name, StyleKind::Character);
                self.code_run(
                    text,
                    RunProps {
                        style: Some(style),
                        shading: shading.clone(),
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn code_run(&mut self, text: &str, props: RunProps) {
        // Code keeps tabs and line boundaries; inline text normalizes newlines.
        let mut body = String::new();
        for (index, part) in text.split('\t').enumerate() {
            if index > 0 {
                body.push_str("<w:tab/>");
            }
            if !part.is_empty() {
                body.push_str(&format!(
                    "<w:t xml:space=\"preserve\">{}</w:t>",
                    xml::escape(part),
                ));
            }
        }
        self.buffer()
            .push_str(&format!("<w:r>{}{body}</w:r>", props.to_xml(),));
    }

    /// Inserts a well-formed raw fragment, validating against the output root.
    pub(crate) fn raw_openxml(&mut self, text: &str, inline: bool) {
        let tag = if inline { "w:p" } else { "w:body" };
        let namespaces = super::document_namespaces(None);
        let wrapped = format!("<{tag}{namespaces}>{text}</{tag}>");
        match super::validate::parse_xml(&wrapped) {
            Ok(tree) => {
                if !inline {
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
                        self.separate_table();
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

    pub(crate) fn separate_table(&mut self) {
        self.content.body.table_after = None;
        // A group that starts with a table has no first paragraph to hold
        // its space before.
        self.content.body.figure_before = None;
        self.ensure_list_marker();
        if last_element_is_table(self.buffer()) {
            self.buffer().push_str("<w:p/>");
        }
    }

    /// OOXML bodies, footnotes and cells must not end with a table.
    pub(crate) fn finish_block_sequence(&mut self) {
        debug_assert!(!self.content.body.pending_page_break);
        self.content.body.table_after = None;
        if last_element_is_table(self.buffer()) {
            self.buffer().push_str("<w:p/>");
        }
    }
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

fn last_element_is_table(mut text: &str) -> bool {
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

/// The shading of a highlighted code line: `colors.highlight` (T111).
fn highlight_shading(design: &Design) -> String {
    let fill = palette(design, "highlight");
    format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{fill}\"/>")
}

/// `swap` is the text and background colours an ANSI inverse without its
/// own colours takes for its background and its text.
fn ansi_run_props(
    style: &anstyle::Style, character_style: &str, highlight: Option<String>,
    swap: &[String; 2],
) -> RunProps {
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
    let shading = color(background, &swap[0]).map(|color| {
        format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{color}\"/>")
    });
    RunProps {
        style: Some(character_style.into()),
        bold: effects.contains(Effects::BOLD),
        italic: effects.contains(Effects::ITALIC),
        strike: effects.contains(Effects::STRIKETHROUGH),
        color: color(foreground, &swap[1]),
        underline: effects.contains(Effects::UNDERLINE),
        shading: shading.or(highlight),
        ..Default::default()
    }
}

fn highlight(
    syntax: &SyntaxReference, text: &str,
) -> Option<Vec<Vec<(&'static str, String)>>> {
    if text.is_empty() {
        return Some(vec![Vec::new()]);
    }
    let mut parser = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut lines = Vec::new();
    // Keep newline-aware lexing active while excluding terminators from runs.
    for line in LinesWithEndings::from(&format!("{text}\n")) {
        let operations = parser.parse_line(line, &SYNTAXES).ok()?;
        let body = line.strip_suffix('\n').unwrap_or(line);
        let mut tokens: Vec<(&'static str, String)> = Vec::new();
        for (region, operation) in ScopeRegionIterator::new(&operations, line) {
            stack.apply(operation).ok()?;
            let region = region.strip_suffix('\n').unwrap_or(region);
            if region.is_empty() {
                continue;
            }
            let style = token_style(&stack);
            if let Some((previous, text)) = tokens.last_mut()
                && *previous == style
            {
                text.push_str(region);
            } else {
                tokens.push((style, region.to_owned()));
            }
        }
        if body.is_empty() {
            tokens.clear();
        }
        lines.push(tokens);
    }
    Some(lines)
}

fn token_style(stack: &ScopeStack) -> &'static str {
    stack
        .as_slice()
        .iter()
        .rev()
        .find_map(|scope| {
            TOKEN_SCOPES.iter().find_map(|(prefix, style)| {
                prefix.is_prefix_of(*scope).then_some(*style)
            })
        })
        .unwrap_or("NormalTok")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_properties_use_rpr_order_and_rendered_colours() {
        let inverse = ["23262B".to_owned(), "FAFAF7".to_owned()];
        let span = &crate::notebook::ansi::parse("\x1b[1;2;3;4;7;8;9;31mX")[0];
        assert_eq!(
            ansi_run_props(&span.style, "VerbatimChar", None, &inverse)
                .to_xml(),
            concat!(
                "<w:rPr><w:rStyle w:val=\"VerbatimChar\"/><w:b/><w:bCs/>",
                "<w:i/><w:iCs/><w:strike/><w:color w:val=\"FAFAF7\"/>",
                "<w:u w:val=\"single\"/><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"B22B31\"/></w:rPr>",
            )
        );
        let span = &crate::notebook::ansi::parse("\x1b[7mX")[0];
        let props = ansi_run_props(&span.style, "V", None, &inverse);
        assert_eq!(props.color.as_deref(), Some("FAFAF7"));
        assert!(props.shading.unwrap().contains("w:fill=\"23262B\""));
        let span = &crate::notebook::ansi::parse("\x1b[38;2;10;20;30mX")[0];
        let shading = Some("<w:shd/>".into());
        let props = ansi_run_props(&span.style, "V", shading, &inverse);
        assert_eq!(props.color.as_deref(), Some("0A141E"));
        assert_eq!(props.shading.as_deref(), Some("<w:shd/>"));
    }

    #[test]
    fn highlighting_carries_multiline_scopes_and_keeps_exact_source() {
        let SyntaxChoice::Syntax(syntax) =
            resolve_syntax(Some("python"), false)
        else {
            panic!("embedded Python grammar is present");
        };
        let source =
            "def f():\n    \"\"\"Docs\n\n    continued\"\"\"\n    return 1";
        let lines = highlight(syntax, source).unwrap();
        assert_eq!(lines.len(), 5);
        assert!(lines[2].is_empty());
        assert!(lines[3].iter().any(|(style, text)| {
            *style == "DocumentationTok" && text.contains("continued")
        }));
        assert!(lines[4].iter().any(|(style, text)| {
            *style == "ControlFlowTok" && text == "return"
        }));
        assert_eq!(
            lines
                .iter()
                .map(|line| {
                    line.iter()
                        .map(|(_, text)| text.as_str())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n"),
            source
        );
    }

    #[test]
    fn scope_mapping_prefers_inner_scope_then_specific_prefix() {
        let mut stack = ScopeStack::from_vec(vec![
            Scope::new("source.python").unwrap(),
            Scope::new("comment.block.documentation.python").unwrap(),
        ]);
        assert_eq!(token_style(&stack), "DocumentationTok");
        stack.push(Scope::new("constant.character.escape.python").unwrap());
        assert_eq!(token_style(&stack), "SpecialCharTok");
        assert_eq!(token_style(&ScopeStack::new()), "NormalTok");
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
