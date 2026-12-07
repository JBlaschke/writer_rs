# R13: writer as the single source of truth for presentational defaults

**Status:** research note (2026-11-22). An audit of main at `5890724f`
(writer 0.3.1, `@writer/doc` 0.4.0, Typst 0.15.1). Read it together with
R12 (`docs/research/R12-spacing-model.md`: the spacing model and tasks
T96–T101), which is committed on the branch `claude/spacing-model`
(`25168b9f`, PR #89) and not yet merged into main; R13 builds on it and
starts where it stops. Nothing here is a contract: where
this note and the spec disagree, the spec wins. Word was not opened for
R13. Word figures that R13 computes from the OOXML are marked (u); Word
figures without the mark come from R12 §2 and §8 or from the 2026-11-04
record in docs/dev/docx-validation.md:168-205. Code is cited as path:line
at `5890724f`. design.md and the spacing-model files are cited by section,
because R12's changes move their lines once merged.

The owner's framing: writer's job is to be "a consistent repository of
defaults", with every output format following that one source. Without it,
a Word template plus a Typst template would do. This note measures how far
writer is from that and proposes how to get there.

R12 settles how a declared design is laid out. Word is the reference, and
the PDF and HTML follow Word's line box, the larger of two adjoining
spaces, a div as one block, and Word's page tops (design.md §0.3). R13 does
not restate that model. Three things remain, and they are this note:

1. **A built-in default design.** R12's model applies to a declared design
   only (design.md §0.3). A document without `[design]`, which is most
   documents, still gets three unrelated looks. R13 proposes a complete
   built-in design as the lowest layer. That changes the contract, so it is
   planned as a change after T101 (decision D13, §4).
2. **The elements R12 §8 leaves outside the model:** lists, block quotes,
   code, tables, figures and captions, footnotes, callouts, equations, and
   headings no style declares (§3.3).
3. **Everything that is not spacing:** fonts, colours, page geometry,
   furniture, links, images, language and LaTeX (§2, §4.3).

This note replaces the 2026-11-21 draft "R12: writer as the single source
of truth for presentational defaults", which collided with R12 in its
number, tasks, decisions and package version, and whose line model R12's
measurements overturned. §6.3 maps every draft task to R13.

## 0. Method and conventions

### 0.1 Probes

The draft's audit, kept:
- (a) The default theme with no `[design]`.
- (b) A design that sets fonts, the text keys and colours. Each domain
  probe used its own values: for example 10.5 pt × 1.4 in the text-page
  probe, and 11 pt × 1.35 with 10.205 pt spacing in the lists probe.
- (c) Named vocabulary styles, for example `Heading 1` at 20 pt #A96D4B
  with 18/6 pt, `Caption` 9 pt, and `Compact` 9 pt #003366.
- (d) A footer slot `"Page {page} of {pages}"`.
- (f) `justify = true` with the spacing keys unset.
- (g) Missing font families.
- (h) DOCX built where the design font's metrics cannot be read.
- (i) A3 paper.
- (j)/(k) A header slot without and with offsets.
- (n) Numbered headings.
- b2–b5: design styles Recipient 6/8 mm, Tight 1 mm, Pitch 2.0, Badge, a
  Header style, and an oversized header image.
- p1–p6 (the draft's critic): inline markup, divs, metadata, page break,
  sub-figures, `lang` de/ar, `page.columns`, Typst-source decorations, pHYs
  300 dpi, and div classes.

R13's own probes (kept outside the repository with the coordinator's
notes, with the audit's per-probe data; T102 commits them as reference
code):
- **residual:** Chrome screen layout of body 11 pt at 1.35, `Heading 1`
  16 pt bold at 1.2 with 12/6 pt, `Heading 2` 13 pt bold at 1.2 with
  10/4 pt, and 16 pt text on an exact 20 pt pitch, all Source Sans 3 with
  P = 10.205 pt; then the same page with a per-style shift (§3.2).
- **center:** writer 0.3.1, `[design.text] justify = false,
  paragraph_spacing = "6pt"`, computed styles read over DevTools (§1.2).
- **fn:** footnote pitch under 0.4.0, under R12's 0.5.0, and with a fix
  (§3.4, M12).
- **edge-sign:** the sign of Typst's length `bottom-edge`.
- **metrics.py:** hhea, typo and win metrics of Source Sans 3, Georgia and
  Calibri.

### 0.2 Measurement and tolerances

- **PDF.** Baselines read with Ghostscript `txtwrite -r7200` (0.01 pt)
  from writer's PDF, or Typst positions through `metadata` probes (R12
  §9). At `-r720` odd multiples of 0.75 pt fall on half units.
- **HTML.** Read from Chrome's screen layout through the DevTools protocol,
  with print media emulated (`Emulation.setEmulatedMedia`) and the viewport
  at the text width. Client rectangles come in fractional CSS px, as R12
  §2.1 reads them.
- **Printed HTML** (`Page.printToPDF`) snaps every baseline to a whole CSS
  px, 0.75 pt: a 17.6 pt pitch prints as alternating 17.25 and 18.0 pt
  gaps. The draft's 12.4 pt paragraph spacing was 12.65 pt read off that
  grid. Checks that need print (page tops, furniture) compare absolute
  positions within 0.5 pt, or means over at least eight gaps within
  0.1 pt. They never compare a single printed gap. (0.4 pt is not enough:
  an H1-to-body baseline printed at 231.75 pt against the PDF's
  231.34 pt.)
- **Word.** Values are read from the XML. Rendering comes from R12's
  measurements or the 2026-11-04 record; anything else is computed (u).

| Check | Tolerance |
|---|---|
| Word ↔ PDF, any gap or position | 0.3 pt (0.5 pt where Word is read on a coarser grid, R12 §6) |
| HTML screen layout ↔ PDF, per gap | 0.3 pt after adding the residual c of the two styles (§3.2) |
| Printed HTML ↔ PDF | absolute positions within 0.5 pt after adding the c of each page's first block (none with D18's shift), or means over ≥ 8 gaps within 0.1 pt |
| Word XML ↔ model | exact, to the twip |

### 0.3 Symbols

R13 uses R12's names (design.md §0.3, §7.4):
- **size:** the font size.
- **m:** a line-height multiple of the font size. **h:** an exact pitch.
- **s:** Word's single line in em, (winAscent + winDescent + max(0, hhea
  lineGap − (winAscent + winDescent − hhea ascender − |hhea descender|))) /
  unitsPerEm, as src/docx/lines.rs:143-191 computes it (the formula is at
  :185). Source Sans 3: (1222 + 202)/1000 = 1.424. Georgia:
  2327/2048 = 1.136. Calibri: 2500/2048 = 1.2207.
- **A:** the part of s above the baseline, in em (R12 §2.1): s less the
  hhea descent, as R12's lines.rs computes it. Calibri: (2500 − 550)/2048
  ≈ 0.952.
- **P:** paragraph spacing. **S:** a block's space.
- **c:** HTML's residual for a style: its baseline's offset in the line box
  in Chrome minus Word's, positive when HTML sits lower (§3.2).

### 0.4 Codes

- **Origin**, in brackets after a value:
  - [d] a design token;
  - [w] writer's default: a literal in writer's code, in the `writer-doc`
    package, or in assets/docx (styles.xml, numbering.xml, settings.xml; a
    reference.docx replaces them);
  - [e] an engine built-in;
  - [t] the theme's CSS or a user template;
  - [na] not applicable; [?] unknown.
- **Reach:** which formats an existing `[design]` key reaches at
  `5890724f`. H = HTML, P = PDF, W = Word. "none" means no key exists.
- **SS:** single-source difficulty. E easy, M moderate, H hard, I
  impractical.
- **†** A Word space taken as the larger of space after and space before.
  The draft inferred that rule; R12 §2.3 measured it.
- **‡** A row R12 changes for declared designs. Recomputed with R12's line
  box where R13 gives a value. T102 re-measured the HTML values on R12's
  build (`ead21e88`) on 2026-11-22; the four that changed say so.

### 0.5 Files and counts

