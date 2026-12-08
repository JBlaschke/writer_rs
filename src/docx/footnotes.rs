//! DOCX footnote parts (docx-output.md §4.8).
//! Owner: T40.

use std::collections::{BTreeMap, BTreeSet};

use crate::design::{Design, FontRef, Pt, defaults, metrics};
use crate::ir::{
    Block, Document, FigureKind, Inline, RefForm, SourceKind, SourceSpan,
};
use crate::resolve::{BIBLIOGRAPHY_ANCHOR, anchor};

use super::body::{BodyState, SEPARATOR_LINE};
use super::design::{
    eighths, hex, note_raise, note_size, palette, style_or_builtin, twips,
};
use super::{Container, Emitter, Ids, Part, StyleKind, xml};

pub(crate) struct ContentState<'a> {
    /// Top-level blocks written right after the title (body::beside_title).
    pub(crate) beside_title: Vec<usize>,
    pub(crate) body: BodyState,
    pub(crate) span: Option<SourceSpan>,
    pub(crate) paragraph_prefix: String,
    /// The direct `w:ind` of the paragraph that takes `paragraph_prefix`,
    /// a note's first: Footnote Text's first-line indent (D32).
    pub(crate) prefix_indent: Option<String>,
    /// The space before (twips) of the paragraph that takes
    /// `paragraph_prefix`, after a note that ends with a table: the note
    /// gap less the line of the separator paragraph below the table (C49).
    pub(crate) prefix_before: Option<u32>,
    /// Whether the runs being written are inside a `w:hyperlink`, which
    /// Word cannot nest.
    pub(crate) in_hyperlink: bool,
    plan: ContentPlan<'a>,
    claimed: BTreeSet<String>,
}

#[derive(Default)]
struct ContentPlan<'a> {
    // The original label's address identifies its first logical occurrence.
    // Notes render in another part later; emission order cannot choose owners.
    bookmarks: BTreeMap<String, usize>,
    notes: Vec<Note<'a>>,
    inline_notes: BTreeMap<usize, usize>,
    numbers: BTreeMap<u32, usize>,
    references: BTreeSet<u32>,
    targets: Option<BTreeSet<String>>,
    /// The keys of the bibliography entries the document writes, each of
    /// which a cited item links to (D34).
    entries: BTreeSet<&'a str>,
}

#[derive(Clone)]
struct Note<'a> {
    id: u32,
    blocks: &'a [Block],
    span: Option<SourceSpan>,
    parent: Option<usize>,
    label: Option<&'a str>,
    bookmark: Option<String>,
}

/// Actual bookmark targets after the emitter's two-pass content planning.
pub(crate) fn visible_bookmarks(doc: &Document) -> BTreeSet<String> {
    ContentState::new(doc, &mut Ids::default(), Vec::new())
        .plan
        .bookmarks
        .into_keys()
        .collect()
}

impl<'a> ContentState<'a> {
    /// `beside_title` lists the top-level blocks written right after the
    /// title, so that notes are numbered in document order.
    pub(crate) fn new(
        doc: &'a Document, ids: &mut Ids, beside_title: Vec<usize>,
    ) -> Self {
        // Discover forward targets before choosing Page-reference content.
        // Resolved text may be a clone of the supplement; only one is emitted.
        let mut provisional_ids = *ids;
        let potential = ContentPlan::collect(
            doc, &beside_title, &mut provisional_ids, None,
        );
        let targets = potential.bookmarks.into_keys().collect();
        let mut plan =
            ContentPlan::collect(doc, &beside_title, ids, Some(targets));
        let mut reserved: BTreeSet<_> =
            plan.bookmarks.keys().cloned().collect();
        for index in 0..plan.notes.len() {
            let targeted = plan
                .references
                .iter()
                .any(|number| plan.numbers.get(number) == Some(&index));
            let note = &mut plan.notes[index];
            note.bookmark = match note.label {
                Some(label) => Some(anchor(label)),
                None if targeted => {
                    let mut name = format!("_Fn{:06}", note.id);
                    while reserved.contains(&name) {
                        name.push('x');
                    }
                    reserved.insert(name.clone());
                    Some(name)
                }
                None => None,
            };
        }
        Self {
            beside_title,
            body: BodyState::default(),
            span: None,
            paragraph_prefix: String::new(),
            prefix_indent: None,
            prefix_before: None,
            in_hyperlink: false,
            plan,
            claimed: BTreeSet::new(),
        }
    }
}

