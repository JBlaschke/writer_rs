# Configuration

Writer reads `writer.toml` by walking up from the input file's directory and
using the first one found. `--config PATH` selects a specific file instead.
An existing Markdown document, notebook or Typst source needs no project
configuration to build with defaults.

## Precedence and paths

Settings combine in this order, from lowest to highest:

1. Built-in defaults.
2. The project `writer.toml`.
3. Document front matter, notebook metadata/front matter, or recognized native
   `writer-doc.with(...)` arguments.
4. Command-line overrides.

Tables merge key by key; lists replace the earlier list. HTML theme variables
are template defaults, not build settings. The theme chain also supplies
`[design]` settings, above writer's [built-in design](built-in-design.md) and
below the project and front matter; other theme variables do not enter build
configuration.

Paths in `writer.toml` are relative to that file. Front-matter paths are
relative to the source document. CLI template/reference paths are relative
to the working directory. Those origins are retained when another layer
overrides a different setting. A configured `build.out_dir` is relative to
the config file; the built-in `dist` is relative to the source.

For example:

```toml
[build]
targets = ["html", "pdf", "docx"]
out_dir = "publication"

[pdf]
system_fonts = false

[references]
bibliography = ["refs.bib"]
style = "apa"
```

Front matter can choose `bibliography: refs.bib`, `cite_style: apa`, `theme`,
`template`, `reference_doc` or `latex_template`, and can override matching
configuration tables. Unknown keys in a configuration table are errors;
other document front-matter keys become custom template variables.

## Built-in configuration

Print these defaults with `writer dump --default-config`. It takes no input
and ignores `--config`. This reference block is generated from that command.

<!-- generated: writer dump --default-config -->
```toml
[document]
lang = "en"                # BCP-47; front matter `lang` overrides
toc = false                # false | true (depth 3) | 1..6 (max heading level listed)
                           # the TOC goes after the title block unless the document places :::toc

[build]
out_dir = "dist"           # set here: relative to this file; default: relative to the input's directory
targets = ["html"]         # for .md/.ipynb inputs; subset of html, pdf, docx, latex, typst (order = output order)
typst_targets = ["pdf"]    # for .typ inputs

[markdown]
smart_punctuation = false  # comrak parse.smart
sourcepos = false          # emit position attributes in `build` HTML too (serve always does)
references = true          # parse @target references/citations; false for presenter decks with literal @handles
superscript = false        # comrak extension.superscript (x^2^)
subscript = false          # comrak extension.subscript (H~2~O); off because ~/paths in prose would subscript

[numbering]
headings = false           # false | true (≡ "1.1") | a typst numbering pattern string ("1.", "1.1", "A.1", "1.1.a")
figures = "document"       # "document" (1, 2, …) | "section" (1.1, 1.2, …; counters reset at level-1 headings)
equations = "labelled"     # "labelled" (only equations with a label) | "all" | "none"

[references]
bibliography = []          # .bib / .yaml files, relative to this file (front matter: relative to the document)
style = "ieee"             # a hayagriva style name (typst's names) or a path to a .csl file
locale = ""                # CSL locale; "" → document.lang

[math]
html = "katex"             # "katex" (client-side KaTeX, vendored) | "mathml" (math-core, no JS) | "image" (compiler-rendered SVG)
mathml_font = "embed"      # for MathML output (html = "mathml", and typst math under any html but "image"):
                           # "embed" (the math font inlined; New Computer Modern Math's woff2 is +≈1.01 MB as base64) | "system" (font-family rule only)
katex_options = {}         # passed to katex.render (e.g. { macros = { "\\R" = "\\mathbb{R}" } })

[html]
theme = "default"          # built-in name or a directory (relative to this file)
standalone = true          # false → <stem>/index.html + assets/ (site mode)
fonts = "embed"            # writer's own families (Libertinus Serif): "embed" (WOFF files inlined, +≈1.25 MB as base64
                           # in a standalone page; copied once in a site) | "system" (font-family names only)

[pdf]
template = ""              # a .typ file exporting `writer-doc` (typst-dialect.md §4); "" → built-in
paper = ""                 # any Typst paper name ("a4", "us-letter", …); "" → [design.page] paper (a4)
engine = "typst"           # use the embedded Typst compiler
allow_packages = false     # let the compiler download @preview packages (network)
system_fonts = true        # scan the system's fonts after the embedded ones (false for byte-identical PDFs)
font_paths = []            # extra font directories, searched after the embedded fonts and before the system's
timestamp = ""             # "" → front matter `date`, else SOURCE_DATE_EPOCH, else now; an RFC 3339 value pins it

[docx]
reference_doc = ""         # a .docx whose styles/page setup/headers/theme are used; "" → built-in
math = "omml"              # "omml" (editable Word equations, image fallback per equation) | "image" (always SVG+PNG)
update_fields = true       # ask Word to update fields (TOC page numbers, SEQ) on open; false keeps the cached values

[latex]
template = ""              # minijinja .tex template with \VAR{preamble} and \VAR{body}; "" → the built-in sample
top_level = "section"      # "part" | "chapter" | "section": what a level-1 heading becomes
cite = "biblatex"          # "biblatex" | "natbib" | "plain"
emit_bibliography = false  # true → writer appends \printbibliography / \bibliography{...} at the end of the body
code = "verbatim"          # "verbatim" (fancyvrb Verbatim) | "highlighted" (syntect tokens as \Wr* macros) | "listings"
tables = "longtable"       # "longtable" | "tabular" (floating table environment)
booktabs = true            # \toprule/\midrule/\bottomrule; false → \hline
cleveref = false           # \cref instead of "Figure~\ref"
figure_placement = "htbp"  # the [..] option of figure/table environments; "H" needs the float package; "" for none
engine = "pdflatex"        # "pdflatex" | "xelatex" | "lualatex": selects the Unicode policy and the lints; writer never runs TeX
unicode = "auto"           # "auto" (map for pdflatex, keep otherwise) | "map" (maths symbols → macros) | "keep"
cell_prompts = false       # notebook cells wrapped in writercell{In|Out}{n}
wrap = 0                   # prose line-wrap column; 0 = none

[typst]
strict = false             # W-TYP-* and E-TYP-MATH-CODE become errors for HTML/DOCX/LaTeX;
                           # --strict additionally escalates unsupported-construct and math-conversion-failed
package_paths = []         # extra local package roots ({root}/{namespace}/{name}/{version})

[notebook]
mime_priority = ["text/html", "image/svg+xml", "image/png", "image/jpeg", "image/gif", "image/webp",
                 "text/markdown", "text/latex", "application/json", "text/plain"]
hide_input_tags  = ["hide-input", "remove-input"]
hide_output_tags = ["hide-output", "remove-output"]
remove_cell_tags = ["remove-cell", "hide-cell", "skip"]
cell_options = true        # read quarto-style `#| key: value` lines
show_prompts = true        # In [n] / Out [n] in HTML, DOCX and PDF

[serve]
host = "127.0.0.1"
port = 3000
open = false
view = ""                  # "" → "pages" for .typ inputs, "web" otherwise | "web" | "pages"