| Short name | Path |
|---|---|
| theme.css, print.css, notebook.css | `assets/themes/default/styles/` |
| lib.typ, design.typ, callout.typ, cells.typ, numbering.typ | `assets/typst/writer-doc/` |
| styles.xml, numbering.xml, settings.xml | `assets/docx/` |
| html/design.rs, docx/design.rs, docx/lines.rs, typst/emit.rs | under `src/` |
| the worktree | `.claude/worktrees/spacing-model` (R12's work, branch `claude/spacing-model`, PR #89) |

Typst paths and lines are those of the crates writer compiles against,
typst-library and typst-layout 0.15.1 under
`~/.cargo/registry/src/index.crates.io-*/`, not the ~/Developer/typst
checkout, whose lines differ.

Of 256 audited properties (239 in the inventories, 17 added by the draft's
critic), after the corrections in this note:
- 33 agree in HTML, PDF and Word, 68 agree partly, 154 disagree, and 1 is
  unknown (4.15).
- Of the 239, 84 have no `[design]` key at all.
- By difficulty, the 239 split 149 easy, 79 moderate, 8 hard and 3
  impractical. Rows 0.16, 3.19 and 3.20 moved from hard to moderate.

These counts describe documents without `[design]`, which R12 leaves
byte-identical. For a declared design, R12 brings body text, divs and the
vocabulary styles into agreement (‡ rows).

## 1. The problem

### 1.1 What a reader sees

The same Markdown file with no `[design]`. HTML is printed, so its gaps
are on the 0.75 pt grid; Word is computed.

| Property (case a) | HTML | PDF | Word | LaTeX |
|---|---|---|---|---|
| Body font | Charter (theme stack) | Libertinus Serif | Calibri | Latin Modern |
| Body line pitch | 17.6 pt | 14.4 pt | 14.77 pt (u) | 13.6 pt |
| Extra space between paragraphs | 12.65 pt (1.15em; prints as 12.4 pt) | 6.05 pt | 6 pt (u)† | about 0.5 baselineskip |
| Justification / hyphenation | ragged / none | justified / on | ragged / off | justified / on, English patterns |
| Body baseline to H1 baseline | 66.0 pt | 29.8 pt | about 39.4 pt (u): 4.30 below the body baseline, 18 of space†, 17.14 above the H1 baseline | – |
| H1 size, weight, colour | 20.35 pt, 650 (renders bold), black | 15.4 pt, bold, black | 18 pt, regular, #0F4761 | 14.4 pt, bold |
| Title | 26.4 pt, heading font | 17 pt bold, body font | 26 pt Calibri Light | 17.28 pt |
| Margins, top / side | 20 / 18 mm | 25 mm | 25.4 mm | 25 mm |
| Text width | 493.2 pt | 453.5 pt | 451.3 pt | 453.5 pt |
| Code block | 9.35 pt Menlo on #f2f1ec, 1em padding | 8.8 pt DejaVu Sans Mono, no fill | 10 pt Consolas on #F6F8FA | \small, rules |
| Table | three rules 1.5/0.75 pt, header bold, row 28.6 pt | 1 pt grid, header regular, row 17.2 pt | three rules 1/0.5 pt, header bold, row about 18.4 pt (u) | booktabs |
| Links | #235c93, underlined | black, no underline | #0969DA, underlined | #000099 |
| Page number | 9 pt system-ui, from page 2 | 11 pt body font, every page | 9 pt Calibri #59636E, every page | every page |
| 400×200 px image, no DPI | 300 pt | 400 pt | 300 pt | 453.5 pt (line width) |
| Footnotes | endnotes, 9.9 pt | page foot, 9.35 pt | page foot, 9 pt | page foot, \footnotesize |
| Previous baseline to display-math baseline | 51.0 pt | 22.3 pt | 6 pt of space (u)† | – |
| Callout "note" colour | #326b9a | #2867a2 | #0969DA | blue!60!black |

The Word body-to-H1 figure uses R12's line box: Calibri 11 pt on
`w:line` 264 auto is 1.1 single lines, so A·size = 10.47 pt sits above
the baseline and 4.30 pt below; the 18 pt H1 has 17.14 pt above (Calibri's
A, (2500 − 550)/2048 ≈ 0.952, is computed, not measured).

A design that sets the text keys brings the three main formats together on
the values it names. In case (b) at 0.4.0, the pitch is 14.7 pt
everywhere, paragraph spacing is 6 pt, and colours and margins agree; under
R12's 0.5.0 the spaces between body text, divs and declared vocabulary
styles also agree, HTML within its residual. The following still differ in
case (b):
- the page background (whole page / page area only / nothing);
- dark mode on screen, which overrides the design;
- Word's hard-coded colours 59636E, 0F4761 and 1F2328;
- the PDF title font, which ignores `fonts.heading`;
- page numbers;
- monospace sizes, 9.45 / 8.4 / 10 pt;
- hyphenation, link underlines and widow control;
- every element outside R12's model (R12 §8).

### 1.2 Why: five causes and a bug

1. **No complete default design exists.** With no `[design]`, each format
   takes its values from a different place:
   - HTML: theme.css, print.css and notebook.css.
   - PDF: lib.typ literals and Typst built-ins.
   - Word: styles.xml and numbering.xml.
   - LaTeX: writer-template.tex.

   src/design/template.toml:6-30 documents this as the contract. For
   example, the body font is theme / Libertinus Serif / Calibri; the line
   height is theme / leading 0.65em / `w:line` 264; justify is off / true
   / off; margins are theme / 2.5cm / 1in. Paragraph spacing is theme /
   1.2em / "0" there, but :14's "0" is docDefaults (styles.xml:2); body
   paragraphs use Body Text's 6/6 pt (styles.xml:4).
2. **Each emitter reaches a different set of elements.**
   - Named styles reach PDF headings, captions and contents through
     design.md §8.7. At 0.4.0 they reach HTML divs only; R12's T99 adds the
     HTML vocabulary rules for declared styles.
   - `Compact` reaches PDF table cells and Word lists and cells.
   - `colors.muted` reaches the HTML token and the footer furniture text in
     all three formats (src/design/resolve.rs:391-395; Word through
     src/docx/furniture.rs:301-303). `colors.accent` reaches the HTML
     token and the furniture rules in all three (resolve.rs:602; Word
     through furniture.rs:372-375). Either can be named as a colour value in
     a style or a furniture line (src/design/parse.rs:58-73). No key reaches
     styles.xml's hard-coded colours (59636E, 0F4761, 1F2328 and the rest).
   - `fonts.heading` misses the PDF title (lib.typ:52-85).
3. **One value means different things per engine.**
   - Line height: each backend hangs the line differently. Typst runs from
     cap height to baseline and adds leading between lines; CSS centres the
     font in the line box (half-leading); Word hangs it from the ascent
     (R12 §2.2). R12's 0.5.0 makes the PDF follow Word for a declared
     design; HTML keeps a residual (§3.2).
   - Adjoining spaces: CSS and Word keep the larger (R12 §2.3); Typst lets
     the stronger replace the other, whatever its size. R12's 0.5.0 fixes
     this for a declared design.
   - Image size with no DPI: 96 dpi in HTML and Word, 72 dpi in Typst.
4. **Presentational literals are spread over about ten files.** theme.css,
   print.css, notebook.css, lib.typ, design.typ, callout.typ, numbering.typ,
   styles.xml, numbering.xml, settings.xml, src/docx/body.rs (code line
   numbers and colours) and writer-template.tex. (cells.typ holds none.)
5. **LaTeX ignores `[design]`.** b/out.tex is byte-identical to a/out.tex.

**The paragraph-rule bug.** When a declared design sets
`text.paragraph_spacing` or `text.justify`, `layout_css` writes
`[data-writer-document] p{…}` with the margin `margin-block:0 P`, the
alignment, or both (src/html/design.rs:143-158), at specificity 0,1,1 and
after the theme. Once the built-in design sets both keys (T108), the rule
reaches every document. Probe *center* (computed styles in Chrome) confirms
what it does:
- The subtitle, date and author paragraphs go to the start edge. They are
  centred only by inheritance from `.title-block` (theme.css:112). In case
  (b) the subtitle sits at x 17.99 mm against the PDF's 88.55 mm.
- Paragraphs in `::: {.center}` and `.right` divs (theme.css:259-261) lose
  their alignment the same way.
- It replaces the margins of `.subtitle` (:120), `.date` (its 1em top
  margin, :134) and `.toc-title` (:276).
- It restores the last paragraph's margin in block quotes and table cells
  (theme.css:109, :166); the probe measured 6 pt under the last quoted
  paragraph. (Corrected 2026-11-22 from T104's probe: in abstracts and
  callouts, `.abstract > :last-child` and `.callout > :last-child` weigh
  0,2,0 and already beat the rule. It also gave the callout title 6 pt
  instead of the theme's 0.4em, 4.4 pt, and `.author` 6 pt instead of 0.)

The abstract title and the contents title are not centred in the default theme
(`.abstract` is left-aligned, theme.css:135), so for them only the margins
change. `:where()` alone does not fix the alignment: any rule that matches the
`p`, even at specificity 0, beats an inherited value. The fix (T104) writes
`text-align` on `[data-writer-document]`, where it is inherited, and the
paragraph margin under `:where()`. As merged (2026-11-22) the paragraph rule
also carries `text-align:inherit`, so the design's alignment still beats a
theme's bare `p { text-align }`, and under `justify = true` a rule
`:where([data-writer-document]) pre{text-align:start}` keeps wrapped code
unjustified (design.md §5.3). R12's T99 does not fix it. Its vocabulary
rules give the title-block parts `Title`'s `align` when `Title` sets one and
the part's own style does not, and its `[data-style=X]>:last-child` rules fix
divs, but the `.center` divs, `.date`, `.toc-title`, quotes, cells, callouts
and abstracts stay as listed.

### 1.3 What R12 settles

R12 measured Word for Mac 16 and built the model into all three backends
for a declared design (design.md §0.3). R13 relies on these results and
does not restate them:
- **The larger space holds** between two blocks, never the sum (R12 §2.3;
  for example 37.60 pt in Word where the larger gives 37.53 pt and the sum
  54.54 pt).
- **The line box:** Word hangs a line from the ascent; an exact pitch puts
  0.8h above the baseline (R12 §2.2).
- **Page tops:** only the document's first block keeps its space before
  (R12 §2.4).
- **A div is one block** (R12 §2.5, decision D1).
- **HTML vocabulary rules** sit after the theme without adding specificity
  (decision D2).
- **Agreement:** Word and the PDF within 0.3 pt; HTML a constant per style
  off (R12 §6; design.md §0.3 "Agreement").

Its scope is body paragraphs, divs and the §8.7 vocabulary styles, for a
declared design (design.md §0.3 "Scope"). R12 §8 lists what lies outside.

The draft listed four documents that said Word adds the two spaces. Their
state:

| Passage | State |
|---|---|
| design.md §8.7 (main :1057-1058) | corrected in the worktree, with a dated history note |
| R11 §4 (main :156-157) | annotated in the worktree with a dated correction; the old sentence kept |
| docs/guide/configuration.md:547 ("Word adds them") and :564 ("Word drops them") | planned: R12's T101, Edits 5 and 7 |
| docs/tasks/T95-vocabulary-styles-guide.md:82 | not planned; task files are historical, so a dated note at most (coordinator) |
| docs/tasks/T90-furniture-image-gap.md:88 ("Word adds the extra multiple line spacing above a line"), missed by the draft | stale under R12 §2.2; a dated note at most (coordinator) |
| design.md §9.1 in the worktree ("the line spacing Word adds above the text"), missed by the draft | reads as historical; the coordinator rewords it with the §0.4 edit (§4.1) |

### 1.4 The declared-design gate

R12 keeps design.md §0.2's "Absent means unchanged" and "Unset means the
backend's default", and §0.3 says the model applies to a declared design
only. Its acceptance criteria prove absence with unchanged snapshots. All
of this hangs on one flag, `Design.declared = !table.is_empty()`
(src/design/resolve.rs:20), which these places read:

| Place | What it gates |
|---|---|
| src/design/mod.rs:194 | the field |
| src/design/resolve.rs:20 | sets it |
| src/design/json.rs:73 | resolved JSON, `null` when undeclared |
| src/assets/export.rs:137 | names for the design JSON and fonts in an export |
| src/check/design.rs:43 | Typst diagnostics for a declared design |
| src/check/design.rs:95 | `docx_shadowed`: reference.docx styles that hide declared ones |
| src/check/targets.rs:42 | the PDF target's design check |
| src/typst/world.rs:621 | inserting `writer-design` into the Typst inputs |
| src/html/design.rs:18, :113, :138, :406, :539, :661 | tokens, layout, styles, furniture and the rest of the generated CSS |
| src/html/styles.rs:139 | the named-style rules |
| src/docx/design.rs:315 | the generated styles |
| src/docx/furniture.rs:46 | header and footer parts |
| src/docx/lines.rs:46 | reading font files for `w:line` |
| src/docx/reference.rs:366, :370 | writer's own section properties |
| src/docx/styles.rs:657 | the rewritten styles part |

In the package, design.typ's `declared: design.len() > 0` and the
paragraph layout's no-design branch (worktree lib.typ) keep Typst's
0.65em/1.2em when writer passes no design.

A built-in layer 0, added in `with_design_layers`
(src/pipeline/mod.rs:458-503; `resolve_design` at :506-510 passes it
`crate::design::merge`), makes the table non-empty for every document. Every
gate then flips at once:
- `writer-design` is always inserted, so the package's no-design branch is
  never taken by writer builds.
- HTML always emits tokens, layout, the vocabulary rules, the empty-cell
  rule and the paragraph-rule bug.
- DOCX always rewrites styles and reads font files (lines.rs:46), so the
  output depends on the fonts installed on the build machine.
- `writer check` lints fire on values the user never wrote.
- design.md's introduction (its last sentence), §0.2, §0.3's scope
  sentence, §5.1, §6.1, §6.2 ("byte-identical to 0.4.0's"), §6.7, §7.1,
  §8.7 and §9.3 become false, and so do R12's proofs: T98 criterion 12
  (no snapshot changes), T99 criterion 8 (three snapshots change by added
  lines only) and T100 criterion 6 (no other snapshot changes). T98
  criterion 7 keeps passing, but it then tests a path writer never takes.

So the built-in design is a contract change, not a layer added beside R12.
§4.1 splits the flag and stages the change per domain; D13 asks the owner
to accept that documents without `[design]` change look in all three
formats. R12 §6 shows why that is the point: an undeclared Heading 3 sits
29.0 / 30.9 / 42.7 pt below the body baseline in Word / PDF / HTML.

**What users do today.** The EIT templates compensate per format. R12's
0.5.0, not R13, invalidates most of it, as soon as a template imports 0.5.0
with its declared design:
- **Letter, `spaced-doc`** (pdf-template.typ:1-14 and :19 onwards)
  re-implements HTML spacing in Typst. Under 0.5.0 it is double
  compensation.
- **Letter, letter.css:48-53**, `p:has(+ h1) { margin-bottom: 0 }`, makes
  HTML deviate from the larger-of rule that Word and the PDF now follow.
  Remove it with the move to 0.5.0.
- **Letter, theme.toml:40-44 and :70-75** note that HTML sits about 1 mm
  and Word about 1.3 mm lower than the PDF. Under 0.5.0 the PDF agrees
  with Word, and what is left is HTML's residual c (§3.2).
- **Letter, letter.css's `[data-writer-document] h3{}`** (0,1,1) still
  beats D2's rules; check it.
- **Report, document.css.** Its bare h1–h6 rules (0,0,1) lose to R12's
  vocabulary rules (D2) once the report declares those styles. Its cover
  maths (:36-52) converts Typst baseline-to-cap gaps and must be redone
  with R12's box. Its contents, caption, list and table rules (:154-219,
  :268) stay until R13's domain tasks land.
- **Report, pdf-template.typ:54-98:** heading 4–6 spacing and justification
  off (T108, T109), contents leaders and case (T109), a table grid with
  column stretching (T114), list indents (T112).
- **Report, `toc 1`** (theme.toml:209-221) relies on Word's larger-of rule
  and stays correct.

The EIT file references are the draft's, verified by its critic, not
re-read for R13.

## 2. Inventory

Values are case (a) unless stated. Rows marked C were added by the draft's
critic. The full per-probe data, 1482 lines, is kept outside the
repository with R13's probes (§0.1); these tables keep the value that
decides each row. The draft's tags
and citations are corrected here: every assets/docx value is [w] (§0.4),
and line numbers are main's at `5890724f`.

### 2.1 Body text, colour and page

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 0.0 | Body font | Charter stack [t] theme.css:3 | Libertinus Serif [w] lib.typ:529 (applied at :451-454) | Calibri [w] styles.xml:2 | Latin Modern | no | fonts.body: HPW | M |
| 0.1 | Heading font | system-ui stack, 650 [t] theme.css:4 | body font [w] lib.typ:459-462 (heading-font none by default, :531-533) | Calibri Light for H1–2 and Title, Calibri for H3–6 [w] styles.xml:7, :14-19 | body font | no | fonts.heading: HPW, not the PDF title | M |
| 0.2 | Mono font and size | Menlo stack, .9em = 9.9 pt [t] theme.css:5 | DejaVu Sans Mono [w] lib.typ:535 (applied at :457), 0.8em = 8.8 pt [e] typst-library text/raw.rs:633 | Consolas 10 pt [w] styles.xml:45, :49 | LM Mono | no | fonts.mono: HPW, family only | M |
| 0.3 | Body size | 11 pt print, 12 pt screen [t] print.css:4 | 11 pt [w] lib.typ:511-513 | 11 pt [w] | 11 pt | partly | text.size: HPW | E |
| 0.4 | Line pitch | 1.6 = 17.6 pt [t] theme.css:7 | leading 0.65em: 14.4 pt [e] | `w:line` 264 auto: 14.77 pt (u) [w] | 13.6 pt | no | text.line_height: HPW | M |
| 0.5 | Extra space between paragraphs | 1.15em = 12.65 pt [t] theme.css:96 | 1.2em between line boxes: 6.05 pt [e] | Body Text 6/6 pt: 6 pt (u)† [w] styles.xml:4 | parskip | no | text.paragraph_spacing: HPW | M |
| 0.6 | First paragraph | like the others | like the others | First Paragraph style, same spacing | – | yes | – | E |
| 0.7 | First-line indent | 0 | 0 | 0 | 0 | yes | none | E |
| 0.8 | Justification | ragged [e]; follow-up (D64): headings and the contents never justified | justified [w] lib.typ:543-545; follow-up: a wrapped heading was justified to its widest line, now never (D64) | left [e]; follow-up: `w:jc` left on the headings and the contents under justify (D64) | justified | no; follow-up: yes for headings, in all three | text.justify: HPW | E |
| 0.9 | Hyphenation | none (`hyphens: manual`) [e]; T118: `text.hyphenate`, off, code never; follow-up: links never (D65) | on when justified, patterns from `lang` [e]; T118: off unless the key, independent of justify (D60); follow-up: links, references and contents entries never (D65) | off [e]; T118: `w:autoHyphenation` from the key, `w:lang` with its region; follow-up: links `w:noProof`, the contents `w:suppressAutoHyphens` (D65, not read in Word) | on, English patterns always; T118: unchanged (exception 49) | no; T118: yes, off by default (break points: exception 3) | none; T118: text.hyphenate: HPW | M |
| 0.10 | Kerning, ligatures | on [e]; T118: written | on [e]; T118: written | off: no `w:kern`, no `w14:ligatures` [e]; T118: `w:kern` 2 and `standardContextual` in docDefaults | on | partly; T118: yes (Word's reading within 0.1–0.23 pt) | none; T118: text.kerning, ligatures: HPW | E |
| 0.11 | Text colour | #23262b screen, #000 print [t] | black [w] | auto (black) [e] | black | partly | colors.text: HPW (Word rPrDefault only) | E |
| 0.12 | Muted, accent and heading colours | muted #5c626d, accent #366b76 [t] theme.css:11-12 | black; muted and accent reach furniture only [w] | hard-coded 59636E, 0F4761, 1F2328 [w] | – | no | colors.muted: H; footer furniture H, P, W. colors.accent: H; furniture rules H, P, W | M |
| 0.13 | Link colour | #235c93 [t] | black [e] | #0969DA [w] styles.xml:52 | #000099 | no | colors.link: HPW | E |
| 0.14 | Link underline; URL printed after the link | underline; print appends the URL [t] print.css:7 | neither [e] | underline [w] | neither | no | none | E |
| 0.15 | Emphasis, strong | italic; 700 [e] | italic; +300 weight [e] | `w:i`, `w:b` [e] | – | yes | none | E |
| 0.16 | Page background | #fffefb screen, white print; (b) fills the page area only [t][d] | none; (b) fills the whole page [e][d] | not applied [na]; the T91 behind-text anchor (docx/furniture.rs:503-645) can carry a full-page colour | – | partly | colors.background: HP | M |
| 0.17 | Dark mode | theme palette, which beats a design on screen [t] theme.css:27-46 | none [na] | none [na] | – | no | none | I |
| 0.18 | Paper | A4 [t] print.css:1; `[pdf] paper` not applied | A4 [w] | A4; only a5, us-letter, us-legal known (A3 gives A4) [w] | a4paper always | yes (a) | page.paper: HPW | E |
| 0.19 | Margins | 20 mm top and bottom, 18 mm sides [t] print.css:1 | 25 mm [w] lib.typ:514-522 | 1in = 25.4 mm [w] docx/design.rs:438-441 | 2.5cm | no | page.margin: HPW | E |
| 0.20 | Header offset (slot, unset) | baseline 4.23 mm [w] | 30 % of the top margin: baseline 10.05 mm [w][e] lib.typ:376-378 | 12.7 mm to the header top [w] docx/design.rs:442 | – | no | header_offset: HP with a slot; W always | M |
| 0.21 | Footer offset, built-in number | baseline 8.6 mm above the edge [t] | 14.95 mm [e] | footer 12.7 mm [w] docx/design.rs:443; baseline (u) | – | no | footer_offset | M |
| 0.22 | Page number present | print only, not page 1 [t] print.css:1-2 | every page [w] | every page [w] | every page | partly | slots replace it | E |
| 0.23 | Page number position | centred | centred | centred | centred | partly | – | M |
| 0.24 | Page number font | 9 pt system-ui, black [t] | 11 pt body font, black [w][e] lib.typ:448 | 9 pt Calibri #59636E [w] styles.xml:46 | body font | no | slot text | E |
| 0.25 | Widows, orphans | 2/2 screen, 3/3 print [e][t] print.css:7; T118: 2/2 from the keys, print.css's rule gone | prevented [e]; T118: `costs` from the keys | no `w:widowControl`; Word's effective default is likely on, about 2 lines (u; T103 measures it); T118: `w:widowControl`, one switch (exception 46) | penalties 150 | no; T118: yes (l3, l3b) | none; T118: text.widows, orphans (1 or 2): HPW | E |
| 0.26 | Keep rules | print: h1–h3 `break-after: avoid`; figures, tables, code, callouts and li not broken [t]; T117: the styles' keep keys, and print keeps image figures and equations whole (D45) | headings sticky [e]; T117: terms too (C72) | headings keepNext + keepLines [w]; T117: on every paragraph of a kept block (D44) | headings | partly; T117: yes | keep_*: HPW | M |
| C | Text width | screen 504 pt, print 493.2 pt [t] theme.css:8 | 453.5 pt [w] | 451.3 pt [w] | 453.5 pt | no | via margins | M |

Row 0.24: lib.typ:447-450 turns on Typst's built-in footer number with
`numbering: "1"`; it is set in the page's text style (size from
lib.typ:511-513, fill from :547-549). lib.typ:382-393 is the declared
footer's furniture and runs only when `page.footer` is set.

### 2.2 Headings, title block and contents

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 1.0 | Sizes H1–H6 | 1.85/1.45/1.2/1/1/1em = 20.35/15.95/13.2/11/11/11 pt [t] theme.css:77-80 | 1.4/1.2/1em = 15.4/13.2/11/11/11/11 pt [e] | 18/15/13/12/11/11 pt [w] styles.xml:14-19 | 14.4/12/11 pt | no | `Heading N`.size: PW; HTML after R12 T99 | E |
| 1.1 | Weight | 650 at every level (bold face) [t] | bold [e] | H1–2 regular, H3–6 bold [w] | bold | partly | weight: PW | E |
| 1.2 | Family | system-ui [t] | body font [w] | Calibri Light / Calibri [w] | body font | no | fonts.heading: HPW | E |
| 1.3 | Colour | text [t] | black [e] | #0F4761 [w] | black | no | colors.text: HP; style colour: PW | E |
| 1.4 | Line height | 1.25 of the heading size [t] | leading 0.65em [w] | inherits 264 auto (u) [w] | per size | no | line_height: PW | M |
| 1.5 | Space above (body to H1 baseline) | 2em of the heading = 40.7 pt; 66.0 pt (H3 44.3 pt) [t] theme.css:69-76 | 1.8em / 1.44em scaled; 29.8 pt (H3 22.9 pt) [e] | H1 18 pt before against Body Text 6 pt after: 18 pt of space†, about 39.4 pt (u); H2 14, H3 12, H4–6 10 pt [w] | 3.5ex | no | space_before: PW | M |
| 1.6 | Space below (H1 to body baseline) | 0.65em = 13.23 pt; 30.8 pt [t] | 8.25 pt; 15.4 pt [e] | 6 pt after against 6 pt before: 6 pt of space† | 2.3ex | no | space_after: PW | M |
| 1.7 | Keep with next | print, h1–h3 only [t] | every level [e] | every level [w] | built in | partly | keep_with_next: PW | E |
| 1.8 | Number separator (case n) | about 0.25em space [w] | weak 0.3em space, hanging [e] numbering.typ | tab to the 36 pt stop [w] | quad | partly | none | E |
| 1.9 | Number colour | muted [t] theme.css:82-85 | heading colour [e] | heading colour [w] | – | no | colors.muted: H | E |
| 1.10 | Letter case | none | none | none | none | yes | – | E |
| 1.11 | Unlisted heading | same look, left out of nav | `outlined: false` | `Heading N Unlisted`, outlineLvl 9 | `\writernotoc` | yes | styles: PW | E |
| 1.12 | Unnumbered heading | yes | yes | yes | starred | yes | – | E |
| 1.13 | Title size, weight, family | 2.4em = 26.4 pt, 650, heading font, −0.025em [t] theme.css:119 | 17 pt bold, body font [w] lib.typ:52-85 | 26 pt Calibri Light, regular [w] styles.xml:7 | 17.28 pt regular | no | Title: PW; fonts.heading: HW | E |
| 1.14 | Title colour | text [t] | text [e] | #1F2328 [w] | – | partly | colors.text: HP | E |
| 1.15 | Title alignment | centred [t] | centred [w] | centred [w] | centred | partly; in (c) HTML stays centred | align: PW; H after R12 T99 | E |
| 1.16 | Subtitle | 1.2em, muted, body font, centred [t] | 11 pt, text colour, centred [w] | 15 pt heading font #59636E [w] | 12 pt | no | Subtitle: PW | E |
| 1.17 | Authors | flex row, name bold 11 pt, affiliation 9.9 pt muted [t] | comma list 11 pt, affiliation 9 pt [w] | one 12 pt paragraph per author [w] | 12 pt, side by side | no | Author: PW | M |
| 1.18 | Date | 11 pt muted, 1em above [t] | 11 pt text [w] | 11 pt #59636E, 12 pt after [w] | 12 pt | partly | Date: PW | E |
| 1.19 | Abstract title | 0.85em bold, uppercase, +0.08em tracking, left [t] | level-1 heading 15.4 pt in a 2em inset [w] lib.typ:154-164 | 10 pt bold, centred, 12/3 pt [w] | small bold, centred | no | P via Heading 1; W: Abstract Title | E |
| 1.20 | Abstract body | 11 pt, max-width 36rem [t] | 11 pt, 2em inset [w] | 10 pt, 36 pt indent [w] | small | no | Abstract: W | E |
| 1.21 | Title-block gaps | title to subtitle 32.3 pt; abstract title to body 27.7 pt [t] | 27.7 pt; 15.5 pt [w] | Title 12/6, Subtitle 0/6, Date 0/12, Abstract Title 12/3: 6 pt and 3 pt of space† | – | no | styles: PW | M |
| 1.22 | Title-block close | 0.75 pt rule, 2rem + 2.5rem = 49.5 pt [t] | `v(1.5em)` = 16.5 pt, no rule [w] | Date 12 pt after, no rule [w] | maketitle | no | none | E |
| 1.23 | Contents title | 0.9em bold, heading font [t] | level-1 heading, 15.4 pt [e] | TOC Heading 18 pt #0F4761 [w] | 14.4 pt | no | TOC Heading: PW | E |
| 1.24 | Entry size | 0.9em, heading font [t] | 11 pt body font [e] | 11 pt body font [w] | 11 pt | partly | `toc N`: PW | E |
| 1.25 | Entry pitch | about 18.3 pt [t] | 14.4 pt [e] | 0/3 pt: about 17.8 pt (u) [w] | – | no | `toc N` spacing: PW | M |
| 1.26 | Indent per level | 12.4 pt [t] | 13.2 pt [e] | 12 pt [w] | 1.5em, 3.8em | partly | `toc N` indent: PW | E |
| 1.27 | Leaders, page numbers | neither [t] | dots and numbers [e] | dot tab and PAGEREF [w] docx/toc.rs:51, :78 | numbers | partly | none | E in PDF and Word; HTML page numbers are exception 10 (D10 for printed HTML) |
| 1.28 | Entry colour | link colour [t] | text [e] | text [w] | – | no | colors.link: H | E |
| 1.29 | Contents in print | hidden [t] print.css:8 | shown [w] | shown [w] | shown | no | none | E |
| 1.40 | Vocabulary styles ‡ | 0.4.0: divs only, `[data-style]` rules for h1, .title, figcaption match nothing; R12 T99: rules for declared styles on h1–h6, the title block, the contents, figcaption and td (design.md §8.8) [d] | §8.7 vocabulary [d] design.typ | styles rewritten [d] | ignored | 0.4.0 no; 0.5.0 yes for declared styles | PW; H after R12 T99 | M |
| 1.41 | Title block under the paragraph keys | the p rule beats .subtitle and the rest: subtitle and date go left (bug, §1.2) [d] | unaffected | unaffected | – | no | – | E |
| 1.42 | fonts.heading on the title | yes | no | yes | no | no | HW | E |

The 0.4.0 values of 1.5, 1.6 and 1.21 hold for documents without
`[design]`. With a declared body but an undeclared heading, R12 §6
measures Heading 3 at 29.0 / 30.9 / 42.7 pt (Word / PDF / HTML).

### 2.3 Captions, figures and images

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 1.30 | Caption size | 0.9em = 9.9 pt [t] theme.css:171-176 | 11 pt [e] | 10 pt [w] styles.xml:33 | 11 pt | no | Caption: PW; H after R12 T99 | E |
| 1.31 | Caption colour | muted [t] | text [e] | #59636E [w] | – | no | colors.muted: H; Caption.color: PW | E |
| 1.32 | Italic; label weight | upright; bold label [t] | upright; regular label [e] | italic; regular label [w] | upright | no | Caption.italic: PW | E |
| 1.33 | Alignment | images centred; tables and listings left [t] | all centred [e] | Image Caption centred, others left [w] | centred | partly | align: PW | E |
| 1.34 | Position | tables and listings above, images below | same | same | same | yes | – | E |
| 1.35 | Gaps | body to caption 5.94 pt; caption to next baseline 36.0 pt [t] | 7.15 pt; 20.4 pt [e] | image to caption 3 pt, caption to body 6 pt† [w] | – | partly | Caption spacing: W only (§8.7 leaves it out of the PDF) | M |
| 1.36 | Label text | "Figure 1: " | same | same | always English "Figure 1:" (no babel) | yes (en) | – | E |
| 1.37 | Figure block spacing | 1.75em = 19.25 pt [t] | block 1.2em = 13.2 pt [e] | CaptionedFigure 6/3 pt: 6 pt† [w] | – | no | Figure: W | M |
| 1.38 | Natural size, 400×200 px, no DPI | 300 pt (96 px/in) [e] | 400 pt (72 dpi) [e] | 300 pt [w] src/docx/images.rs:336-361 | 453.5 pt | no | none | E |
| C | Natural size, 600×300 px, pHYs 300 dpi | 450 pt (Chrome ignores pHYs) [e] | 144 pt [e] | 144 pt [w] images.rs:371-396 | – | no | none | E |
| C | Inline image, 20×20 px | 15 pt [e] | 20 pt [e] typst/emit.rs:1156-1160 | 15 pt [w] | – | no | none | E |
| 1.39 | Maximum width | 100 % of the column, centred [t] theme.css:64-67 | shrink to fit, centred [e] | clamped to 451 pt, centred [w] | always the line width | partly | none | E |
| C | Sub-figure numbering | flat: panels Figure 3 and 4 | same | same | panels unnumbered; the reference prints "Figure 2" | yes (LaTeX no) | – | E |

### 2.4 Lists, block quotes and rules

Gaps are baseline to baseline. R12 §8 measured the same elements with a
declared body design (Libertinus 11 pt at 1.35, P = 10.205 pt); its values
follow the table.

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 2.0 | Pitch inside items | 17.6 pt [t] | 14.35 pt [w] | 14.77 pt (u) [w] | 13.6 pt | partly | line_height: HPW | E |
| 2.1 | Extra space between tight items | `li + li` .25em = 2.75 pt [t] theme.css:98 | 0 [e] | Compact 1.8/1.8 pt: 1.8 pt† [w] styles.xml:6 | 0 | no | Compact: W | M |
| 2.2 | Paragraph to list | 30.0 pt [t] | 20.5 pt [e] | tight: 20.77 pt (u)† | 20.3 pt | partly | paragraph_spacing: H via p, P, W partly | M |
| 2.3 | List to paragraph | `ul` margin 1.15em: 30.0 pt; (b) 27.5 pt [t] | 20.5 pt; (b) 25.0 pt [e] | (a) 20.77 pt (u)†; (b) 16.60 pt (R12 §8: Compact's 1.8 pt after, Body Text's 0 before) | – | no | P only | M |
| 2.4 | Loose items | 30.0 pt [t] | 20.4 pt [e] | 20.77 pt (a) (u)†; 25.20 pt (b, R12 §8) | 20.3 pt | partly | paragraph_spacing: HPW | E |
| 2.5 | Paragraphs in one item | 30.0 pt, continuation at the text start | 20.5 pt, same | 20.77 pt (u)†, `w:ind` 720 | – | partly | HPW | E |
| 2.6 | Start of a nested list | 0 extra [t] | paragraph spacing, from the emitter's blank line: (b) 25.05 pt [w] typst/emit.rs:629-648 | 1.8 pt† | 0 | no | none | E |
| 2.7 | End of a nested list | .35em = 3.85 pt [t] theme.css:97 | 0 [e] | 1.8 pt† | – | no | none | E |
| 2.8 | Text indent per level | 30 pt (40 px UA padding) [e] | marker + 0.5em: 9.3 pt [e] | 36 pt [w] numbering.xml | 27.2 pt | no | none | M |
| 2.9 | Marker to text gap | about 8.5 pt, placed by Chrome [e] | 0.5em = 5.5 pt [e] | hanging 18 pt plus a tab [w] | – | no | none | M |
| 2.10 | Bullets by depth | • ◦ ▪ ▪ [e] | • ‣ – • [e] | • o ▪ [w] | • – ∗ · | partly | none | E |
| 2.11 | Number format | 1. at every depth | same | same | 1. (a) i. A. | yes | none | E |
| 2.12 | Number alignment | right [e] | right [e] | left at the hanging position [w] | – | partly | none | M |
| 2.13 | Start number | yes | yes | yes | yes | yes | – | E |
| 2.14 | Marker font, colour | shapes in the item colour [e] | body font [e] | Symbol / Courier New / Wingdings [w] | – | partly | fonts.body: HP | M |
| 2.15 | Task marker | disabled checkbox, no bullet [w][e] | bullet plus ☐/☒ from a system fallback font [w][e] | ☐/☒ in Segoe UI Symbol, no bullet [w] | $\square$ | no | none | M |
| 2.16 | Task text start | 30 pt | about 17.6 pt | 36 pt | – | no | none | M |
| 2.17 | Definition term | bold | bold | bold, keepNext [w] | bold | partly | Definition Term: W | E |
| 2.18 | Description layout | below, 1.5em indent [t] | inline after the term, 2em hanging [e] | below, 18 pt indent [w] | inline | no | Definition: W | M |
| 2.19 | Definition spacing (b): paragraph to term; item to item | 25.5 pt; 26.3 pt [t] | 25.1 pt; 25.1 pt [e] | 25.08 pt; 20.88 pt (u)† | – | no | paragraph_spacing: HP | M |
| 2.20 | Quote left inset | border 1.5 pt + 1.25em = 15.25 pt [t] theme.css:102-107 | 1em = 11 pt [e] | 24 pt [w] styles.xml:28 | 27.2 pt | no | none | E |
| 2.21 | Quote right inset | 0 | 11 pt | 24 pt | 2.5em | no | none | E |
| 2.22 | Quote border | 1.5 pt #c8c9c3 [t] | none [e] | 2.25 pt #D0D7DE, 8 pt from the text [w] | none | no | none | M |
| 2.23 | Quote colour | muted [t] | text [e] | #59636E [w] | – | no | colors.muted: H; Block Text: W | E |
| 2.24 | Quote size, style | body, upright | same | same | – | yes | Block Text: W | E |
| 2.25 | Paragraph to quote / quote to paragraph | 33.0 pt before [t] | 2.4em above, 1.8em below at weakness 3: 33.6 / 27.0 pt [e] | Block Text 5/5 pt: 20.77 pt both in (a) (u)†; (b) 25.20 / 19.80 pt (R12 §8) | 20.4 pt | no | Block Text: W | M |
| 2.26 | Inside the quote; last child | 30.7 pt; last child 0 in (a), but (b)'s p rule restores 10.2 pt (bug, §1.2) | 20.5 pt | 5 pt: 19.77 pt (u)† | – | partly | – | E |
| 2.27 | Nested quote | +15.25 pt, second border | +11 pt | invisible: same style | +2.5em | no | none | M |
| 2.28 | Rule thickness | 0.75 pt | 1 pt | 0.75 pt | 0.4 pt | no | none | E |
| 2.29 | Rule colour | #c8c9c3 | black | #D0D7DE | black | no | none | E |
| 2.30 | Rule length | 100 % | 100 % | 100 % | 50 %, centred | yes | – | E |
| 2.31 | Paragraph, rule, paragraph | 2em margins: 62.2 pt [t] | paragraph spacing: 33.6 pt [e] | empty bordered paragraph: about 43.3 pt (u)†, the border's 1 pt space and 0.75 pt width included | 40.7 pt | no | P; Horizontal Rule: W | M |
| 2.32 | Keep an item together | print: avoid [t]; T117: breaks (D45) | breakable | widow control only | – | no; T117: yes, every item breaks | none | M |
| 2.33 | Compact / Block Text / Definition / Horizontal Rule styles ‡ | rules that match nothing (R12 T99 adds none of these) | not applied; R12 0.5.0 applies Compact to cells only | applied | – | no | W only | M |

R12 §8, Word / PDF / HTML in pt, declared body design: paragraph → tight
item 25.00 / 25.06 / 25.04; tight item → item 16.80 / 14.85 / 17.59;
tight list → paragraph 16.60 / 25.05 / 27.49; loose item → item
25.20 / 25.05 / 25.04; paragraph → quote 25.20 / 41.25 / 27.79; quote →
paragraph 19.80 / 34.65 / 40.43.

### 2.5 Code, math, callouts and notebook cells

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 3.0 | Inline code family | Menlo stack [t] | DejaVu Sans Mono [w] | Consolas [w] | LM Mono | no | fonts.mono: HPW | E |
| 3.1 | Inline code size | .9em = 9.9 pt [t] | 0.8em = 8.8 pt [e] | 10 pt [w] | – | no | text.size scales all three | E |
| 3.2 | Inline code background | #f2f1ec [t] | none | none | none | no | none | E |
| 3.3 | Inline padding, radius | .1em .3em, .2em [t] | 0 | 0 [na] | – | no | none | M |
| 3.4 | Inline code colour | text | black | auto | – | partly | colors.text | E |
| 3.6 | Code block size | .85em = 9.35 pt [t] | 0.8em = 8.8 pt; listings 7.92 pt [e][w] lib.typ:634 | 10 pt [w] | \small | no | text.size | E |
| 3.7 | Code pitch | 1.5 = 14.03 pt [t] | 12.39 pt; (b) 9.2 pt [e] | Normal's 264 auto on Consolas: about 12.9 pt (u) | – | no | line_height: PW, scaled wrongly in the PDF | H |
| 3.8 | Code background | #ffffff screen (InspiredGitHub), #f2f1ec print [t] | none; listings #f7f7f7 [w] lib.typ:631 | #F6F8FA [w] | frame rules | no | none | E |
| 3.9 | Code colour | #323232 screen, text in print | black | auto | – | partly | colors.text, not HTML screen | E |
| 3.10 | Code padding | 1em = 9.35 pt [t] | 0; listings 0.6em, about 5.3 pt [w] | 0 [w] | – | no | none | M |
| 3.11 | Border, radius | radius .25rem | square | square | rules | partly | none | M |
| 3.12 | Body to code; code to body | 37.2 pt; 36.0 pt [t] | 19.9 pt; 20.4 pt [e] | Source Code 6/6 pt: 6 pt of space both ways† [w] | – | no | P only | M |
| 3.13 | Long lines | scroll on screen, wrap in print | wrap | wrap | – | partly | none | E |
| 3.14 | Syntax colours | InspiredGitHub screen, monochrome print, OneHalfDark dark [t] | Typst built-in theme [e] | Pandoc-like token styles [w] styles.xml:55-85, docx/body.rs:25-63 | InspiredGitHub (highlighted mode) | no | none | M |
| 3.15 | Listing variant | one style | numbered or highlighted blocks shrink 10 % and gain a fill [w] | one style | – | no | none | E |
| 3.16 | Line-number colour | #5c626d | #666666 | #8C959F | – | no | colors.muted: H | E |
| 3.17 | Line-number alignment, gap | right, 1.5ch | left, 0.8em | right, one space | – | no | none | E |
| 3.18 | Highlighted-line colour | #fff0b3 | #fff1b8 | #FFF3BF | none | partly | none | E |
| 3.19 | Highlight extent | full-width bar | full-width row | the text only: run shading (docx/body.rs:693) in one Source Code paragraph with `<w:br/>` between lines (:613-623, :689); one paragraph per line gives a full-width bar | – | no | none | M |
| 3.20 | Math font | KaTeX under the default `[math] html = "katex"` [e]; Latin Modern Math under `mathml`; the PDF's font under `image` | New Computer Modern Math [w] lib.typ:456 | Cambria Math [w] settings.xml | LM Math | no | none | M |
| 3.21 | Math size | 1.21em = 13.31 pt [e] | 1em | 11 pt | – | no | text.size | E |
| 3.22 | Display math: previous baseline to equation; equation to next | 51.0 pt; 49.5 pt [t] theme.css:213-221 | 22.3 pt; 20.5 pt [e] | Equation 6/6 pt: 6 pt of space† | – | no | P only | M |
| 3.23 | Display alignment | centred | centred | centred | centred | yes | – | E |
| 3.24 | Equation numbers | (1) at the right | (1) at the right | (1) in a 10 % table cell | (1) | yes | – | E |
| 3.25 | Math colour | text | text | auto | – | yes | colors.text | E |
| 3.26 | Callout colours | note #326b9a, tip #2c7758, important #7954a1, warning #946118, caution #b24438 [t] theme.css:17-21 | #2867a2, #307445, #7950a0, #926500, #b33131 [w] callout.typ:24-28 | GitHub palette #0969DA, #1A7F37, #8250DF, #9A6700, #CF222E [w] styles.xml:87-91 | blue!60!black and others | no | none | E |
| 3.27 | Left border width | .25em: 2.25 pt | 2 pt | 3 pt | tcolorbox | no | none | E |
| 3.28 | Fill | none | 94 % tint | GitHub tints | 5 % tint | no | none | E |
| 3.29 | Radius | 0 | 2 pt | 0 | – | no | none | M |
| 3.30 | Padding | 9.35 pt / 12.65 pt | 8.8 pt | 3 pt top, about 8 pt left | – | no | none | M |
| 3.31 | Title font, colour | heading font bold, text colour | body font bold, kind colour | body font bold, text colour | white on a bar | no | fonts.heading: H | E |
| 3.32 | Title text | English terms, three separate tables | same | same | – | yes | – | E |
| 3.33 | Title to body | 21.0 pt [t] | 20.4 pt [e] | 3 pt of space† | – | partly | P | M |
| 3.34 | Between callouts | 54.0 pt [t] | 37.9 pt [e] | 6 pt of space† | – | no | – | M |
| 3.35 | Icons | none | none | none | – | yes | – | E |
| 3.36 | Custom kind | #5c626d | #62676c | #8C959F | – | no | none | E |
| 3.37 | Source Code, Callout, Equation styles | rules match nothing | ignored | applied | – | no | W | M |
| 3.38 | Cell prompts | shown, left of the cell on wide screens | none | own paragraph | off by default | no | `[notebook] show_prompts`: HW | M |
| 3.39 | Prompt style | mono .75em, muted | – | Consolas 9 pt #8C959F | – | no | – | E |
| 3.40 | Cell input | as code | as code | as code | – | partly | – | E |
| 3.41 | Output box | filled, no border | bare | white with a 1 pt #D0D7DE left rule | – | no | none | E |
| 3.42 | Output size | 9.35 pt | 8.8 pt | 10 pt | – | no | – | E |
| 3.43 | stderr and errors | red rule and tint | none | none | – | no | none | E |
| 3.44 | ANSI colours | palette | dropped | same hex as HTML | – | partly | none | E |
| 3.45 | Spacing between cell parts | stacked paddings and margins | 17.2 pt baseline to baseline | 6 pt of space† | – | no | P | M |

Code-block family (3.5) and code colour follow 3.0 and 3.4. R12 §8, Word /
PDF / HTML in pt: paragraph → code 23.00 / 22.92 / 33.63; code line → line
11.20 / 11.88 / 14.03; code → paragraph 19.20 / 24.22 / 34.86. (T102's
harness, 2026-11-22: R12 §8 gives HTML 34.38 and 34.11, because its reader
took Source Sans 3's ascent for the code font too; Chrome's printed PDF,
33.75 and 35.25, agrees with the harness.)

One Word size rule is off today. docx/design.rs:126 scales styles.xml
sizes by `text.size` with whole-point rounding (`(old * size / 11 / 2)
.round() * 2` half points), so Source Code stays 10 pt at `text.size =
10.5pt`. `half_points` (docx/design.rs:16-19) would round to half points
instead (M9).

### 2.6 Tables

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 4.0 | Rules | 1.5 pt top and bottom, 0.75 pt under the header [t] | 1 pt on every cell edge [e] | 1 pt top and bottom, 0.5 pt under the header [w] styles.xml:54 | booktabs | no | none | E |
| 4.1 | Rule colour | #23262b; group dividers #c8c9c3 | black | #1F2328 | black | no | colors.text: H | E |
| 4.2 | Header weight | bold | regular | bold | regular | no | none | E |
| 4.3 | Header vertical alignment | top | top | bottom | – | partly | none | E |
| 4.4 | Row-header cells | bold | regular | bold | – | no | none | E |
| 4.5 | Cell padding, x / y ‡ | 7.15 / 5.5 pt (.65em / .5em) [t] theme.css:164 | 5 / 5 pt [e]; R12 0.5.0: y from Compact's spaces | 5.4 / 0 pt, plus Compact 1.8 pt [w] | 6 pt / – | no | Compact: P (inset), W; H after R12 T99 | M |
| 4.6 | Single-line row pitch ‡ | 25.84 pt; 16.12 pt with a declared Compact (T102; the draft's 28.6 pt [t] was read from theme.css) | 17.2 pt [e] | about 18.4 pt (u) | – | no | line_height: HW | M |
| 4.7 | Cell paragraph style ‡ | none at 0.4.0; R12 T99 applies a declared Compact to td | Compact only when declared [d] | always Compact [w] | – | partly | Compact: PW; H after R12 T99 | M |
| 4.8 | Cell alignment in a captioned table | left | centred, inherited from the figure [e] | left | from colspec | no | none | E |
| 4.9 | Justified cells | no | yes in (a) [w] | no, unless text.justify | – | partly | text.justify: PW | E |
| 4.10 | Width | full text width, columns by content | content width | full width, equal columns until Word autofits (u) | natural | no (auto widths); yes when the source gives widths | none | H |
| 4.11 | Placement | fills the width | captioned tables centred | left (full width) | – | partly | none | E |
| 4.12 | Row striping | none | none | none | – | yes | – | E |
| 4.13 | Header repeats on new pages | yes | yes | yes | – | yes | – | E |
| 4.14 | Page breaking | print: not broken inside [t] print.css:6; T117: between rows, the head kept with the first row | captioned tables unbreakable [e] typst-library model/figure.rs:423; uncaptioned tables break; T117: table figures break, the caption sticky | rows split; T117: `w:cantSplit` in a keep frame only | – | partly; T117: yes (D45, D47) | none | M |
| 4.15 | Tabular figures | forced | font default | font default | – | unknown | none | E |
| 4.16 | Caption placement | above | above | above | above | yes | – | E |
| 4.17 | Caption style | 9.9 pt, muted, bold label | 11 pt, text colour | 10 pt italic #59636E [w] | 11 pt | no | Caption / Table Caption: PW | E |
| 4.18 | Caption alignment | left | centred | left | centred | no | Table Caption.align: PW | E |
| 4.19 | Caption label | "Table 1: " | same | same | English always | yes (en) | – | E |
| 4.20 | Caption to table | 16.5 pt [t] | 7.15 pt [e] | Caption 6 pt after against Compact 1.8 pt before: 6 pt† | – | no | Table Caption spacing: W | E |
| 4.21 | Paragraph to table | 16.5 pt, collapsed [t] | 13.2 pt [e] | previous paragraph's after: 6 pt [w] | – | no | P, W | M |
| 4.22 | Table to paragraph | 16.5 pt [t] | 13.2 pt [e] | next paragraph's before: 6 pt (a), 0 pt (b) [w] | – | no | P, W | M |

Row 4.10: when the source gives column widths, all three already write the
same fractions: docx/tables.rs:143-155 (a fixed grid), html/emit.rs:1196-1210
(`<col style="width:N%">`) and typst/emit.rs:818 (`columns:`). Only
auto-width tables differ. Row 4.14: writer emits captioned tables as
`#figure(`, whose show-set makes the block unbreakable; HTML print avoids
breaks inside every table, so the two agree for captioned tables. As built
(T117, D45 and D47): every table breaks between rows in all three, its
head repeated and kept with the first row (`thead { break-after: avoid; }`
in print.css), a caption above it kept with it (the PDF's table and
listing figures are breakable with a sticky caption), and a row may split;
only inside a block with a keep key do Word's rows take `w:cantSplit`.

R12 §8, Word / PDF / HTML in pt: paragraph → first row 27.67 / 26.73 /
35.10; row → row (Compact 10 pt at 1.3, 3/3 pt) 19.67 / 19.00 / 19.73;
table → paragraph 18.67 / 27.53 / 34.73. Word and HTML add a rule's
thickness to a ruled row (about 0.67 pt); Typst paints rules over the
grid. After a table the PDF leaves P where Word leaves none.

### 2.7 Footnotes, citations, links and references

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 4.23 | Footnote placement | endnotes [t] | page foot | page foot | page foot | no | none | I |
| 4.24 | Marker | sup at 0.75em [t] | typographic sup, else 0.6em [e] | Word superscript (u) | superscript | no | – | M |
| 4.25 | Marker colour | link colour | text | text | linkcolor | no | colors.link: H | E |
| 4.26 | Separator | full width, 0.75 pt, #c8c9c3 | 30 % width, 0.55 pt, black [e] | Word built-in (u) | 0.4 pt × 40 % | no | none | M |
| 4.27 | Note size | 0.9em = 9.9 pt | 0.85em = 9.35 pt [e] typst-library model/footnote.rs:324-331 | 9 pt [w] | \footnotesize | no | Footnote Text: W | E |
| 4.28 | Note pitch ‡ | 13.36 pt (T102; the draft's 15.84 pt was before R12): a declared Footnote Text does not reach HTML footnotes | 10.8 pt: the built-in 0.5em leading beats writer's [e]; R12 0.5.0 with a declared design: 17.30 pt before R12 took R13's fix, 12.62 pt with it (§3.4 M12) | about 12.1 pt (u) | – | no | line_height: HW | E |
| 4.29 | Gap between notes | 11.38 pt | 5.5 pt | 3 pt | – | no | P: H | E |
| 4.30 | Number and indent | "1." list, 30 pt hanging | superscript, 1em first-line indent | superscript, flush | – | no | none | M |
| 4.31 | Back-links | ↩︎ | the number links back | none | – | partly | none | E |
| 4.32 | Numbering | continuous | continuous | continuous | continuous | yes | – | E |
| 4.33 | Footnote Text style | rule matches nothing | not applied | applied | – | partly | W | M |
| 4.34 | Citation style | ieee [w] | ieee through Typst's hayagriva [e] | ieee [w] | authoryear | partly | `[references]` | M |
| 4.35 | Citation linked | no | yes | no | yes, green | partly | none | E |
| 4.36 | Bibliography label column | 2em = 20.9 pt | about 20.1 pt, from the widest label (typst-layout src/rules.rs:465-494: auto columns, a 0.65em gutter at :453, no show step) | 36 pt tab | – | no | none | M |
| 4.37 | Hanging indent | 2em = 20.9 pt | 1.5em = 16.5 pt | 36 pt, fixed | – | no | none | M |
| 4.38 | Entry size | 0.95em = 10.45 pt | 11 pt | 11 pt | – | no | Bibliography: W | E |
| 4.39 | Entry gap | 0.75em = 7.84 pt | 13.2 pt (paragraph spacing) | 6 pt | – | no | P: P | E |
| 4.40 | Justification | left | justified in (a) | left | – | partly | text.justify: PW | E |
| 4.41 | Bibliography title | h1 20.35 pt | 15.4 pt | 18 pt | – | partly | heading styles | E |
| 4.42 | Bibliography style | rule matches nothing | not applied | applied | – | no | W | M |
| 4.43 | URL colour | #235c93 | black | #0969DA | #000099 | partly | colors.link: HPW | E |
| 4.44 | URL underline | yes | no | yes | no | no | none | E |
| 4.45 | URL printed after the link | yes, in print | no | no | – | no | none | E |
| 4.46 | Internal link | as URL | as URL | as URL | – | partly | colors.link | E |
| 4.47 | Cross-reference colour | link colour, underlined | text | text | #000099 | no | colors.link: H | E |
| 4.48 | Reference text | "Table 1" | same | same | Table~\ref | yes | – | E |
| C | Unresolved `[?label]` | red #cc0000, wavy underline [t] theme.css:292-296 | plain | plain | plain | no | none | E |

### 2.8 Named styles, divs and page furniture

The probes use a 40 mm top margin, Libertinus Serif 11 pt at 1.35 (pitch
14.85 pt, 9.83 pt above the baseline and 5.02 pt below in Word), P =
10.205 pt (3.6 mm), and a div style on an exact 12.1 pt pitch (9.68 pt
above, 2.42 pt below). The HTML and 0.4.0 PDF columns are the draft's
measurements, re-measured by T102 on R12's build on 2026-11-22 (Chrome's
printed page, read by Ghostscript): all within 0.02 mm except 5.6, 5.17
and 5.31, which say so. ‡ Word values are recomputed with R12's line box;
R12's 0.5.0 PDF equals them by construction (R12 §6). Under R12, HTML's
value is Word's gap − c(upper style) + c(lower style) (§3.2).

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| 5.0 | Div with 6 mm before, after a paragraph ‡ | margins collapse to the larger: 10.58 mm [d] | 0.4.0: weakness 3 replaces P, 8.57 mm [d] | 5.02 + max(10.205, 17.01) + 9.68 pt = 11.18 mm (u) | ignored | 0.5.0: PW | HPW | M |
| 5.1 | Div with 8 mm after ‡ | 12.98 mm | 0.4.0: 10.55 mm | 2.42 + 22.68 + 9.83 pt = 12.32 mm (u) | ignored | 0.5.0: PW | HPW | M |
| 5.2 | Paragraphs inside a styled div ‡ | P: 7.94 mm | 0.4.0: L + P, 7.87 mm | 0.4.0: `contextualSpacing` drops P, 4.27 mm (u) (docx/design.rs:563-569); with D1 (R12 T100): 7.87 mm (u) | – | 0.5.0: yes | indirect | M |
| 5.3 | Div spacing 1 mm (smaller than P), Alpha to Bravo ‡ | the larger, P: 8.71 mm | 0.4.0: replaces P, 3.56 mm | max(P, 1 mm): 8.84 mm (u)† | – | 0.5.0: PW | HPW | M |
| 5.4 | space_before at a page top: document start, after a forced break ‡ | kept, kept: 49.21 mm; T119: kept at the start, dropped after a forced break in print (print.css, C94) | 0.4.0: dropped, 42.54 mm; 0.5.0: kept at the start only | kept at the start, dropped after any break (R12 §2.4) | – | 0.5.0: PW; HTML keeps it after a forced break (T119); T119: yes, within 0.5 pt after c but Chrome's whole-pixel page margin (design.md exception 50); follow-up: a forced break that ends the document makes no page in any format (D66), and one inside a container is an error (D67) | none | M |
| 5.5 | Exact line 12.1 pt | 12.1 pt | 12.1 pt | 12.1 pt | – | yes | line_height | E |
| 5.6 | Line height 2.0: gaps at the paragraph's edges ‡ | half the extra on each side: 10.05 / 10.05 mm (T102; the draft read 10.34 for the first) | 0.4.0: between lines only, 8.82 / 8.82 mm | box 22 pt, 9.83 pt above the baseline and 12.17 pt below: 8.84 / 11.36 mm (u) | – | 0.5.0: PW | – | M |
| 5.7 | First baseline in a 40 mm margin ‡ | 43.64 mm (half leading) | 0.4.0: 42.54 mm (cap height at the edge); 0.5.0: 43.47 mm | 40 mm + 9.83 pt = 43.47 mm (u) | – | 0.5.0: PW | none | H |
| 5.8 | keep_with_next | `break-after: avoid`; T117: and `break-inside: avoid` | sticky | keepNext on every paragraph, which also keeps the div together; T117: and keepLines | – | partly; T117: yes (D44) | – | E |
| 5.9 | keep_together | `break-inside: avoid` | unbreakable; T117: breaks in place when taller than a page (C71) | keepLines per paragraph only; T117: keepLines on every paragraph, keepNext on all but the last (D44) | – | partly; T117: yes | – | E |
| 5.10 | frame | not applied | not applied | framePr | – | no | W by spec | M |
| 5.11 | `font = "heading"` with fonts.heading unset | theme's system-ui | body font | body font | – | partly | – | E |
| 5.12 | size | 9 pt | 9 pt | half points: 8.25 pt becomes 8.5 pt | – | yes | – | E |
| 5.13 | weight 600 | 600 | Semibold face | bold (open point 15; T117); T117: the face the PDF uses when the family's files are readable, else bold (D52) | – | partly; T117: yes with readable files | – | M |
| 5.14–16 | colour, italic, alignment | agree | agree | agree | – | yes | – | E |
| 5.17 | Heading 2 given the div's keys ‡ | 0.4.0: h2 keeps the theme's margins, 18.27 mm; R12 T99 applies the keys: 10.85 mm (T102) | 0.4.0: §8.7 L + space, 10.27 mm; 0.5.0: 11.18 mm (T102) | 11.18 mm (T102's model) | – | 0.4.0: PW | PW; H after R12 T99 | M |
| 5.18 | Named div with no design (a) | 10.58 mm | 7.20 mm | basedOn Body Text 6/6 pt: 7.33 mm (u)† | children only | partly | none | M |
| 5.19 | Built-in page number | 9 pt, from page 2, baseline 288.40 mm; T116: layer 0's footer slot, print only | 11 pt, every page, 282.05 mm; T116: layer 0's footer slot | 9 pt #59636E, every page; T116: layer 0's footer slot | every page (exception 38) | T116: yes, 8.5 pt muted, centred, every page | slots | E |
| 5.20 | header_offset 12 mm, page-2 baseline ‡ | 15.59 mm; T116 (C59): 15.61 mm (44.25 pt) at 1.35, 43.50 pt at 1.6 (case-x) | 0.4.0: 14.57 mm; 0.5.0: 15.47 mm (T102); 43.85 pt (case-x) | 15.46 mm (u, T116's model: 43.83 pt; was about 16.28 mm with the old line rule) | – | T116: yes | – | H |
| 5.21 | footer_offset 10 mm, last baseline ‡ | 285.75 mm; T116 (C59): 285.75 mm | 0.4.0: 287.02 mm; 0.5.0: 285.67 mm (T102), 285.63 mm on T116's build | 285.64 mm (u, T116's model: 809.68 pt; was about 286.26 mm) | – | T116: yes | – | H |
| 5.22 | Offsets unset, header baseline ‡ | 3.70 mm; T116 (D37): 23.47 mm | 0.4.0: 10.44 mm; 0.5.0: 13.14 mm (T102); T116 (D37): 23.47 mm | 12.7 mm plus a line (u), 16.17 mm; T116 (D37): 23.47 mm (u) | – | T116: yes, half the margin | page.header_offset | E |
| 5.23 | Furniture pitch | with design tokens, within 0.1 mm in all three; without, 6.35 / 5.08 / about 5.21 mm | | | – | partly | line_height | E |
| 5.24 | Furniture font | fonts.body, else Charter | body font | fonts.body, else Calibri | – | partly | fonts.body | E |
| 5.25 | Footer size, 0.75 × body | 8.25 pt | 8.25 pt | 8.5 pt | – | partly | – | E |
| 5.26 | Footer colour, unset | black | black | #59636E [w] | – | no | colors.muted | E |
| 5.27 | Header and Footer named styles | none applied (R12 §8) | font and line height only | only the exact line survives | – | no | – | M |
| 5.28 | Header rule position ‡ | 39.67 to 39.96 mm (margin-box border; T102); T116 (C59): the raster's 53.9–54.7 pt on case-x2 | 0.4.0: 28.57 mm; 0.5.0: 31.28 mm (T102); 54.92 pt on case-x2 | about 31.0 mm (u) with the old line rule; T116's model on case-x2: 53.86 pt with `w:space` 1, 54.86 pt with C62's | – | T116: yes | – | M |
| 5.29 | Rule 0.5 pt | yes | yes | yes | – | partly | – | E |
| 5.30 | Header image 400×100 px, natural size | 105.7 mm | 141.1 mm | 105.8 mm | – | no | image.width | E |
| 5.31 | Image gap 3 mm, header baseline ‡ | 28.57 mm; 28.84 mm on R12's build, with a recreated logo.png (T102); T116 (C59): 28.58 mm (81.00 pt, case-x3) | 0.4.0: 27.52 mm; 0.5.0: 28.47 mm (T102), 80.70 pt (case-x3) | 28.46 mm (u, T116's model: 80.68 pt; was about 29.37 mm) | – | T116: yes | – | H |
| 5.32 | right_lines, vertical | beside the last line (print); T116 (C59): beside line 1 | beside line 1 | line 1 | – | T116: yes | – | E |
| 5.33 | First and rest variants | margin boxes correct; fixed mode prints rest on page 1 | correct | titlePg | – | partly | – | M |
| 5.34 | `print = "fixed"` origin | page area | [na] | [na] | – | no | – | M |
| 5.35 | {page} / {pages} | margin boxes correct; screen and fixed mode show "of 1" | correct | fields | – | partly | – | I |
| 5.36 | Furniture on screen | spans the viewport | [na] | [na] | – | no | – | E |
| 5.37 | Per-line overrides | margin boxes cannot | per line | per run | – | partly | – | H |
| 5.38 | Furniture taller than the margin | clamped, overlaps the body | overlaps | the body moves down (R12 §8, p6) | – | no | none | M |
| 5.39 | Margins in furniture-only designs | 20/18 mm | 25 mm | 25.4 mm | 2.5cm | no | page.margin | E |

Rows 5.8, 5.9 and 5.13 as built (T117, 2026-12-02). Word's keeps come
from a keep frame: every paragraph that starts inside a block with a keep
key takes the flags, whatever its style or depth, and the frame releases
its last paragraph when it closes unless the block keeps with the next
(C70); div styles' definitions no longer carry them. A `keep_together`
block taller than a page breaks where it stands in the PDF and moves to a
new page first in Word and print (design.md exception 3). Row 5.13: the
DOCX looks the face up among the family's readable files, the PDF's font
sources in the PDF's order, and names it by its own legacy family name
(name ID 1) when that differs from the regular face's: Source Sans 3 at
600 is `w:rFonts` "Source Sans 3 SemiBold" with `<w:b w:val="0"/>` (C76,
C77); Strong inside it is looked up 300 heavier (C78), and Emph at the
same weight in italic. HTML serves Libertinus Serif's Semibold faces when
weight 600 applies to text set in that family (C79).

Rows 5.19–5.32 as built (T116, 2026-11-29). The Word values of rows 5.20,
5.21, 5.22 and 5.31 are `scripts/xfmt/word.py`'s furniture model (C64),
which reads the header and footer parts with §3's line box, at this
section's settings. Where one of T116's harness probes has the same
geometry at layer 0 (Libertinus Serif 11 pt at 1.6; case-x and case-x3 in
`tests/xfmt/`), its table reads the same baselines, Word's model against
the PDF: 43.83 / 43.85 pt for row 5.20 and 80.68 / 80.70 pt for row 5.31
(a header's baseline is its line box's top plus the ascent, 9.83 pt, at
either line height). Row 5.28's own probe is not in the tree; case-x2 (a
12 mm offset under a 40 mm top margin, at 1.6) took its place, so its
values are not comparable with R13's 31 mm. Rows 5.24–5.26: the lines'
font is the `Header` or `Footer` style's, else the body's, in all three
(D39, C63), and a slot from a layer above layer 0 takes §3.2's size and
colour (D38). Row 5.27: Word, the PDF and HTML read the two styles' font
and line height. Rows 5.33 and 5.34 stand: fixed mode's limits are
design.md exception 9. Row 5.36: screen HTML draws no slot that only layer
0 sets (D40). Row 5.38: design.md exception 37 and a `writer check`
warning (D41).

Row 5.6 corrects the draft: Word puts the extra below the text, not above,
so the larger gap follows the paragraph instead of preceding it. Row
5.4: R12's 0.5.0 PDF follows Word; HTML's forced-break case is a residual
that print CSS can remove (§3.1, T119), and since T119 does (C94). Row 5.7: the 0.5.0 PDF moves down
by the ascent minus the cap height, 0.92 mm here.

### 2.9 Inline and document-level rows

| # | Property | HTML | PDF | Word | LaTeX | Agree | Reach | SS |
|---|---|---|---|---|---|---|---|---|
| C | Div `.center` `.left` `.right` | text-align [t] theme.css:259-261; T117: layer 0's styles | ignored; T117: aligned | ignored; T117: `w:jc` | center only as the first class; T117: unchanged, `center` as any class, `left` and `right` ignored (design.md exception 42) | no; T117: yes (LaTeX: design.md exception 42) | none; fixable as default named styles; T117: styles: HPW | E |
| C | Div `.small` `.large` | .85em / 1.25em [t] theme.css:262-263; T117: layer 0's styles | ignored; T117: 9.5 / 14 pt | ignored; T117: 19 / 28 half points | \small / \large | no; T117: yes (LaTeX: exception 42) | none; T117: styles: HPW | E |
| C | `div.columns` | grid, 1.5em gap [t] theme.css:252-258 | stacked | stacked | stacked | no | none | M |
| C | Superscript, subscript | 9.17 pt; a subscript grows the line to 18.9 pt [e]; T118: 7 pt, +3 / −1.5 pt in the body, no growth (D54) | the font's sups/subs glyphs; pitch unchanged [e]; T118: 7 pt, +3 / −1.5 pt, `typographic: false` | `w:vertAlign` (u); T118: `w:sz` 14 and `w:position` +6 / −3; a lowered run grows the line 0.54 pt (exception 36) | 8 pt | no; T118: yes, every size and shift within 0.1 pt (Word's lowered-run growth apart) | none; T118: text.script_size, superscript_raise, subscript_lower: HPW | M |
| C | Strike, underline, small caps | browser, from font metrics; T118: `font-variant-caps`, ligatures kept | from font metrics; smcp | `w:strike`, `w:u`; small caps synthesised (u); T118: read synthesised, lower case 5.9 pt high against smcp's 5.1 | ulem 0.4 pt | partly | none | M |
| C | Overline, highlight (Typst sources) | overline; #fff0b3 | overline; #FFFD11 at 63 % alpha; T118: overline at the ascender (D56), `colors.highlight` (D55) | both dropped; T118: highlight as run shading in `colors.highlight` (D55), overline dropped (exception 8) | dropped | no; T118: highlight yes (shading 12.6 pt high in all three), overline PDF and HTML | none; T118: colors.highlight: HPW | M |
| C | Hard line break | `<br>` | linebreak | `w:br` | `\\` | yes | – | E |
| C | Page break | print `break-after` | pagebreak | pageBreakBefore | yes | yes | – | E |
| C | Metadata | title, author, keywords, description, lang | Info and XMP | core.xml | pdftitle and pdflang only; prints keywords | yes (LaTeX no); T118: `{date}` as written and page numbers in Western digits in every language (D38) | – | E |
| C | Author email and id | both shown, muted; T118: stacked authors (D58) | neither; T118: both, a line each in the contact look (D57) | email as a Hyperlink run; T118: email and id lines in the contact look | neither; T118: `\\\small` lines (C88) | no; T118: yes (Word's reading within 0.2 pt) | none; T118: title block: HPWL | E |
| C | `lang` ar / de | LTR; no hyphenation; T118: `dir="rtl"` from `lang` (C82), logical sides (D62); hyphenation from the key | RTL from `lang`; German patterns; T118: sides mirrored (D62), hyphenation from the key | `w:lang` only, LTR (u); T118: `w:bidi`, `w:bidiVisual`, run-level `w:rtl`; `de-DE` | LTR, English patterns; T118: unchanged (exception 49) | no; T118: yes, the PDF's and printed HTML's markers, table and code within 0.4 pt (bidi details: exception 14; fonts: exception 48) | none; T118: lang: HPW | M |
| C | page.columns = 2 | not applied | not applied | two columns, 36 pt gap | not applied | no | W | M |

The critic's corrections, kept:
- **Word widow control.** Word's effective widow control is likely on,
  although styles.xml has no `w:widowControl`. T103 measures it.
- **Image natural size.** The single image default is "the file's DPI,
  else 96". A blanket 96 dpi would split the PDF from Word for tagged
  files.
- **LaTeX hyphenation and captions.** LaTeX loads no babel or polyglossia.
  It hyphenates every language with English patterns, and its caption
  labels stay English while writer localises the in-text references.

## 3. Semantic mismatches and models

Each model is the HTML/Word behaviour the owner prefers, made exact, with
Word as the reference wherever Word has a rule (design.md §0.3). The draft
had twelve models, M1–M12. Four are now R12's (§3.1), §3.2 states HTML's
residual, §3.3 extends the model to the elements R12 leaves out, and §3.4
revises the rest.

### 3.1 What R12 replaces

| Draft model | Replaced by | Left for R13 |
|---|---|---|
| M1 Spacing between blocks | R12 §2.3, §2.5, §4.2–4.4; design.md §0.3 "Blocks and their spaces"; D1. The draft's emitter rule (`above: max(S, P)` from the previous block) and its `v(.., weak: true)` alternative are superseded by 0.5.0's `par-end` and flow mark, which carry P as a block's `below` | the elements outside the model (§3.3) |
| M2 Line edges | Word's line box (R12 §2.2; design.md §0.3 "Line box"). The CSS box is not canonical and Word has no residual. The draft's Typst formula is moot; its bottom edge also had the wrong sign, since Typst negates a length bottom edge and clamps the line at the baseline | HTML's residual (§3.2) |
| M3 Line-height values | R12 §4.1; design.md §3.3 (`lines`) and §7.4: `w:line = round(240·m/s)`, and s and A sent to Typst | bundled metrics (T106); `atLeast` lines (T103); a code line height on the mono face (T113) |
| M5 Space at a page top | R12 §2.4; design.md §0.3 "Page tops": only the document's first block keeps its space before, after natural and forced breaks alike. No non-weak `v` after `#pagebreak()` | HTML print after a forced break (T119; done, C94); the forced breaks that make no page or that the PDF cannot make (follow-up to T118 and T119; done, D66, D67) |

The HTML forced-break residual needs one print rule,
`.page-break + * { margin-top: 0 }`, after the `.page-break` rule of
print.css:5. As built (T119, C94), the rule also reaches the block after
a div that ends with the break (not a `.no-print` one, which forces no
break in print), two levels of first children (a caption and a term
among them) and the first block of each column of a `.columns` grid, at
a specificity of (0,3,0) above the design's spacing rules
(html-output.md's T119 contract change).

### 3.2 HTML line edges

CSS centres the font's content area in the line box; Word hangs it from the
ascent (design.md §0.3 "Agreement"). With the same pitch and the same
spaces, every line of an HTML style sits a constant c off Word's position
in its box, and the gap between two blocks differs from Word's by
c(lower) − c(upper). With Chrome's ascent and descent equal to Word's A
and s − A, theory gives c = (m − s)/2·size for m ≥ s and c = (s − m)·size
·(A/s − ½) for m < s.

Chrome rounds, though. Probe *residual* finds the baseline at
round(ascent in px) + floor(half-leading in px) below the box top, in CSS
px of 0.75 pt (the floor was seen only with a negative half-leading). For
body text at 1.35 the rounding turns a theoretical +0.18 pt into −0.18 pt:

| Style (Source Sans 3) | Above the baseline in Chrome | In Word | c |
|---|---|---|---|
| body 11 pt at 1.35 | 10.50 pt | 10.68 pt | −0.18 pt |
| H1 16 pt bold at 1.2 | 14.25 pt | 13.81 pt | +0.44 pt |
| H2 13 pt bold at 1.2 | 11.25 pt | 11.22 pt | +0.03 pt |
| 16 pt on an exact 20 pt | 14.25 pt | 16.00 pt | −1.75 pt |

Gaps between baselines in Chrome's screen layout, in pt:

| | body → H1 | H1 → body | body → H2 | H2 → body | body → x20 | x20 → body |
|---|---|---|---|---|---|---|
| Plain CSS | 30.60 | 21.45 | 25.79 | 18.83 | 28.79 | 26.45 |
| Word's model | 29.98 | 22.07 | 25.59 | 19.06 | 30.38 | 24.88 |
| CSS with `top: −c` per style | 29.99 | 22.05 | 25.59 | 19.03 | 30.36 | 24.88 |

A paint-time shift, `position: relative; top: −c` on each style, puts
every baseline on Word's within 0.03 pt and leaves layout untouched.
R12 §6 and design.md §0.3 "Agreement" said nothing short of giving up
`line-height` removes the residual; after R13 reported this probe, both
now say a per-style shift can, and leave generating it to R13 (D18).
Caveats:
- c must reproduce Chrome's rounding, so it depends on the CSS px grid and
  on the platform's metrics source (hhea on macOS; on Windows the win
  metrics unless USE_TYPO_METRICS is set). Source Sans 3's hhea and typo
  metrics agree (1024/−400) but its win metrics do not (934/288). On a
  screen with two device pixels per CSS px the rounding is unverified.
  T119 checked it at two, emulated in headless Chrome 158: 452 lines of
  12 harness documents sat as at one, and a paint check showed Chrome
  rounds in CSS px; a real Retina screen was not read.
- A relative shift moves paint, not boxes. On a bordered or filled block
  (quotes, code, callouts) it must go on an inner element, or the
  decoration moves with the text.
- Printed HTML still snaps every baseline to 0.75 pt, so print gains the
  mean, not each gap.
- CSS `text-box-trim` and `text-box-edge` might set the edges directly;
  that is untested in Chrome.

Decision D18 chooses between stating c per style as exception 11, and
generating the shift (T119). It chose the first; T119 generates no shift
(C93) and design.md exception 11 states c per style.

### 3.3 Elements outside R12's model: one rule

design.md §0.3's scope stops at body paragraphs, divs and the §8.7
vocabulary styles. R13 extends the same model to every block element:
1. **Each element is a block** with a space before and a space after, from
   its default named style in the built-in design (§4.2), and line boxes
   per §0.3 at its own size and line height.
2. **The larger space holds** between two blocks. A container's first and
   last children do not add their own spaces at its edges: D1's rule for
   divs, applied to quotes, callouts, list items and cells.
3. **Decorations count in all three.** A border's width, a padding and a
   rule's stroke add to the distance between line boxes. Word holds them as
   paragraph borders with `w:space`, shading and cell margins; CSS as
   border and padding; Typst as a block's `inset` and `stroke`. Typst
   paints table rules over the grid, so the PDF adds the stroke to the row.
4. **The PDF ignores Typst's built-in spacing.** Quote, raw, figure,
   equation, list and table take the style's spaces as
   `block(above:, below:)` set on each element, replacing Typst's
   built-ins, as the vocabulary styles do (design.md §6.2); `par-end`
   makes the neighbouring paragraph's P a block space, so the larger of
   the two holds (R12 §4.2).
5. **Word writes direct spacing only where no style can carry it:** the
   last item of a list, the paragraphs on either side of a table, and the
   separator between two tables.
6. **Acceptance** per element: Word ↔ PDF within 0.3 pt in the harness;
   HTML within 0.3 pt after c (§0.2).

| Element | HTML | Typst | Word | Today, Word / PDF / HTML (pt) | Task |
|---|---|---|---|---|---|
| Tight list item | `li` of a tight list | `list.item`, `enum.item` | list-item style (D17) | item → item 16.80 / 14.85 / 17.59 | T112 |
| List block | `ul`, `ol` | `list`, `enum` | direct after on the last item | tight list → paragraph 16.60 / 25.05 / 27.49 | T112 |
| Definition list | `dl`, `dt`, `dd` | `terms` | Definition Term, Definition | rows 2.17–2.19 | T112 |
| Block quote | `blockquote` | `quote` | Block Text | 25.20 / 41.25 / 27.79 in; 19.80 / 34.65 / 40.43 out | T112 |
| Rule | `hr` | `line` | Horizontal Rule | row 2.31 | T112 |
| Code block | `pre` | `raw` block | Source Code, one paragraph per line | 23.00 / 22.92 / 33.63 in; line 11.20 / 11.88 / 14.03; 19.20 / 24.22 / 34.86 out (HTML re-measured, §2.5) | T113 |
| Display math | `.math.display` | `math.equation` block | Equation | row 3.22 | T113 |
| Callout | `.callout` | callout.typ | Callout | rows 3.33, 3.34 | T113 |
| Notebook cell | cell parts | cells.typ | cell styles | row 3.45 | T113 |
| Table | `table`, `td` | `table` | Table, Compact (cells) | 27.67 / 26.73 / 35.10 in; row 19.67 / 19.00 / 19.73; 18.67 / 27.53 / 34.73 out | T114 |
| Figure, caption | `figure`, `figcaption` | `figure`, `figure.caption` | Captioned Figure, Caption | rows 1.35, 1.37 (not in R12) | T110 |
| Footnote | `.footnotes li` | `footnote.entry` | Footnote Text | rows 4.27–4.29 | T115 |
| Bibliography entry | `.csl-entry` | content written by writer (T115) | Bibliography | rows 4.36–4.39 | T115 |
| Heading, title block, contents | `h1`–`h6`, `.title-block`, `nav.toc` | `heading`, title-block, `outline` | Heading N, Title … `toc N` | undeclared Heading 3 29.0 / 30.9 / 42.7 (R12 §6) | T109 |

Headings, the title block and the contents are vocabulary styles, so they
join R12's model as soon as the built-in design declares them; T109 only
fills their values.

R12 §7 now tabulates how 0.5.0 moves these blocks in the PDF against
0.4.0 (11 pt Libertinus Serif at 1.35, P = 10 pt). Block quotes move 7.6 pt
further from the text on each side, away from Word; a figure, a table or a
one-row display equation moves 2.6 pt closer above and 5.0 pt closer
below; code lines go from 12.78 to 11.88 pt. R12 converts none of them
back and leaves one shared value per element to R13: the task in the
table's last column sets it.

### 3.4 The other models, revised

**M4. Tight lists.**
- **Model.** Items are S apart (D17; HTML's 0.25em). A list block has
  before 0 and after P, like a paragraph. A nested list sits S from its
  parent item's text and from the next item.
- **HTML.** `li + li { margin-top: S }`,
  `li > :where(ul, ol) { margin-block: S 0 }` and
  `:where(ul, ol) { margin-block: 0 P }`. The nested list's end then takes
  the next item's S, in place of theme.css:97's .35em.
- **Typst.** 0.5.0 already gives tight lists `par(spacing: 0pt)` (R12
  §4.2). Add `list(spacing: S)` and `enum(spacing: S)`. A tight list's
  paragraphs have spacing 0pt and get no flow mark from `par-end`; the
  list's P below is R12's `set block(below: P)`. Typst also puts a weak,
  attached `v(S)` before a tight list (typst-layout 0.15.1
  rules.rs:131-138 and :150-157); T112 checks the paragraph-to-list
  space against R12's T98 criterion 5. Remove the blank line the emitter
  writes between an item's text and its nested list
  (typst/emit.rs:629-648).
- **Word.** `Compact` has two roles today: Word's tight list paragraph,
  and the cell inset in the PDF and HTML (R12 §8; design.md open point 14).
  M10 gives `Compact` the table's y inset (R12's `cell-inset`), so tight
  list items take a list-item style of their own, and R12's `space_div`
  takes that style's spaces for tight items in a div (T112). D17 decides
  only the style's name and values. The item style has before 0 and
  after S, and writer writes a direct after = P on the last item of a
  top-level list (Word leaves 1.8 pt there today: 16.60 pt in R12 §8). At
  11 pt, S = 2.75 pt is after = 55 twips.

**M6. Image natural size.**
- **Model.** The file's DPI, else 96 dpi. writer reads PNG pHYs and JPEG
  JFIF density today, x and y separately and only between 10 and
  2400 dpi (src/docx/images.rs:336-438: `pixel_size` :336-361, PNG
  :371-396, JPEG :398-438). It reads no EXIF. Typst does, and consults
  EXIF first, taking the larger axis (typst-library
  visualize/image/raster.rs:366-374), so EXIF would be new in writer.
- The size is computed once, by that function moved out of src/docx, and
  written explicitly:
  - HTML: px = inches × 96, with `max-width: 100%`.
  - Typst: `image(width: inches × 72pt)`, block and inline
    (typst/emit.rs:1386-1406 writes `image(..)`; :1156-1160 wraps inline
    ones in `#box(..)`).
  - Word: EMU = inches × 914400, as today.
  - LaTeX: `width=` the smaller of the natural width and `\linewidth`.
  - Header and footer images follow the same rule.

**M7. Fonts.**
- **Model.** Each role (body, heading, mono, math) resolves to a family
  that writer ships or names, with the same fallback everywhere.
- **Option A, the target.** Ship one OFL family with TrueType outlines
  (regular, italic, bold, bold italic), plus a mono and a math font. HTML
  gets `@font-face` from the asset registry, Typst the files, Word an
  embedded copy (design.md open point 1: `w:embedRegular` in fontTable.xml
  with ODTTF obfuscation behind `[docx] embed_fonts`). TrueType outlines
  avoid the unverified CFF case.
- **Option B, interim.** Serve the PDF's Libertinus Serif to HTML through
  `@font-face` and name it in Word, which substitutes it where it is not
  installed. Check first that Chrome's metrics for that face match R12
  §2.1's Libertinus row (s 1.140, A 0.894).
- **Metrics.** Under R12 both the PDF line box and Word's `w:line` depend
  on a family's s and A, so whichever fonts are chosen, their metrics ship
  with writer (T106).
- **New key `fonts.math`.** Typst and Word (`m:mathFont` in settings.xml)
  follow it; HTML follows it outside KaTeX mode (exception 5).

**M8. Colours.**
- **Model.** One palette: text, muted, accent, link, border, code_bg,
  highlight, error, background, and
  callout.{note, tip, important, warning, caution, other}. Every element
  names a token.
- **Mapping.** CSS custom properties `--w-*`, already the model; the Typst
  design dictionary, read by lib.typ and callout.typ; Word's generated
  `w:color` and `w:shd`.
- **Word page background.** `w:background` needs `w:displayBackgroundShape`
  and prints oddly (open point 3). Instead writer draws `colors.background`
  as a page-sized picture behind the text: a 1×1 PNG of the colour with fit
  = stretch, through the background-image path (docx/furniture.rs:608-634,
  an anchored drawing with `behindDoc="1"` relative to the page; :67-129
  gives it a header part when no header slot exists). The colour is drawn
  before an image (relativeHeight 0 at :627). Row 0.16 becomes M.
- **As built (T116, 2026-11-29; C61).** As proposed: `colour_run` and
  `solid_png` in src/docx/furniture.rs write an 82-byte 8-bit sRGB PNG,
  stretched to the page behind the text at `relativeHeight` 0 (an image
  of `[page.background]` at 1), marked decorative, in every header part
  the section uses; white writes nothing. Printed HTML fills the page
  through `@page { background-color }` with `print-color-adjust: exact`
  (C60); the screen keeps the body's background (D42).
- This removes styles.xml's 59636E, 0F4761, 1F2328, D0D7DE, 8C959F,
  F6F8FA and 0969DA, callout.typ:24-28's palette, and lib.typ's #f7f7f7
  and #666666.

**M9. Relative sizes.**
- **Model.** Sizes are given in em of `text.size`, or of the style's own
  size for its spaces, and the resolver turns them into points.
- **Rounding (D19).** The resolver rounds every resolved font size to
  0.5 pt for all backends, so Word's half-point grid costs nothing and
  exception 15 disappears. Spaces stay exact: Word holds them in twips.
  docx/design.rs:126 moves to `half_points`.
- Without D19, Word differs by up to 0.25 pt per size, for example a
  0.75em footer at 11 pt: 8.25 pt becomes 8.5 pt.

**M10. Tables.**
- **Model.** Outer rule width, header rule width, a colour token, an x
  inset in em, a bold header, and a row pitch equal to the line box + 2y +
  the rule's stroke. The y inset is `Compact`'s before and after, as R12
  made it (design.md §6.2 `cell-inset`); there is no second key.
- **CSS:** `border-collapse`; `padding: y x`.
- **Typst:** `table(stroke: none, inset: (x: ..))` with `table.hline` at
  the top, under the header and at the bottom, the stroke added to the
  row; `show table.cell.where(y: 0): strong`.
- **Word:** `tblBorders` top and bottom; the header rule through
  `tblStylePr firstRow`; `tblCellMar` left and right = 20·x twips only;
  the y inset stays in `Compact`'s before and after.
- **Space around a table.** The table style has a before and an after, and
  the larger-of rule applies against its neighbours. Word cannot put
  spacing on a table, so writer writes the larger value as direct spacing
  on the paragraphs before and after it. Between two tables, and after a
  table that ends the body or a footnote, writer already writes an empty
  separator paragraph (`separate_table` and `finish_block_sequence`,
  docx/body.rs:772-785). Today it is a Normal paragraph one line tall,
  about 14.8 pt. Give it `w:before` = the space − 0.7 pt and an exact
  0.7 pt line (`w:line="14" w:lineRule="exact"`, the minimum
  docx/furniture.rs:578-580 already uses). Cells hold one paragraph of
  inlines (docx/tables.rs:270-296), so a table at the end of a cell occurs
  only in raw OpenXML. This was the draft's exception 11; it is not one.
- **Width** is D9. Tables with given column widths already agree (§2.6).

**M11. List geometry.**
- **Model.** The text starts I per level from the parent's text; the
  marker ends G before the text, right-aligned.
- **CSS:** `padding-left: I`. For an exact G, `list-style: none` and
  `li::before { position: absolute; width: W; left: calc(-W - G);
  text-align: right }` (or `right: 100%; margin-right: G`). With
  `::marker`, Chrome places the marker itself, about 8.5 pt away.
- **Typst:** `list(indent: I − W − G, body-indent: G,
  marker: box(width: W, align(right, ..)))`, with W at least the widest
  marker and I ≥ W + G. Typst starts the body at indent + marker width +
  body-indent (typst-layout lists.rs:448), so the text starts at I and the
  marker ends G before it. `enum` takes the same box through `numbering:`.
- **Word:** `w:ind left = I·level`, hanging = G, a right-aligned number
  (`lvlJc right`) and a tab.

**M12. Footnote geometry.** HTML's endnotes are exception 1. Size, pitch,
gap and separator are still shared:
- **Typst:** R12's T98 already sets `show footnote.entry: set
  par(leading: 0pt)` and `set footnote.entry(gap: note-gap)`. R13 adds
  `show footnote.entry: set text(size: ..)` with the line-box edges, since
  the entry's built-in show-set sets a 0.5em leading and a 0.85em size
  that document-level set rules cannot reach (typst-library
  model/footnote.rs:324-331), replaces the 0.85 in R12's `spacing-model`
  note gap with the design's note size, and sets
  `set footnote.entry(separator: line(length: .., stroke: ..), gap: ..,
  clearance: ..)` from the design.
- **Word:** Footnote Text, and a separator paragraph with a top border in
  footnotes.xml.
- **A regression in R12's 0.5.0, now fixed in R12.** The entry's
  show-set survived `paragraph-layout`'s `par(leading: 0pt)`. With a
  declared design (Libertinus 11 pt at 1.35), footnote lines sat
  12.62 + 4.675 = 17.30 pt apart, against 10.83 pt under 0.4.0 and wider
  than the body's 14.85 pt (probe *fn*). Adding
  `show footnote.entry: set par(leading: 0pt)` in the model branch gives
  12.62 pt (1.35 × 9.35 pt). After R13 reported it, R12 took the fix into
  T98 (R12 §3, §4.2 and §5.3), with `set footnote.entry(gap: note-gap)`,
  which keeps two notes no closer than plain Typst has them. T115 starts
  from that and sets the note gap from the design.
- **As built (T115, 2026-11-28).** The PDF as above, with the note
  number 1em in (D32) and a note's paragraphs, lists and quotes the gap
  apart (D33). Word's separator and continuation separator are one
  paragraph in footnotes.xml with a *bottom* border (C49): a 14-twip
  exact line whose border sits clearance − 14 twips − the stroke below
  the space before, and the gap as its space after; HTML's `.footnotes >
  hr` takes the same width, colour, clearance and gap (design.md §0.4,
  "Footnotes and bibliography"). Word's reading (2026-11-28) found that
  Word draws its own 144 pt separator in place of that paragraph, since
  settings.xml does not name it (design.md exception 32), grows the
  lines that hold a mark or a note's number (exception 36) and skips the
  number run's 0.05 em (exception 35). T115's follow-up (2026-11-29)
  acted on a second reading: D36's marks grow no line (exception 36
  resolved), settings.xml names the separators (`w:footnotePr`) and
  their space after is 0, since Word adds it to the first note's space
  before, and a hair space run after the number gives the 0.05 em
  (exception 35 resolved); exception 32 keeps what Word still does
  beyond the model. A third reading, of writer's own build with those
  changes, confirmed them.

## 4. Proposed single-source design

### 4.1 The built-in layer

**Layer 0.**
- `src/design/defaults/<domain>.toml` (text, fonts, colors, page, styles,
  lists, table, code, callout, image, footnotes, links) together form a
  complete `[design]` table: every key in the schema plus §4.2's additions.
- They are compiled into the binary and merged as layer 0 below the theme
  chain. `with_design_layers` (src/pipeline/mod.rs:458-503) pushes them
  first, before the theme layers built at :480-481, and `merge`
  (src/design/merge.rs:115) records a new `Origin::Builtin` for their
  keys.
- The one resolver turns em lengths into points per element, and rounds
  font sizes (D19).

**Two flags instead of one.** `declared` (src/design/resolve.rs:20)
splits:
- `user_declared`: a layer above layer 0 has a key. It drives
  `writer check`, its lints and provenance.
- The design the backends see is a view, `Design::view(APPLIED)`. A
  constant `APPLIED: Domains` lists the domains whose built-in values reach
  the backends. The view drops builtin-origin keys of every other domain
  before resolving, and its `declared` is true when anything is left.
- `APPLIED` has one bit per key group, not per defaults file: styles.toml,
  text.toml, fonts.toml, colors.toml and page.toml are each split between
  T108 and later tasks (§6.2).
- While `APPLIED` is empty, the view equals today's design, `declared`
  included, so no backend changes and every snapshot stays. Each domain
  task switches its bits on. Backends keep reading `declared`, except
  HTML, which also needs to know which values are built-in (below).

Proposed assignment of §1.4's places: the backends, src/typst/world.rs:621,
src/assets/export.rs:137 and src/design/json.rs:73 read the view's
`declared`; src/check/design.rs:43, :95 and src/check/targets.rs:42 read
`user_declared`. T105 confirms each.

**PDF.**
- writer passes the viewed design to `writer-doc`; once a domain is on,
  that is always a non-empty design.
- The package carries `writer-defaults.json`, generated from the defaults
  and checked by a test. A hand-written template that calls `writer-doc`
  without writer's input falls back to it, so the package's no-design
  branch (0.65em/1.2em) serves nobody and goes.
- R12's T98 criterion 7 (`an_undeclared_design_keeps_typsts_layout`) is
  re-specified as a test of that package-only path, and a pipeline test
  checks that a document without `[design]` gets the built-in model in Word
  and the PDF. T98 criterion 6's "not set" rows (cap height + 0.65em;
  max(0, 1.2em − (pitch − cap))) become unreachable from writer builds.
- The package has one gate per document, `settings.design.len() == 0` in
  `paragraph-layout`. Once T108 removes it, R12 §7's moves reach every
  element of an undeclared document in the PDF, including the domains not
  yet switched on: undeclared headings, quotes, code, figures, tables,
  equations and footnotes move from T108, not from their own tasks.

**HTML.**
- `tokens_css` emits every token.
- Built-in values come out as rules before the theme entries (D16), so the
  default theme's CSS and existing themes still win where the user
  declared nothing. User-declared values keep D2: after the theme, behind
  `:where([data-writer-document])`.
- One merged view cannot do this: `layout_css` writes R12's `styles_css`
  and `vocabulary_css` after the theme, and the view carries no origin per
  key. T105 therefore exposes which values are built-in, as a pair of
  views (built-in, user) or an origin per key, and HTML writes its
  generated rules twice: the built-in part before the theme, the user part
  after it.
- theme.css keeps what is HTML's own: the screen sheet (width, padding,
  responsive rules), dark mode, the nav, notebook prompt placement.
- The default theme's CSS is 13.3 KiB (13,614 B) today (theme.css
  8,743 B; print.css 1,959 B; notebook.css 2,912 B), against the 24 KiB
  budget in html-output.md:620 (§6.3, :617-625). The generated sheet
  counts toward it.

**Word.**
- styles.xml is generated from the design. assets/docx/styles.xml shrinks
  to structure: ids, names, `basedOn`, outline levels, numbering links and
  latent styles.
- numbering.xml takes its indents and bullet fonts from the list keys;
  settings.xml and docDefaults take kerning, ligatures, hyphenation and
  widow control from the text keys.

**Metrics.** `src/design/metrics.toml` holds s and A for the default and
common families, and the hhea and OS/2 typo and win ascent and descent that
Chrome uses, from which HTML's c follows (`line_shift`, the furniture's
c, C59; under D18 T119 generates no other). lines.rs uses it before
reading font files and warns once per family it cannot resolve, in place of
the silent Calibri fallback (lines.rs:19-22); the table also feeds the `lines`
input (design.md §3.3). Output then no longer depends on the fonts installed
on the build machine.

**LaTeX.** writer-template.tex takes the design through template
variables: fontspec families, sizes, geometry margins, xcolor colours,
hyperref link colours, babel or polyglossia from `lang`, and caption
labels from writer's l10n tables. Spacing follows the same model:
larger-of spaces, `\baselineskip` = pitch.

**Guard test.** A test scans backend sources and assets for colour and
length literals outside the defaults and an allowlist (T121).

**Spec edits, made by the coordinator** before T105's hand-off, as R12's
were: design.md §0.2 (§4.4 below), §0.3's scope sentence and "Scope"
paragraph, §1.1 (layer 0), §3 (the view, em lengths, rounding), §6.1
(`writer-design` always inserted), §6.2 (the no-design branch), §6.7 ("An
undeclared design reserves nothing"), §8.7 ("Absent means unchanged"),
§9.1's stale sentence (§1.3), §9.3 ("an undeclared design renders
nothing"), the byte-identity statements of §5.1 and §7.1 and the
introduction's last sentence, and a new §0.4 that holds §5's list of
exceptions.

### 4.2 Schema additions

- **Lengths** accept em: of the style's size inside a style, else of
  `text.size`.
- **`[design.text]`:** `hyphenate` (bool), `widows` and `orphans` (lines),
  `kerning`, `ligatures`, `measure` (screen line length in em),
  `screen_scale` (D8).
- **`[design.fonts]`:** `math`.
- **`[design.colors]`:** `border`, `code_bg`, `highlight`, `error`, and
  `callout = { note, tip, important, warning, caution, other }`.
- **Style keys:** `case` ("upper" or "smallcaps"), `letter_spacing`,
  `indent` (left, right), `border` (side, width, colour, gap), `fill`,
  `padding`. They apply to block styles; Word maps them to `w:caps`,
  `w:spacing`, `w:ind`, `w:pBdr` and `w:shd`.
- **Element tables** for geometry no Word paragraph style holds:
  - `[design.lists]`: `tight_spacing`, `indent`, `marker_gap`, `bullets`
    (and the list-item style, if D17 says so);
  - `[design.table]`: `rules`, `rule_color`, `inset_x`, `header_weight`,
    `header_fill`, `width` (the y inset is `Compact`'s, M10); T114 adds
    `space_before` and `space_after`, 1.5em each (§4.3's "Figure, table
    blocks" row for a table without a caption), since a
    `[design.styles.Table]` entry would collide with Word's table style
    "Table" (coordinator's C31, 2026-11-28);
  - `[design.code]`: `background`, `padding`, `radius`, `line_height`,
    `theme`;
  - `[design.callout]`: `border_width`, `fill` (a tint), `padding`,
    `radius`;
  - `[design.image]`: `dpi = 96`;
  - `[design.footnotes]`: `separator`, `gap`, `clearance`;
  - `[design.links]`: `underline`, `print_url`.
- **Default named styles:** `Heading 1`–`6`, `Title`, `Subtitle`,
  `Author`, `Date`, `Abstract Title`, `Abstract`, `Caption`, `Image
  Caption`, `Table Caption`, `TOC Heading`, `toc 1`–`3`, `Block Text`,
  `Source Code`, `Compact`, `Footnote Text`, `Bibliography`,
  `Horizontal Rule`, `Header`, `Footer`, and `center`, `left`, `right`,
  `small` and `large` for the div classes.

### 4.3 Default values

The rule, in order: the three formats agree first; then the HTML/Word
look, the less tight one, over the PDF's. Where HTML and Word disagree,
HTML's designed value is proposed. A value that is a matter of taste is an
owner decision. Points are at `text.size` 11 pt, with font sizes rounded
to 0.5 pt (D19) and spaces taken from the rounded size.

| Key | Proposed default | Resolved at 11 pt | HTML / PDF / Word today |
|---|---|---|---|
| text.size | 11pt | 11 pt | 11 pt print, 12 pt screen / 11 / 11 (D8: screen scale) |
| fonts.body, heading, mono, math | one shipped family, a sans companion, a mono and a math font (D7) | – | Charter, system-ui, Menlo, KaTeX / Libertinus, body, DejaVu, NCM Math / Calibri, Calibri Light, Consolas, Cambria Math |
| text.line_height | 1.6 (D3) | pitch 17.6 pt; `w:line` 337 (Libertinus), 270 (Source Sans 3), 315 (Calibri) | 1.6 / 14.4 pt / 14.77 pt |
| text.paragraph_spacing | 1.15em (D4) | 12.65 pt; Word after 253 twips; paragraph pitch 30.25 pt | 12.65 / 6.05 / 6 pt |
| text.justify, hyphenate | false, false; as built (T118, D60): hyphenate independent of justify | – | off, off / on, on / off, off |
| kerning, ligatures | on | – | on / on / off |
| widows, orphans | 2, 2, written explicitly; as built (T118, D59): 1 or 2 only | – | 3 / prevented / likely on |
| colors | text #23262b, muted #5c626d, accent #366b76, link #235c93, border #c8c9c3, code_bg #f2f1ec, highlight #fff0b3, error #cc0000; callouts as theme.css:17-21; background #ffffff | – | HTML theme values / black / hard-coded Word values |
| page.paper, margin | a4, 25mm (D5) | 25 mm | 20/18 mm / 25 mm / 25.4 mm |
| header/footer offset | 12.5mm, half the margin, to the line box (design.md §9.1, §9.4); as built (T116, D37): unset, so half of whatever margin applies, in all three | 12.5 mm | 4.2–12.0 pt / 30 % of the margin / 0.5in |
| page number | footer slot "{page}", centred, 0.75em, muted; page 1 numbered or not (D6); as built (T116): every page in Word, the PDF and printed HTML, none on screen (D40); a user's slot replaces it whole (D38) | 8.5 pt | page 2 on / every page / every page |
| Heading 1–6 | 1.85/1.45/1.2/1/1/1em, bold, text colour, heading font; before 2em and after 0.65em of its own size (D12); line height 1.25; keep with next | 20.5/16/13/11/11/11 pt; H1 before 41 pt, after 13.33 pt, pitch 25.63 pt | HTML values / 1.4em, 8.25 pt below / Word values |
| Title, Subtitle | 2.4em bold, heading font, centred; Subtitle 1.2em muted | 26.5 pt; 13 pt | 26.4 / 17 / 26 pt |
| Author, Date | 1em, name bold; affiliation 0.9em muted; date muted | 11 pt; 10 pt | HTML |
| Title-block close | 0.75pt border-colour rule, 2em above, 2.5em below | 22 pt; 27.5 pt | HTML only |
| Abstract | title 0.85em bold, `case = "upper"`, letter spacing 0.08em; body inset 3.5em | 9.5 pt; 38.5 pt | HTML |
| Contents | TOC Heading as an unlisted Heading 1; entries 1em, body font, 0.25em apart, 1.2em indent per level; dot leaders and page numbers in paged output (D10 for printed HTML) | 2.75 pt; 13.2 pt | – |
| Caption | 0.9em, muted, bold label, upright; images centred, tables and listings left; 0.6em from the body | 10 pt; 6 pt | HTML |
| Figure, table blocks | 1.75em / 1.5em before and after | 19.25 pt / 16.5 pt | HTML |
| Code | 0.85em mono, line height 1.5, code_bg, padding 1em, radius 0.25em; after P | 9.5 pt; pitch 14.25 pt; padding 9.5 pt | HTML |
| Inline code | 0.9em on code_bg, padding 0.1em 0.3em | 10 pt | HTML |
| Syntax palette | InspiredGitHub, one .tmTheme for all three formats | – | four schemes |
| Display math | 1.5em before and after | 16.5 pt | 51 pt / 22 pt / 6 pt |
| Callout | border 0.25em in the kind colour, no fill, padding 0.85em 1.15em, title heading font bold, 0.4em to the body, 1.5em around | 2.75 pt; 9.35 / 12.65 pt; 4.4 pt; 16.5 pt | HTML |
| Lists | tight spacing 0.25em (D17); indent 2.75em; marker gap 0.75em; bullets • ◦ ▪ (D24: • ◦ ‣); numbers "1." | 2.75 pt; 30.25 pt; 8.25 pt | HTML |
| Definitions | term bold, keep with next; description below, 1.5em indent, 0.25em below the term | 16.5 pt; 2.75 pt | HTML |
| Div classes | `center`, `left`, `right` (align), `small` 0.85em, `large` 1.25em, as layer 0's named styles; one style per div, nested divs combine (D49); divs only (D50); as built (T117) | 9.5 pt; 14 pt | HTML only, by theme rules |
| Block quote | left border 1.5pt in border colour, 1.25em gap, muted, no right inset; before 0, after P | 13.75 pt gap | HTML |
| Rule | 0.75pt, border colour, full width, 2em above and below | 22 pt | HTML |
| Table | three rules 1.5/0.75pt in text colour, bold header, inset x 0.65em, y 0.5em (`Compact`'s before and after), left; width (D9) | 7.15 pt; 5.5 pt | HTML |
| Footnotes | page foot in paged output; 0.9em; separator 33 % of the width, 0.5pt, border colour; marker 0.65em in the text colour, raised 0.25em of the text it sits in (D36, 2026-11-29, in place of T115's C45, 0.75em at the font's superscript offset; T115's C44: signed D20, markers are not recoloured, supersedes "in link colour"); note number 1em in (D32); a note's paragraphs the gap apart (D33) | 10 pt; 7 pt marker raised 3 pt (2.5 pt in a note); 10 pt | – |
| Bibliography | 0.95em; 0.75em between entries; 2em label column and hanging indent (one value, `indent.hanging`, T115's C47); citations link to their entries (D34) | 10.5 pt; 7.88 pt; 21 pt | HTML |
| Links, cross-references | link colour, underlined (0.06em at a 0.15em offset); print_url false (D11) | 0.66 pt at 1.65 pt | HTML |
| Superscript, subscript | 0.75em; raise 0.35em, lower 0.15em; no line growth; as built (T118, D54): 0.65em, raise 0.25em, lower 0.15em of the text around, each rounded half up to 0.5 pt (`text.script_size`, `superscript_raise`, `subscript_lower`) | 8.5 pt; as built 7 pt, +3 / −1.5 pt | – |
| Image | 96 dpi default, max width 100 %, centred | – | – |

Owner decisions on values, renumbered from the draft's D1–D10 (R12 holds
D1 and D2):
- **D3. Body line height:** 1.6 (HTML; proposed) or about 1.35 (Word's
  14.77 pt).
- **D4. Paragraph spacing:** 1.15em (HTML; proposed) or 6 pt (Word and
  the PDF).
- **D5. Margins:** 25 mm (PDF, Word, LaTeX; proposed) or HTML's
  20/18 mm.
- **D6. Is page 1 numbered?** HTML print says no; the PDF, Word and LaTeX
  say yes.
- **D7. Font families:** the Option A family, and Option B until it ships
  (M7).
- **D8. HTML on screen at 12 pt, or at the print size.** Screen only; it
  does not affect agreement in print.
- **D9. Table width:** full text width or content width.
- **D10. Contents in printed HTML:** shown without page numbers, or
  hidden.
- **D11. URLs printed after links** in HTML print (proposed: no).
- **D12. Heading space above:** HTML's 2em (41 pt before H1; proposed) or
  Word's tighter 18 pt.

The others are D13–D15 (§4.6), D16 (§4.1), D17 (§3.4, M4), D18
(§3.2), D19 (§3.4, M9), D20–D23 (§2.7, T111), D24–D26 (§2.4, §3.4
M11, T112), D27–D29 (§3.4 M7, rows 0.2 and 3.38, T113), D30–D31
(§3.4 M10, T114), D32–D35 (§3.4 M12, rows 4.23–4.42, T115), D36
(§3.4 M12, row 4.24, T115's follow-up), D37–D43 (§4.3, rows
5.19–5.38, T116), D44–D53 (§4.3, rows 0.26, 2.32, 4.14, 5.8, 5.9 and
5.13 and §2.9's div classes, T117) and D54–D63 (§2.9, rows 0.9, 0.10 and
0.25, §4.3, T118).

**Signed 2026-11-23** (the owner; D13 and D14 on 2026-11-22):
- As proposed: D3 1.6, D4 1.15em, D5 25 mm on every side in every
  paged output (HTML print included), D11 no, D12 2em, D15 one embedded
  package, D16 built-in values before the theme, D19 rounding to 0.5 pt.
- D6: page 1 is numbered in every format; HTML print changes.
- D7: Option B for M9. Libertinus Serif in all three, served to HTML
  through `@font-face` and named in Word; Option A stays with M7.
- D8: HTML on screen at 12 pt (16 px, as today), print at `text.size`.
- D9: tables span the full text width.
- D10: printed HTML shows the contents, without page numbers.
- D17: tight list items take a new Word style, `List Item`, before 0 and
  after 0.25em (S = 2.75 pt at 11 pt).
- D18: c stays exception 11 (§5); T119 generates no shift and keeps its
  forced breaks. As built (2026-12-03): no shift, and print.css's
  forced-break rule (C93, C94).
- T109's two open points: the title block ends with a 0.75 pt rule in the
  border colour, and the author's name is bold with the affiliation at
  0.9em in the muted colour, in all three formats.
- T103's readings are taken by the coordinator with the scripts in
  docs/dev/word-record/tools.

**Signed 2026-11-26** (the owner; T111):
- D20: with `[design.links] underline = true`, links and resolved
  cross-references are in `colors.link` with a solid, continuous
  underline (no skip-ink, no evade) at the font's own post-table
  thickness and position, in Word, HTML (screen and print) and the PDF;
  no new geometry keys. Contents entries, footnote markers, the title
  block's email and furniture links are not recoloured or underlined.
  HTML takes `from-font` if Chrome lands within 0.1 pt of Typst, else
  explicit em values from the post metrics (it did not: Chrome rounds
  thickness and offset to whole CSS px, design.md §0.4 exception 17).
  Word's placement is unmeasured. The theme's own link offset and
  thickness go; hover and focus stay.
- D21: unresolved references and citations (`[?label]`) are in
  `colors.error` (`#cc0000`), with the same underline as links, in Word,
  HTML and the PDF; Typst gains `writer-unresolved`, which the round
  trip keeps.
- D22: LaTeX takes the colours only: `writererror`, hyperref's
  `filecolor` and `runcolor`; the literal callout colorlets go, and the
  template stays byte-identical to latex-output.md §9.1.
- D23: contents entries take the text colour, without an underline, in
  every format.

**Signed 2026-11-26** (the owner; T112):
- D24: layer 0's bullets are •, ◦ and ‣, all in Libertinus Serif (▪ is
  not), drawn in the body font in every format.
