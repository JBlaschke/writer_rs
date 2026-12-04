//! Page breaks that make no page (D66, D67, C98). One pass over the resolved
//! document, run by `pipeline::prepare` after resolve and before the
//! contents pass (C111), so that `check`, every build target, `serve`,
//! `eject` and `dump` report the same findings and every backend writes the
//! same breaks.

use std::path::PathBuf;

use crate::check::contents::{lists_nothing, prints_title};
use crate::design::{BorderSide, Design, Pt, Style, style_for};
use crate::error::Diagnostic;
use crate::ir::{
    Attrs, Block, CellOutput, Document, Inline, Inlines, SourceKind,
    SourceSpan, TYPST_BLOCK, TocEntry, block_children_mut,
    block_own_inlines_mut, inline_children_mut,
};

/// C108: a break with only raw blocks after it.
const RAW_ONLY: &str = "`:::pagebreak` has only raw content after it, which one format shows, and makes no page; remove it, or put that format's own page break inside the raw block";

/// C109: a `.typ` source's PDF is compiled from the source itself and
/// keeps a strong break (design.md exception 51).
const TYPST_TRAILING: &str = "`#pagebreak()` ends the document; HTML, Word and LaTeX drop it, and the PDF compiled from this source keeps an empty last page; remove it";

/// C109 with D68: a `.typ` source's PDF keeps a break, strong or weak,
/// before an outline that lists nothing, and the page it starts holds that
/// outline's title (design.md exception 54).
const TYPST_OUTLINE: &str = "`#pagebreak()` ends the document; HTML, Word and LaTeX drop it, and the PDF compiled from this source keeps a last page with only the contents title; remove it";

/// Removes each page break the PDF cannot make, inside a container (an
/// error, D67), and each one that ends the document (a warning, D66), and
/// reports it at its source line.
pub(crate) fn page_breaks(
    document: &mut Document, design: &Design,
) -> Vec<Diagnostic> {
    let mut pass = Pass {
        design,
        kind: document.source.kind,
        root: document.source.path.clone(),
        bibliography: document.resolved.bibliography.is_some(),
        toc: &document.resolved.toc,
        raw: false,
        outline: false,
        findings: Vec::new(),
    };
    if let Some(abstract_) = &mut document.meta.abstract_ {
        let container = Container::new("abstract", None);
        pass.contained(abstract_, Some(&container));
    }
    pass.contained(&mut document.blocks, None);
    let mut trailing = Vec::new();
    pass.trailing(&mut document.blocks, &mut trailing);
    pass.findings.extend(trailing.into_iter().rev());
    pass.findings
}

struct Pass<'a> {
    design: &'a Design,
    kind: SourceKind,
    root: PathBuf,
    /// Whether resolve made a bibliography, which a `Bibliography` block
    /// shows.
    bibliography: bool,
    /// The resolved contents entries: a contents that lists none shows
    /// nothing (D68).
    toc: &'a [TocEntry],
    /// Whether a raw block follows the breaks the trailing walk meets.
    raw: bool,
    /// Whether a contents that lists nothing follows the breaks the
    /// trailing walk meets, whose title a `.typ` source's own PDF still
    /// prints (exception 54).
    outline: bool,
    findings: Vec<Diagnostic>,
}

/// The outermost block around a break that the PDF lays out as a container.
struct Container {
    noun: &'static str,
    line: Option<usize>,
    /// A Markdown or notebook footnote's label, which names it.
    label: Option<String>,
    /// The div's style and the key that makes it a block.
    style: Option<(String, &'static str)>,
}

impl Container {
    fn new(noun: &'static str, line: Option<usize>) -> Self {
        Self { noun, line, label: None, style: None }
    }

