//! A table of contents with no entries (D68, C111). One pass over the
//! resolved document, run by `pipeline::prepare` after the breaks pass, so
//! that `check`, every build target, `serve` and `dump` leave it out alike;
//! the breaks pass reads it as nothing shown, so a break before it is
//! trailing (D66).

use std::path::PathBuf;

use crate::error::Diagnostic;
use crate::ir::{
    Block, Document, Inline, Inlines, SourceKind, SourceSpan, TocEntry,
    block_children_mut, block_own_inlines_mut, detect_kind,
    inline_children_mut,
};

/// A `.typ` source's PDF is compiled from the source itself and keeps
/// Typst's title (design.md exception 54, C112).
const TYPST_PDF: &str = "; HTML, Word and LaTeX leave it out, and the PDF compiled from this source keeps its title";

/// Whether a contents of this depth lists nothing: no entry of `toc`, the
/// bibliography's included, is at or above it.
pub(crate) fn lists_nothing(toc: &[TocEntry], depth: u8) -> bool {
    toc.iter().all(|entry| entry.level > depth)
}

/// Whether the PDF of a document from a `kind` source still prints a
/// contents' title when the contents lists nothing: only a `.typ` source's,
/// which Typst compiles from the source itself (exception 54).
pub(crate) fn prints_title(kind: SourceKind, native_title: bool) -> bool {
    kind == SourceKind::Typst && native_title
}

/// Removes each table of contents that lists no entry, wherever it stands,
/// and warns once for each, at its source line when it has one. Resolve has
/// built `Resolved.toc`, the bibliography's entry included.
pub(crate) fn empty_contents(document: &mut Document) -> Vec<Diagnostic> {
    let mut pass = Pass {
        kind: document.source.kind,
        root: document.source.path.clone(),
        toc: &document.resolved.toc,
        abstract_: false,
        findings: Vec::new(),
    };
    if let Some(abstract_) = &mut document.meta.abstract_ {
        pass.abstract_ = true;
        pass.blocks(abstract_);
        pass.abstract_ = false;
    }
    pass.blocks(&mut document.blocks);
    pass.findings
}

struct Pass<'a> {
    kind: SourceKind,
    root: PathBuf,
    toc: &'a [TocEntry],
    /// Whether the walk is in the abstract, whose lines count from its own
    /// text, not the file's.
    abstract_: bool,
    findings: Vec<Diagnostic>,
}