- D25: a task item's box replaces its bullet, right-aligned G before
  the text; the box's font stays a residual (design.md §0.4 exception 19).
- D26: every bordered style is HTML's border box in every format: the
  indent, the stroke, the gap, then the text; Word's `w:space` holds the
  gap in whole points (exception 18). As built (T112 round 2,
  2026-11-26): on a left or right side `w:space` is the gap less Word's
  1.4 pt border offset (`WORD_BORDER_OFFSET`, read in Word), so layer
  0's quote is `w:space="12"`, not 14; top and bottom keep the gap
  (design.md §0.4 D26 and exception 18).

**Signed 2026-11-27** (the owner; T113):
- D27: HTML serves layer 0's mono font, DejaVu Sans Mono, Regular and
  Bold as WOFF under `writer/fonts/` (encoded from typst-assets' TTFs,
  as Libertinus Serif is), only to documents that have code; under
  `[html] fonts = "system"` the family is named without being served.
- D28: MathML's font is `fonts.math` (M7). Layer 0's New Computer Modern
  Math is vendored as a WOFF2 of its Book face
  (`assets/vendor/new-computer-modern-math/`, built from typst-assets'
  OTF by `scripts/vendor.sh`) and replaces Latin Modern Math under
  `[math] mathml_font = "embed"` (about 1.01 MB of base64 per page,
  against 0.52 MB). A declared `fonts.math` with files embeds those
  files; one without files is named only. The family name "New Computer
  Modern Math" is Typst's alias: an installed copy answers to
  "NewComputerModernMath" (and "NewComputerModern Math"), which Word's
  `m:mathFont` and the MathML stack under `mathml_font = "system"` name
  (T113 review; design.md §0.4 exception 25). As read (T113's Word
  record, second reading, 2026-11-27): a Word without the font sets the
  equations in Cambria Math, exactly as when Cambria Math is named, so
  `m:mathFont` keeps `fonts.math` (C19, design.md §0.4).
