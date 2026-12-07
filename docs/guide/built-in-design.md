# Built-in design

Every output starts from one built-in design: the fonts, sizes, spaces,
colors, page and named paragraph styles on this page. A theme's `[design]`,
the project's `writer.toml` and the document's front matter change it key by
key, in that order ([configuration](configuration.md#design)). A key that
none of them sets keeps its built-in value, the same in HTML, the PDF and
Word, except in a footer you declare ([page](#page)). The sample LaTeX
template takes the text, fonts, paper, margins and colors from it and keeps
LaTeX's own look for the rest ([LaTeX source](outputs.md#latex-source)).

`writer dump --design --defaults document.md` prints every value a document
gets and the layer each one comes from.

The design fixes what the outputs draw, but each program still lays out the
page itself, so a few details differ between them. [Where the outputs
differ](#where-the-outputs-differ) lists them.

## Reading the values

- Each value is written as you would write it under `[design]` in
  `writer.toml`, and each table gives the key's full path.
- A size in brackets, such as (12.65 pt), is the value at the built-in text
  size, as the PDF, Word and printed HTML use it. HTML on screen shows the
  same layout at the browser's default text size ([body text](#body-text)).
- An em is of `text.size`. In a named style it is of the size the style
  sets, or of `text.size` when the style sets none. A code block's padding is
  of the code's size, and the sizes and shifts of superscripts and
  subscripts, and the raise of footnote marks and a note's own number, are
  of the text around them.
- Every font size is rounded to the nearest half point in every output, as
  Word stores sizes: 0.85em of 11 pt is 9.5 pt.
- `page.paper` is A4. A `[pdf] paper` you set replaces it until a design
  sets `page.paper`, in every output; `[pdf] paper` itself is empty by
  default.
- Setting `fonts.body` also sets the headings' font, until you set
  `fonts.heading`.
- Setting any `page.footer` key, in a theme, `writer.toml` or front matter,
  replaces the built-in footer whole: the footer keys you leave out do not
  keep their built-in values. Include `{page}` in `lines` to keep the page
  number ([page geometry](configuration.md#page-geometry-and-furniture-slots)).
  Its size and color still come from the `Footer` style.
- A theme's stylesheets, a Word reference document and Typst rules written
  after `writer-doc` can still change built-in values in their own output. A
  key you declare wins over a plain theme rule for the same element
  ([cross-format design](customization.md#cross-format-design)).
- In a style table, "–" means that the style leaves the key unset; [named
  paragraph styles](configuration.md#named-paragraph-styles) says what an
  unset key does.

## Fonts

| Key | Built-in value | Notes |
|---|---|---|
| `fonts.body` | `"Libertinus Serif"` | Body text, lists, tables and notes |
| `fonts.heading` | `"Libertinus Serif"` | Headings, the title and callout titles; follows `fonts.body` until you set it |
| `fonts.mono` | `"DejaVu Sans Mono"` | Code blocks, inline code and notebook prompts |
| `fonts.math` | `"New Computer Modern Math"` | Equations |

writer bundles all four families. HTML embeds the ones a page needs, the PDF
uses the bundled files and Word names the families, so a reader of a Word file
needs them installed ([font families](configuration.md#font-families-and-files)).

## Body text

| Key | Built-in value | Notes |
|---|---|---|
| `text.size` | `"11pt"` | The body text's size, and the em of the design's lengths |
| `text.line_height` | `1.6` | The line pitch as a multiple of the font size |
| `text.paragraph_spacing` | `"1.15em"` (12.65 pt) | After each body paragraph, with none before |
| `text.justify` | `false` | Ragged right |
| `text.hyphenate` | `false` | No automatic hyphenation |
| `text.widows` | `2` | Lines a paragraph brings to a new page |
| `text.orphans` | `2` | Lines a paragraph leaves at the foot of a page |
| `text.kerning` | `true` | The font's kerning |
| `text.ligatures` | `true` | The font's standard ligatures |
| `text.script_size` | `"0.65em"` | Superscripts and subscripts |
| `text.superscript_raise` | `"0.25em"` | How far a superscript rises |
| `text.subscript_lower` | `"0.15em"` | How far a subscript drops |
| `text.measure` | `"42em"` | HTML on screen only: the longest line of text |
| `text.screen_scale` | `1.0909090909090908` | HTML on screen only: scales the text and the design's other lengths, whatever their unit; line widths, the page and the header and footer keep their set size |

On screen HTML multiplies the text size by `text.screen_scale`, so that the
built-in size shows at the browser's default text size and grows with a
reader's larger default. The design's other sizes, spaces, indents and
padding scale with it, whatever unit they are written in; a style's border,
the table rules, the footnote rule, the title block's rule, the page and the
header and footer keep their set size. Printed HTML, the PDF and Word use
`text.size` as it is ([body text](configuration.md#body-text)).

## Colors

| Key | Built-in value | Notes |
|---|---|---|
| `colors.text` | `"#23262b"` | Text, math and table rules |
| `colors.accent` | `"#366b76"` | HTML's link hover and focus, and a header or footer rule |
| `colors.muted` | `"#5c626d"` | Captions, quotes, the subtitle, the date, author details, the page number and notebook prompts |
| `colors.link` | `"#235c93"` | Links and resolved cross-references |
| `colors.background` | `"#ffffff"` | The page |
| `colors.border` | `"#c8c9c3"` | Quote bars, horizontal rules, the title block's rule and the footnote rule |
| `colors.code_bg` | `"#f2f1ec"` | Behind code |
| `colors.highlight` | `"#fff0b3"` | Highlighted text and code lines |
| `colors.error` | `"#cc0000"` | Unresolved references and a notebook's errors |
| `colors.callout.note` | `"#326b9a"` | The bar of a note callout |
| `colors.callout.tip` | `"#2c7758"` | The bar of a tip callout |
| `colors.callout.important` | `"#7954a1"` | The bar of an important callout |
| `colors.callout.warning` | `"#946118"` | The bar of a warning callout |
| `colors.callout.caution` | `"#b24438"` | The bar of a caution callout |
| `colors.callout.other` | `"#5c626d"` | The bar of a callout of any other kind |

See [colors](configuration.md#colors) for every element each color reaches.

## Page

| Key | Built-in value | Notes |
|---|---|---|
| `page.paper` | `"a4"` | `[pdf] paper` replaces it until a design sets `page.paper`; every output gives the page the PDF's size |
| `page.margin` | `"25mm"` (70.9 pt) | Every side, in the PDF, Word and printed HTML |
| `page.header_offset` | unset | Half the top margin |
| `page.footer_offset` | unset | Half the bottom margin |
| `page.print` | `"margin-boxes"` | Printed HTML only: how the header and footer print |
| `page.header` | unset | No header |
| `page.footer.lines` | `["{page}"]` | The page number, on every page; HTML on screen shows none |
| `page.footer.align` | `"center"` | Centred |
| `page.background` | unset | No picture behind the page |
| `page.columns` | unset | One column; Word only |

The two `page.footer` values belong together. Setting one of them replaces
both, so `align = "right"` on its own removes the page number, and `lines` on
its own puts the number flush left. To move the number, set `lines =
["{page}"]` along with the keys you change.

Header and footer lines take their font, size, color and line height from the
`Header` and `Footer` styles, unless the header or footer sets its own size or
color ([page geometry](configuration.md#page-geometry-and-furniture-slots)).
Restyle the page number in the `Footer` style.

| Style | `size` | `color` |
|---|---|---|
| `Header` | `"1em"` (11 pt) | `"text"` |
| `Footer` | `"0.75em"` (8.5 pt) | `"muted"` |

## Headings and the title block

A heading's ems are of its own size, and `TOC Heading` is the title of the
contents.

| Style | `font` | `size` | `weight` | `color` | `line_height` | `space_before` | `space_after` | `keep_with_next` |
|---|---|---|---|---|---|---|---|---|
| `Heading 1` | `"heading"` | `"1.85em"` (20.5 pt) | `"bold"` | `"text"` | `1.25` | `"2em"` (41 pt) | `"0.65em"` (13.3 pt) | `true` |
| `Heading 2` | `"heading"` | `"1.45em"` (16 pt) | `"bold"` | `"text"` | `1.25` | `"2em"` (32 pt) | `"0.65em"` (10.4 pt) | `true` |
| `Heading 3` | `"heading"` | `"1.2em"` (13 pt) | `"bold"` | `"text"` | `1.25` | `"2em"` (26 pt) | `"0.65em"` (8.45 pt) | `true` |
| `Heading 4` | `"heading"` | `"1em"` (11 pt) | `"bold"` | `"text"` | `1.25` | `"2em"` (22 pt) | `"0.65em"` (7.15 pt) | `true` |
| `Heading 5` | `"heading"` | `"1em"` (11 pt) | `"bold"` | `"text"` | `1.25` | `"2em"` (22 pt) | `"0.65em"` (7.15 pt) | `true` |
| `Heading 6` | `"heading"` | `"1em"` (11 pt) | `"bold"` | `"text"` | `1.25` | `"2em"` (22 pt) | `"0.65em"` (7.15 pt) | `true` |
| `TOC Heading` | `"heading"` | `"1.85em"` (20.5 pt) | `"bold"` | `"text"` | `1.25` | `"2em"` (41 pt) | `"0.65em"` (13.3 pt) | `true` |

| Style | `font` | `size` | `weight` | `color` | `align` | `line_height` | `space_before` | `space_after` |
|---|---|---|---|---|---|---|---|---|
| `Title` | `"heading"` | `"2.4em"` (26.5 pt) | `"bold"` | – | `"center"` | `1.25` | `"0em"` | `"0.4em"` (10.6 pt) |
| `Subtitle` | `"heading"` | `"1.2em"` (13 pt) | – | `"muted"` | `"center"` | – | `"0em"` | `"1.25em"` (16.25 pt) |
| `Author` | – | `"1em"` (11 pt) | – | – | `"center"` | – | `"0em"` | `"0em"` |
| `Date` | – | `"1em"` (11 pt) | – | `"muted"` | `"center"` | – | `"1em"` (11 pt) | `"0em"` |

| Key | Built-in value | Notes |
|---|---|---|
| `title_block.name_weight` | `"bold"` | Each author's name |
| `title_block.affiliation_size` | `"0.9em"` (10 pt) | The affiliation, email and id lines |
| `title_block.affiliation_color` | `"muted"` | The affiliation, email and id lines |
| `title_block.rule_width` | `"0.75pt"` | The rule that closes the title block |
| `title_block.rule_color` | `"border"` | The rule's color |
| `title_block.rule_gap` | `"2em"` (22 pt) | Between the block's last line and the rule |
| `title_block.space_after` | `"2.5em"` (27.5 pt) | Between the rule and what follows |

## Contents and abstract

| Style | `font` | `size` | `space_after` | `indent.left` |
|---|---|---|---|---|
| `toc 1` | `"body"` | `"1em"` (11 pt) | `"0.25em"` (2.75 pt) | `"0em"` |
| `toc 2` | `"body"` | `"1em"` (11 pt) | `"0.25em"` (2.75 pt) | `"1.2em"` (13.2 pt) |
| `toc 3` | `"body"` | `"1em"` (11 pt) | `"0.25em"` (2.75 pt) | `"2.4em"` (26.4 pt) |
| `toc 4` | `"body"` | `"1em"` (11 pt) | `"0.25em"` (2.75 pt) | `"3.6em"` (39.6 pt) |
| `toc 5` | `"body"` | `"1em"` (11 pt) | `"0.25em"` (2.75 pt) | `"4.8em"` (52.8 pt) |
| `toc 6` | `"body"` | `"1em"` (11 pt) | `"0.25em"` (2.75 pt) | `"6em"` (66 pt) |

| Style | `size` | `weight` | `case` | `letter_spacing` | `space_before` | `indent.left` | `indent.right` |
|---|---|---|---|---|---|---|---|
| `Abstract Title` | `"0.85em"` (9.5 pt) | `"bold"` | `"upper"` | `"0.08em"` (0.76 pt) | `"0em"` | – | – |
| `Abstract` | – | – | – | – | – | `"3.5em"` (38.5 pt) | `"3.5em"` (38.5 pt) |

## Lists, quotes and definitions

| Key | Built-in value | Notes |
|---|---|---|
| `lists.tight_spacing` | `"0.25em"` (2.75 pt) | Between the items of a tight list |
| `lists.indent` | `"2.75em"` (30.25 pt) | Each level's indent |
| `lists.marker_gap` | `"0.75em"` (8.25 pt) | Between a marker and its text |
| `lists.bullets` | `["•", "◦", "‣"]` | The bullets by depth; a number is followed by a full stop at every level |

| Style | `color` | `indent.left` | `indent.right` | `border.side` | `border.width` | `border.color` | `border.gap` | `space_before` | `space_after` |
|---|---|---|---|---|---|---|---|---|---|
| `Block Text` | `"muted"` | `"0pt"` | `"0pt"` | `"left"` | `"1.5pt"` | `"border"` | `"1.25em"` (13.75 pt) | – | – |
| `Horizontal Rule` | – | – | – | `"top"` | `"0.75pt"` | `"border"` | – | `"2em"` (22 pt) | `"2em"` (22 pt) |

| Style | `weight` | `keep_with_next` | `indent.left` | `space_before` | `space_after` |
|---|---|---|---|---|---|
| `Definition Term` | `"bold"` | `true` | – | – | `"0pt"` |
| `Definition` | – | – | `"1.5em"` (16.5 pt) | `"0.25em"` (2.75 pt) | – |

`Block Text` is a block quote and `Horizontal Rule` a `---` rule; see
[lists](configuration.md#lists) and [named paragraph
styles](configuration.md#named-paragraph-styles).

## Code

| Key | Built-in value | Notes |
|---|---|---|
| `code.background` | `"code_bg"` | The fill behind code |
| `code.padding` | `"1em"` (9.5 pt) | Every side, in em of the code's size |
| `code.radius` | `"0.25em"` (2.75 pt) | The fill's corners |
| `code.line_height` | `1.5` | The code's line pitch |
| `code.theme` | `"InspiredGitHub"` | The syntax colors |

| Style | `font` | `size` | `color` |
|---|---|---|---|
| `Source Code` | `"mono"` | `"0.85em"` (9.5 pt) | – |
| `Verbatim Char` | `"mono"` | `"0.9em"` (10 pt) | – |
| `Cell Prompt` | `"mono"` | `"0.75em"` (8.5 pt) | `"muted"` |

`Source Code` is a code block, `Verbatim Char` inline code and `Cell Prompt` a
notebook cell's `In [n]:` line ([code](configuration.md#code-callouts-and-math)).

## Callouts and equations

| Key | Built-in value | Notes |
|---|---|---|
| `callout.border_width` | `"0.25em"` (2.75 pt) | The bar on the left, in the kind's color |
| `callout.fill` | `0` | No tint behind the text |
| `callout.radius` | `"0pt"` | Square corners |
| `callout.padding.top` | `"0.85em"` (9.35 pt) | Above the title |
| `callout.padding.right` | `"1.15em"` (12.65 pt) | Right of the text |
| `callout.padding.bottom` | `"0.85em"` (9.35 pt) | Below the text |
| `callout.padding.left` | `"1.15em"` (12.65 pt) | From the bar to the text |

| Style | `font` | `weight` | `space_before` | `space_after` |
|---|---|---|---|---|
| `Callout` | – | – | `"1.5em"` (16.5 pt) | `"1.5em"` (16.5 pt) |
| `Callout Title` | `"heading"` | `"bold"` | – | `"0.4em"` (4.4 pt) |
| `Equation` | – | – | `"1.5em"` (16.5 pt) | `"1.5em"` (16.5 pt) |

## Tables

| Key | Built-in value | Notes |
|---|---|---|
| `table.rules.outer` | `"1.5pt"` | Above and below a table |
| `table.rules.header` | `"0.75pt"` | Under the header rows |
| `table.rule_color` | `"text"` | The rules' color |
| `table.inset_x` | `"0.65em"` (7.15 pt) | Between a column's edges and its text |
| `table.header_weight` | `"bold"` | The header rows |
| `table.header_fill` | unset | No fill behind the header rows |
| `table.width` | `"full"` | A table without given column widths spans the text width |
| `table.space_before` | `"1.5em"` (16.5 pt) | Above a table without a caption |
| `table.space_after` | `"1.5em"` (16.5 pt) | Below a table without a caption |

| Style | `align` | `space_before` | `space_after` |
|---|---|---|---|
| `Compact` | `"left"` | `"0.5em"` (5.5 pt) | `"0.5em"` (5.5 pt) |

`Compact` is the table cells' style: its spaces are above and below a cell's
text ([tables](configuration.md#tables)).

## Figures and captions

| Key | Built-in value | Notes |
|---|---|---|
| `caption.label_weight` | `"bold"` | The label, such as "Figure 1:" |
| `image.dpi` | `96` | Pixels per inch of an image without a resolution of its own |

| Style | `size` | `color` | `italic` | `align` | `space_before` | `space_after` |
|---|---|---|---|---|---|---|
| `Figure` | – | – | – | – | `"1.75em"` (19.25 pt) | `"1.75em"` (19.25 pt) |
| `Caption` | `"0.9em"` (10 pt) | `"muted"` | `false` | `"left"` | – | `"0.594em"` (5.94 pt) |
| `Image Caption` | – | – | – | `"center"` | `"0.54em"` (5.94 pt) | – |
| `Table Caption` | – | – | – | `"left"` | – | `"0.54em"` (5.94 pt) |
| `Subcaption` | `"0.85em"` (9.5 pt) | – | – | – | – | – |

`Figure` holds the space around every figure, table with a caption and code
listing. `Image Caption` and `Table Caption` lie over `Caption`: the first
holds the gap below an image, the second the gap above a table, and
`Caption`'s space after the gap above a listing's code. `Subcaption` sets the
caption below each panel of a notebook cell's group of figures.

## Footnotes and the bibliography

| Key | Built-in value | Notes |
|---|---|---|
| `footnotes.separator.length` | `"33%"` | The rule above the notes, as a share of the text width |
| `footnotes.separator.width` | `"0.5pt"` | The rule's thickness |
| `footnotes.separator.color` | `"border"` | The rule's color |
| `footnotes.gap` | `"0.5em"` (5.5 pt) | Below the rule and between notes |
| `footnotes.clearance` | `"1em"` (11 pt) | Between the text and the rule |
| `footnotes.raise` | `"0.25em"` | How far a mark and a note's own number rise |

| Style | `size` | `space_after` | `indent.first_line` | `indent.hanging` |
|---|---|---|---|---|
| `Footnote Text` | `"0.9em"` (10 pt) | – | `"1em"` (10 pt) | – |
| `Footnote Reference` | `"0.65em"` (7 pt) | – | – | – |
| `Bibliography` | `"0.95em"` (10.5 pt) | `"0.75em"` (7.9 pt) | – | `"2em"` (21 pt) |

`Footnote Text` is a note's text and `Footnote Reference` its mark
([footnotes](configuration.md#footnotes)).

## Links

| Key | Built-in value | Notes |
|---|---|---|
| `links.underline` | `true` | Links and references are underlined |
| `links.print_url` | `false` | Printed HTML only: whether an external link's address follows its text |

## Div classes

| Style | `align` | `size` |
|---|---|---|
| `center` | `"center"` | – |
| `left` | `"left"` | – |
| `right` | `"right"` | – |
| `small` | – | `"0.85em"` (9.5 pt) |
| `large` | – | `"1.25em"` (14 pt) |

`::: center`, `::: small` and the other three classes look the same in HTML,
the PDF and Word ([named paragraph
styles](configuration.md#named-paragraph-styles)); LaTeX reads them its own
way ([LaTeX](#latex)).

## Where the outputs differ

The design fixes the values every output starts from. The items below are
where a program still draws something its own way, or where only some
outputs have a feature.

<!-- retired: 15 45 52 53 -->

### Fonts and text

- A Word file names its fonts but carries no font files. A reader without
  Libertinus Serif, DejaVu Sans Mono or the math font sees Word's
  substitutes, with other line ends and page breaks. The same holds for a
  face writer picks by weight, such as Source Sans 3 SemiBold. Word looks up
  New Computer Modern Math under its installed name, NewComputerModernMath,
  and sets equations in Cambria Math where it is missing. Install the fonts,
  or choose fonts your readers have. <!-- exceptions: 4 25 -->
- Characters the design's fonts lack, such as Arabic in the built-in fonts,
  come from each program's own fallback font, so their lines can differ in
  height and width between the outputs. Name a font that has them in
  `fonts.body` or in a style's `font` to make them agree. <!-- exceptions: 48 -->
- Under the default `[math] html = "katex"`, HTML shows equations in KaTeX's
  own fonts, a little larger than the text. `html = "mathml"` and `html =
  "image"` use `fonts.math`, as the PDF and Word do ([`[math]`](configuration.md#math)). <!-- exceptions: 5 -->
- Word has no overline: text that Typst's `#overline` marks has a line above
  it in the PDF and HTML, and none in Word. <!-- exceptions: 8 -->
- A link's underline in printed HTML is a little thicker and lower than in
  the PDF, because the browser rounds it to whole pixels, and Word places
  its own ([links](configuration.md#links)). <!-- exceptions: 17 -->
- Direction follows the document's `lang` in every output, but a `lang` or
  `dir` attribute on a span or div turns it in HTML only. Punctuation and
  digits between right-to-left and left-to-right text can come out in
  another order in Word, such as a full stop and a footnote mark at the end
  of a right-to-left line. <!-- exceptions: 14 -->
- Word makes a line that holds a subscript about half a point taller, and a
  heading's about a point, so the lines after it move down and a page can
  end sooner. With text or note sizes other than the built-in ones, a
  footnote's first line can grow too. The PDF and HTML keep every line's
  pitch. <!-- exceptions: 36 -->

### Spacing and line positions

- HTML centres text in its line, where the PDF and Word hang it from the top
  of the font. Lines of one style keep the same pitch in all three, but where
  two styles meet the gap can differ by a fixed amount: up to about 2 pt
  between body text and a heading at the built-in sizes. writer does not
  shift the lines to make up for it ([body text](configuration.md#body-text)). <!-- exceptions: 11 -->
- The space above and below a display equation counts from each program's
  own equation box. Word leaves more room above an equation and less below
  it, and grows a line that holds an inline fraction; HTML's equations sit a
  little higher, and KaTeX's take a little more room. <!-- exceptions: 24 -->
- In the PDF, a div whose style only keeps its content together, with no
  space, border, fill or padding, takes away the space of a heading at its
  start or a rule at its end. Give the style a `space_before` and a
  `space_after`, and every output uses those at the div's edges. <!-- exceptions: 41 -->
- In Word, where a div whose style sets a space above starts with another
  such div and then a paragraph, the paragraph takes the inner div's space
  above; the PDF and HTML take the outer one's. <!-- exceptions: 60 -->
- In HTML, a div that holds only empty divs still counts as a block: at the
  start of a quote or a spaced div, the block after it keeps its own space
  above, where the PDF and Word drop it. <!-- exceptions: 59 -->
- An empty div whose style draws shows its box in HTML and the PDF, and
  nothing in Word, where it takes no space either. A border across its top or
  bottom draws on its own; a fill, or a border on its left or right, draws
  only over padding above or below. <!-- exceptions: 61 -->
- A quote, a callout, or a div whose style sets a space, ends with its own
  space below in every output, whatever its last block. HTML differs in one
  case: a quote inside a list item that is not the last of a list in another
  quote (and the same for callouts, or for divs of one style) lets a last
  table's, list's or caption's space below through, so the gap under it is
  larger than in the PDF and Word. <!-- exceptions: 57 -->
- In Word, a div styled `Header` or `Footer` in the body has no space between
  or around its paragraphs; HTML and the PDF space them as body paragraphs. <!-- exceptions: 40 -->

### Pages, headers and footers

- HTML on screen is one long page: it has no page margins, no page numbers
  and no built-in footer. A header or footer you declare shows once, with
  `{page}` and `{pages}` as 1. The contents lists page numbers in the PDF and
  Word only; HTML shows none, on screen or in print. <!-- exceptions: 10 -->
- In printed HTML, the default `page.print = "margin-boxes"` prints all the
  lines of a header or footer in the slot's size, weight, italic and color,
  so a single line's own look is lost. `page.print = "fixed"` keeps it, but has
  limits of its own ([furniture](configuration.md#furniture-contents-and-variants)). <!-- exceptions: 9 -->
- Word moves the body text away from a header or footer that reaches past
  its margin from its offset (one taller than the room the offset leaves
  inside the margin, at the default offset half the margin), where the PDF
  and printed HTML print it over the text. `writer check` warns about it
  ([page geometry](configuration.md#page-geometry-and-furniture-slots)). <!-- exceptions: 37 -->
- Word starts a horizontal rule a little left of the margin and draws a
  header's or footer's rule a little past each end of the text. HTML and the
  PDF keep them within the margins. <!-- exceptions: 22 -->
- The browser rounds the printed page's margin and its lines' positions to
  whole pixels, so a page's first line can print up to about 0.75 pt higher
  than in the PDF. A display equation at the top of a page can leave a sliver
  of its tallest character at the foot of the page before. After a page
  break, printed HTML starts the next block without its space above, as the
  PDF and Word do, except for raw HTML and a few deeply nested blocks. The
  default theme's `.columns` div sets its columns side by side in HTML only;
  the PDF stacks them. <!-- exceptions: 50 -->

### Lists, quotes, code and callouts

- Word draws a quote's bar paragraph by paragraph. Beside a nested quote, a
  list or a description it steps in to their indent, a nested quote draws its
  own bar in place of the outer one, and the bar breaks beside a rule or a
  table. HTML and the PDF draw one bar along the whole quote. <!-- exceptions: 7 -->
- Word holds the gap between a side border and its text in whole points, so
  a quote's bar, a style's border or a header's or footer's rule can stand up
  to about half a point from where HTML and the PDF draw it. The text stays
  in the same place. <!-- exceptions: 18 -->
- In a loose list, an item that holds only a heading, code or a table
  stands a paragraph's space from its neighbours. HTML cannot tell a loose
  list whose items hold no paragraph at all from a tight one, and the PDF
  sets the block after a heading-only item about 3 pt lower than Word and
  HTML. <!-- exceptions: 58 -->
- In a `::: center` div, Word centres a list item's number with its text.
  HTML and the PDF keep the number in the list's indent and centre the text
  alone. <!-- exceptions: 39 -->
- A task box (`- [ ]` or `- [x]`) is the browser's checkbox in HTML, a
  character of the mono font in the PDF and of Segoe UI Symbol in Word
  ([lists](configuration.md#lists)). <!-- exceptions: 19 -->
- The PDF's accessibility tags mark a task list as a list inside a list, so a
  screen reader may announce it that way. <!-- exceptions: 20 -->
- In Word inline code has its fill but no padding and no rounded corners,
  and the fill covers the whole height of the line. Code blocks have square
  corners, and a highlighted first or last line also fills the block's
  padding. <!-- exceptions: 6 -->
- In Word a long line in a code block wraps at any character, even inside a
  word, where the PDF wraps it at spaces. writer asks Word to keep inline
  code, links, cross-references and the contents unhyphenated, and headings
  and the contents unjustified; so far only inline code has been checked in
  Word itself ([Word output](outputs.md#word)). <!-- exceptions: 47 -->
- Every output colors code with the same theme, but the PDF reads code with
  slightly older grammars, so a few words can take another color there. A
  theme's line backgrounds, such as a diff's added and removed lines, show in
  HTML only. A `code.theme` other than `"InspiredGitHub"` or `"none"` colors
  HTML and Word, while the PDF keeps Typst's own colors. <!-- exceptions: 16 -->
- In Word a callout's bar follows the paragraphs: it runs on beside another
  callout, a quote or a table, a nested callout's bar replaces the outer
  one's, a table inside a callout has no bar beside it, and a callout at the
  top of a page loses its top padding ([callouts](configuration.md#code-callouts-and-math)). <!-- exceptions: 23 -->

### Tables

- A table whose source gives no column widths fills the text width in every
  output, each column taking what its content asks. The columns agree while
  no cell wraps; where cells wrap, each program shares the width its own
  way. Give the columns widths in the source to make them agree. With
  `table.width = "content"`, a table with a caption is centred in the PDF and
  stays at the left in HTML and Word. <!-- exceptions: 12 -->
- The PDF draws a table's rules half their thickness past the table's sides;
  HTML and Word end them at its edges. <!-- exceptions: 26 -->
- On screen the browser draws rules in whole pixels. The built-in table rules
  fit exactly, but a width such as 1 pt is rounded and the rows move a
  little, and the rule above the endnotes is drawn a little thicker than in
  the PDF and Word. <!-- exceptions: 27 -->
- Word cannot put a list item's marker beside a table that starts the item:
  it writes the marker on a line of its own above the table, so the table
  and what follows sit lower than in HTML and the PDF. Start the item with a
  line of text to avoid it. <!-- exceptions: 28 -->
- Word draws a div's border, fill and padding around paragraphs only, so a
  table in a bordered, filled or padded div has no box around it in Word.
  HTML also leaves more room around such a table than the PDF. A div with
  spaces only agrees in all three. <!-- exceptions: 44 -->

### Notes and the bibliography

- HTML has no pages, so its footnotes are gathered at the end, numbered, with
  links back to each mark; their size, spacing, rule and marks are the
  design's ([footnotes](configuration.md#footnotes)). A note that ends in a
  list, code, a table or a rule puts its links back on a line of their own,
  the numbers stand in the list's column rather than indented, and a mark in
  text of a custom style with a size of its own keeps the body text's raise. <!-- exceptions: 1 -->
- In Word, a numbered bibliography label wider than its column, `[100]` and
  up at the built-in sizes, pushes the entry's first line to Word's next tab
  stop. The PDF and HTML widen the label instead. Raise
  `styles.Bibliography.indent.hanging` to make room. <!-- exceptions: 29 -->
- Word has one footnote rule for the whole document, a third as long as the
  first section's text width, which matters when later sections differ, as
  with `page.columns`. It also stands a little higher and runs a little
  longer than the PDF's, a note continued from the page before starts closer
  under it, and Word can end a page a line sooner when that line's note
  would fill the foot of the page. <!-- exceptions: 32 -->
- Code, tables, callouts, display equations, figures and styled divs inside a
  footnote keep their usual space above and below, in every output, rather
  than the note's smaller gap. <!-- exceptions: 33 -->
- Word follows a footnote's number with a hair space to match the PDF's gap.
  With a body font that lacks that character, such as Aptos or Georgia, Word
  takes it from another font, and the gap grows a little. <!-- exceptions: 35 -->

### Line and page breaks

- Each program finds its own line ends and page breaks: the design fixes the
  sizes and spaces, not where lines and pages end. Without hyphenation, a
  word longer than the line runs past the margin in the PDF, while HTML and
  Word break it without a hyphen; with hyphenation, each program has its own
  patterns. A paragraph with inline code can take a line more in the PDF, and
  under `text.justify` Word ends some lines elsewhere. A div kept together
  that is taller than a page breaks where it stands in the PDF, but first
  moves to a new page in Word and printed HTML, and a long table row can
  split at another line in Word ([named paragraph
  styles](configuration.md#named-paragraph-styles)). <!-- exceptions: 3 -->
- Word has one switch for widows and orphans. With one of `text.widows` and
  `text.orphans` at 1 and the other at 2, Word keeps two lines on both sides
  of a page break; set both the same for the outputs to agree. <!-- exceptions: 46 -->

### Word only

- A style's `frame` floats its divs beside the text in Word; HTML and the PDF
  ignore it ([frames in Word](configuration.md#frames-in-word)). <!-- exceptions: 13 -->
- In Word a div's alignment and size reach everything inside it, but its
  font, color, weight, italic and line height reach only the div's own
  paragraphs, not a table, callout, quote, list or heading inside it, which
  take them in HTML and the PDF. An equation inside the div keeps the body
  text's size in Word, and a footnote mark in a table, callout or quote
  inside it keeps the body text's raise. The built-in classes set only
  alignment and size. <!-- exceptions: 43 -->
- `page.columns` sets the body in columns in Word alone ([columns in
  Word](configuration.md#columns-in-word)), and the style names `Body Text`,
  `First Paragraph`, `List Item` and `Captioned Figure` restyle Word alone.

### HTML only

- On a screen set to dark mode, HTML switches to the theme's dark colors and
  dark code theme. The design sets the light colors, which print and the
  other outputs use. <!-- exceptions: 2 -->
- `text.measure`, `text.screen_scale`, `page.print` and `links.print_url` act
  in HTML alone.

### LaTeX

The sample LaTeX template takes the text size, line height, paragraph
spacing, fonts, paper, margins and colors from the design and keeps LaTeX's
own look for the rest ([LaTeX source](outputs.md#latex-source)):

- Headings, captions, lists, block quotes, horizontal rules and tables keep
  LaTeX's own look. The heading font is not used, and font files a design
  lists are not loaded. <!-- exceptions: 21 -->
- Code blocks and callouts keep the template's own frames, the subtitle
  keeps LaTeX's gap below the title, and the caption of a notebook panel is
  LaTeX's small size, not the `Subcaption` style. <!-- exceptions: 56 -->
- Footnotes and the bibliography are LaTeX's own. <!-- exceptions: 34 -->
- The page number is LaTeX's, centred at the foot of every page. The
  design's header, footer and their offsets are ignored, while the page
  color follows `colors.background`. <!-- exceptions: 38 -->
- `center` centres a div, `small` and `large` take LaTeX's own sizes, `left`
  and `right` do nothing, and every class of a div applies, where the other
  outputs take the first one that names a style. <!-- exceptions: 42 -->
- Direction, hyphenation, widows and orphans, kerning, ligatures and
  superscripts and subscripts are LaTeX's own, and the text stays left to
  right. <!-- exceptions: 49 -->
- A page break that opens the document makes no blank first page, since
  LaTeX starts no page that holds nothing. <!-- exceptions: 55 -->

### Typst sources

- A citation in raw Typst finds no entry unless that raw Typst places its
  own `#bibliography`. `writer check` warns, and a PDF build then stops with
  Typst's error. That bibliography is Typst's, without the design's
  `Bibliography` style. <!-- exceptions: 30 -->
- The PDF of a `.typ` source uses Typst's own bibliography and citations,
  without the `Bibliography` style, and so does a template that passes
  `bibliography:` to `writer-doc`. <!-- exceptions: 31 -->
- A `#pagebreak()` at the very end of a `.typ` source leaves an empty last
  page in its PDF, which Typst builds from the source; HTML, Word and LaTeX
  drop it, and writer warns ([page breaks](authoring.md#page-breaks)). <!-- exceptions: 51 -->
- A table of contents with nothing to list still prints its title in a
  `.typ` source's PDF; HTML, Word and LaTeX leave it out, and writer warns
  ([native Typst](typst.md#what-structured-outputs-can-read)). <!-- exceptions: 54 -->

### Colors outside the design

The syntax theme's colors for code, the 16 terminal colors of a notebook's
output and HTML's dark-mode colors are not the design's, nor is the LaTeX
sample's callout box, a pale tint of the kind's color under a white title.
