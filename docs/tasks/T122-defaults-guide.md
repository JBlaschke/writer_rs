# T122 — Guide: one set of defaults

**Status: done (branch `claude/m9-defaults`, 2026-12-04).** Size S. A new guide page,
`docs/guide/built-in-design.md` ("Built-in design", linked from `docs/guide/README.md` and
listed in `tests/guide.rs`'s `GUIDE_PAGES`), shows layer 0 by domain: fonts, body text
(`measure` and `screen_scale` included), colours, the page and its footer, headings and the
title block, the contents and abstract, lists, quotes and definitions, code, callouts and
equations, tables, figures and captions, footnotes and the bibliography, links and the div
classes. Key tables give each value as it is written in `writer.toml`, with its size in points
at 11 pt where it has one; per-section style tables mark a key a style leaves unset with "–".
"Reading the values" says how values combine: font sizes rounded to half points (exception 15,
as a rule), `page.paper` following `[pdf] paper`, the heading font following `fonts.body`, and a
footer that sets any `page.footer` key replacing the built-in one whole. "Where the outputs
differ" gives all 52 active exceptions of design.md §0.4 (1–55 but the retired 15, 45 and 53) in
plain prose, grouped by topic, each bullet carrying a hidden `<!-- exceptions: N -->` comment
and the section a `<!-- retired: 15 45 53 -->` (15 retired by the coordinator after T122, since
D19 was accepted; the page keeps the half-point rounding as a rule); LaTeX's own headings, captions, code, tables and
callouts, the HTML-only and Word-only keys and the colours outside the design are bullets with
no number. The values are checked, not generated (the planner's choice over a
`WRITER_UPDATE_GUIDE=1` fence): three new tests in `tests/guide.rs`.
`built_in_design_page_matches_layer_zero` requires every value cell to equal layer 0's raw value
(one value for a sides table meaning every side), every "(N pt)" to round the resolved value at
the precision written, "–" and "unset" only where layer 0 has nothing, key and style names that
exist, Notes cells without a length or a hex colour, and each of layer 0's 256 leaves shown
exactly once. `configuration_design_defaults_match_layer_zero` requires every `[design]` row of
configuration.md whose key is in layer 0 to start with layer 0's value, and the
`colors.callout.<kind>` row's six colours in the order its "`<kind>` means" line gives.
`built_in_design_page_lists_every_exception` reads design.md's numbered list (it must run 1 to
n, and an item whose bold title is followed by "Retired by" is retired) and requires the page's
comments to name exactly the active and the retired ones.
`design_reference_covers_the_serialized_schema_shapes` now expects `text.measure` and
`text.screen_scale`, which configuration.md documents, and
`user_documents_have_no_internal_milestone_identifiers` also rejects T plus three digits, C and
D ids and "exception N" outside HTML comments, so criterion 4's grep prints nothing. Each check
failed under a temporary mutation of the page, configuration.md, cli.md or the schema and passed
once the file was restored. The pages changed are listed at the end. Review fixes (2026-12-04):
the footnote marks (only a mark's raise and a note's own number follow the text around it),
exceptions 37, 43 and 52 restated (52 now names code listings, and Word's gap as larger or
smaller), the footer replaced whole said in three places, `text.screen_scale` corrected on both
pages, the div classes alike in HTML, the PDF and Word with a link to the LaTeX section, the
callout colour check, and the edited paragraphs re-filled to 80 columns with the same words.
Gates: `cargo test --test guide`: 14 passed; the page builds to HTML and DOCX with no comment
text, and `writer check --target html,pdf,docx` passes on it.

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

## Pages changed (as built)
- `docs/guide/built-in-design.md` (new): the built-in design by domain and "Where the outputs
  differ".
- `docs/guide/README.md`: a row for the new page.
- `docs/guide/configuration.md`: the theme sits above the built-in design and an unset key
  keeps the built-in value; `fonts.body` and `fonts.heading` show the built-in family (Word's
  Calibri Light paragraph is gone); `text.size`, `line_height`, `paragraph_spacing` and
  `justify` show their built-in values, and new rows document `text.measure` and
  `text.screen_scale`; Libertinus Serif's Word single line (1.14); HTML's line offset up to
  about 2 pt between two styles, with a link to the new page; the "each output keeps its own
  default" paragraph is gone and Word's paragraph-spacing paragraph rewritten; the default
  cells of `callout.padding`, `page.paper`, `page.margin` and its four sides, `page.footer`,
  `page.columns.gap`, the furniture's rule and colour, `image.gap` and a style's
  `space_before` and `space_after`.
- `docs/guide/customization.md`: the cross-format introduction, the merge order, the HTML
  theme CSS row, unset font roles, `dump --design` (it never prints null now) and the template
  passages.
- `docs/guide/outputs.md`: the HTML, PDF, Word and LaTeX sections and the Typst export bundle.
- `docs/guide/typst.md`: the shared design, line building and source exports.
- `docs/guide/troubleshooting.md`: the upgrade note rewritten; the stale paragraph on block
  quotes and figures is gone.
- Unchanged: `authoring.md`, `cli.md`, `getting-started.md` and `notebooks.md` say nothing of a
  backend's own defaults.
- `tests/guide.rs`: `GUIDE_PAGES`, the three tests above and two widened ones.