- D29: the PDF shows notebook prompts, as HTML and Word do
  (`[notebook] show_prompts`, row 3.38).

**Signed 2026-11-28** (the owner; T114):
- D30, columns by content: where the source gives no column widths, a
  full-width table (D9) shares the text width by its content in every
  format: HTML's automatic table layout at width 100%; the PDF's columns
  as `fr` shares in proportion to each column's measured widest line,
  falling back to Typst's `auto` columns when the content overflows the
  width; Word's `w:tblW` 5000 pct with autofit (Word's own split). Given
  widths are kept in all three. Exception 12 narrows to tables whose
  cells wrap and to Word's split (design.md §0.4). Word's split was read
  on 2026-11-28 (docs/dev/docx-validation.md, "T114 Word record"): within
  0.28 pt of HTML's and the PDF's wherever no cell wraps, so exception
  12 keeps the tables whose cells wrap.
- D31, row headers are bold: header cells in the body (a notebook
  DataFrame's index, a Typst source's header cells) take `[design.table]
  header_weight` in all three, as the head rows do; with several head
  rows all are bold and the header rule lies under the last.
- The owner allowed scripting Word to read T114's tables (a later stage
  of the task).

**Signed 2026-11-28** (the owner; T115):
- D32, the note number is indented 1em in the PDF and Word: a
  footnote's number sits 1em of the note size (10 pt at layer 0) in from
  the text's left edge, as Typst's footnote entry has it; the note's
  later lines and later paragraphs start at the left edge. The PDF
  writes `footnote.entry`'s indent from the design in points; Word gives
  a note's first paragraph `w:ind w:firstLine` 200 twips and its later
  paragraphs none. HTML's endnotes keep their numbered list (exception
  1). The value is layer 0's `[design.styles."Footnote Text"]
  indent.first_line = "1em"`.
- D33, paragraphs inside one note are the note gap apart
  (`[design.footnotes] gap`, 5.5 pt at layer 0), as two notes are, in
  all three formats; a paragraph and a list or quote in a note too.
  Blocks with their own design spaces (code, tables, callouts, display
  math, figures) keep theirs (not measured in notes).
- D34, citations link to their bibliography entries in all three
  formats, each cited item its own link, in the text colour with no
  underline (D20); the PDF drops Typst's entry → citation back-links
  (HTML and Word have none).
- D35, Word is read for T115 (the owner allowed scripting Word, as for
  T103 and T112–T114; a later stage of the task).

**Signed 2026-11-29** (the owner; T115's follow-up, the remedy that
design.md exception 36 left open):
- D36, smaller and lower footnote marks: `Footnote Reference` is 0.65em
  (7.0 pt at layer 0, in place of C45's 0.75em, 8.5 pt), and a new key
  `[design.footnotes] raise = "0.25em"` raises the mark in the body and
  a note's own number by 0.25 em of the text the mark sits in, rounded
  to 0.5 pt half up: 3.0 pt in 11 pt body text (Word's `w:position` 6),
  2.5 pt in a 10 pt note or caption (`w:position` 5), in every format.
  Word grows no line at these values, as T115's Word reading predicted
  and its follow-up readings confirmed, the last on writer's own build
  with t115-foot's 22 notes (marks 7.07–7.10 pt raised 2.99–3.01, note
  numbers raised 2.59–2.61; docs/dev/docx-validation.md, "T115
  follow-up Word record").

**Signed 2026-11-29** (the owner; T116):
- D37, an unset `page.header_offset` or `page.footer_offset` is half of
  that side's margin, in all three formats (12.5 mm under D5's 25 mm, so
  the case-* probes do not move; 5 mm on a 10 mm margin). Explicit
  offsets are kept as given. Layer 0 sets no offset, and the offset runs
  from the page edge to the furniture's line box (§4.3).
- D38, a non-empty slot or variant from any layer above layer 0 replaces
  layer 0's slot whole: nothing of the built-in footer (its alignment,
  lines, size or colour) is inherited. Themes over themes still
  deep-merge, and an explicitly empty slot still clears. A line's text
  takes `{page}` and `{pages}` as before and the document keys
  `{title}`, `{subtitle}`, `{author}` (every author's name in source
  order, joined with ", "), `{date}` (as written) and `{meta.KEY}` (any
  other front-matter key: a string, number or boolean as text, an array
  of those joined with ", ", anything else or a missing key nothing),
  filled once in Rust before the `{page}`/`{pages}` split; any other
  `{...}` stays literal. The Typst package keeps only `{page}` and
  `{pages}`, so a template calling it directly gets the document keys
  literally unless it fills them.
- D39, the page number and every header and footer line use the body
  font by default (layer 0 sets no font on `Header` or `Footer`); HTML
  and Word follow the two styles' font and line height, as the PDF does.
- D40, screen HTML draws no slot that only layer 0 sets; a user's slot
  (a letterhead, "Page {page} of {pages}") shows on screen as before. The
  built-in page number appears in print only.
- D41, furniture taller than the room its offset leaves inside the
  margin is design.md exception 37 (Word moves the body's edge; the PDF
  and HTML draw over the body), with a `writer check` warning per slot and
  variant (`design-furniture-overflow`). Layer 0 never triggers it.
- D42, screen HTML keeps today's background (`body` in `var(--w-bg)`
  fills the window); only print gains the page fill.
- D43, Word is read for T116 (rules as in T115's follow-up; prefix
  `t116-`; records in docs/dev/word-record/t116 and a "T116 Word record"
  in docs/dev/docx-validation.md), by a later stage of the task: the
  readings in rows 5.19–5.32 are Word's model's. Read on 2026-11-29:
  Word agreed with its model within 0.22 pt in y (the page number at
  800.29 against 800.44 and the PDF's 800.46, case-x's 12 mm header at
  43.70 against 43.83 and 43.85), and its two DOCX differences
  followed: a slot with a right column sets every line flush left
  (case-x4's second header line was centred), and the furniture rules'
  1.55 pt overhang at each end is design.md exception 22.

**Taken 2026-12-02 as recommended** (the owner said continue; T117; the
owner may still veto any of them):
- D44, `keep_with_next` keeps the block whole and with the next block:
  HTML writes `break-inside: avoid` beside `break-after: avoid`, Word
  `w:keepNext` and `w:keepLines` on every paragraph of the block, the PDF
  keeps its sticky block. `keep_together` is `w:keepLines` on every
  paragraph and `w:keepNext` on all but the last (rows 5.8 and 5.9).
- D45, in all three, code, callouts, list items, notebook cells, tables
  and table and listing figures break across pages, a caption above kept
  with its body; image and other figures, equations and `keep_together`
  blocks never break. print.css's blanket `break-inside: avoid` and its
  `h1, h2, h3` rule go (rows 0.26, 2.32 and 4.14).
- D46, a callout split across pages has no padding at the break, in the
  PDF as in HTML; Word cannot repeat padding.
- D47, table rows may split; inside a block with a keep key Word's rows
  take `w:cantSplit`.
- D48, design.md exception 23 (a boxed block at a later page's top, the
  bar beside a table) stays until Word is read.
- D49, a div takes one style, the first of its `custom-style` and classes
  that names one; looks combine by nesting, and `writer check` warns about
  a div that names more than one (`design-style-multiple`).
- D50, the div-class styles apply to divs only; the theme's span rules go
  with the div rules.
- D51, `Header` and `Footer` stay out of HTML's element styles; Word's
  `Footer` drops its `w:jc`, and a body paragraph styled `Header` or
  `Footer` keeps Word's 0/0 spacing (design.md exception 40).
- D52, a family whose files writer cannot read keeps the family name and
  `w:b` from 600 up in Word (row 5.13).

D53, a reading in Word for T117 (the SemiBold face with 4 and with 16
installed files, Strong inside it, the keep probes' page placements, a
centred list's number and C38's separator), was open at T117's merge: the
owner had not allowed Word to be scripted or read for T117, so every Word
value of T117 is `scripts/xfmt/word.py`'s model. The owner approved it
with D63, and T118's Word reading answered it (2026-12-03;
docs/dev/docx-validation.md, "T118 Word record"): Word names "Source Sans
3 SemiBold" for a weight-600 style and "Source Sans 3 Black" for Strong
inside it (stems 1.32 and 1.94 pt against the PDF's 1.30 and 1.90); k1,
k2, k4, k5b, k12e and k16 place every line on `word.py`'s and the PDF's
page; a centred list's number stands 190.3 pt right of the PDF's
(design.md exception 39). C38's separator was not read.

**Chosen 2026-12-03 by the owner** (T118; asked as recommended):
- D54, superscripts and subscripts take D36's route: `[design.text]
  script_size = "0.65em"`, `superscript_raise = "0.25em"` and
  `subscript_lower = "0.15em"`, each of the text the script sits in and
  rounded half up to 0.5 pt: 7.0 pt, +3.0 / −1.5 in the body, 13.5, +5.0 /
  −3.0 in Heading 1, 10.5, +4.0 / −2.5 in Heading 2, 6.5, +2.5 / −1.5 in
  a note. An explicit size and baseline in the PDF, `w:sz` and
  `w:position` in Word (never `w:vertAlign`), a length `vertical-align` in
  HTML. The note marks keep their own model (D36).
- D57, each author's email and id are shown in all formats, each on its
  own line after the affiliation, in the contact look (`affiliation_size`
  and `affiliation_color`, 10 pt #5C626D); the email stays a mailto link
  with the line's look (D20), the id is plain text. No new keys and no
  ORCID detection.
- D58, HTML stacks the authors as the PDF and Word do (theme.css's flex
  row of `.authors` goes).
- D60, hyphenation is its own key, independent of `justify`; layer 0's
  false is written explicitly in all three, so a justified PDF stops
  hyphenating unless the key is on. When on, headings, captions, notes
  and cells hyphenate; code and links (cross-references and contents
  entries included) do not (links since D65, below). Code is exempt
  through Typst's raw, HTML's `pre,code`, Word's `Source Code` and,
  after the reading, `Verbatim Char`'s `w:noProof`. Word reads
  `w:autoHyphenation` in settings.xml.
- D63, a Word reading after the change, in one session: p2's `ar`,
  `w:kern`, `w14:ligatures`, hyphenation in German, `w:widowControl` 0,
  the scripts and whether a lowered run grows its line, the highlight's
  shading, small caps, the author's id line, and T117's open D53.

**Signed 2026-12-03 (follow-up to T118 and T119; design.md §0.4):**
- D64, headings and the contents are never justified, in any format:
  they keep their style's alignment, the start by default, and follow a
  container aligned left, centre or right. The PDF needed it too: Typst
  justified a wrapped heading to its widest line. Settles design.md
  open point 17.
- D65, link text never hyphenates in any format: external links,
  autolinks, the author email, cross-references and contents entries
  (refines D60). Typst 0.15.1's own no-hyphenation default for links
  never applied, so the PDF sets it, for references and contents
  entries too; HTML `a{hyphens:manual}`; Word `w:noProof` on Hyperlink
  and on other link runs, `w:suppressAutoHyphens` on the contents.
- D66, a `:::pagebreak` with no rendered block after it makes no page in
  any format, and writer warns (`page-break-trailing`).
- D67, a `:::pagebreak` inside a list item, a quote, a callout, a
  figure, a definition list, a footnote, the abstract or a div the PDF
  makes a block is an error in every format and in `writer check`
  (`page-break-in-container`), naming the container and the line.
- C97 (the coordinator's, open to the owner's veto), the PDF reads
  `space_before` of `Table Caption`, `Caption` (a listing's) and
  `Definition Term`, the larger of it and the space above the figure or
  the list winning, as in HTML and Word.

The coordinator's C98–C110 (design.md §0.4's follow-up paragraph) set out
the rest: one pass in `prepare` (C98), Word's break before the moved divs
(C99), the link rules in HTML and Word (C100–C102), the contents and
Word's headings in containers (C103, C104), the image caption's space
below (C105), HTML's caption or term that opens a container (C106, with
design.md exception 52 for Word), the walker's fence check (C107), and
the critic's three questions taken as recommended: raw content after a
break counts as nothing (C108), a `.typ` source keeps its trailing PDF
page (C109, exception 51), and a heading style aligned `justify` is
honoured (C110).

**Signed 2026-12-06** (T121; proposed 2026-12-04, accepted by the owner
as recommended):
- D69, a guard-test allowlist row may stand as a spec constant: one
  value the spec fixes for every format, with no design key, named by
  the choice that fixed it. Such rows are C62's 0.3em gap between the
  furniture's rule and its text, C15's inline code geometry, C23's
  error box (1.5 pt, 7 % and 93 %), C12's 1.5ch gap before a code
  line's number, the furniture's 1em column gutter, §2.2's 0.75 pt
  border width for an unset width, §9.1's 0.5 pt for `rule = true`,
  D11's 85 % for a printed link's URL and §7.5's 720-twip column gap in
  Word. The alternative marks each as open, for a key that would have
  to reach every format (T116's note on the rule's gap).

The coordinator's C116 (design.md §0.4, T121 and T122's paragraph) fixes
the one literal T121 found that restated a value the design governs
where a user could not change it: Word's equation picture was scaled
by Normal's size over 11 pt after `render.rs` had set it at a declared
design's `text.size`. Seven literals stay open, each a change to a
snapshot, `writer init`'s project, layer 0's output or the resolve
order: design.md's open points 19–25.

**Signed 2026-12-06** (by the owner, after T121):
- D70, one value, written once: open points 19–25 are settled as
  recommended, and no value is written twice. The PDF and HTML must not
  move at layer 0; Word may move slightly. design.md §0.4's "One value,
  written once" records what changed, with the coordinator's C117–C126:
  Word's image em at the size of the text around it, a `Subcaption`
  style (9.5 pt at 11 pt by D19, where the PDF and HTML set 9.35 pt),
  exception 56 for the LaTeX template's frames, title gap and
  subcaption, the furniture's size and colour from the `Header` and
  `Footer` styles, `.math-source` and the narrow-screen title dropped,
  one column gap, one paper table, and the fallbacks no build reaches.
  Open points 26–28 hold what is left.
- D71, a container's last block: design.md's open point 18 is settled as
  recommended. §0.3's collapse applies to a quote's, a callout's and a
  spaced design div's last block at any depth, as it did to the first;
  the PDF is the reference and does not move (C127–C130, design.md
  §0.4's "D71 and D72").
- D72, open points 26–29 settled as recommended: Word draws every design
  from layer 0 and `styles.xml` keeps only its skeleton (C131);
  `[pdf] paper` is empty by default and an unknown paper fails `writer
  check` and every build (C132); the ten element styles are one list
  that no format gives a div, with a `writer check` warning (C133); the
  spec constants are one value in `src/design`, which the package reads
  from its input (C134); and the commented `[design]` reference block
  names every key (C135). Open points 30 and 31 hold what is left.
- D73, a container's first block: open point 30 is settled; a
  container's space before replaces its first block's at any depth, a
  style that sets only `space_after` included, in HTML (C146) and Word
  (C147), and exception 52 is retired (design.md §0.4's "D73 and D74").
- D74, a div class that is writer's HTML markup: open point 31 is
  settled; `writer check` warns `design-class-reserved`, from one
  vocabulary in `src/html/emit.rs` (C153–C155).

**Taken 2026-12-03 as recommended** (the coordinator, T118; the owner was
told and may veto any of them):
- D55, highlight is `colors.highlight` (#FFF0B3) in all three: the PDF's
  `set highlight(fill:)`, HTML unchanged, Word's run shading
  `<w:shd w:val="clear" w:color="auto" w:fill="FFF0B3"/>`.
- D56, the PDF draws an overline at the ascender, where CSS does (a `show
  overline` that leaves an explicit offset alone); Word stays design.md
  exception 8.
- D59, widows and orphans are 2 and 2 at layer 0, written explicitly in
  all three; print.css's `p { orphans: 3; widows: 3; }` goes. A user may
  give only 1 (a lone line may stand) or 2 (none does); anything else is
  an error ("expected 1 or 2 lines: the PDF and Word keep at most two").
  Word gets one switch, `w:widowControl` on if either is 2 (design.md
  exception 46).
- D61, the right-to-left languages are Typst's list (ar dv fa he ks pa ps
  sd ug ur yi) through `LangTag::is_rtl`, so HTML and Word turn where the
  PDF already turns. Direction follows `lang` only: no `dir` key.
  Per-element `lang` and `dir` stay HTML's (design.md exception 14).
- D62, a style's indents, borders and bars, the bibliography's label
  column, the definitions' indent and alignment mirror with the text
  (left = start, right = end) in a right-to-left document; page geometry
  and the page furniture stay physical (D38). HTML's design CSS uses
  logical properties; Typst flips the list marker, padding, strokes and
  insets; Word adds `w:bidi`, and after the reading the bars at
  `w:pBdr`'s right and the furniture swapped.

The coordinator's C82–C92 (design.md §0.4, T118's paragraph) set out the
rest: `dir="rtl"` on `<html>` only for those languages (C82); HTML's
constant code, KaTeX and furniture direction rules (C83); one `html{}`
rule for the typography (C84); a reference document's own
`w:autoHyphenation` wins and `writer check` reports it (C85); no Typst
`text(dir:)` (C86); HTML's script rules beside the note marks' (C87);
LaTeX's author lines, its typography and direction its own (C88,
design.md exception 49); type guards in the PDF's title block (C89); the
harness's kerning, ligatures and four cases (C90); and T117's residuals,
the PDF's kept block passing a last heading's stickiness on (C91) and
emphasis inside italic text italic in the PDF, which retires design.md
exception 45 (C92).

### 4.4 design.md §0.2 rewritten (proposed wording)

- **One set of defaults.** writer's built-in design (`src/design/defaults/`)
  is the lowest layer (§1.1) and sets every key. With nothing declared,
  every backend renders the built-in design. No backend falls back to an
  engine default for a property the design governs. The exceptions listed
  in §0.4 are the only presentational values a backend owns.
- **Unset means inherited.** A key a layer leaves unset takes the value
  from the layer below, ending at the built-in design. em lengths follow
  `text.size` or the style's size.
- **One meaning everywhere.** Each key has one model: §0.3's line box, the
  larger of two adjoining spaces, and image size from the file's DPI or 96.
  Each backend converts that model exactly, or with a residual named in
  §0.4.
- **Escape hatches win.** Unchanged, with D16 for built-in values in HTML.
- **One resolver, no literals.** As today, and backends hold no
  presentational literals; a test checks this.
- **Deterministic.** As today, and independent of the fonts installed on
  the build machine.

Of today's invariants, "Absent means unchanged" and "Unset means the
backend's default" are replaced; "Escape hatches win" stays; "One
resolver" and "Deterministic" are strengthened. §0.3 changes with them:
its whole sentence "The model applies to a **declared** design only
(§0.2): without one, the PDF keeps Typst's own leading and paragraph
spacing and HTML keeps the theme's CSS." becomes "The model applies to
every document (§0.2): without `[design]`, the built-in design applies
(§0.4).", and its "Scope" paragraph grows as each element of §3.3 joins
the model, ending with "§0.4 lists the residuals". A design
is then *user-declared* when a layer above the built-in one has a key, and
that flag serves `writer check` and provenance only.

### 4.5 Escape hatches

- **Theme CSS** still wins over built-in values: they come before the
  theme's entries (D16). A user-declared value keeps D2 and beats a theme
  rule of equal specificity. A theme that wants a different value in every
  format sets `[design]`; CSS remains for looks that are HTML's own.
- **Hand-written Typst templates.** Rules after
  `show: base.writer-doc.with(..)` still win (design.md §6.3).
  `design-tokens` and `style-tokens` now always return complete values.
- **reference.docx** still wins verbatim (design.md §7.3). `writer check`
  may note that a reference document overrides the built-in design.

### 4.6 Compatibility

- **Snapshots.** 628 files in tests/snapshots, in main and in the
  worktree. Each domain task regenerates its own share. The "absent means
  unchanged" proofs are replaced by golden snapshots of the default
  output, plus the harness's cross-format check on its reference
  documents. That retires R12's T98 criterion 12 (no snapshot changes),
  T99 criterion 8 (three snapshots change by added lines only) and T100
  criterion 6 (no other snapshot changes) as each domain switches on.
- **D13. The built-in design applies to every document.** A contract
  change after T101: documents without `[design]` change look in all three
  formats, spacing model included. It needs the owner's sign-off and a note
  to EIT, whose templates without a full `[design]` change too.
- **D14. Package version.** `@writer/doc` 0.5.0 is R12's (T97). The
  defaults need 0.6.0, so templates bump twice. The alternative is to fold
  them into 0.5.0 before any writer release ships 0.5.0 (main's 0.4.0 is
  itself unreleased; v0.3.1 embeds 0.3.0): templates bump once, but R12
  waits. If D14 folds, T107 is dropped.
  **2026-11-23:** writer v0.4.0 ships 0.6.0 (PR #92; the owner), so
  M9's defaults need a version no release has shipped: T123 moves the
  package to 0.7.0, byte-identical, before T108.
- **D15. No frozen old package.** writer embeds one package version
  (src/typst/package.rs:187-202, `embedded_dir`; :204-206,
  `is_writer_doc`), and R12's T97 rejects a second one. Proposed: keep it
  so, since neither 0.4.0 nor 0.5.0 was in a release and only out-of-tree
  templates such as EIT's are affected. The alternative is a frozen 0.5.0
  for one release that receives only the user-declared design and warns
  on import; it needs a second `embedded_dir` entry.
- **The package API** (`writer-doc`, `design-tokens`, `style-tokens`,
  rules after `show`) stays.
- **Existing themes.**
  - A theme without `[design]` changes look: it gets writer's defaults and
    R12's model in every format. The default theme is the first case.
  - A theme with `[design]` that relied on an engine fallback gets
    writer's default for that key. For example, an unset `justify` stops
    justifying the PDF.
  - Theme CSS keeps winning over built-in values (D16).
- **EIT templates.** R12's 0.5.0 obsoletes `spaced-doc`, the report's
  cover maths and letter.css:48-53 (§1.4); remove them when the templates
  move to 0.5.0. Each remaining workaround becomes double compensation when
  the matching R13 task lands, and goes in the same writer release: the
  report's contents and caption rules (T109, T110), its list and table
  rules and pdf-template items (T112, T114), and heading 4–6 spacing and
  justification (T108, T109; keep them as
  `[design.styles."Heading 4"]` if the report wants another look).

## 5. Exceptions that cannot be single-sourced

This list becomes design.md §0.4. Each item is a value a backend owns, or
a residual the model names.

1. **Footnotes in HTML.** A screen has no pages, and Chrome does not
   support CSS GCPM `float: footnote`, so HTML keeps endnotes. Size, gap
   and marker style are still shared (M12).
2. **Dark mode.** HTML only. The design defines the light palette; a later
   `[design.colors.dark]` (open point 2) could feed the dark block.
3. **Identical line and page breaks.** Chrome, Typst and Word break lines
   and pages with different algorithms. The single source fixes the
   inputs, not the break points, so justified text and page ends differ.
4. **Fonts in Word.** Word renders only installed or embedded fonts.
   Embedding is planned (M7, open point 1), so the lasting exception is
   narrower: fonts whose licence forbids embedding, CFF-only families, and
   builds with embedding off.
5. **KaTeX.** Under the default `[math] html = "katex"`, HTML keeps
   KaTeX's own fonts and its 1.21em size. Only this mode is an exception.
   writer has two other HTML math modes (config.md:66-72):
   - `html = "mathml"` sets math-core's MathML in an OpenType MATH font,
     Latin Modern Math today, inlined as woff2 when `mathml_font = "embed"`
     (src/html/document.rs:415-433). Following `fonts.math` means
     embedding the declared font there instead, at 1em.
   - `html = "image"` compiles each equation to SVG with Typst
     (src/html/math.rs:129-150, src/typst/render.rs:55-73). It follows the
     PDF once two things change: the render prelude (render.rs:13-16),
     which sets no font or size today, takes the design's math font and
     size; and the 12/11 screen scale (math.rs:143-146) does not apply in
     print.
6. **Word runs** have no padding or radius, so inline code and callout
   corners differ. (A highlighted code line is not part of this any more:
   one paragraph per code line gives Word a full-width bar, T113.)
7. **A nested quote's second border in Word.** One paragraph border per
   paragraph: the indent step can match, the second rule cannot.
8. **Overline in Word.** No run property exists.
9. **Per-line overrides in HTML margin boxes.** One string and one font
   per box (row 5.37); per-line weights need `print = "fixed"`.
10. **Screen has no pages.** No page numbers, page margins, furniture
    positions or contents page numbers. Chrome print also lacks
    `target-counter()`.
11. **HTML line edges.** CSS centres the font in the line box; Word and the
    PDF hang it from the ascent (design.md §0.3). HTML's baselines sit a
    constant c per style off in their boxes, larger for exact or extreme
    pitches (§3.2). A paint-time shift removes it in screen layout; D18
    decides whether writer generates it, and it does not (T119, C93).
    Printed HTML keeps its 0.75 pt grid either way.
12. **Auto-width tables.** CSS automatic table layout, Typst auto columns
    and Word autofit are three algorithms. Tables whose source gives column
    widths already agree (§2.6).
13. **Frames and text wrap.** Word frames (design.md §8.6) have no Typst
    equivalent, because Typst does not wrap text around floats.
14. **Right-to-left text.** Direction can be single-sourced from `lang`.
    Each engine's bidi details, such as mirrored lists and punctuation,
    remain its own.
15. **Word half points**, only if D19 is rejected: up to 0.25 pt per font
    size, once docx/design.rs:126 uses `half_points` (up to 0.5 pt today).
16. **Syntax tokenisation, a grammar-release residual.** HTML and Word
    tokenise with one SyntaxSet, two_face 0.5.2's grammars
    (src/html/highlight.rs:16-17, imported by src/docx/body.rs:11), so
    their tokens are identical. Typst 0.15.1 uses its own copy, two_face
    0.4.5's no-newline grammars (typst-library text/raw.rs:1063-1064), and
    gets the fence's language name without writer's aliases
    (src/typst/emit.rs `raw_block` :723-747, which passes the name
    through, against the aliases at src/html/highlight.rs:46-52). The
    colours differ more than the tokens: Word maps scopes onto about 30
    Pandoc-style token styles (docx/body.rs:25-63, `SCOPE_TOKENS`;
    styles.xml:55-85), and each engine has its own theme. One .tmTheme
    for Typst's `raw(theme:)`, the CSS classes and Word's run colours,
    plus a new alias map in the Typst emitter, close most of the gap
    (T113); one two_face release for writer and Typst closes the rest.

The draft had twenty items. These left the list, because each has a fix:
- **Page background in Word** (draft 3): a picture behind the text (M8,
  T116).
- **The PDF bibliography's label column** (draft 10): Typst's grid is
  hard-wired (typst-layout src/rules.rs:465-494: auto columns, a 0.65em
  gutter at :453, laid out without a grid show step, so no set rule
  reaches it).
  writer already renders bibliographies for HTML and Word
  (src/cite/render.rs); rendering the PDF's as Typst content instead of
  `#bibliography(` (typst/emit.rs:952-977), with citation links kept,
  fixes it (T115). `#cite(<key>)` (emit.rs:1366, in `citation` :1324)
  needs `#bibliography` to resolve, so citations become links to labelled
  entries, and the `--to typst` export (typst-dialect §10) changes with
  them.
