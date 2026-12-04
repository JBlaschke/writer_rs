# T122 — Guide: one set of defaults

**Status: brief, not ready for hand-off.** The list of guide pages to change comes first (see
"Before hand-off").

| | |
|---|---|
| Milestone | M9 |
| Size | S |
| Depends on | T119, T120 |
| Parallel-safe with | T121 (wave 40; no shared file) |
| Files you own | the `docs/guide/` pages that describe per-backend defaults (the coordinator's list), and a new guide page listing the built-in design and design.md §0.4's exceptions |

## Goal
The user guide says what writer now does: one built-in design, exported to every format, with a
short list of exceptions. No page says that a backend keeps its own default for a key the design
governs.

## Read first
- `docs/spec/design.md` §0.4
- `docs/research/R13-single-source-defaults.md` §4.3, §5

## API to implement
None: documentation.

## Steps
1. Rewrite each listed page's per-backend defaults.
2. Write the new page: the built-in values by domain and the exceptions, in user terms.
3. Link it from `docs/guide/README.md`.

## Acceptance criteria
1. No guide page says a backend keeps its own default for a key the design governs.
2. The new page lists the built-in design and every exception of design.md §0.4.
3. `cargo test` passes, `tests/guide.rs` included.
4. `git grep -n -E '\bT1[0-9]{2}\b' -- docs/guide` prints nothing.

## Out of scope
- The spec (`docs/spec/`), which the domain tasks update.

## Hints (verified)
- `docs/guide/` at main: `README.md`, `authoring.md`, `cli.md`, `configuration.md`,
  `customization.md`, `getting-started.md`, `notebooks.md`, `outputs.md`,
  `troubleshooting.md`, `typst.md`.
- `tests/guide.rs` rejects task IDs in guide pages, but its pattern
  (`\bT(?:[0-9]{2}|[0-9][A-Z])\b`, :486) catches only T00–T99 and T1A-style IDs, so T102–T122
  pass it: write no T-number there (criterion 4 checks).

## From T115 (2026-11-28)
- docs/guide/configuration.md has a "Footnotes" section (`[design.footnotes]` and the `Footnote Text`, `Footnote Reference` and `Bibliography` styles) and the indent keys `first_line` and `hanging`. The exceptions to list in user terms: HTML's notes stay endnotes with back-links, though their size, spacing and rule are shared; a numbered label wider than the column (`[100]`) jumps to Word's next tab stop; raw Typst that cites places its own bibliography (`writer check` warns); `.typ` sources keep Typst's bibliography; Word's note rule takes the first section's width; code, tables and callouts in a note keep their own spaces; LaTeX keeps its own notes and bibliography.

## From T116 (2026-11-29)
- docs/guide/configuration.md now says what the furniture does by default: the `page.margin.*` rows read "Unset: 25 mm" (a small overlap with this task, done with T116), the `page.header` row "Unset: no header", the `page.footer` row the built-in page number; the offsets, a declared footer replacing the number whole, the empty footer, tall furniture and fixed mode have plain paragraphs, and `design-furniture-overflow` and `design-furniture-key` are named. docs/guide/outputs.md says printed HTML fills the sheet and prints the number, and that Word draws the page colour as a picture. Still stale: the `page.paper` row ("Unset: `[pdf] paper` for PDF/Word, theme print size for HTML"), though layer 0 sets `paper = "a4"`.
- The exceptions to list in user terms: Word moves the body away from a header or footer taller than its margin, while the PDF and HTML print it over the text (exception 37); the screen view shows no page number (exception 10); fixed print mode's limits (exception 9); LaTeX keeps its own page number and ignores the header, footer and offsets (exception 38).

## From T117 (2026-12-02)
- docs/guide/configuration.md now says what the built-in div classes are (`center`, `left`,
  `right`, `small`, `large`, a row in the element table), that a div takes one style and nesting
  combines looks (the `design-style-multiple` warning named), what keeps together and what
  breaks across pages in all three outputs (the keys table's `keep_together` and
  `keep_with_next` rows), how `weight` selects Word's face, and that a body div styled `Header`
  or `Footer` has no spacing in Word. docs/guide/customization.md's named-styles paragraph, font
  paragraph and check paragraph follow.
- The exceptions to list in user terms: a centred list's number in Word (exception 39); a div
  that only keeps together drops a heading's space above it in the PDF (exception 41); LaTeX's
  own reading of the classes (exception 42); in Word a div's font, color, weight and italic do
  not reach a table, callout, quote, list or heading inside it (exception 43); a bordered or
  boxed div draws no box around a table in Word (exception 44); a kept block taller than a page
  breaks in place in the PDF but moves first in Word and print (exception 3); readers of a DOCX
  need a looked-up face such as Source Sans 3 SemiBold installed.

## From T118 (2026-12-03)
- `docs/guide/configuration.md` now has:
  - a paragraph on direction under the `lang` row: right to left for Typst's languages, with
    no `dir` key;
  - eight body-text rows: `text.hyphenate`, `widows`, `orphans`, `kerning`, `ligatures`,
    `script_size`, `superscript_raise` and `subscript_lower`;
  - paragraphs on hyphenation (code never hyphenates), widows and orphans (1 or 2) and the
    scripts;
  - the title block's id line and the stacked authors.
- `docs/guide/outputs.md` has a Word paragraph: `de` becomes `de-DE`, code does not hyphenate,
  and right-to-left runs carry their direction.
- `tests/guide.rs` now expects the eight typography keys.
- Still T122's:
  - the Body text rows that read "Unset: …" for `size`, `line_height`, `paragraph_spacing` and
    `justify`;
  - `text.measure` and `text.screen_scale`, still left out of the guide test's expected keys.
- The exceptions to list in user terms:
  - Word keeps two lines or none at a page break, so one key at 1 and the other at 2 acts as 2
    on both sides (exception 46).
  - Word's code blocks wrap inside words (exception 47).
  - A script the body font lacks, such as Arabic in the built-in fonts, uses each program's own
    fallback font. Name a font with the script in `fonts.body` (exception 48).
  - LaTeX keeps its own direction, hyphenation, widows, kerning, ligatures and scripts
    (exception 49).

## From T119 (2026-12-03)
- `docs/guide/outputs.md`'s HTML paragraph now says that after a `:::pagebreak` the printed
  page starts with the next block without the space above it, as the PDF and Word do.
  `assets/themes/default/README.md`'s Print section says the same (also when the break ends a
  div, or the next div opens with a heading, a captioned table or listing, or a definition list),
  that a `.no-print` div ending in a break forces no printed page, that a child theme which keeps
  `.page-break` from breaking in print must also override the forced-break rule, and that a
  printed prompt stands above its cell, at the start of the line.