    fn describe(&self) -> String {
        let mut text = match (self.noun, &self.label, self.line) {
            ("abstract", ..) => "the abstract".to_string(),
            ("footnote", Some(label), Some(line)) => {
                format!("the footnote [^{label}] at line {line}")
            }
            ("footnote", Some(label), None) => {
                format!("the footnote [^{label}]")
            }
            (noun, _, Some(line)) => format!("the {noun} at line {line}"),
            (noun, _, None) => format!("a {noun}"),
        };
        if let Some((name, key)) = &self.style {
            text.push_str(&format!(
                ", which style \"{name}\" makes a block with {key}"
            ));
        }
        text
    }
}

impl Pass<'_> {
    fn construct(&self) -> &'static str {
        match self.kind {
            SourceKind::Typst => "`#pagebreak()`",
            SourceKind::Markdown | SourceKind::Notebook => "`:::pagebreak`",
        }
    }

    fn report(
        &self, finding: Diagnostic, span: Option<SourceSpan>,
    ) -> Diagnostic {
        let path = span
            .as_ref()
            .and_then(|span| span.file.clone())
            .unwrap_or_else(|| self.root.clone());
        let finding = finding.with_path(path);
        match span {
            Some(span) => finding.with_span(span),
            None => finding,
        }
    }

    fn contained(
        &mut self, blocks: &mut Vec<Block>, outer: Option<&Container>,
    ) {
        let mut index = 0;
        while index < blocks.len() {
            if let Some(container) = outer
                && let Block::PageBreak { span, .. } = &blocks[index]
            {
                let message = format!(
                    "{} cannot break the page inside {}; move it out of the {}",
                    self.construct(),
                    container.describe(),
                    container.noun
                );
                // The abstract's lines count from its own text, not the
                // file's: the message names the abstract instead.
                let span =
                    span.clone().filter(|_| container.noun != "abstract");
                let finding = self.report(
                    Diagnostic::error("page-break-in-container", message),
                    span,
                );
                self.findings.push(finding);
                blocks.remove(index);
                continue;
            }
            let block = &mut blocks[index];
            let own = self.container(block);
            let inner = outer.or(own.as_ref());
            block_own_inlines_mut(block, &mut |inlines| {
                self.notes(inlines, outer)
            });
            block_children_mut(block, &mut |children| {
                self.contained(children, inner)
            });
            index += 1;
        }
    }

    /// Walks the notes referenced in `inlines`, whose block sits in
    /// `outer`. A Markdown note is defined apart from its reference, so a
    /// break in it is named after the note, at the first line of its
    /// definition, unless the abstract holds that definition; a `.typ` note
    /// is written in place, inside any outer container.
    fn notes(&mut self, inlines: &mut Inlines, outer: Option<&Container>) {
        for inline in inlines.iter_mut() {
            if let Inline::Footnote { blocks, label, .. } = inline {
                let typst = matches!(self.kind, SourceKind::Typst);
                let line = blocks.first().and_then(Block::span);
                let note = Container {
                    label: label.clone().filter(|_| !typst),
                    ..Container::new("footnote", line.map(|s| s.start_line))
                };
                let container = match outer {
                    Some(outer) if typst || outer.noun == "abstract" => outer,
                    _ => &note,
                };
                self.contained(blocks, Some(container));
            } else {
                inline_children_mut(inline, &mut |children| {
                    self.notes(children, outer)
                });
            }
        }
    }

    fn container(&self, block: &Block) -> Option<Container> {
        let line = block.span().map(|span| span.start_line);
        let noun = match block {
            Block::List { .. } => "list",
            Block::BlockQuote { .. } => "quote",
            Block::Callout { .. } => "callout",
            Block::Figure { .. } => "figure",
            Block::DefinitionList { .. } => "definition list",
            // A `.typ` source's `#block[..]`.
            Block::Div { attrs, .. }
                if attrs.pairs.contains_key(TYPST_BLOCK) =>
            {
                "block"
            }
            Block::Div { attrs, .. } => {
                let name = style_for(self.design, attrs)?;
                let key = block_key(&self.design.styles[name])?;
                return Some(Container {
                    style: Some((name.to_string(), key)),
                    ..Container::new("div", line)
                });
            }
            _ => return None,
        };
        Some(Container::new(noun, line))
    }

    /// Drops the breaks after the last block that shows, last first, and
    /// returns whether `blocks` holds such a block.
    fn trailing(
        &mut self, blocks: &mut Vec<Block>, findings: &mut Vec<Diagnostic>,
    ) -> bool {
        let mut index = blocks.len();
        while index > 0 {
            index -= 1;
            match &mut blocks[index] {
                Block::PageBreak { span, weak } => {
                    // Typst makes no page for a weak break either, unless
                    // an outline's title follows it.
                    let message = match self.kind {
                        SourceKind::Typst if self.outline => {
                            TYPST_OUTLINE.to_string()
                        }
                        SourceKind::Typst if !*weak => {
                            TYPST_TRAILING.to_string()
                        }
                        SourceKind::Markdown | SourceKind::Notebook
                            if self.raw =>
                        {
                            RAW_ONLY.to_string()
                        }
                        _ => format!(
                            "{} ends the document and makes no page; remove it",
                            self.construct()
                        ),
                    };
                    findings.push(self.report(
                        Diagnostic::warning("page-break-trailing", message),
                        span.clone(),
                    ));
                    blocks.remove(index);
                }
                Block::Div { attrs, blocks: inner, .. } => {
                    let draws = self.draws(attrs);
                    if self.trailing(inner, findings) || draws {
                        return true;
                    }
                }
                // A raw block belongs to one format (C108).
                Block::Raw { .. } => self.raw = true,
                // A contents that lists nothing is left out (D68).
                Block::Toc { depth, native_title, .. }
                    if lists_nothing(self.toc, *depth) =>
                {
                    self.outline |= prints_title(self.kind, *native_title);
                }
                // The outputs come after the input.
                Block::Cell(cell) => {
                    let output = cell.show_output
                        && self.outputs(&mut cell.outputs, findings);
                    if output || cell.show_input {
                        return true;
                    }
                }
                block => {
                    if shows(block, self.bibliography) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Walks a shown cell's outputs last first, as `trailing` walks blocks.
    /// Each format renders the candidate `CellOutput::picked` gives it, so a
    /// break that ends any picked candidate is dropped, and an output shows
    /// when one of those candidates still holds a block that shows. A
    /// fallback no format picks is never rendered and counts for nothing.
    fn outputs(
        &mut self, outputs: &mut [CellOutput], findings: &mut Vec<Diagnostic>,
    ) -> bool {
        for output in outputs.iter_mut().rev() {
            let mut picked: Vec<usize> = ["html", "typst", "docx", "latex"]
                .iter()
                .filter_map(|target| output.picked(target))
                .collect();
            picked.sort_unstable();
            picked.dedup();
            // One format's raw candidate does not reword another's break.
            let raw = self.raw;
            let mut after = raw;
            let mut shown = false;
            for index in picked {
                self.raw = raw;
                let blocks = &mut output.candidates[index].blocks;
                shown |= self.trailing(blocks, findings);
                after |= self.raw;
            }
            self.raw = after;
            if shown {
                return true;
            }
        }
        false
    }

    /// Whether an empty div with this style still draws in the PDF and HTML:
    /// a border across its top or bottom, or a fill that top or bottom
    /// padding makes high. A fill alone or a left or right border is 0 pt
    /// high and draws nothing (design.typ's `style-box`); Word writes nothing
    /// for an empty div at all.
    fn draws(&self, attrs: &Attrs) -> bool {
        let Some(name) = style_for(self.design, attrs) else {
            return false;
        };
        let style = &self.design.styles[name];
        let positive = |length: Option<Pt>| length.is_some_and(|l| l.0 > 0.0);
        let across = style.border.is_some_and(|border| {
            matches!(
                border.side,
                BorderSide::Top | BorderSide::Bottom | BorderSide::All
            ) && border.width.is_none_or(|width| width.0 > 0.0)
        });
        let high = style.padding.is_some_and(|padding| {
            positive(padding.top) || positive(padding.bottom)
        });
        across || style.fill.is_some() && high
    }
}

/// Whether a block other than a div, a raw block, a notebook cell, a break
/// or a contents that lists nothing (D68) puts something on the page in
/// every format. A bibliography without citations puts nothing.
fn shows(block: &Block, bibliography: bool) -> bool {
    match block {
        Block::Bibliography { .. } => bibliography,
        _ => true,
    }
}

/// The first key that makes a div with this style a block in the PDF, which
/// cannot break a page inside it: `writer-styled` (lib.typ) makes a block
/// when `style-rules` (design.typ) has a block argument. A test compiles a
/// break in a div for each key to keep the two in step.
fn block_key(style: &Style) -> Option<&'static str> {
    let indented =
        |side: Option<Pt>| side.is_some_and(|length| length.0 != 0.0);
    let padded = style.padding.is_some_and(|padding| {
        [padding.top, padding.right, padding.bottom, padding.left]
            .iter()
            .any(Option::is_some)
    });
    let indent = style
        .indent
        .as_ref()
        .is_some_and(|indent| indented(indent.left) || indented(indent.right));
    [
        ("space_before", style.space_before.is_some()),
        ("space_after", style.space_after.is_some()),
        ("keep_with_next", style.keep_with_next),
        ("keep_together", style.keep_together),
        ("border", style.border.is_some()),
        ("fill", style.fill.is_some()),
        ("padding", padded),
        ("indent", indent),
    ]
    .into_iter()
    .find(|(_, set)| *set)
    .map(|(key, _)| key)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::error::Level;
    use crate::pipeline::{self, BuildOptions, WorldSlot};
    use crate::typst::compile::compile_document;

    /// One style per key that may make a div a block, and some that do not.
    const CONFIG: &str = r##"[pdf]
system_fonts = false

[design.styles.sb]
space_before = "12pt"
[design.styles.sa]
space_after = "12pt"
[design.styles.kwn]
keep_with_next = true
[design.styles.kt]
keep_together = true
[design.styles.bd]
border = { side = "left", width = "1pt" }
[design.styles.fl]
fill = "#eeeeee"
[design.styles.bt]
border = { side = "top", width = "1pt" }
[design.styles.flp]
fill = "#eeeeee"
padding = { top = "6pt" }
[design.styles.pd]
padding = { left = "6pt" }
[design.styles.pd0]
padding = { left = "0pt" }
[design.styles.il]
indent = { left = "12pt" }
[design.styles.il0]
indent = { left = "0pt" }
[design.styles.ifl]
indent = { first_line = "12pt" }
[design.styles.al]
align = "right"
[design.styles.sz]
size = "14pt"
"##;

    const ENDS: &str =
        "`:::pagebreak` ends the document and makes no page; remove it";

    const REFS: &str =
        "@book{knuth84, author = {Knuth}, title = {Book}, year = {1984}}\n";

    /// A break inside a div of this class, with text around it.
    fn in_div(class: &str) -> String {
        format!(
            "Para one.\n\n:::: {class}\nDiv one.\n\n::: pagebreak\n:::\n\nMore.\n::::\n\nAfter.\n"
        )
    }

    /// Writes `writer.toml` and `files` into a new directory; the first
    /// file is the source.
    fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, BuildOptions) {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("writer.toml"), CONFIG).unwrap();
        for (name, text) in files {
            fs::write(directory.path().join(name), text).unwrap();
        }
        let opts = BuildOptions::new(directory.path().join(files[0].0));
        (directory, opts)
    }

    /// This pass's findings for a source, and the document it leaves.
    fn breaks(files: &[(&str, &str)]) -> (Vec<Diagnostic>, Document) {
        let (_directory, opts) = project(files);
        let prepared = pipeline::prepare(&opts).unwrap();
        let findings = prepared
            .diagnostics
            .into_vec()
            .into_iter()
            .filter(|finding| finding.code.starts_with("page-break-"))
            .collect();
        (findings, prepared.document)
    }

    fn markdown(body: &str) -> (Vec<Diagnostic>, Document) {
        breaks(&[("main.md", body)])
    }

    /// The breaks left anywhere in the document.
    fn left(document: &Document) -> usize {
        let mut count = 0;
        crate::ir::walk_blocks(document, &mut |block| {
            count += usize::from(matches!(block, Block::PageBreak { .. }));
        });
        count
    }

    /// The one error's message and its line.
    fn contained(body: &str) -> (String, Option<usize>) {
        let (findings, document) = markdown(body);
        assert_eq!(findings.len(), 1, "{body}: {findings:?}");
        let finding = &findings[0];
        assert_eq!(finding.code, "page-break-in-container");
        assert_eq!(finding.level, Level::Error);
        assert_eq!(left(&document), 0, "{body}: the break stays");
        let line = finding.span.as_ref().map(|span| span.start_line);
        (finding.message.clone(), line)
    }

    #[test]
    fn breaks_in_containers_are_errors_naming_the_outermost() {
        for (body, what, noun, line) in [
            (
                "Para.\n\n- Item.\n\n  ::: pagebreak\n  :::\n",
                "the list at line 3",
                "list",
                5,
            ),
            (
                "> Quoted.\n>\n> ::: pagebreak\n> :::\n",
                "the quote at line 1",
                "quote",
                3,
            ),
            (
                ":::: note\nCallout.\n\n::: pagebreak\n:::\n::::\n",
                "the callout at line 1",
                "callout",
                4,
            ),
            (
                "> [!WARNING] Title\n> Alert.\n>\n> ::: pagebreak\n> :::\n",
                "the callout at line 1",
                "callout",
                4,
            ),
            (
                ":::: figure caption=\"Cap\"\nFigure.\n\n::: pagebreak\n:::\n::::\n",
                "the figure at line 1",
                "figure",
                4,
            ),
            (
                "Term\n: Definition.\n\n  ::: pagebreak\n  :::\n",
                "the definition list at line 1",
                "definition list",
                4,
            ),
            (
                "Para.\n\nText.[^n]\n\n[^n]: Note.\n\n    ::: pagebreak\n    :::\n",
                "the footnote [^n] at line 5",
                "footnote",
                7,
            ),
            // A note is named at its definition, not its reference.
            (
                "Para.\n\nLine one\nline two\nline three.[^n]\n\n[^n]: Note.\n\n    ::: pagebreak\n    :::\n",
                "the footnote [^n] at line 7",
                "footnote",
                9,
            ),
            (
                "| a | b |\n|---|---|\n| x | 1 |\n| w[^n] | 7 |\n\n[^n]: Note.\n\n    ::: pagebreak\n    :::\n",
                "the footnote [^n] at line 6",
                "footnote",
                8,
            ),
            (
                "- Item.\n\n  > ::: pagebreak\n  > :::\n",
                "the list at line 1",
                "list",
                3,
            ),
            // A note's text is not inside the container of its reference.
            (
                "- Item.[^n]\n\n[^n]: Note.\n\n    ::: pagebreak\n    :::\n",
                "the footnote [^n] at line 3",
                "footnote",
                5,
            ),
            (
                "- Item.\n\n  > Quoted.[^n]\n\n[^n]: Note.\n\n    - In note.\n\n      ::: pagebreak\n      :::\n",
                "the footnote [^n] at line 5",
                "footnote",
                9,
            ),
        ] {
            let message = format!(
                "`:::pagebreak` cannot break the page inside {what}; move it out of the {noun}"
            );
            assert_eq!(contained(body), (message, Some(line)), "{body}");
        }
    }

    #[test]
    fn a_div_is_a_container_when_its_style_makes_a_block() {
        for (class, style, key) in [
            ("sb", "sb", "space_before"),
            ("sa", "sa", "space_after"),
            ("kwn", "kwn", "keep_with_next"),
            ("kt", "kt", "keep_together"),
            ("bd", "bd", "border"),
            ("fl", "fl", "fill"),
            ("pd", "pd", "padding"),
            ("pd0", "pd0", "padding"),
            ("il", "il", "indent"),
            ("box {custom-style=\"sb\"}", "sb", "space_before"),
        ] {
            let message = format!(
                "`:::pagebreak` cannot break the page inside the div at line 3, which style \"{style}\" makes a block with {key}; move it out of the div"
            );
            assert_eq!(
                contained(&in_div(class)),
                (message, Some(6)),
                "{class}"
            );
        }
        for class in [
            "box", "center", "left", "right", "small", "large", "columns",
            "no-print", "il0", "ifl", "al", "sz",
        ] {
            let (findings, document) = markdown(&in_div(class));
            assert!(findings.is_empty(), "{class}: {findings:?}");
            assert_eq!(left(&document), 1, "{class}");
        }
    }

    #[test]
    fn abstract_notes_and_parts_report_where_the_break_is() {
        let (message, line) = contained(
            "---\ntitle: Probe\nabstract: |\n  One.\n\n  ::: pagebreak\n  :::\n\n  Two.\n---\n\nBody.\n",
        );
        assert_eq!(
            message,
            "`:::pagebreak` cannot break the page inside the abstract; move it out of the abstract"
        );
        // The abstract's lines count from its own text.
        assert_eq!(line, None);
        // A note the abstract defines is in the abstract.
        let (message, line) = contained(
            "---\ntitle: Probe\nabstract: |\n  One.[^n]\n\n  [^n]: Note.\n\n      ::: pagebreak\n      :::\n---\n\nBody.\n",
        );
        assert_eq!(
            message,
            "`:::pagebreak` cannot break the page inside the abstract; move it out of the abstract"
        );
        assert_eq!(line, None);
        let (findings, _) = breaks(&[
            ("main.md", "Para.\n\n::: include part.md\n:::\n\nAfter.\n"),
            ("part.md", "- Item.\n\n  ::: pagebreak\n  :::\n\n  More.\n"),
        ]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        let path = findings[0].path.as_ref().unwrap();
        assert!(path.ends_with("part.md"), "{path:?}");
        assert_eq!(findings[0].span.as_ref().unwrap().start_line, 3);
    }

    /// The trailing warnings' messages and the breaks left.
    fn trailing(files: &[(&str, &str)]) -> (Vec<String>, usize) {
        let (findings, document) = breaks(files);
        for finding in &findings {
            assert_eq!(finding.code, "page-break-trailing");
            assert_eq!(finding.level, Level::Warning);
        }
        let messages = findings.into_iter().map(|finding| finding.message);
        (messages.collect(), left(&document))
    }

    #[test]
    fn a_break_with_nothing_after_it_is_dropped_with_a_warning() {
        let bibliography = "---\nbibliography: refs.bib\n---\n\n";
        let explicit = format!(
            "{bibliography}Para.\n\n::: pagebreak\n:::\n\n::: bibliography\n:::\n"
        );
        let part = "Part.\n\n::: pagebreak\n:::\n";
        for files in [
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n")][..],
            &[(
                "main.md",
                "Para.\n\n:::: box\nText.\n\n::: pagebreak\n:::\n::::\n",
            )],
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n<!-- note -->\n")],
            &[(
                "main.md",
                "Para.\n\n::: pagebreak\n:::\n\n:::: box\n::: box\n:::\n::::\n",
            )],
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n::: sb\n:::\n")],
            // A fill alone or a left border is 0 pt high: it draws nothing.
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n::: bd\n:::\n")],
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n::: fl\n:::\n")],
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n::: pd\n:::\n")],
            &[("main.md", &explicit), ("refs.bib", REFS)],
            &[
                ("main.md", "Para.\n\n::: include part.md\n:::\n"),
                ("part.md", part),
            ],
            // A contents with no entries shows nothing (D68), in a div too.
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n::: toc\n:::\n")],
            &[(
                "main.md",
                "Para.\n\n::: pagebreak\n:::\n\n:::: center\n::: toc\n:::\n::::\n",
            )],
        ] {
            let expected = (vec![ENDS.to_string()], 0);
            assert_eq!(trailing(files), expected, "{files:?}");
        }
        let twice = "Para.\n\n::: pagebreak\n:::\n\n::: pagebreak\n:::\n";
        let expected = (vec![ENDS.to_string(), ENDS.to_string()], 0);
        assert_eq!(trailing(&[("main.md", twice)]), expected);
        let raw =
            "Para.\n\n::: pagebreak\n:::\n\n```{=latex}\n\\clearpage\n```\n";
        let expected = (vec![RAW_ONLY.to_string()], 0);
        assert_eq!(trailing(&[("main.md", raw)]), expected);
        // Something follows the break: a bibliography with citations, an
        // empty div whose style draws a top border or a fill that padding
        // makes high, a rule, text after a box, or a contents that lists a
        // heading.
        let cited =
            format!("{bibliography}Para [@knuth84].\n\n::: pagebreak\n:::\n");
        for files in [
            &[("main.md", cited.as_str()), ("refs.bib", REFS)][..],
            &[(
                "main.md",
                "# One\n\nPara.\n\n::: pagebreak\n:::\n\n::: toc\n:::\n",
            )],
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n::: bt\n:::\n")],
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n::: flp\n:::\n")],
            &[("main.md", "Para.\n\n::: pagebreak\n:::\n\n---\n")],
            &[(
                "main.md",
                "Para.\n\n:::: box\nIn.\n\n::: pagebreak\n:::\n::::\n\nAfter.\n",
            )],
        ] {
            assert_eq!(trailing(files), (Vec::new(), 1), "{files:?}");
        }
        // A leading break and a doubled one between blocks stay.
        let kept = "::: pagebreak\n:::\n\nOne.\n\n::: pagebreak\n:::\n\n::: pagebreak\n:::\n\nTwo.\n";
        assert_eq!(trailing(&[("main.md", kept)]), (Vec::new(), 3));
        // So does a break after only an empty contents: it opens the
        // document once the contents is left out (D68, C114).
        let opening = "---\ntoc: true\n---\n\n::: pagebreak\n:::\n\nPara.\n";
        assert_eq!(trailing(&[("main.md", opening)]), (Vec::new(), 1));
    }

    #[test]
    fn notebooks_and_typst_sources_name_their_own_breaks() {
        let notebook = r##"{"nbformat": 4, "nbformat_minor": 5,
 "metadata": {"kernelspec": {"name": "python3", "display_name": "Python 3",
  "language": "python"}, "language_info": {"name": "python"}},
 "cells": [
  {"cell_type": "markdown", "id": "a", "metadata": {}, "source": ["Para.\n"]},
  {"cell_type": "markdown", "id": "b", "metadata": {},
   "source": ["::: pagebreak\n", ":::\n"]},
  {"cell_type": "code", "id": "c", "metadata": {}, "execution_count": 1,
   "source": ["#| echo: false\n", "x = 1"], "outputs": []}
 ]}"##;
        let (findings, document) = breaks(&[("main.ipynb", notebook)]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].message, ENDS);
        assert_eq!(findings[0].span.as_ref().unwrap().cell, Some(1));
        assert_eq!(left(&document), 0);
        let typst = "Para one.\n\n#pagebreak()\n";
        let expected = (vec![TYPST_TRAILING.to_string()], 0);
        assert_eq!(trailing(&[("main.typ", typst)]), expected);
        // Typst makes no page for a weak break, unless it breaks to a
        // parity.
        let weak = "Para one.\n\n#pagebreak(weak: true)\n";
        let ends =
            "`#pagebreak()` ends the document and makes no page; remove it";
        let expected = (vec![ends.to_string()], 0);
        assert_eq!(trailing(&[("main.typ", weak)]), expected);
        let odd = "Para one.\n\n#pagebreak(weak: true, to: \"odd\")\n";
        let expected = (vec![TYPST_TRAILING.to_string()], 0);
        assert_eq!(trailing(&[("main.typ", odd)]), expected);
        // An outline with no entries is left out of the IR (D68), while
        // the PDF prints its title on the page a break, strong or weak,
        // starts, unless that title is `none`.
        for (call, outline, message) in [
            ("#pagebreak()", "#outline()", TYPST_OUTLINE),
            ("#pagebreak(weak: true)", "#outline()", TYPST_OUTLINE),
            ("#pagebreak()", "#outline(title: none)", TYPST_TRAILING),
            ("#pagebreak(weak: true)", "#outline(title: none)", ends),
        ] {
            let body = format!("Para one.\n\n{call}\n\n{outline}\n");
            let expected = (vec![message.to_string()], 0);
            assert_eq!(trailing(&[("main.typ", &body)]), expected, "{body}");
        }
        for (body, what) in [
            (
                "Para one.\n\n- item one\n\n  #pagebreak()\n\n  more\n\nAfter.\n",
                "the list at line 3",
            ),
            // A `.typ` note is written in place, inside the list.
            (
                "Para one.\n\n- item #footnote[Note.\n\n  #pagebreak()\n\n  more]\n\nAfter.\n",
                "the list at line 3",
            ),
            (
                "Para one.\n\n#block[In.\n\n#pagebreak()\n\nMore.]\n\nAfter.\n",
                "the block at line 3",
            ),
            (
                "Para one.\n\n#align(center)[#block[In.\n\n#pagebreak()\n\nMore.]]\n\nAfter.\n",
                "the block at line 3",
            ),
        ] {
            let (findings, document) = breaks(&[("main.typ", body)]);
            assert_eq!(findings.len(), 1, "{body}: {findings:?}");
            assert_eq!(findings[0].code, "page-break-in-container");
            let start =
                format!("`#pagebreak()` cannot break the page inside {what};");
            let message = &findings[0].message;
            assert!(message.starts_with(&start), "{body}: {message}");
            assert_eq!(findings[0].span.as_ref().unwrap().start_line, 5);
            assert_eq!(left(&document), 0, "{body}");
        }
        // Typst breaks the page inside `align`.
        for align in ["center", "start"] {
            let body = format!(
                "Para one.\n\n#align({align})[In.\n\n#pagebreak()\n\nMore.]\n\nAfter.\n"
            );
            let (findings, document) = breaks(&[("main.typ", &body)]);
            assert!(findings.is_empty(), "{align}: {findings:?}");
            assert_eq!(left(&document), 1, "{align}");
        }
    }

    /// A notebook whose cells are `cells`, a JSON list's items.
    fn notebook(cells: &str) -> String {
        format!(
            r#"{{"nbformat": 4, "nbformat_minor": 5,
 "metadata": {{"kernelspec": {{"name": "python3", "display_name": "Python 3",
  "language": "python"}}, "language_info": {{"name": "python"}}}},
 "cells": [{cells}]}}"#
        )
    }

    /// D66: a cell's output is the last thing a notebook shows.
    #[test]
    fn a_break_ending_a_cells_output_is_trailing() {
        let para = r#"{"cell_type": "markdown", "id": "a", "metadata": {},
  "source": ["Para.\n"]}"#;
        let output = r#"{"cell_type": "code", "id": "b", "metadata": {},
  "execution_count": 1, "source": ["x = 1"], "outputs": [
  {"output_type": "display_data", "metadata": {}, "data": {
   "text/markdown": ["Out one.\n", "\n", "::: pagebreak\n", ":::\n"],
   "text/plain": ["<IPython.core.display.Markdown object>"]}}]}"#;
        let after = r#"{"cell_type": "markdown", "id": "c", "metadata": {},
  "source": ["After.\n"]}"#;
        let cells = format!("{para}, {output}");
        let (findings, document) = breaks(&[("main.ipynb", &notebook(&cells))]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].message, ENDS);
        assert_eq!(findings[0].span.as_ref().unwrap().cell, Some(1));
        assert_eq!(left(&document), 0);
        let cells = format!("{para}, {output}, {after}");
        let notebook_after = notebook(&cells);
        let (findings, document) = breaks(&[("main.ipynb", &notebook_after)]);
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(left(&document), 1);
        // A hidden input with an output that is only a break shows nothing.
        let only = r##"{"cell_type": "code", "id": "d", "metadata": {},
  "execution_count": 1, "source": ["#| echo: false\n", "x = 1"],
  "outputs": [{"output_type": "display_data", "metadata": {}, "data": {
   "text/markdown": ["::: pagebreak\n", ":::\n"]}}]}"##;
        let pagebreak = r#"{"cell_type": "markdown", "id": "e",
  "metadata": {}, "source": ["::: pagebreak\n", ":::\n"]}"#;
        let cells = format!("{para}, {pagebreak}, {only}");
        let (findings, document) = breaks(&[("main.ipynb", &notebook(&cells))]);
        let messages: Vec<_> =
            findings.iter().map(|finding| finding.message.as_str()).collect();
        assert_eq!(messages, [ENDS, ENDS], "{findings:?}");
        assert_eq!(left(&document), 0);
    }

    /// Typst refuses a break inside a div exactly when `block_key` names a
    /// key: the two rules stay in step.
    #[test]
    fn block_key_matches_what_typst_refuses() {
        let mut worlds = WorldSlot::new();
        for class in [
            "sb", "sa", "kwn", "kt", "bd", "fl", "pd", "pd0", "il", "il0",
            "ifl", "al", "sz", "center", "small", "box",
        ] {
            let (_directory, opts) = project(&[("main.md", &in_div(class))]);
            let prepared = pipeline::parse_only(&opts).unwrap();
            let world = worlds.get(Some(&prepared), &opts).unwrap();
            pipeline::load_typst_main(&prepared, &opts, world).unwrap();
            let compiled = compile_document(world);
            let refused = compiled.diagnostics.iter().any(|finding| {
                finding.message.contains("not allowed inside of containers")
            });
            let key = prepared.design.styles.get(class).and_then(block_key);
            assert_eq!(refused, key.is_some(), "{class}: {key:?}");
            assert_eq!(refused, compiled.output.is_none(), "{class}");
        }
    }
}