impl<'a> ContentPlan<'a> {
    /// Plans the blocks in the order the body writes them: the blocks
    /// beside the title, the abstract, then the rest of the body.
    fn collect(
        doc: &'a Document, beside_title: &[usize], ids: &mut Ids,
        targets: Option<BTreeSet<String>>,
    ) -> Self {
        let mut plan = Self { targets, ..Default::default() };
        for &index in beside_title {
            plan.blocks(&doc.blocks[index..=index], doc, None, None, ids);
        }
        if let Some(blocks) = &doc.meta.abstract_ {
            plan.blocks(blocks, doc, None, None, ids);
        }
        for (index, block) in doc.blocks.iter().enumerate() {
            if !beside_title.contains(&index) {
                plan.blocks(std::slice::from_ref(block), doc, None, None, ids);
            }
        }
        plan
    }

    fn label(&mut self, label: Option<&'a str>) {
        if let Some(label) = label {
            self.bookmarks
                .entry(anchor(label))
                .or_insert(label.as_ptr() as usize);
        }
    }

    fn blocks(
        &mut self, blocks: &'a [Block], doc: &'a Document,
        inherited: Option<&SourceSpan>, parent: Option<usize>, ids: &mut Ids,
    ) {
        for block in blocks {
            let span = block.span().or(inherited);
            match block {
                Block::Heading { inlines, attrs, .. } => {
                    self.label(attrs.id.as_deref());
                    self.inlines(inlines, doc, span, parent, ids);
                }
                Block::Paragraph { inlines, .. } => {
                    self.inlines(inlines, doc, span, parent, ids);
                }
                Block::BlockQuote { blocks, .. } => {
                    self.blocks(blocks, doc, span, parent, ids);
                }
                Block::Div { blocks, attrs, .. } => {
                    self.label(attrs.id.as_deref());
                    self.blocks(blocks, doc, span, parent, ids);
                }
                Block::List { items, .. } => {
                    for item in items {
                        self.blocks(&item.blocks, doc, span, parent, ids);
                    }
                }
                Block::DefinitionList { items, .. } => {
                    for item in items {
                        self.inlines(&item.term, doc, span, parent, ids);
                        for blocks in &item.definitions {
                            self.blocks(blocks, doc, span, parent, ids);
                        }
                    }
                }
                Block::Callout { title, blocks, attrs, .. } => {
                    self.label(attrs.id.as_deref());
                    if let Some(title) = title {
                        self.inlines(title, doc, span, parent, ids);
                    }
                    self.blocks(blocks, doc, span, parent, ids);
                }
                Block::Cell(cell) => {
                    self.label(cell.attrs.id.as_deref());
                    if cell.show_output {
                        for output in &cell.outputs {
                            self.blocks(
                                output.pick("docx"),
                                doc,
                                span,
                                parent,
                                ids,
                            );
                        }
                    }
                }
                Block::Figure { kind, caption, body, attrs, .. } => {
                    self.label(attrs.id.as_deref());
                    let caption_first =
                        matches!(kind, FigureKind::Table | FigureKind::Listing);
                    if !caption_first {
                        self.blocks(body, doc, span, parent, ids);
                    }
                    if let Some(caption) = caption {
                        self.inlines(caption, doc, span, parent, ids);
                    }
                    if caption_first {
                        self.blocks(body, doc, span, parent, ids);
                    }
                }
                Block::Table { attrs, .. } => {
                    self.label(attrs.id.as_deref());
                    for cell in super::tables::rendered_cells(block) {
                        self.inlines(&cell.inlines, doc, span, parent, ids);
                    }
                }
                Block::CodeBlock { attrs, .. } => {
                    self.label(attrs.id.as_deref());
                }
                Block::Bibliography { .. } => {
                    if let Some(bibliography) = &doc.resolved.bibliography {
                        self.label(Some(BIBLIOGRAPHY_ANCHOR));
                        for entry in &bibliography.entries {
                            self.entries.insert(&entry.key);
                            if let Some(prefix) = &entry.prefix {
                                self.inlines(prefix, doc, span, parent, ids);
                            }
                            self.inlines(
                                &entry.inlines, doc, span, parent, ids,
                            );
                        }
                    }
                }
                Block::Math { attrs, .. } => self.label(attrs.id.as_deref()),
                _ => {}
            }
        }
    }