- The exceptions to list in user terms:
  - HTML lines sit a little lower or higher in their line boxes than in Word and the PDF, by a
    constant per style; gaps between two styles differ by a fraction of a point, and writer does
    not shift them (exception 11).
  - Printed HTML's page area starts up to about 0.4 pt off the margin (the browser rounds the
    margin to a whole pixel), so a page's first line can print up to about 0.75 pt high; a
    display equation at a page top can leave a sliver of its tallest character at the foot of
    the page before (exception 50).
  - A page break inside a list item, quote, callout or styled div works in HTML only: the PDF
    build stops with Typst's "pagebreaks are not allowed inside of containers" (exception 50;
    seen with a quote, 2026-12-03).
  - A page break at the very end of a document gives the PDF and Word an empty last page but not
    printed HTML, so a "Page {page} of {pages}" footer counts one page fewer in print
    (exception 50; pre-existing, T119's review).

## From the T118/T119 follow-up (2026-12-03)
- Items 3 and 4 of "From T119" above are no longer exceptions: writer refuses a page break
  inside a container and drops one at the very end with a warning, in every format. The guide's
  text is written: `docs/guide/authoring.md`'s "Page breaks", `docs/guide/outputs.md` (HTML and
  Word), and `docs/guide/configuration.md`'s `text.justify` and `text.hyphenate` rows and its
  hyphenation paragraph (headings and the table of contents are never justified; links,
  cross-references and the contents never hyphenate).
- The exceptions to list in user terms:
  - A Typst source that ends with `#pagebreak()` keeps an empty last page in its PDF, which
    Typst builds from the source itself; HTML, Word and LaTeX drop the break, and writer warns
    (exception 51). A `#pagebreak(weak: true)` there makes no page in the PDF either.
  - In Word, a captioned table or a definition list at the very start of a quote, or of a div
    whose style sets a space above, keeps its caption's or first term's space above, and in
    such a div takes none of the div's own space; the PDF and HTML start the quote or the div
    with the container's own space (exception 52).
  - Retired by D68 (2026-12-04): a table of contents with no entries is left out of every output
    with a warning (`toc-empty`), so no page holds only its title (exception 53). Written in
    `docs/guide/authoring.md` (the `toc` paragraph and "Page breaks"), `docs/guide/typst.md` and
    `docs/guide/configuration.md`'s `toc` row; `docs/guide/outputs.md`'s HTML sentence is gone.
  - A Typst source's PDF still prints the title of a table of contents with nothing to list,
    since Typst builds it from the source; HTML, Word and LaTeX leave it out, and writer warns
    (exception 54; written in `docs/guide/typst.md`).
  - A page break that opens the document makes a blank first page in the PDF, printed HTML and
    Word, but not in LaTeX (exception 55; written in `docs/guide/outputs.md`'s Word and LaTeX
    sections). LaTeX now lists the bibliography in the contents as the other outputs do (C115;
    the same LaTeX paragraph).
  - Word's settings that keep links, cross-references and the table of contents whole, and that
    keep headings and the contents from being justified, have not been checked in Word itself
    yet (exception 47, extended).

## Before hand-off
- The coordinator lists the pages.
