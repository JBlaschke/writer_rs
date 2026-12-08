# T111 — Links and the colour palette

**Status: done (branch `claude/m9-defaults`, 2026-11-26).** Decided by the owner (R13 D20–D23,
signed 2026-11-26) and the coordinator: `PALETTE` and `LINKS` are in `APPLIED`; with `[design.links]
underline` links and resolved cross-references are in `colors.link` with a solid, continuous
underline at the font's post-table thickness and position, and unresolved references and citations
in `colors.error` with the same line, in Word, HTML (screen and print) and the PDF; contents entries
keep the text colour without a line, as do links and references a heading repeats in the contents (a
`writer-in-contents` state in the package, `.toc .unresolved` in HTML); footnote markers, the title
block's email and furniture links keep their look; code in a Word link keeps the link's colour and
line as run properties; LaTeX takes the colours only (`writererror`, hyperref's `filecolor` and
`runcolor`, the callout colours, no literal `\colorlet`; contents entries and footnote marks in
`writertext`); `print_url` (D11) writes no rule when false. HTML's link colours and exceptions are
always built-in rules, only the line following the layer of `links.underline`, and the theme keeps
colour-only `a` and `.toc a` fallbacks for links outside the document. Word's `styles.xml` names no
palette colour: a (style, path, attribute) → token table in `src/docx/design.rs` writes them,
borders always, an undeclared design's styles taking layer 0's. Typst gains `writer-unresolved`,
which the frontend reads back as the placeholder `Span`. Measured at 11 pt Libertinus Serif: the
PDF's underline is 0.44 pt thick, top 0.638 pt and centre 0.858 pt below the baseline; Chrome 158's
printed line is 0.75 pt thick, top 0.75 pt and centre 1.125 pt below it (+0.31 pt thickness, +0.27
pt centre), so HTML writes em values from the post metrics rather than `from-font` (design.md §0.4
exception 17); Word's placement is unmeasured. Two edge cases stay: Word draws math inside a link in
the text colour (OMML or a rendition) where the PDF fills it in the link colour, and LaTeX's
footnote mark is always `writertext` where HTML and the PDF inherit the colour around it.
`colors.accent` has no layer-0 carrier outside HTML's hover and focus rules. Tests:
`tests/design_links.rs` (case-b colours, links and references, unresolved marks, LaTeX colours,
contents entries with links and references in headings, the email under a user's `underline`, code
links, math renditions' text colour, callout and listing colours, `underline = false`, `print_url`),
`tests/typst_math_pipeline.rs` (renditions' fill) and `tests/palette_literals.rs` (the hex scan with
its allowlist).

**Stay list** (design.md §0.4, "Colour literals that stay"): the syntax token styles (T113); the
callout fills and titles (Word's `Callout*` `w:fill`; `callout.typ`'s `lighten(94%)` tint and
kind-coloured title; LaTeX's `!5!white` back colour and `coltitle=white`; T113); the 16 ANSI
colours; HTML's dark-mode tokens; serve mode's UI colours; KaTeX's `currentColor`; `currentColor`
and Word's `auto` as fallbacks; `resolve.rs`'s black furniture-rule fallback (T116); `print.css`'s
`transparent` (T113); `template.typ:36`. Handed on: Typst's thematic break stroke (T112), Typst's
table strokes (T114), footnote separator lines (T115), the callout title's colour and the PDF's code
block fill (T113).

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T110 (and decision D11) |
| Parallel-safe with | nothing: the only task of wave 31 |
| Files you own | `src/design/defaults/mod.rs` (`APPLIED`), `assets/typst/writer-doc/writer-defaults.json`, `src/design/metrics.toml` and `metrics.rs` (underline metrics), `assets/docx/styles.xml`, `src/docx/{design,body,inline}.rs`, `src/docx/validate.rs` (`XmlNode` derives `PartialEq` for `design.rs`'s `preserved`), `src/html/{design,styles}.rs`, `assets/themes/default/styles/{theme,print}.css` and `README.md`, `assets/typst/writer-doc/{callout,design,lib}.typ`, `src/typst/{emit,render}.rs`, `src/typst/frontend/{calls,literals}.rs`, `assets/latex/writer-template.tex`, `src/latex/{design,preamble,emit}.rs`, `src/latex/emit/{block,inline}.rs`, `tests/{design_links,palette_literals}.rs` (new), `tests/{default_theme,docx_snapshots,guide,html_design,latex_snapshots,theme_tokens,typst_math_pipeline}.rs`, the snapshots that change, and the docs (design.md, R13, the guide, html/docx/typst/latex specs) |

## Goal
Every element names a colour token of one palette: text, muted, accent, link, border, code_bg,
highlight, error, background and callout.{note, tip, important, warning, caution, other} (R13
§3.4 M8, §4.2). The colours written as literals in Word's styles, the package and the callout
module become the design's. Links and cross-references are coloured and underlined in all three
formats (`[design.links]`), and printed HTML adds URLs after links only if D11 says so.

## Read first
- `docs/spec/design.md` §0.4
- `docs/research/R13-single-source-defaults.md` §2.7 (links and references), §3.4 M8, §4.2,
  §4.3 (rows colors, Links)

## API to implement
None beyond the keys of R13 §4.2: `colors.border`, `code_bg`, `highlight`, `error`,
`colors.callout.{note, tip, important, warning, caution, other}`, and `[design.links]`
`underline`, `print_url`.

## Steps
1. Add the keys and defaults; switch their bits on.
2. Replace each literal with its token, from the coordinator's list.
3. Links and references in all three; unresolved references in the error colour.
4. Accept the snapshots after reading them.

## Acceptance criteria
1. No colour literal is left in `styles.xml` (outside the syntax token styles, :55-85, which
   T113 replaces), `lib.typ` or `callout.typ`, except the literals on the coordinator's list in
   "Before hand-off".
2. `tests/xfmt/case-b.md`'s muted and accent colours reach all three formats.
3. Links and cross-references are coloured and underlined in all three; unresolved references
   are red in all three.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- `cells.typ`: it holds no colour or other presentational literal at main (it writes the input
  and each output after a `parbreak()`), so it has no colour to move.
- Dark mode (design.md §0.4, exception 2); syntax colours (T113).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Hints (verified)
- `styles.xml` at main holds `0F4761` 12 times, `59636E` 6, `1F2328` 5, `D0D7DE` and `8C959F` 3
  each, `F6F8FA` and `0969DA` 2 each, besides the token colours of :55-85 and the callout fills
  of :86-92 (`DDF4FF` and others).
- `callout.typ:23` defines `callout`; its palette is :24-28 (`#2867a2`, `#307445`, `#7950a0`,
  `#926500`, `#b33131`) and the fallback `#62676c` is :29. `theme.css:17-22` has another
  callout palette.
- `lib.typ` at main: `listing-grid` (:610) uses `#666666` (:618), `#fff1b8` (:627) and
  `#f7f7f7` (:631); `design-layout` (:433-438) colours links only when the design sets
  `colors.link`.
- `theme.css` at main: links :87-94, unresolved references :292-296. `print.css:7` prints the
  URL after each `http` link.
- The theme's palette tokens are `theme.css:14-24` (border to error background) and the print
  copy `print.css:20-30`. Under D16 the theme's tokens still win over the built-in values, so
  they go once the design carries the palette.

## Wave 26's results (coordinator, 2026-11-22)

- T105 added the palette keys and `colors.callout` to the schema and to layer 0
  (`src/design/defaults/colors.toml`), so step 1 only switches `PALETTE` and `LINKS` on.
- R13 gives no value for the link underline's thickness; settle it with the owner before
  hand-off.

## Before hand-off
- D11 decided (URLs printed after links in HTML print; proposed: no).
- The coordinator lists every colour literal with its token, and the literals that stay (for
  T121's allowlist).
- `tests/xfmt/case-b.md` is committed (T108's "Before hand-off").