    fn inlines(
        &mut self, inlines: &'a [Inline], doc: &'a Document,
        span: Option<&SourceSpan>, parent: Option<usize>, ids: &mut Ids,
    ) {
        for inline in inlines {
            match inline {
                Inline::Footnote { blocks, label, number } => {
                    let index = self.notes.len();
                    let kind = span
                        .and_then(|span| span.file.as_deref())
                        .filter(|path| *path != doc.source.path)
                        .map_or(Some(doc.source.kind), |path| {
                            crate::ir::detect_kind(path).ok()
                        });
                    let label = label
                        .as_deref()
                        .filter(|_| kind == Some(SourceKind::Typst));
                    self.label(label);
                    self.inline_notes
                        .insert(inline as *const Inline as usize, index);
                    if let Some(number) = number {
                        self.numbers.entry(*number).or_insert(index);
                    }
                    self.notes.push(Note {
                        id: ids.footnote,
                        blocks,
                        span: span.cloned(),
                        parent,
                        label,
                        bookmark: None,
                    });
                    ids.footnote += 1;
                    self.blocks(blocks, doc, span, Some(index), ids);
                }
                Inline::FootnoteRef { number: Some(number), .. } => {
                    self.references.insert(*number);
                }
                Inline::Emph { inlines }
                | Inline::Strong { inlines }
                | Inline::Strikeout { inlines }
                | Inline::Subscript { inlines }
                | Inline::Superscript { inlines }
                | Inline::Underline { inlines }
                | Inline::SmallCaps { inlines } => {
                    self.inlines(inlines, doc, span, parent, ids);
                }
                Inline::Span { inlines, attrs }
                | Inline::Link { inlines, attrs, .. } => {
                    self.label(attrs.id.as_deref());
                    self.inlines(inlines, doc, span, parent, ids);
                }
                Inline::Code { attrs, .. } | Inline::Image { attrs, .. } => {
                    self.label(attrs.id.as_deref());
                }
                Inline::Cite { resolved: Some(citation), .. } => {
                    self.inlines(&citation.inlines, doc, span, parent, ids);
                }
                Inline::Ref {
                    supplement,
                    form,
                    resolved: Some(reference),
                    ..
                } => {
                    let page = *form == RefForm::Page;
                    let known = self.targets.as_ref().map(|targets| {
                        targets.contains(&anchor(&reference.anchor))
                    });
                    if !page || known != Some(true) {
                        self.inlines(&reference.text, doc, span, parent, ids);
                    }
                    if page
                        && known != Some(false)
                        && let Some(inlines) = supplement
                    {
                        self.inlines(inlines, doc, span, parent, ids);
                    }
                }
                _ => {}
            }
        }
    }
}

