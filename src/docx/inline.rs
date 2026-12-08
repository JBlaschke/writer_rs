//! Inline content to Word runs (docx-output.md §4.2).
//! Owner: T40.

use crate::cite::render::{holds_link, item_key};
use crate::design::defaults;
use crate::ir::{Attrs, Inline, RefForm};
use crate::resolve::{Term, anchor, term};

use super::design::{half_points, palette, script, underlined};
use super::lines::FaceQuery;
use super::{Emitter, StyleKind, xml};

/// The classes of unresolved references, citations and footnote references:
/// the resolver's placeholder `unresolved-reference` (`src/resolve/mod.rs`)
/// and a span's own `.unresolved`, which the design's HTML rule styles alike.
const UNRESOLVED: [&str; 2] = ["unresolved", "unresolved-reference"];

/// Text and tabs waiting for the next boundary between Word runs.
#[derive(Default)]
struct PendingRun {
    properties: String,
    text: String,
}

impl PendingRun {
    fn text(
        &mut self, emitter: &mut Emitter<'_>, text: &str, props: &xml::RunProps,
    ) {
        if text.is_empty() {
            return;
        }
        // C69: a run in an aligned or sized div takes the div's size.
        let properties =
            emitter.sized(props).as_ref().unwrap_or(props).to_xml();
        if properties != self.properties {
            self.flush(emitter);
            self.properties = properties;
        }
        self.text.push_str(text);
    }

    fn flush(&mut self, emitter: &mut Emitter<'_>) {
        if self.text.is_empty() {
            return;
        }
        let contents = text_contents(&self.text);
        emitter
            .buffer()
            .push_str(&format!("<w:r>{}{contents}</w:r>", self.properties,));
        self.text.clear();
    }
}

