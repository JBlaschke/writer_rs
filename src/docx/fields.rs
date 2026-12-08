//! Figures, caption bookmarks and Word SEQ fields (docx-output.md §4.10–§4.11).

use std::collections::BTreeMap;

use crate::config::{FigureNumbering, HeadingNumbering};
use crate::ir::{Attrs, Block, FigureKind, Inlines, LabelKind};
use crate::resolve::{caption_separator, supplement};

use super::{Container, Emitter, StyleKind, xml};

/// Word's sequence counters follow emission order, including nested figures.
#[derive(Default)]
pub(crate) struct FieldState {
    sequences: BTreeMap<&'static str, u32>,
    pub(crate) toc_seen: bool,
}

impl Emitter<'_> {
    /// Word resets section-scoped SEQ counters at actual Heading 1 paragraphs.
    pub(crate) fn heading_one(&mut self) {
        if self.section_sequences() {
            self.fields.sequences.clear();
        }
    }

    /// Writes the figure body and caption in their kind-specific order.
    pub(crate) fn figure(&mut self, block: &Block) {
        let Block::Figure { kind, caption, body, attrs, number, .. } = block
        else {
            return;
        };
        let captioned = caption.is_some() || number.is_some();
        let bookmark = if captioned {
            None
        } else {
            attrs.id.as_deref().and_then(|id| self.start_bookmark(id))
        };
        if matches!(kind, FigureKind::Table | FigureKind::Listing) {
            self.caption(*kind, caption, attrs, number.as_deref());
        }
        match kind {
            FigureKind::Image => {
                let name = if captioned {
                    "Captioned Figure"
                } else {
                    "Figure"
                };
                let style = self.styles.ensure(name, StyleKind::Paragraph);
                self.containers.push(Container::Style(style));
                self.blocks(body);
                self.containers.pop();
            }
            FigureKind::Table => {
                // C38: under its caption a table keeps the caption's space;
                // an uncaptioned figure's first table takes Figure's space
                // above, any other table its own.
                let own = super::tables::TableLook::of(self.design).before;
                let mut before = if captioned {
                    None
                } else {
                    Some(self.figure_before().unwrap_or(own))
                };
                for child in body {
                    if let Block::Table { attrs, .. } = child {
                        let previous_span = self.content.span.clone();
                        if let Some(span) = child.span() {
                            self.content.span = Some(span.clone());
                        }
                        let table_bookmark = attrs
                            .id
                            .as_deref()
                            .and_then(|id| self.start_bookmark(id));
                        self.separate_table(before);
                        before = Some(own);
                        self.table(child, Some(block));
                        self.end_bookmark(table_bookmark);
                        self.content.span = previous_span;
                    } else {
                        self.blocks(std::slice::from_ref(child));
                    }
                }
            }
            FigureKind::Listing => {
                self.content.body.listing_before = if captioned {
                    None
                } else {
                    self.figure_before()
                };
                self.content.body.listing_after = self.figure_after();
                self.blocks(body);
                self.content.body.listing_before = None;
                self.content.body.listing_after = None;
            }
            FigureKind::Other => {
                // A sub-figure group is a block of the design's `Figure`
                // spaces, as an image figure is (design.md §8.5).
                let start = self.buffer().len();
                self.content.body.figure_before = self.figure_before();
                self.blocks(body);
                self.content.body.figure_before = None;
                let after = self.figure_after();
                self.end_figure_group(start, captioned, after);
            }
        }
        if *kind == FigureKind::Table {
            self.content.body.table_after =
                self.figure_after().or(self.content.body.table_after);
        }
        if matches!(kind, FigureKind::Image | FigureKind::Other) {
            self.caption(*kind, caption, attrs, number.as_deref());
        }
        self.end_bookmark(bookmark);
    }

    fn caption(
        &mut self, kind: FigureKind, caption: &Option<Inlines>, attrs: &Attrs,
        number: Option<&str>,
    ) {
        if caption.is_none() && number.is_none() {
            return;
        }
        let (style, label_kind, sequence) = match kind {
            FigureKind::Image => ("Image Caption", LabelKind::Figure, "Figure"),
            FigureKind::Table => ("Table Caption", LabelKind::Table, "Table"),
            FigureKind::Listing => ("Caption", LabelKind::Listing, "Listing"),
            FigureKind::Other => ("Image Caption", LabelKind::Figure, "Figure"),
        };
        let style = self.styles.ensure(style, StyleKind::Paragraph);
        // The label's face, in the caption's family (C77).
        let label = match self.design.caption.label_weight {
            Some(weight) => super::design::face_run(
                self.styles.lines(),
                self.styles.family_of(&style),
                weight,
                self.styles.italic_of(&style),
            ),
            None => xml::RunProps::default(),
        }
        .to_xml();
        // D45: a listing's caption above stays with its code, as Table
        // Caption's definition keeps a table's.
        self.start_paragraph(xml::ParaProps {
            style: Some(style),
            keep_next: kind == FigureKind::Listing,
            ..Default::default()
        });
        let bookmark =
            attrs.id.as_deref().and_then(|id| self.start_bookmark(id));
        if let Some(number) = number {
            let supplement = attrs
                .id
                .as_ref()
                .and_then(|id| self.doc.resolved.labels.get(id))
                .map(|label| label.supplement.clone())
                .unwrap_or_else(|| supplement(label_kind, &self.lang));
            // The label is set at `[design.caption] label_weight`; the
            // separator's trailing spaces stay plain (design.md §8.5).
            self.label_run(&format!("{supplement}\u{a0}"), &label);
            self.styled_sequence_number(sequence, number, &label);
            self.end_bookmark(bookmark);
            if let Some(caption) = caption {
                let separator = caption_separator(&self.lang);
                let head = separator.trim_end_matches(' ');
                self.label_run(head, &label);
                self.text_run(&separator[head.len()..]);
                self.inlines(caption, &xml::RunProps::default());
            }
        } else {
            if let Some(caption) = caption {
                self.inlines(caption, &xml::RunProps::default());
            }
            self.end_bookmark(bookmark);
        }
        self.end_paragraph();
    }

    /// The design's `Figure` space before, in twips (design.md §8.5).
    fn figure_before(&self) -> Option<u32> {
        super::design::figure_style(self.design)
            .and_then(|style| style.space_before)
            .map(super::design::twips)
    }

    /// The design's `Figure` space after, in twips (design.md §8.5).
    fn figure_after(&self) -> Option<u32> {
        super::design::figure_style(self.design)
            .and_then(|style| style.space_after)
            .map(super::design::twips)
    }

    fn section_sequences(&self) -> bool {
        self.config.numbering.figures == FigureNumbering::Section
            && self.config.numbering.headings != HeadingNumbering::Off
    }

    /// A text run with the given serialized `w:rPr`, if the text is not empty.
    fn label_run(&mut self, text: &str, props: &str) {
        if text.is_empty() {
            return;
        }
        self.buffer().push_str(&format!(
            "<w:r>{props}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
            xml::escape(text),
        ));
    }

    /// Keeps the cached number and Word's next recomputed value in agreement.
    pub(crate) fn sequence_number(
        &mut self, identifier: &'static str, number: &str,
    ) {
        self.styled_sequence_number(identifier, number, "");
    }

    /// [`Self::sequence_number`] with the serialized `w:rPr` of every run.
    fn styled_sequence_number(
        &mut self, identifier: &'static str, number: &str, props: &str,
    ) {
        let section = self.section_sequences();
        let (chapter, counter) = if section {
            number
                .rsplit_once('.')
                .map_or((None, number), |(chapter, n)| (Some(chapter), n))
        } else {
            (None, number)
        };
        let Ok(value) = counter.parse::<u32>() else {
            // Resolved numbers are numeric; retain malformed hand-written IR.
            self.label_run(number, props);
            return;
        };
        if let Some(chapter) = chapter {
            self.label_run(chapter, props);
            self.label_run(".", props);
        }
        let next = self
            .fields
            .sequences
            .get(identifier)
            .copied()
            .unwrap_or(0)
            .checked_add(1);
        let mut instruction = format!("SEQ {identifier} \\* ARABIC");
        if section {
            instruction.push_str(" \\s 1");
        }
        if next != Some(value) {
            instruction.push_str(&format!(" \\r {value}"));
        }
        self.fields.sequences.insert(identifier, value);
        let cached = format!(
            "<w:r>{props}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
            xml::escape(counter),
        );
        let field = xml::formatted_field(&instruction, props, &cached);
        self.buffer().push_str(&field);
    }
}