# [design]                # optional cross-format typography, styles and furniture
# See docs/spec/design.md for all keys; unset values take the built-in design.
```

## `[document]`

| Key | Default | Purpose |
|---|---|---|
| `lang` | `"en"` | Language, localized document terms, hyphenation patterns and text direction |
| `toc` | `false` | TOC off, on through level three, or depth one to six; left out, with a warning, when it lists no heading |

`lang` also sets the direction of the text; there is no separate key. The
languages `ar`, `dv`, `fa`, `he`, `ks`, `pa`, `ps`, `sd`, `ug`, `ur` and `yi`
(Arabic, Hebrew, Persian, Urdu and others) run right to left in HTML, the PDF
and Word: paragraphs, headings and list items start at the right margin, and
indents, quote and callout bars, list markers and the bibliography's labels
move to the right with them. Code and equations stay left to right, and the
header and footer keep the sides their keys name, as do a table column
aligned left or right (`:---`, `---:`) and, in a Typst source, `#align(left)`
and `#align(right)`. Dates are printed as
written and page numbers in Western digits (1, 2, 3) in every language. If
the body font lacks the language's letters, each output picks a fallback font
of its own, so the text can differ in width and height; name a font with
those letters under [`[design.fonts]`](#font-families-and-files) to make
them agree. A `lang` or `dir` attribute on a span or div changes the
direction in HTML only. The LaTeX sample template stays left to right.

## `[build]`

| Key | Default | Purpose |
|---|---|---|
| `out_dir` | `"dist"` | Default output directory |
| `targets` | `["html"]` | Markdown/notebook outputs |
| `typst_targets` | `["pdf"]` | Native Typst outputs |

## `[markdown]`

| Key | Default | Purpose |
|---|---|---|
| `smart_punctuation` | `false` | Typographic punctuation substitutions |
| `sourcepos` | `false` | Source positions in built HTML; preview always includes them |
| `references` | `true` | Scan document references and citations |
| `superscript` | `false` | Enable `x^2^` syntax |
| `subscript` | `false` | Enable `H~2~O` syntax |

## `[numbering]`

| Key | Default | Purpose |
|---|---|---|
| `headings` | `false` | Off, true, or a numbering pattern such as `"1.1"` |
| `figures` | `"document"` | Whole-document or section-scoped counters |
| `equations` | `"labelled"` | Number labelled, all, or no display equations |

## `[references]`

| Key | Default | Purpose |
|---|---|---|
| `bibliography` | `[]` | Bibliography files in configured order |
| `style` | `"ieee"` | Bundled style name or independent CSL file path |
| `locale` | `""` | Citation locale; empty uses the document language |

Bibliographies accept `.bib`, `.yaml` and `.yml`, case-insensitively. Keys
must be unique across files, including repeated inputs. CSL files must be
independent styles; a filename such as `journal.xml` works without a `.csl`
suffix. Named bundled styles need no file.

Unreadable/malformed bibliographies and invalid styles fail build and dump
preparation, including native PDF. Preview and check retain a named resource
finding and continue without that library so you can repair the configuration.
LaTeX export requires `.bib` resources even when YAML resolves in other formats.

## `[math]`

| Key | Default | Purpose |
|---|---|---|
| `html` | `"katex"` | KaTeX, MathML or equation images for HTML |
| `mathml_font` | `"embed"` | Embedded or system font when MathML is emitted: the design's math font, New Computer Modern Math unless set (about 1.01 MB in a standalone page), or the files a math font declares |
| `katex_options` | `{}` | KaTeX options, including math macros |

## `[html]`

| Key | Default | Purpose |
|---|---|---|
| `theme` | `"default"` | Built-in theme or directory |
| `standalone` | `true` | One HTML file instead of a site directory |
| `fonts` | `"embed"` | `"embed"` inlines writer's Libertinus fonts (about 1.25 MB in a standalone page) and, in a page with code blocks, inline code or notebook cells, DejaVu Sans Mono (about 0.54 MB); `"system"` names the families only |

## `[pdf]`

| Key | Default | Purpose |
|---|---|---|
| `template` | `""` | Generated-PDF template; empty uses the built-in one |
| `paper` | `""` | Typst paper name; empty keeps the design's `page.paper` (A4 by default) |
| `engine` | `"typst"` | Embedded Typst PDF compiler |
| `allow_packages` | `false` | Permit external package downloads |
| `system_fonts` | `true` | Discover system fonts after embedded/configured fonts |
| `font_paths` | `[]` | Additional local font directories |
| `timestamp` | `""` | Pin an RFC 3339 compiler timestamp |

For repeatable PDF output, pin a timestamp and set `system_fonts = false`.
With an empty timestamp, writer uses a document date when provided, then
`SOURCE_DATE_EPOCH`, then the current time. Preview/watch retains one session
timestamp and caches fonts; restart after changing font files. The Markdown
[`{{today}}` placeholder](authoring.md#todays-date) follows the same timestamp
in every output, but skips the document date.

## `[docx]`

| Key | Default | Purpose |
|---|---|---|
| `reference_doc` | `""` | Styles/page setup reference; empty uses built-in |
| `math` | `"omml"` | Editable equations with fallback, or images throughout |
| `update_fields` | `true` | Ask Word to refresh fields on opening |

## `[latex]`

| Key | Default | Purpose |
|---|---|---|
| `template` | `""` | LaTeX template; empty uses the sample |
| `top_level` | `"section"` | Command for level-one headings |
| `cite` | `"biblatex"` | Citation command family: biblatex, natbib or plain |
| `emit_bibliography` | `false` | Append the selected bibliography command to the body |
| `code` | `"verbatim"` | Verbatim, highlighted macros or listings |
| `tables` | `"longtable"` | Longtable or floating tabular output |
| `booktabs` | `true` | Use booktabs rules |
| `cleveref` | `false` | Use cleveref reference commands |
| `figure_placement` | `"htbp"` | Figure/table float placement |
| `engine` | `"pdflatex"` | Source/Unicode policy for the chosen external engine |
| `unicode` | `"auto"` | Engine-dependent mapping, map or keep |
| `cell_prompts` | `false` | Prompt environments around notebook input/result output |
| `wrap` | `0` | Prose wrapping column; zero disables wrapping |

Custom templates own their citation packages and bibliography placement.
Writer exports source and resources; it never invokes the selected engine.
See [customization](customization.md#latex-template).

## `[typst]`

| Key | Default | Purpose |
|---|---|---|
| `strict` | `false` | Escalate specified Typst portability findings |
| `package_paths` | `[]` | Local package roots containing namespace/name/version |

## `[notebook]`

| Key | Default | Purpose |
|---|---|---|
| `mime_priority` | `["text/html", "image/svg+xml", "image/png", "image/jpeg", "image/gif", "image/webp", "text/markdown", "text/latex", "application/json", "text/plain"]` | Saved representation preference |
| `hide_input_tags` | `["hide-input", "remove-input"]` | Hide cell source |
| `hide_output_tags` | `["hide-output", "remove-output"]` | Hide saved outputs |
| `remove_cell_tags` | `["remove-cell", "hide-cell", "skip"]` | Remove entire cells |
| `cell_options` | `true` | Read initial `#|` option comments |
| `show_prompts` | `true` | Show saved input/output execution counts |

Disabling option comments does not disable `metadata.writer`. No notebook
setting executes code. See [notebooks](notebooks.md) for precedence and tags.

## `[serve]`

| Key | Default | Purpose |
|---|---|---|
| `host` | `"127.0.0.1"` | Listening interface |
| `port` | `3000` | Port; zero chooses a free one |
| `open` | `false` | Open the preview in a browser |
| `view` | `""` | Default by input kind, or explicitly web/pages |

## `[design]`

Design settings describe typography, named paragraph styles and page furniture
for HTML, Typst PDF and Word; the LaTeX sample template reads the text, fonts,
paper, margins and colors ([LaTeX source](outputs.md#latex-source)). They can
live in the theme's `theme.toml`, the project's `writer.toml` or document front
matter, and merge over writer's [built-in design](built-in-design.md). Theme
inheritance merges parent first; project settings then front matter override
individual keys. Lists replace earlier lists. An absent or empty design
changes nothing, so the document keeps the built-in design.

```yaml
---
design:
  text:
    size: 12pt
  page:
    margin:
      top: 30mm
---
```

Lengths are non-negative strings with `pt`, `mm`, `cm`, `in` or `em`; a bare
number is invalid. One em is `text.size`, 11 pt in the built-in design, except
in a named style that sets its own `size`, where it is that size; the style's
`size` can itself be in em of `text.size`. writer turns em into points when it
reads the design, and `text.size` itself needs an absolute unit. Line height
accepts a positive number for a multiple of the font size or a length for an
exact baseline pitch. Colors accept `#rgb`, `#rrggbb` or a declared color
token: `text`, `accent`, `muted`, `link`, `background`, `border`, `code_bg`,
`highlight` or `error`.
Color tokens can refer to each other but cannot form a cycle. Weights accept
`normal`, `medium`, `semibold`, `bold` or integers 100–900 in steps of 100.

A key you leave unset keeps the built-in value shown below, in every output;
the [built-in design](built-in-design.md) lists them all and where the outputs
still differ.
`<role>` means `body`, `heading`, `mono` or `math`; `<slot>` means `header`
or `footer`;
`<kind>` means `note`, `tip`, `important`, `warning`, `caution` or `other`;
`<Name>` is an arbitrary declared paragraph-style name.

### Font families and files

| Key | Type / unit | Default and effect |
|---|---|---|
| `fonts.body` | Family string or font table | `"Libertinus Serif"`: body text in every output; headings and title lines follow it until you set `fonts.heading` |
| `fonts.heading` | Family string or font table | `"Libertinus Serif"`: headings and title lines in every output; follows your `fonts.body` until you set it |
| `fonts.mono` | Family string or font table | `DejaVu Sans Mono`: code blocks, inline code and notebook prompts in every output |
| `fonts.math` | Family string or font table | `New Computer Modern Math`: equations in the PDF, in HTML's MathML and equation images, and in Word |
| `fonts.<role>.family` | String | Required when using a font table |
| `fonts.<role>.files` | List of file paths | `[]`; HTML embeds/copies files, PDF loads them, Word uses family names only |

Paths are relative to the file that declares them, before merging. Theme
paths must remain inside the theme directory. A child font file list replaces
the parent's list. Files are optional, but each declared file must exist.

writer bundles DejaVu Sans Mono and New Computer Modern Math. HTML serves the
mono faces to a page with code ([`[html] fonts`](#html)) and embeds the math
font where it emits MathML ([`[math] mathml_font`](#math)); KaTeX keeps its
own fonts. A `fonts.math` table's files replace the bundled font there, and a
family without files is named only. Word names `fonts.math` as the font of
its equations (New Computer Modern Math under its installed name,
NewComputerModernMath), so Word shows it only where it is installed and
otherwise sets equations in its own math font, Cambria Math, without a
notice. HTML's MathML stack names the installed
names too, for `mathml_font = "system"`.

### Body text

| Key | Type / unit | Default and effect |
|---|---|---|
| `text.size` | Length | `"11pt"`: the body text's size and the em of the design's lengths; HTML on screen scales it by `text.screen_scale` |
| `text.line_height` | Positive multiple or Length | `1.6`: the line pitch as a multiple of the font size; a length sets an exact pitch |
| `text.paragraph_spacing` | Length | `"1.15em"`: the space after each body paragraph, with none before, in every output |
| `text.justify` | Boolean | `false`: ragged right; `true` justifies body text. Headings and the table of contents are never justified: they keep their own alignment, or follow a div that centres or right-aligns its text |
| `text.measure` | Length; em of `text.size` | `"42em"`: HTML on screen only, the longest line of text; print, the PDF and Word fill the width between the margins |
| `text.screen_scale` | Number above 0 | `1.0909090909090908`: HTML on screen only, scales the text and the design's other sizes, spaces, indents and padding, whatever unit they are written in; line widths (a style's border, table rules, the footnote rule and the title block's rule), the page and the header and footer keep their set size; the built-in value shows text at the browser's default size |
| `text.hyphenate` | Boolean | `false`: no automatic hyphenation; `true` hyphenates by the document's language everywhere but code, links and the table of contents, in every output |
| `text.widows` | `1` or `2` | `2`: a paragraph that runs onto a new page brings at least two lines to it; `1` lets a single line stand at the page's top |
| `text.orphans` | `1` or `2` | `2`: a paragraph that starts at the foot of a page leaves at least two lines there; `1` lets a single line stand there |
| `text.kerning` | Boolean | `true`: the font's kerning, which moves letter pairs such as "AV" closer, in every output |
| `text.ligatures` | Boolean | `true`: the font's standard ligatures, such as "fi" and "ffl", in every output |
| `text.script_size` | Length; em of the text around | `0.65em`: the size of superscripts and subscripts |
| `text.superscript_raise` | Length; em of the text around | `0.25em`: how far a superscript rises |
| `text.subscript_lower` | Length; em of the text around | `0.15em`: how far a subscript drops |

A `text.line_height` multiple is the line pitch as a multiple of the font size
in every format. Word's own line spacing multiplies the font's single line
instead: Libertinus Serif's is 1.14 times its size and Source Sans 3's is 1.42.
writer therefore divides the value by the single line of the font it applies to.
It reads that line from the declared font files, `[pdf] font_paths`, writer's
embedded fonts and, when `[pdf] system_fonts` is true, the installed fonts. A
family it cannot find is assumed to have Calibri's single line. Declare the font
files, or enable system fonts, for Word lines as high as HTML's.

The PDF keeps the same geometry and builds it as Word does. A line is a box
as tall as the line pitch, and the boxes of one paragraph stack with nothing
between them. The box holds the font's ascent above the baseline (less when
the line height is smaller than the font's own), or four fifths of the pitch
when the line height is a length. For that, `writer-doc` sets the top and
bottom edge of the text from the font's metrics and Typst's leading to zero.
Lines are then the multiple of the size apart and a paragraph break adds
exactly the spacing, in all three formats; named styles and furniture lines
follow the same rule at their own size. A Typst template that delegates to
`writer-doc` inherits this; [the PDF
template](customization.md#generated-typst-pdf-template) lists what it means
for a template's own rules.

HTML has the same pitch and the same spaces. CSS centres the text in its line
box, where Word and the PDF hang it from the font's ascent, so the lines of
each style sit a fixed distance from where the other two outputs put them.
Where two styles meet, such as a heading and the text after it, the gap can
differ by up to about 2 pt at the built-in sizes ([built-in
design](built-in-design.md#where-the-outputs-differ)).

In Word, `text.paragraph_spacing` becomes the space after Body Text and First
Paragraph and the document's default space after. Styles with spaces of their
own, such as the headings, `Compact` in table cells and a tight list's items
([lists](#lists)), keep them in every output; change them under [named
paragraph styles](#named-paragraph-styles).

Hyphenation is a switch of its own: `text.justify` does not turn it on, so a
justified document breaks lines only at spaces until `text.hyphenate` is
true. With it on, headings, captions, notes and table cells hyphenate too;
inline code, code blocks, links, cross-references and the entries of the table
of contents never do, so a link or a reference stays whole on its line. Each
output has its own hyphenation patterns, so a few line ends can still differ
between them.
Without hyphenation, a word longer than the line runs past the margin in the
PDF, while HTML and Word break it without a hyphen. Word hyphenates a language
only when it names a region, so writer adds the main one, as
[Word output](outputs.md#word) describes.

`text.widows` and `text.orphans` accept only 1 or 2; any other number is an
error, since the PDF and Word keep at most two lines. Word has one setting
for both: when either is 2, Word keeps two lines at both ends of a page
break, and only when both are 1 does it let a single line stand.

A superscript or subscript is `text.script_size` of the text it sits in,
raised by `text.superscript_raise` or lowered by `text.subscript_lower` of
that text, each rounded to half a point as Word holds sizes: in 11 pt body
text a script is 7 pt, raised 3 pt or lowered 1.5 pt, in a 20.5 pt heading
13.5 pt, raised 5 pt or lowered 3 pt. The PDF, HTML and Word draw it at the
same size and height, and no line grows to make room for it in the PDF and
HTML; Word makes a line with a subscript about half a point taller (about
one point in a heading). Footnote marks keep their own size and raise under
[footnotes](#footnotes).

### Colors

| Key | Type / unit | Default and effect |
|---|---|---|
| `colors.text` | Color | `#23262b`: the text, math included, in every output |
| `colors.accent` | Color | `#366b76`: the HTML accent token (link hover and focus) |
| `colors.muted` | Color | `#5c626d`: captions, code line numbers, block quotes, notebook prompts and the HTML muted token |
| `colors.link` | Color | `#235c93`: links and resolved cross-references |
| `colors.background` | Color | `#ffffff`: HTML background, which in print fills the whole sheet, margins included, PDF page fill, and in Word a picture of the colour behind every page (white adds none) |
| `colors.border` | Color | `#c8c9c3`: the title block's closing rule, the edge of block quotes and horizontal rules |
| `colors.code_bg` | Color | `#f2f1ec`: the fill of code blocks, of a notebook cell's code and text output and of inline code, through `code.background` |
| `colors.highlight` | Color | `#fff0b3`: highlighted code lines and inline highlights |
| `colors.error` | Color | `#cc0000`: unresolved references and citations, `[?label]`; the rule beside a notebook's error output and standard-error stream, on a 7% tint of it over `colors.background` |
| `colors.callout.<kind>` | Color | A callout's bar, and its `callout.fill` tint, in the order of `<kind>` above (`other` for every kind without its own): `#326b9a`, `#2c7758`, `#7954a1`, `#946118`, `#b24438`, `#5c626d` |

Printed HTML keeps the design's colors: writer repeats them after the default
theme's print stylesheet. A theme's own entries still override them, in print
as on screen. The LaTeX sample template defines the palette as `writer…`
colors: hyperref's links take `colors.link`, unresolved marks `colors.error`
and callout boxes `colors.callout`, while contents entries and footnote marks
keep the text color; it draws no underline.

### Links

| Key | Type / unit | Default and effect |
|---|---|---|
| `links.underline` | Boolean | `true`: a solid, continuous underline under links and resolved cross-references (in `colors.link`) and under unresolved references and citations (in `colors.error`) |
| `links.print_url` | Boolean | `false`: `true` makes printed HTML append an external link's address after its text |

The underline has the body font's own thickness and position, in Word, HTML
on screen and in print, and the PDF, and it runs through descenders instead
of breaking around them. Contents entries keep the text color without an
underline, and footnote markers, the title block's email and the page
furniture's links keep their own look. With `underline = false` links and
references keep their colors without the line. In printed HTML Chrome rounds
the line to whole CSS pixels: at 11 pt it is 0.75 pt thick, 0.31 pt more than
the PDF's 0.44 pt, and its centre is 0.27 pt lower.

### Lists

| Key | Type / unit | Default and effect |
|---|---|---|
| `lists.tight_spacing` | Length; em of `text.size` | `0.25em`: between the items of a tight list, and between an item's text and a nested list or another block under it |
| `lists.indent` | Length; em of `text.size` | `2.75em`: from the text a list belongs to (the body text, a quote's or an item's) to the text of its items |
| `lists.marker_gap` | Length; em of `text.size` | `0.75em`: between a marker's right edge and the item's text |
| `lists.bullets` | Non-empty list of strings | `["•", "◦", "‣"]`: the bullets by depth, repeating |

A list is one block, as a paragraph is: no space above it and
`text.paragraph_spacing` below it. The items of a tight list, the usual
Markdown list without blank lines between its items, are `tight_spacing`
apart, and so are an item's text and a nested list under it. A loose list's
items are the paragraph spacing apart.

Every level of a list adds `indent`, whether the list is bulleted or
numbered, and its marker ends `marker_gap` before the text, right-aligned:
a number such as `10.` grows to the left. The bullets cycle by depth, so a
bulleted list inside a numbered one takes the second bullet. Bullets and
numbers are in the body font in all three outputs. A nested numbered list
counts from 1 on its own (`1.`, not `1.1`). A task item (`- [ ]` or `- [x]`)
shows its box where the bullet would be, with no bullet beside it: Word
draws `☐` or `☒` in Segoe UI Symbol, the PDF in the design's mono font
(`fonts.mono`, DejaVu Sans Mono when unset), with the bundled DejaVu Sans
Mono for a box that font lacks, and HTML the browser's checkbox.

A list inside a block quote, a definition or a div starts at that block's
text. In Word the items of a tight list take the `List Item` style, whose
spaces are `tight_spacing`; declaring `List Item`'s spaces would change Word
alone, and `writer check` warns about it.

### Code, callouts and math

| Key | Type / unit | Default and effect |
|---|---|---|
| `code.background` | Color | `code_bg`: the fill behind code blocks, a notebook cell's code and text output, and inline code |
| `code.padding` | Length or sides table; em of `Source Code`'s size | `1em` on each side (9.5 pt): between the fill's edge and the code |
| `code.radius` | Length; em of `text.size` | `0.25em`: the fill's corners in HTML and the PDF; Word's are square |
| `code.line_height` | Positive multiple or Length | `1.5`: the code's line pitch, where `Source Code` sets no `line_height` |
| `code.theme` | String | `"InspiredGitHub"`: the syntax colors; `"none"` turns them off |
| `callout.border_width` | Length; em of `text.size` | `0.25em`: the bar on a callout's left, in its `colors.callout.<kind>` |
| `callout.fill` | Number from 0 to 1 | `0`: a tint of the kind's color behind the callout, mixed over `colors.background`; 0 draws none |
| `callout.padding` | Length or sides table; em of `text.size` | `{ top = "0.85em", right = "1.15em", bottom = "0.85em", left = "1.15em" }`: between the box's edges and the text, on the left from the bar |
| `callout.radius` | Length; em of `text.size` | `0pt`: the box's corners in HTML and the PDF |

A padding is one length for every side or a table of `top`, `right`,
`bottom` and `left`, as `page.margin` is. `code.padding`'s em is the size of
the `Source Code` style, so at the built-in sizes a code block is 9.5 pt text on a
14.25 pt pitch, 9.5 pt in from the text around it, in all three outputs. A
code block has no space above it, keeping the space below the block before,
and the paragraph spacing below it; tabs stop every 4 columns. Word draws one
paragraph per line in a box of borders and shading, keeps the first two and
the last two lines of a block together, and shows inline code at its size on
the fill, without padding or rounded corners.

`code.theme` takes `"none"` or one of the syntax themes writer bundles; an
unknown name is an error that suggests the closest one, and the terminal
themes `ansi`, `base16` and `base16-256` are refused. A theme other than
`"InspiredGitHub"` colors HTML and Word; the PDF keeps Typst's own colors for
it. Plain code is `colors.text` on `code.background` in every theme, and
printed HTML takes `code.theme` too.

A notebook cell's input and outputs are the paragraph spacing apart. With
`[notebook] show_prompts`, `In [n]:` and `Out [n]:` are lines in the `Cell
Prompt` style above the code and the counted result, kept with what follows.
An error output and a stream on standard error are code boxes with a rule in
`colors.error` on their left, on a 7% tint of it.

A callout is a block with `Callout`'s spaces, 1.5em above and below, and its
title takes `Callout Title`: the heading font, bold, in the text color, 0.4em
above the body. Its text is `border_width` plus the left padding in, 15.4 pt
at the built-in sizes. Word draws the bar as the paragraphs' left border,
through their spacing, so writer moves the space around a callout onto the
paragraphs before and after it, and the bar runs along the padding as in HTML
and the PDF. Beside another callout, a block quote or a table the bar runs on
through the space between them, and a callout at the top of a page loses its
top padding in Word. In Word a callout nested in another draws its bar in
place of the outer one's, which stops where the inner callout starts.

A display equation has `Equation`'s spaces, 1.5em above and below, and never
breaks across pages. Its font is `fonts.math`. Word lays out its equations
itself: it leaves more room above a display equation and less below it than
HTML and the PDF, and a line holding an inline fraction grows taller.

### Tables

| Key | Type / unit | Default and effect |
|---|---|---|
| `table.rules.outer` | Length; em of `text.size` | `1.5pt`: the rules above and below a table |
| `table.rules.header` | Length; em of `text.size` | `0.75pt`: the rule under the header rows |
| `table.rule_color` | Color | `text`: the color of the three rules |
| `table.inset_x` | Length; em of `text.size` | `0.65em`: between a column's edges and its text |
| `table.header_weight` | Weight | `bold`: the header rows, and header cells in the body such as a data frame's index |
| `table.header_fill` | Color | Unset: no fill; a color fills the header rows |
| `table.width` | `"full"` or `"content"` | `"full"`: a table whose source gives no column widths spans the text width, each column as wide as its content asks; `"content"` makes the table only as wide as its content |
| `table.space_before` | Length; em of `text.size` | `1.5em`: above a table without a caption |
| `table.space_after` | Length; em of `text.size` | `1.5em`: below a table without a caption |

A table has three rules and no others: above it, under its header rows and
below it. Its cells take the `Compact` style, whose `space_before` and
`space_after`, 0.5em each, are the space above and below a cell's text, so
a row is one line of text plus 1em, plus a rule's width where one runs
between two rows. `Compact` aligns cells left and never justifies them; a
column the source aligns centre or right keeps that. Column widths the
source gives are kept, and a table whose given widths add up to less than
the text width is that wide. A table with a caption is a figure and takes
`Figure`'s spaces instead of `space_before` and `space_after`.

### Footnotes

| Key | Type / unit | Default and effect |
|---|---|---|
| `footnotes.separator.length` | Percentage of the text width | `33%`: the rule above the notes |
| `footnotes.separator.width` | Length; em of `text.size` | `0.5pt`: the rule's thickness |
| `footnotes.separator.color` | Color | `border`: the rule's color |
| `footnotes.gap` | Length; em of `text.size` | `0.5em`: between the rule and the first note, between two notes, and between the paragraphs, lists and quotes of one note |
| `footnotes.clearance` | Length; em of `text.size` | `1em`: between the text above the notes and the rule |
| `footnotes.raise` | Length; em of the text the mark sits in, not below zero | `0.25em`: how far a mark and a note's own number rise above the line they sit on, rounded to half a point: 3pt in 11pt text, 2.5pt in a 10pt note or caption |

A note's text takes the `Footnote Text` style, 0.9em of the body, and its
number starts 1em of that size in from the text's edge while its later lines
start at the edge (`indent = { first_line = "1em" }`). An `indent` without
`first_line`, such as `indent = "0pt"`, puts the number at the edge; a left
or right indent moves the whole note, and `align` aligns it. The mark in the
text and the note's own number take `Footnote Reference`, 0.65em of the
body, in the text's color. They are raised by `footnotes.raise` rather than
set as superscripts, by the same amount in the PDF, HTML and Word: an em
raise is of the text around the mark, so a mark in a heading rises higher
than one in a paragraph, and one in a caption or a note less. At the
built-in sizes this is low enough that no line grows to make room for
them. With other sizes the PDF and HTML still keep every line, but Word can
make a note's first line a fraction of a point taller: about 0.3pt with
10pt or 12pt text, and 0.7pt with 9pt notes in 11pt text. In HTML a mark
in the text of a custom style with a size of its own keeps the body's
raise. Each bibliography entry takes `Bibliography`: 0.95em of the body,
0.75em of its own size between entries, and a hanging indent of 2em of its
own size (`indent = { hanging = "2em" }`), which is also the column a
numbered style's labels sit in.

HTML has no pages, so its notes are collected at the end of the document,
numbered, with a link back to each mark; their size, spacing, rule and marks
are the same as in the PDF and Word. Each cited item links to its entry in
the bibliography in all three formats, in the text's color and without an
underline.

### Page geometry and furniture slots

| Key | Type / unit | Default and effect |
|---|---|---|
| `page.paper` | Typst paper-name string | `"a4"`: the paper of the PDF, Word and printed HTML; `[pdf] paper` replaces it while no design sets `page.paper` |
| `page.margin` | Length or sides table | `"25mm"` on every side, in every output (printed HTML included); a length sets all four sides, a table only the sides it names |
| `page.margin.top` | Length | `"25mm"` |
| `page.margin.right` | Length | `"25mm"` |
| `page.margin.bottom` | Length | `"25mm"` |
| `page.margin.left` | Length | `"25mm"` |
| `page.header_offset` | Length from page top | Unset: half the top margin, in every output |
| `page.footer_offset` | Length from page bottom | Unset: half the bottom margin, in every output |
| `page.print` | `"margin-boxes"` or `"fixed"` | `"margin-boxes"`; HTML print behavior |
| `page.columns` | Column count or columns table | Unset: one column; Word only, see [columns](#columns-in-word) |
| `page.background` | Background table | Unset: no page background |
| `page.header` | Furniture table | Unset: no header |
| `page.footer` | Furniture table | `{ lines = ["{page}"], align = "center" }`: the page number, centred, on every page, small and muted from the `Footer` style; HTML shows it in print only |

Every output takes the Typst paper names and gives the page the size the PDF
has. HTML writes the common names as CSS page sizes and the other Typst names
as dimensions. A name Typst does not know, or one in capitals such as `"A4"`,
is an error in `writer check` and in every build, whatever the output, and
the message names the file or front matter that set it.

A footer you declare replaces the built-in page number whole: it keeps none
of its lines or alignment, so include `{page}` in your footer when you want
the number. Its text still takes the `Footer`
style's size and colour unless the footer sets its own. A theme
that extends another theme still adds to that theme's footer key by key. An
empty `[design.page.footer]` removes the page number from every output, and
an empty `[design.page.footer.rest]` keeps it on page one only, still in
print only in HTML.

The offsets are measured from the paper's edge to the nearest line of the
header or footer: the top of the header's first line, the bottom of the
footer's last. Half the margin keeps the furniture in the middle of the
margin whatever its size, and a footer at the default 25 mm margin sits
12.5 mm from the bottom edge in the PDF, Word and printed HTML alike. The
lines use the font and line height of the `Header` and `footer` styles,
else the body text's.

A header or footer taller than the room its offset leaves inside the margin
behaves differently: Word moves the body text away from it, while the PDF and
HTML keep the text where the margin puts it and print the furniture over it.
`writer check` warns when that happens (`design-furniture-overflow`); a larger
margin or a smaller offset fixes it. At the default line height the built-in
page number fits any bottom margin of 10 mm or more.

### Columns in Word

`page.columns` sets the Word body in columns, like a journal article. A count
is shorthand for `{ count = N }`.

| Key | Type / unit | Default and effect |
|---|---|---|
| `page.columns.count` | Integer from 1 to 16 | Required in a table; 1 leaves the document in one column |
| `page.columns.gap` | Length | Unset: 0.5 in (36 pt) between columns |
| `page.columns.start` | `"body"` or `"after-rule"` | `"body"`: columns start at the first body block, after the title block; `"after-rule"`: after the body's first top-level `---`, so the blocks above it form a full-width lead section (without a `---`, at the first body block) |

```toml
[design.page]
columns = { count = 2, gap = "7mm", start = "after-rule" }
```

The title block, the lead section and every top-level figure, including
captioned tables, run across the full text width; the rest of the body is in
columns. Word balances the columns above each figure, so text reads down the
left column and then the right before the figure, and a figure that does not
fit on the rest of a page moves to the next one. Images, uncaptioned tables
and equation images in a column are sized to the column width, and so are
those in a footnote referenced from a column. Each part is a Word section
with the same headers and footers (the first-page header and footer stay on
page one), and footnote numbers run on across them. A reference document's
page setup takes precedence: `page.columns` is not applied, and the
reference's own section, including any columns it sets, is kept. HTML and PDF
do not apply `page.columns`. A theme's HTML templates (`theme.design`) and a
Typst template (`sys.inputs.writer-design`) can read the value and set their
own columns; theme CSS cannot read it.

### Page background

`[design.page.background]` paints one image behind everything on the page, for
photo covers and preprinted stationery. A string image is shorthand for
`{ src = "path" }`. An empty table removes an inherited background; a
non-empty table must name an image.

| Key | Type / unit | Default and effect |
|---|---|---|
| `page.background.image` | Path string or image table | Required; the picture |
| `page.background.image.src` | File path | Required in an image table |
| `page.background.image.fit` | `"cover"`, `"contain"` or `"stretch"` | `"cover"` fills the page and crops; `contain` fits inside it; `stretch` ignores the aspect ratio |
| `page.background.image.align` | One or two of `top`, `bottom`, `left`, `right`, `center` | `"center"`; the part `cover` keeps, or where `contain` places the picture |
| `page.background.pages` | `"first"` or `"all"` | `"first"`: page one only |

PDF places the picture at full page size before the header and footer. Word
anchors it behind the text in the first-page header, enabling a different
first page, or in every header for `"all"`. HTML paints the first paper height
of the screen page behind the content; printing paints the first page, or
every page, inside the `@page` margins, because browsers do not support
`background` on `@page :first`. A theme that needs a bleed to the paper edge
sets `@page { margin: 0 }` in its print CSS and pads the content itself. A
background declares no furniture slot, so built-in page numbering stays. The
`colors.background` colour lies under the picture in every output.

### Furniture contents and variants

The same keys apply to `[design.page.header]` and `[design.page.footer]` and
to their optional `.first` and `.rest` variants. A variant replaces the base
slot for its page class; it does not inherit its contents. An empty table
explicitly clears the slot or variant. Variants cannot contain more variants.

| Key | Type / unit | Default and effect |
|---|---|---|
| `page.<slot>.image` | Path string or image table | None |
| `page.<slot>.lines` | List of strings or line tables | `[]`; left/main column |
| `page.<slot>.right_lines` | List of strings or line tables | `[]`; flush-right companion column |
| `page.<slot>.rule` | Boolean or rule table | False; true draws a 0.5 pt rule in `colors.accent`, below headers and above footers |
| `page.<slot>.align` | `left`, `center` or `right` | Header center; footer left; `justify` is invalid. With `right_lines`, `lines` stay flush left in every format |
| `page.<slot>.size` | Length | The `Header` or `Footer` style's size: the body size for a header, 0.75 × body size for a footer |
| `page.<slot>.color` | Color | The `Header` or `Footer` style's colour: `colors.text` for a header, `colors.muted` for a footer |
| `page.<slot>.weight` | Weight | Normal (400) |
| `page.<slot>.italic` | Boolean | False |
| `page.<slot>.first` | Furniture table | Base slot on page one |
| `page.<slot>.rest` | Furniture table | Base slot on subsequent pages |

Text is plain text. `{page}` and `{pages}` are counters in PDF, Word and
printed HTML; screen HTML uses `1`. `{title}`, `{subtitle}`, `{author}`
(every author's name, joined with commas) and `{date}` (as written) take the
document's front matter, and `{meta.KEY}` any other top-level front-matter
key: a string, number or true/false as written, a list of those joined with
commas. A key the document does not set prints nothing, and `writer check`
warns about it (`design-furniture-key`). In Word, consecutive lines are one line
apart, the line height at the slot's size, rather than a paragraph apart;
`space_before` and `space_after` of `Header` and `footer` add space around
the whole block. Unknown braces stay literal. HTML margin
boxes use the slot's styling for all lines; individual line styling remains
available on screen, in fixed HTML furniture, in PDF and in Word. Fixed HTML
furniture (`page.print = "fixed"`) measures its offsets from the inside of
the page margin rather than from the paper's edge, prints the continuation
furniture on page one as well, and shows `{page}` and `{pages}` as `1`. The
built-in page number always prints as in the margin-box mode.

### Image, line and rule table forms

A string image path is shorthand for `{ src = "path" }`. The line table shape
below works in both `lines` and `right_lines`.

| Key | Type / unit | Default and effect |
|---|---|---|
| `page.<slot>.image.src` | File path | Required in an image table |
| `page.<slot>.image.width` | Length | Unset: natural size (the file's resolution, else `image.dpi`), no wider than the text |
| `page.<slot>.image.align` | `left`, `center` or `right` | Slot alignment |
| `page.<slot>.image.gap` | Length | `text.paragraph_spacing`: space between the image and the lines |
| `page.<slot>.lines[].text` | String | Required in a line table |
| `page.<slot>.lines[].weight` | Weight | Slot weight |
| `page.<slot>.lines[].italic` | Boolean | Slot italic |
| `page.<slot>.lines[].size` | Length | Slot size |
| `page.<slot>.lines[].color` | Color | Slot color |
| `page.<slot>.rule.position` | `"above"` or `"below"` | Below a header; above a footer |
| `page.<slot>.rule.color` | Color | `colors.accent` |
| `page.<slot>.rule.width` | Length | 0.5 pt |

### Named paragraph styles

A style name matches a div's `custom-style` first and then its classes, after
ASCII letters are lowercased and every character other than an ASCII letter
or digit is removed. For example,
`Inside Address` matches `:::inside-address`. Names that normalize identically
cannot both be declared. Styles apply to divs, not inline spans.

A div takes one style: the first of its `custom-style` and its classes that
names one. `::: {.center .small}` is centred at the body's size in HTML, the
PDF and Word (LaTeX applies both classes), and `writer check` warns about
such a div (`design-style-multiple`) unless LaTeX is the only output. To
combine two looks, nest one div inside
another: a block inside a styled div takes that div's font, size, color,
weight, italic and alignment where its own style leaves them unset, so a
`center` div around a `small` one centres small text. In Word a block inside
the div inherits only the alignment and the size; the paragraphs of the div
itself take every key.

writer's built-in design declares five such styles for common divs: `center`,
`left` and `right` align the div's text, and `small` and `large` set it at
0.85 and 1.25 times the body text size (9.5 pt and 14 pt in 11 pt text),
whatever surrounds the div: a `small` div inside a `large` one or in a
footnote is 9.5 pt too. A `::: center` or `::: small` div therefore looks the
same in HTML, the PDF and Word, and a layer can restyle them like any other
name. They apply to Markdown divs only: raw HTML with these classes, such as
`<div class="center">` or `<span class="small">`, is plain text, as in the
PDF and Word; write a `::: center` div instead. Code inside an aligned div
stays at the start of its lines.

A name that matches one of writer's built-in Word styles, such as `Title`,
`Heading 1`, `TOC Heading`, `toc 2`, `Caption` or `footer`, restyles that Word
style instead of adding one: the keys you set replace the built-in values and
every other property, such as an outline level or a contents-list indent,
keeps its built-in value. Word applies the result wherever writer uses the
style, so `writer check` does not report such a name as unused. The same holds
for `Header`, the style of the header lines. The PDF and HTML apply the same
names to the elements listed below.

| Element | Style names |
|---|---|
| Headings of a level | `Heading 1` to `Heading 6` |
| Headings left out of the contents list | `Heading 1 Unlisted` to `Heading 6 Unlisted`, laid over `Heading N` |
| The title of the contents list | `TOC Heading`, laid over `Heading 1` |
| Contents entries of a level | `toc 1` to `toc 6` |
| The space around every figure, table and code listing block | `Figure` (`space_before`, `space_after`) |
| Every caption; a code listing's caption | `Caption` |
| Captions of tables and of images (and of a group of sub-figures) | `Table Caption` and `Image Caption`, laid over `Caption` |
| A notebook panel's subcaption, below its image | `Subcaption` |
| Table cells | `Compact` |
| Block quotes; a quote in a quote indents once more | `Block Text` |
| The terms and descriptions of a definition list | `Definition Term`, `Definition` |
| Horizontal rules: a `border` with `side = "top"` is the line | `Horizontal Rule` |
| Divs with the class `center`, `left`, `right`, `small` or `large` | `center`, `left`, `right`, `small`, `large` |
| The lines of the title block | `Title`, `Subtitle`, `Author`, `Date` |
| The abstract and its title | `Abstract`, `Abstract Title` |
| Header and footer lines in the PDF, Word and HTML (font, size, colour and line height) | `Header`, `footer` |
| Code blocks, and a notebook cell's code and text output | `Source Code` |
| Inline code | `Verbatim Char` |
| A notebook cell's `In [n]:` and `Out [n]:` lines | `Cell Prompt` |
| Callouts and their titles | `Callout`, `Callout Title` |
| Display equations | `Equation` (`space_before`, `space_after`) |
| The text of footnotes (its `border`, `fill` and `padding` restyle Word only) | `Footnote Text` |
| Footnote marks in the text and a note's own number | `Footnote Reference` |
| Bibliography entries | `Bibliography` |

Ten of these names belong to writer's own elements and never to a div:
`Source Code`, `Verbatim Char`, `Cell Prompt`, `Equation`, `Callout`,
`Callout Title`, `Footnote Text`, `Footnote Reference`, `Bibliography` and
`Subcaption`. Declare them to restyle code, prompts, callouts, equations,
footnotes, the bibliography and subcaptions everywhere. A div that names one,
by a class or by `custom-style`, such as `::: Equation`, stays a plain div in
every output, and `writer check` warns about it (`design-style-reserved`);
give such a div a name of its own instead. The same goes for a div class
that writer's HTML gives its own markup, such as `equation`, `callout`,
`cell-prompt`, `footnotes` or a `hl-` class: HTML may style such a div as
that markup, where the PDF and Word do not, so `writer check` warns
(`design-class-reserved`). A class that names the div's own built-in style,
such as `::: title` or `::: abstract`, is a style selection and gives no
warning; a style of your own named after such a class is not, and warns.

`space_before` and `space_after` are spaces between line boxes ([body
text](#body-text)), in all three outputs: a heading with `space_before =
"20pt"` has 20 pt between the last line box above it and its own first one.
Where two blocks meet, the larger of the upper block's space after and the
lower block's space before applies, never their sum. A body paragraph counts
with `text.paragraph_spacing` after it and no space before, so a heading with
`space_before = "4pt"` still stands the paragraph spacing below a paragraph.
The first block of the document keeps its `space_before` at the top of the
first page; a block that starts a later page of the PDF or of Word loses it.
writer's built-in design sets both spaces on every heading, title line,
contents entry and the abstract, so a style that sets one of them keeps the
built-in value of the other, the same in all three outputs. Each line of the
title block takes its own style's keys only: `Subtitle`, `Author` and `Date`
do not follow `Title`'s `align` or any other key, in any output. A caption
uses the style's text keys, `align` and `line_height`, and its space towards
the figure's body is the gap between them: `Image Caption`'s `space_before`
below an image, `Table Caption`'s `space_after` above a table, `Caption`'s
`space_after` above a listing's code. `Figure`'s spaces surround the whole
figure, caption included. A table cell takes `space_before` and `space_after`
as padding above and below its text.

A `weight` selects the matching face of the style's family in every output:
`weight = 600` with `Source Sans 3` sets its semibold face in HTML and the PDF,
and in Word too when writer can read the family's font files (the role's
`files`, the `[pdf] font_paths` folders, the fonts writer bundles, or the
installed fonts with `[pdf] system_fonts`). Word then names the face it uses,
such as `Source Sans 3 SemiBold`, so the reader needs that face installed;
emphasis inside the text takes the italic of the same weight. When writer
reads no file of the family, or the family is a variable font (one file for
every weight), Word uses the family with bold from 600 up. A font name that ends in a weight, such as `Source Sans 3 SemiBold`,
also selects that face in both outputs: Word by the name, the PDF as the
family `Source Sans 3` at weight 600.

These names restyle Word only: `Body Text`, `First Paragraph`, `List Item`
and `Captioned Figure`. writer's built-in design declares every name in
the table, so its rules reach every document. In a Typst
template, a rule for one of these elements written before `show:
base.writer-doc.with(..args)` loses to the design's; write it after that
line.

A div is one block in all three outputs: its style's `space_before` and
`space_after` surround the whole div, and the paragraphs inside it keep the
body's paragraph spacing between themselves. Two divs of the same style in a
row are two blocks, with the larger of their two spaces between them. For
lines that belong together without a gap, such as the lines of an address,
use line breaks inside one paragraph. The lines of `Header` and of `footer`
form one block with no space between them. A div styled `Header` or `Footer`
in the body is spaced as body paragraphs in HTML and the PDF, but has no
space between or around its paragraphs in Word. Every other built-in name is
a block per body paragraph, heading or contents entry: `space_after` on
`Body Text` separates body paragraphs in Word.

`keep_together` keeps the whole div on one page, and `keep_with_next` keeps
it on one page and on the same page as the block that follows, in all three
outputs; the built-in headings keep with the next block this way. Without
these keys, code blocks, callouts, list items, notebook cells and tables
break across pages in every output, and so do a table or a code listing with
a caption: a table breaks between rows, which may themselves split, and
repeats its header rows on the next page; a caption above a table or listing
stays with its first part; a callout's title stays with its text, and a
callout split across pages has no padding at the break. Images, figures
other than tables and listings, and display equations never break. A div
kept together that is taller than a page breaks where it stands in the PDF,
while Word and printed HTML first move it to a new page; the three outputs
choose their own line and page breaks in general, so pages can still differ.

| Key | Type / unit | Default and effect |
|---|---|---|
| `styles.<Name>.font` | `body`, `heading`, `mono` or family string | Unset: inherit; an unset role also inherits |
| `styles.<Name>.size` | Length | Unset: inherit |
| `styles.<Name>.line_height` | Positive multiple or Length | Unset: inherit |
| `styles.<Name>.color` | Color | Unset: inherit |
| `styles.<Name>.weight` | Weight | Unset: inherit; Word uses the family's face of that weight when writer can read the family's files, else bold at 600 or above |
| `styles.<Name>.italic` | Boolean | Unset: inherit; false explicitly selects normal |
| `styles.<Name>.align` | `left`, `center`, `right` or `justify` | Unset: inherit |
| `styles.<Name>.space_before` | Length | Unset: none, as a body paragraph |
| `styles.<Name>.space_after` | Length | Unset: `text.paragraph_spacing`, as a body paragraph |
| `styles.<Name>.keep_together` | Boolean | False; true keeps the whole div on one page in every output |
| `styles.<Name>.keep_with_next` | Boolean | False; true keeps the whole div on one page and with the block after it in every output |
| `styles.<Name>.frame` | Frame table | Unset: the div stays in the text flow; Word only, see [frames](#frames-in-word) |
| `styles.<Name>.case` | `upper` or `smallcaps` | Unset: the text as written |
| `styles.<Name>.letter_spacing` | Signed length; em of the style's size | Unset: the font's spacing |
| `styles.<Name>.indent` | Length, or `{ left, right, first_line, hanging }`; em of the style's size | Unset: none; one length indents the paragraphs from both text edges; `first_line` starts each paragraph's first line further in, `hanging` its later lines; a style sets at most one of these two above zero |
| `styles.<Name>.border` | `{ side, width, color, gap }` | Unset: none; `side` is `top`, `bottom`, `left`, `right` or `all` (default), `width` 0.75 pt by default, `color` the text's by default, `gap` the space between border and text; on the left or right the text starts after the indent, the line's width and the gap, in every output (Word holds the gap in whole points, less the 1.4 pt Word adds beside a left or right line) |
| `styles.<Name>.fill` | Color | Unset: none; the background behind the paragraphs |
| `styles.<Name>.padding` | `{ top, right, bottom, left }` lengths | Unset: none; space inside the border and fill |

The title block has keys of its own under `[design.title_block]`, for what no
style reaches: the author's name inside the `Author` line, the affiliation,
email and id lines below it, and the rule that closes the block. Each author
is the name and then, when the front matter gives them, the affiliation, the
email (a link) and the id, such as an ORCID, each on a line of its own;
several authors stand one under another in every output.

| Key | Type / unit | Default and effect |
|---|---|---|
| `title_block.name_weight` | Weight | `bold`: each author's name |
| `title_block.affiliation_size` | Length; em of `text.size` | `0.9em`: the affiliation, email and id lines |
| `title_block.affiliation_color` | Color | `muted`: the affiliation, email and id lines |
| `title_block.rule_width` | Length | `0.75pt`; `"0pt"` draws no rule |
| `title_block.rule_color` | Color | `border` |
| `title_block.rule_gap` | Length | `2em`: between the block's last line and the rule |
| `title_block.space_after` | Length | `2.5em`: between the rule and what follows |

A theme whose cover has its own look, such as a title page, can drop the rule
with `[design.title_block] rule_width = "0pt"`; `rule_gap` and `space_after`
then add up to the space below the block.

A caption's label, such as "Figure 1:", has its weight under
`[design.caption]`; the caption's text takes its style's. An image that sets
neither a width nor a height has its natural size in every output, no wider
than the text: its file's own resolution, else `[design.image] dpi`; an SVG's
size is in CSS pixels, 96 to the inch. An SVG with neither a `viewBox` nor
a fixed `width` and `height` is as large as its drawing, its text set in the
PDF's fonts.

| Key | Type / unit | Default and effect |
|---|---|---|
| `caption.label_weight` | Weight | `bold`: the label and the separator before the caption's text; in Word as for `styles.<Name>.weight` |
| `image.dpi` | Positive number | `96`: pixels per inch of a PNG or JPEG without a resolution of its own, and of GIF and WebP images |

The [customization guide](customization.md#cross-format-design) shows complete
examples, precedence, font handling and the inspection/ejection workflow.

### Frames in Word

`frame` floats a div style's paragraphs in a Word frame. The text beside the
frame wraps around it, as it does around a badge or margin note in a theme's
HTML or PDF layout. HTML and PDF ignore the key; a theme places such a div
with its own CSS or Typst template.

| Key | Type / unit | Default and effect |
|---|---|---|
| `styles.<Name>.frame.width` | Length | Unset: Word fits the frame to its contents |
| `styles.<Name>.frame.align` | `left`, `center` or `right` | `left`: the frame's place between the page margins |
| `styles.<Name>.frame.gap` | Length | Unset: none; space between the frame and the text that wraps around it |
| `styles.<Name>.frame.anchor` | `"div"` or `"title"` | `"div"`: the frame stays where the div is; `"title"`: writer moves the div to just after the title paragraph |
| `styles.<Name>.frame.offset` | Signed length | 0: the frame's top is where the div is in the text, just below the title with `anchor = "title"`; a positive offset moves it down, a negative one up |

```toml
[design.styles.Repository]
size = "8pt"
align = "center"
frame = { width = "16mm", align = "right", gap = "6mm", anchor = "title", offset = "-8mm" }
```

With `anchor = "title"`, each top-level div with this style follows the title
paragraph, ahead of the subtitle, authors and date. A negative `offset` lifts
it beside the title, and the title wraps around it. The offset that lines the
frame up with the title's last line depends on the frame's height, so check
it in Word. Nested divs keep their place, and so does a div in a document
without a title.

Only a div style can have a frame: names writer uses for its own paragraphs,
such as `Title`, `Body Text` or `Header`, cannot. Word frames the div's
paragraphs that take the style, including list items, display math and the
body of a figure that is not an image, table or code listing; such a
figure's caption stays in the text flow. Tables, image figures, headings and
code blocks inside the div keep their own styles and stay in the text flow.
A reference document that defines a style of the same name wins: writer adds
no frame, and the div keeps its place.

## Strictness

`build --strict` escalates specified unsupported-construct and conversion
warnings, plus Typst portability codes. `[typst] strict = true` escalates the
Typst codes, rather than every backend warning. Other warnings keep their
normal severity. `check --deny-warnings` changes check's exit status when
warnings remain; it does not relabel those findings as errors.

The [CLI reference](cli.md) lists available overrides. The
[configuration contract](../spec/config.md) gives the exact schema and
escalation code sets.