impl Emitter<'_> {
    pub(crate) fn has_bookmark(&self, label: &str) -> bool {
        self.content.plan.bookmarks.contains_key(&anchor(label))
    }

    pub(crate) fn start_bookmark(&mut self, label: &str) -> Option<u32> {
        let name = anchor(label);
        if self.content.plan.bookmarks.get(&name).copied()
            != Some(label.as_ptr() as usize)
        {
            return None;
        }
        self.bookmark_named(&name)
    }

    /// The bookmark of the bibliography entry `key`, while the document
    /// writes that entry (D34).
    pub(crate) fn entry_bookmark(&self, key: &str) -> Option<String> {
        self.content.plan.entries.contains(key).then(|| entry_anchor(key))
    }

    /// Starts the bookmark a citation of entry `key` links to.
    pub(crate) fn start_entry_bookmark(&mut self, key: &str) -> Option<u32> {
        let name = self.entry_bookmark(key)?;
        self.bookmark_named(&name)
    }

    fn bookmark_named(&mut self, name: &str) -> Option<u32> {
        if !self.content.claimed.insert(name.to_owned()) {
            return None;
        }
        let id = self.ids.bookmark;
        self.ids.bookmark += 1;
        self.buffer().push_str(&format!(
            "<w:bookmarkStart w:id=\"{id}\" w:name=\"{}\"/>",
            xml::escape(name),
        ));
        Some(id)
    }

    pub(crate) fn end_bookmark(&mut self, id: Option<u32>) {
        if let Some(id) = id {
            self.buffer().push_str(&format!("<w:bookmarkEnd w:id=\"{id}\"/>"));
        }
    }

    pub(crate) fn content_warning(
        &mut self, code: &'static str, message: impl Into<String>,
    ) {
        let diagnostic = self.diagnostics.warn(code, message);
        diagnostic.span = self.content.span.clone();
        diagnostic.path = Some(
            self.content
                .span
                .as_ref()
                .and_then(|span| span.file.clone())
                .unwrap_or_else(|| self.doc.source.path.clone()),
        );
    }

    fn note_run(&mut self, contents: &str) -> String {
        let style =
            self.styles.ensure("Footnote Reference", StyleKind::Character);
        let props = xml::RunProps {
            style: Some(style),
            position: self.mark_raise(),
            ..Default::default()
        };
        let props = self.sized(&props).unwrap_or(props);
        format!("<w:r>{}{contents}</w:r>", props.to_xml())
    }

    /// The raise (half-points) of a mark in a paragraph whose style gives
    /// it another size than the body's, a caption's or a note's, where it
    /// differs from the body's raise that Footnote Reference holds (D36).
    fn mark_raise(&self) -> Option<i32> {
        let body = self.design.text.size.unwrap_or_else(defaults::text_size);
        let size = self.paragraph_size()?;
        let raise = note_raise(self.design, Pt(f64::from(size) / 2.0));
        (raise != note_raise(self.design, body)).then_some(raise)
    }

    /// The size (half-points) the style of the open paragraph gives its
    /// text, which a note's mark (D36) and a script (D54) are measured
    /// against.
    pub(crate) fn paragraph_size(&self) -> Option<u32> {
        // A table's cells are Compact paragraphs that `table` writes itself,
        // so the paragraph last started is not theirs.
        let style = if self.containers.last() == Some(&Container::TableCell) {
            self.styles.id_for("Compact", StyleKind::Paragraph)?
        } else {
            self.content.body.paragraph_style()?
        };
        self.styles.size_of(style)
    }

    pub(crate) fn footnote_inline(&mut self, inline: &Inline) {
        let Some(&index) = self
            .content
            .plan
            .inline_notes
            .get(&(inline as *const Inline as usize))
        else {
            return;
        };
        let note = self.content.plan.notes[index].clone();
        if self.part == Part::Footnotes {
            let run = self.note_run(&format!(
                "<w:t xml:space=\"preserve\">{}</w:t>",
                note.id
            ));
            self.buffer().push_str(&run);
            return;
        }
        self.note_reference_run(index);
        // Preorder is the logical numbering order. All descendants immediately
        // follow the parent reference, since Word cannot nest footnotes.
        for child in index + 1..self.content.plan.notes.len() {
            let mut parent = self.content.plan.notes[child].parent;
            while let Some(ancestor) = parent {
                if ancestor == index {
                    self.note_reference_run(child);
                    break;
                }
                parent = self.content.plan.notes[ancestor].parent;
            }
        }
    }

    fn note_reference_run(&mut self, index: usize) {
        self.mark_note_reference(index);
        let note = self.content.plan.notes[index].clone();
        let bookmark = match (note.label, note.bookmark.as_deref()) {
            (Some(label), _) => self.start_bookmark(label),
            (None, Some(name)) => self.bookmark_named(name),
            _ => None,
        };
        let run = self
            .note_run(&format!("<w:footnoteReference w:id=\"{}\"/>", note.id));
        self.buffer().push_str(&run);
        self.end_bookmark(bookmark);
    }

    pub(crate) fn footnote_reference(&mut self, number: Option<u32>) {
        let note = number
            .and_then(|number| self.content.plan.numbers.get(&number))
            .map(|&index| self.content.plan.notes[index].clone());
        let Some(note) = note else {
            let run = self.note_run("<w:t xml:space=\"preserve\">?</w:t>");
            self.buffer().push_str(&run);
            return;
        };
        let run = self.note_run(&format!(
            "<w:t xml:space=\"preserve\">{}</w:t>",
            note.id
        ));
        if let Some(bookmark) = note.bookmark {
            self.buffer().push_str(&xml::field(
                &format!("NOTEREF {bookmark} \\f \\h"),
                &run,
            ));
        } else {
            self.buffer().push_str(&run);
        }
    }

    pub(crate) fn finish_footnotes(&mut self) {
        let notes = self.content.plan.notes.clone();
        if notes.is_empty() {
            return;
        }
        let part = std::mem::replace(&mut self.part, Part::Footnotes);
        let containers =
            std::mem::replace(&mut self.containers, vec![Container::Footnote]);
        let body = std::mem::take(&mut self.content.body);
        let span = self.content.span.take();
        // The note's number in Footnote Reference, raised above the note's
        // text by `[design.footnotes] raise` at the note's size (D36), and
        // a run with the PDF's 0.05 em gap after it (C49): Word applies no
        // character spacing to a footnoteRef run (T115's Word reading).
        let size = note_size(self.design);
        let number = xml::RunProps {
            style: Some(
                self.styles.ensure("Footnote Reference", StyleKind::Character),
            ),
            position: Some(note_raise(self.design, size)),
            ..Default::default()
        };
        let marker = format!(
            "<w:r>{}<w:footnoteRef/></w:r>{}",
            number.to_xml(),
            number_gap(self.design, size)
        );
        let indent = style_or_builtin(self.design, "footnotetext")
            .and_then(|style| style.indent)
            .and_then(|indent| indent.first_line)
            .map(|first| format!("<w:ind w:firstLine=\"{}\"/>", twips(first)));
        let mut tabled = false;
        for (index, note) in notes.into_iter().enumerate() {
            let section = self.enter_note(index);
            self.content.body = BodyState::default();
            self.content.span = note.span;
            self.notes.push_str(&format!("<w:footnote w:id=\"{}\">", note.id));
            self.content.paragraph_prefix = marker.clone();
            self.content.prefix_indent.clone_from(&indent);
            // The table's separator paragraph holds its line of the gap.
            self.content.prefix_before = tabled.then(|| {
                let style =
                    self.styles.ensure("Footnote Text", StyleKind::Paragraph);
                let (before, _) = self.styles.spacing_of(&style);
                before.saturating_sub(SEPARATOR_LINE)
            });
            if !matches!(
                note.blocks.first(),
                Some(Block::Paragraph { inlines, .. }) if !inlines.is_empty()
            ) {
                let style =
                    self.styles.ensure("Footnote Text", StyleKind::Paragraph);
                self.start_paragraph(xml::ParaProps {
                    style: Some(style),
                    ..Default::default()
                });
                self.end_paragraph();
            }
            self.blocks(note.blocks);
            tabled = super::body::last_element_is_table(&self.notes);
            self.finish_block_sequence();
            self.notes.push_str("</w:footnote>");
            self.leave_note(section);
        }
        self.part = part;
        self.containers = containers;
        self.content.body = body;
        self.content.span = span;
    }
}