impl Pass<'_> {
    fn blocks(&mut self, blocks: &mut Vec<Block>) {
        let mut index = 0;
        while index < blocks.len() {
            if let Block::Toc { depth, span, native_title } = &blocks[index]
                && lists_nothing(self.toc, *depth)
            {
                let finding = self.finding(*depth, span.clone(), *native_title);
                self.findings.push(finding);
                blocks.remove(index);
                continue;
            }
            let block = &mut blocks[index];
            block_own_inlines_mut(block, &mut |inlines| self.notes(inlines));
            block_children_mut(block, &mut |children| self.blocks(children));
            index += 1;
        }
    }

    /// Walks the notes referenced in `inlines`, whose blocks may hold a
    /// contents too.
    fn notes(&mut self, inlines: &mut Inlines) {
        for inline in inlines.iter_mut() {
            if let Inline::Footnote { blocks, .. } = inline {
                self.blocks(blocks);
            } else {
                inline_children_mut(inline, &mut |children| {
                    self.notes(children)
                });
            }
        }
    }

    /// The warning for one contents. An inserted one (no span) is the
    /// `toc` key's; an explicit one is named in its own file's syntax, so a
    /// `:::toc` in a Markdown part of a `.typ` source is still a `:::toc`,
    /// while the PDF's clause follows what the PDF prints (C112).
    fn finding(
        &self, depth: u8, span: Option<SourceSpan>, native_title: bool,
    ) -> Diagnostic {
        let file = span.as_ref().and_then(|span| span.file.clone());
        let kind = file
            .as_deref()
            .map_or(self.kind, |file| detect_kind(file).unwrap_or(self.kind));
        // What names it, how to list more, and how to drop it, after "add
        // headings, or" and after "{level} or more, or".
        let (subject, raise, off, raise_off) = match (&span, kind) {
            (None, _) => (
                "the table of contents", "set `toc` to", "set `toc` to false",
                "to false",
            ),
            (Some(_), SourceKind::Typst) => {
                ("`#outline()`", "set its depth to", "remove it", "remove it")
            }
            (Some(_), SourceKind::Markdown | SourceKind::Notebook) => {
                ("`:::toc`", "set its depth to", "remove it", "remove it")
            }
        };
        let left_out = if prints_title(self.kind, native_title) {
            TYPST_PDF
        } else {
            " and is left out"
        };
        let shallowest = self.toc.iter().map(|entry| entry.level).min();
        let message = match shallowest {
            Some(level) => format!(
                "{subject} lists headings down to level {depth}, and the highest heading it could list is at level {level}, so it has no entries{left_out}; {raise} {level} or more, or {raise_off}"
            ),
            None => format!(
                "{subject} has no entries{left_out}; add headings, or {off}"
            ),
        };
        let finding = Diagnostic::warning("toc-empty", message)
            .with_path(file.unwrap_or_else(|| self.root.clone()));
        // The abstract's lines count from its own text: the file alone.
        match span.filter(|_| !self.abstract_) {
            Some(span) => finding.with_span(span),
            None => finding,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::error::Level;
    use crate::pipeline::{self, BuildOptions};

    const REFS: &str =
        "@book{knuth84, author = {Knuth}, title = {Book}, year = {1984}}\n";

    const NO_ENTRIES: &str = "the table of contents has no entries and is left out; add headings, or set `toc` to false";

    const EXPLICIT: &str =
        "`:::toc` has no entries and is left out; add headings, or remove it";

    const SHALLOW: &str = "`:::toc` lists headings down to level 1, and the highest heading it could list is at level 2, so it has no entries and is left out; set its depth to 2 or more, or remove it";

    /// Writes `files` into a new directory, a `writer.toml` among them when
    /// given; the first file is the source.
    fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, BuildOptions) {
        let directory = tempfile::tempdir().unwrap();
        for (name, text) in files {
            fs::write(directory.path().join(name), text).unwrap();
        }
        let opts = BuildOptions::new(directory.path().join(files[0].0));
        (directory, opts)
    }

    /// This pass's findings for a source, and the depths of the contents
    /// blocks left anywhere in the document.
    fn contents(files: &[(&str, &str)]) -> (Vec<Diagnostic>, Vec<u8>) {
        let (_directory, opts) = project(files);
        let prepared = pipeline::prepare(&opts).unwrap();
        let findings: Vec<_> = prepared
            .diagnostics
            .into_vec()
            .into_iter()
            .filter(|finding| finding.code == "toc-empty")
            .collect();
        for finding in &findings {
            assert_eq!(finding.level, Level::Warning);
        }
        let mut left = Vec::new();
        crate::ir::walk_blocks(&prepared.document, &mut |block| {
            if let Block::Toc { depth, .. } = block {
                left.push(*depth);
            }
        });
        (findings, left)
    }

    /// The one warning's message, file name and line; no contents is left.
    fn removed(files: &[(&str, &str)]) -> (String, String, Option<usize>) {
        let (findings, left) = contents(files);
        assert_eq!(findings.len(), 1, "{files:?}: {findings:?}");
        assert!(left.is_empty(), "{files:?}: a contents stays");
        let finding = &findings[0];
        let path = finding.path.as_ref().unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let line = finding.span.as_ref().map(|span| span.start_line);
        (finding.message.clone(), name, line)
    }

    /// The message for an inserted contents whose headings all stand below
    /// its depth.
    fn below(depth: u8, level: u8) -> String {
        format!(
            "the table of contents lists headings down to level {depth}, and the highest heading it could list is at level {level}, so it has no entries and is left out; set `toc` to {level} or more, or to false"
        )
    }

    fn in_main(
        message: &str, line: Option<usize>,
    ) -> (String, String, Option<usize>) {
        (message.to_string(), "main.md".to_string(), line)
    }

    #[test]
    fn a_contents_that_lists_nothing_is_left_out_with_a_warning() {
        for files in [
            &[("main.md", "---\ntoc: true\n---\n\nPara.\n")][..],
            &[
                ("main.md", "Para.\n"),
                ("writer.toml", "[document]\ntoc = true\n"),
            ],
            &[(
                "main.md",
                "---\ntoc: true\n---\n\n# One {.unlisted}\n\n## Two {.notoc}\n",
            )],
        ] {
            assert_eq!(removed(files), in_main(NO_ENTRIES, None), "{files:?}");
        }
        let deep = "---\ntoc: 2\n---\n\n### Three\n";
        assert_eq!(removed(&[("main.md", deep)]), in_main(&below(2, 3), None));
        let shallow = "Para.\n\n::: toc depth=1\n:::\n\n## Two\n";
        assert_eq!(removed(&[("main.md", shallow)]), in_main(SHALLOW, Some(3)));
        // Inside a plain div, the contents goes from the div.
        let nested = "Para.\n\n:::: center\n::: toc\n:::\n::::\n";
        assert_eq!(removed(&[("main.md", nested)]), in_main(EXPLICIT, Some(4)));
        // In a list item and a note, at its line; in the abstract, the
        // file alone.
        let item = "- Item.\n\n  ::: toc\n  :::\n";
        assert_eq!(removed(&[("main.md", item)]), in_main(EXPLICIT, Some(3)));
        let note = "Para.[^1]\n\n[^1]: Note.\n\n    ::: toc\n    :::\n";
        assert_eq!(removed(&[("main.md", note)]), in_main(EXPLICIT, Some(5)));
        let summary =
            "---\nabstract: |\n  Summary.\n\n  ::: toc\n  :::\n---\n\nPara.\n";
        assert_eq!(removed(&[("main.md", summary)]), in_main(EXPLICIT, None));
        // A part's heading below the depth: the inserted contents is the
        // root's. A part's own contents is named at its line there.
        let include = "Para.\n\n::: include part.md\n:::\n";
        let root = format!("---\ntoc: true\n---\n\n{include}");
        let files = [("main.md", root.as_str()), ("part.md", "#### Deep\n")];
        assert_eq!(removed(&files), in_main(&below(3, 4), None));
        let files =
            [("main.md", include), ("part.md", "Part.\n\n::: toc\n:::\n")];
        let expected = (EXPLICIT.to_string(), "part.md".to_string(), Some(3));
        assert_eq!(removed(&files), expected);
    }

    #[test]
    fn a_contents_with_an_entry_stays() {
        let cited = "---\nbibliography: refs.bib\n---\n\n::: toc\n:::\n\nPara [@knuth84].\n";
        for (files, depth) in [
            (&[("main.md", "---\ntoc: true\n---\n\n# One\n")][..], 3),
            (&[("main.md", "---\ntoc: 1\n---\n\n# One\n\n### Deep\n")], 1),
            // The bibliography is an entry of its own.
            (&[("main.md", cited), ("refs.bib", REFS)], 3),
        ] {
            assert_eq!(contents(files), (Vec::new(), vec![depth]), "{files:?}");
        }
        let (findings, left) = contents(&[(
            "main.md",
            "::: toc depth=1\n:::\n\n::: toc depth=2\n:::\n\n## Two\n",
        )]);
        let messages: Vec<_> =
            findings.iter().map(|finding| finding.message.as_str()).collect();
        assert_eq!((messages, left), (vec![SHALLOW], vec![2]));
    }

    #[test]
    fn notebooks_and_typst_sources_name_their_own_contents() {
        let notebook = r##"{"nbformat": 4, "nbformat_minor": 5,
 "metadata": {"kernelspec": {"name": "python3", "display_name": "Python 3",
  "language": "python"}, "language_info": {"name": "python"},
  "writer": {"toc": true}},
 "cells": [
  {"cell_type": "markdown", "id": "a", "metadata": {}, "source": ["Para.\n"]}
 ]}"##;
        let expected = (NO_ENTRIES.to_string(), "main.ipynb".to_string(), None);
        assert_eq!(removed(&[("main.ipynb", notebook)]), expected);
        let inserted = "#import \"@writer/doc:0.7.0\": *\n#show: writer-doc.with(toc: true)\n\nPara.\n";
        let message = "the table of contents has no entries; HTML, Word and LaTeX leave it out, and the PDF compiled from this source keeps its title; add headings, or set `toc` to false";
        let expected = (message.to_string(), "main.typ".to_string(), None);
        assert_eq!(removed(&[("main.typ", inserted)]), expected);
        let message = "`#outline()` has no entries; HTML, Word and LaTeX leave it out, and the PDF compiled from this source keeps its title; add headings, or remove it";
        let expected = (message.to_string(), "main.typ".to_string(), Some(3));
        assert_eq!(removed(&[("main.typ", "Para.\n\n#outline()\n")]), expected);
        // A Markdown part's contents reaches the PDF as an outline too.
        let files = [
            ("main.typ", "Para.\n\n#include \"part.md\"\n"),
            ("part.md", "Part.\n\n::: toc\n:::\n"),
        ];
        let message = "`:::toc` has no entries; HTML, Word and LaTeX leave it out, and the PDF compiled from this source keeps its title; add headings, or remove it";
        let expected = (message.to_string(), "part.md".to_string(), Some(3));
        assert_eq!(removed(&files), expected);
        // Without `writer-doc` the PDF places no contents for `toc`, and an
        // outline titled `none` prints nothing: left out everywhere.
        let files = [
            ("main.typ", "Para.\n"),
            ("writer.toml", "[document]\ntoc = true\n"),
        ];
        let expected = (NO_ENTRIES.to_string(), "main.typ".to_string(), None);
        assert_eq!(removed(&files), expected);
        let untitled = "Para.\n\n#outline(title: none)\n";
        let message = "`#outline()` has no entries and is left out; add headings, or remove it";
        let expected = (message.to_string(), "main.typ".to_string(), Some(3));
        assert_eq!(removed(&[("main.typ", untitled)]), expected);
    }
}