- **Spacing around Word tables** (draft 11): the separator paragraph and
  direct spacing (M10, T114).
- **Semibold in Word** (draft 14): design.md open point 15 recommends
  choosing the face from `font` plus `weight` by looking the family up in
  the declared font files (T117). The residual is a family whose files
  writer cannot read. Built in T117 (C76–C78, D52): the lookup reads the
  PDF's font sources, and open point 15 is resolved.
- **Word line edges** (draft 15) became HTML line edges (item 11): under
  R12 Word is the reference.

## 6. Phased plan

### 6.1 Rules for the tasks

- Every task starts after R12's T96–T101 have merged, and depends on T101
  directly or through another task. The files R12 owns (the "Files you
  own" of docs/tasks/T96–T101: among them src/docx/lines.rs,
  src/typst/world.rs, src/pipeline/typst.rs, the package,
  src/html/design.rs, src/docx/{body,columns,design,styles}.rs, their
  tests and snapshots, and the guide pages) are owned here only by tasks
  that depend on the R12 task that owns them.
- No file is owned by two tasks of the same wave. The domain tasks
  (T108–T118) all edit theme.css, lib.typ, styles.xml and shared
  snapshots, so they run one per wave, and T119 (src/html/design.rs,
  print.css) runs after them.
- Line numbers in "Owns" are main's at `5890724f`. Where R12 changes a
  file, the task names the function or rule instead; the coordinator
  re-cites them when R12 merges.
