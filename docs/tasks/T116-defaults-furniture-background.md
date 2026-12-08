# T116 — Furniture, page numbers and page background

**Status: done (branch `claude/m9-defaults`, 2026-11-29).** Built as the owner's D6 and D37–D42
and the coordinator's C58–C67 set it out (design.md §0.4, T116's paragraph): layer 0's footer
slot, the page number (`{page}`, centred, 0.75em, `colors.muted`, page 1 included), and the
`Header` and `Footer` styles under the new `PAGE_NUMBERS` bit, drawn by the PDF, Word and printed
HTML; an unset offset at half of that side's margin in all three (`Page::offsets`, `lib.typ`'s
`furniture-slot`; both stay `null` in the Design); a user's non-empty slot replacing layer 0's
whole, with the document keys `{title}`, `{subtitle}`, `{author}`, `{date}` and `{meta.KEY}`
filled once in Rust (`src/design/document_keys.rs`); the lines in the `Header` or `Footer` style's
font and line height in all three (C63); the PDF's furniture in the page's `header` and `footer`,
tagged as pagination artifacts (C58); HTML's margin boxes from the offset less or plus c, the far
margin from the tallest column and the rule's padding 0.3em − c − w/2 (C59); screen HTML without
the built-in number (D40) and printed HTML's page colour across the sheet (C60); Word's page
colour as a 1×1 PNG behind every page (C61) and its rule's `w:space` from the size (C62); `writer
check`'s `design-furniture-overflow` (D41, exception 37) and `design-furniture-key` (C67); LaTeX's
article-class number kept (C65, exception 38). Measured with `scripts/xfmt/run.py` (39 documents,
4 checks outside tolerance, all as expected; the eight page-number faults of p5, p6, p10, case-c,
case-n2 and case-q are gone), Word model / PDF / print: the page number's baseline 800.44 / 800.46
/ 800.25 under 25 mm margins, 824.52 / 824.49 / 824.25 on p1–p10 and 821.74 / 821.72 / 822.00 on
case-z's 1 cm margin; case-x's header 43.83 / 43.85 / 43.50 and its two footer lines 793.94 /
793.94 / 794.25 and 807.54 / 807.54 / 807.75; case-x2's rule centre 54.86 / 54.92 (model / PDF);
case-x3's image-led header 80.68 / 80.70 / 81.00. The page colour is recorded in
docs/dev/xfmt-harness.md ("Page background (T116)"): the PDF and printed HTML fill every pixel of
an A4 page at 72 dpi but text, margins included, and Word's DOCX carries the colour picture in
each header part. Review fixes (2026-11-29): Word's tab between a slot's columns takes the line's
run properties; a user's slot replaces layer 0's whole whatever order earlier layers set its
variants in; the harness finds a rule on its slot's half of the page; `lib.typ` leaves a
template's own header and footer at Typst's default ascent and descent and an undeclared header
alone; `{meta.KEY}` reads the frontend's own fields (keywords, description, lang, abstract); a
built-in footer trimmed by an empty variant stays off screen; screen and fixed furniture take the
style's font and line height. case-x4 added (40 documents, 7 checks outside tolerance, all as
expected: its three header-rule rows, exception 18), Word model / PDF / print: header lines 43.50
/ 43.48 / 43.50 and 57.90 / 57.88 / 57.75, footer lines 779.09 / 779.12 / 779.25, 790.30 / 790.32
/ 790.50 and 801.50 / 801.52 / 801.75; footer rule 770.58 / 770.76 and header rule 66.51 / 66.93
(model / PDF). D43's Word reading (2026-11-29; docs/dev/docx-validation.md, "T116 Word record";
design.md §0.4) agreed with Word's model within 0.22 pt; its two DOCX differences followed: a slot
with a right column writes every line flush left (case-x4's HL2 was centred), and the furniture
rules' 1.55 pt overhang at each end is exception 22, modelled in `scripts/xfmt/word.py`. Screen
HTML's grid followed (`.w-furniture-lines:has(~.w-furniture-right)`), so a slot's lines are flush
left beside a right column in every format (§9.1). Open: the next Word stage (case-x4's HL2,
examples/letter, case-x2 through t116/variant.py `ruleind 31`, Word's PDF export of the page
colour, case-z's and case-x's page 3); R13 row 5.28's own probe (case-x2 stands in); the literals
for T121 (its "From T116"); the release note for the next `docs/release/NOTES-*.md`: "The default
theme's print.css no longer sets a page number: the design's built-in footer prints it on every
page, the first included, as in the PDF and Word, and screen HTML shows none. A child theme that
copied the old two @page rules keeps its own number, unnumbered first page included."

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T115 (and decision D6) |
| Parallel-safe with | nothing: the only task of wave 36 |
| Files you own | the default page-number slot in `src/design/defaults/page.toml` and its bit in `APPLIED`; `src/html/design.rs` (`furniture_html`, `furniture_css`, `background_css`); `assets/themes/default/styles/print.css:1-2`; `lib.typ`'s `furniture-background`; `src/docx/furniture.rs`; `src/docx/design.rs` (header and footer offsets); the snapshots that change |

## Goal
Every format numbers pages the same way by default (D6), puts headers and footers at the same
offsets, and fills the page with `colors.background`. In Word the background is a page-sized
picture behind the text, through the existing background-image path, not `w:background`
(R13 §3.4 M8).

## Read first
- `docs/spec/design.md` §0.4, §9 (page furniture; §9.6 page background)
- `docs/research/R13-single-source-defaults.md` §2.8 (rows 5.20–5.22, 5.28, 5.31), §3.4 M8,
  §4.3 (row Page)

## API to implement
None beyond the built-in slot: the page number uses the slot keys of design.md §4.

## Steps
1. Add the default page-number slot and switch its bit on.
2. One header and footer offset rule in the three formats.
3. Word: the background colour as a 1 × 1 PNG stretched behind the text.
4. Remove the duplicated page-number rules from `print.css`.
5. Accept the snapshots after reading them.

## Acceptance criteria
1. Page-number baselines: Word (u) ↔ PDF within 0.3 pt; printed HTML within 0.5 pt (T102's
   harness).
2. A 12 mm `header_offset` gives the same page-2 baseline in Word (u) and the PDF within 0.3 pt.
3. `colors.background` fills the page in all three.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- Dark mode (design.md §0.4, exception 2).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Hints (verified)
- `print.css` at main: `@page` A4, `20mm 18mm`, a bottom-centre page counter in 9 pt
  `system-ui` (:1); none on the first page (:2).
- `lib.typ` at main: `furniture-background` (:342); without an offset, the header sits at
  `margin.top * 0.3` and the footer at `margin.bottom * 0.3`, in 0.75em when the slot has no
  size (:376-393).
- `src/docx/design.rs:442-443`: header and footer offsets default to 720 twips.
- `src/docx/furniture.rs` at main: `generate` (:42), `background_run` (:506), `with_anchor`
  (:581), `AnchoredDrawing` (:609-634; `relativeHeight="0"` and `behindDoc="1"`, relative to
  the page).
- `src/html/design.rs` at main: `furniture_html` (:400), `furniture_css` (:536),
  `background_css` (:654).

## Wave 26's results (coordinator, 2026-11-22)

- T105 put `page.header_offset`, `page.footer_offset` and `page.print` in `PAGE_NUMBERS` with
  the footer slot and the Header and Footer styles: only the furniture code reads them.
- When `PAGE_NUMBERS` is applied, a user's footer that sets `lines` but no `align` inherits
  layer 0's `center`; an explicitly empty `[page.footer]` still clears it. D6 settles this.
- T102 re-measured the HTML furniture rows; R13 §2.8 gives the 0.5.0 PDF values. The Word
  values of 5.20, 5.21, 5.28 and 5.31 still use the old line rule, because T102's Word model
  reads no headers or footers. Row 5.31's HTML value is 0.27 mm off with a recreated logo.png.
- In printed HTML the footer's page number is 9 pt at 831.00 pt; the PDF's is 11 pt at
  832.73 pt (T102, p5 and p6).

## From T114 (2026-11-28)
- Word ends a page's body above a footer that reaches over the bottom margin. p10
  (`tests/xfmt/r12-vocab`) has a 1 cm bottom margin and the default 720-twip footer offset, so
  its 9 pt page-number line (12.18 pt high) has its top at 793.72 pt, 19.8 pt above the
  margin's 813.54; the PDF's page number sits inside the margin (832.73). T114's Word reading
  (docs/dev/docx-validation.md, "T114 Word record") found Word moving p10's Figure 1 to page 2
  where the PDF and the harness's Word model keep it on page 1: its caption no longer fits above
  the footer and the picture follows it by `Captioned Figure`'s `keepNext` (checked from the
  DOCX: the lines after it move 94.72 pt in the model's terms, Word's 94.64). One offset rule
  that keeps the footer inside the bottom margin, as the PDF's is, puts the figure back;
  `scripts/xfmt/word.py` models no footer (docs/dev/xfmt-harness.md), so a footer that still
  reaches over the margin needs the model's page bottom moved up with it.

## From T115 (2026-11-28)
- A page's notes end on the bottom margin in the PDF and Word: case-t's last note baseline is 763.96 pt in the PDF and 763.98 in the Word model, its separator's rule 583.02 / 582.73 (`tests/xfmt/case-t.md`). Word stacks its notes above the footer's area only where the footer reaches over the margin, as p10's does (T114's note above); a furniture change that moves the body's bottom moves the notes with it in Word, not in the PDF.
- Word's separator is 33 % of the first section's text (or column) width (`footnotes::separator`, design.md exception 32): a later section with other margins, columns or orientation keeps it. Typst draws it per page from that page's column.

## Before hand-off
- D6 decided (is page 1 numbered).
- The coordinator prototypes the background picture and recomputes rows 5.20–5.22, 5.28 and
  5.31.