/// The space the PDF sets between a note's number and its text, in em of
/// the note's size: 0.05 em (C49).
const NUMBER_SPACE: f64 = 0.05;

/// The run that holds the gap after a note's number at the note's size
/// `size`: a hair space (U+200A) whose character spacing tops its own
/// advance up to [`NUMBER_SPACE`] (C49). T115's follow-up Word reading
/// found a space of 5 twips in Libertinus Serif 0.44 pt wide at 10 pt
/// against the PDF's 0.50, where Word gives a zero-width space none. A
/// family the bundled metrics lack a hair space for takes the whole gap
/// as spacing, so its gap is the wider by the hair space's own advance
/// (Aptos and Georgia among the bundled ones, which have no U+200A, so
/// Word takes it from another font; not read).
fn number_gap(design: &Design, size: Pt) -> String {
    const HAIR_SPACE: char = '\u{200A}';
    let family = match style_or_builtin(design, "footnotetext")
        .and_then(|style| style.font.as_ref())
    {
        Some(FontRef::Family(family)) => Some(family.as_str()),
        Some(role) => design.font_for(role).map(|font| font.family.as_str()),
        None => design.fonts.body.as_ref().map(|font| font.family.as_str()),
    };
    let hair = family
        .and_then(metrics::lookup)
        .and_then(|row| Some(f64::from(row.hair_space?) / f64::from(row.upm)))
        .unwrap_or(0.0);
    let spacing = ((NUMBER_SPACE - hair) * size.0 * 20.0).round() as i32;
    format!(
        "<w:r><w:rPr><w:spacing w:val=\"{spacing}\"/></w:rPr><w:t xml:space=\"preserve\">{HAIR_SPACE}</w:t></w:r>"
    )
}