- design.md belongs to the coordinator, as in R12. Each "Before hand-off"
  line says what the coordinator prototypes, measures and edits first.
- Acceptance uses the harness (T102) and §0.2's tolerances: Word ↔ PDF
  within 0.3 pt; HTML screen layout within 0.3 pt after c; printed HTML
  positions within 0.5 pt; Word XML exact. Word rendering is the owner's
  (T103).
- Sizes: S about half a day, M about a day, L two to three days.
- Milestone: M9 ("One set of defaults"), the next free one; R12's
  T96–T101 stay in M8.
- scripts/waves.py matches only two-character IDs (`\bT[0-9A-F]{2}\b`,
  :26-29), so it cannot parse T100 onward. The table below was computed
  from the task files' "Depends on" rows by the stack's check script;
  widening waves.py's pattern is the coordinator's, before T102.
- §6.2 summarises each task; the task files in docs/tasks are
  authoritative for owned files, steps and acceptance.

| wave | tasks | parallelism |
|---|---|---|
| 26 | T102, T103, T104, T105, T107 | 5 |
| 27 | T106 | 1 |
| 28 | T108 | 1 |
| 29 | T109, T120 | 2 |
| 30 | T110 | 1 |
| 31 | T111 | 1 |
| 32 | T112 | 1 |
| 33 | T113 | 1 |
| 34 | T114 | 1 |
| 35 | T115 | 1 |
| 36 | T116 | 1 |
| 37 | T117 | 1 |
| 38 | T118 | 1 |
| 39 | T119 | 1 |
| 40 | T121, T122 | 2 |