impl Emitter<'_> {
    /// Writes inline content, coalescing neighbouring text with equal rPr.
    pub(crate) fn inlines(
        &mut self, inlines: &[Inline], props: &xml::RunProps,
    ) {
        let mut pending = PendingRun::default();
        self.inline_sequence(inlines, props, &mut pending);
        pending.flush(self);
    }

    fn inline_sequence(
        &mut self, inlines: &[Inline], props: &xml::RunProps,
        pending: &mut PendingRun,
    ) {
        for inline in inlines {
            self.inline(inline, props, pending);
        }
    }

    fn inline(
        &mut self, inline: &Inline, props: &xml::RunProps,
        pending: &mut PendingRun,
    ) {
        match inline {
            Inline::Text { text } => pending.text(self, text, props),
            Inline::SoftBreak => pending.text(self, " ", props),
            Inline::Emph { .. }
            | Inline::Strong { .. }
            | Inline::Strikeout { .. }
            | Inline::Subscript { .. }
            | Inline::Superscript { .. }
            | Inline::Underline { .. }
            | Inline::SmallCaps { .. } => {
                self.formatted_inline(inline, props, pending);
            }
            Inline::Code { text, attrs } => {
                if attrs.id.is_some() {
                    pending.flush(self);
                }
                let bookmark = self.inline_bookmark(attrs);
                let mut props = props.clone();
                // A run holds one character style: code in a link or a
                // resolved reference keeps the link's look (R13 D20).
                let hyperlink =
                    self.styles.id_for("Hyperlink", StyleKind::Character);
                if hyperlink.is_some() && props.style.as_deref() == hyperlink {
                    props.color = Some(palette(self.design, "link"));
                    props.underline |= underlined(self.design);
                }
                props.style = Some(
                    self.styles.ensure("Verbatim Char", StyleKind::Character),
                );
                pending.text(self, text, &props);
                if bookmark.is_some() {
                    pending.flush(self);
                    self.end_bookmark(bookmark);
                }
            }
            Inline::Span { inlines, attrs } => {
                self.span_inline(inlines, attrs, props, pending);
            }
            Inline::Link { inlines, url, title, attrs } => {
                self.link_inline(
                    inlines,
                    url,
                    title.as_deref(),
                    attrs,
                    props,
                    pending,
                );
            }
            Inline::Ref { .. } => self.reference_inline(inline, props, pending),
            Inline::Cite { .. } => self.citation_inline(inline, props, pending),
            Inline::Raw { format, .. } if format != "openxml" => {}
            _ => {
                pending.flush(self);
                self.separate_inline(inline, props);
            }
        }
    }

    fn formatted_inline(
        &mut self, inline: &Inline, props: &xml::RunProps,
        pending: &mut PendingRun,
    ) {
        let mut props = props.clone();
        let inlines = match inline {
            Inline::Emph { inlines } => {
                self.emph(&mut props);
                inlines
            }
            Inline::Strong { inlines } => {
                self.strong(&mut props);
                inlines
            }
            Inline::Strikeout { inlines } => {
                props.strike = true;
                inlines
            }
            Inline::Subscript { inlines } => {
                self.script(&mut props, false);
                inlines
            }
            Inline::Superscript { inlines } => {
                self.script(&mut props, true);
                inlines
            }
            Inline::Underline { inlines } => {
                props.underline = true;
                inlines
            }
            Inline::SmallCaps { inlines } => {
                props.small_caps = true;
                inlines
            }
            _ => return,
        };
        self.inline_sequence(inlines, &props, pending);
    }

    /// A superscript's or a subscript's run properties (D54): a size and a
    /// baseline shift (`w:position`) of the text around it, in place of
    /// Word's `w:vertAlign`, which would set the font's own script size
    /// and offset.
    fn script(&self, props: &mut xml::RunProps, superscript: bool) {
        let around = self.text_size(props);
        let (size, position) = script(self.design, around, superscript);
        props.size = Some(size);
        props.position = Some(props.position.unwrap_or(0) + position);
    }

    /// The size (half-points) of text in `props` in the open paragraph:
    /// their own, their character style's, the container's (C69), else
    /// the paragraph's ([`Self::paragraph_size`]) or the body's.
    fn text_size(&self, props: &xml::RunProps) -> u32 {
        let styled = props
            .style
            .as_deref()
            .filter(|style| self.styles.sets_size(style))
            .and_then(|style| self.styles.size_of(style));
        props
            .size
            .or(styled)
            .or(self.content.body.run_size)
            .or_else(|| self.paragraph_size())
            .unwrap_or_else(|| {
                let body = self.design.text.size;
                half_points(body.unwrap_or_else(defaults::text_size))
            })
    }

    /// What the text of a run in `props` was looked up by (C77): its run's
    /// face, its character style's or its paragraph's; `None` where no
    /// face was looked up.
    fn base_face(&self, props: &xml::RunProps) -> Option<FaceQuery> {
        let style = props.style.as_deref();
        props
            .face
            .clone()
            .or_else(|| style.and_then(|style| self.styles.face_query(style)))
            .or_else(|| self.content.body.paragraph_face.clone())
    }

    /// Strong's run properties (C78): inside text set in a looked-up face,
    /// the face Typst selects 300 heavier, by the name and the bits Word
    /// reaches it by (`set_face`); else bold.
    fn strong(&self, props: &mut xml::RunProps) {
        let query = self.base_face(props).map(|base| FaceQuery {
            italic: base.italic || props.italic,
            ..base.stronger()
        });
        let found = query.and_then(|query| {
            let face = self.styles.lines().query(&query)?;
            Some((query, face))
        });
        let Some((query, face)) = found else {
            props.bold = true;
            return;
        };
        super::design::set_face(props, query, &face);
    }

    /// Emph's run properties: inside text set in a looked-up face (C77)
    /// whose italic `w:i` cannot reach, the face Typst selects at the same
    /// weight in italic, by its name and bits (`set_face`), as HTML's `em`
    /// sets it (Libertinus Serif Semibold's italic is a legacy family of
    /// its own); else italic, as Word's direct `w:i` sets it.
    fn emph(&self, props: &mut xml::RunProps) {
        let lines = self.styles.lines();
        let looked = self.base_face(props).and_then(|base| {
            let query = FaceQuery { italic: true, ..base.clone() };
            let face = lines.query(&query)?;
            let around = lines.query(&base);
            // `w:i` on the face around already reaches this italic face.
            let reached = face.italic
                && around.is_some_and(|around| around.name == face.name);
            (!reached).then_some((query, face))
        });
        match looked {
            Some((query, face)) => super::design::set_face(props, query, &face),
            None => {
                props.italic = true;
                props.italic_off = false;
            }
        }
    }

    fn inline_bookmark(&mut self, attrs: &Attrs) -> Option<u32> {
        attrs.id.as_deref().and_then(|label| self.start_bookmark(label))
    }

    fn span_inline(
        &mut self, inlines: &[Inline], attrs: &Attrs, props: &xml::RunProps,
        pending: &mut PendingRun,
    ) {
        if let Some(name) = self.cited_entry(attrs, inlines) {
            // A cited item links to its entry in the text's own look (D34),
            // and stays whole as every link does (D65, C102).
            pending.flush(self);
            self.buffer().push_str(&format!(
                "<w:hyperlink w:anchor=\"{}\" w:history=\"1\">",
                xml::escape(&name),
            ));
            let props = xml::RunProps { no_proof: true, ..props.clone() };
            self.hyperlinked(|emitter| {
                emitter.inline_sequence(inlines, &props, pending);
                pending.flush(emitter);
            });
            self.buffer().push_str("</w:hyperlink>");
            return;
        }
        if attrs.id.is_some() {
            pending.flush(self);
        }
        let bookmark = self.inline_bookmark(attrs);
        let mut props = props.clone();
        // A notebook panel's subcaption, in its character style (D70); a
        // `custom-style` still wins.
        if attrs.classes.iter().any(|class| class == "subcaption") {
            props.style =
                Some(self.styles.ensure("Subcaption", StyleKind::Character));
        }
        if let Some(style) = attrs.pairs.get("custom-style") {
            props.style =
                Some(self.styles.custom(style, StyleKind::Character, None));
        }
        if attrs
            .classes
            .iter()
            .any(|class| UNRESOLVED.contains(&class.as_str()))
        {
            props = self.unresolved(&props);
        }
        // A highlight is run shading in `colors.highlight` (D55).
        if attrs.classes.iter().any(|class| class == "highlight") {
            let fill = palette(self.design, "highlight");
            props.shading = Some(super::code::shading(&fill));
        }
        self.inline_sequence(inlines, &props, pending);
        if bookmark.is_some() {
            pending.flush(self);
            self.end_bookmark(bookmark);
        }
    }

    fn link_inline(
        &mut self, inlines: &[Inline], url: &str, title: Option<&str>,
        attrs: &Attrs, props: &xml::RunProps, pending: &mut PendingRun,
    ) {
        let attribute = if let Some(label) = url.strip_prefix('#') {
            if self.has_bookmark(label) {
                Some(format!("w:anchor=\"{}\"", anchor(label)))
            } else {
                if label == "refs"
                    || self.doc.resolved.labels.contains_key(label)
                {
                    self.unknown_anchor(label);
                }
                None
            }
        } else {
            let rel = self.package.hyperlink_rel(self.part, url);
            Some(format!("r:id=\"{}\"", xml::escape(&rel)))
        };
        if attrs.id.is_some() || attribute.is_some() {
            pending.flush(self);
        }
        let bookmark = self.inline_bookmark(attrs);
        if let Some(attribute) = attribute {
            let tooltip = if url.starts_with('#') {
                String::new()
            } else {
                title.map_or_else(String::new, |title| {
                    format!(" w:tooltip=\"{}\"", xml::escape(title))
                })
            };
            self.buffer().push_str(&format!(
                "<w:hyperlink {attribute}{tooltip} w:history=\"1\">",
            ));
            // The title block's email keeps its contact line's look (D20),
            // and stays whole as the Hyperlink style keeps a link (D65,
            // C102).
            let plain =
                attrs.classes.iter().any(|class| class == "author-email");
            let mut props = props.clone();
            if plain {
                props.no_proof = true;
            } else {
                props.style =
                    Some(self.styles.ensure("Hyperlink", StyleKind::Character));
            }
            self.hyperlinked(|emitter| {
                emitter.inline_sequence(inlines, &props, pending);
                pending.flush(emitter);
            });
            self.buffer().push_str("</w:hyperlink>");
        } else {
            self.inline_sequence(inlines, props, pending);
        }
        if bookmark.is_some() {
            pending.flush(self);
            self.end_bookmark(bookmark);
        }
    }

    fn reference_inline(
        &mut self, inline: &Inline, props: &xml::RunProps,
        pending: &mut PendingRun,
    ) {
        let Inline::Ref { target, supplement, form, resolved, .. } = inline
        else {
            return;
        };
        let Some(reference) = resolved else {
            let props = self.unresolved(props);
            pending.text(self, &format!("[?{target}]"), &props);
            return;
        };
        if !self.has_bookmark(&reference.anchor) {
            self.unknown_anchor(&reference.anchor);
            self.inline_sequence(&reference.text, props, pending);
            return;
        }
        pending.flush(self);
        let anchor = anchor(&reference.anchor);
        self.buffer().push_str(&format!(
            "<w:hyperlink w:anchor=\"{anchor}\" w:history=\"1\">",
        ));
        // A resolved reference looks like a link (R13 D20).
        let mut props = props.clone();
        props.style =
            Some(self.styles.ensure("Hyperlink", StyleKind::Character));
        self.hyperlinked(|emitter| {
            if *form == RefForm::Page {
                let supplement = supplement.as_deref();
                emitter.page_reference(supplement, &anchor, &props, pending);
            } else {
                emitter.inline_sequence(&reference.text, &props, pending);
            }
            pending.flush(emitter);
        });
        self.buffer().push_str("</w:hyperlink>");
    }

    fn page_reference(
        &mut self, supplement: Option<&[Inline]>, anchor: &str,
        props: &xml::RunProps, pending: &mut PendingRun,
    ) {
        match supplement {
            Some([]) => {}
            Some(inlines) => {
                self.inline_sequence(inlines, props, pending);
                pending.text(self, "\u{a0}", props);
            }
            None => {
                let page = term(&self.lang, Term::Page);
                pending.text(self, &page, props);
                pending.text(self, "\u{a0}", props);
            }
        }
        pending.flush(self);
        let result = format!(
            "<w:r>{}<w:t xml:space=\"preserve\">?</w:t></w:r>",
            self.sized(props).as_ref().unwrap_or(props).to_xml(),
        );
        self.buffer()
            .push_str(&xml::field(&format!("PAGEREF {anchor} \\h"), &result));
    }

    fn citation_inline(
        &mut self, inline: &Inline, props: &xml::RunProps,
        pending: &mut PendingRun,
    ) {
        let Inline::Cite { items, resolved, .. } = inline else {
            return;
        };
        if let Some(citation) = resolved {
            self.inline_sequence(&citation.inlines, props, pending);
        } else {
            let keys = items
                .iter()
                .map(|item| item.key.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            let props = self.unresolved(props);
            pending.text(self, &format!("[?{keys}]"), &props);
        }
    }

    /// Writes runs inside a `w:hyperlink` that `write` does not open.
    fn hyperlinked(&mut self, write: impl FnOnce(&mut Self)) {
        let outer = std::mem::replace(&mut self.content.in_hyperlink, true);
        write(self);
        self.content.in_hyperlink = outer;
    }

    /// The bookmark the span of a cited item links to (D34): its entry's,
    /// while the document writes the entry, and the span is neither inside
    /// a link nor holds one, since Word cannot nest them.
    fn cited_entry(&self, attrs: &Attrs, inlines: &[Inline]) -> Option<String> {
        let key = item_key(attrs)?;
        if self.content.in_hyperlink || holds_link(inlines) {
            return None;
        }
        self.entry_bookmark(key)
    }

    /// An unresolved reference or citation: `colors.error`, underlined
    /// like a link while `[design.links] underline` is on (R13 D21).
    fn unresolved(&self, props: &xml::RunProps) -> xml::RunProps {
        let mut props = props.clone();
        props.color = Some(palette(self.design, "error"));
        props.underline |= underlined(self.design);
        props
    }

    fn separate_inline(&mut self, inline: &Inline, props: &xml::RunProps) {
        match inline {
            Inline::LineBreak => self.buffer().push_str("<w:r><w:br/></w:r>"),
            Inline::Math { source, dialect } => {
                self.math_inline(source, *dialect)
            }
            Inline::Image { url, alt, title, attrs } => {
                let bookmark = self.inline_bookmark(attrs);
                // An image's em is the text's size around it (D70), as in
                // the PDF and HTML.
                let em = f64::from(self.text_size(props)) / 2.0
                    * xml::EMU_PER_POINT as f64;
                self.image_run(url, alt, title.as_deref(), attrs, em);
                self.end_bookmark(bookmark);
            }
            Inline::Footnote { .. } => self.footnote_inline(inline),
            Inline::FootnoteRef { number, .. } => {
                self.footnote_reference(*number)
            }
            Inline::Raw { format, text } if format == "openxml" => {
                self.raw_openxml(text, true);
            }
            _ => {}
        }
    }

    fn unknown_anchor(&mut self, label: &str) {
        self.content_warning(
            "docx-unknown-anchor",
            format!("DOCX bookmark for {label:?} is not emitted"),
        );
    }
}

fn text_contents(text: &str) -> String {
    text.split('\t')
        .map(|part| {
            format!(
                "<w:t xml:space=\"preserve\">{}</w:t>",
                xml::escape(&part.replace('\n', " ")),
            )
        })
        .collect::<Vec<_>>()
        .join("<w:tab/>")
}

#[cfg(test)]
mod tests {
    use super::text_contents;

    #[test]
    fn run_text_preserves_spaces_and_emits_tabs() {
        assert_eq!(
            text_contents(" a&<\tb\nc\t"),
            concat!(
                "<w:t xml:space=\"preserve\"> a&amp;&lt;</w:t><w:tab/>",
                "<w:t xml:space=\"preserve\">b c</w:t><w:tab/>",
                "<w:t xml:space=\"preserve\"></w:t>",
            ),
        );
    }
}