/// The bookmark name of the bibliography entry `key` (D34): a reserved
/// label's anchor, so that no label of the document's own can take it.
pub(crate) fn entry_anchor(key: &str) -> String {
    anchor(&format!("ref-{key}"))
}

/// The paragraph of the separator and continuation separator notes (C49):
/// the rule as its bottom border, `[design.footnotes] separator`'s length
/// of the text width `width` (twips) from the left, its stroke ending
/// `clearance` below the paragraph's top, on Word's least exact line with a
/// one-point mark. It has no space after: Word adds a paragraph's space
/// after to the next one's space before, so the first note's gap alone
/// sets it `gap` above that note's line box (T115's follow-up Word
/// reading).
pub(crate) fn separator(design: &Design, width: u32) -> String {
    let builtin = &defaults::builtin().footnotes;
    let notes = &design.footnotes;
    let rule = notes.separator.unwrap_or_default();
    let fallback = builtin.separator.unwrap_or_default();
    let length = rule.length.or(fallback.length).unwrap_or(0.0);
    let stroke = rule.width.or(fallback.width).unwrap_or(Pt(0.0));
    let clearance = notes.clearance.or(builtin.clearance).map_or(0, twips);
    let border = if eighths(stroke) > 0 {
        let color = rule
            .color
            .or(fallback.color)
            .map_or_else(|| palette(design, "border"), hex);
        format!(
            "<w:pBdr><w:bottom w:val=\"single\" w:sz=\"{}\" w:space=\"0\" w:color=\"{color}\"/></w:pBdr>",
            eighths(stroke).clamp(2, 96),
        )
    } else {
        String::new()
    };
    let rule_width = (f64::from(width) * length.clamp(0.0, 1.0)).round() as u32;
    let before = clearance.saturating_sub(SEPARATOR_LINE + twips(stroke));
    format!(
        "<w:p><w:pPr>{border}<w:spacing w:before=\"{before}\" w:after=\"0\" w:line=\"{SEPARATOR_LINE}\" w:lineRule=\"exact\"/><w:ind w:right=\"{}\"/><w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr></w:pPr></w:p>",
        width.saturating_sub(rule_width),
    )
}
