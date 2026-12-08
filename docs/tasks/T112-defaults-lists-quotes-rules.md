# T112 — Lists, block quotes, rules and definitions

**Status: done (branch `claude/m9-defaults`, 2026-11-26).** Decided by the owner (R13 D24–D26,
signed 2026-11-26) and the coordinator (C1–C11, design.md §0.4): `LISTS` and `QUOTES` are in
`APPLIED`. Layer 0's `[design.lists]` (S 0.25em, I 2.75em, G 0.75em, bullets • ◦ ‣ cycling over
every level, in the body font) gives each format the same list: items S apart in a tight list and
P in a loose one, a nested list S from its parent's text and from the next item, the text I per
level and the marker right-aligned G before it. Word writes the levels from the design
(`numbering.rs`, no level `w:rPr`), a `List Item` style from `tight_spacing` (`writer check` warns
when a design declares its spaces) and direct spacing and indents for lists in quotes, definitions
and divs; HTML's lists, quotes, definitions and rules are the design's (`theme.css` lost its
rules); the package's `list`, `enum`, `terms` (native, tags kept), `quote` and `writer-rule()`. A
task's box replaces the bullet (D25). Bordered styles put the text at indent + width + gap in
every format (D26), which moves bordered divs. Measured at layer 0 (`tests/xfmt` case-e, case-f
and p7; debug and release builds agree): every list, quote, definition and rule row within
0.3 pt, Word model to PDF and HTML after c (paragraph → list 30.26 / 30.25 / 30.25, item → item
20.36 / 20.35 / 20.34, paragraph → rule → paragraph 62.36 / 62.35 / 62.34); text at 30.25 and
60.50 pt per level with the marker's right edge 8.25 pt before it in the PDF
(`tests/typst_lists.rs`) and at 30.25 / 60.49 and 22.00 / 52.24 pt in HTML (DevTools,
`scripts/xfmt/probes/lists`). Word for Mac 16.115.2 read it on 2026-11-26 (docx-validation.md's
T112 Word record): every row within 0.16 pt of the model and every text start and marker within
0.15 pt, with two flags: left borders stand 1.25–1.40 pt further out than `w:space` puts them,
and the quote's border jogs to each list item's and nested quote's own indent. Read again after
round 2 (the record's Round 2): every row of case-e, case-f, case-h and both probes within 0.16 pt
of the model (case-h's rows within 0.17 pt of the PDF and HTML after c), the quote's bar 0.34 to
0.44 pt off HTML's and the PDF's (the nested quote's 0.49 to 0.59), and right borders 1.44 pt
out against the left's 1.41, so `WORD_BORDER_OFFSET` predicts both sides within 0.15 pt; the
rule starts 1.36 pt left of the margin. Left on: keeping an item together (T117), quotes in
footnotes (T115), code and tables in items and `Compact`'s cell role (T113, T114), LaTeX (C6).

| | |
|---|---|
| Milestone | M9 |
| Size | M |
| Depends on | T103, T111 (and decision D17) |
| Parallel-safe with | nothing: the only task of wave 32 |
| Files you own | `src/design/defaults/lists.toml`, `styles.toml` (Definition Term) and `mod.rs`; `src/design/elements.rs` (non-empty `bullets`); `assets/typst/writer-doc/writer-defaults.json`, `lib.typ` (list, enum, terms, quote, `writer-rule`, task items) and `design.typ` (`style-box`, D26); `src/typst/emit.rs` (`first_blocks`, `#writer-rule()`), `src/typst/frontend/calls.rs` and `literals.rs` (`writer-rule` read back); `assets/docx/numbering.xml`, `assets/docx/styles.xml`, `src/docx/numbering.rs`, `mod.rs`, `design.rs`, `styles.rs` and `body.rs`; `src/html/design.rs`; `assets/themes/default/styles/theme.css` and its README; `src/check/design.rs` and `targets.rs` (`design-list-item-spaces`); `scripts/xfmt/run.py`, `word.py` and `probes/lists/`; `tests/xfmt/case-e.*`, `case-f.*`, `xfmt.toml` and `expected/`; `tests/docx_lists.rs` and `tests/typst_lists.rs` (new), `docx_div_spacing.rs`, `docx_snapshots.rs`, `docx_package.rs`, `html_design.rs`, `design_styles.rs`, `design_config.rs`, `guide.rs`; the docs listed in design.md §0.4; the snapshots that change |

## Goal
Lists, block quotes, definition lists and horizontal rules follow R13 §3.4's models M4 (tight
lists) and M11 (list geometry) in all three formats: items S apart (D17), a list block with
before 0 and after P like a paragraph, a nested list S from its parent's text and from the next
item, the text I per level from the parent's text and the marker G before it, right-aligned,
with the same bullet glyphs. Tight list items take a list-item style of their own: `Compact`
keeps the table's y inset, which R12's `cell-inset` reads (R13 §3.4 M4 and M10), so it cannot
also carry the items' before 0 and after S. R12's `space_div` takes the new style's spaces for
tight items in a div.

## Read first
- `docs/spec/design.md` §0.4, §8.7 (the vocabulary, `Compact`)
- `docs/research/R13-single-source-defaults.md` §2.4 (inventory), §3.3 (row Tight list item),
  §3.4 M4 and M11, §4.3 (rows Lists, Block quote, Rule, Definition)
- T109's style keys `indent`, `border`, `fill` and `padding`, which the block quote and the rule
  use

## API to implement
Set at hand-off. The keys of `[design.lists]` are R13 §4.2's; D17 decides the list-item style's
name and values.

## Steps
1. Add the defaults and switch their bits on.
2. Typst: `list` and `enum` spacing, indent, body indent and marker box (M11); remove the
   blank line before a nested list. A tight list's P below is R12's `set block(below: P)`;
   Typst also puts a weak, attached `v(S)` before a tight list (see Hints): check the
   paragraph-to-list space against R12's T98 criterion 5.
3. Word: the item style (in `paragraph_style` and in `space_div` for items in a div),
   `numbering.xml`'s indents and right-aligned numbers written from the design by
   `src/docx/numbering.rs`, and a direct after = P on the last item of a top-level list.
   Update `tight_list_items_in_a_div_keep_compact_spacing` to the new style.
4. HTML: the M4 and M11 rules; remove the duplicated values from `theme.css`.
5. Accept the snapshots after reading them.

## Acceptance criteria
1. R12 §8's list and quote rows: Word (u) ↔ PDF within 0.3 pt, HTML within 0.3 pt after c
   (T102's harness).
2. The indent per level is equal in all three within 0.5 pt, and the bullet glyphs are the
   same.
3. Word's XML is as M4 and M11 state (exact): the item's before and after, the last item's
   direct after, `w:ind` left and hanging, `lvlJc` right.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.

## Out of scope
- `Compact`'s table-cell role and the cell inset (T114).
- Code blocks and callouts (T113).
- LaTeX, unless the coordinator adds it at hand-off (T120 maps only T108's domains).

## Review fixes (2026-11-26)
The review's findings, fixed before hand-off (design.md §0.4; tests in `tests/typst_lists.rs`,
`tests/docx_lists.rs`, `tests/html_design.rs` and `tests/default_theme.rs`; harness probe (g),
`tests/xfmt/case-g.md`, and probe (f)'s two new definition lists):
- An empty task item (`- [ ] `) no longer stops the PDF.
- A tight list in a loose item ends P above the next item, the item's next block or what
  follows the list (Word: `ListFrame.tight`; HTML: `li:has(>p)>:is(ul,ol)`).
- A one-item definition list's description keeps P between its paragraphs in the PDF
  (`show terms: set par(spacing: P)`).
- Ordered task lists: the box replaces the number, the other items keep their ordinals (Typst
  `show enum`; Word a new `w:num` with `startOverride`); a task list's plain items keep their
  bullets in HTML (`.task-list > .task-list-item`, the built-in `.task-list-item`).
- Bullets cycle by depth in the PDF when a design repeats a glyph (each level's box carries
  its level).
- The PDF carries the space below an item's last block (a rule, a figure, a div, a quote, a
  nested list's last item) out of the item (`below-mark`, `carried` in `lib.typ`).
- Where P is below S, a tight list's last item is P above what follows in Word and the PDF.
- `marker_gap` 0: Word's task tab is 1 twip before the text (design.md §0.4, D25).
- Word insets a term, a description, a rule or code in a quote, definition or div by the
  container's text (exception 7's residual: no quote bar beside them; a table keeps `tblInd`
  0, T114).
- The style showcase's list paragraphs say `List Item`; doc fixes in docx-output.md §4.5 and
  §7.4, design.md M11 and D25, `docs/dev/docx-validation.md`.

## Review fixes, round 2 (2026-11-26)
After Word was read (`docs/dev/word-record/t112/readings.json`, `docs/dev/docx-validation.md`),
fixed before hand-off (design.md §0.4; tests in `tests/docx_lists.rs`, `tests/typst_lists.rs` and
`src/docx/design.rs`; harness probe (h), `tests/xfmt/case-h.md`):
- Word's left and right borders: `w:space` is the gap less `WORD_BORDER_OFFSET` (1.4 pt, the
  median of the 20 bordered lines read) in whole points, 0 to 31; top and bottom keep the gap.
  Layer 0's quote: `w:space` 12 (was 14), the stroke about 0.36 pt off HTML's and the PDF's
  (was 1.64). Read again in Word, right borders stand 1.44 pt out and left ones 1.41. The
  rule's top border starting 1.24 to 1.36 pt left of the margin is recorded as exception 22,
  not fixed.
- The quote's bar in Word (exception 7): a term, a description, code, a heading or a custom
  style in a quote, with no border of its own, carries `Block Text`'s left border directly;
  beside a list, a nested quote or a description the bar steps in, beside a rule it breaks.
- A loose list of one item is `#list(tight: false)[..]` / `#enum(tight: false, start: N)[..]`
  in the Typst source, so its paragraphs are P apart in the PDF (they were S).
- A paragraph after a rule whose space before is larger than the rule's space after (a
  heading) gives up the rule's exact line in Word: 89.85 pt from a paragraph across a rule to
  a heading, against the PDF's 89.84 and HTML's 89.83 after c (Word's model read 90.85).
- Every list item ends its line in the Typst source: an empty task item followed by another
  item was written `- ☐ - ☒ DONE`, one item.
- A loose list in a tight item: its paragraphs are body paragraphs in Word (`LooseList`; they
  took `List Item`, 9.9 pt short), and the PDF carries P below it to the next outer item (it
  gave S, 9.9 pt short).
- The PDF sets both task boxes in one font: the design's mono font, else DejaVu Sans Mono (☒
  came from New Computer Modern Math).

## Review fixes, round 3 (2026-11-26)
The second review's findings, fixed before Word's second reading, which used a binary with
these fixes but did not read probes (i) to (k): their Word rows are Word's model's (design.md
§0.4; tests in
`tests/docx_div_spacing.rs`, `tests/docx_lists.rs` and `tests/typst_lists.rs`; harness probes
(i), (j) and (k), `tests/xfmt/case-i.md` to `case-k.md`, every row within 0.3 pt, Word's model
to PDF and HTML after c):
- A rule before a block quote or design div whose space before is larger than the rule's space
  after no longer breaks the div's inner spacing in Word: the paragraph keeps its direct
  `w:before` and stays one of the div's paragraphs (`record_div_paragraph`, `space_div`), and a
  rule inside such a div reads the div's inner space before (`div_before`). Under a 30 pt quote
  or div, its second paragraph is 30.26 below its first (Word's model read 47.61).
- A heading or a rule that is a quote's first or last block takes `Block Text`'s space before or
  after as direct spacing in Word, a rule's after less its exact line (233 twips at layer 0),
  as HTML and the PDF drop the child's own at the quote's edges: rule first or last 53.01 /
  53.00 / 52.99 (Word's model read 62.36), `Heading 1` first 38.75 / 38.74 / 38.74 (67.10),
  last 29.77 / 29.79 / 29.77 (30.47).
- The PDF carries an item's first block's space above (a heading's, `Heading N Unlisted`'s
  when not outlined, a rule's, a div's, a figure's, a quote's, a nested list's first item's)
  out of the item, as it carried its last block's below: a `Heading 1` that starts an item
  67.10 / 67.09 / 67.09 (the PDF had 38.74), a rule 62.36 / 62.35 / 62.34 (53.00).
  `writer-rule` and `writer-div` start with an `above-mark`.
- Nested bullets cycle in the PDF when only an item's last block carries a space and no join
  needs one (a list shown as it is hands the next bullet on); an `#enum` written in code with a
  rule in an item no longer stops the PDF (an item without a `number`).
- An item's first paragraph is escaped as a line start: `- \- x`, `- \= x`, `- \+ x`,
  `- 1\. x` and `- / x: y` stay text in an item, a one-item loose list's call form and a
  description (`Output::markup_start`; typst-dialect.md §5.2).
- R13's D26 bullet says what was built (`WORD_BORDER_OFFSET`); the guide's task-box sentence
  names the PDF's font (`fonts.mono`, else DejaVu Sans Mono).

## Known residuals (not fixed, 2026-11-26)
Found by round 3's verifier on scratch probes; none is in `tests/xfmt`:
- A heading that ends a list item, followed by the next item or a paragraph, disagrees three
  ways (Word model / PDF / HTML after c): 22.90 / 30.25 / 22.90 for `Heading 3`, 25.92 / 30.25
  / 28.17 for `Heading 2`. It was so before T112's rounds; the rule for a heading's space after
  at an item's end has not been decided.
- A rule alone as a list item (`- ***` and a next item) disagrees through the marker's line
  box: Word 62.36, PDF 69.85, HTML 79.20. The PDF's bullet beside it is case-j's PDF-only
  `p1 at: •` row, which the harness does not compare.

## Hints (verified)
- `theme.css` at main: `p, ul, ol, dl, blockquote, pre { margin: 0 0 1.15em; }` (:96),
  `li > ul, li > ol` .35em (:97), `li + li` .25em (:98), `dt`/`dd` (:99-100), `blockquote`
  (:102-109), `hr` (:110).
- `numbering.xml` at main: bullets in Symbol, Courier New and Wingdings by level, `w:ind` left
  720 twips per level with hanging 360; the ordered levels use `%1.`.
- `src/typst/emit.rs` at main: `first_blocks` (:629-648) writes `self.separator()` between an
  item's first paragraph and the rest; `list` (:650-674) writes `- ` or `+ ` per item.
- `src/docx/body.rs` at main: `paragraph_style` (:280) picks `Compact` in a tight list and in a
  table cell (:286, :296); `definitions` (:381); `list` (:451).
- `styles.xml` at main: `Compact` :6, `Block Text` :28, `Definition Term` :31, `Definition` :32,
  `Horizontal Rule` :94.
- Typst starts a list item's body at indent + marker width + body-indent (typst-layout 0.15.1
  `src/lists.rs:448`).
- The spacing model (R12, `src/html/design.rs` `vocabulary_css`) maps `Compact` to `th, td`
  only.
- Typst 0.15.1 puts `v(spacing)`, weak and attached, before a tight list or enum
  (typst-layout `src/rules.rs:131-138` and :150-157); with `list(spacing: S)` that is S.
- `src/docx/numbering.rs` loads `numbering.xml` verbatim (`BUILTIN`, :32-46) and adds instances
  per list (:108-134); indents from the design need code there.

## From T111 (2026-11-26)
- Typst's thematic break is still `#line(length: 100%)` with Typst's default black 1 pt stroke (`src/typst/emit.rs:566`); give it `colors.border` with the rule, as Word's Horizontal Rule and HTML's `hr` already have.
- When the PDF's quotes take `Block Text` (muted text, `colors.border` edge) and its rules `colors.border`, drop the "in Word and HTML" qualifiers and the PDF parentheticals from the `colors.muted` and `colors.border` rows of `docs/guide/configuration.md`'s Colors table.

## Before hand-off
- D17 decided: the list-item style's name and values.
- T103's list and quote readings in.
- The coordinator prototypes Typst's list spacing and the HTML rules and measures R12 §8's rows.
