# T113 — Code, math, callouts and notebook cells

**Status: done (branch `claude/m9-defaults`, 2026-11-27).** Decided by the owner (R13 D27–D29,
signed 2026-11-27) and the coordinator (C12–C30, design.md §0.4): `CODE`, `CALLOUTS` and
`MATH_FONT` are in `APPLIED`. Layer 0's `[design.code]` (fill `code_bg`, padding 1em of `Source
Code`'s 9.5 pt, radius 0.25em, line height 1.5, theme InspiredGitHub), `[design.callout]` (a
0.25em bar, padding 0.85em and 1.15em, no fill, no radius), `fonts.math` (New Computer Modern
Math) and the styles `Source Code`, `Verbatim Char`, `Cell Prompt`, `Callout`, `Callout Title`
and `Equation` give each format the same code, callouts, cells and equations. One syntax theme,
`assets/typst/writer-doc/writer.tmTheme` (InspiredGitHub unmodified, MIT), is the PDF's, Word's
(each token's look against the whole theme, `src/docx/code.rs`) and HTML's (classed CSS of the
copy `src/syntax.rs` normalises, a scope in the theme's own colour as `var(--w-text)`); plain code
and such tokens are `colors.text` (C16, C17). Code is
9.5 pt DejaVu Sans Mono on a 14.25 pt pitch, 9.5 pt inside its box, served to HTML as WOFF
(D27); Word writes one paragraph per line drawing the box (`src/docx/code.rs`), token styles with
the theme's looks and direct differences (C18), numbers in a hanging indent and a full-width
highlight bar; the PDF's listings keep the code's size (no shrinking). Callouts put the text
15.40 pt in, the title in the heading font, bold (C24); the PDF shows prompts (D29); a stderr
stream or an error is a code box with a rule on a 7% tint of `colors.error` (C23). The math font
follows `fonts.math` in the PDF, Word's `m:mathFont` (C19; New Computer Modern Math under its
installed name, design.md exception 25, and Cambria Math in a Word without it), MathML (the
NCM woff2 embedded, D28) and equation images; equations have 1.5em above and below and never
break (C26, C27). The integration stage: Word's `Cell Prompt` takes the body's 1.6 over its own
font's single line (`w:line` 330, `src/docx/design.rs`); the PDF's callout tint mixes over
`colors.background`, as Word and HTML do (`callout.typ`); layer 0's `Source Code` names no line
height, so that a user's `[design.code] line_height` takes effect in every format; the probes
case-n2 and case-o2; `tests/design_formats.rs` for acceptance 2 and 4. Measured at layer 0
(`tests/xfmt` p7, case-d, case-l to case-o, case-n2 and case-o2; release build): every code,
callout and cell row within 0.03 pt, Word's model to the PDF, and within 0.05 pt of HTML after c
(C30, Word / PDF / HTML: p7 32.70 / 32.69 / 32.65, 14.24 / 14.25 / 14.25, 35.82 / 35.82 /
35.82; case-d 31.34 / 31.32 / 31.28, 44.00 / 44.02 / 44.00; a paragraph to code 38.74 / 38.73 /
38.72, code to a paragraph 37.40 / 37.42 / 37.40; around a callout 43.46 / 43.45 / 43.44, its
title to its body 22.01 / 22.00 / 22.00, a callout to a callout 52.81 / 52.80 / 52.78; a cell's
input to its output 45.89 / 45.90 / 45.88); printed HTML's mean gap within 0.07 pt of the PDF;
code text at the margin + 9.5 pt and callout text at the margin + 15.40 pt in the PDF and HTML.
The review fixes: HTML keeps a token in the theme's own colour as `colors.text`, as the PDF and
Word do (C17); adjacent code boxes alternate their top and bottom borders, so Word never joins two
(`src/docx/code.rs`); the Typst round trip restores a code output's class, so a stderr stream or
an error keeps its frame (`src/typst/frontend/calls.rs`); a callout nested at the end of a callout
keeps its padding in Word (case-n2's second page: 52.81 / 52.80 / 52.78 to a paragraph, 85.80 /
85.79 / 85.77 to a heading; 43.46 in Word without the fix); Word's `m:mathFont` and HTML's
system stack name the math font as installed (design.md exception 25). The harness: 26 documents,
423 gaps, 10 outside tolerance (p5, p6, p10, case-c and case-n2's printed page number, none of
them this task's), every table as expected; p7's and case-d's code rows moved into tolerance. Word was
not opened: a later stage reads it (the code box's border offsets and shading, the callout bar's
ends, code in a quote or callout, numbered and highlighted lines, `m:mathFont` in NCM, code as a
list item's first block). That stage read Word on 2026-11-27
(docs/dev/docx-validation.md, "T113 Word record"): every code, callout
and cell row, box edge, highlight, line number, inline-code band and
text start within 0.3 pt in y and 0.5 pt in x of Word's prediction
(code in a quote is filled from 0.10 pt of HTML's edge, not from the
bar), but Word draws a callout's bar through the callout's outer spacing
(longer than C21 says, by 3.1–3.7 pt at the top after a paragraph or
heading and 16.4 pt at the bottom, adjacent bars joining), and
`m:mathFont` was not read, Word quitting on the probe. Acting on it, C21's spaces around a
callout moved to its neighbours in Word: the paragraph before holds `Callout`'s space before as
its space after, and the callout's last paragraph keeps the bottom padding alone, the next
paragraph's space before holding the gap (`callout_gap` and `last_in_flow` in
`src/docx/body.rs`; every harness row unchanged), so that the bar runs along the padding but
beside another callout, a bordered paragraph or a table (design.md exception 23, rewritten with
Word's rule; case-n and case-n2 to be read again in Word, below). C20 stands (Word fills quoted
code from 9.40 pt left of the text, where HTML's box starts; exception 7), C15's band is the
line's (exception 6), C14 and C30 are confirmed, and C19 waited, Cambria Math the fallback, until
case-m was read with NCM installed nowhere and with Cambria Math. Word's second reading
(2026-11-27, docx-validation.md's "Second reading") puts every callout bar end beside a
paragraph, heading, caption, code or rule within 0.23 pt of the PDF's and of HTML's after c (a
nested callout's inner bar one padding past theirs, as exception 23 says, its outer bar stopping
where the inner one starts) and finds Word drawing writer's equations in Cambria Math, pixel for
pixel as when Cambria Math is named (Word's own OMML layout leaves a display equation 5.5 pt
and a sum with limits 8.1 pt taller across than the PDF and HTML under either name). Acting on
it, C19 is settled: `m:mathFont` keeps `fonts.math`, with no Cambria Math exception (design.md
§0.4, exceptions 5, 23 and 24 and docx-output.md §4.7 and §6.4 carry the readings; no code,
snapshot or harness row changed). Not read: a Word with NCM installed. Left on: LaTeX (C28),
tables in items and `Compact`'s cell role (T114), footnotes (T115), keep rules beyond C26
(T117).

| | |
|---|---|
| Milestone | M9 |
| Size | L |
| Depends on | T103, T112 |
| Parallel-safe with | nothing: the only task of wave 33 |
| Files you own | Layer 0: `src/design/defaults/code.toml`, `callout.toml`, `styles.toml` (the code, callout and equation styles), `mod.rs` (`CODE`, `CALLOUTS`, `MATH_FONT` in `APPLIED`), `src/design/elements.rs`, `assets/typst/writer-doc/writer-defaults.json`; the theme: `assets/typst/writer-doc/writer.tmTheme` (new), `src/syntax.rs` (new), `assets/licenses/inspired-github.txt` (new) and `README.md`, `src/html/highlight.rs`, `src/theme/mod.rs`; the PDF: `assets/typst/writer-doc/lib.typ` (`code-frame`, `code-layout`, `listing-line`), `callout.typ`, `cells.typ`, `src/typst/emit.rs`, `src/typst/frontend/calls.rs`, `src/typst/render.rs`; Word: `src/docx/code.rs` (new), `body.rs`, `design.rs`, `math.rs`, `mod.rs`, `reference.rs`, `styles.rs`, `assets/docx/styles.xml`, `assets/docx/settings.xml`; HTML: `src/html/design.rs`, `styles.rs`, `webfonts.rs`, `math.rs`, `emit.rs`, `context.rs`, `document.rs`, `src/pipeline/html.rs`, `src/markdown/mod.rs`, `src/ir.rs`, the default theme's `theme.css`, `notebook.css`, `print.css`, `theme.toml` and `README.md`; math font: `assets/vendor/new-computer-modern-math/` (new, replacing `latin-modern-math/`), `assets/vendor/VERSIONS.toml`, `scripts/vendor.sh`, `scripts/release-notices.py`, `src/config.rs` (`mathml_font`'s doc); `src/check/targets.rs`, `src/lib.rs`; the harness: `scripts/xfmt/run.py`, `tests/xfmt/` (case-l to case-o, case-n2, case-o2, the p7 and case-d tables); tests: `tests/design_formats.rs`, `docx_code.rs`, `html_code.rs`, `typst_code.rs` (new), `tests/palette_literals.rs`, `tests/guide.rs` and the tests and snapshots that change; docs: design.md §0.3, §0.4, §1.1, §2.2, §6, §7.1, §8.7, §8.8, R13's D27–D29, `docs/guide/configuration.md`, the specs `docx-output.md`, `html-output.md`, `typst-dialect.md`, `vendored-assets.md`, `math.md`, `notebook-mapping.md`, `config.md`, `docs/dev/xfmt-harness.md`, `PLAN.md`, `.github/workflows/ci.yml` |

## Goal
Code blocks, inline code, math, callouts and notebook cells take sizes, fonts, colours and
spacing from the built-in design in all three formats: one syntax theme for HTML, the PDF and
Word; one paragraph per code line in Word, so a highlighted line is a full-width bar; line
numbers that do not shrink a listing; one callout palette (T111's tokens); and a math font that
follows the new key `fonts.math` (R13 §3.4 M7) in the PDF, Word and HTML's `mathml` and `image`
modes.

## Read first
- `docs/spec/design.md` §0.4 (exceptions 5, KaTeX, and 16, syntax tokenisation)
- `docs/research/R13-single-source-defaults.md` §2.5 (inventory), §3.4 M7, §4.3 (rows Code,
  Callout, Math), §5
- T109's style keys `indent`, `border`, `fill` and `padding`, which code blocks and callouts use

## API to implement
Set at hand-off: the `[design.code]` and `[design.callout]` keys of R13 §4.2, and `fonts.math`.

## Steps
1. Add the defaults and switch their bits on.
2. Word: one paragraph per code line; line numbers and the highlight bar per paragraph.
3. One `.tmTheme` for the three formats at `assets/typst/writer-doc/writer.tmTheme`: the PDF
   reads it from the package (served by `embedded_dir`, `src/typst/package.rs:187-202`), HTML and
   Word through `vendor::get_str` (`src/vendor.rs` embeds `typst/**/*`). Add a new alias map in
   `raw_block` with the aliases of `src/html/highlight.rs:46-52`.
4. Math font and size per mode.
5. Remove the duplicated values from `theme.css`, `notebook.css`, the package and `styles.xml`.
6. Accept the snapshots after reading them.

## Acceptance criteria
1. R12 §8's code rows: Word (u) ↔ PDF within 0.3 pt, HTML within 0.3 pt after c (T102's
   harness).
2. Callout colours are equal in all three.
3. Line numbers no longer shrink a listing in the PDF; a highlighted line is a full-width bar in
   Word.
4. The math font follows `fonts.math` in the PDF, Word and HTML's `mathml` and `image` modes.
5. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- KaTeX's own fonts and the two syntax sets' grammars (design.md §0.4, exceptions 5 and 16).
- Tables (T114).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Hints (verified)
- `src/docx/body.rs` at main: `SCOPE_TOKENS` (:25-63, entries :26-62) maps scopes to pandoc's
  token styles;
  `code_block` (:590) writes one `Source Code` or `Cell Output` paragraph for the whole block
  (:613-623); `code_lines` (:683) separates lines with `<w:br/>` (:689) and shades a highlighted
  line with `FFF3BF` (:693).
- `lib.typ` at main: `listing-raw` (:574), `listing-grid` (:610), `listing` (:645); the raw
  font in `layout` (:457).
- `src/html/highlight.rs:17-18`: `SYNTAXES` is two-face's `extra_newlines`; `resolve_syntax`
  (:36-57) holds the aliases at :46-52 (`console`/`shell` → `bash` and others). Typst's `RAW_SYNTAXES` is `extra_no_newlines`
  (typst-library 0.15.1 `src/text/raw.rs:1063-1064`). `src/typst/emit.rs` `raw_block`
  (:723-747) passes the language name through unmapped.
- `src/html/math.rs:143-146` scales an equation image by 12/11; `src/typst/render.rs:13-16`
  is the equation prelude and `equation` is :55-73; `src/html/document.rs:415-433` writes the
  MathML font stack.
- `assets/docx/settings.xml` names `Cambria Math` in `m:mathFont`.
- `styles.xml` at main: `Source Code` :45, `Verbatim Char` :49, tokens :55-85, `Callout` and
  kinds :86-91, `Callout Title` :92, `Equation` :93, `Cell Prompt` :95, `Cell Output` :96,
  `Code Line Number` :97.
- `cells.typ` has no colour literal at main.

## From T111 (2026-11-26)
- The callout title's colour (`callout.typ:39`, the edge colour; Word's Callout Title and HTML's title keep the text colour) and the PDF's plain code block fill (none; a `listing` with line numbers or highlighted lines already takes `colors.code_bg`, `lib.typ:697`) are left here, with the callout fills and the syntax colours.

## From T112 (2026-11-26)
- C4 gives a block after a list item's text S above it in every format (Typst's `set par(spacing: S)` in tight lists, the item text's paragraph end, HTML's `li>:is(pre,blockquote,dl,table,figure,div)` margin-top S, Word's max(S, before)); refine it for code blocks and callouts in items here. Callout edges should take D26's border box (text at indent + width + gap: `design.typ`'s `style-box`, `src/docx/design.rs`'s `paragraph_border`), as Block Text and every other bordered style (a design's divs or Abstract) do since T112.
- A code block or a callout that ends a list item: the PDF carries the space below a rule, a figure, a div or a quote out of the item (`below` and `carried` in `lib.typ`'s `block-layout`, design.md §0.4 M4), not a code block's or a callout's. T112's review probe `- A\n  ```\n  code\n  ```\n- B` (tight): item text → code Word 23.06, PDF 18.38, HTML 24.69; code → next item Word 22.90, PDF 18.80, HTML 36.36.
- Since T112's review Word insets a code paragraph in a quote, a definition, a div or a callout by the container's text (the callouts snapshot's `SourceCode` gained `w:ind` left 240), as HTML and the PDF put it.
- A `::: note` callout after a rule disagrees across formats (T112 round 3's scratch probe,
  not fixed). T112 gives a quote's first or last heading or rule `Block Text`'s space in Word
  (`quote_edge` in `src/docx/body.rs`) and carries an item's first and last block's space out
  in the PDF (`above`, `below`, `carried` in `lib.typ`); a callout gets neither yet.

## Before hand-off
- T103's code and equation readings in.
- The coordinator prototypes the per-line code paragraphs and the shared `.tmTheme` and
  measures. Only files under the folders `src/vendor.rs` includes are shipped, so the theme's
  path stays under `assets/typst/writer-doc/` unless the coordinator adds an include.
