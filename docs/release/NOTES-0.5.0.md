writer 0.5.0 gives every output one built-in design. A key that the
project's `[design]` leaves unset, and every key of a project that
declares no design, now takes the same built-in value in the web page,
the PDF, the Word file and the LaTeX export, and the PDF builds its lines
as Word does in every project. Every project therefore looks different
from 0.4.0, with or without a design: Libertinus Serif at 11 pt on a
17.6 pt line pitch, 12.65 pt between paragraphs, ragged right without
hyphenation, bold serif headings, a 26.5 pt title over a thin rule, and
new looks for lists, code, tables, callouts, footnotes, captions and the
page number. The `[design]` keys that 0.4.0 accepted without applying
them now take effect. The
[built-in design](https://jblaschke.github.io/writer_rs/guide/built-in-design.html)
page lists every value and every difference left between the outputs. To
build a PDF with writer 0.5.0, every Typst file that imports
`@writer/doc` must name version 0.7.0. A paper name or a design value
that 0.4.0 let pass can now stop a build, and a page break inside a
container now fails every build: see below.

## Upgrading from 0.4.0

- **Import `@writer/doc` 0.7.0.** writer embeds one version of its Typst
  package, numbered apart from writer itself. It moves from 0.6.0 to
  0.7.0. Change the `#import "@writer/doc:0.6.0"` line of every `[pdf]
  template`, native `.typ` document and Typst file they include to
  `0.7.0`. An old import stops the PDF build with "package found, but
  version 0.6.0 does not exist (latest is 0.7.0)", unless an ejected copy
  of the old package is still around (next point). `writer check` warns
  about a native document's import but not about a template's, so look
  for the line yourself.
- **Remove ejected 0.6.0 packages.** As with 0.3.0 before, a 0.6.0
  package that `writer eject typst-package` wrote into a `[typst]
  package_paths` directory, or installed with `--install`, still
  satisfies an old import, and writer then builds without an error: a
  native document with the old package throughout, and a `[pdf] template`
  with the old `writer-doc` around a body written for 0.7.0. Remove those
  copies, or at least their `writer/doc/0.6.0/` directories. writer always
  uses its embedded 0.7.0 for a 0.7.0 import. Eject 0.7.0 only to compile
  exported Typst sources outside writer, and into a new directory: an
  eject where an earlier eject's `preview/mitex/0.2.7` still lies fails
  with "package version destination already exists", and so does
  `--install` until that `preview/mitex/0.2.7` is removed from Typst's
  data directory. Sources that 0.4.0 exported import 0.6.0: export them
  again, or keep a 0.6.0 copy outside `package_paths` and Typst's package
  directories and pass it with `typst --package-path`.
- **Expect a new look in every project.** Without a design, 0.4.0 left
  each output its own defaults: Typst's in the PDF, the default theme's on
  the web page, pandoc's Calibri styles in Word and LaTeX's in the LaTeX
  export. All four now take the built-in design, and documents get
  longer: the report that `writer init` writes grows from one PDF page to
  two. For text closer to 0.4.0's PDF, set `[design.text] justify = true`
  and `hyphenate = true` and a smaller `line_height`. To keep 0.4.0's
  Word styles, eject a reference document with writer 0.4.0 (`writer
  eject docx-reference`) and name it in `[docx] reference_doc`: its
  styles, document defaults and margins still win, though the title (a
  rule below it), code blocks, lists, tables, footnotes, images and the
  spaces around them take new direct formatting.
  `writer dump --design --defaults` prints every built-in value and where
  each key of the project's design comes from.
- **Check every project with a design.** In 0.4.0, a key that the design
  left unset kept each output's own value. Now it takes the built-in
  value, and so does every key that a named style leaves unset: a style
  is merged with the built-in style of that name key by key. In the
  example letter, whose theme declares `Date` with only `size` and
  `space_after`, the date is now centred in the PDF and on the web page
  and muted in the PDF (Word already centred it in grey), because the
  built-in `Date` sets `align` and `color`; set `align = "left"` on your
  own style to keep a left-aligned date. Likewise a
  `Caption` `align` now reaches listing captions only: image captions take
  the built-in `Image Caption` (centred) and table captions
  `Table Caption` (left), which lie over `Caption`, so set `align` on
  those. A `fonts.body` now also sets `fonts.heading` unless the design
  names one. The keys that 0.4.0
  accepted but did not apply now change the web page, the PDF and the
  Word file: the style keys `case`, `letter_spacing`, `indent`, `border`,
  `fill` and `padding`, the tables `[design.lists]`, `[design.table]`,
  `[design.code]`, `[design.callout]`, `[design.image]`,
  `[design.footnotes]` and `[design.links]`, `fonts.math`, and the newer
  `text` and `colors` keys. Settings that changed nothing in 0.4.0 can
  therefore change the look now.
- **Fix paper names.** `[pdf] paper` and `[design.page] paper` take
  Typst's paper names, in lower case: `a4`, `us-letter`, `a5`. 0.4.0
  failed only the PDF on a name such as `"A4"` and set A4 in Word.
  Now `writer check` reports the error and every build stops before
  writing anything: `unknown paper "A4" in [pdf] paper (...); did you
  mean "a4"?`. `[pdf] paper` is now empty by default, which means the
  design's paper (A4 in the built-in design). When the project sets it
  and its design sets no paper, it now sets the paper of the printed web
  page and of the LaTeX export as well; `[design.page] paper` is the
  preferred place.
- **Move page breaks out of containers.** A `:::pagebreak` inside a list
  item, block quote, callout, figure, definition list, footnote, the
  abstract, or a div whose style gives it space, a border, a fill,
  padding, a side indent or a keep is now an error in every output:
  "`:::pagebreak` cannot break the page inside the quote at line 3; move
  it out of the quote". writer leaves the break out and still writes
  every output, but `writer check` and the build exit with status 1.
  0.4.0 failed only the PDF, with Typst's "pagebreaks are not allowed
  inside of containers". A break between top-level blocks or in a plain
  div is fine. In a `.typ` source, a `#pagebreak()` inside a `#block[..]`
  is the same error.
- **Fix design values that are now checked.** These stop a build (and
  are errors in `writer check`): `text.widows` or `text.orphans` above 2,
  an empty `[design.lists] bullets`, and a `[design.code] theme` that is
  not `"none"` or the exact name of a built-in theme (`"InspiredGitHub"`,
  `"Solarized (light)"`; the terminal theme `base16` is refused).
- **Rename divs that borrow writer's element styles.** Ten style names
  belong to elements writer draws itself: `Source Code`,
  `Verbatim Char`, `Cell Prompt`, `Equation`, `Callout`,
  `Callout Title`, `Footnote Text`, `Footnote Reference`, `Bibliography`
  and `Subcaption`. A div that names one of them, by class or
  `custom-style`, is now a plain div in every output, where 0.4.0 gave its
  paragraphs that style. `writer check` warns `design-style-reserved`
  (or `design-class-reserved` for a class such as `equation`).
  Declare a style of your own and name the div after it.
- **Check divs named like a built-in style.** A div whose class names a
  built-in style, such as `::: date`, `title`, `author`, `caption`,
  `footer` or `small`, now takes that style in the PDF and Word as well as
  on the web page, with no warning. 0.4.0 set it as body text there unless
  the design declared the style. Rename the class to keep plain text.
- **Move list settings from `Compact` to `List Item`.** In Word, the
  items of a tight list take the new `List Item` style instead of
  `Compact`, which now styles table cells only. A design's or reference
  document's `Compact` no longer reaches lists. Set
  `[design.lists] tight_spacing` for the space between items: spaces
  declared on `List Item` change Word alone, and `writer check` says so.
- **Check HTML themes.** writer now writes the built-in design before the
  theme's CSS, and the values your design sets after it. Its rules for
  elements have zero specificity, so a theme rule such as `h1 { ... }` beats
  the built-in design and loses to your design; the built-in styles of named
  divs keep an attribute selector's specificity. The default theme has lost
  its rules for fonts, sizes and spaces, and its `print.css` and
  `notebook.css` most of theirs. A theme ejected from 0.4.0, or a child
  theme that copied those rules, keeps 0.4.0's look on the web page, and its
  `@page` rule overrides the built-in paper and margins in print (a paper or
  margin your design sets still wins), so the web page no longer matches the
  PDF and Word: eject the theme again, or delete the copied rules. The
  built-in sizes are in `rem`: a theme that changes only
  `body { font-size }` or `--w-font-size` no longer scales headings,
  captions or code; change `text.size` or the root size instead. A project
  that 0.4.0's `writer init` made keeps `--w-measure: 46rem` in
  `theme/styles/custom.css`, which still wins over the built-in 42rem;
  delete it to use the design's `text.measure`. Raw HTML such as
  `<div class="center">` or `<span class="small">` is no longer styled; the
  Markdown divs `::: center`, `right`, `small` and `large` now take built-in
  styles in every output.
- **Choose how HTML gets its fonts.** The new `[html] fonts` key defaults
  to `"embed"`, which writes writer's fonts into the page as web fonts:
  Libertinus Serif in four faces, and DejaVu Sans Mono when the page has
  code. A short standalone page grows from 14 kB to about 1.3 MB; a site
  build copies the files once. `fonts = "system"` writes only the family
  names (57.5 kB for the same page). writer 0.4.0 rejects the key.
- **Install the fonts where Word files are read.** Word files name
  Libertinus Serif, DejaVu Sans Mono and, for equations, New Computer
  Modern Math, but embed none of them. A machine without them shows
  substitutes, with other line and page breaks. Install them, or set
  `[design.fonts]` to fonts that machine has.
- **Typst templates: the design is always applied.** In 0.4.0, a
  template's `writer-doc` without a design kept Typst's own layout. In
  0.7.0, `design: none`, no `design:` at all, and a compile outside writer
  all mean the built-in design, and a `design:` dictionary is laid over
  the built-in design key by key instead of replacing it. Since the
  built-in design declares every heading, title-block and contents style,
  a `set` or `show` rule written before `show:
  base.writer-doc.with(..args)` now loses to them: put every rule after
  that line, as in the starter template. A `set page(footer: ..)` written
  before that line gives way to the built-in page number; declare the
  footer under `[design.page.footer]` instead. `writer-doc` now also
  sets list markers, `enum` numbering, the colour and underline of links
  and the syntax colours of code in every PDF; a template's own rules for
  them belong after that line too. The starter template's example rule
  colours headings blue in the PDF only: delete it unless you want that.
  `design-tokens` now returns built-in values for keys the design leaves
  unset, and `declared` is always true, so neither tells whether the user
  set a key; likewise `sys.inputs.writer-design` is now always present.
  Generated sources now pass `paper: auto`, and `sys.inputs.writer-config`
  carries `paper` only when `[pdf] paper` is set; read the paper from
  `base.design-tokens(..args).page.paper`. See
  [shared design in Typst](https://jblaschke.github.io/writer_rs/guide/typst.html#shared-design-in-typst).
- **Typst templates: removed and changed helpers.** 0.7.0 drops
  `styled-title-block` and `title-styles`. `title-block(meta)` is now
  `title-block(meta, design, pitch)`, and `abstract-block(body, title:)`
  is now `abstract-block(body, design, pitch, title:)`. A custom title
  block can draw from `base.style-tokens(theme, "Title")` and the other
  styles, as in
  [the PDF template](https://jblaschke.github.io/writer_rs/guide/customization.html#generated-typst-pdf-template).
- **Raw Typst that cites.** writer now renders citations and the
  bibliography of a Markdown or notebook PDF itself, so a raw Typst block
  that calls `#cite(<key>)` finds no Typst bibliography and the PDF build
  fails with "the document does not contain a bibliography". Cite in
  Markdown, or place a `#bibliography(..)` in that raw Typst.
  `writer check --target pdf` warns about it. A template's `show cite`,
  `show bibliography` and `set bibliography(..)` rules no longer reach
  these PDFs; restyle the list with `[design.styles.Bibliography]`.
  Native `.typ` documents keep Typst's bibliography.
- **Notebook prompts in the PDF.** `[notebook] show_prompts`, on by
  default, now shows the `In [n]:` and `Out [n]:` prompts in the PDF too.
  Set it to `false` to leave them out of every output.
- **Custom LaTeX templates.** A template that `[latex] template` names
  keeps its own look. The sample template now reads the design (see
  below); eject it again (`writer eject latex-template`) to start from
  it.

## Changes

- **One built-in design.** The built-in design sets one value for each
  `[design]` key, for all outputs; a few, such as `page.header` and
  `page.columns`, default to none. A project's design, from
  `writer.toml`, the theme or front matter, lies over it key by key, and
  a key that no layer sets is the built-in value in every output. Lengths
  in `em` are of the text size, or inside a style of that style's size,
  and every font size is rounded to the half point that Word stores, so
  0.85em of 11 pt is 9.5 pt everywhere. A user `page.header` or
  `page.footer` slot replaces the built-in one whole. `writer dump
  --design` prints the full built-in design for a project without one,
  where 0.4.0 printed `null`. The ejected `theme.toml` ends with every
  `[design]` key as a comment. See
  [built-in design](https://jblaschke.github.io/writer_rs/guide/built-in-design.html).
- **The PDF.** These figures are for a project without a design; a
  project with one changes wherever its design left keys unset. The line
  pitch grows from 14.4 to 17.6 pt, with 12.65 pt after each paragraph,
  and text is set ragged right without hyphenation, in `#23262b` instead
  of black. `text.hyphenate` now takes effect, apart from
  `text.justify`: `justify = true` alone justifies without hyphens. The
  title grows from 17 to 26.5 pt, each author is a line of their own with
  the name in bold, affiliation, email and ID lines are 10 pt muted, and
  a 0.75 pt rule closes the title block. The abstract's title is
  "ABSTRACT" at 9.5 pt, and the abstract is indented 38.5 pt on both
  sides. Heading 1, 2 and 3 grow from 15.4, 13.2 and 11 pt to 20.5, 16
  and 13 pt, Heading 1 with 41 pt above it, also when it opens the
  document. The page number is 8.5 pt and muted instead of 11 pt black.
  A4 and 25 mm margins are unchanged.
- **The web page.** Body text and headings are Libertinus Serif, where
  0.4.0 used Charter and a sans-serif at weight 650; headings are bold
  (700). Code is DejaVu Sans Mono, and MathML equations use New Computer
  Modern Math instead of Latin Modern Math. Body and heading sizes, the
  42rem measure, the line height and the paragraph spacing stay within
  about 2% of 0.4.0; footnote marks are smaller (12 to 10 px), and the
  title no longer shrinks on narrow screens. The background is `#ffffff`
  (was `#fffefb`). Authors are stacked one per line, the title block's
  rule sits above the abstract, and the abstract is inset 3.5em on both
  sides. The contents lose their box, take Heading 1's look for the title
  and are printed. Code blocks show the design's `#f2f1ec` fill on a
  light screen; 0.4.0's syntax theme painted them white. Superscripts and
  subscripts no longer open up the line. With a design that sets
  `text.size`, screen text is scaled by `text.screen_scale`, which 0.4.0
  ignored (12/11 by default), so a 10 pt design shows about 9% larger
  than in 0.4.0; set `screen_scale = 1` for the old size. A right-to-left
  document language sets `dir="rtl"`.
- **The printed web page.** The page comes from the design: A4 with
  25 mm margins and a muted 8.5 pt page number on every page, the first
  included. Printed text keeps the design's colours, code its syntax
  colours, and the contents now print. Links no longer print their
  address after them unless `[design.links] print_url = true`. Tables,
  code, callouts and list items may split across pages, and widows and
  orphans are 2 instead of 3. After a `:::pagebreak` the next block
  starts at the top of the new page without its space above.
- **Word.** Libertinus Serif replaces Calibri, with 12.65 pt after each
  paragraph and the PDF's line pitch, and margins of 25 mm instead of one
  inch. Headings are bold in the text colour at 20.5, 16 and 13 pt, and
  11 pt from Heading 4 on, where 0.4.0 used Calibri in blue. The Title is
  26.5 pt bold, and a 0.75 pt rule closes the title block. Each
  title-block line takes its own style only, no longer Title's weight or
  italics. A code block is one `Source Code` paragraph per line in DejaVu
  Sans Mono 9.5 pt on `#f2f1ec`, with InspiredGitHub's token colours.
  Tables span the text width. Footnote marks are 7 pt and raised instead
  of superscript, and the separator is a 0.5 pt grey rule a third of the
  text width long. Superscripts and subscripts are sized and raised, so
  they no longer grow the line. Equations use New Computer Modern Math
  instead of Cambria Math, and a bare language tag such as `en` or `de`
  gains its main region (`en-US`, `de-DE`) where Word needs one to
  hyphenate. Word now knows every Typst paper size, not only four, draws
  a non-white `colors.background` behind the page, reads `em` in an
  image's size from the text around it instead of 12 pt, and names the
  face that matches a style's weight when it can read the family's font
  files. A `:::pagebreak` that opens the document now gives Word a blank
  first page, as in the PDF; 0.4.0 moved the break onto the first
  heading. `writer eject docx-reference` writes the new look.
- **LaTeX.** The sample template now reads the design: the class size,
  the text size and line pitch (11 bp on 17.6 bp), the paragraph spacing,
  the paper and margins, ragged right unless `text.justify` is set, the
  colours of text, links, callouts and prompts, and Libertinus Serif and
  DejaVu Sans Mono instead of Latin Modern where the TeX installation has
  them. Caption, contents and bibliography names follow the document's
  language, and the abstract's title matches the other outputs; the
  English bibliography heading is now "Bibliography", and the
  bibliography is listed in the contents. The PDF
  metadata gets the authors, description and keywords, and the title
  shows the authors' email and ID. Custom templates can read the new
  `design`, `labels`, `description` and `pdf` variables; see
  [the LaTeX template](https://jblaschke.github.io/writer_rs/guide/customization.html#latex-template).
- **Typst exports.** Every `--to typst` export now writes
  `<name>_assets/writer-design.json`, about 20 kB for the built-in design,
  and passes it as `design:`. The body uses the package's new calls for
  tables, rules, citations, the bibliography (entries already rendered by
  writer), unresolved references and subcaptions, which native `.typ`
  documents can use too, and an image without a size gets its natural
  width through `std.layout`. Compile an export against the 0.7.0
  package that `writer eject typst-package` writes.
- **Lists, quotes and rules.** Lists indent 30.25 pt per level with an
  8.25 pt gap to the text and bullets •, ◦ and ‣; tight items stand
  2.75 pt apart. Task boxes sit where the bullet would be. A block quote
  has a 1.5 pt bar in the border colour and muted text, a rule is a
  0.75 pt line in the border colour, and a definition is indented
  16.5 pt below its bold term.
- **Code.** Code blocks are 9.5 pt on `#f2f1ec` with 9.5 pt of padding
  and a line height of 1.5, in InspiredGitHub's colours in the PDF, HTML
  and Word; inline code is 10 pt on the same fill. The web page takes its
  light syntax theme from `[design.code] theme`, no longer from the
  default theme's `code_theme`. In a notebook, error and stderr output is
  marked in the error colour.
- **Tables.** A table without column widths spans the text width, with a
  1.5 pt rule above and below, a 0.75 pt rule under the header, a bold
  header and 7.15 pt between cell text and the column edge. The PDF's
  grid around every cell is gone.
- **Callouts.** A 2.75 pt bar in the kind's colour, no tint, and the title
  bold in the text colour. The kind colours are new: note `#326b9a`, tip
  `#2c7758`, important `#7954a1`, warning `#946118`, caution `#b24438`.
  `[design.callout] fill` brings a tint back.
- **Captions and images.** Captions are 10 pt and muted, with the label
  ("Figure 1:") in bold; image captions are centred, table and listing
  captions left-aligned. A notebook panel's subcaption takes the new
  `Subcaption` style, 9.5 pt. Display equations have 16.5 pt above and
  below. An image without a width or height now has its natural size in
  every output, from the file's resolution or else `[design.image] dpi`
  (96), no wider than the text: 0.4.0's PDF used 72 dpi for a file that
  gives none, and its LaTeX export stretched it to the line width.
- **Footnotes and the bibliography.** Notes are 10 pt with a first-line
  indent under a 0.5 pt rule a third of the text width long; marks are
  7 pt and raised. Bibliography entries are 10.5 pt with a 21 pt hanging
  indent. The PDF's bibliography is now rendered by writer, like the web
  page's and Word's, so entries read the same in all three.
- **Citations link to their entries.** In HTML and Word, each cited item
  is now a link to its bibliography entry, in the text colour, as it
  already was in the PDF. The PDF's entries no longer link back to their
  citations, as in the other outputs.
- **Links and references.** Links and resolved cross-references are
  `#235c93` and underlined in the PDF, HTML and Word; 0.4.0's PDF
  underlined nothing and used the text colour unless a design set
  `colors.link`. An unresolved reference such as `[?label]` is set in
  the error colour in every output. Link text, contents entries and code
  never hyphenate, and headings and contents entries are never justified,
  even under `text.justify = true`.
- **Page furniture.** Header and footer lines take the `Header` and
  `Footer` styles in the PDF and printed HTML too, as in Word, so a
  declared footer is now muted unless its slot sets a `color`. They can
  use `{title}`, `{subtitle}`, `{author}`, `{date}` and `{meta.KEY}`
  besides `{page}` and `{pages}`; `writer check` warns
  `design-furniture-key` when the document does not set one. The
  built-in footer, the page number, stays when a design declares only a
  header, and an unset offset is half the margin in every output: in the
  PDF, a header or footer that a design declares without an offset sits
  about 14 pt further from the page edge than in 0.4.0 at 25 mm margins.
  The built-in page number stays where it was.
- **New design keys.** `[design.title_block]` (name weight, affiliation
  size and colour, the rule), `[design.caption] label_weight`, the
  spaces around tables, `[design.footnotes] raise`, `text.script_size`,
  `superscript_raise` and `subscript_lower`, and a style's
  `indent.first_line` and `indent.hanging`. See
  [the design reference](https://jblaschke.github.io/writer_rs/guide/configuration.html#design).
- **Built-in div styles.** `::: center`, `left`, `right`, `small` and
  `large` now look the same in HTML, the PDF and Word, and so does a div
  named after another built-in style, such as `date` or `caption`. A div
  takes one style: with two, the first applies and `writer check` warns
  `design-style-multiple`.
- **Empty contents and trailing page breaks.** A table of contents with
  nothing to list is left out of every output with a warning, and a
  `:::pagebreak` that ends the document is dropped with a warning instead
  of leaving an empty last page. A native `.typ` document's PDF keeps
  both, as Typst sets them.
- **New warnings in `writer check`.** `design-class-reserved` (a div
  class that writer's HTML uses for its own markup),
  `design-style-reserved`, `design-style-multiple`,
  `design-list-item-spaces`, `design-furniture-key`,
  `design-furniture-overflow` (furniture that reaches past its margin),
  `design-font-metrics` (a family without line metrics for Word), and
  `W-TYP-RAW-CITE` (raw Typst that cites without its own
  `#bibliography`, with `--target pdf` or `typst`). They never appear in
  a build.
- **Fixes.** In a project with a design, a Markdown paragraph that is only a
  link no longer stops the PDF with "internal error: expected link
  ancestor". Where Typst still cannot tag such a paragraph, in raw Typst or
  a `.typ` source (also one without a design, which 0.4.0 tagged), writer
  exports the PDF without tags and warns `pdf-untagged`. A directive closed
  correctly inside a quote, list item or footnote no longer warns that its
  `:::` fence is missing. `design-style-unused` no longer reports styles
  named after writer's own elements. Emphasis inside italic text stays
  italic in the PDF, as in HTML and Word. The first and last block in a
  quote, callout or spaced div no longer add their own space inside it, at
  any depth, in HTML and Word, as in the PDF.

## Where the outputs still differ

The
[built-in design](https://jblaschke.github.io/writer_rs/guide/built-in-design.html#where-the-outputs-differ)
page lists each remaining difference with its size. The main ones:

- **Fonts.** Word files embed no fonts, and under the default
  `[math] html = "katex"` HTML equations use KaTeX's fonts. Characters
  that the design's fonts lack come from each program's own fallback.
- **Lines and pages.** Each program finds its own line ends and page
  breaks. Without hyphenation, now the default, a word longer than the
  line runs past the margin in the PDF, where HTML and Word break it.
  Where table cells wrap, each program shares the width its own way. HTML
  centres text in its line box, where the PDF and Word hang
  it from the font's top, so where two styles meet a gap can differ by up
  to about 2 pt. Display equations are spaced from each program's own
  box.
- **Pages.** The web page on screen has no pages and no page numbers,
  and HTML lists no page numbers in its contents, even in print. Printed
  HTML sets each furniture slot in one look unless `page.print = "fixed"`,
  and rounds positions to pixels. A header or footer taller than its
  margin pushes the body down in Word but prints over it in the PDF and
  printed HTML; `writer check` warns.
- **Word's drawing.** Word draws a quote's or callout's bar paragraph by
  paragraph, holds border gaps in whole points, gives inline code no
  padding, and wraps long code lines at any character. A div's font,
  colour and weight reach only its own paragraphs in Word, not a list,
  table, quote or callout inside it, and a bordered or filled div draws
  no box around a table. A `frame`,
  `page.columns` and the styles `Body Text`, `First Paragraph`,
  `List Item` and `Captioned Figure` act in Word only.
- **Code colours.** A `code.theme` other than `"InspiredGitHub"` or
  `"none"` colours HTML and Word, while the PDF keeps Typst's colours.
- **HTML only.** In dark mode the web page uses the theme's dark colours
  and code theme, not the design's. `text.measure`, `text.screen_scale`,
  `page.print` and `links.print_url` act in HTML alone, and HTML collects
  footnotes at the end of the page.
- **LaTeX.** The sample template keeps LaTeX's own headings, captions,
  lists, quotes, rules, tables, code and callout frames, footnotes,
  bibliography and page number, and ignores the design's header, footer,
  heading font and font files.
- **Typst sources.** The PDF of a native `.typ` document uses Typst's
  bibliography without the `Bibliography` style, and keeps an empty
  contents title and a trailing page break.
- **Not in the guide's list yet.** HTML puts `Author`'s spaces around the
  whole author group, where the PDF and Word put them around each author.
  A key set only on `Heading 1 Unlisted` still reaches the PDF's contents
  title. HTML writes a style's font whose name ends in a weight, such as
  `Source Sans 3 SemiBold`, without a fallback family.

Word itself has not yet been opened to check the never-justified headings
and contents, the unhyphenated links, or the spacing at the edges of
quotes and divs; those Word values follow writer's model of Word.

## Downloads

One archive per platform: macOS (Apple silicon and Intel), Linux (x86_64 and
arm64, glibc) and Windows (x64 and arm64). Each holds the `writer` binary,
the MIT license and the notices of every embedded asset and linked crate.
Check a download against `SHA256SUMS`, unpack it and put `writer` on your
`PATH`.

The binaries are not signed or notarized. On macOS, remove the quarantine
mark of a browser download with `xattr -d com.apple.quarantine writer`.

The web page, PDF and Word outputs need nothing else at run time. Compiling
the LaTeX export needs a separate TeX installation. Chrome-based PDF is not
supported yet; the embedded Typst path needs no browser.

Read the [user guide](https://jblaschke.github.io/writer_rs/guide/) or start
with the [examples](https://jblaschke.github.io/writer_rs/#examples).