### 6.2 Tasks

**T102. Cross-format measurement harness.** M. Depends on T101.
- **Owns:** scripts/xfmt/ (the DevTools-protocol print and layout readers,
  the Ghostscript baseline reader, a runner), tests/xfmt/ (reference
  documents and expected tables), docs/dev/xfmt-harness.md.
- **Does:** builds each reference document in all three formats, reads
  PDF baselines, HTML screen-layout baselines (print media emulated) and
  printed-HTML positions, and prints one table per document with the
  tolerances of §0.2. It automates R12 §9's commands.
- **Accept:**
  - It reproduces R12 §6's and §8's PDF and HTML columns within 0.05 pt,
    and §3.2's "plain CSS" row.
  - Printed-HTML baselines, measured from the top of their page, all lie
    on the 0.75 pt grid within 0.01 pt (Ghostscript `txtwrite -r7200`).
  - It never uses Chrome's one-shot `--dump-dom`, `--print-to-pdf` or
    `--screenshot`, which hang on the owner's machine, and leaves no Chrome
    process behind: Chrome runs with its own `xfmt-chrome` profile, and
    `pgrep -fl xfmt-chrome` prints nothing after a run.
  - A full run takes under two minutes.
- **Before hand-off:** the coordinator commits R13's probe tools as
  reference code, with `baselines.py` switched from `-r720` to `-r7200`,
  runs them on R12's p3 build, and records the expected tables and the
  number of result lines.

**T103. Word record, the remainder (run by the owner).** M. Depends on
T101.
- **Owns:** docs/dev/docx-validation.md (a new dated record),
  docs/dev/word-record/ (the DOCX inputs and the readings).
- **Measures** in Word for Mac what R12 §2 did not:
  - where `atLeast` lines place their extra;
  - the widow-control default with no `w:widowControl`;
  - s and A for Calibri, Calibri Light, Consolas and Cambria Math;
  - lists (tight and loose items, nested lists, the last item), block
    quotes, code (one paragraph per line), tables (stroke, the 0.7 pt
    separator paragraph), footnotes, captions and equations.
- **Accept:** every item has a measured value, with the Word version and
  zoom recorded, next to R13's prediction (u). Differences over 0.3 pt are
  flagged for the task that uses them.
- **Before hand-off:** the coordinator builds the DOCX inputs with main's
  release binary after T101, writes the predicted value for each reading,
  and prepares the reading sheet.

**T104. HTML paragraph-rule fix.** S. Depends on T101.
- **Owns:** src/html/design.rs (the paragraph part of `layout_css`),
  tests/html_design.rs (the existing assertion of the rule at :57, and new
  tests), and the snapshots whose CSS contains the rule (at main only
  html_design__letter_theme.snap).
- **Does:** `text-align` moves to `[data-writer-document]`; the paragraph
  margin goes under `:where()`, with last-child resets for quotes,
  abstracts, cells and callouts.
- **Accept** (probe *center*): the subtitle, the date and `.center > p`
  are centred; the last children have margin 0; `.date` keeps its 1em top
  margin; `justify = true` still justifies body paragraphs; R12's p3 HTML
  positions are unchanged within 0.05 pt.
- **Keep:** R12's T99 vocabulary rules still come after this rule in
  `layout_css`, and none has lower specificity than its `:where()` margin
  rule. T99 makes `p.subtitle`,
  `p.author` and `p.date` take Title's alignment partly because of this
  rule's `text-align`; that stays unless T99's tests show it redundant.
  The seven T99 tests at the end of tests/html_design.rs stay green.
- **Before hand-off:** the coordinator prototypes the CSS in probe
  *center* and records the computed styles before and after.

