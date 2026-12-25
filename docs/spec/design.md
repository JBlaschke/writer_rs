# Spec: Design layer (`[design]`)

**Status:** contract. Implemented by T80 (§1–§4 schema, merge, resolution, `Prepared.design`,
`dump --design`, `eject theme`), T81 (§5 HTML tokens and fonts), T82 (§6.1–6.3, §6.5–6.7 Typst
input, `writer-doc` defaults, fonts), T83 (§7 DOCX generated styles and section), T84 (§6.4 the
emitter's `writer-div`), T85 (§8 named styles in every backend), T86 (§9.3 HTML furniture), T87
(§9.5 DOCX furniture), T88 (§9.4 Typst furniture), T89 (guide and the letter example), T93–T95
(§8.7 vocabulary styles in the PDF, design tokens for templates, package `0.4.0`), T96–T101 (§0.3
one spacing model for Word, PDF and HTML: §3.3 and §6.1 the `lines` key, §6.2 the PDF's line
boxes, §8.8 vocabulary styles in HTML, §8.5 a Word div as one block, package `0.5.0`), M9's first
wave T104, T105 and T107 (§5.3's paragraph rule, §1.1's built-in layer 0 with no domain applied,
package `0.6.0`), T108 (§0.2 and §0.4: layer 0's text, fonts, colours and page geometry in every
backend), T109 (§0.4 and §8.7: headings, title block, abstract and contents), T110 (§0.4, §4.5,
§8.5, §8.7 and §8.8: captions, the space around figures and images' natural size), T111 (§0.4,
§2.2, §5.2, §6.1 and §7.1: links, references and the full colour palette), T112 (§0.3, §0.4,
§2.2, §5.3, §7.1, §8.5, §8.7 and §8.8: lists, block quotes, rules and definitions), T113 (§0.3,
§0.4, §1.1, §2.2, §4.3, §7.1, §8.7 and §8.8: code, inline code, the math font, callouts and
notebook cells), T123 (package `0.7.0`), T120 (§0.4: the LaTeX template reads the design,
latex-output.md §2.2), T114 (§0.3, §0.4, §1.1, §2.2, §6.2, §8.7 and §8.8: tables), T115 (§0.4,
§1.1, §2.2, §5.3, §6.2, §7.1, §8.7 and §8.8: footnotes and the bibliography), T116–T119 and their
follow-ups (§0.4 and the sections its paragraphs name: the furniture and page background, the div
classes and keep rules, the typography and direction, printed HTML's page tops, the page breaks
and an empty contents), T121 (§0.4: the guard test on presentational literals) and T122 (the
guide's built-in design page). M9 is complete on the branch `claude/m9-defaults` (2026-12-04).
Consumers: `check` (§10, extends T71's passes), live reload (§12), T74's guide pages (T89 edits
them).

The design layer is one table, `[design]`, that describes a document's typography, colours, page
geometry, named paragraph styles and page furniture **once**, and that every backend applies: the
HTML theme stylesheet, the Typst PDF package and the DOCX styles and section properties. It is a
**baseline under** each backend's existing escape hatch: a theme's own CSS entries, a BYO `[pdf]
template` and a `[docx] reference_doc` keep working unchanged and keep winning (§5.4, §6.3, §7.3).
When no layer declares `[design]`, every backend produces byte-identical output to today (§0.2).

## 0. Scope and principles

### 0.1 Three parts, each landable on its own
1. **Tokens** (§2.2 `fonts`, `text`, `colors`, `page` geometry): font families with optional font
   files, body size, line height, paragraph spacing, text and accent colours, paper size, margins.
2. **Named paragraph styles** (§2.2 `styles`, §8): spacing, line height, weight, italic, alignment,
   keep-together, keep-with-next, looked up from a div's `custom-style` attribute **or** its class.
3. **Page furniture** (§2.2 `page.header`/`page.footer`, §9): per slot an image, text lines, a rule
   and page-number placeholders, with a first-page variant.

### 0.2 Invariants
§0.4's invariants hold for every domain: since T118 (2026-12-03) `APPLIED` equals
`Domains::ALL`, and the PDF lays every element out in §0.3's model (since T108). The two old
invariants, "Absent means unchanged" and "Unset means the backend's default", are retired; §0.4's
table records when each domain left them.

- **One set of defaults.** writer's built-in design (layer 0, §1.1) is the lowest layer, so every
  build has a declared design: a document without `[design]` gets the built-in design in every
  backend. A key a layer leaves unset takes the value of the layer below, ending at the built-in
  design. A design is *user-declared* when a layer above layer 0 has a key; that flag serves
  `writer check` and provenance only. The exceptions of §0.4 are the only presentational values a
  backend owns.
- **Escape hatches win.** Theme CSS entries override design tokens (§5.4); explicit `writer-doc`
  arguments and template code override the design input (§6.3); a reference document's styles,
  section and header/footer parts override generated ones (§7.3). The design fills what the
  escape hatch leaves unsaid.
- **One resolver.** Lengths, colours, weights and style names are parsed and normalised once
  (§3) into `Design`; backends convert from points and never re-parse strings.
- **Deterministic.** The resolved JSON (§3.3) has a fixed key order; generated CSS, Typst input,
  `styles.xml` and header/footer parts are pure functions of `Design` (plus the asset registry).

### 0.3 One spacing model (2026-11-21; T96–T101)
A declared design must give the same vertical layout in Word, the PDF and HTML. Word cannot be
taught another layout, so **Word is the reference** and the other two lay text out as Word does.
The model, measured in Word for Mac 16 (`docs/research/R12-spacing-model.md` §2):

- **Line box.** A line is a box as tall as its pitch (`line_height`: a multiple of the font size,
  or an exact length). Consecutive lines of a paragraph stack box on box, with nothing between
  them. An exact pitch `h` puts `0.8 h` above the baseline and `0.2 h` below it, whatever the
  font. A multiple `m` on a font whose single line is `s` em, `A` em of it above the baseline
  (§7.4), puts `min(1, m / s) × A × size` above the baseline and the rest of `m × size` below it.
- **Blocks and their spaces.** Every block has a space before and a space after its line boxes. A
  body paragraph has `(0, P)` with `P = text.paragraph_spacing`; a named style's `space_before`
  and `space_after` replace the two, key by key (§8). Between two blocks the distance from the
  upper block's last line box to the lower block's first is the **larger** of the upper block's
  space after and the lower block's space before. It is never their sum.
- **A div is one block.** A named style's spaces are the outer spaces of its div. The paragraphs
  inside it keep the body's `(0, P)` between themselves (§8.3–§8.5). At its top and bottom, as
  at a quote's, the container's space before (none for a style that sets only `space_after`) and
  space after (P for a style that sets only `space_before`) replace its first and last block's
  at any depth, whatever that block is, the outermost container's where several meet (D71,
  C127–C129; D73, C146, C147). A div that holds nothing (no block, or only raw blocks for another
  format and such divs) and whose style draws nothing is no block, so its spaces hold nowhere and
  it is no container's first or last block; the PDF's source keeps its classes as
  `writer-div(style: none, ..)` (C139, C141, C143, C145).
- **Page tops.** The first block of the document keeps its space before. A block that starts a
  later page loses it. Chrome drops it at a natural break; since T119 printed HTML drops it
  after a forced break too (print.css; §0.4's T119 paragraph, exception 50).

Each backend's section says how it reaches the model: §6.2 (PDF: `text` edges and block spacing),
§5.3, §8.3 and §8.8 (HTML: `line-height` and margins, which CSS collapses to the larger one) and
§7, §8.5 (Word itself). The model applies to every document (§0.2): without `[design]`, the
built-in design applies (§0.4; T108).

**Agreement, as measured** (R12 §6): Word and the PDF agree within 0.3 pt on every distance
between two lines of declared styles in the probe documents (0.5 pt where Word could only be read
on a coarser grid), which is the reading error. HTML keeps CSS's half-leading, which centres the
font's content area in the line box where Word hangs it from the ascent: the same pitch and the
same spaces, but every line of a style sits a constant amount lower or higher in its box than
Word's (lower by `(m − s) / 2 × size` for a multiple of at least the single line, in a font
without a line gap). The distance between two blocks therefore differs from Word's by the
difference of the two styles' constants. Measured: 0.4 to 0.8 pt between body text and a declared
heading or between the parts of a title block, 0.5 pt for body text on an exact 12.1 pt pitch,
2 pt for 16 pt text on an exact 20 pt pitch, about 10 pt for 24 pt text at a multiple of 2.0. It
does not add up down the page. The pitch and the spaces cannot remove it; shifting a style's
lines by its constant can (R12 §6), which the generated CSS does not do.

**Scope.** The model covers body paragraphs, divs of named styles and the vocabulary styles of
§8.7 (headings, the title block, the contents list, captions, table cells). Since T110 a figure
(image, table, listing or sub-figure group) is a block of the `Figure` style (§8.5, §8.7, §8.8).
Since T112 lists, definition lists, block quotes and horizontal rules are blocks of the model too
(§0.4: a list has the body's spaces, its items `[design.lists] tight_spacing` apart when tight;
the quotes, rules and definitions take their styles). Since T113 code blocks, notebook cells,
callouts and display equations are blocks of the model too (§0.4: `Source Code` and `[design.code]`,
`Cell Prompt`, `Callout` and `[design.callout]`, `Equation`). Since T114 a table is a block of the
model too, outside a figure as well (§0.4: `[design.table]`'s `space_before` and `space_after`,
C31; its rows are Compact's line boxes with the rules counted in their pitch, C36). Footnotes and
headings no style declares keep each backend's own spacing for now; R12 §8 lists what a follow-up
needs. In
the PDF those spaces are Typst's own or `P`, between line boxes like every other space, so they
are not where package `0.4.0` had them (R12 §7), and footnotes and display equations get rules
of their own so that their lines keep a pitch (§6.2). Since T108 that holds for a document
without `[design]` too. The tasks of §0.4's table bring the rest into the model; §0.4 lists the
residuals.

### 0.4 One set of defaults (M9; T102–T123; in force for every domain since T118)
**In force.** This section records a contract change that milestone M9 makes
(`docs/research/R13-single-source-defaults.md`). The owner signed it on 2026-11-22 (R13 decisions
D13, the built-in design applies to every document, and D14, package `0.6.0`; T123 moved the
package to `0.7.0` on 2026-11-23), decisions D3–D19 on 2026-11-23, D20–D26 on 2026-11-26,
D27–D29 on 2026-11-27, D30–D35 on 2026-11-28 and D36–D43 on 2026-11-29; D44–D52 were taken
on 2026-12-02 as recommended (the owner said continue); on 2026-12-03 the owner chose D54, D57,
D58, D60 and D63, and D55, D56, D59, D61 and D62 were taken as recommended (the owner may veto
them); D53 was read in Word in T118 (D63); D64–D67 were signed on 2026-12-03 for the follow-up
to T118 and T119, with the review's three questions answered as the coordinator's C108–C110;
D68 was signed on 2026-12-04 (an empty contents), with C111–C115 the coordinator's; T121's C116
is the coordinator's, and its D69, a reason for the guard test's allowlist, was signed on 2026-12-06,
as was D70, which settled the literals T121 left open, with C117–C126 the coordinator's.
T105 added the built-in design as layer 0 (§1.1's contract-change box); T108 (2026-11-23) applies
text, fonts, colours and page geometry, T109 (2026-11-23) headings, the title block, abstract and
contents, T110 (2026-11-26) captions, the space around figures and every image's natural size, T111
(2026-11-26) links, references and the full colour palette, T112 (2026-11-26) lists, block quotes,
rules and definitions, T113 (2026-11-27) code blocks, inline code, the math font, callouts and
notebook cells, T114 (2026-11-28) tables, T115 (2026-11-28) footnotes and the bibliography, T116
(2026-11-29) the page furniture, page numbers and the page background colour, T117 (2026-12-02) the
div classes, the keep rules and Word's face from `font` plus `weight`, T118 (2026-12-03)
hyphenation, widows and orphans, kerning, ligatures, the scripts' size and shifts, the direction
that follows `lang` and the inline details, T119 (2026-12-03) printed HTML's page tops after a
forced break (the coordinator's C93–C96, open to the owner's veto), its follow-up with T118's
(2026-12-03) headings and links under justified and hyphenated text, the page breaks that make no
page and the space above a caption or a term in the PDF, and
T120 (2026-11-23) the LaTeX template's text, fonts, page, colours, language and metadata. Every
domain is applied: §0.2 states the invariants below and no longer the old two. T121 and T122
(2026-12-04) guard the single source and describe it to users, and with them M9's tasks are
complete on the branch `claude/m9-defaults`.

§0.3 gives a declared design one layout in Word, the PDF and HTML. A document without
`[design]`, which is most documents, still gets each backend's own fonts, sizes, colours, margins
and spaces, and so three unrelated looks (R13 §1). M9 makes writer's own defaults a design that
every backend renders. The invariants, which replaced §0.2's (R13 §4.4):

- **One set of defaults.** writer's built-in design (`src/design/defaults/`) is the lowest layer
  (§1.1) and sets every key. With nothing declared, every backend renders the built-in design.
  No backend falls back to an engine default for a property the design governs. The exceptions
  listed below are the only presentational values a backend owns.
- **Unset means inherited.** A key a layer leaves unset takes the value from the layer below,
  ending at the built-in design. em lengths follow `text.size` or the style's size.
- **One meaning everywhere.** Each key has one model: §0.3's line box, the larger of two
  adjoining spaces, and image size from the file's DPI or 96. Each backend converts that model
  exactly, or with a residual named below.
- **Escape hatches win.** Unchanged. In HTML the built-in values come before the theme's
  entries, so a theme's CSS still wins over them (R13 D16); user-declared values keep their places
  (§5.1).
- **One resolver, no literals.** As in §0.2, and the backends hold no presentational literals;
  `tests/no_presentational_literals.rs` checks it (T121).
- **Deterministic.** As in §0.2, and independent of the fonts installed on the build machine
  (T106).

**What it replaces.** "Absent means unchanged" and "Unset means the backend's default" go;
"Escape hatches win" stays; "One resolver" and "Deterministic" are strengthened. A design is
then *user-declared* when a layer above the built-in one has a key, and that flag serves `writer
check` and provenance only. §0.3's whole sentence "The model applies to a **declared** design
only (§0.2): without one, the PDF keeps Typst's own leading and paragraph spacing and HTML keeps
the theme's CSS." becomes "The model applies to every document (§0.2): without `[design]`, the
built-in design applies (§0.4).", and its "Scope" paragraph grows as each element joins the
model, ending with "§0.4 lists the residuals".

**When, domain by domain (a record).** T105 added the built-in layer (`Origin::Builtin`), the
`user_declared` flag and the view `Design::view(APPLIED)` that the backends read. `APPLIED` lists
the domains whose built-in values reach the backends; T105 left it empty, so no output changed.
Each task below switched its domains on, and from its merge the old invariants no longer held
for them. T118 switched on the last one, so `APPLIED` equals `Domains::ALL`:

| Task | Domains switched on | Old statements retired for them |
|---|---|---|
| T108 | text, fonts, page, colours; in the PDF, the line boxes and block spaces of §0.3 for every element (the package has one gate), so R12 §7's moves reach undeclared headings, quotes, code, figures, tables, equations and footnotes from here | §0.2's first two invariants; §0.3's restriction to a declared design; §6.2's no-design branch; §6.7's "An undeclared design reserves nothing and leaves the export byte-identical"; the introduction's last sentence |
| T109 | headings, title block, abstract, contents | §8.7's "Absent means unchanged" |
| T110 | captions, figures, images | image size from the engine's own DPI default; §8.7's and §8.8's "a caption's spaces" and `Figure` among the names not applied; the space around figures in §0.3's Scope and open point 16 |
| T111 | links, the full colour palette (`PALETTE`, `LINKS`) | the backends' own colour literals, except those the list after the exceptions names |
| T112 | lists, block quotes, rules, definitions | their exclusion from §0.3's Scope; open point 14; open point 16, with T113–T117 |
| T113 | code, math, callouts, notebook cells | their exclusion from §0.3's Scope |
| T114 | tables | the space around tables outside §0.3's Scope |
| T115 | footnotes, bibliography (`FOOTNOTES`: `[design.footnotes]` and the styles `Footnote Text`, `Footnote Reference` and `Bibliography`) | footnotes outside §0.3's Scope; Typst's own bibliography and its back-links in the PDF; the endnotes' and references' literals in `theme.css`; open point 16 for footnotes |
| T116 | furniture, page numbers, page background (`PAGE_NUMBERS`: layer 0's footer slot, `page.print` and the `Header` and `Footer` styles; the unset offsets; `colors.background` on the printed page and in Word) | open point 3 (a background picture in Word); §9.1's built-in furniture of each backend and its "line spacing Word adds above the text"; §9.3's "an undeclared design renders nothing, so the template's output is unchanged"; §9.4's 30 % offsets |
| T117 | div classes (`DIV_CLASSES`: layer 0's `center`, `left`, `right`, `small` and `large`), keep rules, Word's face from `font` plus `weight` | open point 15; §8.3's `break-after` alone for `keep_with_next`; §8.5's keeps on the style, and its bold from 600 where the face is readable; the theme's div-class rules and its blanket print keeps |
| T118 | typography (`TYPOGRAPHY`: `text.hyphenate`, `widows`, `orphans`, `kerning`, `ligatures`, `script_size`, `superscript_raise` and `subscript_lower`), direction from `lang`, highlight, overline, author email and id | the engines' own hyphenation, widow, kerning, ligature and script defaults; print.css's three-line widows and orphans; HTML's flex row of authors; §0.2's old invariants and this table's per-domain reading; exception 45 |
| T119 | HTML print (no new domain): the page top after a forced break, the printed prompt's side | R13 row 5.4's "HTML keeps it after a forced break"; exception 11's shift "if R13 D18 says so" (D18: none) |
| T118/T119 follow-up | no new domain: headings and the contents never justified (D64), links never hyphenated (D65), a forced break that ends the document or sits in a container (D66, D67), a caption's and a term's space in the PDF (C97, C105) | open point 17; D60's "links hyphenate"; exception 50's trailing-break and container clauses; T119's "Not settled" list |
| D68 | no new domain: a contents with no entries is written by no format | exception 53 |
| T121, T122 | no new domain: the guard test on presentational literals, the guide's built-in design page, and Word's equation pictures scaled once (C116) | the guide's per-output defaults for keys the design governs (configuration.md's "Unset: …" rows); the "T121's candidates" of §7.2 and §9.4, now allowlisted fallbacks |
| T120 | LaTeX: text, fonts, page, colours, lang and metadata | LaTeX's independence of `[design]` |

**LaTeX (T120, 2026-11-23).** The sample LaTeX template reads the effective design through the
`design` variable (latex-output.md §2.2): the build's design when one is declared, else layer
0's `APPLIED` groups with the configured paper, so every key of text, fonts, page and colours
comes from the same source as in Typst, HTML and DOCX. Caption names and the contents, abstract
and bibliography headings follow `lang`, and the PDF metadata follows the document's. Lengths
keep the design's points as TeX's `bp`. LaTeX's headings, captions, lists, code, tables and
notes get no M9 task (coordinator, 2026-11-23): the sample keeps the article class's and the
packages' own look for them, and its callout colours are `colors.callout`'s (T111, R13 D22). The heading font is not used, and font files a design names are not loaded: XeLaTeX and
LuaLaTeX look the families up by name and load Libertinus Serif and DejaVu Sans Mono from TeX
Live's files when the name is not found, pdfLaTeX loads a package for those two only, and Latin
Modern stands in otherwise.

**Captions, figures and images (T110, 2026-11-26).** Layer 0 declares `Figure` (1.75em above and
below every image, table and listing figure, R13 §3.3's one rule), `Caption` (0.9em, muted,
upright, left, 0.594em of its own size below it: 5.94 pt), `Image Caption` (centred, 0.54em
above it) and `Table Caption` (left, 0.54em below it), and `[design.caption] label_weight =
"bold"` for the label "Figure 1:" (§2.2). The captions' spaces are the gaps inside a figure: image
to caption, table caption to table, listing caption to code; `Figure`'s are the gaps outside,
and the larger of `Figure`'s and a neighbouring paragraph's space holds. A listing's caption
takes `Caption`, a sub-figure group's caption (kind `Other`) takes `Image Caption` in every
format, and a numbered figure without a caption shows its label in the caption's style. The
three formats draw them as §8.5, §8.7 and §8.8 say; Word sets `Figure`'s picture paragraphs to
single line spacing, so a picture's line is its own height, and writes the space below a table
or a listing's code, which no style of theirs holds, on the paragraph that follows the table and
on the code paragraph. Every image that sets neither a width nor a height has the natural size
of §4.5 in Word, the PDF, HTML and LaTeX, no wider than the column. LaTeX's captions keep the
article class's look (as above); its images take the natural width.

**Links, references and the palette (T111, 2026-11-26; R13 §3.4 M8, §4.2, D11, D20–D23).**
`APPLIED` gains `PALETTE` (`colors.code_bg`, `highlight`, `error` and `callout.*`;
`colors.border` is in `COLORS` since T109) and `LINKS` (`[design.links]`), so layer 0's whole
palette reaches every format and no backend names a colour of its own outside the list after
the exceptions. With `links.underline` (layer 0: true),
links and resolved cross-references are in `colors.link` with a solid, continuous underline (no
skip-ink, no evade) at the font's own thickness and position (its `post` table), in Word, HTML
on screen and in print, and the PDF; unresolved references and citations (`[?label]`) are in
`colors.error` with the same line (D21); contents entries are in the text colour without a line
(D23), as is a link, reference or unresolved reference that a heading repeats in the contents;
footnote markers, the title block's email and furniture links keep their look. Word: the
Hyperlink character style carries the colour and `w:u single`, and a resolved reference's runs
take that style; code in a link or reference keeps the colour and the line as direct run
properties, since a run holds one character style; an unresolved one's runs carry the error
colour and the line. HTML: built-in rules (§5.3) write `a`, `.unresolved`,
`.unresolved-reference`, `.toc a`, the contents' unresolved marks and the footnote and email
exceptions; the colours and the exceptions are always built-in, before the theme, and only the
line follows the layer of `links.underline`, so the email keeps the title block's colour
whoever sets the key. The theme keeps colour-only fallbacks (`a` in `--w-link`, `.toc a` in
`--w-text`) for links a layout places outside the document, such as an `html.toc` sidebar.
The line has `text-decoration-thickness` and `text-underline-offset` in em from the body font's
post metrics (`src/design/metrics.toml`; Libertinus Serif: 0.04em and 0.058em, the offset
placing the line's top edge so that its centre is the font's position).
`from-font` was the first choice (D20) but did not land within 0.1 pt of Typst (exception 17).
The PDF: `show link` and `show ref` (resolved references only) apply the fill and
`underline(evade: false)`, whose default thickness and offset are the font's; the package's
`writer-unresolved` draws the error colour (typst-dialect.md §5.6); a state set across each
outline entry leaves the links and references a heading repeats there plain. LaTeX takes the
colours only (D22): `writererror`, hyperref's `filecolor` and `runcolor`, and the six callout
colours; the template sets `\tableofcontents` with `linkcolor=writertext` and the footnote mark
in `writertext`, so contents entries and footnote marks keep the text colour (D23, D20).
`links.print_url` (D11; layer 0 false) adds printed HTML's `a[href^="http"]::after` rule, in the
built-in or the user's part by the key's layer; the theme's `print.css` no longer has it. The
palette's other carriers: Word's `styles.xml` names none of its colours, and a (style, element,
attribute) → token table writes them on Block Text, Source Code, footer, Hyperlink, Table,
the callouts, Horizontal Rule, Cell Prompt, Cell Output and Code Line Number, always, an
undeclared design's styles taking layer 0's; Word's code-line highlight and its ANSI inverse
colours, HTML's `--w-border`, `--w-code-bg`, `--w-code-highlight`, `--w-error` and
`--w-callout-*` (§5.2), the package's callout edges, listing numbers, line highlight and code
block fill, and math renditions' text (`colors.text`) come from the design. The theme keeps its
dark tokens, and since D72 (C134) sets `--w-error-bg: initial` in light and in print, so the
error rule's own mix of `CONSTANTS.error_tint` applies there (§6.2); `print.css` has no palette.
`colors.accent` has no layer-0 carrier outside HTML's hover and focus rules (furniture rules use
it only when a design declares them). Measured at 11 pt Libertinus Serif: the PDF's underline is
0.44 pt thick with its centre 0.858 pt below the baseline (top 0.638 pt); Chrome 158's printed
line is 0.75 pt thick with its top 0.75 pt and its centre 1.125 pt below the baseline. Word's
placement is unmeasured.

**Lists, block quotes, rules and definitions (T112, 2026-11-26; R13 §3.4 M4 and M11, §4.3, D17,
D24–D26; the coordinator's C1–C11).** `APPLIED` gains `LISTS` (`[design.lists]`, §2.2:
`tight_spacing` 0.25em = S, `indent` 2.75em = I, `marker_gap` 0.75em = G, `bullets` •, ◦, ‣)
and `QUOTES` (layer 0's `Block Text`, `Horizontal Rule`, `Definition Term` and `Definition`).
In Word, the PDF and HTML:

- **M4, tight lists.** A list is one block with the body's spaces: none above, P below. A tight
  list's items are S apart, and a nested list or any other block under an item's text (code, a
  table, a figure, a quote, a div) sits S below it (C4); a loose list's items are P apart, so a
  tight list in a loose item ends P above the next item, the item's next block or what follows
  the list, and one in a tight item S above the next item. The innermost list decides: a loose
  list in a tight item has P between its items and keeps P below its last one, before the next
  outer item too. The block an item ends with keeps its space below (a rule's, a figure's, a
  div's, a quote's, a loose list's) before the next item or what follows the list. Word gives a tight list's items the new paragraph style `List Item` (D17:
  before 0, after S), which `src/docx/design.rs` writes from `tight_spacing` alone (C3: no
  style key, no `styles.toml` entry; a declared `List Item` space is Word's alone and `writer
  check` warns, `design-list-item-spaces`); `Compact` keeps the table cells (T114). The last
  item of a tight list at the top level or in a loose list's item gets a direct `w:after` = P,
  the body's or that of the quote, definition or div it is in, P itself where P is below S;
  the last item of a tight list in a tight item keeps S. A loose list's paragraphs are body
  paragraphs wherever it is, in a tight item too (the innermost list decides which). Items inside such a container get
  their spaces and their left as direct formatting from the container's text (C10). The PDF
  sets `list(spacing:)` and `enum(spacing:)` to S or P and `par(spacing: S)` inside tight
  lists, so a block under a tight item's text, a nested list included, is S below it, while the
  list's own block keeps the body's P above and below, where P is below S too. Typst lays an
  item out as a flow of its own and drops the space below its last block and above its first,
  so the package carries them out: `writer-rule` and `writer-div` start and end in a `metadata`
  mark naming their style, and `show list` and `show enum` read the space after of the block an
  item ends with (the mark's style, `Figure`'s, `Block Text`'s, or that of a nested list's last
  item, at least P when that list is loose: `tight: false`, or bare items a paragraph break
  parts) and the space before of the block an item starts with (a heading's, `Heading N
  Unlisted`'s over `Heading N` when it is not outlined, the mark's style, `Figure`'s, `Block
  Text`'s, or that of a nested list's first item), add a `v` of the larger of an item's space
  after and the next item's space before, less the list's own, after every item but the last,
  and give the list a `block(above:, below:)` of its first item's space before and the larger
  of P and the last item's space after. A heading that starts an item is then as far from the
  item before or the paragraph above as at the top level (case-j: 67.10 / 67.09 / 67.09 for a
  `Heading 1`, Word's model, the PDF and HTML after c; the PDF had 38.74), and a rule that
  starts one too (62.36 / 62.35 / 62.34; it had 53.00). A list shown as it is (no item but the
  last needs a space carried) still hands the next bullet to the lists inside it, and a rebuilt
  one does so once, from its own `show` rule (C1). Typst's markup cannot mark a list of
  one item loose, so the emitter writes one as `#list(tight: false)[…]` or `#enum(tight: false,
  start: N)[…]` (typst-dialect.md §5.4), and it ends every item's line, an empty item's and a
  task item's with nothing after its box included, so that the next item is an item of its own. HTML: `ul, ol, dl, blockquote {
  margin-block: 0 P }` and `li:has(> p) > :is(ul, ol) { margin-bottom: P }` in the part of
  `text.paragraph_spacing`, and `li + li`, `li > ul`, `li > ol` and `li > :is(pre, blockquote,
  dl, table, figure, div)` after the first child S above (§5.3). Code and tables that end an
  item are T113's and T114's.
- **M11, geometry.** Every level counts, bulleted or numbered (C1): an item's text is I from the
  text its list belongs to, and its marker ends G before it, right-aligned, so a longer number
  grows to the left. The bullets cycle by depth, • ◦ ‣ • …, in the body font in every format
  (D24, C2; R13 §4.3's ▪ is not in Libertinus Serif); numbers are `1.` per level. Word: the two
  definitions of `numbering.xml` get nine levels generated by `src/docx/numbering.rs` from the
  design: `w:ind` left I·(k + 1) and hanging G, `lvlJc` right, a `num` tab at the text, the
  bullet or `%{k+1}.` as `lvlText` (`%1.` at the top level), no `w:rPr`, so the marker is in
  the paragraph's font, and `w:suff nothing` when G is 0; with a reference document, writer's
  two definitions replace the reference's in writer's id range and the rest is kept. The PDF:
  `list(indent: 0pt, body-indent: G)` with each bullet in a box I − G wide, right-aligned,
  `enum(numbering:)` a function that boxes the number the same way, and a `show enum` that
  hands the next bullet to a list inside a numbered one; each level's box carries its level as
  `metadata`, so a design that repeats a glyph still cycles by depth. HTML: `ul, ol {
  padding-inline-start: I − G }`, `li { padding-inline-start: G }` (not the contents list's),
  a string `list-style-type` per depth over nine levels, and `ol { list-style-type: w-decimal }`,
  an `@counter-style` with the suffix `.` and no space: a text marker ends at the item's border
  box, G before its text.
- **D25, task items.** A task item's box (☐, ☒; HTML's disabled checkbox) replaces the bullet,
  right-aligned G before the text at I per level, with no bullet beside it; an item without a
  box keeps its bullet. In an ordered list the box replaces the number; the other items keep
  their ordinals (Word: a new `w:num` with `startOverride` after task items). Word writes no
  number for a task item: a right tab at the text less G, the box at 4/5 of the text size in
  Segoe UI Symbol, whose box is taller than the body fonts' (at that size it adds nothing to the
  line box), and a tab to the text (`w:ind` left I·(k + 1), hanging I, so the first line starts
  at the parent's text). With `marker_gap` 0 the right tab is 1 twip (0.05 pt) before the text,
  so that the tab after the box still ends at the text: a residual of 1 twip. The PDF shows a
  task list, bulleted or numbered, as an `enum` whose numbers are the boxes, an item without a
  box its bullet or its own number (the PDF keeps the box as the item's label, `Lbl`). HTML
  places the checkbox absolutely at `inset-inline-end: 100%` of the item's padding box; a task
  item has no marker (`.task-list-item { list-style-type: none }`), the list's other items keep
  theirs.
- **D26, the border box.** Every bordered style (`Block Text` now; divs, `Abstract` and later
  the callouts through the same code) is its indent, then the stroke, then the gap, then the
  text, as HTML's border box is. `design.typ`'s `style-box` puts the text at indent + width +
  gap; Word's `w:ind` on a bordered left or right side is indent + width + gap, with `w:space`
  the gap less Word's border offset, in whole points from 0 to 31. Word draws a left border's
  stroke 1.4 pt further from the text than `w:space` says (`WORD_BORDER_OFFSET` in
  `src/docx/design.rs`: 1.39–1.40 pt on 17 of the 20 bordered lines of
  `docs/dev/word-record/t112/readings.json`, 1.24–1.25 on the other three, for `w:space` 0, 4
  and 14 and `w:sz` 4 and 12 alike; read again after the fix, `readings-round2.json`, a right
  border stands 1.44 pt out and a left one 1.41), and a top or bottom side keeps the gap. Layer 0's quote is 1.5 pt `colors.border` on the left and a
  1.25em gap (13.75 pt; Word's `w:space` 12, 13.75 − 1.4 = 12.35 rounded), its text 15.25 pt
  (305 twips) in and in `colors.muted`: Word's stroke then ends about 1.86 pt from the margin,
  0.36 pt off HTML's and the PDF's 1.5 (exception 18), where `w:space` 14 put it 0.14 pt left of
  the margin, 1.64 pt off.
  This moves a bordered div's text 1.5 pt (a 0.75 pt default stroke: 0.75 pt) to the right in
  the PDF and by the stroke and gap in Word, where it used to sit at the indent itself.
- **Quotes.** Word writes a quote as a div of `Block Text` (C9), so the style's spaces are the
  quote's outer spaces and its paragraphs keep the body's; the asset's 100/100 spacing and
  480/480 indent are gone. A quote in a quote steps one more indent + width + gap as a direct
  `w:ind` (C5; 610 twips at layer 0) and draws its own single border there (exception 7). A
  paragraph of another style in a quote, a definition or a div (a term, a description, a rule,
  code) keeps its style and takes the container's text as a direct left inset on top of its own
  `w:ind`. In a quote, such a paragraph whose style has no border of its own (a term, a
  description, code, a heading, a custom style) carries the quote style's left border as a
  direct `w:pBdr`, so Word draws the quote's bar beside it at its own indent; a rule keeps its
  own top border and no bar (exception 7). The PDF shows `quote(block: true)` in `Block Text`
  through `writer-styled`, as a div; HTML styles `blockquote`, its first and last children
  without margins. So in Word a heading or a rule that is a quote's first block takes `Block
  Text`'s space before (0 at layer 0) as a direct `w:before`, and one that is its last block
  `Block Text`'s space after (P) as a direct `w:after`, a rule's less its exact line (233 twips
  at layer 0), in place of its own style's, which HTML's first- and last-child rules and Typst's
  block drop (case-i: 53.01 / 53.00 / 52.99 across a rule at either edge, 38.75 / 38.74 / 38.74
  to a heading at the top, 29.77 / 29.79 / 29.77 from one at the end; Word's model had 62.36,
  67.10 and 30.47). A heading at the edge of a design div with space keys still keeps its own
  spaces in Word, as before T112 (§8.5); T112 leaves divs as they are.
- **Definitions** (C7). `Definition Term` is bold, kept with the next and has no space after;
  `Definition` is indented 1.5em with S above and P (unset) below. The PDF keeps Typst's own
  `terms`, so the PDF's `L`/`LI`/`Lbl`/`LBody` tags stay: `set terms(indent: 0pt,
  hanging-indent: <Definition's left>, separator: [#parbreak()#v(S, weak: true)])`, and a
  description's paragraphs are P apart whether Typst marks the list tight or not (`show
  terms: set par(spacing: P)`). Word's
  `Definition Term` is 0/0 and `Definition` lost the asset's `w:after`.
- **Rules** (C8). `Horizontal Rule` is a 0.75 pt top border in `colors.border` with 2em above
  and below. Word: the empty paragraph has an exact 1 pt line (`w:line="20"
  w:lineRule="exact"`, 1 pt text), the top border at `w:space="0"`, and `w:after` = the
  style's space after less the line (420 at layer 0), so the stroke is the style's spaces from
  both neighbours; `PALETTE`'s row moved to `w:top`. Word adds the line to the larger of the
  rule's space after and the next paragraph's space before, so a paragraph after a rule whose
  space before is larger than the rule's space after (a heading: 820 twips at layer 0) gives the
  line up as a direct `w:before` (800): the heading is then 41 pt below the stroke, as in HTML
  and the PDF, not 42 (case-h: Word's model 89.85 pt from a paragraph across a rule to a
  heading, the PDF 89.84, HTML 89.83 after c; it was 90.85). The rule's space after is the one
  it was written with (a quote it ends gives it the quote's), and the paragraph's space before
  the one it will have: in a design div after the div's first paragraph the div's inner space
  before, which `space_div` gives it (§8.5). A quote or div whose first paragraph gives up the
  line keeps its inner spacing (case-k, under a 30 pt `Block Text` and div style: 30.26 /
  30.25 / 30.25 between their paragraphs, where Word's model had 47.61, and 62.36 / 62.35 /
  62.34 across a rule inside the div, where it had 70.36). Typst: the emitter writes
  `#writer-rule()`, a package function that draws an empty block of the style (its border the
  line), and the frontend reads `writer-rule()` back as a thematic break, as it still reads
  `line` (typst-dialect.md). HTML: `hr { border: 0 }`, then the style's block rule.
- **Out of scope** (C11): keeping an item together (R13 row 2.32, T117); quotes in footnotes
  (`Footnote Block Text`, T115); code and table specifics inside items and `Compact`'s cell role
  (T113, T114); LaTeX's lists, quotes and rules (C6, exception 21).

Measured with `scripts/xfmt/run.py` (case-e to case-k and R12's p7; R13 §3.2's c): every list,
quote, definition and rule row agrees within 0.03 pt between Word's XML model and the PDF, and
HTML on screen after c within 0.03 pt (30.26/30.25/30.25 for a paragraph to a list or between
loose items, a loose list in a tight item and the next outer item included, 20.36/20.35/20.34
between tight items, 62.36/62.35/62.34 across a rule, 89.85/89.84/89.83 across a rule to a
heading; printed HTML on Chrome's 0.75 pt grid, mean +0.00). Across the line, the PDF and HTML put the text 30.25 and
60.50 pt from the margin at levels 1 and 2 and each marker's right edge 8.25 pt before it
(`tests/typst_lists.rs`; HTML read through DevTools, docs/dev/xfmt-harness.md), a description
16.5 pt in, a quote's text 15.25 pt and a nested quote's 30.5 pt.

**Code, math, callouts and notebook cells (T113, 2026-11-27; R13 §3.4 M7, §4.3, D16,
D27–D29; the coordinator's C12–C30, all in force).** `APPLIED` gains `CODE` (`[design.code]`, and the
styles `Source Code`, `Verbatim Char` at 0.9em and `Cell Prompt` at 0.75em in `colors.muted`,
all in `fonts.mono`), `CALLOUTS` (`[design.callout]`; `Callout` with 1.5em above and below,
`Callout Title` bold in the heading font with 0.4em after) and `MATH_FONT` (`fonts.math`, New
Computer Modern Math; `Equation` with 1.5em above and below). Layer 0's code padding is 1em on
each side in em of `Source Code`'s own size (C12: 9.5 pt at 11 pt), its radius in em of
`text.size`. Word, the PDF and HTML apply them:
- **One syntax theme** (C16, C17). `assets/typst/writer-doc/writer.tmTheme` is InspiredGitHub
  unmodified (two-face's, MIT: `assets/licenses/inspired-github.txt`), in the package for the
  PDF. `src/syntax.rs` loads the same file for HTML and Word, so plain code is `colors.text`
  on `colors.code_bg` in every format, as Typst draws the file: Typst resolves a token's full
  style and leaves it uncoloured where that style's foreground is the theme's, and ignores
  backgrounds. Word compares each token's full style the same way (`Look::of`). HTML
  normalises the theme in memory: no root foreground or background and no scope background
  equal to the root's; a scope rule whose foreground is the root's stays and is written as
  `color: var(--w-text)` (the review's C17 fix), so that a more specific rule of the theme's
  own colour (Python's `def` name, a JavaScript binding, CSS's `rgb()`) wins over a general
  coloured rule in the cascade, as it wins in Typst and Word; and a rule whose font style is
  explicitly empty writes `font-weight: normal; font-style: normal`, as its full style drops a
  general rule's bold or italic. `tests/design_formats.rs` reads such tokens in the three
  formats (`color: inherit` would take an enclosing token's colour). `[design.code] theme`
  selects the theme: layer 0's `"InspiredGitHub"` is the file; `"none"` turns the syntax
  colours off in every format; another of two-face's theme names is that theme, normalised, in
  HTML and Word (the PDF keeps Typst's own theme for it, exception 16); any other
  name is a design error with a did-you-mean hint, and the terminal themes `ansi`, `base16`
  and `base16-256` are refused. The default theme's `theme.toml` no longer sets `code_theme`;
  a theme chain's `code_theme` still wins in HTML. HTML scopes the light theme to `@media
  print, not all and (prefers-color-scheme: dark)` and `code_theme_dark` to `@media screen and
  (prefers-color-scheme: dark)`, so print always takes the design's theme. HTML, Word and the
  Typst emitter share the language aliases (`console` and `shell` → `bash`, `jsx` → `js`,
  `fortran` → `f90`, `ipynb` → `json`; `syntax::alias`); `text`, `plain`, `txt`, `none`,
  `output`, `ps1` and `powershell` stay plain in HTML and Word, and the Typst source keeps them
  as written.
- **D27, the mono font in HTML.** `src/html/webfonts.rs` serves DejaVu Sans Mono Regular (400)
  and Bold (700) as WOFF (204,800 and 202,100 B, encoded from typst-assets' TTFs) under
  `writer/fonts/`, with the fallback `ui-monospace,monospace`, to a document with a code block
  or a notebook cell (`Features::code`); `[html] fonts = "system"` names the family without
  serving it. Inline code sets `Features::code` too (T113's HTML stage), so a page with
  inline code alone gets the faces and the code theme's CSS.
- **D28, MathML's font.** The `math` rule's stack is `fonts.math`'s family, the names an
  installed copy of it answers to (for layer 0's, "NewComputerModernMath" and
  "NewComputerModern Math", exception 25), then "STIX Two Math", "Cambria Math", "Libertinus
  Math" and `math`. Under `[math] mathml_font = "embed"` a
  declared `fonts.math` with files embeds those files (one `@font-face` per face, as §4.3);
  layer 0's New Computer Modern Math embeds
  `vendor/new-computer-modern-math/NewCMMath-Book.woff2` (760,576 B, about 1.01 MB as base64
  against the 0.52 MB of Latin Modern Math, which it replaces; vendored-assets.md); another
  family without files is named only.
- **D29, prompts in the PDF.** The PDF shows a cell's prompts, as HTML and Word do, under
  `[notebook] show_prompts`.
- **Code blocks** (C12, C14, C25, C26). A code block is `Source Code`'s lines, 9.5 pt DejaVu
  Sans Mono at 1.5 (a 14.25 pt pitch) in `colors.text`, in a box of `colors.code_bg` padded
  9.5 pt on each side. The 1.5 is `[design.code] line_height`'s: layer 0's `Source Code`
  names no line height, so that a user's `code.line_height` takes effect, and a `Source Code`
  line height wins over it in every format (the integration stage; `tests/design_formats.rs`).
  The text is 9.5 pt in from the text the block belongs to; no space above (the
  block before keeps its own: S under a tight item's text, C4, C22) and P below, also where it
  ends a list item (M4). Tabs stop every 4 columns (C25). The PDF: `lib.typ`'s `code-frame`
  and `code-layout`, `set raw(theme: "writer.tmTheme", tab-size: 4)`; `listing-line` sets each
  line of a numbered or highlighted listing as one full-width box at the code's own size, so
  the listing keeps 9.5 pt and 14.25 pt (it was 7.92 pt on 12.67 pt), its numbers in
  `colors.muted` in a column max(3, digits) + 1.5 digits wide, tagged as an artifact, and a
  highlighted line's `colors.highlight` band outset by the padding to span the box. Word: one
  `Source Code` paragraph per line (`Cell Output` in a cell's output; `src/docx/code.rs`,
  docx-output.md §4.6), the box drawn as direct borders, its sides hairlines in the fill colour
  whose `w:space` is the padding less Word's 1.4 pt offset (D26), the first line's top and the
  last line's bottom border, the fill as paragraph shading, `w:after` 0 between the lines and
  `keepNext` on line 1 and line n − 1, so that the first two and the last two lines stay
  together (C26); numbers are right-aligned `Code Line Number` runs in a hanging indent, and a
  highlighted line's shading is a full-width bar. Word's corners are square (C14, exception
  6), HTML's and the PDF's 2.75 pt. HTML: `pre`, each `.line` the box's width, a highlighted
  line reaching the box's edges through negative margins of the padding (below).
- **Tokens** (C16–C18). The PDF is Typst's highlighting with `writer.tmTheme`; HTML writes the
  normalised theme's classes; Word's 31 `*Tok` styles each take the look (colour, bold,
  italic) of one representative scope of the theme (`TOKEN_LOOKS` in `src/docx/code.rs`), and a
  run adds a direct `w:color`, `w:b` or `w:i` only where its own scope stack's look differs
  (C18). `assets/docx/styles.xml` names no colour.
- **Inline code** (C15). `Verbatim Char`, 0.9em mono (10 pt), on `colors.code_bg`: the PDF a
  box whose top and bottom outset leave the line's pitch alone, HTML `:not(pre)>code` with
  padding and a radius, Word `w:sz` 20 with a `w:shd` and neither (exception 6). A line with
  inline code keeps the paragraph's pitch (30.25 pt in every format).
- **Notebook cells** (D29, C23). A cell's input and outputs are P apart. Under `[notebook]
  show_prompts`, on by default, `In [n]:` above the input and `Out [n]:` above a counted result
  are `Cell Prompt` lines: 0.75em mono (8.5 pt) in `colors.muted`, nothing above, P below, kept
  with the next. Word gives the style the body's multiple of its own font's single line
  (`w:line` 330 for DejaVu Sans Mono at 1.6, where the defaults' 337 is Libertinus Serif's),
  as it does any style whose font is not the body's, so that its line is 1.6 × 8.5 pt as in
  HTML and the PDF. A stream on stderr and an error output are code boxes with a 1.5 pt left
  rule in `colors.error`, inside the padding, on a 7% tint of `colors.error` over
  `colors.background` (C23: `FBEDED` at layer 0, computed by `color.mix`, `color-mix()` and
  `src/docx/design.rs`'s `mix`); their text is 1.5 pt further in. The PDF's `Out` prompt shows
  the cell's count, HTML's and Word's the output's `execution_count`, which a notebook writes
  as the same number. On a screen wider than 64rem the default theme keeps the prompts in the
  left margin, out of the flow; in print and on narrower screens they are lines as above.
- **Callouts** (C21, C22, C24, D26). A callout is a block of `Callout`, 1.5em (16.5 pt) above
  and below, carried out of a list item (C22), in `[design.callout]`'s box: a 0.25em (2.75 pt)
  bar in `colors.callout.<kind>`, then the padding (0.85em above and below, 1.15em at the
  sides), so that its text is 15.40 pt in; no fill and no radius at layer 0 (a `fill` above 0
  is that tint of the kind's colour over `colors.background` in every format). Its title is
  `Callout Title`: the heading font, bold, in the text colour, 0.4em above the body (C24). The
  PDF: `callout.typ`, D26's `style-box`, the title a sticky block, `writer-above` and
  `writer-below` marks for the list items. HTML: the bar is a background gradient of the bar's
  width, so that the text is exactly padding + width in (Chrome snaps a border's width to whole
  device pixels). Word: the bar is the kind style's left border (`w:sz` 22, `w:space` the
  side padding less 1.4 pt), `w:ind` 308 and 253 twips, and the top and bottom padding are
  direct spacing (C21), shared with the neighbours so that the bar, which Word draws through
  a paragraph's spacing (T113's Word record, exception 23), runs along the padding as the box
  does in HTML and the PDF: the title's `w:before` is the padding plus the larger of
  `Callout`'s space before and the previous paragraph's space after (less a rule's line after a
  rule), and a previous paragraph whose space after is smaller than `Callout`'s space before
  takes that space as its `w:after`; the last paragraph's `w:after` is the bottom padding, and
  the next paragraph's `w:before` the padding plus the larger of `Callout`'s space after and
  its own (`callout_gap` in `src/docx/body.rs`; at the end of the body or a footnote the
  last paragraph keeps the padding alone). Word keeps the larger of two paragraphs' spaces, so
  the gaps are unchanged. Next to another callout, a bordered paragraph or a table
  the bar still runs through the space, and a callout that starts a later page loses its top
  padding in Word (exception 23). A callout that ends another keeps its bottom padding inside
  the outer one's: the shared last paragraph's `w:after` is both paddings, and the next
  paragraph's `w:before` holds them and the outer callout's space, as the boxes nest in HTML
  and the PDF. Code in a callout, as in a quote, takes the container's bar in Word (C20,
  exception 7).
- **Display math** (C19, C26, C27, D28). `Equation` has 1.5em above and below in all three,
  and an equation never breaks across pages. The math font is `fonts.math`, New Computer Modern
  Math at layer 0: the PDF sets it with `show math.equation: set text(font: ..)`, and so do
  HTML's equation images, which `src/typst/render.rs` sets at the design's `text.size` and
  HTML sizes in em of it (math.md §4.4); MathML as D28; Word names it in `settings.xml`'s
  `m:mathFont` (C19), under an installed copy's name, "NewComputerModernMath" at layer 0
  (exception 25). Word sets the equations in it where it is installed; where it is not, Word
  sets them in Cambria Math and shows no notice, pixel for pixel as when `m:mathFont` and
  every math run name Cambria Math (T113's Word record, second reading: case-m and a display
  sum with limits, docs/dev/docx-validation.md). Naming the design's font costs nothing where
  it is missing, so Word keeps no Cambria Math exception; Word's lines round an equation are
  its own OMML layout's under either name (exception 24). A Word with the font installed was
  not read. A numbered equation's frame paragraphs in Word
  take `w:before` = max(0, Equation's space before − the previous paragraph's space after).
  The box each format counts the spaces from differs (exception 24).
- **HTML.** The vocabulary sets `pre` from `Source Code` and `[design.code]`, inline code from
  `Verbatim Char`, the prompt from `Cell Prompt`, `.equation` from `Equation` and `.callout`
  and `.callout-title` from `Callout`, `Callout Title` and `[design.callout]` (C13; no
  `[data-style]` rule for these six; §8.8); the default theme keeps none of their values
  (html-output.md §7).
- **Out of scope.** LaTeX's code, math and callouts (C28; the LaTeX template's callout box keeps
  its `!5!white` back colour and white title, below); tables in list items and `Compact`'s cell
  role (T114); footnotes (T115); keep rules beyond C26 (T117).

Measured with `scripts/xfmt/run.py` (R12's p7, case-d, case-l to case-o and the integration's
case-n2 and case-o2; R13 §3.2's c): every code, callout and cell row agrees within 0.03 pt
between Word's XML model and the PDF, and HTML on screen after c within 0.05 pt (Word / PDF /
HTML: p7's three code rows 32.70 / 32.69 / 32.65, 14.24 / 14.25 / 14.25 and 35.82 / 35.82 /
35.82, case-d's two 31.34 / 31.32 / 31.28 and 44.00 / 44.02 / 44.00; a paragraph to code
38.74 / 38.73 / 38.72, code to a paragraph 37.40 / 37.42 / 37.40, a tight item's text to code
28.84 / 28.83 / 28.82; around a callout 43.46 / 43.45 / 43.44, its title to its body 22.01 /
22.00 / 22.00, a callout to the next 52.81 / 52.80 / 52.78; between a cell's input and its
outputs 45.89 / 45.90 / 45.88, a prompt to its code 36.68 / 36.67 / 36.66; printed HTML on
Chrome's 0.75 pt grid, mean within 0.07 pt). Across the line, the PDF and HTML put code text
9.5 pt and a callout's text 15.40 pt from the margin (`tests/typst_code.rs`; HTML read through
DevTools); the harness models no x position in Word, which Word itself gives (below). One
build of the three formats (`tests/design_formats.rs`) reads acceptance 2 and 4: one callout
palette, no fill, C24's title, a declared fill one tint, and the math font in the PDF's
embedded fonts, `m:mathFont`, MathML's `@font-face` and the image renditions.

Word itself (docs/dev/docx-validation.md, "T113 Word record", Word for Mac 16.115.2, read
from the screen on a 0.2 pt grid): every code, callout and cell row of case-l, case-n,
case-n2, case-o, case-o2, p7 and case-d within −0.24..+0.29 pt of the model (C30: p7 32.61,
14.40, 35.79; case-d 31.21, 43.99; a paragraph to code 39.01; code to a paragraph 37.39;
around a callout 43.40 and 43.60; a title to its body 22.00; a callout to a callout 52.80; a
cell's input to its output 45.80 to 46.00). Code text at the margin + 9.41 (9.50 in the PDF
and HTML), 35.21 after line numbers (35.25), 25.21 in a quote (25.25); a callout's text at
15.40 (15.40). The code box within 0.13 pt of its padding above and below and 0.10 pt of the
margin on the left, 0.45 pt wider on the right than HTML's and the PDF's, with square corners
(C14); a highlighted line fills the box's width (acceptance 3). Two readings changed the
layout or this text: the callout's bar ran through its outer spacing (3.1–3.7 pt longer than
HTML's at the top after a paragraph, code or a heading, 16.4–16.6 pt at every bottom, two
adjacent callouts' bars meeting), which the neighbours' spacing above now takes out (C21,
exception 23; Word's second reading puts every bar end beside a paragraph, a heading, a
caption, code or a rule within 0.23 pt of the PDF's and of HTML's after c); and quoted code's
fill starts 9.40 pt left of the text, where HTML's box starts, not at the bar (exception 7).
The second reading also read case-m: with `fonts.math` installed nowhere Word sets the
equations in Cambria Math (C19 above), and its OMML layout leaves more room above a display
equation's ink and less below than the PDF and HTML (exception 24).

**Tables (T114, 2026-11-28; R13 §3.4 M10, §4.3, D9, D16, D30, D31; the coordinator's C31–C43,
all in force).** `APPLIED` gains `TABLES` (`[design.table]`, and the style `Compact` of table
cells: 0.5em above and below, the y inset, and `align = "left"`). Layer 0's table has three
rules, 1.5 pt above and below and 0.75 pt under the head rows, in `colors.text`; no grid; a
0.65em (7.15 pt) x inset; bold head rows; no fill; the full text width; and 1.5em (16.5 pt)
above and below (C31: `[design.table] space_before` and `space_after`, new keys, not a
`[design.styles.Table]` entry, whose name Word's table style holds; a captioned table keeps
Figure's spaces, T110). Word, the PDF and HTML apply them:
- **D30, columns by content.** Where the source gives no column widths a full-width table shares
  the text width by its content: HTML's automatic table layout at `width:100%`, the PDF's
  columns as `fr` shares of each column's widest line (`column-widths` measures the cells
  unbroken in a `layout`, a cell spanning columns after the single cells, narrowest first,
  widening the columns it covers by even shares where they hold less than its line, as CSS
  does, so that a column only spans cover is not left at `0fr`; `full-columns` falls back to
  Typst's `auto` columns when they overflow the width), Word's autofit at
  `<w:tblW w:w="5000" w:type="pct"/>` (Word's own split, which T114's Word record puts within
  0.28 pt of HTML's and the PDF's wherever no cell wraps: column 2's text at 394.59–394.73 /
  394.62 / 394.45 pt beside a long text column, 233.77–234.05 / 234.02 / 233.92 between two
  short ones, p10's 247.99–248.00 against the PDF's 248.10). Given widths are kept in all
  three; widths that all are given and sum under the text width make the table their sum wide
  in all three (C37: HTML writes the table's `width:S%` and each `<col>` its share of it).
  `width = "content"` is HTML's `auto`, the PDF's `auto` columns (left-aligned) and Word's
  `auto` width with autofit. Mixed given and automatic widths: the given ones are kept and the
  others share the rest by content (the PDF's `full-columns`, CSS's automatic layout, Word's
  autofit over `tcW` `auto`). Exception 12 narrows to cells that wrap.
- **D31, row headers bold.** A header cell in the body (a DataFrame's index, a Typst source's
  header cell) takes `header_weight` in all three, as the head rows do: the Typst emitter wraps
  it in the package's `writer-th`, HTML's `th` and Word's direct bold stay. Several head rows
  are all bold, with the header rule under the last.
- **Rows** (C32, C33, C36). A row's pitch is its line box + 2 × 5.5 pt + the stroke of a rule
  between it and the next row, in all three, as Word adds a border's full width (T103): the
  header row is 29.35 pt from the first body row, body rows 28.60 pt apart (17.60 pt between
  a cell's two lines). HTML's collapsed borders lie between the table's margin and the cells'
  padding; the PDF adds each rule's halves to the insets of the rows it touches and the outer
  halves to the inset of the block around the table (§6.2); Word's `tblBorders` and `firstRow`
  bottom border count in full. A table of head rows only ends with the 1.5 pt rule (Word: a
  direct `sz` 12, since `firstRow`'s 6 would win; HTML: the header rule is on
  `thead:where(:not(:last-child))`, so that a narrower or zero outer rule is not overruled by
  it in the collapsed border, as the PDF's `ruled` and Word's `head_rule`). A foot gets no
  divider: three rules only (HTML's `--w-border` divider goes). Cells are top-aligned (C32:
  Word's `firstRow` loses its `w:vAlign bottom`) and never justified (C33:
  `Compact`'s `align = "left"`; a column's own centre or right alignment is kept, and a
  captioned table's cells stay left in the PDF).
  `header_fill` is Word's `firstRow` `w:shd` (direct on further head rows), Typst's `fill` for
  the head rows and HTML's `thead th, thead td` background; unset at layer 0.
- **The PDF** (C35). The emitter writes every table as the package's `writer-table(head:,
  body:, foot:, ..)` with `table`'s arguments (typst-dialect.md §2.4, §5.4), and a table
  figure with `kind: table`. `table-look` lays it out (§8.7): `stroke: none`, three
  `table.hline`s in `rule_color`, the insets above, the head rows' weight and fill; one
  `/S/Table` per table stays in the tagged PDF. The frontend reads `writer-table` and
  `writer-th` back for the round trip. The rules overhang the table by half their thickness
  (exception 26).
- **Word** (C38, C39, C40). The Table style holds `tblBorders` top and bottom (`sz` 12),
  `tblCellMar` left and right only (143 twips; top and bottom 0, the y inset being `Compact`'s
  spaces) and `firstRow`'s bold and bottom border (`sz` 6) (`paint_table`, docx-output.md §2.3);
  `Normal Table` keeps its 108 twips for an equation's frame. A table holds no space, so its
  neighbours do, by the larger-of rule (`separate_table`): the paragraph above takes the larger
  of its space after and `space_before`, the paragraph below the larger of its space before and
  `space_after` (`table_after`), except under the table's own caption, at an equation's frame,
  in a tight list (S, C4) and at a container's edge. Between two tables a separator paragraph
  of `w:before` 316 and an exact 14-twip line (0.7 pt, Word's least) makes the 330 twips exact;
  after a table that ends the body, a footnote or a cell its `w:before` is 0 (docx-output.md
  §4.1, §4.12). A table that opens the document has no paragraph above it, so a separator
  before it holds its space before (§0.3 "Page tops": 316 twips, or a design div's own space
  where the table opens such a div; none for a quote, whose space before is 0), and the first
  row is 104.18 / 104.20 pt from the page top in the Word model and the PDF (`case-s`).
- **Containers** (C39). A table carries its spaces out of a list item, as quotes and code do,
  in all three (the PDF's `writer-table` marks; HTML's `:is(ul,ol):has(>li>p)>li>table`, C150,
  gives a table under
  a loose item's text its own space above, where the list rule would make it S). A quote's, a
  callout's and a design div's own spaces hold at their edges, and so do a notebook cell's: a
  table that is a cell's output is 37.25 pt from the text around the cell (the PDF's
  `table-edge`, which gives the cell's spaces to the table at an output's edge only; HTML's
  `.output>table:first-child`; Word's no raise and the cell's own space below); a table that
  is all of a design div with 30 pt spaces is 54.61 / 54.60 / 54.60 pt from the text on
  either side (`case-s`). A table in a list item, a quote, a callout or a design div starts
  at the container's text: its cells' text is 7.15 pt in from it in HTML and the PDF (37.40
  pt in an item, 22.40 pt in a quote, 22.00 pt further in a design div of a 2em indent), and
  Word writes `w:tblInd` (the container's left indent) with a `dxa` width. A table that starts
  a list item follows a marker paragraph in Word (exception 28).
- **HTML.** The design's `table_rules` (§8.8, html-output.md §7) replace the default theme's
  table block; `theme.css` keeps no table literal, and HTML's forced `tabular-nums` goes (C34:
  Libertinus Serif and Source Sans 3 default to tabular figures). Chrome snaps a border to whole
  device pixels, exact for layer 0's widths (exception 27).
- **Out of scope.** LaTeX's tables keep the template's booktabs (C41, the coordinator's
  2026-11-23 decision above). The tagged PDF marks a `writer-th` cell as a data cell (`TD`):
  Typst 0.15.1 tags a cell as a header only inside `table.header` (a row header needs
  `pdf.header-cell`, behind its accessibility extras), so D31's row headers are bold only there.

Measured with `scripts/xfmt/run.py` (C42: the Word model's tables, `word.py`; R12's p7, p10 and
case-d, and T114's case-p, case-q and case-r; R13 §3.2's c): every table row agrees within 0.03 pt
between Word's model and the PDF and within 0.05 pt in HTML after c, printed HTML on Chrome's
0.75 pt grid (Word / PDF / HTML after c: a paragraph to a table 41.11 / 41.10 / 41.10, the header
row to a body row 29.36 / 29.35 / 29.34, body rows 28.61 / 28.60 / 28.59, a table to a paragraph
41.11 / 41.10 / 41.10, a table to a table 48.11 / 48.10 / 48.09, a table to a Heading 2
61.08 / 61.07 / 61.06 and back 39.02 / 39.03 / 39.02, a caption to its first row 29.85 / 29.83 /
29.80, a captioned table's last row to a paragraph 43.86 / 43.85 / 43.84; p7 38.38 / 38.35 /
38.34, 26.63 / 26.60 / 26.59, 25.88 / 25.85 / 25.84, 38.38 / 38.35 / 38.34; p10's R12 §8 rows
34.52 / 34.52 / 34.48, 19.74 / 19.75 / 19.71, 37.99 / 38.00 / 37.92, 35.35 / 35.33 / 35.33,
23.08 / 23.07 / 23.05, 19.74 / 19.75 / 19.71, 38.10 / 38.08 / 38.07; case-d 29.85 / 29.84 / 29.80,
29.36 / 29.35 / 29.34, 43.86 / 43.85 / 43.84; case-q's loose item's text to its table and that
table to the next item 41.11 / 41.10 / 41.10, a quote's edges 37.26 / 37.25 / 37.24, a table in
a callout's flow 41.11 / 41.10 / 41.10, a table that ends a callout to the next paragraph
50.46 / 50.45 / 50.44, a plain div (`::: box`, no style: the body flow) 41.11 / 41.10 /
41.10; case-r's header-less rows 28.61 / 28.60 / 28.59, a two-line cell's lines 17.61 / 17.60 /
17.60, row headers 29.36 / 29.35 / 29.34 and 28.61 / 28.60 / 28.59, a cell's output table to
the text around the cell 37.26 / 37.25 / 37.24, and a table inside an output to the output's
paragraph 41.11 / 41.10 / 41.10). No page break moved: p7, case-d and case-p are one page each,
and p10's page 2 starts at the same paragraph (HW1; the Word model, which now places tables,
reaches it 0.03 pt from the PDF).
The rules' ink is 1.500 / 0.750 pt in the text colour in all three (`tests/design_formats.rs`
reads them in each format's output, at layer 0 and with a declared `colors.text`); HTML's on
screen draws them as 2 / 2 / 1 px.

Word itself (docs/dev/docx-validation.md, "T114 Word record", Word for Mac 16.115.2, read from
the screen on a 0.2 pt grid; case-p, case-q, case-r, p10 and a probe): every row gap within
−0.46..+0.34 pt of the model, Word drawing a row's text about 0.2 pt lower against the body (into
a table +0.17 on average, out of one −0.16; each table's height holds); the rules drawn 1.4 (four
of them 1.2) and 0.6 pt for the DOCX's 1.5 and 0.75 (`w:sz` 12 and 6) on that grid, and ending
at the table's edge (exception 26); cell text within −0.19..+0.10 pt of the prediction
(37.40–37.41 pt in an item, 22.41 in a quote); D30's split within 0.28 pt of HTML's and the
PDF's (exception 12); two tables' rows 48.00 pt apart through the separator (48.11); C40's
marker paragraph (exception 28) and the callout bars beside tables (exception 23). No model or
code change followed.

**Footnotes and bibliography (T115, 2026-11-28, and its follow-up, 2026-11-29; R13 §3.4 M12,
§4.3, D32–D36; the coordinator's C44–C57, all in force, C45 as D36 revised it).** `APPLIED`
gains `FOOTNOTES`: `[design.footnotes]` (§2.2; the separator 33 % of the text width, 0.5 pt in
`colors.border`, `gap` 0.5em = 5.5 pt, `clearance` 1em = 11 pt, `raise` 0.25em of the text a
mark sits in, D36) and the styles `Footnote Text` (0.9em = 10 pt, `indent = { first_line =
"1em" }` = 10 pt), `Footnote Reference` (0.65em, 7 pt by D19; D36) and `Bibliography` (0.95em =
10.5 pt, `space_after` 0.75em = 7.875 pt, `indent = { hanging = "2em" }` = 21 pt). A paragraph
style's `indent` gains
`first_line` and `hanging` (C47; em of the style's size, at most one of them above zero), which
every format reads for every paragraph style: Word's `w:firstLine` or `w:hanging` with `w:left` =
left + hanging, HTML's `text-indent` (with `padding-left` for a hanging indent) on the style's
own paragraphs (`>p` of a styled div, a quote, a description, a callout and the abstract, since
a container would pass `text-indent` to the first line of a list or code block in it), Typst's
`par(first-line-indent: (amount, all: true), hanging-indent:)`; Footnote Text's and
Bibliography's are placed as below. An unset `first_line` or `hanging` reaches the package as
`null`, so that its merge over the built-in design does not bring layer 0's back. Word, the PDF
and HTML apply them:
- **The note's geometry** (C48, C49, C51). A note is Footnote Text's size on the body's line
  height (pitch 16.00 pt), two notes are `gap` apart (21.50 pt baseline to baseline), the
  separator is `clearance` below the body's last line box and `gap` above the first note's, and
  a page's last note ends on the bottom margin (the PDF's and Word's). The PDF: `note-layout`
  (lib.typ) and `footnote-entry` (design.typ) write `footnote.entry`'s `gap`, `clearance`,
  `separator` and `indent` in points and the note's text keys through a show-set rule, which
  beats the entry's built-in `0.85em` and `0.5em` leading; `spacing-model`'s note gap is the
  design's (§6.2). Word: Footnote Text's `w:before` the gap and `w:after` 0, no `w:line`; the
  separator and continuation separator one paragraph (docx-output.md §4.8): a bottom border of
  the separator's width and colour, `w:before` = clearance − 14 twips − the stroke (196),
  `w:after` 0 (Word adds it to the first note's space before, which is the gap; T115's
  follow-up), an exact 14-twip line with a one-point mark and `w:ind w:right` = the text width
  less 33 % of it; settings.xml's `w:footnotePr` names both, so that Word draws them
  (exception 32). HTML: `.footnotes` at Footnote Text's size,
  `.footnotes>hr` the separator (a `border-top`, clearance above, gap below, 33 % wide from the
  left) and two notes `gap` apart (`note_rules`, §8.8); the endnotes keep their place and
  back-links (exception 1).
- **D32, the note number 1em in.** The PDF's `footnote.entry(indent:)` is Footnote Text's
  `first_line` (10 pt), and Word gives a note's first paragraph `<w:ind w:firstLine="200"/>`
  (its later paragraphs none); a note's later lines start at the text's edge. The text after the
  number starts 0.05 em (0.5 pt) after it in the PDF, Typst's; Word applies no character spacing
  on the number's run, so the DOCX follows it with a run holding a hair space (U+200A) with
  `w:spacing` of 0.05 em less the hair space's advance (5 twips at 10 pt in Libertinus Serif;
  the whole 0.05 em in a family without a `hair_space` in `metrics.toml`: one without bundled
  metrics, or Aptos or Georgia, which have no U+200A, so Word draws the hair space from another
  font and the gap is wider by its advance, not read), which Word honours (T115's follow-up:
  0.44–0.46 pt after one digit, 0.38 after two; exception 35, resolved). HTML's endnotes keep
  their numbered list. An `indent` without
  `first_line` (`indent = "0pt"`) puts the number at the text's edge in the PDF as in Word.
  Footnote Text's left and right indents move the whole note and its `align` aligns it in all
  three: the PDF's `pad` and `align` around each entry (`note-layout`), Word's style, HTML's
  margins on `.footnotes>ol>li` and `text-align`. Its `border`, `fill` and `padding` reach Word
  only (not measured).
- **D33, one gap inside a note.** A note's paragraphs, and a paragraph and a list or quote in
  it, are `gap` apart, as two notes are: the PDF's `par(spacing: gap)` and `block(below: gap)`
  in an entry, Word's Footnote Text spaces, HTML's `margin-top` on a note's `p`, `ul`, `ol`, `dl`
  and `blockquote` after another, and on those of a quote in a note. A loose list's items are
  the gap apart too; a tight list's
  items stay `S` apart (List Item's 2.75 pt: Word writes it as `w:before` 55 on each item after
  the first, so the paragraphs before and after the list keep the gap). A quote in a note is
  Block Text at the note's size in all three: Word's Footnote Block Text takes Block Text's
  border, colour and side indents (C52). Blocks with their own design spaces keep them
  (exception 33).
- **C44, C45 and D36, the marks.** The mark in the body and a note's own number are Footnote
  Reference's size (0.65em, 7 pt; D36 revised C45's 0.75em) in the text colour (signed D20
  supersedes R13 §4.3's "marker in link colour"), raised by `[design.footnotes] raise` (D36:
  0.25em of the text the mark sits in, rounded to 0.5 pt as sizes are: 3 pt in 11 pt body text,
  2.5 pt in a 10 pt note or caption): the PDF's `super(typographic: false, size:, baseline:
  -raise)` at the text's size (`note-raise`, design.typ), Word's `w:position` 6 on Footnote
  Reference and 5 on a note's number and on a mark in 10 pt text (`vertAlign` would shrink the
  run again), HTML's `vertical-align` of the raise as a length with `line-height: 0`: 0.2727rem
  (3 pt) on `.footnote-ref`, and a rule of its own for the marks in a heading, the title or
  subtitle, a caption, a note, a quote or a table cell whose style's size gives another raise
  (`mark_raise_rules`, §8.8; at layer 0 Heading 1's 20.5 pt 5 pt, Heading 2's 16 pt 4 pt,
  Heading 3's and Subtitle's 13 pt 3.5 pt, Title's 26.5 pt 6.5 pt, a caption's and a note's 10
  pt 2.5 pt). A probe with marks in each read the PDF's and printed HTML's raises within 0.01 pt
  of each other (5.00 / 4.99 in Heading 1, 4.00 / 4.00 in Heading 2, 3.50 / 3.49 in Heading 3,
  3.00 / 2.99 in the body, a quote and a table cell, 2.50 / 2.50 in both captions; Word's runs
  `w:position` 10, 8 and 7 in the headings and 5 in the captions, the others the style's 6), and
  no heading's or paragraph's box grew in HTML. At layer 0's sizes every line with a mark or a
  note's number keeps its pitch in all three: Word grows a line only where the raised run
  reaches above the line's box, which D36's 7 pt raised 3 pt (9.26 against the body's 9.83) and
  raised 2.5 pt (8.76 against the note's 8.94) do not (exception 36, resolved by D36 at those
  sizes). At other sizes the 0.5 pt rounding can take a note's number past Word's limit (raise +
  0.894 × number > 0.894 × note size): with 10 pt text (6.5 pt numbers raised 2.5 in 9 pt notes)
  Word's model grows each note's numbered line 0.27 pt, with 12 pt text (8.0 raised 3.0 in 11 pt
  notes) 0.32, and with a 9 pt Footnote Text (7.0 raised 2.5) 0.71; body lines and the PDF and
  HTML keep their pitch (exception 36). A superscript in a note's text (`^2^`, a superscript
  citation style's numbers) keeps the body's look at the note's size, as in Word and HTML (since
  T118 D54's size and raise of the note's text, 6.5 pt raised 2.5): the PDF's rule raises the
  entry's number alone, which it finds by the structure Typst 0.15 gives an entry (a superscript
  around a direct link).
- **The bibliography** (C46, C47, C50). Entries are Bibliography's size and space after (pitch
  16.80 pt within an entry, 24.675 pt from entry to entry; Word's 24.708 with `w:after` 158),
  and its `indent.hanging` is both the label column and the hanging indent (21 pt): a numeric
  style's label sits at the left edge and its text and later lines at 21 pt, an author-date
  style's entries hang by 21 pt without a label, and an unlabelled style that does not hang
  stays flush. The PDF: writer's own content in place of Typst's `#bibliography`, rendered by
  writer's CSL engine as HTML's and Word's are: `writer-bibliography(sources:, style:,
  title:)` writes the title as an unnumbered Heading 1 labelled `<refs>`, listed in the
  contents (the document's `reference-section-title`, else the term in its language), and each
  `writer-bib-entry` is a paragraph labelled `ref-KEY` with its label in a box as wide as the
  hanging indent or the label (typst-dialect.md §5.6); the tagged PDF marks each entry a
  paragraph (`P`), not a list item. Word: each entry's direct `w:ind w:left="420"
  w:hanging="420"` and a left tab at 420 replace `toc.rs`'s 720 twips (docx-output.md §4.14;
  a wider label, exception 29). HTML: `.csl-entry` from the style, `.csl-left-margin`'s
  `min-width` and `.csl-right-inline`'s margin the column (`bibliography_rules`, §8.8).
- **D34, citations link to their entries.** Each cited item is its own link to its entry, in the
  text colour with no underline (D20), the affixes and delimiters outside it: the PDF's
  `writer-cite[source][rendered]`, whose rendered half holds `#link(label("ref-KEY"))[..]
  <writer-plain>` per item (Typst's entry → citation back-links go); HTML's `<a
  href="#ref-KEY" role="doc-biblioref">`, the entry's id; Word's `w:hyperlink w:anchor` to one
  bookmark per entry (`resolve::anchor("ref-KEY")`, within V08's 40 characters). An item links
  only to an entry the document writes, and never inside a link or around one (an item that
  holds a DOI or URL link in a note style, an item in a link's text): no format nests links
  (HTML, Word) or keeps the outer one (the PDF), so all three write such an item unlinked
  (`cite::render::holds_link`). A collapsed range links its visible items only ("1–4" links 1
  and 4). A paragraph or a note that is one citation builds tagged (C55: the paragraph's
  `#h(0pt)`, `only_a_link`). Raw Typst that cites places its own bibliography (exception 30);
  `.typ` inputs, fragments and `writer-doc.with(bibliography:)` keep Typst's (exception 31).
- **Out of scope.** LaTeX (exception 34). D35: Word itself is read for T115 by a later stage
  (docs/dev/docx-validation.md); the readings below are the Word model's.

Measured with `scripts/xfmt/run.py` (C53: `word.py` models Word's notes, their separator and
the bibliography's x; T115's case-t, case-t2, case-u and case-v), Word model / PDF / HTML after
c / printed HTML, all within 0.3 pt (print 0.5): a note's pitch 16.01 / 16.00 / 15.98 / 15.75;
note → note and two paragraphs of one note 21.51 / 21.50 / 21.48 / 21.75 (21.00 on some print
rows, Chrome's grid); a quote in a note, its two paragraphs and the note after it 21.51 / 21.50 /
21.48 / 21.75 (21.00); a paragraph to a list in
a note and back 21.51 / 21.50 / 21.48 / 21.75, tight items 18.76 / 18.75 / 18.73 / 18.75, loose
items 21.51 / 21.50 / 21.48 / 21.00; the body's last line to the first note 365.45 / 365.51
(case-t) and 456.22 / 456.26 (case-t2); the separator's rule at 582.73 / 583.02 pt in both
(exception 32), 149.70 / 149.67 pt long, 0.50 pt in `#c8c9c3`;
the last note's baseline on the bottom margin, 763.98 / 763.96 pt; a note's number 10.00 /
10.00 pt in from the text's edge and its text at 13.77 / 13.75 (10 + 0.465 × 7 + 0.5 = 13.755 for
D36's 7 pt number). Body lines with marks
30.26 / 30.25 / 30.25 / 30.00–30.75 apart, as without (P + pitch). The bibliography: a
Heading 1 to the first entry 30.02 / 30.01 / 30.00 / 32.25; entry → entry 24.71 / 24.67–24.68 /
24.66 / 24.75; within an entry 16.81 / 16.80 / 16.79 / 16.50; the label at 0 and the text and a
continuation line at 21.00 / 21.00 / 21.00 / 20.63 pt from the text's edge in case-u (IEEE,
labels to [11]), case-v's (APA) continuation at 21.00 / 21.00 / 21.00 / 20.63; the last entry to
a paragraph 25.15 / 25.13 / 25.10 / 24.75. Every HTML row agrees, the endnote after a note that
ends in a quote among them (its back-link in the quote's last paragraph). The 30 earlier tables
did not move. `tests/typst_notes.rs`, `tests/docx_notes.rs` and
`tests/html_notes.rs` check the sizes, the PDF's run positions, Word's and HTML's markup and that
every citation link reaches its entry: the PDF's `/Link` annotations by destination, HTML's
hrefs by id and Word's anchors by bookmark, a note's citation included.

Word's reading (D35; docs/dev/docx-validation.md, "T115 Word record") agreed on the
bibliography, the note pitches within a paragraph, the last note line, the marks' raise and the
citations, and corrected Word's model (2026-11-29, `scripts/xfmt/word.py`): a line that holds a
raised run grows (exception 36), a note that does not fit below its reference splits (the
reference's line keeps as many note lines as fit, at least one, the page takes no more body
lines, and the rest opens the next page's notes under the continuation separator with no space
before; Word and the PDF split t115-split's note), and a note's text starts at its number's own
advance (exception 35). Between that correction and T115's follow-up, at T115's marks, the rows
into a line with a mark read 32.02 (W+1.77), into a note's numbered line 23.67 (W+2.17),
case-t's first note 347.99 against the PDF's 365.51 (W−17.52; Word read 1NA1 at 588.70, the
model 588.78) and its rule 571.94 against 583.02 (W−11.09, exception 32), case-t2's 450.53
against 456.26 and 578.41 against 583.02, and each note's text x 13.95 against the PDF's 14.45
(W−0.50). The model's baselines read within 0.23 pt of Word's on case-t, case-t2, case-u,
case-v and t115-foot (whose pages it now breaks as Word does).

T115's follow-up (2026-11-29; D36; docs/dev/docx-validation.md, "T115 follow-up Word record")
read D36's marks, `w:footnotePr` and three forms of the number's gap in Word, and acted on the
reading. D36's marks grow no line (marks 7.07–7.10 pt raised 2.99–3.01, note numbers raised
2.59–2.61, every pitch as without a mark). With `w:footnotePr` Word draws footnotes.xml's
separator and adds its space after to the first note's space before (20.40 pt from the rule's
centre to the first note line with 5.5 pt after, 14.80 with none; the model 14.69, the PDF
14.44), hence `w:after` 0. A hair space run after the number gives the gap (0.44 pt; a
zero-width space gives none). `word.py` adds the two spaces, draws the separator (footnote −1,
as Word does) above a continued note and puts the gap run in `text_x`; with D36 its rows are
those above again, every row of case-t and case-t2 within 0.3 pt of the PDF's (the rule, 582.73
against 583.02, the farthest), and the harness's checks outside tolerance are its 12 earlier
ones. What Word does beyond the model stays in exception 32. A reading of writer's own build
with those changes (the record's "Confirmed" part: case-t, case-t2, case-u, t115-split and
t115-foot, 826 readings, page 3 of t115-foot included) confirmed them unpatched: no line
grows (body pitch 30.20–30.40, first baselines 80.50, notes 21.40–21.60 and 16.00, marks
7.07–7.10 pt raised 2.99–3.01, numbers raised 2.59–2.61); footnotes.xml's rule is on all seven
pages, 14.80 pt above the first note line (9.20 above a continued note); the gap is 0.44–0.46
pt after one digit and 0.38 after two; the bibliography and its links read as in T115. It
added a second case of Word ending a page one line early (t115-foot's FR1) and the rule's
offset with thirteen note lines (exception 32), and a mark's x after a kerned pair at a line's
start (FA1 +0.57 pt against the PDF, TA1 +0.43): the PDF kerns and Word, without `w:kern`,
does not, which T118 owned (`text.kerning`; Word kerns since T118). No model or product change
followed; `docs/dev/word-record/t115/variant.py` gained `after`, the probe that exception 32
names for the early page end.

**Furniture, page numbers and the page background (T116, 2026-11-29; R13 §2.8 rows 5.19–5.32,
§4.3, D6, D37–D43; the coordinator's C58–C67, all in force).** `APPLIED` gains `PAGE_NUMBERS`:
layer 0's `[design.page.footer]` (`lines = ["{page}"]`, centred, 0.75em = 8.5 pt, `colors.muted`,
on every page, page 1 included, D6; since D70 the size and colour are the `Footer` style's, C120), `page.print` (`"margin-boxes"`) and the styles `Header`
(1em, `colors.text`) and `Footer` (0.75em, `colors.muted`), neither with a font (D39). Layer 0
sets no offset (C66). Word, the PDF and printed HTML apply them:
- **D37, the offsets.** An unset `header_offset` or `footer_offset` is half of that side's
  margin in all three formats (12.5 mm under D5's 25 mm, 5 mm on a 10 mm margin); an explicit
  offset is kept as given. It runs from the page edge to the furniture's outer line box (§9.1).
  The Design and `writer-defaults.json` keep an unset offset `null` (C66): `Page::offsets()`
  gives HTML and Word the effective pair, and `lib.typ`'s `furniture-slot` halves the margin
  that `writer-doc` sets, so a template's own `margin:` moves the furniture with it. Word's
  unset offsets were 720 twips (12.7 mm) and Typst's 30 % of the margin; at 25 mm both are now
  709 twips (12.5 mm).
- **D38, replacing the built-in slot.** A non-empty slot or variant from any layer above layer 0
  replaces layer 0's slot whole (`merge.rs`'s `clear_furniture`): nothing of the built-in footer,
  its alignment, size or colour, is inherited, so a user's footer takes the slot's own defaults
  (§3.2: left, and the `Footer` style's size and colour, 0.75 of `text.size` and `colors.muted`
  at layer 0), and a user's slot that sets only a `first`
  variant leaves later pages without a number. Themes over themes still deep-merge, and an
  explicitly empty slot or variant still clears: an empty `[design.page.footer]` removes the
  number in all three. A layer that only empties a variant leaves layer 0's slot below, so a later
  layer's slot still replaces it whole and keeps that empty variant, whichever of the two layers
  comes first (a theme's empty `first` under a project's footer lines: the project's footer,
  left-aligned, from page 2 on). Besides `{page}` and `{pages}`, a line's text takes the document
  keys `{title}`, `{subtitle}`, `{author}` (every author's name, joined with ", "), `{date}` (as
  written) and `{meta.KEY}` (§9.2; any front-matter key, the ones the frontend keeps apart, such
  as `keywords` and `lang`, included). `Design::fill_document_keys`
  (`src/design/document_keys.rs`) fills them once per document in the pipeline's `resolve_design`,
  before the `{page}`/`{pages}` split, for every format, and `writer dump --design` shows the
  filled text. Any other `{…}` stays literal. The Typst package expands only `{page}` and
  `{pages}` (typst-dialect.md, T116's note). A document value that itself holds `{page}` becomes a
  counter (a limit, not checked). In every language, right-to-left ones included, `{date}` stays
  as written and `{page}` and `{pages}` are Western digits (`1`, `2`, …): no format localises
  them (settled in T118, 2026-12-03; R13 §2.9's metadata row).
- **D39 and C63, the lines' font.** A slot's lines take the `Header` or `Footer` style's font
  and line height, else the body's (layer 0 sets neither): the PDF's `furniture-slot` as since
  package `0.4.0`; Word's line runs (`w:rFonts`), and a paragraph-mark `rPr` and the tab run
  before a right line at the line's size and font; HTML's margin boxes' `font`, and the screen
  markup's (fixed print's copy among it) `font-family` and `line-height` when the style sets
  them. With a bare tab, the style's size (the footer's 8.5 pt) set the height of each line with
  a right column in another size: in Word's model, `examples/letter`'s 7.5 pt footer lines with
  a right column sat 1.79 and 0.42 pt above the PDF's and its rule 2.91 pt; they are now at
  780.26 / 790.41 and the rule at 770.59, against the PDF's 780.32 / 790.45 and 770.79, and
  case-x4's 9 pt header and 7 pt footer, both with right columns, keep every line within 0.03 pt
  of the PDF.
- **D40, D42 and C60, HTML.** Screen HTML draws no slot to which no layer above layer 0 gives
  content (`FurnitureSlot::on_screen`; `design_furniture` returns `""`): an empty `first` or
  `rest` only trims layer 0's slot, which stays off screen. So the built-in number appears in
  print only (exception 10); a user's slot shows on screen as before. Such a slot prints as
  margin boxes in either print mode. The print boxes of a slot only layer 0 sets come in
  `defaults_css`, before the theme's CSS (R13 D16); a user's, a trimmed built-in slot's among
  them, come in `layout_css`, after it. The default
  theme's `print.css` drops its `@page { @bottom-center { content: counter(page) } }` and its
  unnumbered `@page :first`; a child theme that copied them keeps its own number, unnumbered first
  page included (D16). The screen keeps `body { background-color: var(--w-bg) }` (D42); when
  `colors.background` is set, print adds `@page { background-color: var(--w-bg) }` and
  `print-color-adjust: exact` (C60), so the colour fills the sheet, margins included, whatever the
  reader's "background graphics" setting.
- **C58, the PDF.** The slots are the page's `header` and `footer` (§9.4), in place of
  `page(background:)`: the furniture is tagged `/Artifact /Type /Pagination` (`/Subtype /Header`
  or `/Footer`), `layout`'s `numbering: "1"` keeps the PDF's `/PageLabels`, and
  `page(background:)` holds only a `[page.background]` image. Typst's `header-ascent` and
  `footer-descent` keep their defaults: `furniture-slot`'s box fills the marginal area they
  leave, so the offset still counts from the page edge, and a template's own header or footer
  keeps Typst's default place. The footer side is always set (layer 0 declares it); an
  undeclared header is left out, so a template's or `.typ` source's header set before
  `writer-doc` stays. Every baseline is that of the earlier placement.
- **C59, printed HTML.** A margin box's near edge is the offset less c for a header and plus c
  for a footer, c being how much lower Chrome sets a baseline in its line box than the PDF and
  Word do (`line_shift` in `src/html/design.rs`: round(ascent) + floor(half-leading) CSS px from
  `metrics.toml`'s `hhea` values, less the line box's ascent; 1.401 pt at 8.5 pt / 1.6, 2.166 pt
  at 11 pt / 1.6; without Chrome's rounding and with Calibri's metrics for a family the bundled
  metrics lack). The far margin follows the slot's tallest column, with 1 pt to spare
  (`BOX_SLACK`), and the `-left` and `-right` boxes share it, so line 1 of `right_lines` sits
  beside line 1 of `lines` (R13 row 5.32). A rule's padding on the lines' side is 0.3em − c − w/2,
  in place of 4pt.
- **C61, Word's page colour.** A `colors.background` other than white is a 1×1 sRGB PNG stretched
  over the page (`colour_run`, `solid_png` in `src/docx/furniture.rs`): an anchored picture,
  `behindDoc`, relative to the page, at `relativeHeight` 0 under a `[page.background]` image's 1,
  marked decorative (`adec:decorative`), in every header part the section uses. A section
  without a header slot gets a header part for it, and `pages = "first"` gives a first part with
  the colour and the image and a default part with the colour. White, layer 0's, needs no picture.
  Open point 3 is resolved: the colour is applied, as a picture, since Word does not print its
  own page colour by default.
- **C62, Word's rule.** The rule's `w:space` is clamp(round(0.3 × size − 1 − w/2), 0, 31) points
  in place of 1 (2 at an 11 pt header with a 0.5 pt rule), so that its centre sits 0.3em from the
  line's box, as in the PDF and HTML (R13 row 5.28).
- **D41 and C67, `writer check`.** `design-furniture-overflow` (warning) when a variant's image,
  gap, lines and rule reach past its margin from its offset (exception 37; layer 0 never does);
  `design-furniture-key` (warning) when a line names a document key the document does not set or
  leaves empty (§10).
- **C65, LaTeX.** The sample template keeps the article class's page number (exception 38);
  `\pagecolor` already follows `colors.background` (T120).
- **Out of scope.** D43: Word itself was read for T116 by a later stage (docs/dev/docx-validation.md,
  "T116 Word record"; "Word's reading" below); the readings below are the Word model's. The DOCX's plain `PAGE` footer
  (`reference::footer_xml`, the built-in `sectPr`'s 1440 and 720 twips, `builtin_footer` in
  `src/docx/mod.rs`) and `lib.typ`'s `0.75em` footer fallback now serve only a design without a
  footer slot, one built by hand, which no resolved design is (T121 allowlists their literals as
  fallbacks for a design built without layer 0; D70 removed the `0.75em`, open point 26 holds
  the rest).

Measured with `scripts/xfmt/run.py` (C64: `word.py` models Word's header and footer parts, their
distances and line boxes, and moves the body's bottom and the notes area up when a footer reaches
over the margin; T116's case-w, case-x, case-x2, case-x3, case-x4 and case-z), Word model / PDF /
printed HTML, Word within 0.03 pt of the PDF and print within −0.24..+0.28: the built-in number's
baseline at 800.44 / 800.46 / 800.25 pt under the 25 mm margins (case-a to case-x3, case-b's 10.5
pt at 1.4 803.30 / 803.31 / 803.25), 824.52 / 824.49 / 824.25 on R12's 10 mm probes (p1 to p10)
and 821.74 / 821.72 / 822.00 with a 1 cm bottom margin under the built-in design (case-z);
case-x's 12 mm header, on pages 2 and 3 only, at 43.83 / 43.85 / 43.50 and its 10 mm footer's two
lines at 793.94 / 793.94 / 794.25 and 807.54 / 807.54 / 807.75; case-x2's header rule's centre at
54.86 / 54.92 (printed: the raster's 53.9–54.7, a 0.5 pt border drawn as one 0.75 pt pixel row);
case-x3's line under a 40 mm image and a 3 mm gap at 80.68 / 80.70 / 81.00; case-x4's 9 pt header
and 7 pt footer lines, right columns included, within 0.03 pt of the PDF and print within 0.25,
its footer's rule, which reaches past the margin, at 770.58 / 770.76, and its header's rule at
66.51 / 66.93 (exception 18: 1.45 pt rounded to `w:space="1"`). No body line moved, and the
harness's checks outside tolerance went from 12 to 4 in the documents it had: printed HTML's page
numbers in p5, p6, p10, case-c, case-n2 and case-q (eight rows, 1.7 to 7.9 pt off) are gone;
case-x4's three header-rule rows are the only new ones. `colors.background` fills each page edge
to edge in the PDF and printed HTML (a raster of both at 72 dpi: every margin and the text area
the colour, no white pixel), and Word's header part holds the page-sized picture
(docs/dev/xfmt-harness.md, "Page background (T116)"); `tests/typst_furniture.rs`,
`tests/docx_furniture.rs`, `tests/html_furniture.rs` and `tests/furniture_keys.rs` check the
slots, the offsets, the document keys and the fill.

Word's reading (D43, 2026-11-29; docs/dev/docx-validation.md, "T116 Word record": 381 readings
of case-w, case-x, case-x2, case-x3, case-x4, case-z, p10 and four probes) agreed with Word's
model within −0.22..+0.18 pt in y and −0.30..+0.08 pt in x, Word against model and PDF: the
built-in number on pages 1 and 2 at 800.29 against 800.44 and 800.46 (acceptance 1), 821.69
under case-z's 1 cm margin and 824.50 on p10, 8.5 pt in 5C626D, unchanged by F9; case-x's
12 mm header on page 2 only at 43.70 against 43.83 and 43.85 (acceptance 2), its footer lines
at 793.90 and 807.50; case-x2's rule at 54.76 against 54.86 and 54.92, 1.00 pt higher at
`w:space` 1, as the model measures the space; case-x3's line under the picture at 80.50
against 80.68 and 80.70; on screen, the colour picture to all four edges of pages 1 and 2,
under a `[page.background]` logo and the text (Word's own PDF export timed out and was not
read); and t116-tall's body ending above its tall footer, as the model has it (exception 37).
p10's Figure 1 stays on page 1. Two DOCX differences followed, without Word: a slot with a
right column writes every line's paragraph `w:jc="left"` (§9.5; case-x4's HL2, which has no
right partner, was centred, 209.71 pt from the margin against the PDF's 0.00), and Word's rule
ends, 1.55 pt past each end of the text column, are exception 22 and in `word.py`. No baseline
moved, and the harness's tables did not change. Still to read: case-x4's HL2 at the margin,
examples/letter, case-x2 with a 31-twip indent on its rule's paragraph (exception 22), Word's
PDF export of the page colour, and case-z's and case-x's page 3.

**Div classes, keep rules and Word's faces (T117, 2026-12-02; R13 §2.8 rows 5.8, 5.9 and 5.13,
§2.9's div-class rows, rows 0.26, 2.32 and 4.14; D44–D53; the coordinator's C68–C81, all in
force).** The owner answered "continue" in place of choosing, so D44–D52 were taken 2026-12-02
as recommended; the owner said continue, and may still veto any of them. D53 was open until
T118's Word reading (below). `APPLIED`
gains `DIV_CLASSES`: layer 0's styles `center`, `left` and `right` (`align`), `small` (`size =
"0.85em"`, 9.5 pt) and `large` (`1.25em`, 14 pt), none with a space, box or keep key. So `:::
center` is centred and `::: small` is 9.5 pt in Word, the PDF and HTML, and the theme's
`div.left`, `div.center`, `div.right`, `.small` and `.large` rules go. Word, the PDF and HTML
apply them:
- **D49 and C81, one style per div.** A div takes the first of its `custom-style` and classes
  that names a style (§8.2), in HTML, the PDF and Word (LaTeX applies every class, exception
  42): `::: {.center .small}` is centred at the body's size. Looks combine by nesting (`::::
  center` around `::: small` is centred at 9.5 pt), which all three honour once Word inherits
  alignment and size (C69). `writer check` warns once per div that names more than one style
  (`design-style-multiple`, §10) when a target other than LaTeX is selected.
- **D50, divs only.** The five are styles of Markdown divs. The theme's span rules go with the
  div rules, so raw HTML with these classes, a `<div class="center">` or a `<span
  class="small">`, is plain, as in the PDF and Word; `span.overline` stays (T118 kept it, D56).
- **C68 and C73, the PDF.** `writer-styled` makes no block for a style without a space, box or
  keep key (`rules.block` empty): its text keys and alignment reach what the div holds, between
  paragraph breaks, and the blocks at its edges keep their own spaces, as HTML's margins
  collapse through the div and as Word, which has no container, keeps them. Code in an aligned
  div stays at the start (`show raw.where(block: true): set align(start)`), as HTML's `pre` and
  Word's `Source Code` do. `writer-doc` sets `text(overhang: false)`: Typst hung a final `.` or
  `,` 0.8 of its advance past the line's end, so a centred line ending in a stop sat 0.97 pt
  right of HTML's and a right-aligned one ended 1.94 pt past the margin. Compiled with and
  without the change, 40 sources moved no other line.
- **C69, Word inherits alignment and size.** Word has no container, so the body emitter keeps a
  stack of the `w:jc` and half-point size that the open design divs and quotes set (`looks`).
  A paragraph whose own style sets no alignment takes the innermost `w:jc` as direct formatting
  (code excepted; a table cell keeps its column's), and one whose own style sets no size takes
  the innermost size on its mark and its runs. Here a div's style replaces the body's text
  styles (`Normal`, `Body Text`): a paragraph in `::: small` keeps `small` as its style and a
  table, a callout or a quote inside takes 9.5 pt. A div class in a note keeps `Footnote Text`
  and takes the alignment and the size as direct formatting. Other text keys are not inherited
  (exception 43).
- **C74, a spaced div's edges.** A spaced design div whose first block is a heading, a rule or
  code gives that block the div's space before in place of its own, and likewise its last block
  the div's space after, as quotes have done since T112 (C9) and as HTML's margins and the PDF's
  block do. A keep-only div is still a block in the PDF and drops those spaces there
  (exception 41).
- **D44 and C70, the keeps.** `keep_with_next` keeps the block whole and with the next block:
  Typst's sticky block, unchanged; HTML writes `break-inside: avoid` beside `break-after: avoid`;
  Word writes `w:keepNext` and `w:keepLines` on every paragraph of the block. `keep_together`:
  Word writes `w:keepLines` on every paragraph and `w:keepNext` on every paragraph but the last
  (rows 5.8 and 5.9). Word's keeps are per paragraph, from a keep frame: each paragraph that
  starts inside a block with a keep key takes the flags, whatever its style and depth (code,
  captions, cells, nested divs and callouts), and the outermost frame releases its last
  paragraph when it closes, unless it keeps with the next. A last paragraph whose style keeps
  with the next (a heading) keeps it, so the block stays with the next one, as printed HTML's
  `break-after: avoid` on a last child reaches its div; the PDF's `kept-block` did not pass a
  last heading's stickiness on until T118 (C91). Table rows in a frame get `w:cantSplit`, and a
  head row `w:keepNext` when a row follows; `Callout`'s keep keys reach the whole callout. The
  definitions of div styles, `Block Text` (a quote is a div, C9) and `Callout` no longer carry
  `w:keepNext` or `w:keepLines`; the other vocabulary styles keep theirs: the headings,
  `Definition Term` and `TOC Heading` from layer 0's `keep_with_next`, `Title` and the captions
  from the asset (C140).
- **D45 and D47, what breaks.** In all three, code, callouts, list items, notebook cells, tables
  (between rows, the head repeated) and table and listing figures break across pages, each
  figure's caption above kept with its body; image and other figures, equations and
  `keep_together` blocks never break, and table rows may split (D47; inside a keep frame Word's
  rows get `w:cantSplit`). The default theme's print.css drops `h1, h2, h3 { break-after: avoid;
  }` and its blanket `figure, table, pre, .callout, .equation, .cell, li { break-inside: avoid;
  }` for `figure.kind-image, figure.kind-other, .equation { break-inside: avoid; }` and
  `.callout-title, .cell-prompt, figcaption:first-child, thead { break-after: avoid; }`;
  headings keep with the next through their styles' `keep_with_next` (§8.8). The PDF's table
  and listing figures become breakable (`show figure.where(kind: std.table): set
  block(breakable: true)`, and for `raw`), their caption a sticky block (`caption-label`), and
  Word's listing caption takes `w:keepNext` as `Table Caption` already did. This settles C26
  (T113) and list items (T112).
- **D46, sliced boxes.** A callout split across pages has no padding at the break, as in HTML:
  `callout.typ` moves the box's top and bottom inset into `v(weak: false)` inside it, as the
  code frame already did. Word cannot repeat padding.
- **C71, a kept block taller than a page.** `kept-block` (design.typ) holds a `keep_together`
  block's spaces and stickiness on an outer block, and inside it a `layout` that measures the
  block: unbreakable when it fits the region, breakable where it stands when it is taller, so
  that nothing runs past the page's bottom. A callout whose `Callout` style keeps together uses
  it too (exception 3).
- **C72, definition terms in the PDF.** A term is a sticky block that stays with its description
  (`set terms(indent: hanging, hanging-indent: 0pt)`, the term moved back by `pad(left:
  -hanging)`). case-f's table did not change.
- **C75, a div in an endnote.** HTML's note rules treat a div's blocks as the note's: the note
  gap apart and from the blocks around the div (`NOTE_DIV`, `NOTE_FLOW` in `src/html/design.rs`);
  a design div's own space holds where it is larger (exception 33).
- **D48, exception 23 stays.** A boxed block at the top of a later page and the bar beside a
  table keep exception 23; C38's separator and the top-border alternative wait for a Word
  reading (D53).
- **D51, `Header` and `Footer`.** They stay out of HTML's `ELEMENT_STYLES`
  (`design::ELEMENT_STYLES`, every format's, since D72, C133). Word's `Footer` definition drops
  its `w:jc="center"` (`assets/docx/styles.xml`; the furniture's lines write their own `w:jc`), so
  a body paragraph styled `Footer` is flush left as in HTML and the PDF; its 0/0 spacing is
  exception 40.
- **D52 and C76–C78, Word's faces.** The DOCX looks up the face of every style, run and line
  that sets a weight among the family's readable faces (§7.4, "Faces"), reading the PDF's font
  sources in the PDF's order, system fonts included under `[pdf] system_fonts`. It names the
  face Typst selects: by the design's family with `w:b` and `w:i` from its `fsSelection` when its
  legacy family (name ID 1) is the regular face's, else by its own name ID 1 with its own bits.
  Source Sans 3 at 600 is `w:rFonts` "Source Sans 3 SemiBold" with `<w:b w:val="0"/>`;
  Libertinus Serif at 700 and New Computer Modern are unchanged. The lookup reaches the styles,
  direct runs, the furniture's lines (From T116), the head and header cells and the title
  block's name. Strong inside such a face is looked up 300 heavier, up to 900 (C78), as Typst's
  `strong` adds 300, and Emph at the same weight in italic, named as above where `w:i` on the
  face around cannot reach it (Libertinus Serif at 600: "Libertinus Serif Semibold Italic"). A
  family with no readable file keeps the earlier rule (D52): the design's family name and `w:b`
  from 600 up; so does a variable face (one with a `wght` axis), whose instances Word reaches
  only by the bold bit.
- **C79, HTML's web fonts.** writer serves Libertinus Serif Semibold and Semibold Italic (weight
  600) beside the four faces of R13 D7 when weight 600 applies to text set in Libertinus Serif,
  since a browser sets 600 in a semibold face where the family has one, as Typst does: a style
  at 600 whose `font`, or whose role's font, is that family, a style with no `font` counting for
  the body's and the heading's family; the title block's name, the caption label or the table
  head at 600 in their style's family, else the body's; a header or footer line at 600 in its
  slot's family. The family is compared without regard to case.
- **C80, the harness.** `scripts/xfmt/word.py` models Word's keeps (`w:keepNext`, `w:keepLines`,
  `w:cantSplit`, the repeated `w:tblHeader` rows) and reports `W page N` beside `Pr page N`;
  `run.py` gains x rows for aligned lines (a centred line's middle, a right-aligned line's end,
  code's start); `metrics.py` finds a family by name ID 16 or 1 (docs/dev/xfmt-harness.md).

Measured with `scripts/xfmt/run.py` (T117's case-y, case-y2 and the 18 keep probes of
`tests/xfmt/keep/`), Word model / PDF / screen / screen after c / printed HTML: case-y's 24 gaps
and 8 x rows are all within tolerance. `small`'s paragraphs are 27.86 / 27.85 / 27.84 / 27.84 /
27.75 apart and `large`'s 35.06 / 35.05 / 35.05 / 35.05 / 34.50; a centred div's heading sits
54.08 / 54.07 / 52.59 / 54.06 / 52.50 below the paragraph before and its closing rule leaves
62.36 / 62.35 / 62.34 / 62.34 / 62.25 to the next. In x, PDF / screen / print, a centred line's
middle is 226.77 / 226.87 / 226.50 pt from the margin, a right-aligned line ends at 453.54 /
453.75 / 453.38 (the text width is 453.54), and code in a centred div starts at 9.50 / 9.49 /
9.12. case-y2 nests the classes (`:::: small` around `::: center`: 28.92 / 28.91 / 28.75 / 28.91
/ 29.25 and centred), sizes a heading, code, a list and a quote in `::: small`, and a table, a
callout, a definition list and a list in `:::: small`, whose four colons the callout's `:::`
cannot close (markdown-dialect.md §5.1; every gap within 0.02 pt of the PDF in Word's model, a
term's description 17.96 / 17.95 / 17.94 / 17.94 / 18.00 below it), gives a spaced div a
heading, a rule or code at its edges (C74) and a table at its start with two paragraphs after
it (30.26 / 30.25 / 30.25 / 30.25 / 30.00 apart), and puts `center` and `small` in a note.
`::: {.center .small}` is centred at the body's size. Its three checks outside tolerance are
the bordered div around a table (exception 44). The keep probes place, Word model / PDF / print:
a kept-together div (k1), one kept with the next (k2, k2b), a callout (k4), a list item (k6) and
a term (k15) at page 2's top at 80.68 / 80.70 / 82.50; a table's repeated head row (k5, k12) at
87.68 / 87.70 / 89.25 with the body rows after it; a listing figure's caption (k12e) at 79.79 /
79.81 / 81.75 with its code; a div kept together around a list, code and a table (k16) whole on
page 2. Code (k3, k3d), callouts (k4) and table and listing figures (k12b, k12d) break with no
line lost. Three probes keep a residual: k5b's head row at page 2's top 0.62 pt off in print
(case-s's), k8's callout at page 3's top (exception 23: Word 80.68, PDF 90.05, print 91.50), and
k9's kept block taller than a page, which the PDF breaks where it stands and Word's model and
print first move to page 2 (exception 3). k5c's row of many lines splits 2 + 4 lines in the PDF
and print and 3 + 3 in Word's model, whose second part the harness cannot match. All 60 tables
read as recorded: 1461 rows compared, 15 outside tolerance, each with its cause in its table
(docs/dev/xfmt-harness.md, "Recording"); no earlier table moved, case-f's included.
`tests/docx_div_classes.rs`, `tests/docx_faces.rs`, `tests/docx_div_spacing.rs`,
`tests/html_design.rs`, `tests/typst_divs.rs`, `tests/design_styles.rs` and
`tests/check_targets.rs` check the styles, the keeps, the faces and the warning.

The built-in letter (`examples/letter`, `tests/fixtures/design/letter`) renders as before but
for these: Word's `Footer` style loses its `w:jc`; `Closing` loses `w:keepNext` and `Inside
Address`, `Recipient` and `Signature` lose `w:keepLines` from their definitions, which their
paragraphs now carry (D44); HTML gains `break-inside: avoid` on the headings and `Closing`. Its
`Source Sans 3` weights (C77): as shipped, with `system_fonts = false` and no font files, writer
reads no Source Sans 3 file, so the header's 600 lines stay `w:rFonts` "Source Sans 3" with `w:b`
(D52) and the XML is unchanged. With `system_fonts = true` on a machine with the static Source
Sans 3 faces installed, the header lines become "Source Sans 3 SemiBold" with `<w:b
w:val="0"/>`, and `Abstract Title` and `Definition Term` gain `w:rFonts` "Source Sans 3" beside
their `w:b`.

D53, a reading in Word, was open at T117's merge: the owner had not allowed Word to be scripted
or read for T117, so every Word value above is `word.py`'s model. T118's Word reading (D63,
2026-12-03; docs/dev/docx-validation.md, "T118 Word record") answered it: Word names "Source Sans
3 SemiBold" for a weight-600 style's runs and "Source Sans 3 Black" for Strong inside it, whose
stems read 1.32 and 1.94 pt against the PDF's and HTML's 1.30 and 1.90; k1, k2, k4, k5b, k12e and
k16 place every line on the page `word.py` and the PDF do; a centred list's number stands 190.3
pt right of the PDF's (exception 39). C38's separator was not read (exception 23).

**Language, hyphenation, widows and inline details (T118, 2026-12-03; R13 §2.9 rows 811–820,
§4.3; D54–D63; the coordinator's C82–C92, all in force).** The owner chose D54, D57 with D58,
D60 and D63; D55, D56, D59, D61 and D62 were taken as recommended, and the owner may veto them.
`APPLIED` gains `TYPOGRAPHY`, the last group, so it equals `Domains::ALL`: layer 0's
`[design.text]` `hyphenate = false`, `widows = 2`, `orphans = 2`, `kerning = true`, `ligatures =
true`, `script_size = "0.65em"`, `superscript_raise = "0.25em"` and `subscript_lower = "0.15em"`
(§2.2), each written explicitly in Word, the PDF and HTML.
- **D54, superscripts and subscripts.** D36's route, as for the note marks: a script is
  `script_size` of the text it sits in, raised by `superscript_raise` or lowered by
  `subscript_lower` of that text, each rounded half up to 0.5 pt (`Raise::at`): 7.0 pt, +3.0 /
  −1.5 in the body; 13.5, +5.0 / −3.0 in a 20.5 pt Heading 1; 10.5, +4.0 / −2.5 in Heading 2;
  6.5, +2.5 / −1.5 in a note. The PDF: `show super` and `show sub` with `typographic: false`, an
  explicit size and baseline (`inline-layout`, lib.typ; `raise-at`, design.typ), leaving a script
  that sets its own alone. HTML: `sup` and `sub` at a length `vertical-align` and `line-height:
  0`, the size of the text around carried by a registered `--_script-base` and rounded with
  `round()` to `1rem / (2 × text.size)` (C87; `.footnote-ref` still wins). Word: `w:sz` and
  `w:position` in half points on the run (body 14 / +6 / −3, Heading 1 27 / +10 / −6, Heading 2
  21 / +8 / −5, Heading 3 17 / +7 / −4, a note 13 / +5 / −3), never `w:vertAlign`. The note
  marks keep `Footnote Reference` (D36).
- **D55, highlight.** `colors.highlight` (#FFF0B3) in all three: the PDF's `set highlight(fill:)`,
  HTML's `span.highlight` (`--w-code-highlight`, unchanged), and Word's run shading `<w:shd
  w:val="clear" w:color="auto" w:fill="FFF0B3"/>`.
- **D56, overline.** The PDF draws an overline at the font's ascender, where CSS draws
  `span.overline` (`show overline`, leaving one with an explicit offset alone). Word has none
  (exception 8).
- **D57 and D58, the authors.** Each author's affiliation, email and id stand on lines of their
  own under the name, in the contact look (`[design.title_block] affiliation_size` and
  `affiliation_color`, 10 pt #5C626D at layer 0); the email stays a mailto link with the line's
  look (D20), the id is plain text. HTML stacks the authors as the PDF and Word do (theme.css's
  flex row of `.authors` is gone). The PDF's title block guards each field's type (C89), which
  fixes `affiliation: auto`, and reads `authors: none` or `auto` as no authors, as HTML does,
  where the PDF alone had failed (a review fix). LaTeX adds the email and id as `\\\small`
  lines in `\author` (C88).
- **D59, widows and orphans.** 1 or 2 lines, anything else an error ("expected 1 or 2 lines: the
  PDF and Word keep at most two"). The PDF sets Typst's `costs` (`widow` and `orphan` 100 % for
  2, 0 % for 1; `typography`, lib.typ), HTML `orphans` and `widows` on `html`, Word
  `w:widowControl` in `pPrDefault` (exception 46). print.css's `p { orphans: 3; widows: 3; }` is
  gone.
- **D60, hyphenation.** Its own key, independent of `justify`, off at layer 0 in all three, so a
  justified PDF no longer hyphenates unless the key is on. When on, headings, captions, notes
  and cells hyphenate; code and links do not (refined by D65 in the follow-up below, which
  replaced T118's `show link: set text(hyphenate: true)`; a reference and a contents entry
  count as links). Code: Typst's `show raw: set text(hyphenate: false)`, HTML's constant
  `pre,code` rule, Word's `w:suppressAutoHyphens` on `Source Code` and `w:noProof` on
  `Verbatim Char`.
  Word reads `w:autoHyphenation` in `settings.xml`, where a reference document's own value wins
  and `writer check` reports it (C85), and hyphenates only under a region-qualified `w:lang`, so
  writer writes `de-DE` for `de` and `en-US` for `en` (a table of 35 languages).
- **D64–D67 (signed 2026-12-03; the follow-up to T118 and T119 below).** Headings and the contents
  are never justified, in any format (D64, which settles open point 17); link text never
  hyphenates, cross-references and contents entries included (D65, refining D60); a
  `:::pagebreak` with no rendered block after it makes no page and warns (D66); one inside a
  container the PDF cannot break is an error (D67).
- **Kerning and ligatures.** One switch each: Typst's `kerning` and `ligatures`, HTML's
  `font-kerning` and `font-variant-ligatures` (C84: one `html{}` rule with the hyphenation, the
  widows and the orphans, which the margin boxes inherit), Word's `w:kern w:val="2"` and
  `w14:ligatures` `standardContextual` in `rPrDefault`. HTML's `.smallcaps` sets
  `font-variant-caps`, since the `font-variant` shorthand reset the ligatures.
- **D61 and C82, direction.** It follows `lang` alone, with Typst's list of right-to-left
  languages (ar, dv, fa, he, ks, pa, ps, sd, ug, ur, yi; `LangTag::is_rtl`, design.typ's
  `rtl-languages`); there is no `dir` key. HTML writes `dir="rtl"` on `<html>` only for those
  (the template's `dir`); the PDF leaves `text(dir:)` at `auto` (C86), so code stays left to
  right; Word writes `w:lang`'s `w:bidi`, `w:bidi` in `pPrDefault` (0 on `Source Code`),
  `w:bidiVisual` on tables and `w:rtl` on each right-to-left piece of a run, the neutrals
  resolved over the paragraph (`src/docx/bidi.rs`, after the reading). C83: code and KaTeX are
  isolated left to right in HTML (`pre,code,.katex{direction:ltr;unicode-bidi:isolate}`), and
  the furniture's grid is laid out left to right with each line in the page's direction.
- **D62, sides.** A style's indents, borders and bars, its padding, the bibliography's label
  column and the definitions' indent mirror with the text (left = start, right = end); page
  geometry and the furniture stay physical (D38's `align`, `lines` and `right_lines`). HTML's
  design CSS uses logical properties, which render identically left to right; the PDF's list
  marker is `align(end)`, and `style-box` and `style-rules` swap sides in a right-to-left
  document, as the definitions and footnote entries do; Word puts the quote's and callout's bar
  at `w:pBdr`'s right and swaps the furniture's alignment and its tab's columns (after the
  reading). Code is not mirrored. A Markdown table column's alignment (`:---`, `---:`) is a
  physical side in all three, as before T118: the PDF's `left` and `right`, HTML's
  `.align-left` and `.align-right`; Word swaps the cell's `w:jc` under `w:bidi`, as it does the
  furniture's (review fix; Word not read yet). The Typst dialect keeps Typst's sides: a
  source's `#align(left)` and `#align(right)` are absolute, so in a right-to-left document they
  become the end and start classes, and a table's `start` and `end` its physical right and left.
- **C91 and C92, T117's residuals.** The PDF's `kept-block` keeps a block with the next when its
  last heading keeps with the next (`last-heading-sticks`), as Word and printed HTML do; emphasis
  inside italic text stays italic in the PDF (`show emph`), as in HTML and Word, which retires
  exception 45. The Typst emitter writes emphasis nested in emphasis (and strong in strong) as
  `#emph[..]` (`#strong[..]`), since Typst closes a bare `_` at the next one.
- **C90, the harness.** `metrics.py` reads kerning pairs (GPOS and legacy `kern`) and standard
  ligatures (GSUB `liga`); `word.py` reads `w:kern`, `w14:ligatures` and `w:smallCaps` and grows
  a line that holds a lowered run (exception 36); the cases `t118/l1` (long compounds), `l2`
  (scripts), `l3` (widows and orphans of 2) and `l3b` (of 1) (docs/dev/xfmt-harness.md).

Measured. Probe p2's `ar`, PDF / printed HTML: headings, paragraphs and items start at the right
margin (0.00 / −0.36 pt from it, the glyph's overhang), the bullet 18.14 / 17.77 and the number
14.47 / 14.09 pt from it, the code block at the left margin (its text 9.50 / 9.65 pt in, the
padding), the footer's lines at the left and its right lines at the right, `f(x);` and the
equations in order. p2's `de`: no hyphenated line end at layer 0 or under `justify` in any
format; with `text.hyphenate`, 6 in the PDF and 3 in printed HTML, none in code. The scripts of
l2: every size and shift within 0.01 pt of the values above in the PDF and print, and every pitch
the plain one (30.25 pt in the PDF, 30.00 in print, where print gave 33.08 before). l3 and l3b:
page 2 starts with PA3 and page 4 with PB5 in every format (print.css's three lines moved both),
and widows and orphans of 1 leave PC1 alone at page 1's foot and send PD6 alone to page 4. The
authors stand one under another in HTML, as in the PDF. All 64 tables read as recorded: 1845
lines, 1638 rows compared, 24 outside tolerance (l2's nine Word rows of exception 36 and the 15
recorded before T118), no earlier table moved. The built-in letter keeps every line in the PDF
(331/331 and 104/104 text spans identical) and in HTML (33/33/24 and 13/13/8 rows identical); its
Word styles gain the typography defaults. `tests/typst_typography.rs`,
`tests/docx_typography.rs`, `tests/html_design.rs`, `tests/design_defaults.rs` and the snapshots
check the rest.

T118's Word reading (D63, 2026-12-03; docs/dev/docx-validation.md, "T118 Word record"): under
`w:bidi` with `w:jc` left, Word puts paragraphs, headings, lists and their markers, the
definitions, the `w:bidiVisual` table, the contents' tabs, the footnote separator and OMML on
the PDF's sides, and code (`w:bidi` 0) at the left. It needed run-level `w:rtl` for the Arabic
word order (rPrDefault's `w:rtl` broke inline code and the footer), `w:pBdr`'s right for the
bars and the furniture swapped; writer does all three since. Kerning: TA1's and FA1's marks −0.17
and −0.23 pt against the PDF (+0.43 and +0.57 without `w:kern`). Ligatures: within 0.1 pt of the
PDF (0.5 to 1.0 pt wider without). Hyphenation: Word hyphenated German only under `de-DE`, then
matched the PDF's line ends, and hyphenated inline code until `w:noProof`. `w:widowControl` 0
turns widow control off. Every raise equals `w:position` and the PDF's within 0.1 pt; a line
with a lowered run grows (exception 36). The highlight's shading is 12.6 pt high, as in the PDF.
Word's small caps are synthetic (ink 5.9 pt against the font's 5.1). The author lines read within
0.2 pt. Not settled: the period before a note mark in right-to-left text (exception 14), a `w:cs`
font for Arabic (exception 48), the headings' `w:jc` under `justify` (settled by D64 in the
follow-up below: the PDF justified a wrapped heading too), code inside a right-to-left quote
(Word's bar stays on the quote's left), ar's table column (−2.4 pt), C38's separator and l1 in
Word.

**HTML print: forced breaks (T119, 2026-12-03; R13 row 5.4, M5, §3.2, D18; the coordinator's
C93–C96, open to the owner's veto).** No domain joins `APPLIED`, which T118 completed. Chrome
drops a block's top margin at a natural page break but keeps it after a forced one
(`break-after: page`), where the PDF and Word drop it at both (§0.3 "Page tops"); Chrome 158 has
no `margin-trim` or `margin-break`, so print.css does it.
- **C93, no shift (D18; as T119's review recommended).** c stays per style as exception 11,
  and writer generates no paint shift: neither c per style nor a page-origin shift that would
  undo Chrome's whole-pixel `@page` margin (exception 50). `src/html/design.rs` is unchanged and
  `line_shift` stays the only c, the furniture's (C59). A page-origin shift would have brought
  the boxed page tops below into tolerance, but it leaves body text 0.37 pt high at a page top,
  adds 0.75 pt to the first gap of every page that starts with body text (a forced-break probe's
  printed mean went from −0.06 to +0.16 pt over 30 gaps, outside), depends on how Chrome rounds
  the margin, and would have moved 63 recorded tables.
- **C94, the rule.** One rule in print.css's second print block sets `margin-top: 0` on the block
  after a `.page-break` or after a div whose last child is the break
  (`:has(> .page-break:last-child)`), unless that holder is `.no-print` (hidden in print, it
  forces no break), on that block's first child and on the first child's first child when it is
  a block element (`div`, `section`, `nav`, `aside`, `figure`, `figcaption`, `table`, `ul`, `ol`,
  `li`, `dl`, `dt`, `blockquote`, `pre`, `hr`, `p`, `h1`–`h6`), and on the first block of each
  column of a `.columns` grid. A table's or a listing's caption and a definition list's term are
  in the list: a design that gives `Table Caption`, `Caption` or `Definition Term` a space before
  would otherwise keep it after a forced break in print only (T119's review; 30 pt printed
  29.63 pt low against the PDF). The element list leaves out a display equation's inner
  `.math.display`, whose −0.5em margin pairs with its padding. Its specificity is (0,3,0)
  (`.page-break:last-child` inside `:is()` and `:has()`, and `:not(.no-print)`), above every
  design rule that spaces a block from above, all below (0,2,0) (`figure.figure` and
  `.kind-table>figcaption` (0,1,1), a heading, a callout, a caption, a term, a design div's
  `[data-style]` (0,1,0)), which come later in the cascade; the rules that space a block from its
  previous sibling (`+`: outputs, items, a note's blocks) never follow a break. The rule reads no
  design value, is print only, and changes nothing but a page after a forced break as long as
  `.page-break` forces one: a theme that keeps it from breaking in print must override the rule
  too (html-output.md's T119 block; the theme README).
- **C95, the printed prompt.** `.cell-prompt` prints with `text-align: start` (`left` before), so
  in a right-to-left page it stands at the line's start, as body text does: case-o2's cell under
  `lang = "ar"` prints `In [1]` and `Out [1]` at the right margin (−0.36 pt from it, as body
  text), where they stood 417.57 pt from it (a T118 residual; no recorded table changes).
- **C96, tests and the harness.** print.css's rules are tested in `tests/default_theme.rs` (the
  rule's selectors, that it is print's only top-margin rule, the prompt's `start`), which T119
  adds to its files; `tests/html_design.rs` renders breaks before a heading, at a div's end,
  before an equation, before a `.columns` grid, before nested plain divs, before a captioned
  table, a listing and a definition list, and at the end of a `.no-print` div, matches the rule
  on the result with `scraper` (`h1`, the next `h2`, the `.equation` but not its math, the grid,
  its first column and both columns' headings, the nested divs and their `h3`, both figures and
  their `figcaption`, the `dl` and its `dt`, but not the heading after the `.no-print` div), and
  checks that every design rule with a top margin stays below (0,2,0), a caption's and a term's
  space before included; `tests/html_tables.rs` lets the rule's two element lists name `table`,
  and the letter's snapshot (`html_design__letter_theme`) takes the new print block. The harness
  adds `t119/b1` (a break before each of 17 kinds of first block), `t119/b2` (breaks inside and
  at the end of plain divs, a list item that starts with a heading, a rule) and `t119/b3` (b1's
  captioned table, listing and definition under a design that gives their caption and term 30 pt
  before; docs/dev/xfmt-harness.md).

Measured (Chrome 158.0.8127.107, 25 mm margins; the first printed baseline after a forced break
against the PDF's, Pr = print − c − PDF): a paragraph, the lists, a quote, a definition list, a
`spaced` div (30 pt before), a code block and a cell −0.37 to −0.11 pt (82.50 against 80.70;
the spaced div printed at 112.50 before T119); H1 89.25 against 89.19 (130.50 before), H2
85.50 against 85.17 (117.75), H3 82.50 against 82.49 (108.75), a table caption and a listing
81.75 against 79.81 (101.25), an image caption 162.75 against 160.75 (182.25), all within 0.5 pt
after c. With 30 pt before a table's and a listing's caption and a definition list's term (b3)
they print at the same tops, 81.75 and 82.50 (111.75 and 112.50 before `figcaption` and `dt`
joined the list). Outside, under exception 50: a table without a caption 89.25 against 87.70 (Pr
−0.62), a callout 91.50 against 90.05 (−0.72; its Word row is exception 23), the paragraph after
a rule 105.00 against 103.45 (−0.62), and a display equation, which has no c, 78.00 against
78.74 (−0.73 by hand; 94.50 before). A heading in nested plain divs, after a div that ends with
the break and at the start of a list item prints as a bare heading does, and both headings of a
`.columns` grid at 85.50 (a probe; the PDF stacks the columns). A heading after a `.no-print`
div that ends with a break keeps its space in print, mid-page (a probe: 65.25 pt from the
paragraph before, as the same heading elsewhere). p5 and p6, whose page 2 starts after a forced
break, now meet the PDF (39.00 against 39.02; 42.75 against 42.15, within 0.5 pt after c). All 67
tables read as recorded: 2014 lines, 1796 rows compared, 27 outside tolerance (b1's two and b2's
three under exception 50, b3 none, and the 22 recorded before T119); p5 and p6 were re-recorded,
no other earlier table moved. Before hand-off: c per style follows §3.2's formula for every
built-in style, checked at two device pixels per CSS pixel, emulated in headless Chrome
(exception 11). Not settled (all but the screen prompts settled by the follow-up below: D67, D66
and C97): a break inside a list item, a quote, a callout or a styled div,
where the PDF build stops with Typst's "pagebreaks are not allowed inside of containers", so
there is no PDF page top to match; a forced break that ends the document, which gives the PDF and
Word an empty last page and printed HTML none (exception 50); `notebook.css`'s screen prompts,
which keep `right` and `text-align: right` / `left` in a right-to-left page; and, found with b3's
design in the middle of a page (a probe, not recorded), the PDF's space above a table's caption
and above a definition list's term, where §8.7's rows read no `space_before` of `Table Caption`,
`Caption` or `Definition Term`: with 30 pt before them Word and HTML open the gap after a
paragraph by 10.75 pt (before a table's caption) and 17.35 pt (before a term), the PDF by none.

**Follow-up to T118 and T119 (2026-12-03; D64–D67 signed by the owner and C97 by the
coordinator that day; C98–C110 the coordinator's, open to the owner's veto).** C108–C110 answer
the review's three questions for the owner as it recommended (its D68–D70; no D number was
taken, so the next owner decision is still D68). No domain joins `APPLIED`, and no layer-0 key
changes. Two premises were wrong. The PDF did not leave headings ragged (open point 17, T118's
note): Typst lays a heading out as wide as its widest line, so under `set par(justify:
true)` a wrapped heading was justified to it and only a one-line heading looked ragged; HTML
justified a wrapped heading and Word every heading (`w:jc` `both` in `pPrDefault`). So D64 changes
all three formats. And Typst did not keep links whole (T118's comment): in Typst 0.15.1 `link`'s
documented no-hyphenation default never applies, and a reference, a note mark (both
`DirectLinkElem`) and a contents entry (`outline.entry`) are no `link` at all, so dropping T118's
`show link: set text(hyphenate: true)` alone would have changed nothing.
- **D64, headings never justify.** Headings and the contents keep their style's alignment, the
  start by default, under `text.justify` in every format, and follow a container aligned left,
  centre or right. PDF: `show heading: set par(justify: false)` and `show outline.entry: set
  par(justify: false)` after `set par(justify:)`. HTML: §5.3 item 1's zero-specificity rule with
  `--_heading-align`, which a container aligned left, centre or right sets (a design div,
  `blockquote`, `.callout`, `dd`, `section.abstract`, `.footnotes`) and one aligned `justify`
  does not. Word: C103 and C104. `Abstract Title` is no heading; the title block is centred at
  layer 0.
- **D65, links stay whole** (refines D60). Link text never hyphenates: external links, autolinks,
  the author email, cross-references, citations and contents entries. PDF: `show link`, `show
  ref` and `show outline.entry: set text(hyphenate: false)`. HTML: C100. Word: C101 and C102.
- **D66, a trailing break.** A `:::pagebreak` with no rendered block after it makes no page in
  any format: writer removes it and warns, in `writer check` and every build, so `{pages}` agrees
  (exception 50's clause retired; an empty contents shows nowhere since D68). Rendered means a block
  that shows in some format's output. An empty div after the break keeps it only when its style
  draws with nothing inside: a border on the top, the bottom or all sides, or a fill with top or
  bottom padding. A fill alone or a left or right border is 0 pt high and draws nothing in the
  PDF or HTML (design.typ's `style-box`), so the break is dropped. Word writes nothing for an
  empty div, so its last page stays blank where the PDF and HTML draw only that rule or box;
  `{pages}` still agrees. An unresolved bibliography, a notebook cell that shows neither input
  nor outputs, and raw blocks (C108) do not show. A break that ends the last div, or the last
  shown output of the last notebook cell (in the candidate each format picks,
  `CellOutput::picked`), is trailing; with two trailing breaks each warns; a leading or a doubled
  break mid-document stays.
- **D67, a break inside a container.** A break inside a list item, a quote, a callout, a figure,
  a definition list, a footnote, the abstract or a div whose style the PDF makes a block
  (`writer-styled` with a block key: `space_before`, `space_after`, `keep_with_next`,
  `keep_together`, `border`, `fill`, `padding` or a side indent other than 0), where Typst
  refuses "pagebreaks are not allowed inside of containers", is an error in every format and in
  `writer check`, and is removed. A plain div the PDF does not wrap (`box`, `center`, `.columns`,
  `.no-print`) keeps its break (T119's b2). A `.typ` source's `block[..]` is a container too: its
  div carries the pair `typst-block` (typst-dialect.md §2), since a classless div from `align[..]`,
  inside which Typst breaks the page, looks the same.
- **C97, a caption's and a term's space before in the PDF.** `caption-top-space` (design.typ)
  sets the larger of `Figure`'s `space_before` and `Table Caption`'s (over `Caption`'s) or, for a
  listing, `Caption`'s above a figure whose caption stands above its body; `above-terms` wraps a
  definition list in a block whose `above` is the larger of the flow's and `Definition Term`'s
  `space_before`; `above()` carries both out of a list item (§8.7). With 30 pt before these
  styles in the middle of a page (b4), a paragraph to a table's or a listing's caption went from
  35.96 to 46.71 pt (Word and HTML 46.71) and to the first term from 30.25 to 47.60 (Word 47.61,
  HTML 47.60). At 6 pt and at layer 0 nothing moves.
- **C98, one pass.** `check::breaks::page_breaks(&mut Document, &Design)` (src/check/breaks.rs)
  runs last in `pipeline::prepare` (since D68 just before C111's contents pass) and removes every
  offending break from the IR, so `check`,
  every build target, `serve`, `eject` and `dump` agree. The error is not fatal, as
  `label-invalid`: the files are written and the exit code is 1.
- **C99, Word.** A break whose remaining siblings are only divs written beside the title (§8.6)
  writes nothing (`sibling_blocks`, src/docx/body.rs).
- **C100, HTML's links.** A constant rule after `pre,code`'s: `a{-webkit-hyphens:manual;
  hyphens:manual}`.
- **C101, Word's Hyperlink.** `<w:noProof/>` in the `Hyperlink` style's `rPr` (styles.xml), kept
  beside the design's colour and underline.
- **C102, Word's other links.** A direct `<w:noProof/>` on a link's run in a character style other
  than `Hyperlink` or `Verbatim Char` (the author email, a cited entry), and
  `<w:suppressAutoHyphens/>` on `toc 1`–`6`, whose entries are whole paragraphs.
- **C103, the contents follow D64.** The PDF's `show outline.entry`, HTML's `nav.toc` in the root
  rule, Word's `toc 1`–`6` `w:jc` `left` under `text.justify`.
- **C104, Word's headings and containers.** `w:jc` `left` on `Heading 1`–`6` whose design style
  sets no `align` and on `toc 1`–`6`, only under `text.justify` (`paint_heading`,
  src/docx/design.rs; `Heading N Unlisted` and `TOC Heading` through `basedOn`). In C69's
  `inherit_look` a heading counts its own `w:jc` only when its design style sets `align`, and
  takes the innermost container's that is not `both`, so a heading in a `center` div stays
  centred and one in a div aligned `justify` keeps the alignment around it.
- **C105, the image caption's mirror.** `caption-bottom-space`: below an image figure or a
  sub-figure group whose caption stands under it, the larger of `Figure`'s and `Image Caption`'s
  (over `Caption`'s) `space_after`, carried out of a list item too. With 30 pt (b5) the gap to the
  next paragraph went from 36.14 to 46.89 pt (HTML 46.88, Word 46.90).
- **C106, a caption or a term that opens a container in HTML.** Where a quote's or a design div's
  (with `space_before`) first child loses its top margin, so do a caption above its first
  figure's body and the first term of its opening definition list
  (`>:first-child>:is(figcaption,dt):first-child{margin-top:0}`), whose margins otherwise
  collapsed out past the container's top, where the PDF drops them. A callout always opens with
  its title, so it needs no such rule (the critic's plan named one; it would never match). Word
  keeps the space (exception 52); carrying it out of the quote in the PDF instead would need the
  emitter to look at the first child.
- **C107, the walker's fence check.** Any directive's closing `:::` inside a quote, a list item
  or a footnote is matched after stripping its opening line's container prefix (the quote
  markers, the item's or the footnote's indent; markdown-dialect.md §5.1). This covers a leaf such
  as `:::pagebreak`, a callout, a figure, a div and `:::raw`. A closed directive there no longer
  warns `unclosed-directive`, and a quoted `:::raw` no longer takes its closing fence into its
  text; an unclosed one still warns. `:::include` keeps its own check: inside a container it is
  the error `include-not-top-level`, and its closing fence there still warns
  `unclosed-directive`.
- **C108 (the review's D68, as recommended), raw content counts as nothing.** A break followed
  only by raw blocks is trailing: it is dropped everywhere, with the message "`:::pagebreak` has
  only raw content after it, which one format shows, and makes no page; remove it, or put that
  format's own page break inside the raw block". An author who wants the raw content on its own
  page writes that format's own break inside it.
- **C109 (the review's D69, as recommended), a `.typ` source.** A trailing strong `#pagebreak()`,
  or one with `to:`, is dropped from the IR for HTML, Word and LaTeX and warns "`#pagebreak()`
  ends the document; HTML, Word and LaTeX drop it, and the PDF compiled from this source keeps an
  empty last page; remove it"; the native `.typ` filter (src/pipeline/mod.rs) lets the warning
  through. The PDF, compiled from the source, keeps the page (exception 51). A weak one without
  `to:` makes no page in Typst either (typst-layout 0.15.1's page collection stages an empty page
  only after a strong break), so it is dropped with D66's text, "`#pagebreak()` ends the document
  and makes no page; remove it"; the frontend records it as the `PageBreak`'s `weak`. A
  `to:` parity can still add a page (`to: "odd"` after one page makes two). One inside a
  container is `page-break-in-container` in `check`, HTML and Word, and the native PDF reports
  Typst's own error, so the filter keeps writer's out of it.
- **C110 (the review's D70, as recommended), a heading style aligned `justify`.** It is honoured
  in all three: the PDF's §8.7 heading show-set comes later than D64's rule and wins, HTML's `hN`
  rule (0,0,1) beats the root rule (0,0,0), and Word writes the style's own `w:jc` `both`, over
  which C104 paints nothing. D64 governs `text.justify` and the alignment a heading inherits.

The codes: `page-break-in-container` (error) reads `{construct} cannot break the page inside
{container}; move it out of the {noun}`, where {construct} is `` `:::pagebreak` `` (Markdown and
notebooks) or `` `#pagebreak()` `` (a `.typ` source) and {container} one of `the list at line N`,
`the quote at line N`, `the callout at line N`, `the figure at line N`, `the definition list at
line N`, `the footnote [^LABEL] at line N` (N the first line of the note's text, normally its
`[^LABEL]:` line; a `.typ` note or one without a label reads `the footnote at line N`), `the block
at line N` (a `.typ` source's `block[..]`), `the abstract` (reported with the file and no line:
the abstract's positions are the front matter's) and `the div at line N, which style "NAME" makes
a block with KEY`, KEY the first of the keys in D67's order. The outermost container is named,
except that a break in a Markdown or notebook footnote names the footnote, whatever container
holds its reference (the note's text is not inside that container), unless the abstract holds
the note's definition, which names the abstract; a `.typ` note, written in place, takes its outer
container.
`page-break-trailing` (warning) reads `` `:::pagebreak` ends the document and makes no page;
remove it ``, or C108's or C109's text where it applies (before only an empty contents whose
title a `.typ` source's own PDF prints, strong or weak, "`#pagebreak()` ends the document; HTML,
Word and LaTeX drop it, and the PDF compiled from this source keeps a last page with only the
contents title; remove it", exception 54), one per break in document order. Both
are listed in markdown-dialect.md §10. `block_key` (src/check/breaks.rs) copies the condition
under which `writer-styled` makes a block; a test compiles a break inside a div for each key, and
for none, and checks that Typst's verdict equals `block_key`, so the two cannot drift apart
unseen.

Tests: the pass's unit tests (each container, each block key and the plain classes, the abstract,
a note at its definition, referenced from a list, a quote or a table and defined in the abstract,
an included part, the trailing cases of D66 and C108 with the empty divs that draw and those that
do not, a notebook, a break that ends a cell's output, a `.typ` source with a weak break, a
`block` and `align`), the walker's `fences_close_inside_containers`, `tests/cli_check.rs` (exit 1
and the line for a break in a list item, exit 0 and the warning for a trailing one),
`tests/pdf_pipeline.rs` (a break in a list item builds, a trailing one adds no page, nor does one
that ends the last cell's output), `tests/typst_source.rs` (C109, and a weak break's one page),
`tests/html_emit.rs` (no `typst-block` attribute) and `tests/typst_frontend.rs` (its subset
snapshot's `block` carries the pair), `tests/docx_frames.rs` (C99), `tests/check_corpus.rs` and
the `pagebreaks-invalid.md` fixture,
`tests/typst_typography.rs`, `tests/html_design.rs`, `tests/docx_typography.rs` and
`tests/docx_div_classes.rs` (D64, D65, C100–C104, C106, C110), and `tests/typst_tables.rs` and
`tests/typst_lists.rs` (C97, C105). `tests/docx_snapshots.rs` and `tests/default_theme.rs` gained a
block after their last break, which is otherwise trailing now. The harness adds `t118/j1`
(headings under `justify` in the body and in `center`, `right` and `justify` divs), `t119/b4` (b3's
captions and terms in the middle of a page) and `t119/b5` (C105 and C106;
docs/dev/xfmt-harness.md). j1: every heading line breaks where the PDF's does and the second lines
of the centred and right-aligned headings stand within 0.3 pt of the PDF's on screen and in print;
b4: all 20 gaps within tolerance; b5: the image rows 46.90 / 46.89 / 46.88 (Word / PDF / screen
after c), the quote's opening caption 29.36 in the PDF and 29.35 in HTML (Word `W+17.35`, exception
52), the `center` div's term 47.61 / 47.60. All 70 tables read as recorded: 2090 lines, 1863 rows
compared, 32 outside tolerance (the 27 before, j1's two and b5's three below); no earlier table
moved. Not settled: the first line of a wrapped bold heading in a `center` or `right` div stands
1.90 and 3.04 pt further right in the PDF than in HTML (`x:` rows; the same with justification off
and in plain bold Typst text, so older than this follow-up); a table that ends a quote is 3.85 pt
further from the next paragraph in HTML than in the PDF and Word (b5's `H+3.85`, and with it its
printed mean, +0.25 pt: HTML lets the table's space after out of the quote, as at layer 0); and
Word has not read the follow-up's `w:noProof`, `w:suppressAutoHyphens` or the headings' `w:jc`
(exception 47) or exception 52 (docs/dev/docx-validation.md). Open point 18 records the first
two, which D71 settled (C130 and C127; §0.4's D71 and D72 paragraph).

**D68, an empty contents (2026-12-04; signed by the owner; C111–C115 the coordinator's, open to the
owner's veto).** No domain joins `APPLIED`, and no layer-0 key changes.
- **D68, a contents with no entries.** With the contents on and nothing to list, in a document
  without headings, with none at or above the contents' depth, or with only `.notoc` (`.unlisted`)
  ones, no format writes a contents: the PDF no `outline` and so no title, Word no `TOC Heading`
  paragraph and no TOC field, LaTeX no `\tableofcontents` and no `\setcounter{tocdepth}`, and HTML
  nothing, as before (html-output.md §1.10). It holds for every way the contents is turned on:
  `[document] toc` in `writer.toml` or the `--config` file, front matter `toc`, a notebook's
  `metadata.writer.toc` or its first Markdown cell's front matter, `writer-doc(toc:)`, and an
  explicit `:::toc` or `#outline()`, at the top level, in a div, in a note or in an included part.
  The bibliography's entry counts (references.md §4.8), so a contents that lists only it stays.
  `writer check` and every build warn `toc-empty` once per contents left out. It retires exception
  53, and D66 treats an empty contents as nothing shown: a `:::pagebreak` before only it is
  trailing, and one after only it, at the start, opens the body (C114).
- **C111, one pass.** `check::contents::empty_contents(&mut Document)` (src/check/contents.rs) runs
  in `pipeline::prepare` after resolve, which completes `Resolved.toc`, and after C98's breaks pass,
  whose trailing walk reads a contents with no entries as nothing shown, so `check`, every build
  target, `serve` and `dump` agree. The breaks pass goes first so that it still sees the contents
  whose title a `.typ` source's own PDF prints, and says so (C109, exception 54). Doing it at the
  end of `resolve()` was rejected: it would split D66 and D68 between modules, and the tests that
  call `resolve` directly (`tests/html_snapshots.rs`, `tests/typst_roundtrip.rs`) would change.
- **C112, a `.typ` source's own PDF.** It keeps Typst's outline title (exception 54), as C109 keeps
  a trailing page; the package is unchanged. A guard in `lib.typ` was rejected: it would fix only
  `writer-doc(toc:)`, leave an explicit `#outline()` printing its title, and change
  `numbered-layout`'s path. The frontend records on each contents whether that PDF prints its
  title (`Block::Toc`'s `native_title`, ir.md §1): an `#outline()` whose `title` is not `none`,
  the one `writer-doc` places for `toc`, and a `:::toc` in a Markdown part or notebook the source
  includes. A `toc` from `writer.toml` or front matter in a source without `writer-doc` places no
  outline in that PDF, and an empty `#outline(title: none)` prints nothing, so both are left out
  everywhere and warn as in any other source. A PDF-only build of a `.typ` source compiles the
  source and keeps writer's warnings out of it, except `toc-empty` and `page-break-trailing`, and
  these two only when the frontend read the whole source: no `E-TYP-` or `W-TYP-` finding besides
  `W-TYP-DUPLICATE-BLOCK` and `W-TYP-PACKAGE-VERSION` (`whole_subset`, src/pipeline/mod.rs).
  Otherwise headings the subset cannot read, such as those a function makes, or an
  `outline(target:)` that lists figures, would warn of a contents that PDF fills. `writer check`
  and the builds from the IR still warn there, since the IR lacks those headings too.
- **C113, Word.** `toc()` (src/docx/toc.rs) writes nothing when no entry is at or above the depth,
  as HTML's does, so `docPartUnique` goes on the first TOC written. The empty TOC field is gone with
  it: a Word user who adds headings after the export inserts the contents in Word.
- **C114, a break that opens the body.** A `:::pagebreak` or `#pagebreak()` before every block
  shown is leading and stays (D66), and so is one after only an empty contents at the start, once
  D68 leaves the contents out. The PDF and HTML start with a blank page there. Word now does too:
  a break that opens the body is the break paragraph, since the first paragraph ignores
  `w:pageBreakBefore` on the page it already starts (src/docx/body.rs, docx-output.md §4); after a
  title block it stays the next paragraph's `w:pageBreakBefore`. LaTeX's `\clearpage` makes no
  page at the start (exception 55). Dropping a leading break, as D66 drops a trailing one, was
  rejected: D66 keeps it, and an author who opens with a break wants the blank page.
- **C115, LaTeX lists its bibliography in the contents.** HTML, the PDF and Word list the
  generated bibliography's heading (references.md §4.8), so since D68 a contents that lists only
  it stays; LaTeX's article class sets `\refname` with `\section*`, which the contents skips, so
  it printed the contents' title over nothing. The sample template and `emit_bibliography` now
  list it: biblatex with `\printbibliography[heading=bibintoc]`, natbib and plain with
  `\phantomsection` and `\addcontentsline` (a chapter in a class that has them; latex-output.md
  §7.2, §9.1). A BYO template that prints the bibliography itself is its own.

Nothing else stays where a template or the theme places the contents. The generated Typst calls
`writer-doc` with `toc: false` and now writes no `#outline`, whose title is an unnumbered heading
with `outlined: false`, so no counter steps and no bookmark is made; nothing brings a page break
with it. LaTeX writes neither `\setcounter{tocdepth}` nor `\tableofcontents` (the template's
`\let\writer@tableofcontents` hook stays and prints nothing). Word's `TOC Heading` and `toc 1`–`6`
styles stay in `styles.xml`, as in a document without a contents. HTML's `html.toc` sidebar context
is `""` without entries. A BYO `[pdf] template` that calls `outline()` itself, a custom HTML layout
that wraps `html.toc` in its own element and a LaTeX template that hardcodes `\tableofcontents` are
the template's own and are not checked.

The code: `toc-empty` (warning) reads, for the contents `toc` inserts, "the table of contents has no
entries and is left out; add headings, or set `toc` to false", and when headings exist only below
its depth, "the table of contents lists headings down to level {depth}, and the highest heading it
could list is at level {level}, so it has no entries and is left out; set `toc` to {level} or more,
or to false", {level} being the highest listed heading's level. An explicit block reads "`:::toc`
has no entries and is left out; add headings, or remove it" or "`:::toc` lists headings down to
level {depth}, and the highest heading it could list is at level {level}, so it has no entries and
is left out; set its depth to {level} or more, or remove it", at its line (in an included part, the
part's file and line; in the abstract, the file alone). A `.typ` file's own block is named
`` `#outline()` ``, and where a `.typ` source's own PDF prints the contents' title (C112) " and is
left out" reads "; HTML, Word and LaTeX leave it out, and the PDF compiled from this source keeps
its title"; an `#outline(title: none)` and a `toc` in a source without `writer-doc` keep " and is
left out". It is listed in markdown-dialect.md §10.

Tests: the pass's unit tests (`toc: true`, `[document] toc`, only unlisted headings, headings below
the depth, an explicit `:::toc` at the top level, in a `center` div, in a list item, in a note (at
the note's line), in the abstract (no line) and in an included part, a part's heading below the
depth, a notebook, `writer-doc(toc: true)` and `#outline()`, a Markdown part a `.typ` source
includes (the PDF clause, at the part's line), `[document] toc` in a `.typ` source without
`writer-doc` and `#outline(title: none)` (both without the PDF clause); a contents that lists a
heading, depth 1 above a deeper heading and the bibliography's entry alone stay), the breaks pass's
trailing cases (a break before only an empty `:::toc`, also in a `center` div, or `#outline()` is
trailing, with exception 54's text for a strong and a weak `#pagebreak()` before `#outline()` and
C109's or D66's before `#outline(title: none)`; one before a contents that lists a heading stays,
and one after only an empty contents opens the body and stays), `tests/pdf_pipeline.rs` (no title,
and one page for a break before an empty contents, where D66 alone left two),
`tests/typst_source.rs` (one warning, the native PDF keeps the title, HTML and Word write nothing; a
strong or weak `#pagebreak()` before `#outline()` keeps two pages, the last only the title, with
both warnings; a `toc` without `writer-doc` and `#outline(title: none)` print no title; a PDF-only
build of a source with headings a function makes, with `outline(target: figure)`, or with a break
before `#outline()` after such headings warns nothing, while `prepare` still finds the contents
empty), `tests/cli_check.rs` (one warning without a line; `--deny-warnings` fails),
`tests/cli_build.rs` (a build of all four targets warns once, and the HTML, the LaTeX and Word's
body equal a document's without a contents), `tests/cli_dump.rs` (the IR holds no contents; the
Typst and LaTeX equal a document's without one), `tests/docx_fields.rs` (`empty_tocs_write_nothing`,
and the unique marker on the first TOC written), `tests/docx_snapshots.rs` (C114: a break that
opens the body, alone, after `toc: true` and after an empty `:::toc`, is the break paragraph; after
a title it is `w:pageBreakBefore`), `tests/latex_snapshots.rs`, `tests/latex_pipeline.rs`'s tour
snapshot and `tests/latex_compile.rs` (C115: each style lists the bibliography, read from the
compiled `.toc`) and `tests/check_corpus.rs` (directives.md's and pagebreaks.md's `:::toc depth=2`,
which lists nothing). Every harness document lists entries, and none opens with a page break, so
no table moved.

**Guard test and guide (T121 and T122, 2026-12-04; C116 the coordinator's, open to the owner's
veto; D69 signed by the owner on 2026-12-06).** No domain joins `APPLIED`, and no layer-0 key changes.
- **What guards the single source.** `tests/no_presentational_literals.rs` (T121) scans each
  backend's presentational code and assets for colour and length literals: HTML's theme and
  scaffold CSS, its templates and the strings of `src/html`; the package's and the scaffold's
  Typst and the strings of `src/typst`; Word's XML assets and `src/docx`; the LaTeX template and
  `src/latex`; and the shared `src/design` and `src/assets/natural_size.rs`. Layer 0's
  `src/design/defaults/*.toml` is the source and is not scanned. The test fails on a literal its
  backend's allowlist does not name, or names fewer times. Each allowlist row stands under its
  reason: an R12 constant (§0.3), an exception below by number or the colour literals that stay
  after them, a fallback for a design built without layer 0, a unit conversion, structure, a
  spec constant, or an open point (19–25 until D70 settled them, below; 26 since). A spec constant is one value the spec fixes for every
  format with no key, named by the choice that fixed it (C12, C15, C23, C62, D11, §2.2, §7.5,
  §9.1); taking it as a reason is D69, signed by the owner on 2026-12-06 (the alternative, rejected,
  marked each row open until a key reached every format). `tests/palette_literals.rs` stays and checks the
  palette by meaning; the new test is the complete list. So a colour or length a backend draws
  comes from `[design]` (a key in `src/design/defaults/`, added if none exists), and a new
  allowlist row needs one of those reasons in its comment.
- **C116, Word's equation pictures.** `picture_run` (`src/docx/images.rs`) scales an equation's
  rendition by Normal's size over the rendition's own size: a declared design's `text.size`, at
  which `render.rs` sets it, else Typst's 11 pt (math.md §5). It scaled by Normal's size over
  11 pt, so a 12 pt design's equations came out 12/11 too large in Word. Layer 0's `text.size`
  is 11 pt, so no snapshot or harness table moved; `picture_run_scales_from_the_rendition_s_size`
  checks a 12 pt design in a 12 pt Normal.
- **The literals left open.** Seven literals restated a value the design governs, or one no key
  held, where removing them would change a snapshot, `writer init`'s project, layer 0's output
  or the resolve order. They stayed in the allowlist as open points 19–25 (Open points) until
  D70 (below).
- **Where the guide lists the exceptions.** `docs/guide/built-in-design.md` (T122) shows layer 0
  by domain and, under "Where the outputs differ", every active exception below in user terms,
  with no task, decision or exception number in its rendered text. `tests/guide.rs` checks its
  values and configuration.md's `[design]` defaults against layer 0, and reads the list below
  (from "Exceptions to the single source." to "Colour literals that stay"): its items are
  numbered 1 to n, each at the line's start as `N. **Title**`, and an item is retired when
  "Retired by" follows its title (and an optional parenthesis). Every active number must stand
  in one of the page's hidden `<!-- exceptions: N … -->` comments, and the retired numbers in
  its `<!-- retired: … -->` comment. Adding or retiring an exception therefore updates that page
  in the same change: a bullet in user terms with the number in its comment, or the number
  moved to the retired comment.

**One value, written once (D70, 2026-12-06; C117–C126 the coordinator's, open to the owner's
veto).** The owner settled open points 19–25 as recommended and asked that no value be written
twice: what a key holds is read from the design, and a value no key holds is written in one
place. The PDF and HTML must not move at layer 0; Word may move slightly. Layer 0 gains the
`Subcaption` style (`CAPTIONS`) and `page.footer` drops its `size` and `color`; no domain joins
`APPLIED`. The rows of open points 19–22, 24 and 25 left `tests/no_presentational_literals.rs`,
and so did the rows of the literals C122–C124 removed; point 23's four rows (the LaTeX template's
`3pt`, `6pt`, `2mm` and `0.5em`) stay, under exception 56.
- **Point 19, `writer init`'s line length.** The scaffold's `custom.css` holds only a comment, and
  a new project's line length is `text.measure`. The guide's child-theme example sets its link
  colour in the theme's `[design.colors]`, which reaches every format, and keeps CSS for the dark
  scheme only (C126).
- **C117 (point 20), an image's em in Word.** An image's `em` width or height is the size of the
  text around it: its run's or character style's size, else its paragraph's, else `text.size`,
  × 12 700 EMU, as the PDF and HTML read it. Word's output moves: a `2em` image in body text is 22 pt wide (it was
  24 pt), one in a `Heading 1` 41 pt (`an_images_em_is_the_size_of_the_text_around_it`).
- **C118 (point 21), a notebook panel's subcaption.** Layer 0's `Subcaption` style, `0.85em`, sets
  it in every format: HTML's `:where(span).subcaption` rule comes from it, the PDF's
  `writer-subcaption` (`@writer/doc` `0.7.0`, read back by the Typst frontend as a `subcaption`
  span) sets its text in it, and Word's run takes a `Subcaption` character style (`styles.xml`,
  the vocabulary's 103rd name). §3's rounding makes it 9.5 pt at 11 pt, where the PDF and HTML
  set 9.35 pt, so their glyphs grow 0.15 pt and the PDF's subcaption line moves by up to 0.24 pt
  (D19 holds; a 9 pt exception is the alternative). Word set it at the body's size. LaTeX keeps
  `\small` (exception 56). `writer check` does not report `Subcaption` as unused (§10). A div
  never selects `Subcaption` (`design::RUN_STYLES`; `design::ELEMENT_STYLES` since D72, C133), by
  a class in any spelling or by `custom-style`, so `::: Subcaption` stays a plain div in every
  format, as before D70; since HTML's rule names the span, a `::: subcaption` div is the body's
  size there too (it was 0.85em in HTML alone), and `:where` keeps a theme's own `.subcaption`
  rule winning over layer 0's. Word still made a `Subcaption Paragraph` twin for a
  `custom-style="Subcaption"` div, as for any `custom-style` that names a character style, until
  D72 (C133) left such a div plain too.
- **Point 22, the title on a narrow screen.** `theme.css`'s `.title { font-size: 2em }` under
  `@media (max-width: 40rem)` is gone; `Title`'s size holds on every screen.
- **C119 (point 23), LaTeX's frames and title gap.** Exception 56 below, with a bullet on the
  guide's built-in design page.
- **C120 (point 24), the furniture's size and colour.** A header's or footer's lines take the
  `Header` or `Footer` style's size and colour where the slot sets none (§3.2): `resolve` reads
  them after the styles, and HTML, Word and the PDF's `furniture-slot` read the same style.
  `page.toml`'s footer keeps `lines` and `align`, and the `Footer` style's `0.75em` and `muted`
  set it as before. A footer a user declares still replaces layer 0's whole (D38) and still
  takes the `Footer` style's size and colour unless it sets its own. Gone: §3.2's 0.75 ×
  `text.size` rule, HTML's fixed-mode `0.75em`, the PDF's `0.75em` and Word's 0.75 ×.
- **C121 (point 25), an equation shown as source.** `theme.css`'s `.math-source` rule is gone
  whole: its `<code>` takes `Verbatim Char`'s font and size, and `math-source` is a hook of
  the default theme (`tests/default_theme.rs`).
- **C122, the column gap.** `design::COLUMN_GAP`, 36 pt, a spec constant (§7.5), is `page.columns`'
  unset `gap` in `resolve`, so `Columns.gap` is always a length; Word's `DEFAULT_GAP` and its
  `w:space="720"` for a single column are gone.
- **C123, the paper.** `design::paper` gives every format Typst's paper of a name, A4 for an
  unset or unknown one: HTML's page height and text width, Word's `w:pgSz` (`paper_twips`, from
  `page_size` and the reference path alike) and LaTeX's geometry. Word knew four names and set
  A4 for the others; it now sets the PDF's page for every Typst name. HTML's `841.89` and
  `595.28` and Word's two four-paper tables are gone.
- **C124, fallbacks no build reaches.** Word's section margins take layer 0's for an unset side
  (1417 twips, 25 mm, where a design without layer 0 had 1440), `code_size` layer 0's `Source
  Code` size, and a raster's density layer 0's `image.dpi` (`DEFAULT_DPI` is gone); HTML's
  furniture image takes layer 0's `text.paragraph_spacing` for an unset `gap` (`image_gap` on
  screen, where it wrote `1em`, and `margin_boxes` in print, where it used `1.2em` of the
  furniture's size); `callout.typ` drops its earlier box for a design without
  `[design.callout]`, since `applied-design` falls back to `writer-builtin`.
- **C125, the paper's origin.** `writer dump --design --defaults` names the front matter or the
  project file as `page.paper`'s origin when the paper follows `[pdf] paper` from one of them
  (`pipeline::pdf_paper_origin`); it said `builtin`.
- **What stays.** The spec constants written in more than one backend (open point 27), Word's
  path for a design without layer 0 (`styles.xml`'s reference look and `builtin_section`, open
  point 26), `[pdf] paper`'s own default (open point 28), and the other element styles a div
  can still select in the PDF and Word but not in HTML (open point 29). D72 settled all four
  (C131–C134).

**D71 and D72 (2026-12-06; C127–C140 the coordinator's, open to the owner's veto).** D71 settles
open point 18 as recommended: §0.3's collapse applies to a container's last block at any depth,
as C106 applied it to its first. The PDF, whose flow drops a block's last child's space below at
every depth, is the reference and does not move; no layer-0 key changes and no domain joins
`APPLIED`. D72 settles open points 26–29, D70's "What stays", as recommended, and brings the
`[design]` reference block that `writer eject theme` writes in line with §2.2 (C135). At layer 0
the PDF, Word and the harness's tables do not move; HTML's default theme loses its light
`--w-error-bg` mix (C134), with the same computed colour. A review of both added C136–C140: a
loose item's and a definition's bottom, Word's rule and callout at depth, an empty div, and the
rest of point 26. At layer 0 they give HTML two rules and Word's `TOC Heading` its `keepLines`;
no harness table moves but `d71/c1`, which grew.
- **C127, HTML's closing chain.** A quote's, a callout's and a spaced design div's last-child rule
  reaches its last block at any depth: `X>:last-child` and `X :last-child:where(:not(X
  :not(:last-child):not(X) *,.equation>*))`, `margin-bottom:0` (§8.3, §8.8; html-output.md's D71
  box). A table's margin inside its figure, a definition list's or a loose list's last
  paragraph's and a caption's under an image no longer collapse out past the container's bottom,
  nor add to a callout's padding. The chain stops below a block that is not its parent's last,
  and a display equation's own block keeps its centring margin. `:where` keeps the specificity
  of `X>:last-child`. Below a non-last block of a container with the same selector, a nested one
  keeps only its own `>:last-child` (exception 57).
- **C128, a space before alone.** §0.3's key by key holds at the bottom too: a style that sets
  `space_before` and no `space_after` keeps the body's `P` below, as `writer-styled`'s `below`
  does in the PDF, so HTML writes `P` as its `margin-bottom` and C127's rule with it. The merged
  style decides: a part that sets only `space_before` over another layer's `space_after` writes
  neither. At layer 0 `Image Caption`, `Definition` and `Abstract Title` gain
  `margin-bottom:0.9277rem` and the chain, which reach only a div that selects one of them:
  their elements take §8.8's rules.
- **C129, Word's container bottom.** `container_bottom` (src/docx/body.rs) ends a quote or a
  spaced design div: its space after replaces its last block's, whatever that block is, its last
  at any depth (`last_leaf`). A callout's last paragraph keeps its bottom padding, to which the
  space after adds (C21); after a table the next paragraph holds it (C38); a heading, a rule or
  code takes it as before (C9); any other last paragraph (a list's, a definition list's, an image
  figure's caption, a nested container's) takes it as a direct `w:after` where its own differs.
  Before D71 Word kept such a paragraph's own space after: `W−27.34` for a definition list that
  ends a div spaced 40 pt.
- **C130, the harness's span ends.** `baselines.parse` (scripts/xfmt/baselines.py) ends a PDF span
  at its last glyph that is not a space. Typst keeps a wrapped line's trailing space as a glyph
  inside the span `txtwrite` reports, so the middle and the right end of a wrapped line in a
  centred or right-aligned div stood half and all of a space's advance too far right: j1's two
  `x:` rows of point 18 (1.90 and 3.04 pt), which were the harness's, not the PDF's.
- **C131 (point 26), Word always draws from layer 0.** `docx::write` and `prepare_emitter` take
  `defaults::effective(design, config)` (moved from LaTeX, with `follow_pdf_paper` from the
  pipeline), so the library entry and a hand-built `Design::default()` write layer 0, the same
  bytes as a design that restates it. `StyleTable::builtin()` and `from_reference()` start from
  `defaults::builtin()`; `apply_tokens`' undeclared branch, `reference.rs`'s `builtin_section`
  and `footer_xml`, and `builtin_footer` are gone, and Word's page size reads `page.paper` alone.
  `assets/docx/styles.xml` keeps the skeleton (names, ids, `basedOn`, `next`, `link`, the border
  and shading carriers, Normal Table's cell margins, Horizontal Rule's 1 pt line, and since C140
  `Figure`'s and `Equation`'s centring, `Equation`'s single line and `Definition Term`'s zero
  space before) and drops pandoc's look: its fonts, sizes, spaces, line heights, indents and
  border widths (§7.1, docx-output.md §2.2), and since C140 every weight and keep layer 0 sets.
  The 13 Word snapshot fixtures that rendered through `Design::default()` now show layer 0; a
  build does not move.
- **C132 (point 28), the paper.** `[pdf] paper` is empty by default, so layer 0's `page.paper`,
  `a4`, holds; a non-empty one replaces the paper where no layer above layer 0 sets one
  (`defaults::follows_pdf_paper`, which `follow_pdf_paper` and `dump --design --defaults` share,
  so C125's origin holds). `writer-config` leaves `paper` out when it is empty, and the emitter
  writes `paper: auto`; the PDF does not move. A name Typst's `page(paper:)` does not take,
  `"A4"` included, is the error `design-paper-unknown` in `writer check` and in every build
  (`design::known_paper`, §10), with its source in the message. Before, it failed the PDF alone,
  and HTML wrote it as a CSS size while Word and LaTeX set A4.
- **C133 (point 29), element styles.** `design::ELEMENT_STYLES`, ten names moved from HTML
  (`Source Code`, `Verbatim Char`, `Cell Prompt`, `Equation`, `Callout`, `Callout Title`,
  `Footnote Text`, `Footnote Reference`, `Bibliography`, `Subcaption`), replaces `RUN_STYLES`:
  `style_for` and `styles_named` skip them and `design::custom_style` filters a div's
  `custom-style`, in every format (§8.1, §8.2). A div that names one by a class or by
  `custom-style` is a plain div in HTML, the PDF and Word, and `writer check` warns
  (`design-style-reserved`, §10; explicit over implicit), never the build. The reference document
  of `writer eject docx-reference` loses its base Callout paragraph, which a `custom-style` div
  gave: Callout is a `basedOn` target there, as Normal is (docx-output.md §6.5). No harness
  document names an element style.
- **C134 (point 27), spec constants.** `design::CONSTANTS` holds the values the spec fixes for
  every format with no design key (§3.3): a border's unset width, the error output's rule and
  tint, the furniture's gutter and rule gap, inline code's padding and radius, the line-number
  column's digits and gap, the half-point size grid and the exact pitch's split. HTML, Word,
  `writer check` and `resolve` read it; the package reads it as `writer-constants`, from the
  input's new `constants` object, else `writer-defaults.json`'s, never from a template's design
  dictionary (§6.2; `@writer/doc` stays `0.7.0`). Every PDF, Word file and LaTeX file of the
  harness is the same bytes; the exported `writer-design.json` gains the object. The default
  theme's `--w-error-bg` is `initial` in light and in print, so the error rule's own mix of
  `error_tint` applies there; the computed background is unchanged on a light, a dark and a
  printed page (probed in Chrome). The guard's spec-constant rows for HTML, the PDF and Word left
  `tests/no_presentational_literals.rs`, which lists `CONSTANTS`' literals under SHARED.
- **C135, the reference block.** `design::TEMPLATE_TOML`, the commented `[design]` block that
  `writer eject theme` appends to `theme.toml`, names every key of §2.2 with an example value and
  a short meaning in the user's terms, and says once that `writer dump --design --defaults` lists
  the built-in values (§4.2). Its "absent or empty: nothing is generated" (wrong since T105) and
  the per-backend "default unset" notes are gone; `fonts.math`, T118's text keys, `measure`,
  `screen_scale`, the newer colours and every table since T109 joined it.
- **C136, a loose item's and a definition's bottom.** A loose list's item or a definition, the
  list's last aside, stands `P` above the next whatever it ends with, the larger where its last
  block leaves more, as the PDF's item spacing does (R13 §3.4 M4). HTML writes `li:has(>p)+li` and
  `dd:where(:not(:last-child))` with `P` (§8.8, html-output.md's D71 box), which collapse with
  what leaves the item; a `Definition` space after, written later at the same specificity,
  replaces `P` there. Word's `item_bottom` (src/docx/body.rs) gives such an item's last paragraph
  `P`, or `Definition`'s space after, where its own is less, as a div spaced 6 or 10 pt that ends
  the item leaves it under C129; a note's and a cell's lists keep their container's spaces, and
  after a table (C38) or a callout (C21) the next paragraph holds the space as before. Before,
  HTML and Word stood such a div's own space there. Word follows, so no exception was needed.
  (Corrected by C148–C151.)
- **C137, Word's rule at any depth.** A rule that ends a quote's or a spaced div's last loose item
  or definition gives its exact line to the space after, as one that ends the container itself
  does (C9): `container_bottom` takes `quote_bottom` whenever the last paragraph written is a
  rule, and `quote_bottom` reads the line from `rule_before`. Before, it stood the line's 1 pt
  more.
- **C138, Word's callout in a spaced div.** The paragraphs around a callout inside a spaced design
  div keep the div's inner spacing (`own_spacing`: a paragraph's direct values over `div_inner`,
  else its style's), so the callout stands from them as in the body. Before, the gaps around it
  read the div style's outer spaces: a div spaced 40 pt stood 40 pt above and below its callout,
  where the PDF and HTML stand the callout's own spaces. (Corrected by C152.)
- **C139, an empty div that draws nothing.** An empty div whose style has no border across its top
  or bottom and no fill that padding makes high is no block (`design::empty_div_draws`, moved
  from the break lint, D66): HTML writes no `data-style` for it and the PDF no `writer-div`, so
  its spaces hold nowhere, as Word writes only its bookmark. Its id stays (`id`, the
  `#metadata` label). One that draws keeps its style in both. Before, HTML and the PDF stood its
  spaces where Word stood `P`. (Corrected by C141–C143.)
- **C140, point 26 finished.** The asset holds no value layer 0's style of the same name sets (D70):
  `Heading 1`–`6` keep only `outlineLvl`, `Definition Term` only its zero space before,
  `Definition` and `Callout Title` nothing of their own; the asset's `keepNext`, `keepLines`,
  weights and spaces there are gone, so a user's `keep_with_next = false` or `weight = "normal"`
  holds in Word. What stays is what no layer-0 key sets: `Title`'s, `Subtitle`'s and `Author`'s
  keeps, `Abstract Title`'s, `Table Caption`'s, `Captioned Figure`'s and `Cell Prompt`'s
  `keepNext`, `Figure`'s and `Equation`'s centring, `Equation`'s single line, `Definition Term`'s
  zero space before and the rule's line (§7.1). The design writes `<w:keepLines/>` for
  `keep_with_next` as well as `keep_together` (D44: a block kept with the next stays whole, §8.5),
  so the headings and `Definition Term` keep the asset's former bytes and `TOC Heading` gains
  `keepLines`. The PDF reads `keep_with_next` both ways: a heading level and a term are sticky
  only while their style keeps (design.typ's `kept`, lib.typ's term block), so `keep_with_next =
  false` lets them end a page there too; Typst's headings were sticky of their own.

Tests: `tests/html_design.rs` (the chain for a style, a quote and a callout and their specificity,
a space before alone, a user's space before over layer 0's space after, C136's two rules),
`tests/docx_div_spacing.rs` (a definition list, an image figure, a loose list and a quote that end
a div spaced 6 pt and 40 pt, an image figure that ends a quote, a callout that ends a div, a
callout in a div spaced 40 pt as in the body, and a loose item and a definition that end in a div
spaced 6 pt), `tests/docx_lists.rs` (`a_rule_that_ends_a_quote_at_any_depth_gives_up_its_line`),
`tests/design_styles.rs` (`an_empty_div_takes_its_style_only_when_the_style_draws`),
`scripts/xfmt/test_run.py` (`Spans`: a trailing space is not a span's end), and the snapshots
whose CSS holds the chain (`design_styles__named_styles_css`, `html_design__letter_theme`). The
harness adds `d71/c1` (docs/dev/xfmt-harness.md): of its first 60 rows 12 checks were outside
tolerance before D71 (HTML up to `H+16.49`, Word up to `W−27.34`, and its printed mean), one
after, exception 57's `H+3.85`; the review added its pages 5 to 7, C136–C139's cases, all within
tolerance, for 110 rows. j1 and b5 were recorded again: j1's `x:` rows now meet HTML's (226.77
and 453.54 in the PDF), and b5's table that ends a quote reads 37.26 / 37.25 / 37.24 (Word / PDF /
screen after c), its printed mean +0.00 pt. All 71 tables read as recorded: 2205 lines, 1973 rows
compared, 29 outside tolerance (the 32 before less j1's two, b5's row and its mean, plus c1's
one); no other table moved.

D72's tests: `tests/docx_design.rs` (`an_undeclared_design_writes_layer_zero_byte_for_byte`),
`src/docx/styles.rs` (`builtin_has_no_theme_attributes_or_look`, since C140 also no value the
asset and layer 0's style of the same name both write), `src/docx/reference.rs`
(`writer_s_section_per_paper`), `tests/cli_design.rs`
(`an_unknown_paper_fails_check_and_every_build`: `"A4"`, `"a5x"` and `[design.page] paper = "A4"`
fail `writer check` and the HTML, PDF, Word and LaTeX builds), `tests/design_formats.rs`
(`a_div_never_takes_an_element_style`, the ten names in every format), `tests/check_targets.rs`
(`a_div_naming_an_element_style_warns_in_check_alone`), `src/check/design.rs`
(`every_element_style_names_its_element`), `tests/typst_design.rs` (the input's `constants`),
`tests/typst_typography.rs` (`a_heading_style_that_does_not_keep_lets_its_heading_end_a_page`,
C140), `tests/theme_tokens.rs` (the light `--w-error-bg`) and `src/design/json.rs`
(`reference_block_names_every_built_in_key`). After D72 and the review the harness reads as
above: 71 tables, 1973 rows compared, 29 outside tolerance.

**D73 and D74 (2026-12-06; C141–C160 the coordinator's, open to the owner's veto).** D73 settles
open point 30: §0.3's collapse applies to a container's first block at any depth, as D71 applied
it to its last, for a style that sets only `space_after` too, in HTML (C146) and Word (C147), and
retires exception 52. D74 settles open point 31: `writer check` warns `design-class-reserved` for
a div whose class is writer's HTML markup (C153–C155). Loose end (a) is C143, (b) C148 and
C151; the review's corrections are C141, C142, C144, C145, C149, C150, C152 and C156, and the
second review's C157 to C160, which correct C142's HTML, C146's chain and C155's selection and
add a description's top in Word. They correct C136's "as the PDF's item spacing does" (the PDF
stood a definition's last block's space nowhere, C148), its `dd:where(:not(:last-child))` and
`li:has(>p)+li` (C149, C150) and its "Word follows" (C151); C138 (C152); C139's "the PDF no
`writer-div`" (C143) and its draw test, which was D66's too (C142); and C133's §8.1 "stays a
plain div" (D74). At layer 0 the PDF and Word move
only where a document has such a block; HTML's CSS gains the opening chains, the after-only
styles' top rules (at layer 0 `Caption`, `Table Caption`, `Definition Term` and `toc 1`–`6`,
which reach only a div that selects one) and the new list and definition selectors.
- **C141, one "holds nothing".** `design::holds_nothing(design, blocks, format)` is the one test
  of a div that renders no block, for Typst, HTML and Word: no block, a raw block for another
  format or an empty one, or a div that holds nothing and whose style draws nothing; an id alone
  is no block.
- **C142, a bar draws.** `design::empty_div_draws` counts a left or right border over top or
  bottom padding, a bar as high as the padding in the PDF's box and HTML's, as it counts a fill;
  the break lint shares it. Such a div had drawn nothing since C139 dropped its style, and draws
  again in the PDF and HTML, which brings back exception 61's case; C157 spaces HTML's box as the
  PDF's.
- **C143, the PDF's source keeps the classes.** A named div is always `#writer-div(..)`, with
  `style: none` when it holds nothing and draws nothing, so the frontend reads its classes back
  and the PDF stands none of its spaces (typst-dialect.md §5.4).
- **C144, two lists stay two.** A markup list after one of the same kind with only labels or
  blocks that write nothing between them takes the call form, `#list(tight: T)[..][..]` or
  `#enum(..)`, as Typst would join it into the one before; HTML and Word show two lists.
- **C145, an empty div is no edge.** HTML writes a div that holds nothing with nothing inside, so
  that `:empty` holds, and the edge rules of a design div, a quote and a callout select `FIRST` and
  `LAST`, a container's first and last block past such a div (§8.3); Word's `first_leaf` and
  `last_leaf` skip it, and its `div` writes no style for it. A div that holds only such divs is
  not `:empty` in HTML (exception 59).
- **C146, HTML's opening chain.** A spaced design div and a quote give their first block's space
  before way at any depth, C127's chain mirrored (`X FIRST:where(..)`), and a style that sets only
  `space_after` writes the top rules too, its top being the body's space before, none (§8.3); a
  callout keeps `>FIRST`. (Corrected by C160.)
- **C147, Word's container top.** At a quote's or a spaced div's top, a figure's caption, image or
  code, a callout, a definition list's first term and display math take the container's space
  before in place of their own, as a heading, a rule and code did (C9, C74), the outermost
  container's where several open together (`first_leaf`, `top_block`); exception 52 is retired.
  Nested spaced divs over a plain paragraph keep the innermost's in Word (exception 60).
- **C148, the PDF's definitions carry.** lib.typ's `below` reads a definition list's last
  description, and `carried-terms` rebuilds a list whose descriptions end in a block with a space
  below (or start with one above the term's), so the next term stands that space, as a loose
  list's next item does (M4), and the list's last block keeps it below the list (typst-dialect.md
  §4.2's D73 box).
- **C149, HTML's definitions.** `dd:where(:has(+dt))` takes C136's P, so two definitions of one
  term keep their blocks' own spaces between them, as the PDF's one description does; a term's
  last definition's last paragraph or tight list gives way, so a `Definition` space after below
  P holds before the next term and below the list (§8.8). A note's definition list now agrees
  with the PDF.
- **C150, loose items by their list.** HTML tells a loose list by an item that holds a paragraph,
  `:is(ul,ol):has(>li>p)>li+li`, its `>li>:is(ul,ol)` and `>li>table`, and the note's form, so an
  item that holds only a heading, code or a table stands P from its neighbours (exception 58 for
  what stays).
- **C151, Word's item end after any block.** `item_bottom` raises a callout's space below to P
  (the next paragraph stands the padding and P), a table's `table_after` to P (C38), and a rule's
  `w:after` to P less its exact line (`rule_line`, which `quote_bottom` and `callout` share), as
  it raised a paragraph's.
- **C152, a spaced div's inner spacing starts with it.** Word's `div_inner` applies once a
  paragraph or a table has begun the div (`tabled`), so a paragraph before the div is outside it,
  and `last_own_after` reads a paragraph's inner spacing only where the innermost open div
  recorded it: a callout or a table before a `forty` div, a callout that opens one, two adjacent
  ones and a `ten` nested last in one stand as in the PDF.
- **C153, one vocabulary.** `html::emit` holds `MARKUP_CLASSES`, `FRONTEND_CLASSES` and
  `CLASS_PREFIXES`, read through `is_markup_class`; the theme's guard
  `every_class_the_theme_selects_is_listed` checks every class the default theme and layer 0's
  CSS select against it, and the theme's README lists it.
- **C154, `design-class-reserved`.** `check::design::reserved_classes` warns once per div for its
  first markup class (§10); `design-style-reserved` leaves such classes to it and
  `design-style-multiple` leaves out a name that came from one.
- **C155, a class that names its div's own style.** `::: title`, `::: abstract` and
  `::: box {.figure}` select their style and give no warning (`::: figure` is the figure
  directive, no div); the design's `.abstract hN` became `section.abstract hN`, so a
  `::: abstract` div's headings keep their own styles. (Corrected by C159.)
- **C156, C140's tests and boxes.** `a_term_style_that_does_not_keep_lets_its_term_end_a_page`
  joins the heading's test, and typst-dialect.md's D72 and T117 boxes say that headings and terms
  are sticky from `keep_with_next`.
- **C157, a drawn empty div stands P below in HTML.** It has no child to carry P below it, where
  the PDF's `writer-styled` stands P as its `below` for a style that sets no space after, so
  `:where(div:empty[data-style]){margin-bottom:P}` stands it, C128's mirror, without specificity:
  a style's own space after and a container's `LAST` rules win. Exception 61 is Word's alone;
  d71/c1 reads its bar 48.90 / 48.89 in the PDF and on screen (`H−12.65` before).
- **C158, a description's top in Word.** Word has no block for a description, so `Definition`'s
  space before reaches only a paragraph of that style; where a quote, a div, a callout, a list,
  code, a figure or a heading opens it, `definitions` raises the term's space after to it, and
  Word stands the larger of it and the opening block's own, as the PDF's separator and HTML's `dd`
  margin collapse with the description's top (d73/t1, pages 10 to 12).
- **C159, a selection is layer 0's.** Only a layer-0 style of a markup class's name selects
  without a warning (`check::design::selects_builtin`); a user's style of that name is a
  selection HTML's markup rules still reach, and its div warns.
- **C160, one opening chain, stopping in a list item.** The chain's first selector is the direct
  child's (`X>FIRST`), so a quote's and a style's standalone `X>FIRST` rules are gone (a callout
  keeps its own); and it stops at `li>:is(ul,ol,pre)`, so a nested list or code block after a
  tight item's text, a bare text node `:nth-child` does not count, keeps its S as in the PDF and
  Word (d73/t1, pages 8, 9 and 12). The cost: a tight item that opens with code or a nested list
  at the top of a bordered or padded div keeps that S, as before C146.

Tests: `src/design/mod.rs` (`holds_nothing_tests_each_formats_blocks`,
`a_left_bar_draws_only_over_padding`), `src/check/breaks.rs` (a left bar over padding is drawn),
`tests/design_styles.rs` (a bar over padding takes its style in HTML and the PDF, a div that
holds nothing is `style: none`), `tests/typst_divs.rs` (an empty div's classes through the round
trip), `tests/typst_lists.rs`
(`a_list_never_joins_the_markup_list_before_it`,
`a_definition_carries_its_last_blocks_space_to_the_next_term`), `tests/typst_typography.rs`
(`a_term_style_that_does_not_keep_lets_its_term_end_a_page`), `tests/html_design.rs`
(`a_containers_first_block_gives_way_at_any_depth`, a nested list and code under a tight
item's text included, `an_empty_div_is_no_edge`, `a_drawn_empty_div_stands_p_below`, the `FIRST`
and `LAST` forms, the definition and loose-list selectors, `section.abstract`),
`tests/html_notes.rs`
and `tests/html_tables.rs` (the loose-list forms), `src/docx/body.rs`
(`a_top_block_writes_a_paragraph_of_its_own_style_or_a_callout`,
`the_first_and_last_leaves_skip_what_word_does_not_write`), `tests/docx_div_spacing.rs`
(`whatever_opens_a_container_takes_its_space_before`, an empty div at a quote's top included,
`a_spaced_divs_inner_spacing_starts_with_its_first_paragraph`,
`a_nested_div_of_the_same_style_keeps_p_under_a_loose_item`), `tests/docx_lists.rs`
(`a_definition_that_ends_in_a_callout_a_table_or_a_rule_keeps_p_under_it`,
`a_rule_that_ends_a_div_as_spaced_as_itself_gives_up_its_line`,
`a_term_holds_definitions_space_before_over_what_opens_its_description`),
`tests/check_targets.rs` (`a_div_with_a_markup_class_warns_in_check_alone`,
`a_users_style_named_after_a_markup_class_warns`), `src/check/design.rs`
(`a_markup_class_warns_unless_it_names_the_divs_own_style`), `tests/default_theme.rs`
(`every_class_the_theme_selects_is_listed`), `tests/theme_tokens.rs` and `tests/html_emit.rs`
(the vocabulary), and the snapshots `design_styles__named_styles_css` and
`html_design__letter_theme`. `tests/html_snapshots.rs`' budget for `math.md` rose to 708,000 B
and `minimal.md`'s stays 60,000 B (html-output.md §6.3): the opening chain and the `FIRST` and
`LAST` forms are longer. The harness adds c1's pages 8 to 15 and `d73/t1` and `d73/t2`
(docs/dev/xfmt-harness.md), and b5 reads its caption that opens a quote at 29.36 in Word, as in
the PDF: 73 tables, 2305 rows compared, 50 outside tolerance (the 29 before less b5's row, plus
c1's four, exceptions 58, 59 and 61; t1's seven, exceptions 60 and 28 and open point 33; and
t2's eleven, open point 32 and Word's note definition list); no other table moved.

§0.2's new wording went in at T108's hand-off with the old invariants kept for the domains not
yet in `APPLIED`; T118 switched on the last domain, and §0.2 dropped them (2026-12-03). T102
(harness), T103 (Word record), T104 (HTML paragraph rule), T106
(bundled line metrics), T107 (package `0.6.0`, R13 D14), T121 (guard test) and T122 (guide)
change no default.

**Spec edits at T108's hand-off** (the coordinator's, as for R12; made with T108 on
2026-11-23, except §8.7, made with T109 on 2026-11-23, and §9.1 and §9.3, which describe T116's
domains, made with T116 on 2026-11-29): §0.2 as above; §0.3's
declared-design sentence and Scope paragraph; §1.1 (the built-in layer, below the theme chain;
T105's box already describes it); §3 (the view, em lengths, font sizes rounded to 0.5 pt if R13
D19 is accepted; T105's box describes the view and em lengths); §6.1
(`writer-design` always inserted); §6.2 (the no-design branch); §6.7 ("An undeclared design
reserves nothing"); §8.7 ("Absent means unchanged"); §9.1's sentence on "the line spacing Word
adds above the text", which §0.3's line box makes stale; §9.3 ("an undeclared design renders
nothing"); the introduction's last sentence. The byte-identity statements of §5.1, §6.2 and §7.1
change with the domains they describe. Decisions D3 to D19 are the owner's (R13 §4.3, §4.6,
§6.3); each task names those it needs.

**Exceptions to the single source.** Each is a value a backend owns, or a residual the model
names; R13 §5 gives the reasons and the measurements.
1. **Footnotes in HTML** stay endnotes: a screen has no pages and Chrome has no CSS GCPM
   footnotes (R13 §5 item 1). They keep their place at the end, their numbered list and their
   back-links; their size, pitch, gaps, separator and marks are the design's (T115). A note that
   ends in a paragraph, or in a quote that ends in one, takes its back-links at the end of that
   paragraph, so that the next note is the gap below its last line (case-t: 21.48 pt on screen
   after a note that ends in a quote, as the PDF's 21.50). A mark rises by `[design.footnotes]
   raise` at the size of the text around it in all three formats (D36; HTML's rules per
   heading, title, subtitle, caption, note, quote and table cell, §0.4). Two residuals: a note
   that ends in another block (a list, code, a table or a rule; not measured) puts its
   back-links in a paragraph of their own, so the next note starts a line further down; and a
   mark in text of another style of its own size, such as a custom style's div or a callout's
   title, keeps the body's raise in HTML alone (not measured). No line grows in the PDF or HTML,
   nor in Word at layer 0's sizes (D36; exception 36). Footnote Text's first-line indent places
   the number in Word and the PDF (D32); HTML's numbers keep the list's own column.
2. **Dark mode** is HTML's own; the design defines the light palette (open point 2; R13 §5
   item 2). The theme's dark code theme (`code_theme_dark`, OneHalfDark in the default theme)
   applies on a dark screen only; print takes the design's syntax theme (T113, C16).
3. **Line and page breaks.** Chrome, Typst and Word break with different algorithms; the design
   fixes the inputs, not the break points (R13 §5 item 3). Two cases T117 measured (D45, D47,
   C71): a `keep_together` block taller than a page breaks where it stands in the PDF
   (`kept-block`, so that none of it runs past the page's bottom), while Word and printed HTML
   first move it to a new page (k9: the PDF's page 2 starts inside the block, at KA21, where
   Word's model and print start the block itself); and a table row of many lines splits at
   different lines (k5c: 2 + 4 lines in the PDF and print, 3 + 3 in Word's model). Three cases
   T118 measured: a word longer than the line, with hyphenation off (layer 0), overflows the
   measure in the PDF (a heading of one long German compound runs past the margin, cells
   overlap), where Chrome breaks it without a hyphen (`overflow-wrap`) and Word breaks it
   anywhere; with `text.hyphenate` each engine has its own patterns, so the PDF and printed HTML
   hyphenate most of the same words but not all (p2's `de`: 6 hyphenated line ends in the PDF, 3
   in print); and the PDF sets inline code as a box, whose line ends differ from a plain flow,
   so a paragraph with inline code can take a line more in the PDF than in Word, whose ends
   follow the words (t118-de's "Absatz": 5 lines in the PDF, 4 in Word in every build). Under
   `justify` Word keeps its greedy line ends where Typst's optimal breaking moves some (2 of 10
   in t118-de).
4. **Fonts in Word** that cannot be embedded: a licence that forbids it, CFF-only families,
   builds with embedding off (open point 1; R13 §5 item 4).
5. **KaTeX.** Under `[math] html = "katex"` HTML keeps KaTeX's fonts and its 1.21em size; the
   `mathml` and `image` modes follow `fonts.math` (T113, D28; R13 §5 item 5), as the PDF and
   Word's `m:mathFont` do (C19, §0.4; a Word without the font sets Cambria Math, T113's Word
   record).
6. **Word runs** have no padding or corner radius: inline code is `Verbatim Char`'s shading
   alone, where HTML pads it and rounds it and the PDF boxes it (C15; R13 §5 item 6). Word
   shades a run from the line's tallest ascent to its deepest descent, not the run's own: on a
   body line the band is Libertinus Serif's at 11 pt, not DejaVu Sans Mono's at 10 pt (case-l's
   LH1 400.60..413.20 against the run's 401.12..412.76; T113's Word record). Word's
   code box has square corners, HTML's and the PDF's `[design.code] radius` (2.75 pt; C14). A
   highlighted first or last code line's shading also fills the box's top or bottom padding,
   since Word shades a paragraph's border space; HTML and the PDF fill the line's band only
   (T113).
7. **The quote's bar in Word**: one paragraph border per paragraph, drawn from the paragraph's
   own indent (R13 §5 item 7), where HTML and the PDF draw one bar along the whole quote. The
   inset is drawn (C5): the nested quote's text steps one more indent + width + gap, with its
   own border beside it, and the outer quote's border is missing beside it. Beside a list in a
   quote (its items' direct indents, C10), a nested quote, a description or anything else at
   another indent, the bar steps in by that indent; beside a rule, which keeps its own top
   border, it breaks. A paragraph of another style in a quote with no border of its own (a
   term, a description, code, a heading) carries the quote's left border directly (T112), so
   the bar is there, at its indent. Code in a quote or a callout takes the container's bar as
   its left border (C20): the code's left padding goes into the bar's `w:space`, and as
   `w:space` holds whole points, quoted code's text is 0.5 pt right of the PDF's (505 twips
   against 495 at layer 0; T113). Word fills the box from 9.40 pt left of the text, as it does
   any code box, not from the bar, whatever the bar's `w:space`: the fill starts where HTML's
   box does, the container's gap away from the bar (case-l's LP1: 15.85 against HTML's 15.75;
   T113's Word record). A table in a quote has no bar beside it: a table has no paragraph
   border, so the bar breaks there and runs through the spaces above and below the table, to
   its top rule and from its bottom rule (as a callout's does, read in T114's Word record,
   exception 23; the quote's own was not read). The table itself starts at the quote's text in
   all three (C39: `w:tblInd` 305 twips at layer 0; T114's Word record: the rules' left end at
   15.27 pt against `w:tblInd`'s 15.25, the cell text at 22.41 against HTML's and the PDF's
   22.40).
8. **Overline in Word**: Word has no run property for it (R13 §5 item 8). The PDF and HTML draw
   it at the font's ascender (T118, D56).
9. **Per-line overrides in HTML margin boxes**: one string and one font per box; per-line
   weights need `print = "fixed"` (§9.3; R13 §5 item 9). Fixed mode has limits of its own
   (T116): its repeated `rest` furniture is a `position: fixed` box, which Chrome places in the
   page area, so its offset counts from the `@page` margin's inner edge rather than the paper's
   edge; it prints on page 1 as well, beside the `first` variant printed in flow; and its
   placeholders print as `1`. A slot with no content from a layer above layer 0, the built-in
   page number even with one variant emptied, prints as margin boxes in either mode.
10. **Screen has no pages**: no page numbers, page margins, furniture positions or contents page
    numbers on screen; Chrome's print has no `target-counter()` (R13 §5 item 10). Since T116
    (D40) screen HTML draws no slot to which no layer above layer 0 gives content: the built-in
    page number, even with one variant emptied, is printed and not shown on screen, where a
    user's slot still shows, its `{page}` and `{pages}` as `1`.
11. **HTML line edges.** CSS centres the font in the line box (§0.3, "Agreement"), so each
    style's baselines sit a constant c off Word's. writer generates no shift (R13 D18; T119,
    C93): c is stated per style, and the harness subtracts it (docs/dev/xfmt-harness.md).
    Chrome rounds the font's hhea ascent and descent to whole CSS px (0.75 pt in print) and
    puts the baseline the rounded ascent plus the floor of the half-leading (the line height
    less the two, halved) below the line box's top (R13 §3.2), so c follows from the metrics
    (`line_shift`, `src/html/design.rs`, which only the furniture uses, C59). Layer 0's c in
    print (11 pt text) and on screen (12 pt), in pt:

    | Style | Font, print size / line height | Print | Screen |
    |---|---|---|---|
    | Body, Compact (table cells) | Libertinus Serif, 11 / 1.6 | +2.166 | +2.022 |
    | Title | Libertinus Serif, 26.5 / 1.25 | +1.059 | +1.155 |
    | Subtitle | Libertinus Serif, 13 / 1.6 | +2.628 | +3.071 |
    | Heading 1, TOC Heading | Libertinus Serif, 20.5 / 1.25 | +0.423 | +1.007 |
    | Heading 2 | Libertinus Serif, 16 / 1.25 | +0.696 | +0.896 |
    | Heading 3 | Libertinus Serif, 13 / 1.25 | +0.378 | +0.071 |
    | Footnote Text, Caption | Libertinus Serif, 10 / 1.6 | +2.310 | +2.247 |
    | Bibliography | Libertinus Serif, 10.5 / 1.6 | +2.613 | +2.510 |
    | Abstract Title | Libertinus Serif, 9.5 / 1.6 | +2.007 | +1.985 |
    | Source Code | DejaVu Sans Mono, 9.5 / 1.5 | +1.682 | +1.630 |
    | Cell Prompt | DejaVu Sans Mono, 8.5 / 1.6 | +1.860 | +1.143 |

    Source Sans 3 at 11 pt and 1.35 (probes p3 and p6) gives −0.179. T119 checked the formula
    on 452 lines of 12 harness documents, in print and on screen, at one and at two device
    pixels per CSS pixel (emulated in headless Chrome 158; a real Retina screen was not read):
    every line sat where the formula says, identically at both, and a paint check showed
    Chrome rounds in CSS px, not device px. A positive half-leading floors as a negative one
    does. Printed HTML keeps Chrome's 0.75 pt grid (R13 §5 item 11, §3.2), and its page area
    starts up to 0.37 pt off the design's margin (exception 50).
12. **Auto-width tables** (narrowed by T114, D30): without widths from the source a full-width
    table shares the text width by its content in every format (CSS's automatic table layout at
    100%, the PDF's `fr` shares of each column's widest line, Word's autofit at `w:tblW` 5000
    pct), so the columns agree where no cell wraps (T114's Word record: Word's split within
    0.28 pt of HTML's and the PDF's in every table read, a long text column beside a short
    numeric one included; a DataFrame whose widest cells were bold row headers read 0.66–1.00 pt
    narrower, since Word drew the reading's embedded font's bold synthesised from its Regular);
    they differ where cells wrap (the PDF then falls back to Typst's `auto` columns; Word's
    split there was not read). Tables whose source gives column widths agree (R13 §5 item 12),
    also when the widths sum to less than the text width (C37: the table is their sum wide in
    all three). Smaller residuals: the
    PDF measures a cell's widest line in the text style around the table, not `Compact`'s (the
    same at layer 0, whose `Compact` sets no text key); a captioned `width = "content"` table is
    centred by its figure in the PDF (T110) and stays at the left in HTML and Word (C37); under
    `width = "content"` with given and automatic widths mixed, Chrome reads a percentage column
    as a share of the table, not of the text width.
13. **Frames and text wrap** (§8.6): Typst does not wrap text around floats (R13 §5 item 13).
14. **Right-to-left details.** Direction follows `lang` (T118, D61: Typst's list of right-to-left
    languages in all three); each engine's bidi details stay its own (R13 §5 item 14). A
    per-element `lang` or `dir` (a span's or a div's attribute) turns the direction in HTML
    alone; the PDF and Word follow the document's `lang` only. Neutral characters (spaces,
    punctuation, digits) between right-to-left and left-to-right text take each engine's
    resolution: Word's runs carry `w:rtl` from writer's own pass over the paragraph
    (`src/docx/bidi.rs`, inline code taken as left to right), Typst and Chrome run the Unicode
    bidi algorithm. T118's Word reading found one difference: a period before a note mark at a
    right-to-left line's end shows as "¹.2026" in Word, where the PDF and HTML show "2026.¹".
    Code inside a right-to-left quote keeps Word's bar on the quote's left (not mirrored), and
    ar's table puts its second column's text end 2.4 pt from the PDF's (cause not known).
15. **Word half points** (R13 §5 item 15). Retired by D19 (signed 2026-11-23): every output
    rounds a font size to the half point Word stores, so no size differs by the up to 0.25 pt
    this item held for a rejected D19. The number stays.
16. **Syntax tokenisation.** HTML and Word share two_face 0.5.2's grammars, Typst 0.15.1 uses
    two_face 0.4.5's. One `.tmTheme` (`writer.tmTheme`) and one alias map (`src/syntax.rs`,
    shared with the Typst emitter) close most of the gap (T113); one two_face release for writer
    and Typst closes the rest (R13 §5 item 16). Typst ignores a token's background, so the
    theme's few scope backgrounds (InspiredGitHub's `invalid` and diff lines) show in HTML only.
    A `[design.code] theme` other than InspiredGitHub and `"none"` reaches HTML and Word; the
    PDF keeps Typst's own theme for it (the package reads an optional `code.theme_source`, the
    theme as `.tmTheme` XML, which writer does not write yet).
17. **Link underlines in printed HTML and Word** (T111, D20). Chrome rounds a decoration's
    thickness and offset to whole CSS px (0.75 pt) in print, whether given as `from-font`, em or
    pt: at 11 pt Libertinus Serif the printed line is 0.75 pt thick with its centre 1.125 pt below
    the baseline, against the PDF's 0.44 pt and 0.858 pt; at 40 pt the em values land within
    0.1 pt of Typst, `from-font` 0.8 pt off. Word draws `w:u single` where Word places it, which
    is unmeasured.
18. **Word's border gap in whole points** (T112, D26). `w:space` holds whole points and Word
    draws a left border 1.4 pt further out than it says; writer takes that offset out of the gap
    and rounds, so Word's stroke lands up to 0.5 pt off where HTML and the PDF draw it, plus the
    offset's own spread (1.24–1.40 pt read); the text, at `w:ind`, is where they put it. Layer
    0's quote: a 13.75 pt gap is `w:space="12"`, its stroke's inner edge about 0.36 pt from
    theirs and its outer edge about 0.45 pt (they were 1.64 and 1.54 pt off at `w:space="14"`).
    A right border stands 1.44 pt out, against the left's 1.41 (Word's second reading). A
    header's or footer's rule (T116, C62) rounds the same way: case-x4's 9 pt header with a
    0.5 pt rule wants 1.45 pt, `w:space="1"`, and its centre lies 0.42 pt above the PDF's in
    Word's model (66.51 against 66.93); at 11 pt (case-x2) 2.05 pt rounds to 2, 0.06 pt off.
19. **The task box's font** (T112, D25). The body fonts have no ☐ or ☒: Word names Segoe UI
    Symbol (at 4/5 of the text size, which a Mac without it substitutes), the PDF sets both
    boxes in one font, the design's mono font, else the bundled DejaVu Sans Mono, which has ☐,
    ☑ and ☒ (`tests/typst_lists.rs` reads both from one embedded font), and HTML draws the
    browser's checkbox.
20. **A task list's tags in the PDF** (T112, D25). The package shows a task list as an `enum`
    so that each box is its item's label; Typst then tags the enum's `L` inside the list's own,
    an `L` in an `L` around the items (`tests/typst_lists.rs`).
21. **LaTeX's lists, quotes and rules** (T112, C6) keep the article class's look; the LaTeX
    template reads no `[design.lists]` and no quote or rule style.
22. **A rule's ends in Word** (T112, C8; T116). Word starts the rule's top border 1.24 to
    1.36 pt left of the margin (docs/dev/docx-validation.md, T112's record, both readings),
    where HTML and the PDF start it at the margin. It draws a header's or footer's rule 1.55 pt
    past each end of the text column ("T116 Word record": all fourteen ends of case-x2's and
    case-x4's rules at −1.55 and 455.15 pt, against the PDF's 0.00 and 453.54 on the 453.60 pt
    text), which `scripts/xfmt/word.py` models (each furniture rule's `x` and `length`). writer
    leaves both. A 31-twip `w:ind` on each side of the rule's paragraph may bring the furniture's
    ends to the column's (Word's model: 0.00 to 453.60); `docs/dev/word-record/t116/variant.py`
    `ruleind 31` builds it for a later reading.
23. **A callout's bar ends in Word** (T113, C21). Word draws a paragraph's left border through
    its spacing: from its space before less the previous paragraph's space after (none when
    that is larger) to the end of its own whole space after, whatever the next paragraph's
    space before (docs/dev/docx-validation.md, "T113 Word record": the rule gave all 16 ends
    read within 0.11 pt). With the padding and the callout's spaces on its own paragraphs, as
    C21 first had it, the bar ran 3.1–3.7 pt above HTML's and the PDF's after a paragraph, code
    or a heading and 16.4–16.6 pt below theirs everywhere. writer therefore gives the spaces
    around a callout to its neighbours (§0.4): the paragraph before holds `Callout`'s space
    before as its space after and the paragraph after holds the space below as its space
    before (a callout that ends the body or a footnote keeps the bottom padding alone), so
    that the bar runs along the padding box, as HTML's and the PDF's do (Word's second
    reading, case-n and case-n2: every end beside a paragraph, a heading, a caption, code or a
    rule within 0.23 pt of the PDF's and of HTML's after c, and the rule above within 0.20 pt
    of all 24 ends). It cannot where the neighbour carries a border or is not a paragraph:
    two adjacent callouts' bars meet (the first's last paragraph keeps its padding and the
    space, 25.85 pt at layer 0, where HTML and the PDF leave 16.5 pt between the boxes; Word's
    reading: 179.58 and 179.62, the first bar 16.43 pt longer than the PDF's), a quote's bar
    meets a callout's, and beside a table (a numbered equation's frame included) the bar runs
    through the space between them: since T114 a table holds no space (C38), so a callout
    before a table holds the bottom padding and the table's space above on its last paragraph's
    space after, and a callout after a table holds the table's space below and the top padding
    on its title's space before. A table inside a callout starts at the callout's text
    (`w:tblInd` 308, C39) and has no bar beside it: the bar breaks there and runs through the
    spaces above and below the table, where HTML's and the PDF's bar runs along the whole box,
    and a table that ends a callout leaves the bottom padding and the space below to the next
    paragraph's space before (C39). Word's reading (T114's Word record, case-q; the rule's
    predictions in brackets): a callout that ends in a table ends its bar at its last
    paragraph's whole space after (446.26 pt; 446.17), where the table's top rule starts, with
    no bar beside the table, where the PDF's runs 70.59 pt further; a callout before a table
    ends at 179.69 (179.72) on the table's top rule, 16.44 pt below the PDF's end; a callout
    after a table starts at 240.71 (240.62) on the table's bottom rule, 16.40 pt above HTML's and
    the PDF's top (257.12), and ends within 0.04 pt of theirs. Word draws one left border per
    paragraph, so a nested callout's bar steps in where HTML and the PDF draw a bar beside a
    bar: the outer callout's bar covers its own paragraphs only and stops where the inner
    callout's starts (case-n2's second page: 170.12 against 170.27 and 353.92 against 354.07,
    67.6–67.8 pt short of the PDF's and HTML's outer ends). A callout that ends another holds both bottom paddings on
    the shared last paragraph, so that the inner bar runs one padding further than HTML's and
    the PDF's (+9.22 and +9.17 pt), to 0.17 pt above where the PDF's outer bar ends. Word's
    `fill` (none at layer 0) was not read. The text and the spaces around and inside the
    callout agree (case-n, case-n2), except at the top of a later page: there Word drops the
    title's `w:before` as it drops any space before (§0.3 "Page tops", R12 §2.4), and the top
    padding goes with it. A callout that starts a page therefore has its title 0.85em
    (9.35 pt at layer 0) higher in Word than in HTML and the PDF, which keep the padding inside
    the box (a probe with the callout first on page 2: Word model 80.68, PDF 90.05, printed
    HTML 91.50). A top border would keep the padding but break the bar's grouping (C21). T117
    kept this exception as it stands (D48; k8: Word model 80.68, PDF 90.05, print 91.50 at
    page 3's top), and a callout split across pages is sliced in all three (D46), so only its
    first part has the top padding and only its last the bottom one; C38's separator and the
    top border wait for a Word reading (D53; T118's reading left C38 unread).
24. **The equation's box** (T113, C27). `Equation`'s 1.5em above and below hold in every
    format, each counted from its own box: the PDF's from Typst's equation frame, MathML's from
    the `math` element's line box, whose baseline sits about 2.3 pt higher in it (case-m: 29.60
    and 28.50 pt above and below an equation on screen against the PDF's 31.78 and 26.33, the
    sum within 0.36 pt), KaTeX's from its display box (a paragraph to the next across an
    equation 67.32 pt on screen against the PDF's 61.96 in a probe) and Word's from the OMML
    line of an `auto`-spaced paragraph, which the harness's model does not compute. Word
    (T113's Word record, second reading; the same whether Cambria Math is named or
    substituted): 38.60 and 25.00 pt between the baselines around a display equation (the
    PDF's 31.78 and 26.33; 63.60 across against 58.11), 37.20 and 31.60 around the numbered
    one (68.80 across against 68.20) and 50.20 and 36.60 around a display sum with limits
    (86.80 across against 78.70). Counted from the text lines' boxes, Word's OMML layout
    leaves 21.9–23.3 pt above a display equation's ink and 12.7–15.2 pt below it, where the
    PDF and HTML leave 16.5; and an inline fraction grows Word's `auto`-spaced line to
    22.75 pt (a plain line 17.6–17.75), so that the baseline gaps on either side of it read
    32.60 and 33.20 where the PDF and HTML keep 30.25. Not an acceptance row (C27). Whether
    writer's `m:dispDef` or an explicit `m:preSp` and `m:postSp` in `m:mathPr` would give Word
    `Equation`'s 1.5em was not tested.
25. **The math font's installed names** (T113 review, C19, D28). Layer 0's `fonts.math`, "New
    Computer Modern Math", is the name Typst gives the font (typst-library's font exceptions),
    which the PDF and the equation images use. No copy of the font carries it: typst-assets'
    `NewCMMath-Book.otf` names its family "NewComputerModernMath" (name ID 1) and
    "NewComputerModern Math" (name ID 16), and CTAN's copy the first only, and Word and a
    browser match the name table. Word's `m:mathFont` therefore names "NewComputerModernMath",
    and HTML's MathML stack names both after the design's family (`design::installed_families`;
    under `mathml_font = "embed"` the `@font-face` declares the design's name itself). Any
    other family is used as written.
26. **The PDF's rule ends** (T114, C35). Typst 0.15.1 extends a table's horizontal lines by half
    their thickness past both ends (its grid layouter, with no setting for it), so the outer
    rules overhang the table by 0.75 pt and the header rule by 0.375 pt on each side (case-p:
    455.04 pt against the 453.54 pt text width), where HTML's collapsed borders end at the
    table's edge. So do Word's (T114's Word record): the left end at `w:tblInd` within
    −0.03..+0.10 pt, the right at 453.75 pt against `w:tblInd` + `w:tblW`'s 453.60 and HTML's
    453.75, so that the PDF's outer rules reach 0.56–0.81 pt beyond Word's and its header rule
    0.18–0.41.
27. **Rule widths on screen** (T114, C36). Chrome snaps a border's width to whole device
    pixels. Layer 0's 1.5 pt and 0.75 pt rules are 2 px and 1 px at 1×, so they are exact and
    the row pitch matches Word's and the PDF's; a declared width that is not a whole number of
    pixels (1 pt is 1.33 px) is drawn at a whole number, and the rows move by the difference
    (not measured). A callout's bar is a background for this reason (T113); a table's rules
    stay borders, which collapse between the cells. The endnotes' 0.5 pt separator (T115) is
    drawn 1 px wide at 1× (0.75 pt), where the PDF and Word draw 0.5 pt.
28. **A table that starts a list item** (T114, C40). A Word table cannot carry a list's
    numbering (`w:numPr` is a paragraph property), so Word writes the item's marker on an empty
    paragraph of the item's style above the table, and the table follows that paragraph's line
    and its space after (`ensure_list_marker`; a probe's Word model: 67.52 pt from the previous
    item's text to the table's first row, 26.42 pt more than the PDF's). HTML and the PDF put
    the marker beside the table: HTML's 5.25–5.6 pt below the first row's baseline, the PDF's
    7.00 pt above it. Word (T114's Word record, the probe; the model in brackets): the marker
    paragraph's bullet at 18.79..21.34 pt on a baseline at 281.29 (281.38), the first row
    37.41 pt below it (37.26), and the previous item's text 67.80 pt above the first row
    (67.52), where HTML and the PDF give 41.10, so that Word's table and everything after it
    sit 26.44 pt below the PDF's. Not an acceptance row.
29. **A bibliography label wider than its column in Word** (T115, C50). Word's hanging indent is
    the tab stop after a label; a label wider than `indent.hanging` (`[100]` and up at layer 0,
    21 pt) moves the entry's text to Word's next default tab stop (`defaultTabStop` 720 twips,
    36 pt), while its later lines stay at 21 pt. The PDF's label box and HTML's
    `.csl-left-margin` widen to the label, so the text follows it there. Not exercised: case-u's
    labels end at [11].
30. **Raw Typst that cites** (T115, C54). writer's bibliography is writer's own content, not
    Typst's `#bibliography`, so a `#cite` or an `@key` in raw Typst finds no entry unless the raw
    Typst places its own `#bibliography`; `writer check` reports `W-TYP-RAW-CITE` for the PDF
    and Typst targets when none does (typst-dialect.md §2.8); a PDF build then stops on Typst's
    error "the document does not contain a bibliography", and a `--to typst` build writes the
    file without a warning. Raw Typst's bibliography is
    Typst's: its entries, style and back-links are not the design's, and its path is written as
    the source gives it (an export that moves the file does not rewrite it; not exercised).
31. **Typst's own bibliography** (T115, C46). A `.typ` input, a fragment and a template's
    `writer-doc.with(bibliography:)` keep Typst's `#bibliography` and its citations, which do
    not take the Bibliography style's size, spaces or indent; writer renders the entries only
    for a document it emits whole (typst-dialect.md §5.6).
32. **Word's footnote separator** (T115, C49; its follow-up, 2026-11-29). Word has one separator
    per document (`footnotes.xml`), so its length is 33 % of the first section's text or column
    width; a later section with other margins, columns or orientation keeps it, where the PDF
    draws each page's from that page's column (T116 measures it). Word draws footnotes.xml's
    separator paragraphs only where settings.xml's `w:footnotePr` names the separator
    footnotes, and otherwise its own, 144 pt (2 in) long, 0.4 pt in the text colour, with the
    first note's space before kept below it (T115's Word reading). Since T115's follow-up the
    DOCX writes `w:footnotePr` naming both (docx-output.md §6.4; V19 allows that one form) and
    both separator paragraphs have `w:after` 0, since Word adds a separator's space after to the
    first note's space before (20.40 pt from the rule's centre to the first note line with
    5.5 pt after). Word's reading of writer's own build (docs/dev/docx-validation.md, "T115
    follow-up Word record", its "Confirmed" part: case-t, case-t2, t115-split and t115-foot)
    found footnotes.xml's rule on every page, a continued note's and a third page's included, in
    the separator's colour, 0.40 pt thick on Word's 0.2 pt grid, and four differences from the
    PDF. (a) **Height.** Word's border lies above the first note's space before and Typst's line
    is centred on its position, so the first note line stands 14.80 pt below Word's rule's
    centre (the model 14.69) and 14.44 below the PDF's, and Word's rule is 0.25 pt higher, plus
    0.0075 pt for each step from one note line to the next (Word's 16.0075 and 21.5075 against
    the PDF's 16.00 and 21.50), less the 0.02 by which Word's last note line stands below the
    PDF's: in Word's model 0.28 pt with eight lines (604.24 against 604.52, case-t before its
    quote took a second paragraph), 0.29 with nine (582.73 against 583.02, case-t and case-t2)
    and 0.32 with thirteen (491.20 against 491.52, t115-foot's page 2), where Word read 582.70
    and 491.10 (0.32 and 0.42 above the PDF's; the model's rows are within 0.10 of Word's).
    (b) **Length.** The rule is 151.00 pt long against 149.70 (+1.30; the PDF's 149.67) on
    every page read, its left end at the margin: the cause is not known, and a right indent
    26 twips wider is not read (`variant.py sepright`). (c) **A continued note.** Word draws
    the separator (footnote −1, its `w:after` 0) above it, not the continuation separator, and
    the note has no space before, so it stands 9.20 pt below the rule's centre (the model
    9.19), where the PDF has 14.44 (t115-split's page 2, where the model splits the note as the
    PDF does: its rule 5.23 pt below the PDF's). (d) **The page's end.** In both cases read,
    Word ends a page one body line before the model and the PDF where that line's note would
    fill the page's foot: t115-split's note splits 21/7 where the model and the PDF split it
    22/6, and t115-foot's FR1 goes to page 2 with its note, with 1.4 pt to spare in the model
    and no line grown, so that GS1 follows to page 3. Both fit a rule that keeps the reference
    paragraph's space after (Body Text's 12.65 pt) above the notes area (t115-split's 22nd
    line about 1.4 pt short, FR1 11.2 short), which is not proved (`variant.py after`, a
    reference paragraph without a space after, would tell). On Word's pages each note line
    reads within 0.15 pt of the model's notes stacked there, and 15.94 pt (t115-split) and
    21.18–21.64 pt (t115-foot) below the PDF's line of the same tag. The model follows (a) and
    (c), not (b) or (d); the harness's rows (case-t, case-t2) are within 0.3 pt.
33. **Blocks with their own spaces in a note** (T115, D33). Code, tables, callouts, display
    math, figures and design divs in a note keep their design spaces (§6.2) in place of the
    note's gap; in Word a note that follows one ending in a table starts gap − 14 twips after
    the table's separator paragraph (docx-output.md §4.8). Only paragraphs, lists and quotes
    in notes are measured (case-t, case-t2).
34. **LaTeX** keeps its own footnotes and bibliography (`\footnote`, biblatex or the
    template's): T115's notes and bibliography are the PDF's, Word's and HTML's (C56).
35. **Word's note number gap** (T115, D32). Resolved (2026-11-29, T115's follow-up). Word
    applies no character spacing on a `w:footnoteRef` run, neither after the number nor after
    each digit (T115's Word reading: the text at 13.82 against the PDF's 14.45 pt after one
    digit), nor on a character without advance (the follow-up's zero-width space). The DOCX
    therefore follows the number's run with a run holding a hair space (U+200A) with `w:spacing`
    of 0.05 em less the hair space's advance (5 twips at 10 pt in Libertinus Serif), which Word
    honours (the follow-up's reading of writer's own build: 0.44–0.46 pt after one digit and
    0.38 after two, against 0.50, with nothing drawn between; the note text 13.53 and 16.71 pt
    in against the PDF's 13.75 and 17.01, −0.23 and −0.30 with Word's systematic −0.17 in x,
    within the 0.5 pt tolerance), and `scripts/xfmt/word.py` puts it in `text_x`: the
    harness's note text rows read 13.77 against the PDF's 13.75. A family without a
    `hair_space` in `metrics.toml` (one without bundled metrics, and Aptos and Georgia, which
    lack U+200A) takes the whole 0.05 em after its hair space. Where the family lacks the
    character, Word draws it from another font, so the gap is wider by that font's hair space
    (0.070–0.125 em in macOS's Helvetica, Times New Roman, Arial and Lucida Grande; not read).
36. **Word's lines with raised runs** (T115, C44, C45). Resolved by D36 (2026-11-29) at layer
    0's sizes. Word grows a line that holds a run raised by `w:position` until the run's raise
    plus its ascent fits above the baseline: at T115's marks (8.5 pt raised 4.0, note numbers
    raised 3.5) a body line with a mark grew 1.77 pt and a note's numbered first line 2.16 (read
    +1.74..+1.94 and +2.09..+2.29), where the PDF and HTML keep the pitch; `w:noSpaceRaiseLower`
    changes nothing, and `w:vertAlign` superscript grows the line more. D36's marks, 7 pt raised
    by `[design.footnotes] raise` (3 pt in the body, 2.5 in a note), reach 9.26 and 8.76 above
    the baseline, inside the body's 9.83 and the note's 8.94, and Word grows no line with them
    (T115's follow-up: every pitch into and out of a line with a mark 30.20–30.40, as without;
    confirmed on writer's own build of case-t, case-t2, t115-split and t115-foot, whose 22
    notes and marks read the same, every first baseline 80.50 and the note pitches 21.40–21.60
    and 16.00). `scripts/xfmt/word.py` still predicts the growth (`lift`, 0 at the defaults): a
    design with a larger Footnote Reference size or raise, or a text or note size whose 0.5 pt
    rounding takes a note's number above its line, brings it back, in Word alone: by the model (not
    read in Word), 10 pt text grows each numbered note line 0.27 pt, 12 pt text 0.32, and a 9 pt
    Footnote Text 0.71 (`test_d36_at_other_sizes` in scripts/xfmt/test_word.py). On case-t that
    moves Word's rule 1.61, 1.89 and 3.84 pt. Exact em arithmetic puts note numbers 0.0015 em of the
    body over the limit (a raise of 0.25 × 0.9 = 0.225 em against 0.894 × (0.9 − 0.65) = 0.2235 em),
    and layer 0 fits only because 9.9 rounds to 10.0 pt and 7.15 to 7.0.
    T118's superscripts (D54: 7 pt raised 3 pt in the body) stay inside the line too, but Word
    also grows a line that holds a **lowered** run, below the baseline, by about what the run's
    lowering plus its descent pass the line's descent; a raised-only line does not grow. Read in
    Word (T118's record, l2): the next baseline 0.54 pt lower after a body or quote line with a
    subscript, 0.59 after a table cell's, 1.03 after Heading 1's and 0.98 after Heading 2's,
    where the PDF and HTML keep the pitch; the growth adds up, so l2's last body line sits 4.45 pt
    lower than the PDF's and a note moves to page 2. `scripts/xfmt/word.py` models it (0.52 for
    the body, 1.28 for Heading 1 and 1.15 for Heading 2); l2's nine Word rows outside tolerance
    are this exception.

37. **Furniture taller than its margin** (T116, D41). When a header's or footer's image, gap,
    lines and rule reach from its offset past the margin, Word moves the body's edge to make
    room: it starts the body below such a header and ends it, notes area included, above such a
    footer (R12 §8; T114's Word record, where p10's 9 pt `PAGE` footer, at the 720 twips of the
    time under a 1 cm margin, reached 19.8 pt over it and sent Figure 1 to page 2). The PDF and
    printed HTML keep the body where the margin puts it and draw the furniture over it (HTML's
    far margin may be negative, §9.3). `writer check` warns (`design-furniture-overflow`, §10) per
    slot and variant, from `Page::offsets` and the `Header` or `Footer` style's line height.
    Layer 0 alone never does: at half the margin the built-in number's line (8.5 pt at 1.6, 13.6
    pt) fits any bottom margin of 27.2 pt (9.6 mm) or more; under case-z's 1 cm margin its line
    box's top is at 814.12 pt against the margin's 813.54, and p10's (R12's 1.35) at 816.25, so
    neither moves a body line. `scripts/xfmt/word.py` models Word's move (C64).
38. **LaTeX's page number** (T116, C65). The sample LaTeX template keeps the article class's
    page number (`plain`: centred at the foot, the body's size, every page) and ignores
    `[design.page] header`, `footer` and their offsets; its page colour already follows
    `colors.background` (`\pagecolor`, T120).
39. **A centred list's number in Word** (T117). In a `::: center` div Word centres each item's
    number with its text, as one line (`w:jc` on the item's paragraph), where the PDF and HTML
    keep the marker in the list's indent (the PDF's at 18.14 pt from the margin) and centre the
    text alone. The items' baselines agree (20.36 / 20.35 / 20.34 pt apart); x is not compared
    for list items. Read in Word (T118's record, D53): the number stands beside the centred text,
    276.53 pt from the margin against the PDF's 86.25 and printed HTML's 85.85 (+190.3).
40. **`Header` and `Footer` paragraphs in the body, in Word** (T117, D51). A div styled
    `Header` or `Footer` takes the furniture style in Word, whose spaces are 0 and 0 (written
    for the header and footer parts, §8.5), where HTML and the PDF space its paragraphs as body
    paragraphs: two `::: Footer` paragraphs are 13.61 pt apart in Word's model against 26.25 in
    the PDF and print (W−12.64), and the next paragraph follows 12.64 pt sooner. Their size,
    colour and left alignment agree (Word's `Footer` dropped its `w:jc="center"` in T117).
41. **A keep-only div's edges in the PDF** (T117). A design div whose style sets a keep key and
    no space or box key is still a block in the PDF (`kept-block`, or a sticky block), so a
    heading or a rule at its edge gives up its space to the block's (none): a div kept together
    that starts with a `##` heading puts it 34.72 pt below the paragraph before, against 54.08 in
    Word's model, 54.06 on screen after c and 52.50 in print (W+19.36), and one that ends with a
    rule leaves 53.00 pt to the next paragraph against 62.36 (W+9.36). C74 gives a spaced div's
    space to such a block in Word; a keep-only div has none to give. Layer 0's styles set no
    keep key on a div.
42. **LaTeX's div classes** (T117). LaTeX keeps its own reading of the classes
    (`src/latex/emit/block.rs`, `div`): `center` is a `center` environment, `small` is `\small`
    (10 pt under the 11 pt class option) and `large` `\large` (12 pt), against the design's 9.5
    and 14 pt; `left` and `right` are ignored, and every class of a div applies, where the other
    formats take the first style (D49). It reads no `[design.styles]`, as exceptions 21, 34 and
    38 record for its other blocks.
43. **Other inherited text keys in Word** (T117, C69). Word inherits a div's alignment and size
    through the emitter's stack; a div style's `font`, `color`, `weight`, `italic` and
    `line_height` reach only the paragraphs written in that style, not a table, a callout, a
    quote, a list or a heading inside the div, which take them in HTML and the PDF. The
    inherited size does not reach an equation's OMML runs or a footnote mark's raise, which keep
    the body's. Layer 0's div classes set only `align` and `size`.
44. **A bordered or boxed div around a table** (T117; from T114). Word draws a style's `pBdr`,
    `shd` and padding on paragraphs only: a table in a div whose style has a border, a fill or a
    padding gets the div's indent (`w:tblInd`) and none of the box, so Word sets it as a plain
    table. The PDF boxes the table, 0.90 pt further from the text above and below it, and HTML,
    whose border and padding stop the margins collapsing, adds them too. case-y2's `framed`
    style (a 0.75 pt border on all sides, a 4 pt gap) around a table: the table's first row
    41.11 / 42.00 / 58.49 / 58.50 pt below the paragraph before (Word model / PDF / screen /
    print; W−0.89 H+16.49), and the paragraph after it 41.11 / 42.00 / 45.84 / 45.75 below the
    last row (W−0.89 H+3.84). Not decided: Word could wrap the table in a one-cell table with
    the border, and HTML could put the gap inside the box. A plain spaced div around a table
    agrees, with the table among paragraphs or at the div's start and two paragraphs after it
    (case-y2's `boxed`, every gap within 0.01 pt in Word's model).
45. **Emphasis inside italic text** (T117). Retired by T118 (C92, 2026-12-03): the PDF's
    `show emph` sets emphasis italic, so emphasis inside italic text (an italic style, or
    emphasis nested in emphasis) stays italic in all three, as HTML's `em` and Word's `w:i` set
    it. Typst's `emph` had toggled it upright. From a Markdown source the emitter writes the
    inner emphasis as `#emph[..]`, since Typst closes a bare `_` at the next one and would leave
    the inner text upright between two emphases. The number stays.
46. **Word's widow control is one switch** (T118, D59). `w:widowControl` keeps two lines at both
    ends of a page break, or none: writer writes it on when `text.widows` or `text.orphans` is 2
    and `w:val="0"` only when both are 1. With one key at 1 and the other at 2, Word keeps two
    lines on the side set to 1 too, where the PDF's `costs` and HTML's `widows` and `orphans`
    let a lone line stand there. Read in Word (T118's record, w02-widows): `w:val="0"` in
    `pPrDefault` turns it off for every paragraph that sets nothing.
47. **Inline code, links and hyphenation in Word** (T118, D60; D65). `w:suppressAutoHyphens` is
    a paragraph property, so it exempts `Source Code` but not inline code inside a hyphenated
    paragraph. Resolved for Word's own hyphenation by `w:noProof` on `Verbatim Char`, which
    T118's Word reading showed keeps inline code whole under `de-DE` (without it "Absatz" took 3
    lines and broke inside the code). A code block in Word wraps inside words (`w:wordWrap`
    off), where the PDF breaks it at spaces and after "+" (exception 3). Links take the same
    route (follow-up to T118 and T119): `w:noProof` on the `Hyperlink` style (C101), a direct
    `w:noProof` on a link's run in another character style (the author email, a cited entry;
    C102) and `w:suppressAutoHyphens` on `toc 1`–`6`, whose entries are whole paragraphs. None
    of these is read in Word yet: they rest on `Verbatim Char`'s reading and stay unread until
    the next Word record. Nor is the headings' and the contents' `w:jc` `left` under `justify`
    (D64, C104) read in a right-to-left document, where T118's record read `left` as the start
    for body paragraphs.
48. **Scripts the body font lacks** (T118). A character the design's fonts do not hold (Arabic in
    Libertinus Serif) takes each engine's fallback: the PDF Typst's (Muna among the system fonts,
    or another font Typst finds), printed HTML the browser's (Geeza Pro on macOS) and Word Times
    New Roman, since `w:rFonts`' `w:cs` names the design's font, which lacks the script, and
    writer names no complex-script font of its own. In T118's Word record Times New Roman's
    Arabic is taller: lines 13 to 21 of the ar probe's first page sit 1.7 to 4.1 pt lower than
    the PDF's, and line ends differ by up to 15.7 pt. Naming a font with the script in
    `fonts.body` (or a style's `font`) makes the three agree.
49. **LaTeX's typography** (T118, C88). The sample LaTeX template keeps the article class's
    direction, hyphenation patterns, widow and club penalties, kerning, ligatures and scripts:
    it reads no `text.hyphenate`, `widows`, `orphans`, `kerning`, `ligatures` or script key, and
    no right-to-left setup follows `lang`. It shows each author's email and id under the name
    (D57), as the other formats do.
50. **Printed HTML's page tops** (T119, C93). Chrome 158 rounds the `@page` top margin to a
    whole CSS px: 25 mm (94.488 px) to 94, so the page area starts 0.366 pt above the design's
    margin; 10 mm (37.795 px) to 38, 0.154 pt below; 40 mm (151.18 px) to 151, 0.136 pt above.
    Baselines then snap to the 0.75 pt grid, so a page top prints up to 0.74 pt high at 25 mm
    (−0.22 to +0.53 pt at 10 mm). Body text at a page top prints 0.37 pt high; a block whose
    text sits under a border, padding or rule lands further from the grid: at 25 mm, after a
    forced break, a table without a caption (its 1.5 pt rule) −0.62, a callout −0.72, a display
    equation −0.73 (read by hand: the harness has no c for an equation), the paragraph after a
    rule −0.62 (T119's b1 and b2); at the document's start or a natural page top, case-s's
    opening table and k5b's repeated head row −0.62 and k8's callout −0.72 (its print part). The
    offset is one constant per page, so it cancels in every gap. A display equation at a page top,
    natural or forced, also prints a sliver of its tallest glyph at the foot of the page before (the
    PDF puts the glyph's top at the margin, Chrome's page area starts higher; at 10 mm, where it
    starts lower, the line can still sit a grid step high); the harness sees it only as one more
    printed baseline. writer does not shift the page (C93). The forced-break rule (C94) reaches the
    block after the break or after a div that ends with it, two levels of first children (a
    table's or a listing's caption and a definition list's term among them) and each column's
    first block; a break two divs deep at a div's end, a first block three levels down, a block
    inside a flex or grid container other than `.columns`, the block after a `.no-print` one that
    follows the break, and raw HTML keep their space before.
    A forced break with nothing after it was retired by D66 (2026-12-03): writer drops it and
    warns (`page-break-trailing`; a `.typ` source's own PDF is exception 51, and a break before
    an empty contents is trailing since D68). A break inside a
    list item, a quote, a callout, a figure, a definition list, a footnote, the abstract or a
    styled div that the PDF makes a block is an error in every format (D67,
    `page-break-in-container`). The PDF stacks a `.columns` grid, which only HTML lays out side
    by side.
51. **A `.typ` source's trailing page** (follow-up to T118 and T119, C109). The
    PDF of a `.typ` source is compiled from the source itself, so writer cannot remove a strong
    `#pagebreak()`, or one with `to:`, that ends it: that PDF keeps an empty last page, where HTML,
    Word and LaTeX, built from the IR, drop the break. writer warns `page-break-trailing` and says
    to remove it. A weak break without `to:` makes no page in Typst either, so every format
    agrees there. A `#pagebreak()` inside a container fails that PDF with Typst's own error.
    A PDF-only build warns only when the frontend read the whole source (C112): a break before
    headings the IR cannot read is not trailing in that PDF.
52. **Word: a caption or a term that opens a quote or a spaced div** (follow-up to T118 and
    T119, C106). Retired by D73 (2026-12-06, C147): Word gives a quote's or a spaced div's space
    before to whatever opens it at any depth, a caption, a term, an image, a callout or display
    math included, the outermost container's where several open together, as the PDF and HTML
    drop the first block's space there (§0.3). Until then Word wrote the caption's or the term's
    own `w:before`: `W+6.60` for a caption at layer 0, and on b5's quote, whose `Table Caption` has
    30 pt before, `W+17.35`; b5 now reads 29.36 / 29.36 / 29.35 (Word / PDF / screen after c),
    and d73/t1 holds the other openings. A description's top holds too, since C158: where a
    block other than a paragraph opens it, the term's space after rises to `Definition`'s space
    before (d73/t1, pages 10 to 12). The number stays.
53. **An empty contents** (pre-existing; recorded in the follow-up to T118 and T119). Retired by D68
    (2026-12-04): a contents that lists nothing is left out of every format with the warning
    `toc-empty`, so a `:::pagebreak` before it is trailing (D66) and `{pages}` agrees; a `.typ`
    source's own PDF is exception 54. The number stays.
54. **A `.typ` source's empty contents** (D68, C112). The PDF of a `.typ` source is compiled from
    the source itself, so writer cannot remove an `outline` that lists nothing, whether `#outline()`
    or the one `writer-doc` places for `toc`: Typst prints its title, where HTML, Word and LaTeX,
    built from the IR, leave it out. So does a `:::toc` in a Markdown part such a source includes.
    writer warns `toc-empty` and says the PDF keeps the title. With both `writer-doc(toc:)` and a
    body `#outline()` (already `W-TYP-DUPLICATE-BLOCK`) the IR holds one contents, so one warning
    stands for the PDF's two titles. A `#pagebreak()` before only it, strong or weak, is trailing
    in the IR (C109), and the PDF keeps that page with the title; the warning says so ("... keeps
    a last page with only the contents title; remove it"). An `#outline(title: none)`, and a `toc`
    from `writer.toml` or front matter in a source without `writer-doc`, print nothing in that
    PDF, so every format agrees there and the warnings are those of any other source (C112).
55. **LaTeX: a page break that opens the body** (D68, C114). A `:::pagebreak` before every block
    shown, or after only an empty contents at the start, makes a blank first page in the PDF,
    printed HTML and Word. LaTeX's `\writerpagebreak`, `\clearpage`, starts no page that holds
    nothing, so the LaTeX document starts with the next block. After a title block or a contents
    that lists entries every format breaks alike.
56. **LaTeX's frames, title gap and subcaption** (D70, C119). The sample LaTeX template keeps the
    article class's look where no key reaches it, as exceptions 21, 38, 42 and 49 do for LaTeX's
    other blocks: a framed callout's bar is 3pt wide with 6pt before the text, code is framed
    with `framesep=2mm`, the subtitle stands 0.5em below the title, and a notebook panel's
    subcaption is `\small`. The template reads no `[design.code]` or `[design.callout]` frame
    and no `Subcaption` style.
57. **HTML: a container nested in its own kind below a non-last block** (D71, C127). A quote, a
    callout or a spaced div that sits inside a non-last block (a list item, say) of a container
    with the same selector keeps only its direct last child's rule. The closing chain stops at the
    outer container's non-last block, so a deeper margin gets out. Measured H+3.85: a quote in a
    non-last list item of a quote, ending in a captioned table (PDF 37.25, Word 37.26, screen
    41.10).
58. **A loose list item without a paragraph** (D73, C150). A loose list's items stand P apart in
    every format, and since C150 HTML tells a loose list by an item that holds a paragraph,
    `:is(ul,ol):has(>li>p)`, so an item that holds only a heading, code or a table stands P from
    its neighbours too. Two cases stay. (i) A loose list in which no item holds a paragraph gives
    HTML nothing to tell it by, so its items are spaced as a tight list's. (ii) The PDF sets the
    block after a heading-only item 3.14 pt lower than Word and HTML, from the bullet's line
    below the heading's (D73's probe). Measured in d71/c1 (page 11): a heading-only item before a
    code-only one, Word 35.59, PDF 38.73, screen after c 31.38 (`W−3.14 H−7.35`), and the same in a
    list whose other items hold paragraphs, 35.59 / 38.73 / 35.58 (`W−3.14 H−3.15`).
59. **HTML: an empty div that holds only empty divs** (D73, C145). A div that holds nothing and
    whose style draws nothing is no container's first or last block in any format: HTML writes it
    with nothing inside, so that `:empty` holds and the edge rules' `FIRST` and `LAST` (§8.3) pass
    over it. A div that holds only such divs is not `:empty`, so at a container's edge the next
    block keeps its margin, where the PDF and Word drop it. Measured `H+13.34` in d71/c1 (page 12):
    a heading after a `ten` div holding an empty `forty` div at a quote's top, Word 32.05, PDF
    32.04, screen after c 45.38.
60. **Word: nested spaced divs at a top** (D73, C147). Where a spaced design div opens with another
    spaced div whose first block is a plain paragraph, Word gives that paragraph the innermost
    div's space before, which `space_div` writes on the div's own paragraphs; the PDF and HTML
    stand the outermost's, as Typst drops an inner block's space above at an outer top. Every
    other block that opens nested containers takes the outermost's in Word too (`quote_top`).
    Measured in d73/t1 (page 7): a paragraph in a `forty` div in a `ten` div, Word 57.61 against
    30.25 in the PDF and on screen (`W+27.36`), and in a `ten` div in a `forty` div, 30.26
    against 57.60 (`W−27.34`).
61. **Word: an empty div that draws** (pre-existing for a fill or a border across the top or
    bottom; since C142 for a bar; recorded in D73's review). A div that holds nothing but whose
    style draws (a border across its top or bottom, a fill, or since C142 a left or right bar,
    over top or bottom padding; `design::empty_div_draws`) keeps its style in HTML and the PDF,
    which draw its box and, since C157, space it alike; Word writes no paragraph for it, so it
    draws nothing and stands no space. Measured in d71/c1 (page 12): an empty `bar` div (a 2 pt
    left border over 6 pt of padding above) between paragraphs, Word 30.26, PDF 48.90, screen
    48.89 (`W−18.64`); at cda672ac, C139 having dropped its style, no format drew it (30.26 /
    30.25 / 30.25), and before C157 HTML read 36.25. Probed, a 1 pt top border reads 30.26 /
    43.90 / 43.64 (`W−13.64`) and a fill over 6 pt of padding above as the bar.

**Colour literals that stay** (T111, T113; checked by meaning by `tests/palette_literals.rs`,
and listed with every other literal that stays in `tests/no_presentational_literals.rs`'s
allowlists, T121): the syntax theme, `assets/typst/writer-doc/writer.tmTheme`
(InspiredGitHub, one file for the three formats; T113, C16), and LaTeX's highlighting colours;
the LaTeX template's callout back colour `!5!white` and `coltitle=white` (C28); the 16 ANSI
colours (`src/notebook/ansi.rs`, `notebook.css`); HTML's dark-mode tokens and dark code theme
(exception 2); serve mode's own pages (`src/serve/`); KaTeX's `currentColor`; `currentColor` and
Word's `auto` as fallbacks for an unset colour; `white` under a callout's tint and an error
output's in the PDF when `colors.background` is unset (C124 removed `callout.typ`'s earlier box);
`src/design/resolve.rs`'s black furniture-rule fallback (for a design without `colors.accent` or `text`, which layer 0 never leaves; T116 kept it); and `template.typ`'s example
heading colour (line 36). Word's `styles.xml` names no colour since T113: the token looks come
from the theme (C18) and the callouts have no fill. Since T114 the table rules are
`[design.table] rule_color` in every format (the text's colour at layer 0; `theme.css` keeps no
table literal). Since T115 the footnote separator is `[design.footnotes] separator` in every
format (`colors.border` at layer 0; Typst's black line, Word's `auto` separator and HTML's
`<hr>` rule are gone), and neither `footnotes.xml` nor `styles.xml` names a colour the palette
holds (`tests/palette_literals.rs`).

## 1. Where `[design]` lives and how layers combine

### 1.1 Sources (lowest first)
1. The HTML theme chain's `theme.toml` files, parent first (`extends`, html-output.md §3.3): a
   `[design]` table in each manifest. The theme is the natural home of a design, and the only
   source that ships with a theme.
2. The project `writer.toml` `[design]` table (config.md §2).
3. Document front matter `design:` (a map; config.md §3's "override the same `writer.toml` tables"
   row gains `design:`). Notebook metadata follows the same route (`metadata.writer.design`).
   **Decision:** front matter may override the design, key by key, like every other table; the
   §11 letter does not need it, but a per-document margin or style tweak must not require a
   second theme.

CLI flags do not set design keys (no new flags). `#show: writer-doc.with(..)` arguments of a
native Typst document are not a design source either (§6.6).

> **Contract change (coordinator, 2026-11-22; T105, R13 §4.1–§4.3):** writer's built-in design
> is **layer 0**, below source 1. T105 left `APPLIED` (below) empty; T108 (2026-11-23) applies
> `TEXT | FONTS | COLORS | PAGE`, so every document's design is declared (§0.2). Layer 0's
> `page.paper` gives way to `[pdf] paper` when no source above it sets `page.paper`
> (`pipeline::follow_pdf_paper`; `defaults::follow_pdf_paper` since D72, which follows a
> non-empty `[pdf] paper` only, empty by default), in every backend. Layer 0's `fonts.heading`
> is its body font: when a source sets `fonts.body` and no source above layer 0 sets
> `fonts.heading`, `merge` makes the heading font that body font, with its origin (R13 §2.1, row
> 0.1, the PDF's behaviour before T108); the package's `design-value` does the same for a
> `design:` dictionary.
>
> - **Layer 0.** `src/design/defaults/<domain>.toml` (text, fonts, colors, page, styles, lists,
>   table, code, callout, image, footnotes, links, title_block, caption), compiled into the binary, together form one
>   `[design]` table with R13 §4.3's proposed values. Keys whose default is "none" stay unset:
>   `page.columns`, `page.background`, `page.header`, `table.header_fill` and style frames.
>   `with_design_layers` pushes layer 0 first; `merge` records `Origin::Builtin` for its keys.
>   A built-in style takes the spelling of a user style with the same normalised name (§8.1), so
>   `[design.styles.heading-1]` adds to the built-in `Heading 1` instead of colliding with it.
> - **Schema additions (R13 §4.2).** `text.hyphenate`, `widows`, `orphans` (lines, 1 or 2
>   since T118, D59), `kerning`, `ligatures`, `measure` (Length) and `screen_scale` (a
>   number > 0); T118 adds `text.script_size`, `superscript_raise` and `subscript_lower` (D54);
>   `fonts.math`; `colors.border`, `code_bg`, `highlight` and `error`, which are colour tokens
>   too, and `colors.callout = { note, tip, important, warning, caution, other }`; the style keys
>   `case` (`"upper"` or `"smallcaps"`), `letter_spacing` (signed Length), `indent` (a Length
>   for both sides or `{ left, right }`; T115 adds `first_line` and `hanging` (C47)),
>   `border` (`{ side, width, color, gap }`, side `top`, `bottom`, `left`, `right` or `all`,
>   the default), `fill` (Color) and `padding` (like
>   `margin`); and the element tables `[design.lists]` (`tight_spacing`, `indent`, `marker_gap`,
>   `bullets`), `[design.table]` (`rules = { outer, header }`, `rule_color`, `inset_x`,
>   `header_weight`, `header_fill`, `width` = `"full"` or `"content"`; T114 adds
>   `space_before` and `space_after` (C31)), `[design.code]`
>   (`background`, `padding`, whose em is of the `Source Code` style's size (T113, C12),
>   `radius`, `line_height`, `theme` = `"none"` or a built-in theme name (§0.4, T113)),
>   `[design.callout]` (`border_width`, `fill` = a tint from 0 to 1, `padding`, `radius`),
>   `[design.image]` (`dpi`), `[design.footnotes]` (`separator = { length = "<n>%", width, color }`, `gap`,
>   `clearance`; read since T115, §2.2; `raise` since its follow-up, D36) and `[design.links]` (`underline`, `print_url`); T109 adds `[design.title_block]`
>   and T110 `[design.caption]` (§2.2). `merge` validates and resolves
>   them; no backend reads them before its domain task (§0.4). §3.3 leaves each of them out
>   while it is unset, so the JSON of every design that does not set them is unchanged.
> - **em lengths.** Every Length (§2.1) also takes `em`: inside a style, of the style's resolved
>   size (a style's own `size` is of `text.size`); everywhere else, of `text.size`; where no
>   layer sets `text.size`, of layer 0's 11 pt. `text.size` itself rejects em. Signed lengths
>   (`frame.offset`, `letter_spacing`) take em too. Font sizes (`text.size`, a style's `size`,
>   a furniture line's `size`) are rounded to the nearest 0.5 pt, and a positive size to at
>   least 0.5 pt, for every backend (R13 D19, T108), since Word holds sizes in half points.
> - **Groups and `APPLIED`.** Each leaf of layer 0 belongs to one key group, one bit of
>   `Domains` each: `TEXT`, `FONTS`, `COLORS`, `PAGE` (T108), `HEADINGS` (T109), `CAPTIONS`,
>   `IMAGES` (T110), `PALETTE`, `LINKS` (T111), `LISTS`, `QUOTES` (T112), `CODE`, `CALLOUTS`,
>   `MATH_FONT` (T113), `TABLES` (T114), `FOOTNOTES` (T115), `PAGE_NUMBERS` (T116),
>   `DIV_CLASSES` (T117) and `TYPOGRAPHY` (T118). `APPLIED: Domains` lists the groups whose
>   built-in values the backends see: T105 left it empty, T108 sets `TEXT | FONTS | COLORS |
>   PAGE`, T109 adds `HEADINGS` (the headings, the title block, the abstract and the
>   contents), T110 `CAPTIONS | IMAGES` (captions, the space around figures and image
>   sizing; D70 added the `Subcaption` style to `CAPTIONS`), T111 `PALETTE | LINKS` (the colour tokens `code_bg`, `highlight`, `error`
>   and `callout`, and `[design.links]`; T109 put `colors.border` in `COLORS` for the title
>   rule), T112 `LISTS | QUOTES` (`[design.lists]`, and the styles `Block Text`,
>   `Horizontal Rule`, `Definition Term` and `Definition`) and T113 `CODE | CALLOUTS |
>   MATH_FONT` (`[design.code]`, `[design.callout]` and `fonts.math`, and the styles `Source
>   Code`, `Verbatim Char`, `Cell Prompt`, `Callout`, `Callout Title` and `Equation`), T114
>   `TABLES` (`[design.table]` and the `Compact` style of table cells), T115 `FOOTNOTES`
>   (`[design.footnotes]` and the styles `Footnote Text`, `Footnote Reference` and
>   `Bibliography`), T116 `PAGE_NUMBERS`, T117 `DIV_CLASSES` and T118 `TYPOGRAPHY` (the
>   `text` keys `hyphenate` to `subscript_lower`), which leaves `APPLIED` equal to
>   `Domains::ALL`. Some
>   groups' values name another group's colour tokens (`Domains::needs`); a test keeps
>   `APPLIED` closed under them.
> - **The view and two flags.** The design the pipeline resolves is the view
>   `Design::view(APPLIED)`: layer 0 cut to the applied groups, under sources 1–3. Its
>   `declared` is true when the view's merged table has a key; the backends,
>   `src/typst/world.rs`, `src/assets/export.rs` and `to_json` read it. `user_declared` is true
>   when a source above layer 0 has a key; `writer check` reads it (`src/check/design.rs`,
>   `src/check/targets.rs`), and it is not part of §3.3. `writer check` also leaves a leaf that
>   only layer 0 sets out of its findings: such a style is never unused, such a value never
>   shadowed by a Word reference document. While `APPLIED` is empty the view
>   equals the design merged without layer 0, `declared` included. The design also records the
>   layer of each leaf (`Design::origins`, `Design::is_builtin`), which HTML needs from T108 to
>   write the built-in rules before the theme and the user's after it (R13 D16), and keeps the
>   sources above layer 0, so `Design::view` can merge them over any set of groups.
> - **Ejection** (§4.2) writes the merged table of sources 1–3 only, never layer 0's keys.
> - **`writer dump <INPUT> --design --defaults`** (§4.1; cli.md `dump`) prints `{"design": …,
>   "origins": …}`: the §3.3 JSON of the view with every group applied, and the merged
>   `[design]` table's shape with each leaf naming its layer (`builtin`, `theme <file>`,
>   `project <file>` or `front matter`). `--design` alone prints what it printed before.

### 1.2 Merge
Each source is read as a JSON object (`toml::Table` → `serde_json::Map`, the way `[vars]` is read).
Path-valued keys (§1.3) are absolutised **per source before merging**, exactly as config.md §3's
2026-10-26 note does for templates. Sources are then deep-merged in order with the `[vars]` rule
(html-output.md §3.3, `Theme::vars()`): tables merge key by key, the later source wins for a scalar
or a list (lists **replace**: a child theme that sets `fonts.body.files` replaces the parent's file
list, and `lines` of a furniture table replaces the parent's lines). A key set to TOML's absent is
not expressible; to *unset* a parent's furniture slot set it to an empty table (`[design.page.footer]`
alone), which declares an empty slot (§9.1). Layer 0's slots are the exception to the deep merge
(T116, D38): a non-empty slot or variant from any layer above layer 0 replaces layer 0's slot whole
(`clear_furniture` in `src/design/merge.rs`), while a slot that a theme sets and a child theme or
the document sets again still merges key by key. The merged map is validated and resolved once (§3);
an error names the key path (`design.text.size`) and, for theme sources, the file and line
(`ThemeManifest::line_of_key`).

### 1.3 Paths
`fonts.<role>.files[]`, `page.{header,footer}[.first|.rest].image` (or `.image.src`) and
`page.background.image` (or `.image.src`) are paths.
They resolve against the directory of the file that declares them: the theme directory for a
`theme.toml`, the directory of `writer.toml`, the document's directory for front matter. A theme
path must stay inside the theme directory (`theme-link-outside`, html-output.md §8); the built-in
theme never declares paths. Every resolved path is a build input (§12).

### 1.4 The theme is read for every target
Today only the HTML target resolves the theme. With `[design]` the theme chain's **manifests** are
read whenever a design may exist, for every target: `pipeline::resolve_design(prepared, opts)` (new
in `src/pipeline/mod.rs`, T80) resolves `[html] theme` with `resolve_theme`'s roots, reads the
chain's manifests and merges §1.1. When the theme cannot be resolved and `html` is **not** among the
requested targets, the failure is the warning `design-theme-unavailable` and the design is merged
from `writer.toml` and front matter alone; with `html` among the targets the existing theme error
stands. Templates, styles and scripts of the theme are not loaded for non-HTML targets. The result
is `Prepared.design: Design` (`Design::default()` when nothing is declared), computed in `prepare`
after `merge_front_matter` and before `resolve`, so emitters, the World, `check` and `dump` share it.

## 2. Schema

### 2.1 Value types
| type | TOML | parsed to | rules |
|---|---|---|---|
| Length | string `"<number><unit>"`, units `pt`, `mm`, `cm`, `in` | `Pt(f64)` points: 1 in = 72 pt, 1 mm = 72/25.4 pt, 1 cm = 10 mm | non-negative; a bare number or an unknown unit is an error: `design.text.size: expected a length with a unit such as "11pt" or "22mm"` |
| LineHeight | number (multiple of the font size) or Length (exact) | `LineHeight::Multiple(f64)` / `Exact(Pt)` | a multiple is > 0 |
| Color | string `#rgb` or `#rrggbb` (any case), or a colour token name `text`, `accent`, `muted`, `link`, `background`, `border`, `code_bg`, `highlight` or `error` (`parse::TOKENS`) | `Color([u8; 3])`, printed `#rrggbb` lower-case | a token name refers to `[design.colors]`; naming an unset token is an error. CSS colour names are not accepted (DOCX needs hex) |
| Weight | `"normal"` (400), `"medium"` (500), `"semibold"` (600), `"bold"` (700), or an integer 100–900 in steps of 100 | `Weight(u16)` | DOCX: the face Typst would select among the family's readable faces, named by its legacy family with its own `w:b` and `w:i` (§7.4 "Faces", T117); bold iff ≥ 600 when no file of the family is readable (§8.5) |
| Align | `"left"`, `"center"`, `"right"`, `"justify"` | `Align` | `justify` is rejected inside furniture |
| Paper | a Typst paper name (`"a4"`, `"us-letter"`, …, config.md `[pdf] paper`), in lowercase | `String` | passed through to Typst; HTML, DOCX and LaTeX size the page by Typst's paper of that name (`design::paper`, D70, C123); a name Typst's `page(paper:)` does not take, `"A4"` included, is the error `design-paper-unknown` in `check` and in every build (§10; D72, C132); HTML names the common sizes in `@page` (§5.3) |
| FontRef | `"body"`, `"heading"`, `"mono"` or any other string (a family name) | `FontRef` | a role name takes that role's family when set, else the backend default |

Length conversions used by the backends (rounded half away from zero): CSS/Typst `<n>pt` with at
most three decimals and trailing zeros trimmed; DOCX twips = `pt × 20`, half-points = `pt × 2`,
eighths of a point (`w:pBdr` `w:sz`) = `pt × 8`, EMU = `pt × 12700`.

### 2.2 `[design]` with every key, type, unit and default
```toml
[design]                       # every key's default is layer 0's (src/design/defaults/, §0.4; the guide's
                               # built-in-design.md lists the values); the "default unset" notes below
                               # describe a design built without layer 0

[design.fonts]                 # each role: a family string, or { family = "…", files = ["…"] }
body    = { family = "Source Sans 3",       # string; default unset (HTML: theme CSS; PDF: Libertinus Serif; DOCX: Calibri)
            files  = ["assets/fonts/SourceSans3-Regular.ttf"] }   # paths (§1.3); default []; see §4.3 for what each backend does with them
heading = "Source Sans 3"      # same shape; default unset (HTML: theme; PDF: the body font; DOCX: built-in heading fonts)
mono    = "Source Code Pro"    # same shape; default unset (HTML: theme; PDF: DejaVu Sans Mono; DOCX: Consolas)
math    = "New Computer Modern Math"   # same shape; layer 0's value shown (T113, R13 §3.4 M7): the PDF's and the
                               # equation images' math font, MathML's first family and embedded file (D28), Word's m:mathFont

[design.text]
size              = "11pt"     # Length; default unset (HTML: theme; PDF 11pt; DOCX 11pt)
line_height       = 1.35       # LineHeight; default unset (HTML: theme; PDF: leading 0.65em; DOCX: the asset's line 264, 1.1 Calibri single lines)
paragraph_spacing = "3.6mm"    # Length between paragraphs; default unset (HTML: theme; PDF: par spacing 1.2em; DOCX: 0)
justify           = false      # bool; default unset (HTML: theme, i.e. off; PDF: true; DOCX: off)
# The typography keys (TYPOGRAPHY, T118); layer 0's values shown, written explicitly in every format:
hyphenate         = false      # bool, independent of justify (D60); when true every text but code hyphenates
widows            = 2          # 1 or 2 lines (D59): 2 keeps a paragraph's last two lines together at a
orphans           = 2          # page's top, orphans its first two at a page's foot; 1 lets a lone line stand;
                               # any other number is an error; Word has one switch for both (exception 46)
kerning           = true       # bool: the font's kerning pairs
ligatures         = true       # bool: the font's standard ligatures
script_size       = "0.65em"   # Length; em of the text a superscript or subscript sits in (D54)
superscript_raise = "0.25em"   # Length; em of the surrounding text; each value rounded half up to 0.5 pt:
subscript_lower   = "0.15em"   # 7 pt, +3 / -1.5 pt in 11 pt body text; never Word's w:vertAlign
# HTML on screen only (R13 §4.2, D8); optional, as every key:
measure           = "42em"     # Length: the longest screen line (`--w-measure`)
screen_scale      = 1.0909     # number > 0: the screen's text size over the printed one, 12/11 at layer 0

[design.colors]                # Color each; layer 0 sets every one (unset without it: HTML theme tokens; PDF, DOCX black text)
text       = "#242424"         # body text
accent     = "#a96d4b"         # rules in furniture, HTML --w-accent
muted      = "#575757"         # HTML --w-muted; the `Footer` style's colour at layer 0, so the footer's (§9.1, D70)
link       = "#a96d4b"         # links and resolved references (T111, D20): HTML --w-link; PDF `show link`, `show ref`; DOCX Hyperlink style
background = "#ffffff"         # HTML --w-bg, and the printed page's fill; PDF page fill; DOCX: a page-sized picture behind
                               # each page unless white (T116, C61; §9.6)
border     = "#c8c9c3"         # HTML --w-border (T109); DOCX Block Text, Horizontal Rule and Cell Output borders (T111); PDF Block Text and Horizontal Rule (T112)
code_bg    = "#f2f1ec"         # T111: HTML --w-code-bg; code blocks' and inline code's fill in every format (T113)
highlight  = "#fff0b3"         # T111: highlighted code lines and inline highlights (HTML --w-code-highlight)
error      = "#cc0000"         # T111: unresolved references and citations (D21), HTML --w-error
callout    = { note = "#326b9a", tip = "#2c7758", important = "#7954a1",
               warning = "#946118", caution = "#b24438", other = "#5c626d" }
                               # T111: callout edges in every format (HTML --w-callout-<kind>, LaTeX
                               # writercallout<kind>); the values shown here and for the four keys above are layer 0's

[design.page]
paper         = "a4"           # Paper; unset above layer 0 → a non-empty `[pdf] paper` (default "": none), in every backend (T108, D72)
margin        = { top = "50mm", right = "22mm", bottom = "38mm", left = "22mm" }
                               # one Length (all sides) or a table of optional sides; an unset side is the layer below's,
                               # 25mm at layer 0 (T108)
header_offset = "17mm"         # Length from the top edge to the top of the header furniture's first line box; default unset:
                               # half the top margin in every backend (T116, D37; `Page::offsets`)
footer_offset = "10mm"         # Length from the bottom edge to the bottom of the footer furniture's last line box; default
                               # unset: half the bottom margin in every backend (T116, D37)
print         = "margin-boxes" # HTML print furniture mode: "margin-boxes" (default) | "fixed" (§9.3); a slot only layer 0
                               # sets prints as margin boxes in either mode (T116)
columns       = 2              # column count 1–16, or { count = 2, gap = Length, start = "body" | "after-rule" }; default unset:
                               # one column. Word only (§7.5): gap default 0.5in (`COLUMN_GAP`, D70, C122); start "body" (default) = after the title block,
                               # "after-rule" = after the body's first top-level `---`. HTML and PDF do not apply it

[design.page.background]       # one image behind everything on the page (§9.6); default none; an empty table removes an inherited one
image = { src = "assets/cover.jpg", fit = "cover", align = "center" }
                               # path, or { src = "…", fit = "cover" | "contain" | "stretch", align = "<keywords>" }; `src` required
                               # fit default "cover"; align default "center": one or two of top, bottom, left, right, center
pages = "first"                # "first" (default): page 1 only, the cover case | "all": every page

[design.page.header]           # a furniture table (§9.1); layer 0 sets none; above layer 0 a non-empty table replaces
                               # layer 0's slot whole (T116, D38) and an empty one removes the slot
image       = "assets/logo.png"            # path, or { src = "…", width = Length, align = Align, gap = Length }; default none
                               # gap: space between the image and the lines; default text.paragraph_spacing, which layer 0
                               # sets — §9.1
lines       = ["Generative Biology Institute"]   # strings, or { text = "…", weight, italic, size, color }; default []
                               # placeholders: {page}, {pages}, {title}, {subtitle}, {author}, {date}, {meta.KEY} (§9.2)
right_lines = []               # lines set flush right beside `lines` (§9.1); default []
rule        = false            # bool, or { position = "above" | "below", color = Color, width = Length }
                               # true = accent colour, "0.5pt", below for headers, above for footers
align       = "center"         # Align without "justify"; default: header "center", footer "left"
size        = "11pt"           # Length; default: the `Header` (header) or `Footer` (footer) style's size (§3.2, D70)
color       = "accent"         # Color; default: the `Header` or `Footer` style's colour (§3.2, D70)
weight      = "semibold"       # Weight; default normal
italic      = false            # default false
[design.page.header.first]     # the same keys: page 1 only; absent → page 1 uses the table above
[design.page.header.rest]      # the same keys: pages 2…; absent → they use the table above
[design.page.footer]           # same shape as header, with .first / .rest; layer 0: lines = ["{page}"], align = "center",
                               # on every page (T116, D6), in the `Footer` style's 0.75em and muted (D70); replaced and
                               # removed as the header
[design.page.footer.first]
[design.page.footer.rest]

[design.styles.Recipient]      # one table per named style; the key is the style name (§8.1)
font           = "body"        # FontRef; default unset (inherits)
size           = "11pt"        # Length; default unset
line_height    = 1.2           # LineHeight; default unset
color          = "text"        # Color; default unset
weight         = "normal"      # Weight; default unset
italic         = false         # default unset
align          = "left"        # Align; default unset
space_before   = "0mm"         # Length; default unset
space_after    = "6mm"         # Length; default unset
keep_together  = true          # bool; default unset (false)
keep_with_next = false         # bool; default unset (false)
frame          = { width = "16mm", align = "right", gap = "6mm", anchor = "title", offset = "-8mm" }
                               # DOCX only (§8.6); default unset (no frame). width, gap: Length,
                               # default unset; align: left|center|right, default left; anchor:
                               # div|title, default div; offset: signed Length, default 0
case           = "upper"       # upper|smallcaps; default unset (the text as written). T105, drawn by T109
letter_spacing = "0.08em"      # signed Length; default unset
indent         = { left = "3.5em", right = "3.5em" }
                               # a Length for both sides, or { left, right, first_line,
                               # hanging } (C47, T115): first_line indents a paragraph's
                               # first line, hanging its later lines past left; at most
                               # one of the two above zero; default unset
border         = { side = "bottom", width = "0.75pt", color = "border", gap = "4pt" }
                               # side: top|bottom|left|right|all, default all; width: Length,
                               # default 0.75pt; color: Color, default the text's; gap: Length
                               # between the border and the text, default 0
fill           = "code_bg"     # Color behind the paragraphs; default unset
padding        = { top = "4pt", bottom = "4pt" }
                               # like page.margin: space inside the border and fill; default unset

[design.title_block]           # what no style key reaches in the title block (§8.7, §8.8; T109); layer 0's values shown
name_weight       = "bold"     # Weight of each author's name; the rest of the Author line keeps Author's
affiliation_size  = "0.9em"    # Length of an author's affiliation and email lines (em of text.size)
affiliation_color = "muted"    # Color of those lines
rule_width        = "0.75pt"   # Length of the rule that closes the block; "0pt" draws none
rule_color        = "border"   # Color of the rule
rule_gap          = "2em"      # Length between the block's last line and the rule
space_after       = "2.5em"    # Length between the rule and what follows (the abstract, the contents or the body)

[design.caption]               # the caption's label "Figure 1:", which no style key reaches (§8.5, §8.7, §8.8; T110); layer 0's value shown
label_weight = "bold"          # Weight of the label and the separator's head; the caption's text keeps its style's

[design.image]                 # images that set neither a width nor a height (§4.5; T110); layer 0's value shown
dpi = 96.0                     # pixels per inch of a raster without a density of its own (PNG pHYs, JPEG JFIF); a number > 0

[design.links]                 # links and cross-references (§0.4; T111, R13 D11, D20, D21); layer 0's values shown
underline = true               # bool: a solid, continuous line at the font's own thickness and position under links,
                               # resolved references and unresolved ones in Word, HTML and the PDF; LaTeX takes colours only
print_url = false              # bool: printed HTML appends an external link's URL after its text

[design.lists]                 # lists (§0.4; T112, R13 §3.4 M4 and M11, D17, D24, C1); layer 0's values shown
tight_spacing = "0.25em"       # Length: between a tight list's items, and above a nested list or other block under an item's text
indent        = "2.75em"       # Length: from the text a list belongs to, to its items' text; every level, bulleted or numbered
marker_gap    = "0.75em"       # Length: from a marker's right edge (the marker right-aligned) to the item's text
bullets       = ["•", "◦", "‣"] # non-empty list of strings: the bullets by depth, repeating, in the body font

[design.code]                  # code blocks and a notebook cell's input and outputs (§0.4; T113, C12, C16); layer 0's values shown
background  = "code_bg"        # Color of the box and of inline code
padding     = { top = "1em", right = "1em", bottom = "1em", left = "1em" }
                               # like page.margin; em of the `Source Code` style's resolved size (9.5 pt at layer 0), not
                               # text.size (C12): the box's space around the text, on each side
radius      = "0.25em"         # Length (em of text.size): the box's corners in HTML and the PDF; Word's are square (C14)
line_height = 1.5              # LineHeight of a code line when `Source Code` sets none
theme       = "InspiredGitHub" # "InspiredGitHub" (writer.tmTheme, every format), "none" (no token colours) or another of
                               # two-face's theme names (HTML and Word; exception 16); others are errors

[design.callout]               # the callout's box (§0.4; T113, C21, C24, D26); layer 0's values shown; the kind colours are colors.callout
border_width = "0.25em"        # Length (em of text.size): the bar on the left, in the kind's colour; "0pt" draws none
fill         = 0.0             # number from 0 to 1: a tint of the kind's colour over colors.background; 0 = no fill
padding      = { top = "0.85em", right = "1.15em", bottom = "0.85em", left = "1.15em" }
                               # like page.margin (em of text.size): between the bar and the text, and above and below it
radius       = "0pt"           # Length: the box's corners in HTML and the PDF; Word's are square

[design.table]                 # tables (§0.4; T114, R13 M10, D9, D30, D31, C31-C37); layer 0's values shown
rules         = { outer = "1.5pt", header = "0.75pt" }
                               # Lengths: the rules above and below the table, and under its (last) head row; no others
rule_color    = "text"         # Color of the three rules
inset_x       = "0.65em"       # Length (em of text.size): a cell's text from its column's edges, left and right; the y
                               # inset is the `Compact` style's space_before and space_after (0.5em each at layer 0)
header_weight = "bold"         # Weight of every head row and of header cells in the body (D31)
header_fill   = "#rrggbb"      # Color behind the head rows; unset at layer 0 (no fill)
width         = "full"         # "full": the text width, columns shared by content where the source gives no widths
                               # (D30); "content": as wide as the content; given column widths are kept either way
space_before  = "1.5em"        # Length (em of text.size): above a table that no caption heads; a captioned table takes
space_after   = "1.5em"        # Figure's spaces (T110). Not a [design.styles.Table] entry: Word's table style is "Table"

[design.footnotes]             # notes at the page foot, and HTML's endnotes (§0.4; T115, R13 M12, D33, C48, C49, C51); layer 0's values shown
separator = { length = "33%", width = "0.5pt", color = "border" }
                               # the rule above the notes: length a percentage of the text (column) width, from the
                               # left; width a Length; color a Color (a token name or #rrggbb); "0pt" draws none
gap       = "0.5em"            # Length (em of text.size): the separator to the first note's line box, two notes'
                               # line boxes, and a note's paragraphs, lists and quotes (D33)
clearance = "1em"              # Length (em of text.size): the body's last line box to the separator's stroke
raise     = "0.25em"           # Length, not below zero (em of the text the mark sits in): how far a mark and a
                               # note's own number rise above their line, rounded to 0.5 pt: 3 pt in 11 pt text,
                               # 2.5 pt in a 10 pt note or caption (D36, 2026-11-29)
                               # The note's size and first-line indent are `Footnote Text`'s (0.9em, 1em of its
                               # size: the number's indent, D32), the marks' `Footnote Reference`'s (0.65em, D36)
```
`first`/`rest` tables must not contain `first`/`rest` themselves (`design.page.header.first.rest:
unknown key`). Unknown keys anywhere are errors with the usual hint (§4.4). Furniture `size`,
`color`, `weight`, `italic` are the defaults for that table's lines; a line table overrides them.

### 2.3 Rust shape (`src/design/mod.rs`, T80; new module, owned by T80 → T85 adds `style_for` callers)
```rust
/// The TOML as written (after §1.2 merging), validated with serde.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DesignSpec {
    pub fonts: FontsSpec, pub text: TextSpec, pub colors: ColorsSpec,
    pub page: PageSpec, pub styles: BTreeMap<String, StyleSpec>,
}
// FontsSpec { body, heading, mono: Option<FontSpec> }, FontSpec = untagged String | { family, files }
// TextSpec, ColorsSpec, PageSpec { paper, margin: Option<MarginSpec>, header_offset, footer_offset,
// print: Option<PrintMode>, columns: Option<ColumnsSpec>, background: Option<BackgroundSpec>,
// header, footer: Option<FurnitureSpec> }, ColumnsSpec = untagged u8 | { count: Option<u8>, gap, start: Option<ColumnStart> },
// MarginSpec = untagged String | sides table,
// BackgroundSpec { image: Option<BackgroundImageSpec>, pages: Option<BackgroundPages> },
// BackgroundImageSpec = untagged String | { src, fit: Option<Fit>, align: Option<String> },
// FurnitureSpec { image: Option<ImageSpec>, lines, right_lines: Vec<LineSpec>, rule: Option<RuleSpec>,
// align, size, color, weight, italic, first, rest: Option<Box<FurnitureSpec>> }, StyleSpec { … §2.2,
// frame: Option<FrameSpec> }, FrameSpec { width, align, gap: Option<String>, anchor: Option<FrameAnchor>, offset: Option<String> }.
// Every struct `#[serde(default, deny_unknown_fields)]`; scalar strings stay strings here.

/// Resolved, in points; what every backend reads. `Default` = nothing declared.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Design {
    pub declared: bool,
    pub fonts: Fonts, pub text: Text, pub colors: Colors, pub page: Page,
    pub styles: BTreeMap<String, Style>,          // key = the declared name, §8.1
}
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize)] pub struct Pt(pub f64);
#[derive(Debug, Clone, Copy, PartialEq, Serialize)] pub enum LineHeight { Multiple(f64), Exact(Pt) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Color(pub [u8; 3]);   // Serialize as "#rrggbb"
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)] pub struct Weight(pub u16);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)] #[serde(rename_all = "lowercase")]
pub enum Align { Left, Center, Right, Justify }
#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Font { pub family: String, pub files: Vec<PathBuf> }
#[derive(Debug, Clone, Default, PartialEq, Serialize)] pub struct Fonts { pub body: Option<Font>, pub heading: Option<Font>, pub mono: Option<Font> }
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Text { pub size: Option<Pt>, pub line_height: Option<LineHeight>, pub paragraph_spacing: Option<Pt>, pub justify: Option<bool> }
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Colors { pub text: Option<Color>, pub accent: Option<Color>, pub muted: Option<Color>, pub link: Option<Color>, pub background: Option<Color> }
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Page {
    pub paper: Option<String>, pub margin: Margin,
    pub header_offset: Option<Pt>, pub footer_offset: Option<Pt>, pub print: PrintMode,
    pub columns: Option<Columns>,                                // None = one column (§7.5)
    pub background: Option<Background>,                          // None = no page background (§9.6)
    pub header: Option<Slot>, pub footer: Option<Slot>,          // None = slot not declared (built-in furniture stays)
}
#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Background { pub image: BackgroundImage, pub pages: BackgroundPages }
#[derive(Debug, Clone, PartialEq, Serialize)] pub struct BackgroundImage { pub path: PathBuf, pub fit: Fit, pub align: BackgroundAlign }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "lowercase")] pub enum Fit { #[default] Cover, Contain, Stretch }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "lowercase")] pub enum BackgroundPages { #[default] First, All }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)] pub struct BackgroundAlign { pub horizontal: Align, pub vertical: VerticalAlign }   // default center/center; Justify is rejected
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)] #[serde(rename_all = "lowercase")] pub enum VerticalAlign { Top, #[default] Center, Bottom }
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)] pub struct Margin { pub top: Option<Pt>, pub right: Option<Pt>, pub bottom: Option<Pt>, pub left: Option<Pt> }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)] #[serde(rename_all = "kebab-case")] pub enum PrintMode { #[default] MarginBoxes, Fixed }
#[derive(Debug, Clone, Copy, PartialEq, Serialize)] pub struct Columns { pub count: u8, pub gap: Option<Pt>, pub start: ColumnStart }   // a bare count: gap None, start Body
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "kebab-case")] pub enum ColumnStart { #[default] Body, AfterRule }
/// Resolved per page class: `first` = the `first` table else the base table; `rest` likewise.
/// `None` = that page class shows nothing (an empty slot).
#[derive(Debug, Clone, Default, PartialEq, Serialize)] pub struct Slot { pub first: Option<Furniture>, pub rest: Option<Furniture> }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Furniture {
    pub image: Option<FurnitureImage>, pub lines: Vec<Line>, pub right_lines: Vec<Line>, pub rule: Option<Rule>,
    pub align: Align, pub size: Option<Pt>, pub color: Option<Color>, pub weight: Weight, pub italic: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize)] pub struct FurnitureImage { pub path: PathBuf, pub width: Option<Pt>, pub align: Option<Align>, pub gap: Option<Pt> }
#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Line { pub text: String, pub weight: Option<Weight>, pub italic: Option<bool>, pub size: Option<Pt>, pub color: Option<Color> }
#[derive(Debug, Clone, Copy, PartialEq, Serialize)] pub struct Rule { pub position: RulePosition, pub color: Color, pub width: Pt }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)] #[serde(rename_all = "lowercase")] pub enum RulePosition { Above, Below }
#[derive(Debug, Clone, PartialEq, Serialize)] pub enum FontRef { Body, Heading, Mono, Family(String) }
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Style {
    pub font: Option<FontRef>, pub size: Option<Pt>, pub line_height: Option<LineHeight>, pub color: Option<Color>,
    pub weight: Option<Weight>, pub italic: Option<bool>, pub align: Option<Align>,
    pub space_before: Option<Pt>, pub space_after: Option<Pt>, pub keep_together: bool, pub keep_with_next: bool,
    pub frame: Option<Frame>,                                     // DOCX only, §8.6
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Frame { pub width: Option<Pt>, pub align: Align, pub gap: Option<Pt>, pub anchor: FrameAnchor, pub offset: Pt }   // align never Justify
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "lowercase")] pub enum FrameAnchor { #[default] Div, Title }

/// One source of §1.1: its `[design]` map and the directory its paths resolve against.
pub struct Layer<'a> { pub table: serde_json::Map<String, serde_json::Value>, pub base_dir: &'a Path, pub origin: Origin }
pub enum Origin { Theme { file: PathBuf }, ProjectFile(PathBuf), FrontMatter }
/// §1.2–1.3: absolutise paths per layer, deep-merge (lists replace), deserialize `DesignSpec`, resolve §3.
pub fn merge(layers: &[Layer<'_>]) -> Result<Design>;
pub fn parse_length(text: &str) -> Result<Pt>;           // pub for tests and `check`
pub fn parse_color(text: &str, colors: &Colors) -> Result<Color>;
/// §8.1: lower-case, keep only ASCII letters and digits.
pub fn normalise_style_key(name: &str) -> String;
/// §8.2: the declared style name a div's attributes select, if any.
pub fn style_for<'a>(design: &'a Design, attrs: &Attrs) -> Option<&'a str>;
/// §9.2: split a furniture line at `{page}` / `{pages}`.
pub fn segments(text: &str) -> Vec<Segment>;             // enum Segment { Text(String), Page, Pages }
impl Design {
    pub fn to_json(&self, paths: PathMode) -> serde_json::Value;   // §3.3; PathMode::{Real, Virtual(&AssetRegistry)}
    pub fn referenced_files(&self) -> Vec<PathBuf>;                 // font files and furniture images, sorted, deduplicated
    pub fn font_for(&self, role: &FontRef) -> Option<&Font>;       // Family(_) → None
}
```
Serde lives on `DesignSpec`; `Design` is built by hand so error messages name key paths. `Config`
gains `pub design: serde_json::Map<String, serde_json::Value>` (config.md §4; `#[serde(default)]`,
the raw `[design]` table of `writer.toml`, with front matter `design:` deep-merged into it by
`merge_front_matter`); `ThemeManifest` gains `pub design: serde_json::Map<String, serde_json::Value>`
(html-output.md §3.2). Both stay raw so one validation (`merge`) reports unknown keys and bad
values with the key path; `with_unknown_key_hint`'s wording is reused for the hint.

## 3. Resolution

### 3.1 Values
`merge` deserializes the merged map into `DesignSpec` (unknown keys → §4.4) and converts each
value with §2.1. Colour token names are resolved **after** all `[design.colors]` scalars, so
`link = "accent"` works whatever the key order; `colors.<k> = "<k>"` (self-reference) is an error.
`margin = "22mm"` sets all four sides; a table sets the sides it names. A furniture table whose
image, lines, right_lines and rule are all absent is an **empty** furniture (`Slot.first/rest =
None` for the page classes it covers), which still *declares* the slot (§9.1).

### 3.2 Defaults that depend on other keys (applied in `merge`, visible in `to_json`)
- Furniture `size` and `color` (D70, C120): a header's → the `Header` style's, a footer's → the
  `Footer` style's, resolved with the styles (at layer 0 `1em` and `text`, `0.75em` rounded to
  0.5 pt by §1.1 and `muted`); unset when the style sets none (the backend's body size and text
  colour). Before D70 this rule restated the styles' values (0.75 × `text.size`, `colors.muted`)
  and layer 0's footer set them again.
- `rule = true` → `Rule { position: Below (header) | Above (footer), color: colors.accent else
  colors.text else #000000, width: 0.5pt }`.
- These defaults apply to a slot a layer above layer 0 declares too: since T116 (D38) it replaces
  layer 0's footer whole, so a user's footer is left-aligned in the `Footer` style's size and
  colour unless it says otherwise, not layer 0's centred `{page}`. `header_offset` and
  `footer_offset` take no default here: they stay unset, and each backend uses half of that
  side's margin (C66).
- `image = "path"` → `FurnitureImage { path, width: None, align: None, gap }`; a `None` width means
  the image's natural size (§4.5), no wider than the text, in every backend (T110; HTML a
  `width` in pt, Typst the JSON's `natural_width`, §6.1, DOCX the extent), `align: None` → the
  furniture's `align`. Until T110 the PDF read an untagged raster at Typst's 72 dpi.
- Image `gap` (T90): `text.paragraph_spacing` when it is set and the image table has no `gap`;
  unset otherwise, and each backend then uses its own paragraph spacing (HTML layer 0's
  `text.paragraph_spacing`, on screen and in the printed margin boxes (D70, C124; before D70
  `1em` on screen and `1.2em` in the margin boxes, of the furniture text); Typst `writer-doc`'s
  `spacing`, `1.2em` of the furniture text; DOCX the document defaults' `w:after`). The image
  and the lines are two paragraphs of the furniture, so they are spaced like body
  paragraphs: the §11 letter gets 3.6 mm, the distance its hand-made letterheads use.
- Style `font = "body" | "heading" | "mono"` → `FontRef::Body | Heading | Mono`; any other string →
  `FontRef::Family`.
Nothing else is derived: an unset key stays `None` (§0.2).

### 3.3 Resolved JSON (`Design::to_json`; shared by `dump --design`, the HTML context and the Typst input)
```jsonc
{
  "fonts": { "body": { "family": "Source Sans 3", "files": ["/abs/theme/assets/fonts/SourceSans3-Regular.ttf"] },
             "heading": null, "mono": null },
  "text": { "size": 11.0, "line_height": { "multiple": 1.35 }, "paragraph_spacing": 10.205, "justify": false },
  "colors": { "text": "#242424", "accent": "#a96d4b", "muted": "#575757", "link": null, "background": null },
  "page": { "paper": "a4", "margin": { "top": 141.732, "right": 62.362, "bottom": 107.717, "left": 62.362 },
            "header_offset": 48.189, "footer_offset": 28.346, "print": "margin-boxes",
            "columns": { "count": 2, "gap": 19.843, "start": "after-rule" },
            "background": { "image": { "path": "…", "fit": "cover", "align": { "horizontal": "center", "vertical": "center" } }, "pages": "first" },
            "header": { "first": { "image": { "path": "…", "width": 141.732, "align": null, "gap": 10.205 }, "lines": [ { "text": "…", "weight": null, "italic": null, "size": null, "color": null } ],
                                   "right_lines": [], "rule": null, "align": "center", "size": 11.0, "color": "#242424", "weight": 400, "italic": false },
                        "rest": { /* same shape */ } },
            "footer": { "first": { /* … */ }, "rest": { /* … */ } } },
  "styles": { "Recipient": { "font": null, "size": null, "line_height": { "exact": 12.1 }, "color": null, "weight": null, "italic": null,
                             "align": null, "space_before": null, "space_after": 11.339, "keep_together": true, "keep_with_next": false,
                             "frame": null } }
}
```
Keys in struct order (above); lengths are points as JSON numbers with at most three decimals
(`(pt × 1000).round() / 1000`, so the same design always serializes to the same bytes), except
`footnotes.raise` (§2.2, D36), which is `{ "em": n }` for a raise given in em (a multiple of the
size of the text the mark sits in, which each backend resolves at that size and rounds to 0.5 pt;
`n` is the number as written, not rounded) or `{ "pt": n }` for a fixed length (points, three
decimals), never a bare number, as `line_height` is `{ "multiple": n }` or `{ "exact": n }`; layer
0 gives `"raise": { "em": 0.25 }`, and the package's `note-raise` also takes a Typst length or a
number of points from a template's `design:` dictionary, a `pt` there winning over the built-in
design's `em` that the dictionary is laid over (typst-dialect.md §3, `design`); unset keys
are `null`, unset `Slot` members are `null`, an undeclared slot is `null`; `styles` is a
`BTreeMap` (sorted by declared name); `print` is always present; undeclared `columns` and an undeclared
background are `null`; an unset style `frame` is `null`, a set one is `{ "width", "align", "gap", "anchor", "offset" }`
with `null` for an unset width or gap.
`PathMode::Real` writes absolute real paths; `PathMode::Virtual` writes the Typst virtual path
`/__assets/<id>.<ext>` of each furniture and background image registered in the `AssetRegistry`
(typst-dialect.md §6.3) and omits nothing else. `declared` is not
serialized: an undeclared design is `null` wherever the JSON appears.

**The `lines` key (T96).** The Typst input (§6.1) and the exported `writer-design.json` (§6.7)
hold this JSON plus one more top-level key, after `styles`: the line metrics of the design's font
families as Word reads them (§7.4), which the package needs for §0.3's line box.
```jsonc
"lines": { "dejavu sans mono": { "single": 1.1640625, "ascent": 0.92822265625 },
           "libertinus serif": { "single": 1.14, "ascent": 0.894 } }
```
`typst::world::design_input(config, design, paths)` builds the value: `Design::to_json(paths)`,
then `lines` from `WordLines::load_declared(design, &config.pdf.font_paths,
config.pdf.system_fonts).to_json()`. The families are the ones §7.4 reads (`fonts.body`,
`fonts.heading`, `fonts.mono` and every style's `font` that names a family), from the same
sources in the same order. The key of an entry is the family in lower case; entries are sorted by
that key; `single` and `ascent` are in ems and are not rounded. A family found in no source has
no entry, and the package then measures the face Typst selects (§6.2). A family whose name ends
in a weight word (`Source Sans 3 SemiBold`, §8.7) and that no source holds under that name is
looked up without the word and recorded under both names. `lines` is always present for a
declared design (`{}` when no family is read) and is not part of `Design::to_json`: `dump
--design` and the HTML context (§5.1) do not carry it. Nor do they carry `natural_width`, which
`design_input` also adds to each header or footer image without a `width` (§4.5, §6.1; T110).

**The `constants` key (D72, C134).** After `lines`, `design_input` adds `constants`: the values
the spec fixes for every format and gives no design key, `design::CONSTANTS` (src/design/mod.rs)
serialized in field order. Every format reads that one value: HTML's CSS (§5), Word's styles and
direct formatting (§7), `writer check` (§10), the font-size grid of `resolve.rs` (§2.2), and the
package through `writer-constants` (§6.2), so no format restates a literal of its own.
```jsonc
"constants": { "border_width": 0.75, "error_rule": 1.5, "error_tint": 7,
               "furniture_gutter": 1.0, "furniture_rule_gap": 0.3,
               "inline_code_padding_x": 0.3, "inline_code_padding_y": 0.1, "inline_code_radius": 0.2,
               "line_number_digits": 3, "line_number_gap": 1.5, "size_step": 0.5, "exact_ascent": 0.8 }
```
`border_width` is a border's width when its `width` is unset and `error_rule` the error output's
left rule, both in points; `error_tint` is that output's tint of `colors.error` over
`colors.background`, a whole per cent so that `100 − tint` is exact (C23); `furniture_gutter` is
the space between the furniture's two columns and `furniture_rule_gap` the furniture rule's gap,
in ems of the furniture's size (§9.4, C62); the three `inline_code_*` are inline code's padding
and corner radius in ems (C15); `line_number_digits` is the fewest digits a line-number column
holds room for and `line_number_gap` its gap in digit widths (C12); `size_step` is the font-size
grid in points (D19, D36); `exact_ascent` is the share of an exact pitch above the baseline (R12,
§6.2). A design cannot change them; the keys are not part of `Design::to_json`, so `dump
--design` and the HTML context do not carry them. The package's `writer-defaults.json` holds the
same object, so the built-in design carries it too.

## 4. CLI, errors and ejection

### 4.1 `writer dump --design <INPUT>` (cli.md `dump`, T80)
Prints §3.3 with `PathMode::Real` as pretty JSON (`serde_json::to_string_pretty`) and a trailing
newline, or `null` when no design is declared. Conflicts with the other dump flags like `--context`
does; respects `--config` and front matter; never writes outputs. `writer dump --context` shows the
same object under `theme.design` (§5.5).

> **Since T116 (2026-11-29; D38, C66).** The furniture's lines show the document keys filled in
> (`Design::fill_document_keys`, §9.2), as every backend gets them: `"{title}"` prints as the
> document's title, a missing key as nothing, and `{page}` and `{pages}` stay. An unset
> `header_offset` or `footer_offset` stays `null`: the effective value, half of that side's margin
> (`Page::offsets`), is not shown.

### 4.2 `writer eject theme <DIR> [--design <INPUT>]` (cli.md `eject`, T80)
Without `--design`: unchanged behaviour (the built-in theme is copied), plus `theme.toml` gains the
commented reference block `design::TEMPLATE_TOML`: every key of §2.2 as a comment with an example
value and a short meaning in the user's terms, and once, at the top, the note that `writer dump
--design --defaults <INPUT>` lists the built-in values (D72, C135; it named a "default unset" per
backend until then). Two unit tests in `src/design/json.rs` hold it: the block, uncommented, parses
into `DesignSpec`, and it names every leaf of layer 0 (`defaults::leaves`; a style's keys under
`styles.*`, and a key such as `margin` given as one value names its sides). With `--design INPUT`
the ejected `theme.toml` gets INPUT's **merged** `[design]` (§1.2, serialized back to TOML with
`toml::to_string_pretty` of the merged map), and every referenced file (§1.3) is copied to
`DIR/assets/design/<basename>` (a basename clash → `<stem>-<n>.<ext>`) with the paths rewritten to
those copies, so the ejected theme is self-contained. The built-in theme's own `theme.toml` does
not gain a `[design]` table (its tokens stay in `styles/theme.css`, html-output.md §7: the default
HTML output must not change). `eject typst-template`, `eject typst-package` and `eject
docx-reference` are unchanged (the template delegates to `writer-doc`, which reads the design,
§6.2; the reference document is a reference, §7.3).

### 4.3 Font files per backend
| backend | what happens with `fonts.<role>.files` |
|---|---|
| HTML | one `@font-face` per file, `src: url(..)` through the asset pipeline (§5.2); weight and style read from the file (`typst::text::FontInfo`). `fonts.math`'s files go in the `writer-math` style, under `[math] mathml_font = "embed"` only (§0.4 D28, T113) |
| PDF | each file is loaded into the World's font book (§6.5); the family is selected by name |
| DOCX | by name (`w:rFonts`); the file is not embedded (open point 1). Its metrics size `line_height` multiples (§7.4) |
| LaTeX | not loaded; XeLaTeX and LuaLaTeX set the body and mono families by name when `\IfFontExistsTF` finds them, else Libertinus Serif and DejaVu Sans Mono from TeX Live's files, pdfLaTeX loads a package for Libertinus Serif and DejaVu Sans Mono only, and Latin Modern stands in otherwise (latex-output.md §2.2, §9.1; T120) |
A declared file that does not exist is a build error (`Error::Config`/`Error::Theme`, "design font
file not found: <path>"), because the HTML asset copy and the Typst font load would fail later with
a worse message. `check` reports it as `design-font-file` (§10).

### 4.4 Errors under `deny_unknown_fields`
Unknown keys, wrong types and bad values are reported from the merged map once, as `Error::Config`
when the offending key was contributed by `writer.toml` or front matter and as `Error::Theme` with
file and line when a theme contributed it (`Layer.origin` is kept per leaf key during the merge for
this purpose: the merge records, for every leaf path, the last layer that set it). Messages follow
`with_unknown_key_hint`: `design.text.sise: unknown key (did you mean size?)`; `design.styles.Recipient.space_after:
expected a length with a unit such as "11pt" or "22mm", got 6`. Presenter-era spellings have no
special hints. Two style names that normalise equal (§8.1) → `design.styles: "Inside Address" and
"inside-address" are the same style name`.

### 4.5 Natural image size (`src/assets/natural_size.rs`; T110)
An image that sets neither `width` nor `height` has one natural size in every backend
(`natural_size::natural_size`, R13 §3.4 M6): a raster's own density (a PNG's `pHYs` in pixels per
metre, a JPEG's JFIF density in dots per inch or centimetre), one density for both axes, the
larger of the two within 10–2400 dpi as Typst reads it, so every backend keeps the pixel aspect;
else `[design.image] dpi` (§2.2; layer 0 96), else 96; an SVG's `width`, `height` and `viewBox`
as CSS pixels, 96 to the inch. An SVG without a valid `viewBox` (four numbers, anything after them
ignored, whose edges are finite in `f32` and enclose an area, its width and height below
`f32::MAX`) whose `width` or `height` is missing or a percentage, its root read as usvg reads it
(with `roxmltree`, inflated when compressed, a doctype's entities expanded, an attribute in no
namespace or in the SVG, XLink or XML one), is sized by its content
(`NaturalSize::sized_by_content`), as usvg sizes it for Typst: from the origin to its content's
far edges, drawn unscaled, its text set in the PDF's fonts
(`typst::fonts::store`: the embedded ones, `[pdf] font_paths`, the design's font files and, with
`[pdf] system_fonts`, the system's). Text naming none of them takes the family the PDF gives it:
a header's or footer's image the `Header` or `Footer` style's, without a final weight word, as
`style-face` reads it (`Sizing::furniture`), else the design's body family, then Typst's
fallbacks (`Sizing::family`). The image renditions, LaTeX's `.svg.pdf` and Word's PNG fallback,
set it in that family too (`typst::render::image`), so they draw the text as the PDF does. An
image in a block whose style sets another font, such as a heading, is measured in the body family
where the PDF uses that style's (a limit). The fonts are read only for such an SVG, once per
process, and again when a design font file's modification time or length changes; a font added
later to a `[pdf] font_paths` folder or to the system is not read, where `writer serve` rebuilds
its PDF world for other changes too (a limit). Where they cannot be read, the size is the one
without text; an SVG that links an image file is measured without its text and that image (the
measure has no path to find the file from, and the PDF fails on it). The decode logs nothing
(usvg warns for each family it lacks). EXIF densities are not read. A JPEG or other raster whose
EXIF Orientation is 5–8 is a quarter turn: Typst and HTML (Chrome) draw it turned, so they take
the turned size; pdfLaTeX and XeLaTeX draw the stored pixels, so LaTeX takes the
stored size, and Word takes the stored size too (whether Word turns it is not verified). A PDF
image has no natural size here and each
backend keeps its own handling (Word converts it at the renderer's size, LaTeX fills the line in
a figure, Typst and HTML read it themselves). Each backend writes the size explicitly and clamps
it to the column:

| backend | an image without a size |
|---|---|
| HTML | `style="width:<px>px"` (pt × 4/3, at most three decimals); the theme's `img{max-width:100%}` clamps it. An SVG sized by its content takes the view the PDF draws it in, `src="<url>#svgView(viewBox(0,0,<W px>,<H px>))"`, and its ratio, `aspect-ratio:<W px>/<H px>` (`html::emit::svg_view`; a URL with its own fragment keeps it), also when it sets one of `width` and `height` (with both, the view stretches it to the box, below): a browser gives it no ratio, draws its content unscaled and crops it to its box, which the view makes it scale as the PDF does, in a narrow column too; WebKit does not take the box's ratio from the view, so without the declaration its box would be the default 150 px high |
| PDF | `std.layout(region => image("…", width: calc.min(<W>pt, region.width, region.height * <W> / <H>), alt: …))`, inline inside `box(..)` as before; `std.` because `writer-doc`'s `layout` shadows Typst's. The typst frontend reads it back as an image without a size |
| DOCX | the extent in EMU (pt × 12 700), clamped to the column as before (docx-output.md §4.16) |
| LaTeX | in a figure `width=\ifdim <W>bp>\linewidth\linewidth\else <W>bp\fi,height=\textheight,keepaspectratio`; inline the width alone (latex-output.md §4.5) |

Header and footer images (§9) without a `width` take the same size; in HTML an SVG one sized by
its content takes its view, with or without a `width`, on the screen image (with its ratio) and in
its margin box's background (§9.3, with its height). A page background (§9.6) is not sized this
way, but in HTML an SVG one sized by its content takes its view too, fitted and aligned in the
page as its `fit` and `align` say: `preserveAspectRatio(<x><Y> meet)` for `contain`, `(<x><Y>
slice)` for `cover` (`<x>` `xMin`, `xMid` or `xMax` for `left`, `center` or `right`, `<Y>`
`YMin`, `YMid` or `YMax` for `top`, `center` or `bottom`) and `(none)` for `stretch`; the image
fills the page (`100% 100%`), where the view places the drawing, as WebKit takes no ratio from the
view and takes a lone `width` or `height` on the root for the image's size. Content outside the
measured box (above or left of the origin, or a stroke's outer half at its far edges) shows in
the band the view leaves, where the PDF clips it to the image (a limit). An image that sets a
`width` or a `height` takes it in every backend, the other side following the natural ratio.

An image with both a `width` and a `height` fills that box in every backend, stretched where its
ratio differs, as pandoc's outputs do (the owner's choice, 2026-12-09: a ratio that differs
shows as distortion rather than as a hidden crop, and Word and LaTeX already stretched). It is
not measured, but for an SVG's view in HTML:

| backend | an image with both sides set |
|---|---|
| HTML | `style="width:…;height:…"`. A raster fills the box (the `img` default). An SVG asset whose URL has no fragment of its own takes the view `src="<url>#svgView(preserveAspectRatio(none))"`, which sets aside the SVG's own `preserveAspectRatio` (`xMidYMid meet` by default fits it inside the box, `slice` crops it); one with a fixed `width` and `height` and no `viewBox` fills the box without it (Chromium, verified 2026-12-09). One sized by its content takes the view the PDF draws it in, stretched to the box, `src="<url>#svgView(viewBox(0,0,<W px>,<H px>);preserveAspectRatio(none))"`, without the `aspect-ratio` declaration, which a box with both sides set does not use: without the view a browser draws its content unscaled and crops it to the box (Chromium and WebKit, verified 2026-12-25) |
| PDF | `image("…", width: …, height: …, fit: "stretch", alt: …)`: Typst's own default, `cover`, scales the image to fill the box, centred, and crops the overflow |
| DOCX | the box as the picture's `wp:extent`, filled by the blip's `a:stretch`, without an `a:srcRect` crop (docx-output.md §4.16) |
| LaTeX | `width=W,height=H`, without `keepaspectratio` (latex-output.md §4.5) |

An SVG sized by its content whose URL has a fragment of its own gets no view: a browser draws it
unscaled and crops it to the box, where the other backends stretch its content (a limit).

## 5. HTML (`src/html/design.rs` new, `src/html/styles.rs`, `src/html/context.rs`, `src/html/emit.rs`; T81, T85, T86)

### 5.1 Where the generated CSS goes
`compile_theme_css` (html-output.md §5) gains the design: the compiled theme stylesheet becomes
`hoisted @imports` + **`design::tokens_css`** + **`design::defaults_css`** (T108) + the entries
(parent first, as today; the untouched default `styles/print.css` is followed by
**`design::print_colors_css`**, §5.2) + **`design::layout_css`** + the code-theme blocks. The
generated blocks are empty strings for an undeclared design, which a build no longer has: layer 0
declares one for every document (§0.2, T108). `tokens_css` starts with `/* design: tokens */\n`,
`defaults_css` with `/* design: defaults */\n`, `layout_css` with `/* design: layout */\n`.

The split follows where each value comes from (R13 D16). Tokens are *defaults* a theme's own CSS
may refine (they come first, so an entry's `:root { --w-accent: … }` still wins). The rules of
§5.3 whose keys only layer 0 sets (`Design::is_user` is false for them) are the built-in design's
and go into `defaults_css`, before the entries, so the default theme and every existing theme
still win where the user declared nothing. The same rules for keys a theme, `writer.toml` or the
front matter set, and the named styles, the vocabulary styles, the furniture and the background,
are explicit design decisions that must beat the theme's generic rules of the same specificity,
and go into `layout_css` (a declared margin beats a theme's `@page` margin). A rule's part is
decided per rule: the user's as soon as a layer above layer 0 set one of its keys. All blocks are
served and inlined like the rest of the stylesheet (`theme_style()`, `id="writer-theme"`) and
count toward nothing in §6.3's size budget (the budget is the default theme's own CSS).

### 5.2 `tokens_css`
In this order:
1. `@font-face` per `fonts.<role>.files` entry (body, heading, mono order; files in declared order).
   A role without files whose family writer ships (Libertinus Serif, the built-in body and
   heading family; R13 D7, T108) gets writer's own four faces instead, regular, italic, bold and
   bold italic, as WOFF 1.0 files made from the fonts every build embeds
   (`src/html/webfonts.rs`), each family once. They are served at the helper path
   `writer/fonts/<File>.woff` (html-output.md §5): a data URI in a standalone page, a file under
   `assets/` in a site, `/__writer/asset/writer/fonts/<File>.woff` in serve mode. `[html] fonts =
   "system"` (config.md) leaves them out, so the page names the family and the reader's fonts
   decide. A declared rule looks like this:
   ```css
   @font-face {
       font-family: "Source Sans 3";
       src: url(asset:…) format("truetype");
       font-weight: 400;
       font-style: normal;
       font-display: swap;
   }
   ```
   `format()` by extension: `ttf` → `truetype`, `otf` → `opentype`, `woff` → `woff`, `woff2` →
   `woff2`, else omitted. Weight and style come from the file's OS/2 table through
   `typst::text::FontInfo::iter(Bytes)` (`variant.weight.to_number()`, `variant.style`;
   Verified API hints); a file with several faces emits one rule per face, and a file from which no
   face can be read emits one rule without `font-weight`/`font-style`. The `url()` is the same
   `asset:<id>` placeholder / serve URL the entry rewriter produces (`Targets`, html-output.md §5):
   the generator registers the file with `AssetRegistry::register_file` and formats the URL through
   the existing target abstraction, so standalone, site and serve modes behave as for an entry.
2. `:root { … }` with only the declared tokens, in this order:

| key | property | value |
|---|---|---|
| `fonts.body` | `--w-font-body` | `"<family>", system-ui, sans-serif` |
| `fonts.heading` | `--w-font-heading` | `"<family>", system-ui, sans-serif` |
| `fonts.mono` | `--w-font-mono` | `"<family>", ui-monospace, monospace` |
| `text.size` | `--w-font-size` | `1rem` (the root element has the size, §5.3) |
| `text.line_height` | `--w-line-height` | the multiple as a number, or `<rem>rem` |
| `text.measure` | `--w-measure` | `<rem>rem` |
| `colors.text` | `--w-text` | `#rrggbb` |
| `colors.background` | `--w-bg` | `#rrggbb` |
| `colors.muted` | `--w-muted` | `#rrggbb` |
| `colors.accent` | `--w-accent` | `#rrggbb` |
| `colors.link` | `--w-link` | `#rrggbb` |
| `colors.border` | `--w-border` | `#rrggbb` (T109) |
| `colors.code_bg` | `--w-code-bg` | `#rrggbb` (T111) |
| `colors.highlight` | `--w-code-highlight` | `#rrggbb` (T111) |
| `colors.error` | `--w-error` | `#rrggbb` (T111); the error rule mixes its background from it and `--w-bg` (`--w-error-bg` when a theme sets one, the dark scheme's) |
| `colors.callout.<kind>` | `--w-callout-<kind>` | `#rrggbb` for `note`, `tip`, `important`, `warning`, `caution` and `other` (T111) |

   The typography keys (T118) are no tokens: they are rules after the tokens, in the part of the
   layer that sets them. `text.hyphenate`, `widows`, `orphans`, `kerning` and `ligatures` are one
   `html{}` rule (`hyphens: manual` or `auto` with `-webkit-hyphens`, `orphans`, `widows`,
   `font-kerning: normal` or `none`, `font-variant-ligatures: common-ligatures` or
   `no-common-ligatures`; C84), which the margin boxes inherit (§9.3). `text.script_size`,
   `superscript_raise` and `subscript_lower` are the `sup` and `sub` rules: `font-size` and a
   length `vertical-align`, each `round()`ed to 0.5 pt of the text around, carried by the
   registered property `--_script-base`, with `line-height: 0` (C87). A constant part, whatever
   the design, keeps code and links from hyphenating (`pre,code{hyphens:manual}` and, its own
   rule after it, `a{hyphens:manual}`, each with `-webkit-hyphens`; D60, D65, C100) and isolates
   code and KaTeX left to right (`pre,code,.katex{direction:ltr;unicode-bidi:isolate}`, C83).

   Family names are quoted with `"` (an embedded `"` is escaped `\"`). The default theme's dark
   block (`@media (prefers-color-scheme: dark)`, html-output.md §7) comes later in the stylesheet
   and still wins in dark mode; a theme that wants design colours in both schemes overrides that
   block in its own CSS (open point 2). An empty `:root {}` is not emitted.

**Print colours** (`print_colors_css`). The default theme's dark block may apply in print, and
its `print.css` once restored a light palette of its own for paper, so a printed page would lose
the declared colours that the PDF and Word keep. Since T111 `print.css` names no colour of the
palette (it keeps `color-scheme: light` and, since D72 (C134), resets `--w-error-bg` to `initial` so
the error rule's own mix applies). Directly after that sheet, when it is the embedded default or an
ejected copy with the same bytes (the rule §5.1's caller applies to `styles/theme.css`), the
stylesheet repeats the declared colour tokens for print, in the table's order, and points `body`
back at them:
```css
/* design: print colors */
@media print{:root{--w-text:#242424;--w-bg:#ffffff;--w-accent:#a96d4b}body{background:var(--w-bg);color:var(--w-text)}}
```
`background` only when `colors.background` is set (the PDF's page fill), `color` only when
`colors.text` is set; nothing at all when no colour is declared. It follows the default sheet
rather than every entry, so §5.4 still holds: a later entry (a child theme's, or an edited print
sheet, which is no longer the default) refines the colours on paper as it does on screen. The
default dark block comes earlier, so printing from a dark-mode browser keeps the declared
colours too.

### 5.3 `defaults_css` and `layout_css`
`defaults_css` first writes the body rule, `body { background-color: var(--w-bg); color:
var(--w-text); font-family: var(--w-font-body); font-size: var(--w-font-size); line-height:
var(--w-line-height) }`, each declaration when its key is set, so a theme that names none of the
tokens still sets its text in the design's font, size and colours (T108), and, when
`colors.background` is set, the printed page's fill, `@page { background-color: var(--w-bg) }`
with `print-color-adjust: exact` (§9.6; T116, C60). Then both functions
write the rules below, each its part of them (§5.1): `defaults_css` the rules whose keys only
layer 0 sets, `layout_css` the rest, followed by items 3–5, which are always the user's.

Lengths of the design are in `rem` of `text.size`, rounded to four decimals (`12.65pt` at 11 pt
is `1.15rem`), so the page scales with the root element; page geometry and furniture stay in
`pt` (R13 D8). Without `text.size` they are in `pt`.

In this order, each part only when its keys are set:
0. `text.size`, `text.screen_scale` → `html { font-size: <size × scale / 12 × 100>% }` and
   `@media print { html { font-size: <size>pt } }`: on screen the root is the text size times
   the screen scale, as a share of the reader's default (16 px = 12 pt), in print the text size
   itself (R13 D8; layer 0's 11 pt and `12/11` give 100 % and 11 pt).
1. `text.justify` → `[data-writer-document] { text-align: justify; }` (`false` → `start`), which
   every block inherits, list items included, as in Word and the PDF; with `true`, also
   `:where([data-writer-document]) pre { text-align: start; }`, so that wrapped code is never
   justified. Headings and the contents are never justified (D64, C103): when `text.justify` is
   true or a style is aligned `justify`, `:where([data-writer-document])
   :where(h1,h2,h3,h4,h5,h6,nav.toc) { text-align: var(--_heading-align, start) }`, with no
   specificity, so a heading style's own `align` (C110), `.title`, a theme's heading rule and the
   contents title (`p{text-align:inherit}` inside `nav.toc`) win. A container whose style aligns
   its text left, centre or right (a design div, and the vocabulary containers `blockquote`,
   `.callout`, `dd`, `.abstract` and `.footnotes`) sets `--_heading-align: start`, `center` or
   `end` on its own rule, so a heading inside takes the container's alignment, as the PDF keeps
   it; a container aligned `justify` sets none, and its headings keep the alignment around it.
   Then one paragraph rule, `:where([data-writer-document]) p { … }`, with
   `margin-block: 0 <rem>rem` for `text.paragraph_spacing` and `text-align: inherit` when
   `text.justify` is set. It has one element's specificity and comes after the theme, so it
   replaces the theme's own `p` margin and alignment, while the theme's class rules (`.date`'s
   top margin, the last child of a quote or a cell) and a container's alignment (`.title-block`,
   `div.center`) still hold (T104; R13 §1.2).
1a. Lists, definition lists and quotes (T112; §0.4): `text.paragraph_spacing` also writes
   `ul, ol, dl, blockquote { margin-block: 0 <P> }`. `lists.tight_spacing` → `li+li {
   margin-top: S }`, `li>ul, li>ol { margin-block: S 0 }` and `li>:is(pre, blockquote, dl,
   table, figure, div):where(:not(:first-child)) { margin-top: S }`; `lists.indent` with
   `marker_gap` → `ul, ol { padding-inline-start: I − G }`, and `marker_gap` → `li:where(:not(nav.toc
   li)) { padding-inline-start: G }`; `lists.bullets` → `list-style-type: "<bullet>"` on `ul`
   and on `:where(ul,ol) ul` repeated, nine levels, the bullets cycling. The built-in part
   alone adds `@counter-style w-decimal { system: extends decimal; suffix: "." }` with `ol {
   list-style-type: w-decimal }`, and the task box's place, `.task-list-item>input,
   .task-list-item>p>input { position: absolute; inset-inline-start: auto;
   inset-inline-end: 100%; margin-inline-end: 0 }` and `.task-list-item { list-style-type:
   none }` (D25), and `text.paragraph_spacing` writes `:is(ul,ol):has(>li>p)>li>:is(ul,ol) {
   margin-bottom: <P> }`, a list in an item of a loose list (one whose items hold paragraphs,
   C150) P above the next item or block, `:is(ul,ol):has(>li>p)>li+li { margin-top: <P> }` and
   `dd:where(:has(+dt)) { margin-bottom: <P> }`, a loose item and a term's last definition but
   the list's last P above the next whatever they end with (C136, C149, C150), and
   `dd:where(:not(:has(+dd)))>p:nth-last-child(1 of B),
   dd:where(:not(:has(+dd)))>:is(ul,ol):where(:not(:has(>li>p))):nth-last-child(1 of B) {
   margin-bottom: 0 }` (`B` §8.3's block), so a `Definition` space after below P holds before
   the next term and below the list, as the PDF's terms spacing stands it (C149). Between two
   definitions of one term the blocks' own spaces hold, as in the PDF's one description. Each
   rule is in the
   part of its own keys. The theme keeps `.task-list > .task-list-item { list-style: none }`, so
   a plain item of a task list keeps its bullet, and the checkbox's top margin.
2. `page.paper`/`page.margin` → `@page { size: <css size>; margin: <top> <right> <bottom> <left>; }`
   with only the set descriptors; a partly set margin uses `margin-top:` etc. CSS size names:
   `a3` → `A3`, `a4` → `A4`, `a5` → `A5`, `iso-b4` → `B4`, `iso-b5` → `B5`, `jis-b4` → `JIS-B4`,
   `jis-b5` → `JIS-B5`, `us-letter` → `letter`, `us-legal` → `legal`, `us-tabloid` → `ledger`; any
   other paper name is written as its width and height in mm from Typst's paper table (Verified API hints
   `typst::layout::Paper`), e.g. `size: 210mm 297mm`.
2a. `links.underline`, `links.print_url` (T111; §0.4) → `a { color: var(--w-link); … }` and
   `.unresolved, .unresolved-reference { color: var(--w-error); … }` with a solid, continuous
   underline (`text-decoration-line`, `-style: solid`, `-skip-ink: none`, and the body font's
   post metrics as `text-decoration-thickness` and `text-underline-offset` in em, `from-font`
   for a family without them); `.toc a { color: var(--w-text); text-decoration-line: none }`;
   `.toc .unresolved, .toc .unresolved-reference`, `.footnote-ref a, .footnote-back` and, since
   T115, the citation links `a[role="doc-biblioref"]` (D34) with
   `{ color: inherit; text-decoration-line: none }`; `.author-email { text-decoration-line:
   none }`, its colour the title block's; with `underline = false`, `a` and the unresolved
   classes take the colour and `none`. The colours and these exceptions are always the built-in
   part's; the line alone is the user's part when a layer above layer 0 sets `underline`.
   `print_url = true` adds `@media print { a[href^="http"]::after { content: " (" attr(href)
   ")"; font-size: 85% } }`. Every selector is under `:where([data-writer-document])`, so the
   theme's own `a:hover` and `a:focus-visible` still apply, and its colour-only `a` (`--w-link`)
   and `.toc a` (`--w-text`) colour the links a layout places outside the document.
3. Named styles (§8.3), the rules of one style after the other in `BTreeMap` order, then the
   vocabulary rules (§8.8; T99). The rule for an empty table cell (§8.8) is always written, so
   the block is never empty for a declared design.
4. Furniture (§9.3): screen rules, then the `@page` margin-box or `fixed` rules. Since T116 the
   margin boxes of a slot that only layer 0 sets, the built-in page number, are `defaults_css`'s
   and come before the theme; a slot a layer above sets is `layout_css`'s.
5. Page background (§9.6): the `body::before` screen band, then its `@media print` box.

### 5.4 Escape hatch
Theme CSS entries are unchanged and keep `url()` rewriting only (no templating). They can override
every token (they come after `tokens_css`) and, with higher specificity or a later `@page` rule of
their own, every layout rule. A theme that extends `default` and declares `[design]` therefore gets
the default theme's components (callouts, code, tables) in the design's fonts and colours for free,
and may still restyle anything in `styles/`.

The vocabulary rules (§8.8) follow the same order: they come after every entry, so a declared
style beats an entry's rule of the same or a lower specificity for the keys it sets (`Heading 2`
beats the theme's `h2 { … }`), and an entry's rule of a higher specificity (`.report h2`,
`[data-writer-document] h2`) beats the design. A theme that declares a vocabulary style should
therefore not restate that element's size, colour, weight or margins in its CSS.

### 5.5 Context and emitter
`theme` in the template context (html-output.md §4.1) gains `"design": <§3.3 JSON> | null` (after
`scripts`). Helper `design_furniture(slot, variant)` (§9.3). The emitter's `div` (html-output.md
§1.4) adds `data-style="<declared name>"` when `design::style_for` selects a style (§8.2); the
attribute is written after `class` and before the other `data-*` pairs; `custom-style` itself stays
dropped. `EmitOptions`/`render` receive `&Design` (`Design::default()` from callers that have none,
such as the serve pages shell).

## 6. Typst (`src/typst/world.rs`, `src/pipeline/pdf.rs`, `assets/typst/writer-doc/lib.typ`, `src/typst/emit.rs`; T82, T84, T85, T88)

### 6.1 `sys.inputs.writer-design`
`world_inputs(config, design)` (typst-dialect.md §6.2 gains the parameter) inserts `writer-design`
= §3.3 JSON with its `lines` and `constants` keys (`design_input`, `PathMode::Virtual`, compact
`serde_json::to_string`) when the design is declared. Since T108 every design a build resolves
is (§0.2: layer 0's applied domains are in it), so every build passes the key; only a bare
`Design::default()`, which a caller outside the pipeline may pass, leaves it out. `world_inputs`
stays the only producer. Furniture images are registered in the
`AssetRegistry` before the inputs are built (they are served as `/__assets/<id>.<ext>`, typst-dialect.md
§6.3). `set_inputs` sees a new map only when the design changes (§12). A header or footer image
without a `width` carries its natural width in points (§4.5) as `natural_width` beside `width`
(T110), which `writer-furniture` uses, no wider than the text; the key is `design_input`'s (the
Typst input and the exported `writer-design.json`), not §3.3's, so `dump --design` does not show
it.

### 6.2 `writer-doc` defaults from the design (`lib.typ`, T82; furniture T88; styles T85)
`from-design(key)` (next to `from-config`) reads the applied design (`design:` below) and, for a
key that is `null` or absent there, the built-in design `writer-builtin` (T108): the package's
`writer-defaults.json`, which is layer 0's applied domains as `design_input` writes them
(`tests/design_defaults_json.rs` keeps it equal), with `page.paper` replaced by
`writer-config.paper` when writer passes one, as a build applies it (§2.2); writer leaves
`paper` out of `writer-config` when `[pdf] paper` is empty, its default (D72, C132). The package
holds no literal default of its own for a mapped key. An explicit `writer-doc` argument wins over
the design, which wins over the built-in design (typst-dialect.md §4.2's middle rung). Mapping:

| design key | `writer-doc` applies |
|---|---|
| `fonts.body.family` | `set text(font: F)` |
| `fonts.heading.family` | `show heading: set text(font: F)` |
| `fonts.mono.family` | `show raw: set text(font: F)`; `Source Code`, `Verbatim Char` and `Cell Prompt` name the role (§8.7, T113) |
| `fonts.math.family` | `show math.equation: set text(font: F)`, New Computer Modern Math when unset; equation renditions (`src/typst/render.rs`) take it too (T113, R13 §3.4 M7) |
| `text.size` | `set text(size: S * 1pt)` |
| `text.line_height` | §0.3's line box: `set text(top-edge: a, bottom-edge: −d)` and `set par(leading: 0pt)`, see "Lines and blocks" below (package `0.5.0`). Packages `0.3.0` and `0.4.0` set `par(leading: pitch − cap height)` instead, which gave the same pitch but hung every block from its capitals, so the spaces around a block were measured from other edges than Word's and HTML's |
| `text.paragraph_spacing` | `set par(spacing: P * 1pt)` and `set block(above: 0pt, below: P * 1pt)`, with every paragraph's spacing carried by a block ("Lines and blocks" below; package `0.5.0`). Packages `0.3.0` and `0.4.0` set `par(spacing: L + P)` |
| `text.justify` | `set par(justify: J)`; `show heading: set par(justify: false)` and `show outline.entry: set par(justify: false)`, since Typst lays a heading out to its widest line and would spread a wrapped one; a heading style's own `align` (§8.7) is set inside it and wins (D64, C103, C110) |
| `text.hyphenate` | `set text(hyphenate: H)`, explicit, so `justify` no longer turns it on; `show raw`, `show link`, `show ref` and `show outline.entry: set text(hyphenate: false)`, since Typst 0.15.1's own no-hyphenation default for links never applies and a reference, a note mark and a contents entry are no `link` (T118, D60; D65 replaced T118's `show link: set text(hyphenate: true)`) |
| `text.widows`, `text.orphans` | `set text(costs: (widow: W, orphan: O))`: 100% for 2, 0% for 1 (T118, D59) |
| `text.kerning`, `text.ligatures` | `set text(kerning: K, ligatures: L)` (T118) |
| `text.script_size`, `superscript_raise`, `subscript_lower` | `show super` and `show sub`: `super(typographic: false, size:, baseline:)` at the size of the surrounding text, rounded half up to 0.5 pt (`raise-at`, design.typ); a `super` or `sub` that sets `typographic: false`, its own size or its own baseline is left alone (T118, D54) |
| `colors.text` | `set text(fill: rgb(C))`; math renditions (`src/typst/render.rs`) take it too (T111) |
| `colors.link`, `links.underline` | `show link` and `show ref` (a resolved reference; a citation keeps its look): `text(fill: rgb(C))` and, while `underline` is true, `underline(evade: false)` at the font's own thickness and offset (T111, R13 D20). The title block's email (labelled `<writer-plain>`) keeps its contact line's look; outline entries and footnote markers are no `link` elements, and a link, reference or `writer-unresolved` that a heading repeats in the contents is left plain by the `writer-in-contents` state that `show outline.entry` sets (D23) |
| `colors.error` | `writer-unresolved` (typst-dialect.md §5.6): an unresolved reference or citation in the colour, underlined like a link (T111, D21) |
| `colors.muted`, `colors.highlight`, `colors.code_bg` | a listing's line numbers, its highlighted lines and every code block's and inline code's fill (T111; every block since T113, through `[design.code] background`) |
| `colors.callout.<kind>` | the callout's bar, `other` for a kind outside the five (T111), and its tint when `[design.callout] fill` is above 0 (T113) |
| `colors.error` with `colors.background` | a stderr or error output's 1.5 pt left rule on a 7% `color.mix` tint (T113, C23; `writer-constants`' `error_rule` and `error_tint` since D72) |
| `colors.background` | `set page(fill: rgb(C))`, under the furniture and a `[page.background]` image (T116) |
| `page.paper` | `paper` default (`auto` → `pdf.paper` argument → design → built-in, which is `writer-config.paper`) |
| `page.margin.*` | `set page(margin: (top:, right:, bottom:, left:))`, an unset side takes the built-in design's |
| `page.header`, `page.footer` | §9.4; since T116 (C58) a declared slot is `page(header:)` or `page(footer:)`, filling the marginal area Typst's default `header-ascent` and `footer-descent` leave; an empty one is `none`, an undeclared header is left to the template; `numbering: "1"` stays for the PDF's page labels and draws nothing beside them; layer 0's footer is the built-in page number |
| `page.background` | §9.6; `page(background:)` places the image at the page origin, under the header and footer, on page 1 or on every page; a background without a declared slot leaves `numbering: "1"` and the built-in header and footer alone (only a template's own design can lack a footer slot since T116) |
| `styles.*` | §8.4 (`writer-div`, for divs) and §8.7 (show-set rules on writer's own elements for the names of §8.1's vocabulary; package `0.4.0`) |
| `colors.accent`, `colors.muted`, `fonts.*.files`, `header_offset`, `footer_offset`, `print` | read by furniture (§9.4; an unset offset is half of `writer-doc`'s margin on that side, T116) or not used by Typst (`files`: §6.5; `print`: HTML only) |

The package exposes `writer-design` (the decoded input, else `writer-builtin`) and `writer-builtin`
for templates and documents.
Since D72 (C134) `design.typ` also binds `writer-constants`, the input's `constants` object (§3.3),
else `writer-defaults.json`'s. It is read from the input, never from the design a template passes,
so a template's `design:` dictionary cannot change it: a border's unset width, the error output's
rule and tint, the furniture's gutter and rule gap, inline code's padding and radius, the
line-number column, the 0.5 pt raise grid and the exact pitch's split read it, and the package
holds none of those literals.
`writer-doc(design:)` names the design it applies: `auto` (the default) is the `writer-design`
input, or `writer-builtin` without one; `none` ignores the input and applies `writer-builtin`; a
dictionary in the §3.3 shape replaces the input and is laid over `writer-builtin` (§6.7's exports
pass one). Explicit arguments keep winning over all three. The
applied design is also recorded in a `state("writer-design")`, which `writer-div` reads in a
`context` block (falling back to the input when no `writer-doc` recorded one), so an exported
body's divs see the exported design. Package version `0.3.0` (2026-11-09) added the argument; an
ejected `0.2.0` would swallow it silently through `..extra`. The same version derives the leading
and paragraph spacing from the measured line box (the `text.line_height` and
`text.paragraph_spacing` rows above); `writer-div` and `writer-furniture` apply the rule at their
own sizes (§8.4, §9.4). Package version `0.4.0` (2026-11-19) adds `design-tokens(..args)`, the
applied design as Typst values for a template's own rules, and `style-tokens(theme, name)` (§8.7).
Package version `0.5.0` (2026-11-21) replaces the leading rule by §0.3's model:

**Lines and blocks (package `0.5.0`, T98; `design.typ`, `paragraph-layout` in `lib.typ`).**
`writer-doc` lays every document out in §0.3's model. Until T108 (package `0.7.0`) a document
without a design kept Typst's own `par(leading:)` and `par(spacing:)`; that branch is gone, since
the built-in design is always applied.

- *Line box.* `set text(top-edge: a, bottom-edge: −d)` and `set par(leading: 0pt)`. `line-edges(
  design, pitch, face)` computes the edges for a face (`face` holds `text` arguments, `(:)` for
  the text in effect): an exact pitch `h` gives the absolute lengths `0.8 h` and `−0.2 h`
  (`exact_ascent × h` and `(exact_ascent − 1) × h`, `writer-constants`, since D72); a
  multiple `m` gives ems, `ascent × 1em` and `(ascent − m) × 1em` with `ascent = min(1, m / s) ×
  A`, so the box follows the size of the text it is applied to. `s` and `A` are the face's
  `single` and `ascent` from the design's `lines` table (§3.3) under the family in lower case;
  for a family the table lacks, `font-lines` measures the face Typst selects: `A` is its ascender
  and `s` its ascender plus descender.
- *Blocks.* `set par(spacing: P)`, `set block(above: 0pt, below: P)`, and `show par: par-end`:
  every paragraph is followed by `flow-mark(P)`, a block without height whose space below is the
  paragraph's spacing (none when the spacing is `0pt`). Typst gives a paragraph the same weak
  spacing above and below and lets a neighbouring block's spacing replace it outright; as a
  block's space, the paragraph spacing meets the next block's space above on equal terms and
  Typst keeps the larger of the two, which is §0.3's rule. A named style's spaces are plain
  `block(above:, below:)` values between line boxes (§8.4, §8.7).
- *First block.* Typst drops a block's space above at the top of a page. `paragraph-layout`
  passes `opening: flow-mark(0pt)` on, and `numbered-layout` places it once, before the first
  thing the package draws (the title block, the abstract, the contents list), else inside the
  body through `open-flow(mark, body)`, which puts the mark in front of the body's first element
  but inside the set and show rules the body starts with (a page rule in front of the mark would
  otherwise start a second page). The first block then keeps its space before on page 1 and
  loses it at the top of a later page, as in Word. A body that opens with `page(..)` or
  `pagebreak()` and a `title-block` function (it lays out its own page, §8.7) get no mark.
- *Lists and cells.* Inside a tight list `par.spacing` is `0pt`, and since T112 (§0.4,
  `block-layout`) its items are `lists.tight_spacing` apart and an item's nested list or other
  block sits that far under its text (`set par(spacing: S)`, which the text's paragraph end
  carries); a loose list restores `P`, between its items too, and a description's paragraphs
  keep `P` (`show terms`). An item is a flow of its own, which drops the space above its first
  block and below its last: `show list` and `show enum` carry both out of the item (§0.4, M4).
  An empty table cell holds one line box
  (`empty-cell`), as every cell holds a paragraph in Word. `cell-inset` gives a cell `Compact`'s
  spaces above and below its line box (the y inset); since T114 (C35, C36) `table-look` adds
  `[design.table] inset_x` at the sides and each rule's halves above and below: the outer rules'
  inner halves to the first row's top and the last row's bottom inset and their outer halves to
  the inset of the `<writer-table>` block around the table, and the header rule's halves to the
  last head row's bottom inset and to every body row's top inset, which each body row but the last
  gives back below its line box (so that a header repeated on a later page keeps the rule's room),
  so that a row's pitch is its line box + 2 × 5.5 pt + the stroke of a rule between rows, as Word
  counts its borders.
- *Footnotes and display equations.* Typst reads `par.leading` there as well (R12 §3). `show
  footnote.entry: set par(leading: 0pt)` replaces the entry's own `0.5em`, so a note's lines are
  line boxes at the note's size: `Footnote Text`'s (10 pt at layer 0, through `show
  footnote.entry: set text(..)`, which beats the entry's built-in `0.85em`), Typst's `0.85em`
  without one. `set footnote.entry(gap: G)`: since T115 (C48) `G` is `[design.footnotes] gap`
  (5.5 pt at layer 0); without that key two notes stay no closer than a plain Typst document has
  them, `G = max(0pt, 0.5em − s × (pitch − cap height))` at the body size and `max(0pt, 0.5em −
  (h − s × cap height))` for an exact pitch `h`, `s` the note size over `text.size` (0.85 without
  `Footnote Text`). `footnote-entry` (design.typ) writes the entry's `clearance`, its
  `separator` (a `line` of the separator's length, width and colour) and its `indent`, `Footnote
  Text`'s `indent.first_line` (D32), in points; a note's paragraphs are `par(spacing: G)` apart,
  a loose list's items too, and a quote's space below is `G` (D33). `show math.equation.where(block: true): set
  par(leading: pitch − cap height)` puts Typst's leading for the pitch between the rows of a
  display equation, which are as far apart as under `0.4.0`. An inline equation keeps the
  leading of zero: a line grows by what its math needs beyond the line box. `spacing-model`
  returns the two values as `note-gap` and `leading`.
- *Headings in `heading-font`* take that font's line box at the document's pitch.
- *Unset keys.* The built-in design sets `text.line_height` and `text.paragraph_spacing`, so a
  build always has both. Only a template that passes a dictionary with `none` for them, or a
  package older than `0.7.0`, reaches the fallbacks: without `text.line_height` the pitch is
  Typst's own, the body font's cap height plus `0.65em`, with the baseline at the font's ascent;
  without `text.paragraph_spacing`, `P` is `max(0pt, 1.2em − (pitch − cap height))` at the body
  size. Headings no style declares keep Typst's spacing constants, now between line boxes.
- *Explicit arguments* keep Typst's meaning and are converted (`spacing-model`): `leading: X`
  gives the pitch `cap height + X`; `spacing: X` gives `P = max(0pt, X − (pitch − cap height))`.
  `spacing: 0pt` is no space at all.

The helpers `line-box`, `design-leading`, `design-spacing` and `style-leading` are gone; `design.typ`
gains `cap-height`, `font-lines`, `line-edges`, `inherited-pitch`, `line-trim`, `spacing-model`,
`flow-mark`, `par-end`, `open-flow` and `empty-cell`, and `style-rules`, `vocabulary`,
`cell-inset`, `vocabulary-layout` and `styled-title-block` take the document's pitch (`none`, `(
multiple: m)` or `(exact: h)`) where they took a leading.

### 6.3 BYO template and explicit arguments
A `[pdf] template` that delegates (`base.writer-doc(..args, body)`, typst-dialect.md §4.6) inherits
every default above. A template that builds its own layout takes the applied design from the
package, which falls back to the built-in design when writer passes none:
```typst
#import "@writer/doc:0.7.0": writer-design
#let design = writer-design
```
Template code and explicit arguments always win. `check` notes which design parts a
non-delegating template shadows only when it can tell (`design-shadowed`, §10: the template does
not import `@writer/doc`).

> **Contract change (2026-11-19, package `0.4.0`; replaces "the design is an input, never an
> injected `set` rule"):** `writer-doc` applies the design's vocabulary styles as show-set rules
> (§8.7). They are defaults: a template that delegates with `show: base.writer-doc.with(..args)`
> and writes its own rules after that line overrides them key by key, because Typst lets an inner
> rule win over an outer one property by property. That order is the template contract from
> `0.4.0` on (typst-dialect.md §4.6); the starter that `eject typst-template` writes uses it. A
> template that sets its rules first and then calls `base.writer-doc(..args, body)` still
> compiles, but for every key a declared vocabulary style sets the design now wins, as it already
> did for what `writer-doc` sets itself (page, fonts). A template that needs the design's values
> for its own rules takes them from `base.design-tokens(..args)` instead of decoding the JSON.

> **Contract change (2026-11-21, package `0.5.0`; T98):** with an applied design the body is laid
> out in §0.3's line boxes (§6.2), and a template inherits them. What a template author meets:
> - **Text positions.** A line's top edge is the font's ascent (or `0.8 h`), no longer its cap
>   height. The first line of a page, and anything a template places against a line's top, sits
>   lower by ascent minus cap height (2.6 pt at 11 pt Libertinus Serif); the default page number
>   moves the same way. Code that draws its own page and wants Typst's edges back (a cover in a
>   `title-block` function) writes `set text(top-edge: "cap-height", bottom-edge: "baseline")`
>   and its own `set par(leading: …)` at its start.
> - **`par.leading` is `0pt`.** A template rule `set par(leading: X)` adds `X` between line
>   boxes on top of the pitch. To change the pitch, set the design's `line_height`, pass
>   `leading:` to `writer-doc`, or set the two `text` edges.
> - **Footnotes and display equations** carry show-set rules of the package (§6.2), which that
>   `set par(leading: X)` does not reach; under `0.4.0` it changed an equation's rows. After the
>   show line, `show footnote.entry: set par(leading: X)` adds `X` between a note's lines, `set
>   footnote.entry(gap: X)` sets the space between two notes, and `show
>   math.equation.where(block: true): set par(leading: X)` sets the rows' leading.
> - **Blocks outside the model** (block quotes, figures, tables, display equations, code) keep
>   Typst's own spaces or `P`, now between line boxes: a block quote stands 7.6 pt further from
>   the text on each side at 11 pt and 1.35, a figure, a table or a display equation 2.6 pt
>   closer above and 5.0 pt closer below (R12 §7).
> - **`set par(spacing: X)`** after the show line still sets the paragraph spacing, now from
>   line box to line box.
> - **`first-line-indent`.** Every paragraph is followed by a block (`flow-mark`), and Typst
>   indents only a paragraph that follows another paragraph: write `first-line-indent: (amount:
>   1em, all: true)`.
> - **Space before the first block** holds on page 1 (§6.2, "First block"); a template that
>   added a `v(..)` of its own to get it removes that.
> - **Removed helpers.** `design-leading`, `design-spacing`, `line-box` and `style-leading` no
>   longer exist; `line-edges(design, pitch, face)` is their replacement.
> - **Unchanged keys, changed look.** A design that sets no `text.line_height` keeps its pitch
>   and paragraph distance; its plain title block (no `Title` style) is 3.1 pt tighter under the
>   title, because the parts' spacing is the body's `P` and no longer `1.2em` of each part's size.
>
> A template must import the package version writer embeds, so `0.4.0` templates change their
> import line to `@writer/doc:0.5.0` (typst-dialect.md §4.2).

### 6.4 The emitter keeps div classes (`src/typst/emit.rs` §5.4, T84; `writer-div` in `lib.typ`)
The `Div` row of typst-dialect.md §5.4 becomes:
- no id, no classes, no `custom-style`: its blocks (unchanged);
- labelled: `#metadata(none) <id>` first (unchanged), then:
- with classes or `custom-style`: `#writer-div(style: "Recipient", classes: ("recipient",))[` … its
  blocks … `]`. `style` is the declared name `design::style_for` selects (§8.2), else the raw
  `custom-style` value when the attribute is present (DOCX parity: a reference-document style
  name still travels to Typst for a template's own `show` rules), else `none`; `classes` is a Typst array of the IR classes in order (`()` when none; one class →
  `("recipient",)`); strings escaped per §5.2. `EmitOptions` gains `design: &Design`. A div
  that holds nothing (`design::holds_nothing`) and whose style draws nothing
  (`design::empty_div_draws`) wrote its label alone, no `writer-div`, from C139; since C143 it
  writes `#writer-div(style: none, classes: (..))[]`, which keeps its classes for the frontend
  and stands none of the style's spaces.
Presenter layout divs (`columns`, `column`, `fragment`) are wrapped too; `writer-div` without a
matching style is the identity (`body`), so their PDF output is unchanged. `writer-div(style: none,
classes: (), body)` is exported by `@writer/doc` and allow-listed for the typst frontend
(typst-dialect.md §2.4): `writer-div(style: S, classes: C)[..]` maps back to `Div { attrs: { classes:
C, pairs: { custom-style: S } } }` (no pair when `S` is `none`), so the round trip of §7 holds. The
package version becomes `0.2.0` (a new export; `WRITER_DOC_VERSION`, the import line and the
`eject typst-package` directory follow; snapshots are regenerated once in T84).

### 6.5 Fonts
`WorldOptions` gains `font_files: Vec<PathBuf>` (= `design.referenced_files()` filtered to fonts, i.e.
`fonts.*.files`), loaded after `[pdf] font_paths` and before the system fonts (typst-dialect.md
§6.6). Individual files are read and parsed with `typst::text::Font::iter(Bytes)`; each face's
metadata and actual collection index register a lazy `typst_kit::fonts::FontPath` in the font
store. `typst_kit::fonts::scan` accepts directories, not individual files. Order matters:
embedded → `font_paths` → design files → system, so a design file never shadows the package's
embedded families. `system_fonts = false` stays byte-identical across machines when the design
ships its fonts. A
family that the book does not contain is `design-font-family` in `check` (§10),
including web-only or undecodable files. Unsupported faces keep the backend's
fallback; missing or unreadable files still produce resource errors.

### 6.6 Native `.typ` input
Nothing is injected: a native document gets `sys.inputs.writer-design` (the built-in design when
the project declares none, T108) and `@writer/doc`'s `writer-design` dictionary, and only a `#show:
writer-doc` picks the defaults up. Typst's tagged PDF export fails on a paragraph that is only a
link, citation or reference once `par-end` follows it with a block (an upstream bug); writer's own
emitter writes `#h(0pt)` after such a link, and a native document or a raw Typst block that has
one gets an untagged PDF with the warning `pdf-untagged` (typst-dialect.md §8.1). `writer check` applies no design lint to native input except the file checks of §10.

### 6.7 Exports (`--format typ`, `dump --typst`, typst-dialect.md §10)
`dump --typst` is unchanged: it reads `sys.inputs`, which writer's own compile supplies. A
`--format typ` export carries the design itself (2026-11-09; every export since T108, whose
built-in design every build applies), so the tree compiles with the plain Typst CLI and no
`--input`:
- `<stem>_assets/writer-design.json` is the §3.3 JSON with its `lines` key and the furniture
  images' `natural_width` (§6.1) (`design_input`,
  `PathMode::Export`, pretty-printed, one trailing newline; the line metrics travel with the
  tree, so the plain Typst CLI draws the same line boxes) with every registered furniture and background image and every
  `fonts.*.files` entry rewritten to its path inside the tree, relative to the main file;
- the furniture and background images are copied into `<stem>_assets/` under typst-dialect.md
  §10's export names (an image the body also shows keeps its one copy), and the declared font
  files into `<stem>_assets/fonts/` (basenames; first six content-hash characters on a clash);
- the main file's `#show: writer-doc.with(..)` gains `design:` after `paper`: `design:
  json("<stem>_assets/writer-design.json")`, or, when images are registered, a code block that
  loads the JSON, replaces each image's `path` with a document-side
  `path("<stem>_assets/<name>")` and returns the dictionary. A `str` path used inside a package
  resolves against the package root (typst-dialect.md §3), so the main file turns every image
  into a `path` value and the package never resolves a project path itself.

The names `writer-design.json` and `fonts` join the §10 namespace after the body's assets and
before the bibliography, CSL and template copies (`-design` suffix on a clash). Until T108 an
undeclared design reserved nothing; now every export writes `writer-design.json`, since backends
read the view's `declared` only (R13 §1.4). Font files
travel, but typst's CLI reads font files only through `--font-path`, so the documented command is
`typst compile --font-path <out>/<stem>_assets/fonts --package-path <eject typst-package dir>
<out>/<stem>.typ`; without `--font-path` the declared families fall back like any unavailable
font. The CLI also scans the system's fonts unless `--ignore-system-fonts` is given, the counterpart
of `[pdf] system_fonts = false` (§6.5): a project that disables system fonts reproduces writer's PDF
only with that flag (checked 2026-11-09 with `examples/letter`, whose declared Source Sans 3 the CLI
otherwise took from the machine). Precedence is unchanged: an explicit `writer-doc` argument wins
over `design:`, which wins
over `sys.inputs.writer-design`, which wins over the package defaults, so a `--input` given as well
loses to the export's own design. A template that reads `sys.inputs` itself (§6.3) still needs
`--input writer-design="$(writer dump --design DOC)"` outside writer; `dump --design` gives
neither `lines` nor `natural_width` (§3.3), so such a template draws a header or footer image
without a width at Typst's own size. The frontend's structured
readback skips `design` like the other typography arguments (typst-dialect.md §3).

## 7. DOCX (`src/docx/{styles,reference,mod}.rs`, `src/docx/design.rs` new; T83, T85, T87)

### 7.1 Generated `styles.xml` (no reference document)
`StyleTable::builtin()` becomes `StyleTable::generated(design: &Design)`; `builtin()` stays as
`generated(defaults::builtin())`. Word reads a declared design only (D72, C131): `docx::write`
reads a design built by hand (`Design::default()`, undeclared) as layer 0 with `[pdf] paper`
followed (`defaults::effective`), byte for byte what `writer build` writes for a document
without `[design]` (`tests/docx_design.rs`), and `apply_tokens` asserts `declared`. Before D72
such a design kept the bytes of `assets/docx/styles.xml` besides the palette, a reference look
of Word's own (Calibri at 11 pt, 1.1 lines, 6 pt around Body Text, a 2.25 pt quote bar).
`assets/docx/styles.xml` is a skeleton since: style ids, names, `basedOn`, `next` and `link`,
the structural properties (the keeps no layer-0 key sets, outline levels,
`w:suppressAutoHyphens`, `w:wordWrap`, `w:noProof`), Normal Table's 108-twip cell margins,
Figure's and Equation's centring, Equation's single line, Definition Term's zero space before
and a rule's one-point carrier line and mark; it names no face, size, space or border width
(C131), and no weight, keep, space or alignment that layer 0's style of the same name sets
(C140, D70; `builtin_has_no_theme_attributes_or_look` in src/docx/styles.rs), and layer 0's
styles (§8.5) give each look. The generator rewrites these elements of the asset's
XML (docx-output.md §2.2–2.3):

| design key | edit |
|---|---|
| `fonts.body` | `rPrDefault/w:rFonts` `ascii`/`hAnsi`/`cs` = family (inserted; the asset names none since D72, C131) |
| `fonts.heading` | Heading 1–6, Title, Subtitle and their linked character styles = family, through layer 0's styles (`font = "heading"`, T109, §8.5) |
| `fonts.mono` | Source Code, Verbatim Char and Cell Prompt = family, through layer 0's styles (`font = "mono"`, T113); the asset's `Consolas` stand-ins are gone (D72, C131) |
| `fonts.math` | `settings.xml`'s `m:mathPr/m:mathFont` = family, New Computer Modern Math when unset, under its installed name (T113, C19, §0.4; a Word without the font sets Cambria Math) |
| `text.size` | `rPrDefault` `w:sz`/`w:szCs` = half-points (inserted); every other style's size is layer 0's em size of `text.size` (§8.5): the asset holds none (D72, C131; before, the footnotes' and code's were scaled by `new/22`) |
| `text.line_height` | `pPrDefault/w:spacing` `w:line` = `round(240 × n / s)` with `w:lineRule="auto"`, or twips with `w:lineRule="exact"`. Word's `auto` rule multiplies the font's single line, not its size; `s` is that line in ems (§7.4) for the body font, else writer's default single line (`DEFAULT_SINGLE_LINE`, R12). A Word line is then `n × size` as in HTML, and still scales with each paragraph's size. For 1.35 in Source Sans 3 (single line 1.424) `w:line` is 228; `round(1.35 × 240)` = 324 drew 7.5 mm lines at 11 pt |
| `text.paragraph_spacing` | `pPrDefault/w:spacing` `w:after` = twips, and Body Text's `w:spacing` becomes `w:before="0"` `w:after` = twips; First Paragraph, based on Body Text, inherits it. Body paragraphs are therefore the spacing apart, with none before them, as HTML's `margin-block: 0 <spacing>` and Typst's `par(spacing:)` set them. Every other §2.3 style takes its spaces from layer 0's styles (Compact, captions, headings, …) or `lists.tight_spacing` (List Item); one without them inherits the default `w:after`, except `footer`, whose lines sit together (§9.5) |
| `text.justify` | `pPrDefault/w:jc` `both` when true (`left` when false); `Source Code` keeps `w:jc` `left` under it (T118), and so do `Heading 1`–`6` whose design style sets no `align` and `toc 1`–`6` (D64, C103, C104; Heading N Unlisted and TOC Heading through `basedOn`). A heading in a container takes the innermost container's `w:jc` that is not `both`, and its own only when its design style sets `align` (C104) |
| `text.hyphenate` | `settings.xml`'s `<w:autoHyphenation w:val="true"/>` or `"false"` (a reference document's own value wins, and `writer check` reports it, C85); `Source Code` has `w:suppressAutoHyphens` and `Verbatim Char` `w:noProof`; Word hyphenates only under a region-qualified `w:lang`, so a bare tag gains its region (`de` → `de-DE`; T118). Links stay whole (D65): `Hyperlink` has `w:noProof` (C101), a link run in another character style (the author email, a cited entry) a direct `w:noProof`, and `toc 1`–`6` `w:suppressAutoHyphens` (C102); Word not read yet (exception 47) |
| `text.widows`, `text.orphans` | `pPrDefault/w:widowControl`, on when either is 2, `w:val="0"` when both are 1 (exception 46; T118) |
| `text.kerning`, `text.ligatures` | `rPrDefault/w:kern w:val="2"` and `w14:ligatures w14:val="standardContextual"`, each left out when false (T118) |
| `text.script_size`, `superscript_raise`, `subscript_lower` | a superscript's or subscript's run: `w:sz` and `w:position` in half points at the size of the text around it (body 14 / +6 / −3 at layer 0), never `w:vertAlign` (T118, D54) |
| `colors.text` | `rPrDefault/w:color` (inserted) = hex without `#`; Table's top, bottom and header rules (T111) |
| `colors.link`, `links.underline` | Hyperlink style `w:color` = hex, and `w:u w:val="single"` while `underline` is true (none when false); a resolved reference's runs take the Hyperlink style, the title block's email does not; code in a link or reference (Verbatim Char) carries the colour and the line as run properties (T111, R13 D20); the style's `w:noProof` (C101, D65) stays beside them |
| `colors.error` | an unresolved reference's or citation's runs: `w:color` and, while `links.underline` is true, `w:u single` (T111, D21); a stderr or error output's 1.5 pt left border and, 7% of it over `colors.background`, its lines' fill (T113, C23) |
| `colors.muted` | Block Text, footer, Cell Prompt and Code Line Number text (T111); captions and the title block's lines through layer 0's styles (T109, T110) |
| `colors.border` | Block Text's left and Horizontal Rule's top (T112) |
| `[design.footnotes]` | `footnotes.xml`'s separator and continuation separator paragraph: a bottom border of the separator's width and colour, `w:before` the clearance less its 14-twip exact line and the stroke, `w:after` 0 (Word adds it to the first note's space before), `w:ind w:right` the text width less the separator's length of it (T115, C49; docx-output.md §4.8), named by settings.xml's `w:footnotePr` (T115's follow-up); Footnote Text's `w:before` the gap and `w:after` 0; `raise` as `w:position` in half points at the size of the text around the mark: Footnote Reference's (at the body's size), a note's number's (at Footnote Text's) and a mark's in other text (D36) |
| `Footnote Text`, `Footnote Reference`, `Bibliography` | §8.5's styles from layer 0 (sz 20, sz 14 with `w:position` 6 from `[design.footnotes] raise` and no `vertAlign` (D36), sz 21 with `w:after` 158); Footnote Text's `indent.first_line` goes on each note's first paragraph only (D32) and Bibliography's `indent.hanging` on each entry, with its label tab (C47, C50; docx-output.md §4.8, §4.14), not on the style |
| `colors.code_bg` | the shading of Source Code's and Cell Output's line paragraphs and their direct side, top and bottom borders, which draw the box (T113, C12; `[design.code] background` names the token); Verbatim Char's `w:shd` (C15) |
| `colors.highlight` | a highlighted code line's paragraph shading and side borders: a full-width bar (T113) |
| `colors.callout.<kind>` | Callout (`other`) and Callout Note … Callout Caution left borders, `w:sz` from `[design.callout] border_width` (T111, T113); no fill unless `[design.callout] fill` is above 0, a tint over `colors.background` (C24) |
| `colors.accent`, `page.*` | not applied to styles (accent is used by furniture, §9.5; page: §7.2) |
| `colors.background` | not applied to styles; a page-sized picture in the header parts unless white (T116, C61; §9.6) |
| `styles.*` | appended as `w:style` definitions, §8.5; a §2.3 paragraph name restyles that built-in definition in place (§8.1, T92) |

Edits are made on the parsed asset with `docx::xml` helpers, not with string replacement, and keep
§5's child order. The palette's rows are one table in `src/docx/design.rs` of (style, element
path, attribute, token); the asset names none of those colours, so they are written for every
design, an undeclared one's from layer 0 (T111). `set_lang` is unchanged. Appended named styles go through the §2.1 id rules.

### 7.2 Section properties and parts (no reference document)
The built-in `sectPr` (docx-output.md §6.3) is generated from the design: `pgSz` from `page.paper`,
which a declared design always sets (D72, C131: a non-empty `[pdf] paper` reaches it through
`defaults::follow_pdf_paper`): Typst's paper of that name in twips (`design::paper`, read by
`docx::design::page_size`; D70, C123; Word knew four names before); `writer check` and every build
refuse a name Typst does not know (`design-paper-unknown`, C132), so Word no longer reaches A4 for
one; `pgMar`
`top/right/bottom/left` from `page.margin` in twips (an unset side layer 0's, 25 mm, 1417 twips
since D70, C124; 1440 before), `header` and `footer` from `Page::offsets()` in twips
(an unset offset is half of that side's margin since T116, D37: 709 at layer 0's 25 mm; 720 until
then), `gutter` 0; `w:titlePg` when a declared slot's `first` and `rest`
differ or `page.background.pages` is `first` (§9.6); `headerReference`/`footerReference` for the
generated parts of §9.5 and §9.6 (`type="first"` for the first-page part when `titlePg`,
`type="default"` for the rest). Since T116 layer 0 declares the footer slot, so a design
always takes the §9.5 path: the page number is a `PAGE` field in a generated footer part, a
declared footer slot replaces it and an empty one removes it. D72 (C131) removed the plain
page-number footer and `builtin_section` (1-inch margins, half-inch offsets) that served a
design built by hand: Word reads such a design as layer 0, and a design without a footer slot
has no footer, as in the PDF and HTML. A header part
is generated for `colors.background` when no header slot exists (§9.6). `DocxOptions` gains `design: &Design`.

### 7.3 With a reference document (`[docx] reference_doc`): what wins
| part | reference present | reference absent |
|---|---|---|
| `docDefaults`, Normal, Body Text, headings, code, every §2.3 name the reference defines | the reference, verbatim (docx-output.md §6.3); tokens of §7.1 are **not** applied to them | generated §7.1 |
| §2.3 names the reference lacks | writer's built-in definition with §7.1 edits applied | generated §7.1 |
| `[design.styles]` names | a reference style of the same name wins entirely; the design definition is appended only for names the reference lacks (§8.5) | appended |
| body-level `sectPr` | the reference's, raw, with its header/footer references (page size, margins, offsets, `titlePg`); `page.*` (including `columns`, §7.5) and furniture are not applied | generated §7.2, §7.5 |
| header/footer parts and media | copied from the reference when its `sectPr` references them; none generated | generated §9.5 |
| fonts | by name in both cases (§4.3) | by name |
A reference with styles but **no** body-level `sectPr` gets the generated section and furniture
(today it gets the built-in section). `check --target docx` lists what the reference shadows as
`design-shadowed` (§10), once per document, so the author knows why a token did not land.

### 7.4 Fonts
Names only: `w:rFonts` with the family in `ascii`, `hAnsi` and `cs`; no `fontTable.xml` entry and
no embedding (open point 1). Word substitutes a missing font on the reader's machine as it does for
any document.

**Single lines** (`src/docx/lines.rs`). Word's `w:lineRule="auto"` spacing is a multiple of the
font's *single line*: OS/2 `usWinAscent + usWinDescent` plus the external leading, the part of
the `hhea` `lineGap` that exceeds `(usWinAscent + usWinDescent) − (hhea ascender − descender)`,
per em; a font without OS/2 uses `hhea` ascender − descender + `lineGap`. Calibri's is
2500/2048 = 1.2207 and Arial's and Times New Roman's are about 1.15. Source Sans 3's is 1.424: its
Windows ascent and descent (934 + 288) are 202 units short of its `hhea` ones (1024 + 400). When a
`line_height` multiple is set (`text.line_height` or a style's), writer reads the single line of
every family the design names (the three roles and explicit `styles.*.font` families), nearest
first: the role's `files`, writer's bundled table `src/design/metrics.toml` (T106), `[pdf]
font_paths`, the embedded fonts and, only with `[pdf] system_fonts`, the system's fonts (scanned
once per process). The table holds `s` and the ascent below for the default and common families
(Libertinus Serif, DejaVu Sans Mono, New Computer Modern and its Math, Calibri, Calibri Light,
Consolas, Cambria, Cambria Math, Aptos, Source Sans 3, Georgia, Arial, Times New Roman), with
each family's `hhea`, typo and Windows ascent and descent in font units. Cambria Math's `s` and
ascent are Word's measured ones, its `hhea` line (Cambria's 1.1724 and 0.9502): Word does not
set it on its tall Windows metrics (T103, docs/dev/docx-validation.md). The table comes after the
design's own files, which ship with the project, and before every source that depends on the
machine, so a family it holds gives the same DOCX and PDF on every machine. The family's regular
face is read. A family found nowhere counts as Calibri's 1.2207, the single line of writer's
generated styles, and `check` warns once per such family (`design-font-metrics`, §10). A reader whose copy of the font has
another single line `s'` sees lines of `n × size × s' / 1.2207`, and a paragraph in a font other
than the one the value was computed for scales by the ratio of the two single lines (a heading
in another family inheriting the document default). Measured with Word for Mac 16.114.3 (4 Nov
2026), the §11 letter at 11 pt gave these line pitches:
- 14.9 pt with Source Sans 3 readable (`w:line="228"`; CSS 14.85 pt);
- 17.4 pt with the Calibri assumption (`265`, the letter as shipped, without font files or
  system fonts);
- 21.1 pt from `round(1.35 × 240)`.

**The line box (T96; R12 §2).** Word places the baseline inside a line by rule: the `hhea`
descent lies below the baseline of a single line and the rest of the single line above it, so a
font's *ascent* is `(single line − hhea descent) / unitsPerEm` (`LineMetrics { single, ascent }`,
`line_metrics(font)`; `single_line` is its first field). Libertinus Serif: 1.14 and 0.894; DejaVu
Sans Mono: 2384/2048 and 1901/2048; Source Sans 3: 1.424 and 1.024. A line of multiple `m` keeps
that ascent while `m` is at least the single line and puts everything else below the baseline; a
tighter line shrinks both parts by `m / s`. An exact line of height `h` ignores the font: `0.8 h`
above the baseline, `0.2 h` below. The PDF draws these boxes (§6.2), so it needs both numbers
for every family of a declared design, whatever its line heights: `WordLines::load_declared`
reads them (the sources and the regular face as above; `WordLines::load` is `load_declared` when
a multiple is set and empty otherwise, so the DOCX is unchanged), and `WordLines::to_json` is
§3.3's `lines` table. A family that ends in a weight word and is found under no source by that
name (`Source Sans 3 SemiBold`, the name Word selects that face by, §8.7) is looked up without
the word and recorded under both names; the weight words are `thin`, `hairline`, `extralight`,
`ultralight`, `light`, `regular`, `medium`, `semibold`, `demibold`, `bold`, `extrabold`,
`ultrabold`, `black` and `heavy`, compared in lower case without hyphens.

**Faces (T117; C76–C78, D52).** Word reaches a face by a family name, `w:rFonts`, and the bold
and italic bits, `w:b` and `w:i`: it groups faces by their legacy family (name ID 1), up to four
faces each, which OS/2 `fsSelection`'s bold and italic bits tell apart, and it does not read name
ID 16, the typographic family Typst and CSS group faces by. So `w:b` alone cannot select a
semibold face. `WordLines::load_faces` reads every face of each family the design names, from
the PDF's font sources in the PDF's order: writer's embedded fonts, `[pdf] font_paths`, the
design's font files and, with `[pdf] system_fonts`, the system's fonts (the one scan per process
of the line metrics above), all faces of a family together, as the PDF's font book holds them; a
family whose name ends in a weight word is read under the family without it too.
`WordLines::face(family, weight, italic)` takes the face Typst's own
`FontBook::select` picks among those faces and names it:
- by the design's family, with the face's own `w:b` and `w:i`, when its name ID 1 is the regular
  face's (Libertinus Serif at 700: "Libertinus Serif", `w:b`; New Computer Modern likewise);
- else by its own name ID 1, with its own bits (Source Sans 3 at 600: "Source Sans 3 SemiBold",
  `<w:b w:val="0"/>`, as Word lists the static face).

A family named by a face ("Source Sans 3 SemiBold", §8.7) that no source holds under that name
is its family without the weight word, at that weight at least. Every style, direct run and
furniture line that sets a weight writes the face's `w:rFonts` and bits: the design styles, the
vocabulary styles a layer gives a weight (`Abstract Title`, `Definition Term`, the headings),
the title block's name, the caption label, the table's head and header cells, and the header and
footer lines. Strong inside such a face is looked up 300 heavier, up to 900, as Typst's `strong`
adds 300 to the weight around it (C78). Emph inside it is looked up at the same weight in italic
and named the same way, unless `w:i` on the face around already reaches that italic face
(Libertinus Serif at 700 keeps `w:i`; at 600 it is "Libertinus Serif Semibold Italic" with `<w:i
w:val="0"/>`). A style whose `w:rFonts` names a face takes its family's single line (an alias of
the face's name to the family). Where no file of the family is readable, the earlier rule holds
(D52): the design's family name and `w:b` from weight 600 up, `<w:b w:val="0"/>` below it when
set. A variable face (one with a `wght` axis) is named the same way, since Word reaches its
instances only by the bold bit, with `w:i` where Typst selects an italic face or the face has an
`ital` or `slnt` axis. The result depends on the files writer can read: with
`system_fonts` on, the DOCX names the faces installed on the build machine, and a reader without
the semibold face installed sees Word's substitute.

### 7.5 Columns (`page.columns`; `src/docx/columns.rs`)
A `columns` count above one sets the body in columns with continuous section breaks; a count of one
or no `columns` writes the single section of §7.2, byte for byte (a design whose only key is
`columns = 1` is still declared, §1, so §5–§9 apply as for any other key). Only the generated
section is set in columns: a reference document's body-level `sectPr` wins, its own `w:cols`
included (§7.3). HTML and PDF do not apply the key; the resolved JSON (§3.3) carries it, so a
theme's HTML templates (`theme.design`, §5.5) and a Typst template (`sys.inputs.writer-design`,
§6.1) can read it and set their own columns. Theme CSS cannot: no custom property carries it.

**Sections.** The title block (docx-output.md §4.4) is a one-column section. The top-level body
blocks from the start block on are in columns, except that every top-level `Figure` (image, captioned
table, listing or other) is a one-column section of its own, so it spans the columns at the full
text width. The start block is the first body block (`start = "body"`) or, for `"after-rule"`, the
block after the body's first top-level `ThematicBreak`, so the blocks above the rule form a
full-width lead; without such a rule `"after-rule"` starts at the first body block. Figures nested in
a list, quote, callout or div stay in their column. An open section without content changes its
column count instead of writing a break, so a body without a title block starts in columns; when
the section before it already has the count asked for, the break that opened the empty section is
taken back instead. A section is empty until it holds a paragraph, table or content control;
bookmarks (an empty div's anchor), comments and whitespace do not count. A break that nothing
follows (blocks that write nothing to Word, such as raw HTML or LaTeX, after the last figure) is
taken back too, before the body's closing `<w:p/>` after a table (docx-output.md §4.1), so the
document never ends in an empty section and two figures separated only by such blocks share one
section.

**Why figures span.** Figures drawn for the full text width (schematics, charts with 8–9 pt labels)
would shrink to less than half their size in a column; spanning keeps them at the full text width,
the size writer's one-column PDF and HTML give them, and the layout two-column templates use (a
Typst float with `scope: "parent"`, CSS `column-span: all`). Word balances the columns above a
continuous break, so the text before a figure reads down the left column and then the right. A
figure that does not fit on the rest of a page moves to the next page; Word cannot float a
full-width block to the top of the page. Captions stay with their figures
through the styles' `w:keepNext` (Captioned Figure on the image paragraphs, Table Caption above a
table, docx-output.md §2.3).

**Section properties.** Each section is §7.2's `sectPr` with the same header and footer
references, so the furniture does not change at a break. Only the first section has `w:titlePg`.
Word takes a page's header and footer from the first section on the page, and treats the page a
section starts on as that section's first page. The first section always starts page one, so page
one keeps its first-page furniture. A later continuous section can start at the top of a page,
for example a figure that moved to the next page; with `w:titlePg` that page would show the
first-page header and footer. In addition:
- `w:footnotePr/w:numRestart w:val="continuous"` replaces `eachSect`, so footnote numbers run on
  across the breaks;
- every section but the first has `<w:type w:val="continuous"/>`;
- a one-column section has `<w:cols w:space="S"/>`, a section in columns
  `<w:cols w:num="N" w:space="S"/>`, with `S` = `gap` in twips, else 720 (Word's 0.5 in;
  `design::COLUMN_GAP`, 36 pt, which `resolve` sets as an unset `gap`, D70, C122).

The last section is the body-level `sectPr`. A section ends in the `w:pPr` of its last paragraph
when the body ends with a paragraph writer started (the Title, a `---` rule, a caption, a body
paragraph); after a table, raw XML or a bookmark end it ends in a paragraph of its own with
`w:spacing w:before="0" w:after="0" w:line="20" w:lineRule="exact"` and a one-point mark
(`w:rPr/w:sz w:val="2"`), the construction of §9.5's rule paragraphs.

**Widths.** In a section in columns the available width (docx-output.md §4.12, §4.16) is the
column width, `(text width − (N − 1) × S) / N` twips: images, uncaptioned tables, display-math
pictures and contents tab stops take it. One-column sections keep the text width. A footnote's
pictures and tables take the width of the section its first reference is in (Word sets a footnote
in the column of its reference); a note without a reference takes the text width. Header and
footer furniture always uses the text width.

## 8. Named paragraph styles (T85; `writer-div` in T84's package)

### 8.1 Names and keys
The TOML key of `[design.styles.<Name>]` is the style's declared name, used verbatim as the DOCX
`w:name`, the HTML `data-style` value, the Typst `style:` argument and the JSON key. Two names are
the same style when `normalise_style_key` (lower-case ASCII letters and digits only: `Inside
Address`, `inside-address`, `InsideAddress` → `insideaddress`) agrees; equal keys are an error
(§4.4). A design style whose name is one of docx-output.md §2.3's paragraph vocabulary names
(`Body Text`, `Heading 1`, `TOC Heading`, `toc 2`, `Date`, …; compared by normalised key, so
`Heading-1` is `heading 1`) restyles writer's built-in definition for DOCX instead of adding one
(T92): the §2.3 id, `basedOn`, `next`, `link` and `uiPriority` stay, and the design's keys are laid
over the built-in `w:pPr`/`w:rPr` as §8.5 describes, so every property the design leaves unset
keeps its built-in value. `TOC Heading` and `Heading N Unlisted` therefore keep `outlineLvl 9` and
stay out of the TOC field (docx-output.md §4.13), `toc N` keeps its indent, and `Title` stays
centred until `align` says otherwise. Writer's own emitters select such a style by name (headings,
the title block, the contents list, captions, footer lines), so `design-style-unused` does not
report it (§10); a div may select it as well. Otherwise it behaves like any style; this is how a
letter restyles `Date`. The header furniture's lines select `Header` (`docx::styles::HEADER`,
§9.5), which §2.3 does not list: a design style of that name (compared case-insensitively) is a
custom definition those lines use, and `design-style-unused` does not report it either. Nor
does it report one of §2.3's character names (`Verbatim Char`, `Hyperlink`, `Subcaption`, …),
whose runs writer sets itself (D70).

**Element styles (D72, C133).** Ten names are writer's own elements' and never a div's, in any
format: `Source Code`, `Verbatim Char`, `Cell Prompt`, `Equation`, `Callout`, `Callout Title`,
`Footnote Text`, `Footnote Reference`, `Bibliography` and `Subcaption` (`design::ELEMENT_STYLES`,
compared by normalised key; HTML's list since C13 and C51). A design restyles code, inline code,
prompts, display equations, callouts and their titles, footnotes and their marks, the
bibliography's entries and a notebook panel's subcaptions through them; a div that names one, by
a class or by `custom-style`, takes no style, and `writer check` warns
(`design-style-reserved`, §10). `Header`, `Footer` and the other §2.3 names stay open to a div.

**Markup classes (D74, C153–C155).** A div class that is one of writer's HTML markup classes
(`html::emit::is_markup_class`: `MARKUP_CLASSES`, `FRONTEND_CLASSES` and the `CLASS_PREFIXES`
families, html-output.md §1.15) still matches HTML's theme and design rules for that markup,
which the PDF and Word do not read: a `::: equation` div is centred as an equation in HTML alone.
`writer check` warns (`design-class-reserved`, §10), once per div, for its first such class,
unless the class names the div's own layer-0 style (`::: title`, `::: abstract`, `::: box
{.figure}`): that is a style selection, whose rules are the style's own or scoped to an element
(`section.abstract hN` since C155). A user's style of a markup class's name is no such selection:
HTML's markup rules still reach its div, and `check` warns (C159). `::: figure` is the figure
directive, no div. D72 said such a div "stays a plain div"; in HTML it does not.

From package `0.4.0` the PDF applies the names it has an element for to that element (§8.7:
headings, the contents title and entries, the title block's parts, captions, table cells, the
furniture lines), so one table styles Word and the PDF. From T99 HTML applies them to its
elements as well (§8.8), so the same table styles all three outputs.

### 8.2 Resolution order (one function, `design::style_for`, every backend)
For a `Div` (ir.md: `attrs.classes`, `attrs.pairs`), skipping every name that is an element
style (§8.1, `design::ELEMENT_STYLES`; D72, C133):
1. `attrs.pairs["custom-style"]`, when its normalised key names a design style → that style.
2. Else the first class in source order whose normalised key names a design style → that style.
3. Else none: HTML emits the div as today; DOCX applies `custom-style` through the existing
   `custom(name, Paragraph, None)` lookup when the attribute is present (a reference style or an
   empty definition, docx-output.md §4.1), otherwise nothing; Typst's `writer-div` receives the raw
   `custom-style` as `style` (§6.4) and is the identity for a name that is not a design style.
   DOCX and Typst read that raw `custom-style` through `design::custom_style`, which drops an
   element style's name, so `::: x {custom-style="Callout"}` is a plain div in all three.
A `custom-style` that is not a design style therefore keeps today's meaning everywhere, and a
`:::recipient` div and a `:::x {custom-style="Recipient"}` div format identically in all three
outputs. The resolver applies to `Div` only (callouts, figures and cells keep their own styles).

**One style per div; nesting combines (T117, D49).** A div takes one style, the first that
names one; its other classes select nothing (`::: {.center .small}` is centred at the body's
size in HTML, the PDF and Word; LaTeX applies every class, §0.4 exception 42), and `writer
check` warns (`design-style-multiple`, §10). Looks
combine by nesting: a block inside a styled div takes the div's text keys and alignment where
its own style leaves them unset, by CSS inheritance in HTML, by the div's `set` rules in the PDF
and, in Word, by the emitter's stack of alignment and size (§8.5, C69; Word inherits no other
text key, §0.4 exception 43). So `:::: center` around `::: small` is centred at 9.5 pt. Layer 0's
div classes, `center`, `left` and `right` (`align`) and `small` (0.85em) and `large` (1.25em),
are styles like any other (§0.4, T117), which a layer may redefine.

### 8.3 HTML (`layout_css`, §5.3 item 3)
One rule per style, selector `[data-style="<name>"]` (the name escaped with `CSS.escape` rules:
`"` and `\` backslash-escaped), declarations in this order, each only when set:
`font-family` (`var(--w-font-body|heading|mono)` for a role, `"<family>"` otherwise), `font-size`,
`line-height`, `color`, `font-weight`, `font-style: italic|normal`, `text-align`, `margin-top`
(`space_before`), `margin-bottom` (`space_after`), `break-inside: avoid` (`keep_together`, or
`keep_with_next`, which keeps the block whole too: T117, D44), `break-after: avoid`
(`keep_with_next`); `frame` writes nothing (§8.6). Spacing applies to the div, so a multi-paragraph div keeps
the paragraph gaps inside (§0.3: a div is one block). After the style's rule come, each only
when its key is set (T99):
```css
[data-style="Closing"] p{text-align:inherit}            /* align */
[data-style="Closing"]>FIRST>:is(figcaption,dt):first-child{margin-top:0}  /* space_before, or space_after alone */
[data-style="Closing"]>FIRST,[data-style="Closing"] FIRST:where(:not([data-style="Closing"] :not(FIRST):not([data-style="Closing"]) *,.equation>*,li>:is(ul,ol,pre))){margin-top:0}
[data-style="Closing"]>LAST,[data-style="Closing"] LAST:where(:not([data-style="Closing"] :not(LAST):not([data-style="Closing"]) *,.equation>*)){margin-bottom:0}
```
where `FIRST` is `:nth-child(1 of :where(:not(div:empty:not([data-style]))))` and `LAST` the same
with `:nth-last-child` (D73, C145): a container's first and last block past an empty div that
takes no style, which the emitter writes with nothing inside, with the specificity of
`:first-child` and `:last-child`. A div that holds only such divs is not `:empty` (exception 59).
The third rule (D73, C146) is the fourth's mirror at the top: the div's first block, the direct
child and at any depth, gives way to the div's space before; written once (C160). It is written
for a style that sets `space_before`, and for one that sets only `space_after`, whose top is the
body's space before, none, so the paragraph above keeps its own space after, as the PDF's `above:
none` does. It stops at a nested list or code block in a list item (`li>:is(ul,ol,pre)`, C160):
HTML writes a tight item's text as a bare text node, which `:nth-child` does not count, so the
list or code under that text keeps its S; an item that starts with a code block or a nested list,
at the top of a bordered or padded div, keeps that S too, as before C146.
The second rule (C106) reaches a caption above the first figure's body and the
first term of an opening definition list, whose margins would otherwise collapse out through the
figure's or the list's past the div's top, where the PDF drops them (Word too since D73, C147;
exception 52 retired); inside a quote its specificity beats a caption's and a term's own rules,
which the chain's would tie. The `space_after` rule reaches the div's last block at any depth
(C127): a last child, its last child and so on down lose their bottom margins, which would
otherwise collapse out past the div's bottom (a table's, a definition's, a loose list's last
paragraph's, a caption under an image), where the PDF drops them. The chain stops below a block that is not its parent's last,
and a display equation's own block keeps its margin, which centres it (`.equation>*`); `:where`
keeps the rule's specificity that of `>:last-child`. Below a non-last block of a container with
the same selector, a nested quote or div keeps only its own `>:last-child` (exception 57). A
style that sets `space_before` and no `space_after` writes the body's `P` as its
`margin-bottom`, and the `space_after` rule with it, since `writer-styled`'s `below` is `P` in
the PDF (C128, §0.3's key by key); the merged style decides, so a theme part that sets only
`space_before` over a layer's `space_after` writes neither. A style that aligns its text
left, centre or right also sets `--_heading-align` on its rule when some text can be justified,
so its headings take its alignment and are never justified (§5.3 item 1, D64).
A style's `indent.first_line` or `indent.hanging` (C47) is a rule of the div's own paragraphs,
not of the div, since CSS would pass `text-indent` to the first line of a list or code block in
it, which Word and the PDF do not indent (T115's review):
```css
[data-style="Lead"]>p{text-indent:2rem}                     /* first_line */
[data-style="Hang"]>p{padding-left:2rem;text-indent:-2rem}  /* hanging */
```
A quote's, a description's, a callout's and the abstract's paragraphs take their style's the
same way (§8.8).
CSS collapses the div's margin with its first and last child's into the larger one, so without
the two child rules a `space_after` smaller than the paragraph spacing (`0pt`, say) would leave
the last paragraph's margin standing. With them a set space is the whole space at that edge, as
in Word and the PDF; an unset one keeps the child's margin, the body paragraph's `(0, P)`.
Adjacent blocks then collapse to the larger space by CSS's own rule, which is §0.3's.

### 8.4 Typst (`writer-div` in `@writer/doc`)
```typst
#let writer-div(style: none, classes: (), body) = {
    if style == none { return body }
    // the design: writer-doc's (design-state), else the writer-design input
    [#above-mark(style)#context writer-styled(design, style, body)#below-mark(style)]
}
#let writer-styled(design, style, body) = {
    let spec = design.styles.at(style, default: none)
    if spec == none { return body }
    context {
        let rules = style-rules(design, spec, inherited-pitch())   // §8.7
        let inner = {
            set text(..rules.text)      // font, size, fill, weight, style and, for a
                                        // style with its own line_height or font, its edges
            set par(..rules.par)        // justify; leading: 0pt with edges of its own
            align(..rules.align, body)  // left | center | right, when set
        }
        // T117 (C68): no space, box or keep key (center, small, ...): no block
        if rules.block.len() == 0 { return parbreak() + inner + parbreak() }
        let args = (
            above: space_before,        // unset: 0pt in the model, else auto
            below: space_after,         // unset: par.spacing in the model, else auto
            sticky: keep_with_next,
            width: 100%, ..style-box(spec),
        )
        // T117 (C71): unbreakable when it fits the page, else breakable
        if keep_together { kept-block(args, inner) } else { block(..args, inner) }
    }
}
```
`font: "body"|"heading"|"mono"` → that role's family when the design sets it, else no `set`;
`align` → `align(left|center|right)(..)` or `set par(justify: true)`. From package `0.5.0`
(T98) the div is a block of §0.3's model. A style with a `line_height` or a `font` of its own
gets its own line box (`line-edges` on the style's face, at the style's pitch or else the pitch
in effect, which `inherited-pitch()` reads back from the `text` edges); any other style inherits
the document's edges, which are in ems for a multiple and so follow the style's `size`.
`space_before` and `space_after` are the block's spacing between line boxes, exactly as written;
an unset one is the body paragraph's (`0pt` above, the paragraph spacing below), as for a Word
style based on `Body Text`. The paragraphs inside keep the document's paragraph spacing between
themselves (§6.2's `par-end` applies to them as to any paragraph). Outside the model (no applied
design, or text whose edges a template set back to Typst's names) an unset space stays `auto`.
`block(sticky: true)` is Typst's keep-with-next (Verified API hints); a sticky block that fits
the page also stays whole, as Typst's flow moves it to the next page with what follows (T117,
D44). A style without a space, box or keep key makes no block (T117, C68): its `set` rules reach
the div's content between paragraph breaks, so the blocks at its edges keep their own spaces, as
in HTML and Word. `kept-block` (design.typ; T117, C71) puts the spaces and stickiness on an
outer block and measures the content in a `layout`: whole when it fits the region, breaking
where it stands when it is taller (§0.4 exception 3); a keep-only div is still a block, so a
heading or rule at its edge loses its space (exception 41). `writer-div` ignores
`frame` (§8.6); a template that floats such a div reads it from `writer-design.styles`. The
function is also what §6.4's emitter calls for styleless divs (`spec == none` → `body`). From
package `0.4.0` the style's `set text` arguments come from `style-text` (§8.7), so a `font` that
names a face by its weight word selects that face here too.

### 8.5 DOCX
Each design style is appended to `styles.xml` (§7.1) as
```xml
<w:style w:type="paragraph" w:customStyle="1" w:styleId="Recipient">
    <w:name w:val="Recipient"/>
    <w:basedOn w:val="BodyText"/>
    <w:qFormat/>
    <w:pPr>
        <w:keepNext/>                 <!-- keep_with_next: vocabulary styles but Block Text and Callout; those and div styles take it per paragraph from the keep frame (T117, C70) -->
        <w:keepLines/>                <!-- keep_together or keep_with_next (D44, C140): likewise -->
        <w:spacing w:before="0" w:after="340" w:line="242" w:lineRule="exact"/>  <!-- set keys only -->
        <w:contextualSpacing/>        <!-- Header and footer only, with a space key (below) -->
        <w:jc w:val="left|center|right|both"/>
    </w:pPr>
    <w:rPr>
        <w:rFonts w:ascii="…" w:hAnsi="…" w:cs="…"/>  <!-- font: a role's family, or the family; with a weight, the face's name (§7.4, T117); omitted for an unset role -->
        <w:b/><w:bCs/>                <!-- weight: the face's bold bit (§7.4); with no readable file, weight ≥ 600, and below 600 set explicitly → <w:b w:val="0"/> -->
        <w:i/><w:iCs/>                <!-- italic true; false set explicitly → w:val="0" -->
        <w:color w:val="242424"/>
        <w:sz w:val="22"/><w:szCs w:val="22"/>
    </w:rPr>
</w:style>
```
in §5's child order, id from the §2.1 rules, `basedOn` the table's id for `Body Text`. The XML is
built over the table's registered definition for the name (T92): for a §2.3 paragraph name that is
writer's built-in definition with §7.1's edits applied, for any other name the empty `custom`
definition, so a custom style carries the design's keys alone. A set key replaces the child of the
same name in that definition's `w:pPr`/`w:rPr` (`keepNext`, `keepLines`, `contextualSpacing`,
`jc`, `rFonts`, `b`/`bCs`, `i`/`iCs`, `color`, `sz`/`szCs`); `w:spacing` merges attribute by
attribute (`before`, `after`, `line` with `lineRule`), so `toc 2` with `space_after` alone keeps
its `before="0"`; every other child (`outlineLvl`, `ind`, `tabs`, `pBdr`, `shd`, …) is kept. A
`line_height` multiple becomes `w:line` as in §7.1, with the single line (§7.4) of the style's
`font`, else of the family its definition's `w:rFonts` names (a heading's role font), else of the
body font.
`keep_with_next` and `keep_together` are booleans: on a §8.1 vocabulary style (a heading,
`Title`, a caption) true adds the element, false (the default) leaves the built-in's alone. A
design div's style, `Block Text` (a quote is a div, C9) and `Callout` carry neither since T117
(C70): the keeps are the block's, written on its paragraphs. Every paragraph that starts inside
a block whose style has a keep key, whatever its own style and depth (code, captions, table
cells, nested divs and callouts), gets `w:keepLines` and `w:keepNext`; when the outermost such
block closes, its last paragraph (or every paragraph of its last table row) loses `w:keepNext`
unless that block keeps with the next (D44, rows 5.8 and 5.9 of R13). A last paragraph whose
style keeps with the next (a heading) keeps it, so the block stays with the next one, as in
printed HTML, where a last child's `break-after: avoid` reaches its div. Its table rows get
`w:cantSplit`, and a head row `w:keepNext` when a row follows it.
`w:contextualSpacing` makes consecutive paragraphs of the same style omit the gap between them. It is added only to the furniture's line styles, and only when
the style sets a space key: `Header` (compared case-insensitively; the header furniture's lines)
and `footer` (the footer furniture's lines), whose lines sit together as one block. Writer
selects every other §2.3 name per block (each body paragraph, heading, contents entry, caption,
table-cell or tight-list paragraph is a block of its own), so those keep the built-in
definition's setting (none in writer's asset) and their space separates consecutive paragraphs
of the same style: `[design.styles."Body Text"]` with `space_after` keeps body paragraphs apart,
and `toc 1` with `space_before` spaces consecutive top-level contents entries. The body emitter
(docx-output.md §4.1) pushes `Style(id)` for a `Div` when `style_for` selects a style, with `id
= custom(name, Paragraph, None)` (the definition already exists, so `custom` returns its id).
With a reference document, §7.3.

**Alignment and size inside a div (T117, C69).** Word has no container, so a design div's or a
quote's `align` and `size` reach the blocks inside it as direct formatting: the emitter keeps a
stack of the `w:jc` and half-point size of the open containers whose style sets them, and a
paragraph whose own style (short of `Normal`, `Body Text` and `Footnote Text`, which the
container's replaces) sets no alignment gets the innermost `w:jc`, code excepted (it stays at
the start, as in HTML and the PDF) and a table cell's keeping its column's; one whose own style
sets no size gets the innermost size on its mark and on every run whose character style sets
none. A div class in a note keeps `Footnote Text` as its style and takes the alignment and the
size as direct formatting. A spaced design div whose first or last block is a heading, a rule or
code gives that block its space as direct formatting, as a quote does (C74; docx-output.md
§4.3). Since D71 any other last block of a quote or such a div, at any depth, ends with the
container's space after too: a list's, a definition list's or an image figure's last paragraph
and a nested container's take it as a direct `w:after` where their own differs, a callout's
last paragraph its padding plus it, and after a table the next paragraph holds it
(`container_bottom`, C129). Since D73 whatever opens a quote or such a div at any depth with a
paragraph of its own style or a callout (a figure's caption, image or code, a callout, a
definition list's first term, display math) takes the container's space before in place of its
own, the outermost container's where several open together, and a div that writes nothing is no
first or last block (`first_leaf`, `top_block`, C141, C147; exception 60 for nested spaced divs
over a plain paragraph).

**A div is one block (decision D1, 2026-11-21; T100).** Word has no container: every paragraph
of a div carries the div's style, so the style's `w:before` and `w:after` would apply to each of
them. Until T100 `w:contextualSpacing` on the style hid that, and with it two things §0.3
requires: the space between the paragraphs of one div (Word showed none where HTML and the PDF
show the paragraph spacing) and the space between two consecutive divs of one style (none, where
the other outputs show the larger of the two spaces). Now the style's spaces are the div's outer
spaces and writer spaces the inside as direct formatting (`Emitter::space_div`,
`src/docx/body.rs`), written when the div ends:

- The first paragraph of the div keeps the style's space before, the last one the style's space
  after.
- Every paragraph but the first gets a direct `w:before`, every paragraph but the last a direct
  `w:after` (`<w:spacing w:before="0" w:after="204"/>` in the paragraph's `w:pPr`; one attribute
  on the first and on the last paragraph). The values are the space the paragraph has outside a
  div: the style's base before the design's keys are laid over it (`StyleTable::block_spacing`:
  `Body Text`'s `w:before`/`w:after` along its `basedOn` chain down to the document defaults,
  after §7.1's edits, so `(0, P)` when `text.paragraph_spacing` is set and the asset's 6 pt and
  6 pt otherwise), or `List Item`'s for an item of a tight list inside the div (T112: before 0,
  after S, and the list's last item P).
- A div of one paragraph gets no direct formatting. Neither does a paragraph that already has
  direct spacing, nor one that takes another style (a heading, a nested div of another style).
- Only a div style writer wrote with `space_before` or `space_after` is treated so: a name
  writer selects itself (§8.1's vocabulary, `Header`) is spaced per block as above, a style
  without a space key inherits `Body Text`'s spacing on every paragraph already, and a reference
  document's definition of the name wins entirely (§7.3), so writer leaves its paragraphs alone.

Word then shows what §0.3 says: `(0, P)` between a div's paragraphs and the larger of the two
spaces between adjacent blocks, two divs of one style included (Word itself takes the larger of
`w:after` and the next paragraph's `w:before`).

**Figures and captions (T110).** Word has no block around a figure, so `Figure`'s spaces go on
the styles of a figure's first and last paragraphs (`figure_spacing` in `src/docx/design.rs`):
`Figure` has them as its own (an image without a caption is one `Figure` paragraph);
`Captioned Figure`, based on `Figure`, keeps `w:after="0"`, so the gap to the caption is
`Image Caption`'s `w:before`; `Caption`'s `w:before` (and so `Table Caption`'s, the first
paragraph of a table or listing figure, which inherits Caption's floored value or, when a layer
gives it a space before of its own, has that raised to the same floor) is at least `Figure`'s
space before; `Image Caption`'s
`w:after` is at least `Figure`'s space after. `Figure` gets `w:line="240" w:lineRule="auto"`
unless a layer sets its `line_height`: Word's auto line box of a picture alone is its height
plus (L − 1) font lines (readings C2 and D31 of `docs/dev/word-record`), so single spacing makes
it the image's height, as in the PDF and HTML. Two spaces no style holds are direct formatting
(`src/docx/body.rs`): the code paragraph of a listing figure gets `<w:spacing w:before="B"
w:after="A"/>`, A the larger of `Figure`'s space after and `Source Code`'s, B 0 under a caption,
so the gap above the code is `Caption`'s `w:after`, and without one the larger of `Figure`'s
space before and `Source Code`'s; and the paragraph after a table figure gets `w:before` = the
larger of `Figure`'s space after and its style's own `w:before`, since a table holds no space
after. A sub-figure group (kind `Other`) is one block of `Figure`'s spaces too: its first
paragraph's `w:before` is raised to `Figure`'s space before; with a caption, the last paragraph
of its last block gets `w:after="0"`, so the gap to the caption is `Image Caption`'s
`w:before`, and `Image Caption`'s floored `w:after` holds the space below the group; without
one, that last paragraph's `w:after` is raised to `Figure`'s space after (a table there passes
the space on to the paragraph after it, as above). The caption's label runs take
`[design.caption] label_weight`'s face (§7.4, "Faces", T117: its name and `w:b`; bold from 600
when no file of the family is readable), the separator's trailing space excepted (docx-output.md
§4.10).

### 8.6 DOCX frames (`styles.<Name>.frame`)
A style's `frame` floats the div's paragraphs that take the style in a Word frame (ECMA-376
§17.3.1.11 `framePr`), the DOCX counterpart of a theme that floats the div with CSS or in its Typst
template. HTML (§8.3) and Typst (§8.4) ignore the key; it is in the resolved JSON (§3.3) for
templates that want it. §8.5's `w:pPr` gains, after `w:keepLines` (`PPR` order, docx-output.md):
```xml
<w:framePr w:w="907" w:hSpace="340" w:wrap="around" w:vAnchor="text" w:hAnchor="margin"
           w:xAlign="right" w:y="-454"/>
```
`w:w` is `width` and `w:hSpace` is `gap` in twips, each only when set (no width: Word sizes the
frame to its contents); `w:xAlign` is `align` (`left`, `center`, `right`; default `left`, `justify`
is an error); `w:y` is `offset` in signed twips (`(pt × 20).round()`), from where the div's
paragraph sits in the text (`vAnchor="text"`), so 0 keeps the frame's top there and a title-anchored
div's 0 is just below the title. `wrap`, `vAnchor` and `hAnchor` are fixed. Word wraps text
around the frame whether that text comes before or after the frame's anchor paragraph, which the
title anchor relies on.

`anchor = "title"` moves the div in DOCX only: when `meta.title` is set, the body emitter (docx-output.md
§4.4) writes each top-level body `Div` whose `style_for` style has a title-anchored frame
that writer wrote (`StyleTable::framed`: not a name the reference document defines, below)
right after the `Title` paragraph, before `Subtitle`, in source order, with its bookmark, and
skips it in the body. The body treats a skipped div as absent: the paragraph after it follows the
one before it (§4.1 Body Text), and a `:::pagebreak` before it goes on the next block written
(docx-output.md §4.3). Footnote numbers follow document order (docx-output.md §4.8): the
content plan walks the moved divs first, then the abstract and the rest of the body
(`ContentState::new`'s `beside_title`). A negative `offset` then lifts the frame beside the title, and the title
wraps around it. Lining its last line up with the title's last line takes an offset that depends
on the frame's height (a theme measures it in Word); Word cannot bottom-align a frame. Nested divs
and a document without a title keep source order. A moved div is in the title block, so with
columns (§7.5) it stays in the one-column title section.

`frame` is allowed on div styles only: a name that writer selects for its own paragraphs (§8.1:
docx-output.md §2.3's paragraph vocabulary, and `Header`) is an error,
`design.styles.Title.frame: only a div style can have a frame; writer uses "Title" for its own
paragraphs`. Other errors name the key: `design.styles.Badge.frame.align: expected left, center or
right for a frame, got "justify"`, `….anchor: expected div or title, got "page"`, `….offset:
expected a length with a unit, such as "4mm" or "-9mm", got …`. `width` and `gap` are non-negative
lengths (§2.1). With a reference document a reference style of the same name wins (§7.3), frame
included: writer writes no `w:framePr` for it and does not move the div, so it stays in the body
with the reference's own formatting.

### 8.7 Vocabulary styles in the PDF (`design.typ` in `@writer/doc` `0.4.0`; T94)
A design style named after one of writer's own paragraph kinds (§8.1) is applied by `writer-doc`
to the element writer gives that name in Word, so a theme states a heading's or the title's look
once and a `[pdf] template` holds only what the design has no key for. Names are compared by
normalised key (§8.1). The measurements behind this section and its verified reference code are
in R11 (`docs/research/R11-typst-vocabulary-styles.md`).

| style | element in the PDF | rule |
|---|---|---|
| `Heading N` (N = 1–6) | headings of level N | `show heading.where(level: N): set …` |
| `Heading N Unlisted` | headings of level N with `outlined: false` | `show heading.where(level: N, outlined: false): set …`, after every `Heading N` rule, so it is laid over `Heading N` key by key as Word's `basedOn` does |
| `TOC Heading` | the contents title | `show outline: set heading(supplement: [writer-contents-title])` marks the title and `show heading.where(supplement: [writer-contents-title]): set …` styles it, with `Heading 1`'s keys under `TOC Heading`'s: Word bases the style on `heading 1`, and the title is an unlisted level-1 heading too, so `Heading 1` is restored over `Heading 1 Unlisted` |
| `toc N` | contents entries of level N | `show outline.entry.where(level: N): set …` |
| `Figure` | every figure block | `show figure: set block(above: space_before, below: space_after)` (package `0.7.0`, T110); the figures and captions below |
| `Caption` | every caption | `show figure.caption: set …` with the text keys, `align` and `line_height` only; its `space_after` is the gap above a listing's code; its `space_before`, where larger than `Figure`'s, is the space above a listing (`caption-top-space`, C97) |
| `Table Caption`, `Image Caption` | captions of tables, of images (writer writes a sub-figure group as `kind: image`) | `show figure.caption.where(kind: table): set …`, `.where(kind: image)`, after `Caption`, the same keys; `Table Caption`'s `space_after` and `Image Caption`'s `space_before` are the figure's `gap`; `Table Caption`'s `space_before` (over `Caption`'s), where larger than `Figure`'s, is the space above a table figure (`caption-top-space`, C97), and `Image Caption`'s `space_after`, where larger than `Figure`'s, the space below an image figure or a sub-figure group whose caption stands under it (`caption-bottom-space`, C105), carried out of a list item too |
| `Subcaption` | a notebook panel's subcaption (`writer-subcaption`, D70, C118) | `text(..style-text(design, Subcaption))` around the panel's subcaption: the text keys only (package `0.7.0`) |
| `Compact` | table cells | `show table.cell: set …` (text keys, `align`, `line_height`) and `set table(inset: (top: space_before, bottom: space_after))` around the cell's line box, as Word's rows are built (package `0.5.0`). A side whose space is unset, and both sides under a declared design without `Compact`, is Typst's `5pt` less what the line box adds outside the capitals (`line-trim`: the top edge minus the cap height above, the bottom edge's depth below; never below `0pt`), so such a cell looks as before: 2.404 pt and 0.446 pt at 11 pt Libertinus Serif without a `line_height`. Left and right stay `5pt` in a template's own `table(..)`. Since T114 layer 0's `Compact` sets 0.5em above and below and `align: left` (C33: a cell is never justified; a column's own alignment wins), and the tables writer writes are `writer-table`s (next row) |
| `[design.table]` | tables writer writes (`writer-table`, lib.typ; typst-dialect.md §5.4) | `table-look` (package `0.7.0`, T114, C35): `stroke: none` and three `table.hline`s, the outer rule above the first row and under the last, the header rule under the last head row (none in a table of head rows only), in `rule_color` (the text's when unset); `inset_x` left and right, `Compact`'s spaces plus the rules' halves above and below (§6.2, C36); the head rows in `header_weight` and `header_fill`, a body header cell (`writer-th`) in `header_weight` (D31); a `full` table's columns without a width as `fr` shares of their widest lines, Typst's `auto` columns when those overflow (D30, `column-widths`, `full-columns`); the table in a block labelled `<writer-table>` whose spaces `block-layout` sets from `space_before` and `space_after` (C31), carried out of a list item by its marks (C39) |
| `Block Text` | block quotes (`quote(block: true)`) | `show quote.where(block: true)`: the quote's body in `writer-styled`'s block of the style, as a div (§8.4), with the box keys per D26 and the body's spaces where the style sets none; Typst's own quote spaces and padding are dropped (package `0.7.0`, T112) |
| `Definition Term`, `Definition` | the terms and descriptions of a definition list (`terms`) | `set terms(indent: 0pt, hanging-indent: <Definition's left indent>, separator: [#parbreak()#v(<the larger of Definition's space_before and Definition Term's space_after>, weak: true)], spacing: <the larger of Definition's space_after, P when unset, and Definition Term's space_before>)` and a `show terms` that sets the description's text keys and the term's over them (T112, C7); the list stands in a block whose `above` is the larger of the flow's and `Definition Term`'s `space_before` (`above-terms`), carried out of a list item too, so the first term's space meets the block before as HTML's `dt` margin and Word's term paragraph do (C97) |
| `Horizontal Rule` | a thematic break (`#writer-rule()`, typst-dialect.md) | an empty block of the style: its border is the line, its spaces the block's (T112, C8) |
| `Source Code` | code blocks, listings and a notebook cell's input and outputs (`raw(block: true)`) | `code-layout`: the style's font, size and colour (else `colors.text`, not a quote's) and line box (its `line_height`, else `[design.code]`'s), inside `code-frame`'s box of `[design.code]`; none above, P below (package `0.7.0`, T113) |
| `Verbatim Char` | inline code (`raw(block: false)`) | the text keys, on a `[design.code] background` box outset to the line so that the pitch stays (T113, C15) |
| `Cell Prompt` | a cell's `In [n]:` and `Out [n]:` lines (`cell-prompt`, cells.typ) | the text keys, its spaces (none above and P below when unset), sticky (T113, D29) |
| `Callout`, `Callout Title` | callouts (`callout.typ`) and their titles | `Callout`'s spaces around `[design.callout]`'s box (D26's `style-box`), carried out of a list item; `Callout Title`'s text keys and space after on the title's sticky block (T113, C24) |
| `Equation` | display equations (`math.equation.where(block: true)`) | `block(above:, below:)` from its spaces, through `block-layout` (T113, C27) |
| `Footnote Text` | footnotes (`footnote.entry`) | `note-layout` (package `0.7.0`, T115, C48, D32, D33): `show footnote.entry: set text(..)` with the style's text keys on its line box (`style-rules`), which beats the entry's built-in `0.85em` and `0.5em` leading; `set footnote.entry(..)` from `footnote-entry`: `gap` (`[design.footnotes] gap`), `clearance`, `separator` (a `line` of the separator's length, width and colour) and `indent`, the style's `indent.first_line` (0 pt when the style's `indent` has none), before each note's number; `justify` and `align` on the entry and its `indent.left` and `indent.right` as a `pad` around it, as Word's style places a note; `par(spacing: gap)` and `block(below: gap)` in an entry, a loose list's items the gap apart and a quote's space below the gap; `Footnote Reference`'s raised size on the entry's number alone, so that a superscript in the note keeps its look |
| `Footnote Reference` | the mark in the body (`footnote`) and a note's own number (`footnote.entry`) | `set super(typographic: false, size: .., baseline: ..)` from the style's size on both, in the text colour, raised by `[design.footnotes] raise` at the size of the text around it (`note-raise`, design.typ), so it grows no line (C44, C45, D36) |
| `Bibliography` | the entries of writer's bibliography (`writer-bib-entry`, lib.typ; typst-dialect.md §5.6) | `writer-div(style: "Bibliography")` around each entry: its text keys and spaces; a label (`prefix:`) in a box as wide as `indent.hanging` or the label, if wider, and `par(hanging-indent:)` of `indent.hanging`; an unlabelled entry hangs by it only when the CSL style hangs (`hanging: true`), else stays flush (C46, C47). Each entry is labelled `ref-KEY` for the citations' links (D34); the tagged PDF marks it a paragraph (`P`) |
| `Title`, `Subtitle`, `Author`, `Date` | the parts of the title block | the title block below |
| `Abstract`, `Abstract Title` | the abstract and its title | the abstract below (package `0.7.0`) |
| `Header`, `footer` | the furniture lines (§9.4) | the style's `font` and `line_height`, in place of the document's |

**Keys.** `font`, `size`, `color`, `weight` and `italic` become `set text(font:, size:, fill:,
weight:, style:)`. `font` is a role's family (no rule when the design leaves the role unset) or a
family. Typst files a face under its family and has no family called `Source Sans 3 SemiBold`,
the name Word needs for a face it has no flag for, so a family whose last word is a weight name
is that family without the word, at that weight or at the style's own `weight`, whichever is
heavier: `Thin`/`Hairline` 100, `ExtraLight`/`UltraLight` 200, `Light` 300, `Regular` 400,
`Medium` 500, `SemiBold`/`DemiBold` 600, `Bold` 700, `ExtraBold`/`UltraBold` 800, `Black`/`Heavy`
900 (case and hyphens ignored). `align` becomes `set align(left|center|right)` and `set
par(justify: align == "justify")`. From package `0.5.0` (T98) the rest follows §0.3's model
(§6.2): a style with a `line_height` or a `font` of its own gets `set text(top-edge:,
bottom-edge:)` from `line-edges` on its face, at its own pitch or else the document's (any other
style inherits the document's edges, which are in ems for a multiple and so follow the style's
size), and `space_before` and `space_after` become `set block(above: space_before, below:
space_after)`, each only when set: plain spaces between line boxes, exactly the numbers in the
design, of which Typst keeps the larger where two blocks meet. (`0.4.0` wrote `above: L +
space_before` around boxes that hung from the capitals.) `keep_with_next = true` becomes `set
block(sticky: true)` and `keep_together = true` becomes `set block(breakable: false)`; `false`
adds nothing, but for the headings and `Definition Term`, which Typst or the package made sticky
of their own: their style decides both ways, so `false` writes `sticky: false` (C140). An unset
key adds no argument, so the element keeps Typst's or the template's value for it (§0.2): an
undeclared heading keeps Typst's own spacing. `frame` is not allowed on these names (§8.6).
**Order and overrides.** These are show-set rules, never transformational ones, applied around
the body after `writer-doc`'s own `set par(..)`, in the table's order. Typst lets an inner rule
win over an outer one property by property, so a template's rule placed after `show:
base.writer-doc.with(..args)` (§6.3, typst-dialect.md §4.6) overrides the design for the keys it
sets: `show heading.where(level: 1): set text(fill: red)` changes the colour and keeps the
design's size. Such a rule on `heading.where(level: 1)` also covers the unlisted level-1 headings
and the contents title. Explicit `writer-doc` arguments are unaffected (§6.2).

**Title block** (package `0.7.0`, T109). The title block is one full-width block per part, as
Word writes one paragraph per part: the title; the subtitle; one `Author` block per author, its
name in `[design.title_block] name_weight` and its affiliation and email on lines of their own
in `affiliation_size` and `affiliation_color`; the date. Each part takes its own style's keys
and nothing else: an unset key is the document's, so a part without `align` is set flush left,
whatever the title's alignment (Word bases every part on `Normal` since T109, §8.8). The first
part's `space_before` is kept at the top of the page, where Typst would drop a block's space: a
strong `v(space_before)` above the part, whose line box starts at the font's ascent as Word's
does (package `0.5.0`). A part's unset space is the document's: none above, the paragraph
spacing below. A rule closes the block when `rule_width` is above zero: `rule_gap` below the
last part's line box, the rule in `rule_color` (the text colour when unset), then `space_after`
before what follows, which replaces that block's own space above. Without a rule, `rule_gap`
and `space_after` together are the space below the last part. With none of the title block's
keys set, the last part keeps the paragraph spacing below it. Layer 0 (§0.4) sets every part's
style and every key of `[design.title_block]` (§2.2), so every build has this block; only an
explicit `design:` without them gives plain parts. `0.6.0` and earlier drew a 17pt bold title
and centred block when no part was styled, joined the names with ", ", left out the email and
closed the block with `v(1.5em)`.

**Abstract** (package `0.7.0`, T109). The abstract is one block in `Abstract`'s keys (its
`indent` and `padding` become the block's inset, its `border` the block's stroke and its `fill`
the block's fill, as for any style, §2.2) holding a sticky block in `Abstract Title`'s keys
for the abstract's title, so the title sits inside the abstract's indent as Word's `Abstract
Title`, based on `Abstract`, does. A style's `case` becomes `upper(..)` or `smallcaps(..)` and
its `letter_spacing` the text's `tracking`.

`writer-doc(title-block:)` chooses who draws it: `auto` (the above); `none` (no title block; the
metadata still reaches `document(..)`); or a function `(meta, theme) => content`, with `meta =
(title:, subtitle:, authors:, date:, abstract:, keywords:, description:)` (`authors` an array of
dictionaries with `name` and optional `affiliation`, `email`, `id`; `date` a string, a
`datetime` or `none`) and `theme` the tokens below. A cover page is such a function. The
tokens are built when a function asks for them: without one `writer-doc` reads only the keys it
applies, so a document that compiled with package `0.3.0` is not stopped by a value the tokens
cannot convert.

**Tokens for templates.** `design-tokens(..args)` returns the design that `writer-doc` applies
(its `design:` argument, else the input, else the built-in design, §6.2) as Typst values under
§3.3's key names: `declared` (bool; true whenever a design applies, so always since T108); `fonts.body`, `.heading`, `.mono` (a family or `none`); `text.size`, `.line_height`,
`.paragraph_spacing`, `.justify`; `colors.text`, `.accent`, `.muted`, `.link`, `.background`,
`.border`, `.code_bg`, `.highlight`, `.error` and `.callout.<kind>`; `links.underline` and
`.print_url` (T111);
`page.paper`, `.margin.top|right|bottom|left`, `.header_offset`, `.footer_offset`; and
`styles.<declared name>`. Lengths are lengths, colours are colours, a `line_height` is
`(multiple: n)` or `(exact: length)`, and an unset key is `none`. `style-tokens(theme, name)` is
the named style (by normalised key) with `font`, `weight`, `size`, `line_height`, `color`,
`italic`, `align`, `space_before`, `space_after`, `keep_together`, `keep_with_next` and `text`,
the arguments of `text(..)` that set its face; for an undeclared name every key is unset, so
`text(..style-tokens(theme, "Title").text, meta.title)` is then plain text. A template's rules
name these instead of repeating the theme's values:
```typst
#import "@writer/doc:0.7.0" as base

#let writer-doc(..args, body) = {
    let theme = base.design-tokens(..args)
    show: base.writer-doc.with(..args)
    // Only what the design has no key for; each rule overrides the design key by key.
    set table(fill: (x, y) => if y == 0 { theme.colors.accent } else { none })
    show outline.entry.where(level: 1): it => upper(it)
    body
}
```

**Figures and captions** (package `0.7.0`, T110). `Figure`'s `space_before` and `space_after` are
the block spaces of every figure, so the larger of them and a neighbouring paragraph's space
holds (R13 §3.3). The gap between a figure's body and its caption is the caption's own space on
that side, as Typst's `figure(gap:)`: `Image Caption`'s `space_before` for an image figure,
`Table Caption`'s `space_after` for a table, `Caption`'s `space_after` for a listing (`kind:
raw`), each laid over `Caption`'s keys as Word's `basedOn` does. The caption's space on the side
away from the body is the figure's there when it is larger than `Figure`'s (follow-up to T118 and
T119): `Table Caption`'s or `Caption`'s `space_before` above a table or a listing whose caption
stands above it (C97), `Image Caption`'s `space_after` below an image figure or a sub-figure
group whose caption stands below it (C105), so the larger of it and the neighbouring block's space
holds, as HTML's margins collapse through `figure.figure` and Word's contextual spacing keeps the
larger. Layer 0 sets neither larger than `Figure`'s, so the built-in output does not move. A
caption is a full-width block,
so its `align` places it in the column (a table caption is flush left under a narrower table).
The label "Figure 1:" is set in `[design.caption] label_weight` and the separator's trailing
space after it in the caption's own weight; writer writes `caption: []` for a numbered figure
without a caption, which shows the label alone (the separator dropped), as Word and HTML do.
`0.6.0` and earlier left a figure's spaces and gap at Typst's and centred every caption.

**Lists** (package `0.7.0`, T112; §0.4). `block-layout` reads `[design.lists]`: `set
list(indent: 0pt, body-indent: G, marker: <the first bullet>)` and `set enum(indent: 0pt,
body-indent: G, numbering: ..)`, each marker or number right-aligned in a box I − G wide; `show
list` hands the next bullet to the lists inside it, and so does `show enum`, so the bullets cycle
by depth through numbered lists too (C1), each level's box marked with its level; a tight
list's `spacing` is S and the paragraphs in it S apart (`set par(spacing: S)`; a quote's
`above` S), a loose one's `spacing` is P. The space below an item's last block (a
`writer-rule`'s or `writer-div`'s, after its `metadata` mark, a figure's, a quote's, a nested
list's last item's) and the space above its first (a heading's, a `writer-rule`'s or
`writer-div`'s, before its `metadata` mark, a figure's, a quote's, a nested list's first
item's) are carried out of the item (§0.4, M4). A list or enum whose items start
with ☐ or ☒ (writer's task items) is shown as an `enum` whose numbering returns each item's box,
in the same box as a bullet, and for an item without a box its bullet or its own number (D25). A template's own `set enum(numbering: ..)` after
`writer-doc` replaces the boxed numbers (customization.md).

**Not applied in the PDF** (these names restyle Word only): `Body Text`, `First Paragraph`,
`List Item` (the PDF takes `[design.lists] tight_spacing`),
`Captioned Figure`, `Cell Output` (a cell's outputs are `Source Code`'s, as in HTML), `Code Line
Number` (the numbers take `colors.muted`). (`Source Code` was in this list until T113, and a
caption's space on the side away from the figure's body until the follow-up to T118 and T119,
C97 and C105.) `writer-div` applies a style to a div (§8.4), with a
style's `font` going through the face rule above.

**Layer 0 declares them** (§0.4; T109 retired "Absent means unchanged"). Every build's design
names the headings, `TOC Heading`, `toc 1`–`6`, the title block's parts and the abstract's, so
these rules apply to every document, and a template that calls `writer-doc` without writer's
input gets them from `writer-defaults.json`. A template rule written before `show:
base.writer-doc.with(..args)` is an outer rule and loses to the design's (Typst lets the inner
rule win): `show heading: set text(fill: red)` there no longer colours the headings, since
layer 0 sets `Heading N`'s colour. Such rules move after the `show:` line, as the starter
template does. Three effects reach a theme that was tuned in Word and carried the PDF's look in
a template: heading and contents-entry spacing follow the styles' `space_before`/`space_after`
unless the template sets its own `block(above:, below:)`; table cells take `Compact`'s text keys
and inset; the furniture lines take the `Header` and `footer` styles' pitch.

**Differences from Word that remain** (R11 §4, R12 §8): a key that only `Heading 1 Unlisted`
sets also reaches the contents title (set it on `TOC Heading` to restore it). (Until T109
`Subtitle`, `Author` and `Date` took `Title`'s alignment, as Word's `basedOn` chain then made
them; Word now bases them on `Normal`, so open point 12 no longer applies to them.) Between two
styled blocks the larger of the two spaces holds in all three outputs. (Until 2026-11-21 this paragraph said that Word adds the two; measuring Word
showed that it takes the larger one, R12 §2.)

### 8.8 Vocabulary styles in HTML (`vocabulary_css` in `src/html/design.rs`; T99)
The same names style the same elements on the page, so headings, the title block, the abstract,
the contents list, captions and table cells follow the theme's styles in HTML as they do in Word
and the PDF. Names are compared by normalised key (§8.1). Each rule is written twice over, once
for the keys only layer 0 set and once for the keys a layer above it set (R13 D16, T109):
`defaults_css` writes the first part after the named styles' built-in part, before the theme's
CSS, which beats it; `layout_css` (§5.3) writes the second after the named styles' (§8.3) and
before the furniture's, so it beats the theme. A part without a declaration is not written.

Every selector is scoped to the document and adds no specificity for that:
`:where([data-writer-document]) <selector>`; a rule with several selectors scopes each one. A
rule's specificity is therefore the selector's own (`h2` is one element), which sets its place in
§5.4's order. A rule without a declaration is not written.

| style | selectors | declarations |
|---|---|---|
| `Heading N` (N = 1–6) | `hN`; for N = 1: `h1:where(:not(.title))` and `.references-title` (the document title is an `h1` with the `Title` style; the bibliography title is a level-1 heading in Word too) | block |
| `Heading N Unlisted` | `hN.unlisted`, `hN.notoc`, `section.abstract hN` (`.abstract hN` until C155, which reached a `::: abstract` div's headings) | block |
| `TOC Heading` | `p.toc-title` | block, of `Heading 1`'s keys with `TOC Heading`'s laid over them (Word's `basedOn`); written when either is declared |
| `toc N` | `nav.toc>ol>li>a` for N = 1, one more `>ol>li` per level | `display:block`, then block, without `indent`. The `indent`'s left goes on that level's list (`nav.toc>ol` for N = 1) as `padding-left:0` and `margin-left`, less `toc N−1`'s left, so a nested list adds the difference and every entry sits its own indent from the contents' edge, as in Word and the PDF (T109). With `space_before`, a second rule sets `margin-top:0` on that level's list and items (`nav.toc>ol` and `nav.toc>ol>li` for N = 1), so the entry's own space replaces the theme's list margins above it |
| `Figure` | `figure.figure` | `margin-top` (`space_before`), `margin-bottom` (`space_after`) (T110) |
| `Caption` | `figcaption` | text, then `margin-top`, `margin-bottom` |
| `Table Caption`, `Image Caption` | `.kind-table>figcaption`; `.kind-image>figcaption`, `.kind-other>figcaption` (a sub-figure group's caption is an image caption, as in Word and the PDF) | text, then `margin-top`, `margin-bottom` |
| `Subcaption` | `:where(span).subcaption`: the span only, never a div (C118) | text only (D70, C118; `notebook.css` set `.85em` before) |
| `Table Caption` or `Caption` with `space_after`; `Caption` with `space_after` | `.kind-table>figcaption+*`; `.kind-listing>figcaption+*` | `margin-top:0`: the caption's space is the whole gap above the table or the code |
| `Image Caption` or `Caption` with `space_before` | `.kind-other>:has(+figcaption)` | `margin-bottom:0`: the caption's space is the whole gap below a sub-figure group's last block |
| `[design.caption] label_weight` | `.caption-label` | `font-weight` |
| `Compact` | `th`, `td` | text (with `text-align:left` at layer 0, C33; a column's `.align-*` class wins), then `padding-top` (`space_before`) and `padding-bottom` (`space_after`) |
| `[design.table]` | `table`, `thead:where(:not(:last-child))`, `th, td`, `th, thead td`, `thead th, thead td` | `table_rules` (T114, C31–C39; html-output.md §7): `border-collapse:collapse`, `width` (`full` 100%, `content` auto; a table whose columns all have widths summing under 1 is their sum wide, html-output.md §1.7), `margin-top`/`margin-bottom` from `space_before`/`space_after`, `border-top`/`border-bottom` from `rules.outer` and `thead:where(:not(:last-child))`'s `border-bottom` from `rules.header` (none in a table of head rows only), in `rule_color`; `vertical-align:top` (C32) and `padding-inline` from `inset_x`; `font-weight` from `header_weight` on `th, thead td`, `background-color` from `header_fill` on `thead th, thead td`; the built-in part adds `li:has(>p)>table{margin-top:<space_before>}` (C39) and `.output>table:first-child{margin-top:0}` (C39) |
| (always) | `td:empty::before`, `th:empty::before` | `content:"\200b"`: an empty cell holds one line, as every cell does in Word |
| `Block Text` | `blockquote` | block, its box keys as below (D26: the border's `gap` is the padding, so the text is indent + width + gap in); the built-in part adds `blockquote>FIRST{margin-top:0}` and `blockquote>LAST{margin-bottom:0}` (T112; `:first-child` and `:last-child` until D73, §8.3's `FIRST` and `LAST` since C145), both at any depth as a design div's, the latter since D71 (§8.3, C127: `blockquote LAST:where(:not(blockquote :not(LAST):not(blockquote) *,.equation>*))`, so a table's, a list's or a caption's space after no longer collapses out past the quote's bottom; exception 57), the former since D73 (C146, its mirror), and `blockquote>FIRST>:is(figcaption,dt):first-child{margin-top:0}`: a caption above the first figure's body or the first term of an opening definition list gives way at the quote's top too, where its margin would collapse out through the figure's or the list's, as the PDF drops it (C106; Word too since D73, C147); `--_heading-align` when the style aligns its text left, centre or right (§5.3 item 1, D64) |
| `Definition Term` | `dt` | block (T112) |
| `Definition` | `dd` | block (T112) |
| `Horizontal Rule` | `hr` | the built-in part's `hr{border:0}` first, then block: the style's top border is the line (T112) |
| `Source Code` | `pre` | text, then `margin-block: 0 <space_after, else P>`, `[design.code]`'s `padding`, `border-radius` and `background-color`; the built-in part holds the lines, numbers, highlight and error frame (T113, C13; html-output.md §7) |
| `Verbatim Char` | `:not(pre)>code` | text, on `[design.code] background`; the built-in part adds `padding:0.1em 0.3em` and `border-radius:0.2em` (writer's own CSS, before a theme's entries, which can override it; Word has neither, exception 6) (T113, C15) |
| `Cell Prompt` | `.cell-prompt` | text, then its spaces (none above and P below when unset; T113, D29) |
| `Equation` | `.equation` | `margin-top`, `margin-bottom`; KaTeX's own display margin removed (T113, C27) |
| `Callout` | `.callout` | `margin-top`, `margin-bottom`, `--_heading-align` when the style aligns its text left, centre or right (§5.3 item 1, D64), then `[design.callout]`: the bar as a background gradient of `border_width` in the kind's `--_callout`, `padding` (its left plus `border_width`), a `fill` as `color-mix(in srgb, var(--_callout) N%, transparent)` and a `radius` (T113, D26); the built-in part adds `.callout>:first-child{margin-top:0}` and `margin-bottom:0` on its last block at any depth (C127, as for `blockquote`), whose margin would otherwise add to the bottom padding inside the box |
| `Callout Title` | `.callout-title` | block (T113, C24) |
| `Footnote Text` | `.footnotes` | text and `align`, on the body's line height, and `indent.left` and `indent.right` as margins on `.footnotes>ol>li`; `note_rules` (T115, C51, D33; html-output.md §1.11) adds `[design.footnotes]`: `.footnotes>hr` as the separator (`width` of the separator's length, `margin-inline:0 auto`, `border:0` then `border-top` of its width and colour, `margin-top` the clearance, `margin-bottom` the gap), `margin-top` the gap between two notes (`.footnotes>ol>li+li`), a note's paragraphs, lists and quotes (`:is(p,ul,ol,dl,blockquote)`), those of a quote in a note and a loose list's items, whose `margin-bottom` gives way to it (exception 1 keeps the endnotes and their back-links) |
| `Footnote Reference` | `.footnote-ref` | text (its size); the built-in part adds `line-height:0` on `.footnote-ref` and `.footnote-back`, so no line grows (C45); `vertical-align` is `[design.footnotes] raise` as a length (`rem`, D36) at the body's size on `.footnote-ref`, and at a heading's, the title's, the subtitle's, a caption's, a note's, a quote's or a table cell's size on the marks inside it where that gives another raise (`h2 .footnote-ref`, `figcaption .footnote-ref`, …; `mark_raise_rules`), as the PDF and Word take the size of the text around the mark |
| `Bibliography` | `.csl-entry` | block, without `indent.hanging`; `bibliography_rules` (T115, C47, C51): the built-in part floats `.csl-left-margin` left and clears it after each entry; `.csl-left-margin` `min-width` and `.csl-right-inline` `margin-left` of `indent.hanging` (the label column), and under `.hanging-indent` `padding-left` with a negative `text-indent` of it (html-output.md §1.12) |
| `Title` | `.title` | block |
| `Subtitle` | `p.subtitle` | block |
| `Author` | `p.author` | text, then `margin-top:0` when `space_before` is set and `margin-bottom:0` when `space_after` is set |
| `Author` | `.authors` | `margin-top`, `margin-bottom` (the authors share one block, whose edges take the style's spaces), then `justify-content: flex-start \| center \| flex-end` for `align` left, centre, right |
| `Date` | `p.date` | block |
| `Abstract` | `section.abstract` | block |
| `Abstract Title` | `.abstract-title` | block |
| `[design.title_block] name_weight` | `.author-name` | `font-weight` |
| `[design.title_block] affiliation_size`, `affiliation_color` | `.author-affiliation`, `.author-email`, `.author-id` | `font-size`, `color` |
| `[design.title_block] rule_width`, `rule_color`, `rule_gap`, `space_after` | `.title-block>:nth-last-child(1 of .title,.subtitle,.authors,.date)` | `border-bottom: <width> solid <color>` (`currentColor` when `rule_color` is unset; `border-bottom:0` for an explicit zero width), `padding-bottom` (`rule_gap`), `margin-bottom` (`space_after`) |

Each part of the title block takes its own style alone (T109): no part takes `Title`'s
alignment, as none is based on `Title` in Word any more and none takes it in the PDF (§8.7). A
part's unset keys stay the theme's. The rule closes the block's last part, so it sits above the
abstract as it does in Word and the PDF; *block* here also writes §2.2's box keys (`indent` as
`margin-left`/`margin-right`, `border` with its `gap` as the padding on that side, `fill` as
`background-color`, and `padding`), and a style's
`case` and `letter_spacing` become `text-transform`/`font-variant-caps` and `letter-spacing`.

The rules are written in the table's order, all `Heading N` before all `Heading N Unlisted`,
levels ascending. *Text* is §8.3's `font-family`, `font-size`, `line-height`, `color`,
`font-weight`, `font-style` and `text-align`, each only when set; *block* is text, then
`margin-top`, `margin-bottom`, `break-inside:avoid` and `break-after:avoid` as in §8.3. Lengths
are written as §5.3 writes them (`<pt>pt`, at most three decimals). Example: the user's part for
a theme whose `[design.styles."Heading 1"]` sets `size = "14pt"` and `space_before = "20pt"` and
nothing else above layer 0 (the empty-cell rule is in the built-in part):
```css
:where([data-writer-document]) h1:where(:not(.title)),:where([data-writer-document]) .references-title{font-size:14pt;margin-top:20pt}
:where([data-writer-document]) p.toc-title{font-size:14pt;margin-top:20pt}
```

CSS collapses the vertical margins of adjacent blocks to the larger one, which is §0.3's rule,
so the margins are the style's numbers as written. HTML keeps its own line box (§0.3,
"Agreement"). Not applied in HTML: the names §8.7 lists as not applied in the PDF,
`keep_together` and `keep_with_next` on captions and cells, and `Header` and `footer` (the
furniture's own rules, §9.3; T117's D51 keeps them out). Printed HTML keeps a caption above a
table or listing with its body, a callout's title and a cell's prompt with what follows, and a
table's head with its first row by the theme's print rules (T117, D45: `.callout-title,
.cell-prompt, figcaption:first-child, thead { break-after: avoid; }`), and keeps image and other
figures and equations whole (`figure.kind-image, figure.kind-other, .equation { break-inside:
avoid; }`); headings keep with the next by their styles' `keep_with_next`, which writes
`break-inside:avoid` too (§8.3). A caption's space on the side away from the figure's body is
written and collapses with `Figure`'s larger margin. The theme keeps the figures' alignment
(`.kind-image, .kind-other { text-align: center; }`) and `figure.figure { margin-inline: 0; }`;
since T110 it holds no caption or figure spacing, size, colour or label weight, since T112 no
list, definition list, quote or rule spacing, indent, border or colour, and since T113 no code,
inline code, prompt, equation or callout spacing, size, padding, colour or border (§5.3 item 1a),
and since T117 no div-class rules (`div.center`, `.small`, …: layer 0's styles, D50) and none of
its blanket print keeps (D45).

## 9. Page furniture (T86 HTML, T87 DOCX, T88 Typst; T90 image gap, T91 page background)

### 9.1 Model
A **slot** is `page.header` or `page.footer`; a slot has a **first-page** and a **rest** furniture
(§2.2, §3.1). A furniture lays out, top to bottom: the image (when any), the lines (`lines` as a
left column and `right_lines` as a right column when the latter is non-empty, whatever `align`
says, in every format (Word since T116's Word reading, §9.5; screen HTML's grid since T116's
review, `.w-furniture-lines:has(~.w-furniture-right)`, §9.3); otherwise one column aligned by
`align`), and the rule at its `position` (above everything for `above`, below for
`below`). The image's `gap` (§2.2; the paragraph spacing by default, §3.2) is the vertical space
between its bottom edge and the top of the first line's box (T90). That box started at the cap
height in Typst up to package `0.4.0`, at the ascender plus half the leading in HTML, and in Word
below the image line's descent and the line spacing Word then added above the text. The same value
therefore looked larger in HTML and larger again in Word: in the §11 letter the line's capitals
sat 0, 1.1 and 1.5 mm below the gap's end (PDF, HTML screen, Word's own PDF export; measured
4 Nov 2026, after the image paragraph took single line spacing, §9.5; Word's was 3.4 mm before).
From package `0.5.0` the PDF's box is §0.3's line box, which starts at the font's ascent as
Word's does, so its capitals sit about 1.2 mm below the gap's end (computed, not measured:
Source Sans 3 at 11 pt and 1.35 has 10.68 pt of its box above the baseline and capitals
7.26 pt tall). Since T116 printed HTML's margin boxes take out the half-leading by which Chrome
sets a line lower in its box (§9.3, C59), so the gap ends at the same line box in all three: case-x3's
line under a 40 mm image and a 3 mm gap reads 80.68 / 80.70 / 81.00 pt from the page top in Word's
model, the PDF and printed HTML (T116). Line text is plain
text with §9.2 placeholders; no inline markup (open point 6). Lines
inherit the furniture's `size`, `color`, `weight`, `italic` unless they set their own; their font
and line height are the `Header` or `Footer` style's, else the body's, in every backend (T116, D39,
C63), and so are the furniture's own `size` and `color` when it sets none (§3.2, D70, C120). The furniture's width is the text width (page width − left − right margin); the header's top
edge (its first line box's top, or its image's or rule's) is at `header_offset` from the page top,
the footer's bottom edge at `footer_offset` from the page bottom (backends that cannot honour an
offset exactly say so below). An unset offset is half of that side's margin in every backend (T116,
D37; `Page::offsets`). Furniture taller than the room its offset leaves inside the margin moves
Word's body and lies over the PDF's and HTML's (exception 37).

**Built-in furniture** (T116). Layer 0 declares the footer slot: `{page}`, centred, on every page,
page 1 included (D6), at the `Footer` style's 0.75em (8.5 pt) in `colors.muted` (the slot's own
`size` and `color` until D70, C120). Word, the PDF and printed HTML
draw it alike; screen HTML leaves it out (D40, exception 10). Until T116 each backend had furniture
of its own (Typst's `numbering: "1"` footer, DOCX's `PAGE` footer, the default theme's
`@bottom-center { content: counter(page) }` with page 1 unnumbered), which a declared slot
replaced; a resolved design no longer reaches them. A non-empty slot or variant from a layer above
layer 0 replaces layer 0's slot whole (D38): its alignment is §3.2's default, not layer 0's, and its
size and colour the `Footer` style's unless it sets them. An empty furniture removes a slot, the built-in number included.
The page background of §9.6 is not a slot: it is painted behind both slots and declares nothing.

### 9.2 Placeholders
`{page}` and `{pages}` inside a line's text become the current page number and the page count.
`segments` splits a line into `Text`/`Page`/`Pages`; any other `{…}` is literal text.

**Document keys** (T116, D38, C67). `{title}`, `{subtitle}`, `{author}`, `{date}` and `{meta.KEY}`
become the document's front matter as plain text, in every format and on screen as in print:
`{author}` every author's name in source order, joined with ", "; `{date}` as written; `{meta.KEY}`
any front-matter key by its top-level name: the fields the frontend keeps apart (`title`,
`subtitle`, `date`, `description`, `lang`, `author`/`authors` as `{author}`, `keywords` joined with
", ", and `abstract`, whose blocks print nothing) and every other key (`DocMeta.vars`), a string,
number or boolean as text and an array of those joined with ", ", anything else or a missing key
nothing. `Design::fill_document_keys`
(`src/design/document_keys.rs`) fills them once per document in the pipeline's `resolve_design`,
before `segments` splits the line, so each backend sees only text and `{page}`/`{pages}`; a
document value that holds `{page}` therefore becomes a counter. Other braces stay literal (`{Title}`,
`{meta}`, `{meta.}`). `writer check` warns (`design-furniture-key`, §10) when a line names a key
the document does not set or leaves empty. The Typst package expands only `{page}` and `{pages}`:
a template that calls `writer-doc` with a design of its own gets the document keys literally.

Placeholders `{page}` and `{pages}` in each backend: Backends:
HTML print → `counter(page)` / `counter(pages)` in the `content:` string list; HTML screen → `1` /
`1` (one continuous page); DOCX → `PAGE` / `NUMPAGES` fields through `docx::xml::formatted_field`
(cached result `1`; the begin, instruction, separator and end runs carry the line's run properties,
because Word formats a recomputed result like the field's runs, not like its cached result); Typst → `context counter(page).display()` / `context counter(page).final().first()`.

### 9.3 HTML (`design_furniture` helper, `layout_css` item 4; T86)
**Screen.** The context helper `design_furniture(slot, variant)` (`slot` = `"header" | "footer"`,
`variant` = `"first" | "rest"`) returns the furniture's HTML or `""`:
```html
<div class="w-furniture w-header w-header-first" data-align="center">
    <img class="w-furniture-image" src="asset:…" alt="" style="width:141.732pt;margin-bottom:10.205pt">
    <div class="w-furniture-lines">
        <p class="w-furniture-line" style="font-weight:600;color:#a96d4b">Generative Biology Institute</p>
    </div>
    <div class="w-furniture-lines w-furniture-right">…</div>
    <hr class="w-furniture-rule" style="border-color:#a96d4b;border-width:0.5pt">
</div>
```
(the rule precedes the image for `above`; `style` attributes carry only set values, except the
image's `margin-bottom`, its `gap`, or layer 0's `text.paragraph_spacing` when unset (D70, C124);
the image is registered as an asset).
The default theme's `document.html` (T86's one asset change) calls
`{{ design_furniture("header", "first") }}` before `html.main` and `{{ design_furniture("footer",
"first") }}` after it. A slot to which no layer above layer 0 gives content renders nothing (T116,
D40; `FurnitureSlot::on_screen`): the built-in page number has no place on one continuous page, so
a document without furniture of its own gets no screen furniture, as before T116, and an empty
`first` or `rest` of the user's only trims layer 0's slot, which stays off screen. The outer `div`
takes the `Header` or `Footer` style's `font-family` and `line-height` when the style sets them,
else inherits the body's, as the margin boxes, the PDF and Word do (D39). Screen CSS in
`layout_css`, written only when a layer above layer 0 gives a slot content (`FURNITURE_GRID`,
`furniture_grid()` since D72, C134, its gap `CONSTANTS.furniture_gutter`): `.w-furniture {
display: grid; grid-template-columns: 1fr auto; gap: 0 1em; … }`,
`.w-furniture[data-align=…]`, `.w-furniture-lines:has(~.w-furniture-right) { text-align: left;
}` (the left column is flush left beside a right column, whatever `align` says, §9.1),
`.w-furniture-line { margin: 0; }`, and `@media print { .w-furniture { display: none; } }` so
the print path below owns printing. Themes may style or hide the classes.

**Print, `print = "margin-boxes"` (default).** For each slot and page class, a margin-box rule:
`@page :first { @top-center { … } }` for `first` and `@page { @top-center { … } }` for `rest`; each
box of the slot's edge that the furniture leaves unused writes `content: none`, so the theme's own
margin-box rule does not show through (an empty furniture clears all three).
The box is `@top-left` / `@top-center` / `@top-right` by `align` (`@bottom-*` for the footer); with
`right_lines` the left lines go to `-left` and the right lines to `-right` regardless of `align`.
Each box (`margin_boxes`): `content: "line 1\A line 2" counter(page) "…"` (segments concatenated;
`\A` between lines; `white-space: pre-line`), `font: <weight> <italic> <size>/<line-height>
<family>` with the `Header` or `Footer` style's family and line height, else the body's (T116,
C63), `color`, `text-align`, and `vertical-align: top` for top boxes, `bottom` for bottom boxes; no
`width` (margin boxes size themselves from their content). Since T116 (C59) the margins put the
lines where the PDF puts them. The near margin (`margin-top` of a top box, `margin-bottom` of a
bottom one) is the offset less c for a header and plus c for a footer, c being how much lower
Chrome sets a baseline in its line box than the PDF and Word do (`line_shift`: the `hhea` ascent
and descent of `metrics.toml` rounded to CSS px as Chrome rounds them; 1.401 pt at 8.5 pt / 1.6,
2.166 pt at 11 pt / 1.6), or the offset less half the rule's width when the rule lies on that side.
The far margin is the rest of the page margin: less the tallest column's lines, the image, its gap
and the rule with their paddings, and 1 pt to spare (`BOX_SLACK`; a box its content fills exactly
is laid out from the top), the same in a `-left` and a `-right` box, so that their first lines sit
side by side (R13 row 5.32). It may be negative: furniture taller than its margin then reaches over
the body (exception 37). The image becomes the first box's `background: url("…") no-repeat <align>
top <y> / <width> auto` (`bottom <y>` in a footer; an SVG sized by its content carries its view,
§4.5, so the URL is quoted, and has its height for `auto`) with `min-width: <width>` and
`padding-top: <image height + gap>` (height from the image's natural size and the width, read
with `natural_size` (§4.5; a missing `width` is the natural one, no wider than the text, T110); an
unset gap is `text.paragraph_spacing`). The rule is a `border-top`/`border-bottom: <width> solid <color>`
on both boxes, so that a two-column rule runs on, with `padding` 0.3em − c − w/2 between it and
the lines below it and 0.3em + c − w/2 between the lines and a rule below them (T86's 4pt until
T116). Per-line
weight/colour cannot be expressed in one `content:` string: lines whose own `weight`, `italic`,
`size` or `color` differ from the furniture's are rendered with the furniture's values in margin
boxes (documented limitation; `fixed` mode honours them). The margins of `@page` come from §5.3
item 2, so the boxes have room; the reference engine is Chromium's print (presenter's). The boxes
of a slot only layer 0 sets (`FurnitureSlot::part`: no layer above sets the slot or its offset)
come in `defaults_css`, before the theme's CSS (R13 D16), so a theme's own margin-box rules win
over the built-in page number; the others, a built-in slot a user trimmed among them, come in
`layout_css`, after it (T116).

**Print, `print = "fixed"`.** No margin boxes; the screen furniture of the **`rest`** variant is
also printed with `position: fixed; left: 0; right: 0; top: <header_offset>` (`bottom:
<footer_offset>`), which Chromium repeats on every printed page, and the `first` variant prints
once in flow. Placeholders print as `1`. The printed copy is the screen markup, so it takes the
`Header` or `Footer` style's font and line height as the screen does. Choose it for furniture with
images per line or mixed weights; choose margin boxes (default) for page numbers and distinct
first pages. Its limits (exception 9; T116): a fixed box lies in the page area, so its offset
counts from the `@page` margin's inner edge, not the paper's edge, and the `rest` copy prints on
page 1 too, beside the `first` variant. The margin boxes of a side whose slot prints fixed are
cleared (`content: none`); a slot with no content from a layer above layer 0, the built-in page
number, trimmed or not, prints as margin boxes in this mode too.

### 9.4 Typst (`writer-doc`, `writer-furniture` in `lib.typ`; T88)
Since T116 (C58) a declared slot is the page's own `header` or `footer` (`furniture-layout`),
under Typst's default `header-ascent` and `footer-descent`: `furniture-slot`'s box fills the
marginal area they leave, from the page edge, so the offset still counts from the edge and a
template's own header or footer keeps Typst's default place. The footer side is always set (layer
0 declares it); an explicitly empty slot is `none`, and an undeclared header is left out, so a
template's or `.typ` source's own header set before `writer-doc` stays. `layout`'s `numbering:
"1"` stays: beside explicit marginals Typst draws no number of its own, the PDF keeps its
`/PageLabels`, and the furniture is tagged `/Artifact /Type /Pagination` (`/Subtype /Header` or
`/Footer`). Until T116 a declared slot set `page(header: none,
footer: none, numbering: none)` and `page(background: context { … })` placed both slots, the way
the §11 letter's hand-written `letterhead.typ` does; every baseline is where that placement put it.
```typst
#let writer-furniture(spec, text-width, spacing: 1.2em, line-height: none, font: none, design: (:)) = context {
    // spec: the §3.3 furniture dictionary; returns content: optional rule above,
    // block(below: gap, image(spec.image.path, width:)) with gap = spec.image.gap * 1pt or
    // `spacing` when null, width = spec.image.width, else calc.min(natural_width, text width)
    // (§6.1, T110), else auto, grid(columns: (1fr, auto)) of lines / right_lines joined by
    // linebreak(), optional rule below; text(size:, fill:, weight:, style:) per line;
    // set text(..line-edges(design, line-height, face)) and set par(leading: 0pt), so the
    // lines are §6.2's line boxes at the design's `text.line_height` pitch and the
    // furniture's own size and font (package `0.5.0`; a `design:` argument carries the
    // design whose `lines` table holds that font's metrics).
}
#let furniture-slot(settings, name) = context {
    // the variant for this page: `first` on page 1, else `rest`; none → no header or footer
    let margin = furniture-margin(settings)          // the margins writer-doc set
    let edge = if header { margin.top } else { margin.bottom }
    let offset = if offset == none { edge / 2 } else { offset * 1pt }   // T116, D37
    let content = writer-furniture(chosen, text-width, spacing: furniture-gap(settings),
        line-height: <the Header / footer style's, else settings.line-height>,
        font: <that style's font>, design: design)
    // a box filling Typst's marginal area (the margin less `header-ascent` or
    // `footer-descent`, from the edge); inside it a page-high box hangs from the offset, so the
    // margin caps neither an image nor furniture taller than the margin (exception 37)
    let gap = if header { page.header-ascent } else { page.footer-descent }
    let gap = gap.ratio * edge + gap.length
    box(width: text-width, height: edge - gap, place(if header { top + left } else { bottom + left },
        dy: if header { offset } else { -offset },
        box(height: page.height, align(if header { top } else { bottom }, content))))
}
#set page(..if declared("header") { (header: slot("header")) } else { (:) },  // else the template's
          footer: slot("footer"),
          background: furniture-background(settings))   // only with a [page.background] image
```
From package `0.4.0`, `writer-furniture` also takes `font: none`, and the header slot's lines take
the `font` and `line_height` of a design style named `Header`, the footer slot's those of
`footer` (§8.7), each in place of the document's when the style sets it: the styles Word uses for
the same lines (§9.5), so one table sets their pitch in both. Their other keys are not applied in
the PDF (a line's own `size`, `color`, `weight` and `italic` come from the furniture table).

From package `0.5.0` (T98) the furniture's lines are line boxes (§6.2), and the distances are
measured to the boxes, as in Word: the footer's bottom edge at `footer_offset` is the bottom of
its last line's box (0.4.0 put that line's baseline there, one descent lower), the header's top
edge is the top of its first line's box, and the image's `gap` ends at the top of the first
line's box (§9.1; an unset gap stays the paragraph spacing, else `1.2em` of the furniture's
text). `writer-furniture` sets `block(above: 0pt, below: 0pt)` inside itself, so the body's
block spacing does not reach its parts.

An unset `header_offset` is half of the top margin and an unset `footer_offset` half of the bottom
margin (T116, D37), as in HTML and Word; `furniture-slot` halves the margin `writer-doc` sets, so a
template's own `margin:` moves the furniture with it. Until T116 they were 30 % of the margin
(Typst's own `header-ascent` default, expressed as an offset from the edge). The built-in design
(`writer-defaults.json`) declares layer 0's footer, so a template that calls `writer-doc` without
writer's input numbers its pages as writer does; with a design that has no footer slot (a
template's own), `furniture-layout` leaves Typst's own header and footer, and `numbering: "1"`
draws Typst's own number, centred at the text's size. A slot without a `size` or `color` (the
resolver gives it the `Header` or `Footer` style's, §3.2) is set in the text around it:
`furniture-slot`'s `0.75em` for a footer went with D70 (C120).
Rules: `line(length: 100%, stroke: width * 1pt + rgb(color))`; `{page}`/`{pages}` per §9.2; `align`
→ `align(..)` inside the block. Rules occupy a separate block with a 0.3em
clearance from adjacent text. Image paths are the virtual `/__assets/…` paths
of §3.3. The World mounts those reserved paths for both project code and
`@writer/doc`, whose image calls otherwise retain the package root. In a
`--format typ` export (§6.7) the main file replaces them with `path(..)`
values, which `image()` resolves against the main file.

### 9.5 DOCX (`src/docx/design.rs`, `reference.rs`; T87)
Generated parts: `word/header<k>.xml` and `word/footer<k>.xml` with k the smallest free index
(docx-output.md §6.2's rule), one part per **distinct** furniture: the `first` part referenced
`w:type="first"` and the `rest` part `w:type="default"` when they differ (then `w:titlePg`), else one
`default` part; an empty furniture is an empty part (`<w:hdr><w:p/></w:hdr>`), which is how a
declared empty footer removes the page number. Since `titlePg` applies to both
slots, a shared slot also references its single part as `first` when the other
slot differs. Retained `evenAndOddHeaders` settings similarly alias continuation
parts as `even`. The rule and image paragraphs take the slot's style (`w:pStyle` Header / Footer,
as the lines do) and set their own spacing explicitly, so neither that style nor the document
defaults (`text.paragraph_spacing` after, `text.line_height`, a body-size paragraph mark) push the
lines away from them: `w:spacing w:before="0"`, `w:contextualSpacing w:val="0"` (a style with
space keys sets it, §8.5, which would drop the image's gap before a line of the same style) and a
one-point paragraph mark, `w:rPr/w:sz w:val="2"`. Part body, in order:
- rule `above`: a paragraph with `w:pPr/w:pBdr/w:top w:val="single" w:sz="<eighths>" w:space="<pt>" w:color="rrggbb"`,
  `w:spacing w:after="0" w:line="20" w:lineRule="exact"` and a `w:sz w:val="2"` empty run (the
  reference document's own construction: a one-point paragraph). `w:space` is clamp(round(0.3 ×
  size − 1 − w/2), 0, 31) points for the furniture's `size` and the rule's width w (T116, C62; 1
  until then), so that the stroke's centre lies 0.3em from the adjacent line's box, as in the PDF
  and HTML: case-x2's header rule at 54.86 pt in Word's model against the PDF's 54.92;
- image: a paragraph (`w:jc` from the image's or furniture's align; `w:spacing w:after` from the
  image's resolved `gap`, else the document defaults' `w:after`, and `w:line="240"
  w:lineRule="auto"`, so the line is as high as the picture) with an inline drawing in a
  one-point run
  (`wp:inline`, extent EMU from `width`, else the natural width of §4.5 no wider than the text (T110;
  GIF and WebP too, which Word gets as the renderer's PNG; a PDF, which has none, at the renderer's
  size), and the
  image's aspect ratio; `wp:docPr/@id` from
  `Ids.doc_pr`; `r:embed` → `word/_rels/header<k>.xml.rels` → `word/media/<name>`; content type
  by extension as docx-output.md §4.16 does for figures);
- lines: one `w:p` per line of `lines`, `w:pStyle` Header / Footer (`ensure`d; `footer` is a §2.3
  name, `Header` is a custom style based on Body Text unless the design, §8.1, or a reference defines it),
  `w:jc` from `align`, or `left` on every line's paragraph when `right_lines` is non-empty: the
  lines are then a left column whatever `align` says, as in the PDF and HTML (§9.1; T116's Word
  record found case-x4's second header line, which has no right partner, centred by the
  header's default `center`, 209.71 pt from the margin against the PDF's 0.00). The definitions writer generates, `footer` with §7.1's edits and the custom
  `Header`, carry `w:spacing w:before="0" w:after="0"`. Without it the lines would be a paragraph
  apart: `footer`, based on Normal, would inherit `text.paragraph_spacing` from the document
  defaults, and `Header` would inherit Body Text's spacing. With it they are a line apart,
  `text.line_height` at the line's size (§7.1), as the PDF and HTML set them.
  `[design.styles.footer]` and `[design.styles.Header]` keys merge over this attribute by attribute
  (§8.5), and a reference's definition wins entirely (§7.3). In the §11 letter, Word put the
  footer lines 8.75 mm apart before. Now they are 3.57 mm apart with Source Sans 3 readable and
  4.2 mm with the Calibri assumption of §7.4, against 3.2 mm in the PDF and 3.57 mm in HTML
  (measured 4 Nov 2026); with `right_lines`, line *i* of `lines` is followed by a tab run
  `<w:r><w:rPr>…</w:rPr><w:tab/></w:r>` and the runs of line *i* of `right_lines`, with
  `w:pPr/w:tabs/w:tab w:val="right" w:pos="<text width twips>"` (the reference document's layout);
  extra right lines get paragraphs of their own with the tab only. Runs carry `w:rFonts` (the
  `Header` or `Footer` style's font, else the body's, T116, C63; with a weight, the face's name,
  §7.4 "Faces", T117), `w:sz`, `w:color`, `w:b` (the face's bit), `w:i` from the line's resolved
  values, and each line's paragraph a mark `w:rPr` with the same font and
  the largest size on the line, which the tab run carries too, so that the style's own size (the
  footer's 8.5 pt) does not set the pitch of lines in another size (C63);
  `{page}`/`{pages}` are `PAGE`/`NUMPAGES` fields whose every run carries those properties (§9.2).
  Layer 0's `Header` style is written only when a header slot exists (T116);
- rule `below`: as above with `w:pBdr/w:bottom`.
`sectPr` references and offsets: §7.2 (an unset offset is half of that side's margin since T116,
`Page::offsets`). The header and footer distances are Word's own `w:header` and `w:footer`, which
Word measures to the part's first line box and from its last, as the PDF and HTML now place them
(R13 rows 5.20–5.22: case-x's header at 43.83 pt in Word's model against the PDF's 43.85). Word
moves the body's edge when a part reaches over its margin (exception 37). With a reference
document whose `sectPr` references parts, nothing is generated (§7.3).

### 9.6 Page background (`page.background`; T91)
**Model.** `page.background.image` is one image drawn at the page origin at the full page size,
behind the body, the furniture and whatever built-in furniture remains. `fit` is `cover` (scale to
fill the page and crop the overflow; default), `contain` (scale to fit inside the page; the page
colour shows elsewhere) or `stretch` (fill the page, ignoring the aspect ratio). `align` is one or
two of `top`, `bottom`, `left`, `right`, `center` in any order (`"center"` by default): the part of
the picture that `cover` keeps, and where `contain` places the picture; `stretch` ignores it.
`pages = "first"` (default) paints page 1 only, the cover case; `"all"` paints every page. The path
follows §1.3 and is a build input (§12); `referenced_files` and `register_images` include it, so
`design-image-missing`, `eject theme --design` and the Typst World treat it like a furniture image.
An empty `[design.page.background]` table removes an inherited background (as an empty slot does)
and resolves to `None`; a non-empty table must name an image. Nothing else changes: a background
declares no slot, so the slots stay as the layers set them (layer 0's page number since T116;
until then Typst kept `numbering: "1"` and DOCX the `PAGE` footer unless a slot said otherwise).

**Page colour** (`colors.background`; T116, C60, C61, D42). The colour fills each page edge to
edge, under the image above and the furniture, in all three formats. The PDF: `set page(fill:)`
(§6.2). Printed HTML: `defaults_css` adds `@page{background-color:var(--w-bg)}` and `@media
print{html{print-color-adjust:exact;-webkit-print-color-adjust:exact}}`, so Chrome paints the
sheet, margins and margin boxes included, whatever the reader's "background graphics" setting; the
screen keeps `body`'s `background-color: var(--w-bg)` (D42). Word: the colour, unless it is white
(layer 0's, the paper's), is a 1×1 sRGB PNG (`solid_png`: 8-bit RGB, `sRGB` chunk, 82 bytes)
anchored behind the page as the image below is, at `relativeHeight="0"` under the image's `1`,
stretched to the page (`a:stretch`, the page size in EMU) and marked decorative
(`adec:decorative` in `wp:docPr`'s `a:extLst`), so it needs no alt text (`colour_run`). It goes in
every header part the section references; a section without a header slot gets a header part for
it, holding the colour (and the image) in one paragraph of Word's minimum exact line, and
`pages = "first"` gives a first part with the colour and the image and a default part with the
colour. `w:background` is not used: it needs `w:displayBackgroundShape` and Word leaves it out of
print by default (open point 3). A reference document with a `sectPr` of its own gets no colour, as
it gets no furniture (§7.3). Measured once (docs/dev/xfmt-harness.md, "Page background (T116)"):
at 72 dpi every pixel of the PDF's and the printed HTML's margins and text area is the colour or a
glyph, none white.

**HTML** (`background_css`, `layout_css` item 5). Pure CSS on `body::before`, so every template
gets it without a helper call. Screen: `content:""; display:block; height:<paper height>;
margin-bottom:-<paper height>; background:url("<asset>") no-repeat <horizontal> <vertical> /
<size>; print-color-adjust:exact; -webkit-print-color-adjust:exact`, with `<size>` `cover`,
`contain` or `100% 100%` by `fit` (an SVG sized by its content fills the box, `100% 100%`, and
carries its view, which fits and aligns the drawing the same way, §4.5), paints the first paper height of the document (`page.paper`,
A4 when unset) behind the content that follows it. Print: `@media print { body::before {
position:absolute; top:0; left:0; width:100%; height:100%; margin:0 } }` for `first` (one box, on
the first page) and `position:fixed` for `all` (Chromium repeats fixed boxes on every page, as the
furniture `fixed` mode relies on); both assume a theme leaves `html` and `body` unpositioned, so
the box's containing block is the page area. Limitation: browsers ignore `background` on
`@page :first`, and absolute and fixed boxes are confined to the page area, so the printed image
stops at the `@page` margins; a theme that wants a bleed to the paper edge sets
`@page { margin: 0 }` (or `@page :first { margin: 0 }`) in its print CSS and pads the content
itself.

**Typst** (`background-image` in `lib.typ`; §9.4's `furniture-background`). Before the header and
footer, `place(top + left, box(width: page.width, height: page.height, background-image(spec)))`:
`image(path, width: 100%, height: 100%, fit:)` for `stretch` and for a centred `cover` or
`contain`; an off-centre alignment measures the image (`measure(image(path))`), scales it by the
larger (`cover`) or smaller (`contain`) of the page-to-image ratios and places it at `(page −
image) × factor` (0, 0.5 or 1 per axis) inside a `box(clip: true)`; Typst would otherwise cap a
picture with one forced dimension at the region and centre it. `pages` is tested with
`counter(page).get().first() == 1`.
When no slot is declared, `furniture-layout` sets `page(background:)` alone, so the built-in header,
footer and numbering stay.

**DOCX** (`background_run` and `with_anchor` in `src/docx/furniture.rs`). The picture is an
anchored drawing in the header part, the way Word stores a "behind text" picture: one run with
`<w:drawing><wp:anchor distT="0" distB="0" distL="0" distR="0" simplePos="0" relativeHeight="0"
behindDoc="1" locked="0" layoutInCell="1" allowOverlap="1">` (`relativeHeight="1"` since T116,
over the page colour's 0), `wp:simplePos 0 0`, `wp:positionH`
and `wp:positionV` `relativeFrom="page"` with `wp:posOffset` 0 (`contain`: the aligned offset),
`wp:extent` the page size in EMU (`pgSz` twips × 635; `contain`: the fitted size), `wp:effectExtent`
0, `wp:wrapNone`, `wp:docPr` (`Ids.doc_pr`) and the §9.5 picture body, with `a:srcRect` cropping
(thousandths of a percent) for `cover`. The run opens the part's first paragraph, right after its
`w:pPr`, so the furniture keeps its place; a part without furniture holds one paragraph of Word's
minimum exact line (`w:spacing w:before="0" w:after="0" w:line="14" w:lineRule="exact"`, 0.7 pt)
with the run. The media part and relationship are registered like furniture images (§9.5).
`pages = "first"` forces `w:titlePg` (§7.2) and a first-page header part even when no header slot is
declared: an undeclared slot gets a part holding the picture alone, referenced `first`; a declared
slot whose `first` and `rest` agree is split into a first part with the picture and a default part
without it. `pages = "all"` puts the picture into every header part (a part of its own, referenced
`default` and, under `titlePg`, `first`, when no slot is declared). `furniture::generate` runs
whenever a background is declared, even without slots. With a reference document whose `sectPr`
references parts, nothing is generated (§7.3).

## 10. Diagnostics (`src/check/design.rs` new; codes in the `check` report, T80 for the first four, T85 for `design-style-unused`, T83/T82 for `design-shadowed`)
| code | level | when |
|---|---|---|
| `design-font-file` | error | a `fonts.<role>.files` path does not exist (also a build error, §4.3) |
| `design-image-missing` | error | a furniture or page background image path does not exist (also a build error) |
| `design-paper-unknown` | error | D72 (C132): `page.paper`, or a non-empty `[pdf] paper`, is not a name Typst's `page(paper:)` takes (`design::known_paper`: one of its names, in lowercase, so `"A4"` is refused). The message names the source, `[pdf] paper` with the front matter or the project file, or `[design.page] paper` with its origin, and adds `did you mean "a4"?` when the lowercase name is known. Also a build error, for every format: the PDF failed on such a name, and HTML, Word and LaTeX drew A4 for it |
| `design-theme-unavailable` | warning | §1.4: the theme could not be resolved for a non-HTML target; the design was merged without it |
| `design-font-metrics` | warning | `check` with a DOCX or PDF target: a family of the user's design (§7.4's families) whose line metrics neither the bundled table nor a font source holds; one per family. Word's lines then assume Calibri's single line (T106) |
| `design-font-family` | warning | `check --target pdf`: a declared family (with no files) is not in the World's font book after §6.5 (`FontBook::contains_family` queried with a lower-case family name, matching Typst font selection) |
| `design-style-unused` | warning | a `[design.styles]` name that no `Div` of the document selects (§8.2) and that writer's own paragraphs and runs do not select (`docx::styles::writer_selects`: a docx-output.md §2.3 paragraph name or `Header`, §8.1; `vocabulary_character`: a §2.3 character name, such as `Verbatim Char` or `Subcaption`, since D70); evaluated on the resolved IR |
| `design-style-reserved` | warning | D72 (C133): a `Div` whose `custom-style` or a class names an element style (§8.1, `design::ELEMENT_STYLES`, by normalised key), which no format gives a div: `'Callout' is the style writer gives callouts; a div cannot take it`. Once per such div, at its line, for the first such name; `check` alone, never a build's warning or failure; evaluated on the resolved IR, notes included. Since D74 (C154) a class that is one of writer's HTML markup classes is left to `design-class-reserved`, so a div gets one warning: `::: equation` and `{.callout-title}` warn there, `::: Equation`, `::: source-code` and `custom-style="Callout"` here |
| `design-class-reserved` | warning | D74 (C153, C154): a `Div` with a class that writer's HTML gives its own markup (`html::emit::is_markup_class`, §8.1), which HTML's theme and design CSS may style the div as, where the PDF and Word do not: `'equation' is a class writer's HTML gives its own markup: HTML may style this div as that markup, the PDF and Word do not; rename the class`. A class that names the div's own layer-0 style (`::: title`, `::: box {.figure}`, by normalised key) is a style selection and gives none (C155); a user's style of a markup class's name is not, and its div warns (C159). Once per such div, at its line, for its first such class; `check` alone, whatever the targets, never a build's warning or failure; evaluated on the resolved IR, notes included. `design-style-multiple` leaves out a name that came from such a class |
| `design-style-multiple` | warning | T117 (C81, D49): a `Div` whose `custom-style` and classes name more than one `[design.styles]` name (§8.2's matching, layer 0's div classes included); only the first applies in HTML, the PDF and Word (LaTeX applies every class, §0.4 exception 42), and nesting one div in another combines them. Once per such div, at its line, and only when a target other than LaTeX is selected; evaluated on the resolved IR, notes included |
| `design-shadowed` | note | per target: a `[docx] reference_doc` whose `sectPr` or style names override design keys (names the parts: "page setup", "styles: Recipient, Date", "header/footer"; "hyphenation" when its `settings.xml` has a `w:autoHyphenation` and a layer above layer 0 sets `text.hyphenate`, T118, C85); a `[pdf] template` that does not import `@writer/doc` while a design is declared |
| `design-furniture-key` | warning | T116 (C67): a header or footer line names a document key (`{title}`, `{subtitle}`, `{author}`, `{date}`, `{meta.KEY}`) that the document does not set or leaves empty, so it prints nothing; once per key and variant (`page.footer` where both variants are one, else `page.footer.first` / `.rest`), read from the slots before the pipeline fills the keys (`Design::view(APPLIED)`) |
| `design-furniture-overflow` | warning | T116 (D41, exception 37): a header or footer variant reaches past its margin from its offset (`Page::offsets`): the image (its width's height, else its natural height), the image's gap when lines follow, the lines at the `Header`/`Footer` style's line height (else `text.line_height`), the taller of the two columns, and a rule's 0.3 em plus its width. Word moves the body's edge; the PDF and HTML draw over the body. Layer 0 alone never triggers it |
Config errors of §4.4 fail `check` and `build` alike. `check` without `--target` runs the
target-specific rows for every configured target.

## 11. Worked example: the Letters letterhead
The Letters template (an HTML theme with a hand-written `document.html`, `letter.css`, a Word
`reference.docx` and a hand-written `letterhead.typ`) expressed as one design. Geometry:

| quantity | design | pt | twips (DOCX) | source today |
|---|---|---|---|---|
| body size | `"11pt"` | 11 | sz 22 | `letter.css` `html { font-size: 11pt }`, Normal sz 22, `text(size: 11pt)` |
| line height | `1.35` | 14.85 pt pitch: leading 7.59 pt = 14.85 − 7.26, Source Sans 3's 0.66 em cap height at 11 pt (§6.2) | line 228 auto (§7.1) | `line-height: 1.35`; `par(leading: 0.55em)`, which drew 13.3 pt lines |
| paragraph spacing | `"3.6mm"` | 10.205: `par.spacing` 17.8 pt = 7.59 + 10.205, a 25.05 pt baseline step across a break (§6.2) | after 204 | `main p { margin: 0 0 3.6mm }` (reference: after 160) |
| margins | top `"50mm"`, sides `"22mm"`, bottom `"38mm"` | 141.732 / 62.362 / 107.717 | 2835 / 1247 / 2154 | `@page { margin: 50mm 22mm 38mm }`; `pgMar` of `reference.docx` |
| header offset | `"17mm"` | 48.189 | header 964 | `.letterhead { top: 17mm }`; `pgMar/@header="964"` |
| footer offset | `"10mm"` | 28.346 | footer 567 | `.legal-footer { bottom: 10mm }` (reference: 737) |
| logo width | `"50mm"` | 141.732 | 1800000 EMU | `.letterhead img { width: 50mm }`; `wp:extent cx="1800000"` |
| logo to institute line | unset (`gap`): the paragraph spacing | 10.205 | after 204 | `.institute-name { margin-top: 3mm }`; header `w:spacing w:after="120"`; `letterhead.typ` places the line 4 mm below the logo |
| ink / copper / footer grey | `#242424` / `#a96d4b` / `#575757` | | | `--ink`, `--copper`, `.legal-footer { color: #575757 }` |

`theme/theme.toml` of the letter theme (paths relative to the theme directory):
```toml
name        = "letterhead"
description = "Institute letterhead: first-page logo, compact continuation header, legal footer"

[styles]
entries    = ["styles/letter.css"]   # screen sheet, link colours, anything the design does not express
code_theme = "none"

[design.fonts]
body    = { family = "Source Sans 3", files = [
    "assets/fonts/SourceSans3-Regular.ttf", "assets/fonts/SourceSans3-Italic.ttf",
    "assets/fonts/SourceSans3-SemiBold.ttf", "assets/fonts/SourceSans3-Bold.ttf",
] }
heading = "Source Sans 3"

[design.text]
size              = "11pt"
line_height       = 1.35
paragraph_spacing = "3.6mm"
justify           = false

[design.colors]
text   = "#242424"
accent = "#a96d4b"
muted  = "#575757"
link   = "accent"

[design.page]
paper         = "a4"
margin        = { top = "50mm", right = "22mm", bottom = "38mm", left = "22mm" }
header_offset = "17mm"
footer_offset = "10mm"

[design.page.header.first]
image  = { src = "assets/logo.png", width = "50mm" }
lines  = ["Generative Biology Institute"]
color  = "accent"
weight = "semibold"

[design.page.header.rest]
lines  = ["EIT Oxford | Generative Biology Institute"]
size   = "10pt"
color  = "accent"
weight = "semibold"

[design.page.footer]
rule  = { position = "above", color = "accent", width = "0.25mm" }
size  = "7.5pt"
lines = [
    { text = "Ellison Institute of Technology, Oxford Limited", weight = "bold" },
    "Registered Office: Winchester House, The Oxford Science Park,",
    "Heatley Road, Littlemore, Oxford, OX4 4GE, United Kingdom.",
    "Company No. 13773507 | Registered in England and Wales",
]
right_lines = ["+44 1865 649525", "oxford@eit.org"]

[design.styles.Recipient]
space_after   = "6mm"
line_height   = "12.1pt"
keep_together = true

[design.styles."Inside Address"]
keep_together = true

[design.styles.Salutation]
space_before = "6mm"
space_after  = "3mm"

[design.styles.Date]
size        = "10pt"
space_after = "3mm"

[design.styles.Closing]
space_before   = "6mm"
space_after    = "8mm"
keep_with_next = true

[design.styles.Signature]
space_before  = "0mm"
space_after   = "0mm"
line_height   = "12.1pt"
keep_together = true
```
(`"12.1pt"` is the reference document's `w:line="242" w:lineRule="exact"`. The footer's
`line-height: 1.3` of `letter.css` has no key: furniture lines take the body line height; open
point 7.) `writer.toml`:
```toml
[document]
lang = "en-GB"

[build]
targets = ["html", "pdf", "docx"]

[html]
theme = "theme"

[pdf]
system_fonts = false        # the design ships its fonts: byte-identical PDFs
```
and `letter.md` keeps its directives: `:::recipient {custom-style="Recipient"}` (or just
`:::recipient`), `:::salutation`, `::::closing` with `:::signoff {custom-style="Closing"}` and
`:::signature`. What each backend produces once every task of M8 is done:
- **HTML** (T81, T85, T86): `tokens_css` with four `@font-face` rules and `:root { --w-font-body:
  "Source Sans 3", …; --w-font-heading: …; --w-font-size: 11pt; --w-line-height: 1.35; --w-text:
  #242424; --w-muted: #575757; --w-accent: #a96d4b; --w-link: #a96d4b; }`; `layout_css` with
  `[data-writer-document] { text-align: start; }` and `:where([data-writer-document]) p {
  margin-block: 0 10.205pt; text-align: inherit; }` (T104), `@page { size: A4;
  margin: 141.732pt 62.362pt 107.717pt 62.362pt; }`, six `[data-style="…"]` rules, the screen
  furniture classes, `@page :first { @top-center { content: "Generative Biology Institute";
  background: url(asset:…) no-repeat top center / 141.732pt auto; … } }`, `@page { @top-center {
  content: "EIT Oxford | Generative Biology Institute"; … } }`, `@page { @bottom-left { content:
  "Ellison Institute …\A Registered Office: …\A …"; border-top: 0.709pt solid #a96d4b; … }
  @bottom-right { content: "+44 1865 649525\A oxford@eit.org"; … } }`. The theme's `document.html`
  shrinks to the sheet and `html.main` plus the two helper calls; `letter.css` keeps the sheet
  dimensions and screen padding only.
- **PDF** (T82, T84, T85, T88): no `[pdf] template`; `writer-doc` sets Source Sans 3 11pt, leading
  7.59pt and spacing 17.8pt (14.85 pt lines and 25.05 pt across a paragraph break, as in HTML and
  Word; §6.2), fill `#242424`, A4 with the margins, no page numbering, a `background`
  that places the logo and institute line at 17mm on page 1 and the compact line on later pages,
  and the footer block (rule, four left lines, two right lines, 7.5pt, `#575757`) 10mm above the
  bottom edge; `writer-div(style: "Recipient", classes: ("recipient",))[..]` renders a
  non-breakable block with 6mm below, `Closing` a sticky block. The four `.ttf` files are in the
  World, so `system_fonts = false` is byte-identical across machines. `letterhead.typ` becomes
  unnecessary (or stays as a BYO template that delegates).
- **DOCX** (T83, T85, T87): no `reference_doc`; generated `styles.xml` with Source Sans 3 in
  `rPrDefault`, sz 22, color 242424, `pPrDefault` spacing line 324 auto after 204, Body Text
  spacing before 0 after 204 (§7.1); headings in Source Sans 3; six appended paragraph styles (`Recipient`: keepLines, after 340, line 242 exact,
  contextualSpacing; `Closing`: keepNext, before 340, after 454; `Date`: the built-in definition
  with sz 20 and after 170 laid over it; …);
  `sectPr` with `pgSz 11906×16838`, `pgMar top=2835 right=1247 bottom=2154 left=1247 header=964
  footer=567`, `titlePg`, `header1.xml` (first: centred logo drawing 1800000 EMU wide + centred
  semibold copper "Generative Biology Institute"), `header2.xml` (default: the compact line, sz 20),
  `footer1.xml` (both page classes: `pBdr/top` copper rule, four Footer paragraphs with right tab
  at 9412 twips carrying the phone and email). The reference document is no longer needed; keeping
  `reference_doc = "theme/reference.docx"` makes §7.3 apply: its styles and section win, and
  `check` says so.

## 12. Live reload and watch
`theme.toml` and `writer.toml` stay `Content` (live-reload.md §6.2): a design change rebuilds every
target. Files referenced by the design (`Design::referenced_files()`) join the watch set as content
inputs (`InputRole` content; pipeline `accessed` inputs) even when they lie under a theme's
`assets/` (which §6.2 would otherwise classify as `Css`), because a font or logo change must rebuild
PDF and DOCX too. `set_inputs` receives a new map only when the serialized design changes (§6.1),
so an edit elsewhere keeps the Libraries.

## Open points (each with the recommended answer)
1. **Embedding fonts in DOCX.** Recommended: a later task (`w:embedRegular` in `fontTable.xml`
   with ODTTF obfuscation, `[docx] embed_fonts = true`); names only for now (§7.4).
2. **Dark-mode colours.** Recommended: later, as `[design.colors.dark]` emitted inside
   `@media (prefers-color-scheme: dark)` in `tokens_css`; until then the theme's dark block wins
   (§5.2) and a light-only design sets `color-scheme: light` in its CSS.
3. **`colors.background` in DOCX.** Resolved (2026-11-29, T116, C61): applied, as a 1×1 sRGB
   picture stretched behind each page from the header parts (§9.6), not as `w:background`, which
   needs `w:displayBackgroundShape` in settings and which Word leaves out of print by default.
   White, layer 0's, writes nothing.
4. **Last-paragraph margin inside a styled div (HTML).** Resolved (2026-11-21, §8.3; T99): a
   style that sets `space_after` gets `>:last-child{margin-bottom:0}`, one that sets
   `space_before` gets `>:first-child{margin-top:0}`, so a set space is the whole space at that
   edge, as in Word and the PDF. Since D71 the `space_after` rule reaches the last block at any
   depth, and a style that sets only `space_before` writes `P` below (C127, C128; point 18).
5. **Exports and design files.** Resolved (2026-11-09, §6.7): `--format typ` copies design fonts
   and images into the export tree and writes `<stem>_assets/writer-design.json`, which the main
   file passes as `writer-doc(design:)`.
6. **Inline markup in furniture lines.** Recommended: plain text now; a later task may parse lines
   as Markdown inlines when a `markdown = true` key is set on the furniture.
7. **Furniture `line_height`.** Recommended: add `line_height` (LineHeight) to the furniture table
   in T86–T88 if the letter's footer needs it; §2.2 omits it so the first cut stays small.
8. **Page numbers only on multi-page documents** (the Letters Typst file). Recommended: no key;
   `{pages}` is available and a BYO template may add the condition.
9. **`writer init`.** Recommended: unchanged; the scaffolded child theme does not declare a design
   (the ejected theme's commented block, §4.2, is the discovery path).
10. **Package version bump** (§6.4, `0.1.0` → `0.2.0`). Recommended: bump, because ejected and
    installed packages must expose `writer-div` for exported sources to compile.
11. **Div spacing in the PDF.** Resolved (2026-11-21, §0.3, §6.2, §8.4; T98, package `0.5.0`):
    divs, vocabulary styles and paragraphs share one model, spaces between line boxes with the
    larger of two adjacent spaces holding, which is what Word shows. §6.3 carries the
    contract-change note.
12. **Word's `basedOn` chains in the PDF and HTML.** §8.7 reproduces the heading and caption
    chains by rule order and `TOC Heading` by laying `Heading 1` under it; the title parts inherit
    `Title`'s alignment only (in HTML too, §8.8), and a key that only `Heading N Unlisted` sets
    reaches the contents title. In Word a part also takes `Title`'s line height, weight and
    colour when its own style leaves them unset (R12 §8). Recommended: leave as documented; a
    theme sets the key on each style, which also reads better.
13. **Vocabulary styles in HTML.** Resolved (2026-11-21, §8.8; T99): `layout_css` generates the
    rules. They are layout rules, so they come after the theme's entries and beat an entry's rule
    of the same specificity for the keys the style sets (§5.4); the recommendation of
    specificity zero was dropped, because a theme's generic `h1 { … }` would then hide the
    design and the three outputs would disagree again (decision for the maintainer's sign-off,
    R12 §7).
14. **Tight lists and `Compact`.** Resolved (2026-11-26, T112, R13 D17): a tight list's items
    take Word's new `List Item` style, written from `[design.lists] tight_spacing` (§0.4), and
    the PDF and HTML take the same key; `Compact` is the table cells' alone (T114).
15. **A weight Word cannot select.** Resolved (2026-12-02, T117, C76–C78): DOCX chooses the face
    from `font` plus `weight` among the family's readable faces, read from the PDF's font sources,
    and names it by its legacy family with its own `w:b` and `w:i` (§7.4, "Faces"), so a theme
    writes `weight = 600` and Word sets Source Sans 3 SemiBold where its file is readable. Naming
    the face (`font = "Source Sans 3 SemiBold"`, §8.7) still works. A family with no readable file
    keeps the family name and `w:b` from 600 (D52).
16. **Blocks outside §0.3's model.** Since M9 every block writer emits is in the model at layer
    0: T109 brought headings in, T110 figures, T112 lists, quotes, rules and definitions, T113
    code, notebook cells, callouts and equations, T114 tables, outside a figure too, T115
    footnotes, T116 the furniture and T117 the div classes (an undeclared heading now sits where
    Word's model puts it in the PDF too: case-y's `##` 54.08 / 54.07 pt below the paragraph
    before, where R12 measured an undeclared `Heading 3` at 29.0, 30.9 and 42.7 pt). What
    stays outside is listed as §0.4's exceptions: a bordered or boxed div around a table
    (exception 44), a keep-only div's edges in the PDF (41), text keys other than alignment and
    size inherited in Word (43), LaTeX (21, 34, 38, 42, 49), and the page breaks themselves (3).
    T118 retired emphasis inside italic text (45, C92).
    Recommended: settle exception 44 with a Word reading (R13 D53).
17. **Headings under `justify`** (T118's Word reading). Resolved (2026-12-03, D64, C103, C104;
    §0.4's follow-up to T118 and T119): headings and the contents are never justified in any
    format, and follow a container aligned left, centre or right; a heading style's own `align`
    wins (C110). The premise was wrong: the PDF did not leave headings ragged. Typst lays a
    heading out as wide as its widest line, so a wrapped heading was justified to it and only a
    one-line heading looked ragged; HTML justified a heading that wraps (an `h1` in the probe),
    and Word every heading, since `w:jc` `both` sits in `pPrDefault` and the heading styles set
    no `w:jc`. Now the PDF sets `show heading: set par(justify: false)`, HTML a rule with no
    specificity, and Word `w:jc` `left` on the heading and contents styles under `justify`, as
    `Source Code` has since T118.
18. **End-of-container spacing** (pre-existing; found in the review of the follow-up to T118 and
    T119). The last block of a quote or of a spaced design div disagrees between formats:
    - a table that ends a div spaced 10 pt stands `H+6.50` from the next paragraph (the PDF 34.60,
      HTML 41.10);
    - a definition list that ends one, the PDF 27.60 against HTML's and Word's 30.25;
    - one that ends a div spaced 40 pt, `W−27.34` (Word drops the div's space after);
    - a table that ends a quote (tests/xfmt/t119/b5), `H+3.85`: HTML lets the table's space after
      out of the quote, which puts b5's printed mean outside tolerance.

    Also in j1, the first line of a wrapped bold heading in a `center` or `right` div stands 1.90
    and 3.04 pt further right in the PDF than in HTML (the same with justification off and in plain
    bold Typst text). Recommended: a later task that applies §0.3's collapse to a container's last
    child, as C106 did for its first.
    Resolved (2026-12-06, D71, C127–C130): HTML's last-child rule reaches any depth and a
    before-only style keeps P below (C127, C128); in Word a container's space after replaces its
    last block's (C129); j1 was the harness reading Typst's trailing space (C130). Exception 57
    keeps HTML's nested case. D71's review added a loose item's and a definition's bottom (C136),
    Word's rule and callout at depth (C137, C138) and an empty div (C139).

Points 19–25 are literals that T121's guard test found and allowlisted as `open (point N)`
(`tests/no_presentational_literals.rs`; §0.4's T121 and T122 paragraph). Each repeated a value the
design governs, or held one no key did, and settling it changed a snapshot, `writer init`'s
project, layer 0's output or the resolve order, so none was changed with T121. D70 settled all
seven as recommended (§0.4, "One value, written once"): the rows of points 19–22, 24 and 25 left
the allowlist, and point 23's stay under exception 56.

19. **`writer init`'s line length** (T121). The scaffold's child theme,
    `assets/scaffold/theme/styles/custom.css`, sets `--w-measure: 46rem`. It repeats
    `[design.text] measure` (layer 0's 42em) with another value, and as a theme entry after the
    design's tokens (D16) it overrides that key on screen in every project `writer init` makes;
    `tests/cli_init.rs` checks for it, and the guide's customization page shows the same line in
    its child-theme example. Recommended: drop the line from the scaffold and the test, and from
    the guide's example, so that a new project's line length follows `text.measure`.
    Resolved (2026-12-06, D70): as recommended; the guide's example sets its link colour in the
    theme's `[design]` instead (C126).
20. **An image's em in Word** (T121). `src/docx/images.rs` converts an image's width or height in
    `em` at a fixed 12 pt (152 400 EMU), where the PDF and HTML take the size of the text around
    it, layer 0's 11 pt, so Word draws it 12/11 as large. Recommended: `text.size` × 12 700 EMU
    per em (it changes Word's output at layer 0).
    Resolved (2026-12-06, D70, C117): the size of the text around the image, as the PDF and
    HTML take it (the run's, else the paragraph's, else `text.size`), × 12 700 EMU per point.
21. **A notebook panel's subcaption** (T121). A panel's subcaption is `.85em` in `notebook.css`
    and `#text(size: 0.85em)` in the generated Typst (`src/typst/emit.rs`); LaTeX sets it
    `\small` and Word at the body's size. No design key holds it. Recommended: a `Subcaption`
    style in layer 0 that every format reads (or a key), with the size the PDF and HTML use now.
    Resolved (2026-12-06, D70, C118): layer 0's `Subcaption` style, `0.85em`, rounded to 9.5 pt
    at 11 pt by §3 (the PDF and HTML set 9.35 pt before); Word's run takes a `Subcaption`
    character style and LaTeX keeps `\small` (exception 56).
22. **The title on a narrow screen** (T121). `theme.css` sets `.title { font-size: 2em }` under
    `@media (max-width: 40rem)`, which overrides the design's `Title` size (2.4em at layer 0) on a
    narrow screen. Recommended: drop it (`html_design__letter_theme.snap` changes); the
    alternative extends exception 10, the screen's own layout, to it.
    Resolved (2026-12-06, D70): dropped.
23. **LaTeX's frames and title gap** (T121). The sample LaTeX template draws a framed callout's
    bar 3pt wide with 6pt before the text, frames code with `framesep=2mm` and sets the subtitle
    0.5em below the title, and no exception names them, as exceptions 21, 38, 42 and 49 name
    LaTeX's other blocks. Recommended: a new exception beside those, that the template keeps the
    article class's look for the title block, code and callouts (with a bullet on the guide's
    built-in design page, which its test then requires); the alternative has the template read
    `[design.code]` and `[design.callout]`.
    Resolved (2026-12-06, D70, C119): exception 56, which also names a notebook panel's
    subcaption (point 21).
24. **A declared footer's size** (T121). `src/design/resolve.rs` gives a footer slot without a
    `size` 0.75 × `text.size` (§3.2), which repeats the `Footer` style's 0.75em. Recommended: take
    the size from the `Footer` style, so that one value sets both; the alternative keeps §3.2's
    rule as written.
    Resolved (2026-12-06, D70, C120): a header or footer without a `size` or `color` takes the
    `Header` or `Footer` style's, and `page.toml`'s footer sets neither.
25. **The size of an equation shown as source** (T121). `theme.css` sets `.math-source` to
    `.9em`, which repeats `Verbatim Char`'s 0.9em on the span around an equation HTML could not
    convert, while the span's `<code>` already takes the design's size. Recommended: drop the
    size (`html_design__letter_theme.snap` changes).
    Resolved (2026-12-06, D70, C121): the whole rule is dropped, since its font is `Verbatim
    Char`'s too.
26. **Word's path for a design without layer 0** (D70). `assets/docx/styles.xml`'s reference
    look (line height, sizes, spaces, the quote's bar) and `src/docx/reference.rs`'s
    `builtin_section` (1-inch margins, half-inch furniture offsets) serve only a design built by
    hand (`Design::default()`), since the pipeline always applies layer 0. They restate Word's
    own defaults, not layer 0's. Recommended: build that path from `defaults::builtin()` too, or
    have it refuse such a design, in a later task.
    Resolved (2026-12-06, D72, C131): Word draws every design from layer 0
    (`defaults::effective`), so a design without layer 0 writes layer 0's bytes; `styles.xml`
    keeps only the skeleton, and `builtin_section` and its footer are gone. D72's review took the
    asset's keeps, weights and spaces that layer 0 sets out too, and `keep_with_next` holds both
    ways in Word and the PDF (C140).
27. **Spec constants in more than one backend** (D70). D69's spec constants (C12's line-number
    gap, C15's inline-code padding, C23's error output, C62's furniture rule gap, the furniture's
    1em column gutter, §2.2's 0.75 pt border) are each written in more than one of HTML, the PDF
    and Word, as the guard's allowlists show. Recommended: a later task that puts each in
    `src/design` as one constant, as `COLUMN_GAP` is (C122), and gives the PDF a new
    `writer-design` field for it that the package reads in place of its own literal. No such
    field exists yet: `COLUMN_GAP` reaches the JSON only as a resolved `page.columns.gap`, and the
    PDF does not read `page.columns`.
    Resolved (2026-12-06, D72, C134): `design::CONSTANTS`, read by HTML, Word, `writer check` and
    `resolve`, and by the package as `writer-constants` from the input's `constants` object
    (§3.3) or `writer-defaults.json`; no output moves, and the default theme's light error tint
    is the rule's own.
28. **`[pdf] paper`'s own default** (D70). `Config::default()`'s `pdf.paper` is `"a4"`, which
    restates layer 0's `page.paper`, and an unknown paper name fails the PDF only (HTML writes it
    as a CSS size, Word and LaTeX set A4; C123). Recommended: make `[pdf] paper` unset by default
    so layer 0's paper holds, and report an unknown name in `writer check` for every format.
    Resolved (2026-12-06, D72, C132): `[pdf] paper` is empty by default; an unknown name, `"A4"`
    included, is the error `design-paper-unknown` in `writer check` and in every build.
29. **A div named after an element style** (pre-existing; found in D70's review). HTML writes no
    `[data-style]` rule for the vocabulary styles it applies to its own elements (C13:
    `Source Code`, `Verbatim Char`, `Cell Prompt`, `Equation`, the callout and footnote styles,
    `Bibliography`), but `design::style_for` still lets a div select one, so `::: Equation` takes
    the style in the PDF and Word and not in HTML, and `::: verbatim-char` makes Word warn and
    write a `Verbatim Char Paragraph` twin. D70 kept only `Subcaption` from divs
    (`design::RUN_STYLES`, C118), the name it added. Recommended: move HTML's `ELEMENT_STYLES`
    into `src/design` and have `style_for` skip them in every format, as it skips `RUN_STYLES`.
    Resolved (2026-12-06, D72, C133): `design::ELEMENT_STYLES`, with `Subcaption` (one list;
    `RUN_STYLES` is gone), is skipped by `style_for` and by a div's `custom-style` in every
    format, and `writer check` warns of such a div (`design-style-reserved`).
30. **The top of a div that sets only `space_after`** (pre-existing; found in D71's probes). The
    PDF gives such a div the body's space before, which replaces its first block's, as C128 gives
    a div that sets only `space_before` the body's space after. HTML writes no first-child rule
    for it, so a first block's top margin collapses out past the div's top, and Word keeps a
    first figure's or caption's own space before (as in exception 52). Probed with `run.py
    --doc` (no harness table has such a div), the PDF, Word and HTML: a heading first, 34.72,
    34.73 and 54.06; a captioned table first, 29.36, 35.96 and 35.95; an image first, 110.30,
    116.91 and 116.88. Recommended: C128's mirror at the top in HTML (the body's `margin-top` and
    the two first-child rules for a style that sets only `space_after`), with exception 52
    widened to such a div for Word, in a later task; D71 settles the bottom only.
    Resolved (2026-12-06, D73, C146, C147): HTML writes the first-block rules and the opening
    chain for a style that sets only `space_after` (§8.3), and no `margin-top`, so the paragraph
    above keeps its own space after; Word gives the container's top to a figure, a callout, a term
    or display math that opens it, outermost first; exception 52 is retired. d73/t1 reads a
    heading first 32.05 / 32.04 / 32.03 (Word / PDF / screen after c), a captioned table first
    29.36 / 29.36 / 29.35 and an image first 110.31 / 110.30 / 110.28.
31. **A div class that equals one of writer's markup classes** (pre-existing; found in D72's
    plan). C133 keeps a div from taking an element style, but HTML's own rules select writer's
    markup by class: a user's `::: equation`, `::: cell-prompt`, `::: box {.callout}` (a class
    after the div's name: `::: callout` and `::: {.callout}` are callouts), `::: callout-title`,
    `::: title` or `::: footnotes` div still matches HTML's rules for writer's element of that
    class (the theme's and the design's), which the PDF and Word do not give the div. Not
    decided: `writer check` could warn as for `design-style-reserved`, or HTML could select its
    own markup by element or by a `data-` attribute rather than by class.
    Resolved (2026-12-06, D74, C153–C155, C159): `writer check` warns `design-class-reserved`
    (§10) for a div with a class of writer's HTML markup, once per div, unless the class names the
    div's own layer-0 style (`::: title`, `::: abstract`), which is a style selection; a user's
    style of a markup class's name is not (C159); one vocabulary in src/html/emit.rs
    (`MARKUP_CLASSES`, `FRONTEND_CLASSES`, `CLASS_PREFIXES`, `is_markup_class`), which the theme's
    guards read too; `.abstract hN` became `section.abstract hN` (§8.1).
32. **A definition's space keys mean something different in each format** (pre-existing; found in
    D73's probes). Word applies `Definition`'s spaces to each of a definition's paragraphs; the PDF
    stands its space after only between items, as the terms spacing (with the term's space
    before), a description being one block whose paragraphs keep P between them, and P at the
    list's end; HTML gives each `dd` its margins, which since C149 hold before the next term and
    below the list but not between a definition's paragraphs. With `space_after = "24pt"`: within
    one definition 41.61 / 30.25 / 30.25 (Word / PDF / screen), the last definition to a paragraph
    41.61 / 30.25 / 41.59, two definitions of one term 41.61 / 30.25 / 41.59. With 4 pt (d73/t2)
    Word reads `W−8.64` in each of the three (21.61 / 30.25 / 30.25, four rows); the PDF and HTML
    stand P there.
    A note's definition list differs in Word too: Word writes it in the body's `Definition Term`
    and `Definition` at the body's size, where the PDF and HTML set the note's (t2's note rows,
    `W+1.61` between term and definition, and with the taller note area the body's last line to
    the first note `W+33.59`). Recommended: the container model, `Definition`'s spaces being each
    definition's outer spaces, as `Block Text`'s are a quote's, in every format, and a note's
    definition list in note styles in Word.
33. **Word: a list item's first block at a container's top, and a list that opens a note's
    quote** (pre-existing; found in D73's second review). Word's `top_block` and `first_leaf` do
    not reach into a list, so a captioned table that opens the first item of a list that opens a
    spaced div keeps its caption's own space before (exception 52's case, one level down): d73/t1
    (page 9) reads 35.96 / 30.25 / 30.25 (Word / PDF / screen, `W+5.71`), and a heading that
    opens such an item, probed with `run.py --doc`, `W+13.36`. A note's quote that opens with a
    list stands no space below the note's paragraph in Word: t1 (page 12) 16.01 / 21.50
    (`W−5.49`), so the note area starts lower by as much (`W+5.44`, its rule `W+5.25`); a list
    directly in a note reads 21.51 in both. Recommended: in a later task, Word's container top
    reaching a list's first item, and a note's quote standing its first list's space before.

## Verified API hints (for the task files; each says where it was read)
- `typst::text::FontInfo::iter(data: &[u8]) -> impl Iterator<Item = FontInfo>` and
  `Font::new(data: Bytes, index: u32) -> Option<Font>` (`typst-library-0.15.1/src/text/font/mod.rs`
  lines 63, 80); `FontInfo { family: String, variant: FontVariant { style, weight, stretch }, flags,
  coverage }`; `FontWeight::to_number() -> u16`; `FontBook::contains_family(&self, &str) -> bool`
  and `select_family` (`text/font/book.rs` lines 54, 81).
- `typst_kit::fonts::{embedded(), system(), scan(path: &Path)}` (`typst-kit-0.15.1/src/fonts.rs`
  lines 135, 148, 163); the World already calls `scan` per `[pdf] font_paths` entry
  (`src/typst/world.rs` 140–144). `scan` delegates to `fontdb::Database::load_fonts_dir` and accepts
  directories only. Individual files use `Font::iter(Bytes)` and retain each face's collection
  index in a lazy `FontPath` entry.
- `block(sticky: bool)` keeps a block with the next one (`typst-library-0.15.1/src/layout/container.rs`
  line 388); `block(breakable: false)` is keep-together.
- `Theme::vars()` / `deep_merge` (`src/theme/mod.rs` 500–512, 1027–1038) is the merge to reuse;
  `ThemeManifest::line_of_key` / `line_of_value` (`src/theme/manifest.rs`) locate theme diagnostics.
- `Config::with_unknown_key_hint` (`src/config.rs` 957) is the hint wording; `merge_front_matter`
  (734) and `front_table` are where `design:` joins.
- `world_inputs(config)` (`src/typst/world.rs` 548–568) is the single producer of `sys.inputs`;
  `WorldOptions { system_fonts, font_paths, … }` (46–48).
- `StyleTable::custom` (`src/docx/styles.rs` 437–475), `Block::Div` handling (`src/docx/body.rs`
  452–461), `builtin_section` (`src/docx/reference.rs` 412), kept rel types and the k-smallest-free
  part index (`reference.rs` 1–125, 340–440); `DocxOptions` (`src/docx/mod.rs` 67–76) takes
  `config.pdf.paper` for the page (`mod.rs` 305).
- HTML: `compile_theme_css`/`compile`/`Targets` (`src/html/styles.rs`), `register_helpers` adds
  template functions (`src/html/document.rs`), `theme_json` builds `theme` (`src/html/context.rs`),
  the `div` emitter and attribute filter (`src/html/emit.rs` 789–811, 855–880: `custom-style` is
  dropped today).
- `imagesize 0.15.0` (`Cargo.toml` line 61): `imagesize::blob_size(bytes)` and `image_type(bytes)`
  give a raster image's pixel size and kind (`src/docx/images.rs` `pixel_size`, 336–348); the DOCX
  drawing EMU size for figures is derived there and is what §9.3 and §9.5 reuse for furniture images.
- Reference geometry of the Letters `reference.docx` (read 2026-11-01): `pgSz 11906×16838`, `pgMar
  top=2835 right=1247 bottom=2154 left=1247 header=964 footer=737`, `titlePg`; `Recipient`:
  `keepLines`, `after=227`, `line=242 exact`; `Closing`: basedOn BodyText, `keepNext`, `before=340
  after=510`; `Date`: `after=240 sz=20`; first-page header: inline drawing extent `1800000×288517`
  EMU then a centred bold `A96D4B` sz 22 run; default header: centred bold `A96D4B` sz 20; footer:
  `pBdr/bottom single sz 8 color A96D4B` paragraph, then Footer paragraphs with a right tab at 9411.

## Deviations from the brief
- `text.paragraph_spacing` and `text.justify` are tokens the brief did not list; the letter needs
  the first (3.6 mm between paragraphs in every output) and `writer-doc` justifies by default, so a
  letter must be able to switch it off.
- `right_lines` (two-column furniture) is added because the letter's footer (and its
  `reference.docx`) set the phone and email flush right; a single `lines` list could not reproduce
  the template.
- Furniture page numbers are placeholders inside lines rather than a separate `page_number` key:
  one mechanism, and the position follows from the line.
- Generated HTML CSS is split into a tokens block before the theme entries and a layout block
  after them (§5.1); the brief placed everything before the entries, which would let the default
  theme's `print.css` override every declared margin.