**T105. Built-in defaults layer: contract first, behind a switch.** L.
Depends on T101, and D13 for the contract.
- **Owns:** src/design/** (new `defaults/`, merge.rs, mod.rs, parse.rs,
  resolve.rs, json.rs, template.toml), src/pipeline/mod.rs
  (`with_design_layers`), src/check/design.rs, src/check/targets.rs,
  src/cli/mod.rs and src/cli/dump.rs (a `writer dump --design --defaults`
  flag), docs/spec/cli.md (that flag's paragraph), tests/design_config.rs,
  tests/design_defaults.rs (new).
- **Does:** the defaults files with every key and §4.2's additions;
  layer 0 with `Origin::Builtin`; em lengths in the parser; the
  `user_declared` flag and `Design::view(APPLIED)` with `APPLIED` empty,
  one bit per key group; a way for HTML to tell built-in values from the
  user's (a pair of views or an origin per key, §4.1); the assignment of
  §1.4's places to the two flags.
- **Accept:**
  - All 628 snapshots unchanged.
  - A property test: `view(NONE)` equals the design resolved without
    layer 0, `declared` included, for every fixture design.
  - The dump lists every key, with origin `builtin` where no layer sets
    it.
  - Parse tests cover em lengths in styles and at the top level.
  - Each of §1.4's places is assigned to one flag in a comment or test.
- **Before hand-off:** the coordinator writes the design.md edits of
  §4.1, prototypes `view` and runs the full suite with `APPLIED` empty
  (counting result lines), and has D13 signed.

**T106. Bundled line metrics and a missing-family warning.** M. Depends
on T103 (Calibri's A) and T105.
- **Owns:** src/docx/lines.rs, src/design/metrics.toml (new),
  src/design/metrics.rs (new; one `mod metrics;` line in T105's
  src/design/mod.rs), src/check/design.rs (the warning), the lines unit
  tests, tests/design_metrics.rs (new).
- **Does:** lines.rs and the `lines` input take s and A from the table
  before reading font files; one warning per family it cannot resolve.
  The table also holds the hhea and OS/2 typo and win ascent and descent,
  for T119's c (under D18 none; `line_shift` reads them for the
  furniture, C59).
- **Accept:** probe (h) writes byte-identical DOCX with and without the
  fonts installed (`w:line` 296, not 275); R12 §2.1's values within 0.001;
  exactly one warning per unknown family.
- **Before hand-off:** the coordinator computes s and A with metrics.py
  for the default and common families, checks them against R12 §2.1, and
  prepares probe (h).

**T107. `@writer/doc` 0.6.0, no behaviour change.** S. Depends on T101
and D14 (dropped if D14 folds the defaults into 0.5.0).
- **Owns:** the occurrences of the package version that R12's T97 owned:
  typst.toml, src/typst/mod.rs, src/typst/includes.rs, the template's
  import line, the guide and example imports, the test fixtures, and the
  23 import snapshots.
- **Accept:** only the version changes; every other snapshot is
  byte-identical.
- **Before hand-off:** D14 decided; the coordinator lists every 0.5.0
  occurrence, as for T97.

**T108. Body text, fonts, page and colours: the first switch.** L.
Depends on T102, T104, T105, T106, T107; D3, D4, D5, D7, D8, D13, D16,
D19.
- **Owns:**
  - src/design/defaults/{text,fonts,page,colors}.toml, their `APPLIED`
    bits, and src/design/resolve.rs (D19's rounding);
  - src/html/design.rs (`tokens_css`; built-in rules before the theme,
    D16), src/html/styles.rs;
  - theme.css:1-8, :9-24 and :48-56; print.css:1-4 and :12-31;
  - theme.css:96 (drop `p` from the selector list; T112 keeps the rest);
  - lib.typ's font, size, colour and page setup (`layout`, `writer-doc`)
    and `paragraph-layout`'s no-design branch (R12's T98); design.typ's
    fallback; assets/typst/writer-doc/writer-defaults.json (new);
    src/typst/world.rs;
  - styles.xml docDefaults, Normal, Body Text and First Paragraph;
    src/docx/design.rs (docDefaults, margins :438-441, :126 to
    `half_points`);
  - tests/typst_spacing.rs (`an_undeclared_design_keeps_typsts_layout`,
    re-specified), tests/design_defaults_json.rs and
    tests/pipeline_defaults.rs (new);
  - the snapshots that change, and golden snapshots of
    tests/xfmt/case-a.md.
- **Does:** besides the four domains, removing the package's one gate puts
  every element of an undeclared document under §0.3 in the PDF (§4.1);
  HTML writes the built-in rules before the theme and the user's after it.
- **Accept:**
  - tests/xfmt/case-a.md: pitch, paragraph gap and first baseline agree
    Word (u) ↔ PDF within 0.3 pt (17.6 and 30.25 pt under the proposed D3
    and D4); HTML screen layout agrees within 0.3 pt after c.
  - Margins, text colour and link colour are equal in all three; nothing
    is justified.
  - A test checks that writer-defaults.json equals the built-in design.
  - The default theme stays within 24 KiB.
  - The PDF snapshots of undeclared documents with headings, quotes, code,
    figures, tables, equations or notes change by R12 §7's amounts, and
    the PR lists them.
- **Before hand-off:** the decisions above are made; the coordinator
  prototypes the switch for these four domains, computes the Word (u)
  values, commits probes (a) and (b) as tests/xfmt/case-a.md and
  case-b.md, and measures case (a) with the harness.

**T109. Headings, title block and contents.** M. Depends on T108; D10,
D12.
- **Owns:** the heading, title, abstract and contents styles in
  defaults/styles.toml; the style keys `case`, `letter_spacing`, `indent`,
  `border`, `fill` and `padding` (src/design) and their emission in every
  backend; theme.css:69-80, :112-143 and :266-276; print.css:8 (D10);
  lib.typ's `title-block`, `styled-title-block`, `abstract-block` and
  heading rules; design.typ's `style-text` (case, tracking) and the style
  block (inset, stroke, fill); styles.xml's heading, title and TOC styles;
  src/docx/design.rs (`style_xml`'s run and paragraph properties:
  `w:caps`, `w:spacing`, `w:ind`, `w:pBdr`, `w:shd`); src/html/design.rs
  (the six keys, rules for `.abstract-title` and `.toc-title`);
  snapshots.
- **Accept:** H1–H6 sizes, weights and colours equal in all three; body →
  H1 and H1 → body Word (u) ↔ PDF within 0.3 pt, HTML within 0.3 pt after
  c; the title in the heading font at 26.5 pt everywhere; contents leaders
  and page numbers in the PDF and Word.
- **Before hand-off:** D10 and D12 decided; the coordinator measures the
  heading and title-block gaps with the harness on a prototype.

**T110. Captions, figures and images.** M. Depends on T109, and T120
(both edit src/latex/).
- **Owns:** defaults/image.toml and the caption styles; theme.css:64-67
  and :171-176; lib.typ's figure and caption rules; a shared natural-size
  module (moved from src/docx/images.rs:336-438) and src/docx/images.rs;
  src/html/emit.rs and src/typst/emit.rs image sizes (block and inline,
  :1386-1406 and :1156-1160); src/latex/ image widths; styles.xml Caption,
  Image Caption, Table Caption and Captioned Figure.
- **Does:** Typst writes the smaller of the natural width and the
  region's (`layout` and `calc.min(W, region.width)`), since an explicit
  `image(width:)` does not clamp.
- **Accept:** an untagged 400×200 px image is 300 pt in all three and a
  600×300 px pHYs 300 dpi image is 144 pt; an image wider than the text
  fills the text width in all four formats; caption size, colour and
  alignment equal; PDF table captions left-aligned; body → caption and
  caption → body Word ↔ PDF within 0.3 pt.
- **Before hand-off:** the coordinator moves the size function in a
  prototype and measures caption gaps.

**T111. Links and colour palette.** M. Depends on T110; D11.
- **Owns:** the colour additions in defaults/colors.toml and
  defaults/links.toml; styles.xml's colour literals outside the token
  styles (T113); lib.typ's link, ref and footnote-marker rules;
  callout.typ:24-29; theme.css:14-24 (palette tokens, after T108),
  :87-94 and :292-296; print.css:7 and :20-30.
- **Accept:** no colour literal is left in styles.xml, lib.typ or callout.typ
  outside the coordinator's list; tests/xfmt/case-b.md's muted and accent
  reach all three; links and cross-references are coloured and underlined in
  all three; unresolved references are red in all three.
- **Before hand-off:** D11 decided; the coordinator lists every colour
  literal with its token.

**T112. Lists, quotes, rules and definitions.** M. Depends on T103,
T111; D17.
- **Owns:** defaults/lists.toml and the list-item, Block Text, Definition
  and Horizontal Rule styles; theme.css:96-110; lib.typ's list, enum,
  terms, quote and line rules; src/typst/emit.rs (the nested-list blank
  line, :629-648); numbering.xml and src/docx/numbering.rs (indents from
  the design); styles.xml's new list-item style, Block Text, Definition
  and Horizontal Rule; src/docx/body.rs (the last item's direct after, and
  R12's `space_div` for tight items) and tests/docx_div_spacing.rs
  (`tight_list_items_in_a_div_keep_compact_spacing`); src/html/design.rs
  (list rules); snapshots.
- **Accept:** R12 §8's list and quote rows Word ↔ PDF within 0.3 pt, HTML
  within 0.3 pt after c; indent per level within 0.5 pt; the same bullet
  glyphs; Word XML as M4 and M11.
- **Before hand-off:** D17 decided and T103's list and quote readings in;
  the coordinator prototypes Typst's list spacing and the HTML rules and
  measures R12 §8's rows.

**T113. Code, math, callouts and cells.** L. Depends on T103, T112.
- **Owns:** defaults/code.toml, defaults/callout.toml and `fonts.math`;
  theme.css:178-250; notebook.css; lib.typ's raw and listing rules (one
  variant); callout.typ; cells.typ (spacing only); styles.xml Source Code,
  Verbatim Char, token, Callout, Equation and cell styles;
  src/docx/body.rs (one paragraph per code line, :613-623, :689, :693;
  token styles, `SCOPE_TOKENS` :25-63); assets/typst/writer-doc/
  writer.tmTheme (new, read by HTML and Word through `vendor::get_str`);
  src/html/highlight.rs; src/typst/emit.rs (a new alias map in
  `raw_block`, :723-747); src/html/math.rs, src/typst/render.rs and
  src/html/document.rs (math fonts and sizes per mode).
- **Accept:** R12 §8's code rows Word ↔ PDF within 0.3 pt, HTML within
  0.3 pt after c; callout colours equal; line numbers no longer shrink a
  listing; a highlighted line is a full-width bar in Word; the math font
  follows `fonts.math` in the PDF, Word and the `mathml` and `image`
  modes.
- **Before hand-off:** T103's code and equation readings in; the
  coordinator prototypes the per-line code paragraphs and the shared
  .tmTheme and measures.

**T114. Tables.** M. Depends on T103, T113; D9.
- **Owns:** defaults/table.toml; theme.css:154-169; design.typ's
  `cell-inset` (R12's y inset; the x inset and the stroke join it); the
  table rules it adds to lib.typ's `paragraph-layout` beside R12's
  `empty-cell`; styles.xml's Normal Table (:53, `tblCellMar`) and Table
  (:54) styles; src/docx/tables.rs; src/docx/body.rs
  (`separate_table`, `finish_block_sequence` and direct spacing around
  tables); src/typst/emit.rs (tables); src/html/design.rs (table rules);
  snapshots.
- **Accept:** three rules of 1.5/0.75 pt in all three; R12 §8's table rows
  Word ↔ PDF within 0.3 pt with the stroke counted, HTML within 0.3 pt
  after c; `tblCellMar` holds x only; the space between two tables is
  exact in the XML.
- **Before hand-off:** D9 decided and T103's table readings in; the
  coordinator prototypes the stroke in Typst rows and measures.

**T115. Footnotes and bibliography.** L. Depends on T103, T114.
- **Owns:** defaults/footnotes.toml, Footnote Text and Bibliography;
  theme.css's footnote and `.csl-entry` rules; lib.typ's
  `footnote.entry` rules; design.typ's `spacing-model` (its 0.85 note
  size becomes the design's); src/typst/emit.rs (`bibliography` :952-977
  as content, and `citation` :1324, whose `#cite(<key>)` at :1366 needs a
  target then; also `--to typst`); src/cite/render.rs only if the IR
  needs a label; styles.xml Footnote Text, Footnote Reference and
  Bibliography; the footnotes.xml separator.
- **Accept:** note size, pitch and gap Word ↔ PDF within 0.3 pt; the label
  column and hanging indent equal in all three; citation links kept in the
  PDF.
- **Before hand-off:** the coordinator prototypes the PDF bibliography as
  content, with links, and measures footnote pitch.

**T116. Furniture, page numbers and page background.** M. Depends on
T115; D6.
- **Owns:** the default page-number slot; html/design.rs's furniture
  rules and print.css:1-2; lib.typ's `furniture-background` (its header
  and footer offsets);
  src/docx/furniture.rs; src/docx/design.rs's offsets (:442-443); the Word
  page-background picture.
- **Accept:** page-number baselines Word (u) ↔ PDF within 0.3 pt and
  printed HTML within 0.5 pt; a 12 mm `header_offset` gives the same
  page-2 baseline in Word (u) and the PDF within 0.3 pt;
  `colors.background` fills the page in all three.
- **Before hand-off:** D6 decided; the coordinator prototypes the
  background picture and recomputes rows 5.20–5.22, 5.28 and 5.31.

**T117. Div-class styles, weights and keep rules.** M. Depends on T116.
- **Owns:** the `center`, `left`, `right`, `small` and `large` styles in
  defaults/styles.toml; theme.css:259-263 (removed); src/docx/design.rs
  (the face chosen from `font` plus `weight`, open point 15);
  src/docx/body.rs (R12's `record_div_paragraph` and `space_div`, and
  `ParaProps.keep_next` at :338 and :537: keepNext on every paragraph of
  a `keep_together` div but the last, and on the last only for
  `keep_with_next`, written when the div closes) and
  tests/docx_div_spacing.rs.
- **Accept:** `::: {.center}` is centred and `.small` is 0.85em in all
  three; rows 5.8 and 5.9 behave alike in the XML; `weight = 600` selects
  a semibold face in Word when the family's files are readable.
- **Before hand-off:** the coordinator prototypes the face lookup.
- **As built (2026-12-02; D44–D52 taken as recommended, D53 open):**
  `APPLIED` gains `DIV_CLASSES`; the five styles are layer 0's
  (styles.toml), theme.css's div-class and span rules go, and print.css
  keeps only image figures and equations whole (D45). The PDF's
  `writer-styled` makes no block for a style without a space, box or keep
  key (C68), `writer-doc` sets `text(overhang: false)` (C73), table and
  listing figures break with a sticky caption, and `kept-block` measures a
  kept block (C71). Word inherits a div's alignment and size (C69), gives
  a spaced div's space to a heading, rule or code at its edge (C74), and
  writes its keeps from a keep frame (C70); src/docx/lines.rs looks the
  face up (C76–C78). The harness models Word's keeps and adds x rows for
  aligned lines (C80): case-y, case-y2 and 18 keep probes; all 60 tables
  as recorded, 1455 rows compared, 15 outside tolerance, each explained
  in design.md §0.4 (exceptions 3, 23 and 39–44).

**T118. Language, hyphenation, widows and inline details.** M. Depends
on T103, T117.
- **Owns:** the `hyphenate`, `widows`, `orphans`, `kerning` and
  `ligatures` keys; direction from `lang` (`dir` in HTML, `text(dir:)` in
  Typst, `w:bidi` and `w:rtl` in Word); settings.xml `autoHyphenation`;
  `w:kern`, `w14:ligatures` and `w:widowControl`; the superscript and
  subscript model; highlight and overline; author email and id rendering.
- **Accept:** probe p2's `ar` is right to left in all three; German
  hyphenation is off by default in all three and on with the key
  (`hyphens: auto` in HTML); superscript and subscript sizes are equal.
- **Before hand-off:** T103's widow reading in; the coordinator runs
  probe p2.
- **Done. As built (2026-12-03; D54, D57, D58, D60 and D63 the owner's,
  D55, D56, D59, D61 and D62 taken as recommended; C82–C92):** `APPLIED`
  gains `TYPOGRAPHY` and so equals `Domains::ALL`; layer 0 adds
  `script_size`, `superscript_raise` and `subscript_lower` beside the five
  keys, and `widows` and `orphans` take 1 or 2 only. The PDF: `typography`
  and `inline-layout` in lib.typ (hyphenation, kerning, ligatures, widow
  and orphan costs, the scripts, highlight, overline at the ascender,
  `show emph`), the sides mirrored in a right-to-left document, no
  `text(dir:)`; `kept-block` passes a last heading's stickiness on (C91).
  HTML: one `html{}` rule, the script rules with `--_script-base`, the
  constant code, KaTeX and furniture direction rules, logical properties,
  `dir="rtl"` from `lang`, stacked authors, and print.css's three-line
  widows and orphans gone. Word: `w:kern`, `w14:ligatures` and
  `w:widowControl` in docDefaults, `w:autoHyphenation` in settings.xml,
  `w:lang` with its region, `w:noProof` on Verbatim Char, the scripts as
  `w:sz` and `w:position`, highlight shading, the author id line, and
  for right-to-left text `w:bidi`, `w:bidiVisual`, run-level `w:rtl`
  (src/docx/bidi.rs), the bars at `w:pBdr`'s right and the furniture
  mirrored. LaTeX: the email and id lines. Probe p2's `ar` is right to
  left in all three; German hyphenation is off by default and on with the
  key; the scripts' sizes and shifts are equal within 0.1 pt. The harness
  adds kerning pairs, ligatures, Word's small caps and lowered-run growth
  and the cases l1, l2, l3 and l3b: all 64 tables as recorded, 1638 rows
  compared, 24 outside tolerance: l2's nine Word rows (design.md
  exception 36) and the 15 recorded before T118. New exceptions 46–49; 45
  retired. After review: the Typst emitter writes emphasis nested in
  emphasis as `#emph[..]` (C92 from Markdown too); Word swaps an aligned
  column's `w:jc` in right-to-left text, and the Typst dialect keeps
  Typst's absolute `left` and `right` (D62); `authors: none` or `auto` is
  no author in the PDF, as in HTML.
- **Follow-up (2026-12-03; D64, D65 signed, C103, C104 and C110):**
  headings and the contents are never justified in any format (the PDF
  had justified a wrapped heading), and links, references and contents
  entries never hyphenate (T118's `show link` rule hyphenated them and
  Typst's own default never applied); Word's link and heading settings
  are not read yet (design.md exception 47). The harness adds j1.

**T119. HTML print: forced breaks and line-edge compensation.** S, or M
if D18 compensates. Depends on T118; D18.
- **Owns:** print.css (`.page-break + *`), src/html/design.rs (the
  per-style shift, and the forced-break rule where it depends on c, from
  T106's ascent and descent columns), tests/html_design.rs.
- **Accept:** after a forced break, the first printed baseline equals the
  PDF's plus the first block's c within 0.5 pt (without D18's shift), or
  the PDF's within 0.5 pt (with it). If D18 compensates: the screen-layout
  gaps of the
  harness's reference documents equal Word's model within 0.1 pt.
- **Before hand-off:** D18 decided; the coordinator generates c per style
  from §3.2's probe and checks it on a two-pixel-per-px screen.
- **Done. As built (2026-12-03; S; D18 as signed, C93–C96 the
  coordinator's, open to the owner's veto):** no shift (C93): c stays per
  style as design.md exception 11, which now lists layer 0's c in print
  and on screen, and src/html/design.rs is unchanged (`line_shift` stays
  the furniture's c, C59). print.css gains one rule (C94):
  `margin-top: 0` on the block after a `.page-break` or after a div that
  ends with one (not a `.no-print` div), on its first and second first
  children of an element list that names a caption and a term and
  spares a display equation's inner math, and on each `.columns`
  column's first block, at a specificity of (0,3,0). A printed
  `.cell-prompt` is `text-align: start` (C95). tests/default_theme.rs
  (added to T119's files) and tests/html_design.rs check the rule, its
  matches on rendered HTML and that no design rule with a top margin
  outranks it (C96); tests/html_tables.rs and the letter's snapshot
  follow. Acceptance: after a forced break the first printed
  baseline equals the PDF's plus c within 0.5 pt for a paragraph, list,
  quote, definition list, styled div, H1–H3, captioned table, listing,
  image caption, code and cell; a table without a caption (−0.62), a
  callout (−0.72), a display equation (−0.73, by hand) and the paragraph
  after a rule (−0.62) print just outside, by Chrome's whole-pixel
  `@page` margin (25 mm = 94.488 px → 94) and its 0.75 pt grid, new
  design.md exception 50, as case-s, k5b and k8 already did at natural
  page tops. The two-pixel check ran emulated in headless Chrome 158: 452
  probed lines identical at one and two device pixels per CSS px, and
  §3.2's floor rule holds for positive half-leading too; a real Retina
  screen was not read. The harness adds t119/b1, b2 and b3 (b3: 30 pt
  before a table's and a listing's caption and a definition list's
  term, which print at the layer-0 tops) and records p5 and p6 again
  (their page-2 tops 39.00 against 39.02 and 42.75 against 42.15, from
  56.25 and 54.75): 67 tables as recorded, 1796 rows compared, 27
  outside tolerance (b1's two and b2's three under exception 50, and
  the 22 recorded before). T119's review added `figcaption` and `dt` to
  the element list and the `.no-print` exception, said in html-output.md
  and the theme README that a theme which stops `.page-break` from
  breaking must override the rule, and added to exception 50 the empty
  last page a trailing forced break gives the PDF and Word but not
  printed HTML (pre-existing). Gates: `cargo fmt --check`, clippy and
  `cargo doc` with `-D warnings` and `cargo build --release` clean;
  `cargo test`: 123 result lines, 2513 passed, 0 failed, 3 ignored; the
  harness's unit tests 81 and 21.
- **Follow-up (2026-12-03; D66, D67 signed, C97 and C98–C109):** a
  forced break that ends the document is dropped with a warning and one
  inside a container is an error, in every format and in `writer check`
  (one pass, src/check/breaks.rs), so exception 50 loses both clauses;
  the PDF reads a caption's and a term's space before (C97) and an image
  caption's space after (C105), and HTML drops a caption's or a term's
  space at a quote's or a spaced div's top (C106; Word keeps it,
  exception 52). The harness adds b4 and b5: 70 tables as recorded,
  1863 rows compared, 32 outside tolerance.

**T120. LaTeX consumes the design.** M. Depends on T108.
- **Owns:** assets/latex/writer-template.tex, src/latex/ (except the
  image widths, T110), src/pipeline/latex.rs (`render_detailed` at :34
  and :104 gets the design), src/check/targets.rs (its `render_detailed`
  call, :97), tests/latex_pipeline.rs (the `render` calls) and the
  latex_* snapshots.
- **Accept:** a tests/xfmt case built with and without its `[design]`
  gives two `.tex` files that differ in margins, sizes and colours; a unit
  test on `render_context` shows the template values equal the resolved
  design's (no TeX engine needed); caption labels follow `lang`;
  `hypersetup` carries the author, keywords and subject.
- **Before hand-off:** the coordinator maps each template variable to a
  design key.

**T121. Guard test.** S. Depends on T119, T120.
- **Owns:** tests/no_presentational_literals.rs.
- **Accept:** passes on main, and fails when a colour or length literal is
  added outside the defaults and the allowlist. The allowlist includes
  R12's constants: the 0.8/0.2 exact-pitch split, the Calibri fallback
  for a family no table or file resolves, and the Typst measures R12's
  `spacing-model` and `cell-inset` keep for an unset key (`0.65em`,
  `1.2em`, `0.5em`, `5pt`, and 0.85 if T115 keeps it as a fallback).
- **Before hand-off:** the coordinator lists the literals left after
  T119 and T120.
- **Done. As built (2026-12-04; S; C116 the coordinator's, open to the
  owner's veto; D69 signed by the owner on 2026-12-06):**
  tests/no_presentational_literals.rs scans, per backend, HTML's theme
  and scaffold CSS, its templates and the strings of src/html; the
  package's and the scaffold's Typst and the strings of src/typst;
  Word's XML assets and src/docx (its strings as Word XML, and its
  integers from 10 up outside package.rs and validate.rs); the LaTeX
  template and src/latex; and the shared src/design and
  src/assets/natural_size.rs. It reads lengths, bare decimals and
  colours (hex, colour functions, CSS's named colours, TeX models and
  mixes, Rust floats that are no unit factor, `Color([..])` and integer
  consts), and compares them with a (file, key, count) allowlist whose
  rows stand under a reason: an R12 constant, a design.md §0.4 exception
  or its "Colour literals that stay", a fallback for a design built
  without layer 0, a unit conversion, structure, a spec constant (D69,
  proposed: one value the spec fixes for every format with no key, such
  as C62's 0.3em rule gap) or an open point. Its 298 rows include all of
  R12's constants (the 0.8/0.2 split, `DEFAULT_SINGLE_LINE`,
  design.typ's 0.65em, 1.2em, 0.5em, 5pt and 0.85) and the hex colours
  tests/palette_literals.rs checks by meaning; that test stays, and this
  one is the complete list. Of the literals it found, one restated a
  value the design governs and was fixed output-neutrally (C116: Word's
  equation picture scaled twice by a declared design's `text.size`;
  layer 0's 11 pt is unchanged); seven would change a snapshot,
  `writer init`'s project, layer 0's output or the resolve order, and
  are design.md's open points 19–25, which D70 settled on 2026-12-06. A literal added to each kind of
  file fails with its file, line and key, and so does a second copy of
  an allowed one.

**T122. Guide: one set of defaults.** S. Depends on T119, T120.
- **Owns:** the docs/guide pages that describe per-backend defaults, and a
  page listing the built-in design and §0.4's exceptions.
- **Accept:** no guide page says a backend keeps its own default for a key
  the design governs; `git grep -n -E '\bT1[0-9]{2}\b' -- docs/guide`
  prints nothing (tests/guide.rs:486 catches T00–T99 and T1A-style IDs
  only).
- **Before hand-off:** the coordinator lists those pages.
- **Done. As built (2026-12-04; S):** a new page,
  docs/guide/built-in-design.md, lists layer 0 by domain, each value as
  written in `writer.toml` with its size at 11 pt, and under "Where the
  outputs differ" every active exception of design.md §0.4 in user
  terms, each bullet with a hidden comment naming its numbers (15, 45 and
  53 as retired; 15 since D19 was accepted). tests/guide.rs checks the page's values against layer 0
  (each of its 256 leaves shown once), configuration.md's `[design]`
  defaults against layer 0, and the page's exception comments against
  design.md's numbered list, so adding or retiring an exception fails
  the test until the page follows. It also expects `text.measure` and
  `text.screen_scale` in configuration.md and rejects three-digit task
  ids, C and D ids and "exception N" in rendered guide text.
  configuration.md, customization.md, outputs.md, typst.md and
  troubleshooting.md no longer say that a backend keeps its own default
  for a key the design governs (configuration.md's `text.size`,
  `line_height`, `paragraph_spacing`, `justify` and `page.paper` rows
  among them), and README.md links the page.

### 6.3 The draft's tasks and decisions

The draft planned T96–T114; R12 took T96–T101 meanwhile. This table maps
each draft task to its R13 successor.

| Draft | R13 |
|---|---|
| T96 Cross-format measurement harness | T102 |
| T97 Word behaviour record and doc corrections | T103; the line-height and page-top readings are R12 §2, the doc corrections §1.3 |
| T98 Built-in defaults layer | T105, with the metrics in T106 |
| T99 Body text, page and colours | T108, with the paragraph rule in T104 and the version in T107 |
| T100 Typst edge model and the larger-of rule | dropped: R12's T96–T98 |
| T101 HTML cascade | R12's T99, plus T104 and T119 |
| T102 DOCX spacing | R12's T100, plus parts of T112 and T113 |
| T103 Headings, title block and contents | T109 |
| T104 Captions, figures and images | T110 |
| T105 Links and colour tokens | T111 |
| T106 Tables | T114 |
| T107 Code, math, callouts and cells | T113 |
| T108 Lists, quotes, rules and definitions | T112 |
| T109 Footnotes and bibliography | T115 |
| T110 Furniture and page numbers | T116 |
| T111 Named-style vocabulary and div classes | T117 (the vocabulary itself is R12's T99 and T100) |
| T112 Language, hyphenation, widows and inline details | T118 |
| T113 LaTeX consumes the design | T120 |
| T114 Guard test | T121 |
| – | T122 Guide (new) |

The draft's decisions D1–D10 are D3–D12 here. D13–D19 are new: D13 (the
built-in design applies to every document), D14 (package version), D15
(no frozen package), D16 (built-in CSS before the theme), D17 (a
list-item style), D18 (HTML line edges: stated or compensated) and D19
(font sizes rounded to 0.5 pt).

### 6.4 Open items

- **The coordinator's answer** (2026-11-22, a reply note and edits to
  R12, folded in here): R13, T102 onward, D3 onward and `@writer/doc`
  0.6.0 are free. R12's T98 takes the footnote fix (§3.4, M12) and gives
  display equations the leading between rows. R12 §6 and design.md §0.3
  now allow the per-style shift and leave it to D18. R12 §7 adds the
  table of blocks outside the model (§3.3). The paragraph rule stays with
  R13's T104, which R12 §8 records; T99 does not touch it.
- **R12 is not merged yet.** Its files were uncommitted while R13 was
  written and are now committed on `claude/spacing-model` (`25168b9f`,
  PR #89; T96–T101 done). Where R13 cites R12's sections or values, or
  the files R12's tasks own, the coordinator re-checks them when PR #89
  merges.
- **‡ rows in HTML.** T102 re-measured them on R12's build on
  2026-11-22: 4.6, 4.28, 5.6 and 5.17 changed and are corrected above;
  5.31 is 0.27 mm off with a recreated logo.png (400×100 px, no pHYs),
  so it stays open until the probe's image is found. The furniture rows'
  Word values (5.20, 5.21, 5.28, 5.31) still use the old line rule:
  T102's Word model reads no headers or footers, so T116 recomputes them.
  Done (T116, 2026-11-29): `word.py` reads the header and footer parts,
  and §2.8 gives the new values; row 5.28's probe is still missing, and
  case-x2 stands in for it.
  The tables and notes probes were built without citations because the
  notes' refs.bib is missing.
- **Signed decisions.** The owner signed D13 (the built-in design applies
  to every document) and D14 (`@writer/doc` 0.6.0) on 2026-11-22, and
  D3–D12 and D15–D19 on 2026-11-23 (§5).
- **Layer 0's values that R13 does not give.** §4.2 and §4.3 name no key
  or value for the title block's closing rule, figure and table block
  spacing, display math, inline code, superscripts, callout titles and
  the link underline's thickness. T105 left them out of
  `src/design/defaults/`, added Definition Term and Definition styles of
  its own, and took the footnote gap and clearance from Typst. Nothing
  changes output while `APPLIED` is empty; the domain task that switches
  each group on (T109, T110, T111, T113, T114, T115, T118) settles its values
  with the owner first.
- **Calibri's A** is computed from the font tables (about 0.952), not
  measured in Word; T103 measures it with the other families.
- **Chrome's floor rule** (§3.2) was seen only with negative
  half-leading. A style with positive half-leading may round differently;
  T119's hand-off checks it. Checked (T119, 2026-12-03): all 392 lines
  outside table cells in 12 harness documents, Libertinus Serif's
  positive half-leading included, sit where the floor rule puts them, at
  one and two device pixels per CSS px (emulated).
- **EIT templates** were not re-read for R13. §4.6's list comes from the
  draft and R12 §1.4; the coordinator checks it before T108.
- **Milestone.** M9, the coordinator's answer of 2026-11-22 (§6.1).
