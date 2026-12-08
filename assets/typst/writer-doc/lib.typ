#import "callout.typ": callout, writer-term
#import "cells.typ": code-cell, include-notebook
#import "design.typ": *
#import "numbering.typ": writer-numbering, bibliography-term

#let language(tag) = {
    let parts = tag.replace("_", "-").split("-")
    if (
        parts.len() == 0
        or not parts.first().contains(regex("^[A-Za-z]{2,3}$"))
    ) {
        return (lang: "en", region: none)
    }
    let region = none
    let offset = if (
        parts.len() > 1 and parts.at(1).contains(regex("^[A-Za-z]{4}$"))
    ) { 2 } else { 1 }
    if (
        parts.len() > offset
        and parts.at(offset).contains(regex("^[A-Za-z]{2}$"))
    ) {
        region = upper(parts.at(offset))
    }
    (lang: lower(parts.first()), region: region)
}

#let from-config(value, config, key, fallback) = {
    if value == auto { config.at(key, default: fallback) } else { value }
}

#let document-date(date) = {
    if "writer-version" in sys.inputs { return auto }
    if type(date) == datetime { return date }
    if (
        type(date) == str
        and date.contains(regex("^[0-9]{4}-[0-9]{2}-[0-9]{2}$"))
    ) {
        return datetime(
            year: int(date.slice(0, 4)), month: int(date.slice(5, 7)),
            day: int(date.slice(8, 10))
        )
    }
    auto
}

// The authors as a list of dictionaries. `none` and `auto` give none, as
// in HTML, and leave `author` to stand alone.
#let author-list(author, authors) = {
    let values = if type(authors) == str { (authors,) }
        else if authors in (none, auto) { () }
        else { authors }
    if values.len() == 0 and author != none { values = (author,) }
    values.map(value => if type(value) == str { (name: value,) } else { value })
}

// The title block (design.md §8.7): `Title`, `Subtitle`, one `Author`
// paragraph per author and `Date`, each in its own style, and the rule that
// closes the block (`[design.title_block]`), `rule_gap` under the last
// part's last line with `space_after` below it, as Word draws a paragraph's
// bottom border. An author's name has the block's `name_weight`; the
// affiliation, email and id lines, each on its own line in that order, its
// affiliation size and colour (D57). A key without text (`none`, `auto`)
// draws no line (C89). Needs context.
#let title-block(meta, design, pitch) = {
    let spec = design-get(design, "title_block", (:))
    let key(name) = spec.at(name, default: none)
    let parts = ()
    if meta.title != none { parts.push(("Title", meta.title)) }
    if meta.subtitle != none { parts.push(("Subtitle", meta.subtitle)) }
    let name-face = if key("name_weight") == none { (:) }
        else { (weight: key("name_weight")) }
    let contact = (:)
    if key("affiliation_size") != none {
        contact.insert("size", key("affiliation_size") * 1pt)
    }
    if key("affiliation_color") != none {
        contact.insert("fill", rgb(key("affiliation_color")))
    }
    for author in meta.authors {
        let lines = (text(..name-face, author.at("name", default: "")),)
        let affiliation = author.at("affiliation", default: none)
        if type(affiliation) in (str, content) {
            lines.push(text(..contact, affiliation))
        }
        let email = author.at("email", default: none)
        if type(email) == str {
            // The email keeps the contact line's look (R13 D20).
            lines.push(text(
                ..contact, [#link("mailto:" + email, email)<writer-plain>]
            ))
        }
        // The id as written, plain text as in HTML and Word (D57).
        let id = author.at("id", default: none)
        if type(id) in (str, content) { lines.push(text(..contact, id)) }
        parts.push(("Author", lines.join(linebreak())))
    }
    if meta.date != none {
        parts.push(("Date", if type(meta.date) == datetime {
            meta.date.display("[year]-[month]-[day]")
        } else { meta.date }))
    }
    if parts.len() == 0 { return }
    let width = key("rule_width")
    let ruled = width != none and width > 0
    let gap = if key("rule_gap") == none { 0pt } else { key("rule_gap") * 1pt }
    let after = if key("space_after") == none { 0pt }
        else { key("space_after") * 1pt }
    let closed = ruled or key("rule_gap") != none or key("space_after") != none
    for (index, (name, body)) in parts.enumerate() {
        let part = style-rules(design, design-style(design, name), pitch)
        let spacing = part.block
        if index == 0 and "above" in spacing {
            // Typst drops a block's space above at the top of a page, where
            // Word keeps the first paragraph's.
            v(spacing.remove("above"), weak: false)
        }
        // The last part's space below is the gap above the rule.
        if index == parts.len() - 1 and closed { spacing.insert("below", gap) }
        // An unset space is the document's: none above, the paragraph
        // spacing below.
        {
            set text(..part.text)
            block(width: 100%, ..spacing, {
                set par(..part.par)
                set align(part.align.at(0, default: start))
                letter-case(part.case, body)
            })
        }
    }
    if ruled {
        let colour = key("rule_color")
        block(
            above: gap, below: after, width: 100%, height: width * 1pt,
            fill: if colour == none { text.fill } else { rgb(colour) },
        )
    } else if closed { flow-mark(after) }
}

// The abstract (design.md §8.7): its title in `Abstract Title` and its text
// in `Abstract`, the title inside the text's indent, as Word bases the
// first style on the second. Needs context.
#let abstract-block(body, design, pitch, title: auto) = {
    if body == none { return }
    let outer = style-rules(design, design-style(design, "Abstract"), pitch)
    let head = style-rules(
        design, design-style(design, "Abstract Title"), pitch
    )
    let name = if title == auto { writer-term("abstract") } else { title }
    set heading(numbering: none, outlined: false)
    block(width: 100%, ..outer.block, {
        set text(..outer.text)
        set par(..outer.par)
        set align(..outer.align)
        {
            set text(..head.text)
            block(width: 100%, sticky: true, ..head.block, {
                set par(..head.par)
                set align(..head.align)
                letter-case(head.case, name)
            })
        }
        body
    })
}

#let numbered-layout(meta, settings, body) = {
    show: writer-numbering.with(..settings.numbering)
    let custom = type(settings.title-block) == function
    let front = {
        if custom {
            // The typed tokens are built here, for the function that asked
            // for them: a document without one never converts its design.
            (settings.title-block)(meta, design-tokens(design: settings.design))
        } else if settings.title-block == auto {
            title-block(meta, settings.design, settings.pitch)
        }
        abstract-block(
            meta.abstract, settings.design, settings.pitch,
            title: settings.abstract-title
        )
        if settings.toc != false and settings.toc != 0 {
            outline(depth: if settings.toc == true { 3 } else { settings.toc })
        }
    }
    // The line-box model opens the document with a mark (design.md §6.2):
    // before what the package draws first, else inside the body. A
    // `title-block` function lays its own page out and gets none.
    let mark = settings.at("opening", default: none)
    if mark == none or custom {
        front
        body
    } else if front == none { open-flow(mark, body) } else {
        mark
        front
        body
    }
    if settings.bibliography != none {
        std.bibliography(settings.bibliography, style: settings.style)
    }
}

#let reference-layout(meta, settings, body) = {
    set outline(title: settings.toc-title)
    // Citation entries may use another locale, but their heading stays here.
    let bib-title = settings.reference-title
    if settings.cite-locale != none and bib-title == auto {
        bib-title = bibliography-term(
            settings.lang.lang, region: settings.lang.region
        )
    }
    set std.bibliography(title: bib-title)
    if settings.cite-locale != none {
        show cite: set text(..settings.cite-locale)
        show std.bibliography: set text(..settings.cite-locale)
        numbered-layout(meta, settings, body)
    } else { numbered-layout(meta, settings, body) }
}

// Furniture lines are plain text. Only page placeholders expand, in context.
#let furniture-text(value) = context {
    let start = 0
    for item in value.matches(regex("\\{pages?\\}")) {
        value.slice(start, item.start)
        if item.text == "{page}" { counter(page).display() }
        else { str(counter(page).final().first()) }
        start = item.end
    }
    value.slice(start)
}

#let furniture-align(value) = {
    if value == "center" { center }
    else if value == "right" { right } else { left }
}

#let furniture-line(item, spec) = {
    let inherited(key, fallback) = {
        let value = item.at(key, default: none)
        if value == none { spec.at(key, default: fallback) } else { value }
    }
    let size = inherited("size", none)
    let fill = inherited("color", none)
    text(
        size: if size == none { 1em } else { size * 1pt },
        fill: if fill == none { text.fill } else { rgb(fill) },
        weight: inherited("weight", 400),
        style: if inherited("italic", false) { "italic" } else { "normal" },
        furniture-text(item.text),
    )
}

#let furniture-rule(spec) = {
    if spec != none {
        // Keep the rule clear of text even when its last baseline is the
        // paragraph's bottom edge.
        let gap = writer-constants.furniture_rule_gap * 1em
        block(
            width: 100%,
            above: if spec.position == "below" { gap } else { 0pt },
            below: if spec.position == "above" { gap } else { 0pt },
            line(length: 100%, stroke: spec.width * 1pt + rgb(spec.color)),
        )
    }
}

// `spacing` is the document's paragraph spacing: the default gap between an
// image and the lines below it (design.md §9.1); `line-height` is the pitch
// of the lines, which take the line box of their own font and size (§6.2),
// `design` the design whose `lines` table holds that font's metrics.
#let writer-furniture(
            spec, text-width, spacing: 1.2em, line-height: none, font: none,
            design: (:)
        ) = context {
    if spec == none { return none }
    let size = if spec.size == none { text.size } else { spec.size * 1pt }
    let fill = if spec.color == none { text.fill } else { rgb(spec.color) }
    let face = (size: size, ..if font == none { (:) } else { (font: font) })
    set text(..face, ..line-edges(design, line-height, face))
    set text(fill: fill, weight: spec.weight,
        style: if spec.italic { "italic" } else { "normal" })
    set par(
        first-line-indent: 0pt, spacing: 0pt, justify: false, leading: 0pt,
    )
    // The parts below set their own spacing; nothing inherits the body's.
    set block(above: 0pt, below: 0pt)
    block(width: text-width, above: 0pt, below: 0pt)[
        #if spec.rule != none and spec.rule.position == "above" {
            furniture-rule(spec.rule)
        }
        #if spec.image != none {
            let img = spec.image
            let alignment = if img.align == none { spec.align }
                else { img.align }
            // The lines are a paragraph of their own below the image: its
            // `gap` (the paragraph spacing unless set) separates the image's
            // bottom edge from the first line's box. The block spans the
            // text width so that `align` can place the image. Without a
            // width the image has its natural one (design.md §4.5), no
            // wider than the text.
            let gap = img.at("gap", default: none)
            let natural = img.at("natural_width", default: none)
            let width = if img.width != none { img.width * 1pt }
                else if natural != none { calc.min(natural * 1pt, text-width) }
                else { auto }
            block(width: 100%,
                below: if gap == none { spacing } else { gap * 1pt },
                align(furniture-align(alignment),
                    image(img.path, width: width)))
        }
        #if spec.right_lines.len() > 0 {
            // `lines` at the left and `right_lines` at the right in either
            // direction (D38, D62): the grid's columns run left to right,
            // and each column's lines keep the document's direction.
            let outer = text.dir
            let column(items) = {
                set text(dir: outer)
                items.map(item => furniture-line(item, spec)).join(linebreak())
            }
            set text(dir: ltr)
            grid(
                columns: (1fr, auto),
                column-gutter: writer-constants.furniture_gutter * 1em,
                align: (left + top, right + top),
                column(spec.lines), column(spec.right_lines),
            )
        } else if spec.lines.len() > 0 {
            align(furniture-align(spec.align),
                spec.lines.map(item => furniture-line(item, spec))
                    .join(linebreak()))
        }
        #if spec.rule != none and spec.rule.position == "below" {
            furniture-rule(spec.rule)
        }
    ]
}

// The page background image at full page size. Typst centres a fitted image;
// an off-centre alignment scales the measured image to cover or fit the page
// and places it at the aligned offset inside a clipping box.
#let background-image(spec) = {
    let centred = (
        spec.align.horizontal == "center" and spec.align.vertical == "center"
    )
    if spec.fit == "stretch" or centred {
        image(spec.path, width: 100%, height: 100%, fit: spec.fit)
    } else {
        let factor = (left: 0, top: 0, center: 0.5, right: 1, bottom: 1)
        let natural = measure(image(spec.path))
        let ratios = (page.width / natural.width, page.height / natural.height)
        let scale = if spec.fit == "cover" { calc.max(..ratios) }
            else { calc.min(..ratios) }
        let width = natural.width * scale
        let height = natural.height * scale
        box(width: 100%, height: 100%, clip: true, place(top + left,
            dx: (page.width - width) * factor.at(spec.align.horizontal),
            dy: (page.height - height) * factor.at(spec.align.vertical),
            image(spec.path, width: width, height: height)))
    }
}

// The gap between a furniture image and its lines when the image sets none
// (design.md §9.1): the design's paragraph spacing, else an explicit
// `spacing` argument, else Typst's `1.2em` of the furniture text.
#let furniture-gap(settings) = {
    if settings.paragraph-spacing != none { settings.paragraph-spacing * 1pt }
    else if settings.spacing != auto { settings.spacing } else { 1.2em }
}

// The page margins `writer-doc` set, side by side.
#let furniture-margin(settings) = {
    let side(key, axis) = {
        let value = settings.margin
        if type(value) == dictionary {
            value.at(key, default: value.at(axis, default: 2.5cm))
        } else { value }
    }
    (top: side("top", "y"), right: side("right", "x"),
        bottom: side("bottom", "y"), left: side("left", "x"))
}

// The page background image (design.md §9.6) on page 1 or on every page.
// The page's fill, `colors.background`, lies under it (`layout`).
#let furniture-background(settings) = context {
    let first = counter(page).get().first() == 1
    let background = design-get(settings.design, "page.background", none)
    if background != none and (background.pages == "all" or first) {
        place(top + left, box(width: page.width, height: page.height,
            background-image(background.image)))
    }
}

// One slot's furniture on this page (design.md §9.1, §9.4), as the page's
// `header` or `footer`: a box that fills Typst's marginal area, the margin
// less `header-ascent` (or `footer-descent`) from the page edge, with the
// furniture's outer line box at the slot's offset from the edge. Typst's
// ascent and descent stay as they are, so a template's own header or footer
// keeps its place. An unset offset is half that side's margin (R13 D37), as
// in HTML and Word. Typst tags it as a header or footer artifact.
#let furniture-slot(settings, name) = context {
    let design = settings.design
    let slot = design-get(design, "page." + name, none)
    if slot == none { return none }
    let first = counter(page).get().first() == 1
    let chosen = if first { slot.first } else { slot.rest }
    if chosen == none { return none }
    let margin = furniture-margin(settings)
    let text-width = page.width - margin.left - margin.right
    let header = name == "header"
    let edge = if header { margin.top } else { margin.bottom }
    let offset = design-get(design, "page." + name + "_offset", none)
    let offset = if offset == none { edge / 2 } else { offset * 1pt }
    // The lines take the font and pitch of the `Header` and `Footer` styles
    // (design.md §8.7), as Word's do, and their size and colour, which
    // writer resolves into the slot (D70); else the document's.
    let style = design-style(design, if header { "Header" } else { "Footer" })
    let pitch = style-value(style, "line_height")
    let content = writer-furniture(
        chosen, text-width, spacing: furniture-gap(settings),
        line-height: if pitch == none { settings.line-height } else { pitch },
        font: style-face(design, style).font, design: design,
    )
    // Typst's marginal area: the margin less `header-ascent` (or
    // `footer-descent`), counted from the page edge. The box fills it, so
    // the offset still counts from the edge.
    let gap = if header { page.header-ascent } else { page.footer-descent }
    let gap = gap.ratio * edge + gap.length
    // The inner box is as high as the page, so that the margin's height
    // does not cap an image's (Typst fits an image into its region), and
    // furniture taller than the margin reaches over the body (design.md
    // §0.4, exception 37).
    box(width: text-width, height: edge - gap, place(
        if header { top + left } else { bottom + left },
        dy: if header { offset } else { -offset },
        box(height: page.height,
            align(if header { top } else { bottom }, content)),
    ))
}

// The marks before and after a block in the named style `style`
// (`writer-div`, `writer-rule`), or with the space a design key gives
// (`(key: "table.space_before")`, `writer-table`): a list item that the
// block starts or ends carries the space above or below out of the item
// (`block-layout`), which the block's own context hides from a show rule.
// They lay out as nothing.
#let above-mark(style) = metadata((writer-above: style))
#let below-mark(style) = metadata((writer-below: style))

// Whether `body` ends with a heading that keeps with the next block: one
// whose style does not turn `keep_with_next` off. A block kept together
// passes it on, so that the heading stays with what follows the block, as
// in Word and printed HTML (C91). Needs context.
#let last-heading-sticks(design, body) = {
    let skipped = (parbreak, linebreak, metadata, [ ].func())
    let last = body
    while true {
        if last.func() == [].func() {
            let children = last.children.filter(
                child => child.func() not in skipped
            )
            if children.len() == 0 { return false }
            last = children.last()
        } else if last.has("child") { last = last.child }
        else { break }
    }
    if last.func() != heading { return false }
    let level = last.at("level", default: auto)
    if level == auto {
        let offset = last.at("offset", default: heading.offset)
        level = last.at("depth", default: 1) + offset
    }
    let spec = design-style(design, "Heading " + str(level))
    style-value(spec, "keep_with_next") != false
}

// A body block in one of `design`'s named styles (design.md §8), or `body`
// itself when the style is unknown. A style without a space, box or keep
// key (`rules.block` empty: `center`, `small`, ...) is no block of its own:
// its text keys and alignment reach what it holds, and the blocks at its
// edges keep their own spaces, as in HTML, whose margins collapse through
// the div, and in Word, which has no container (T117, C68).
#let writer-styled(design, style, body) = {
    let spec = design-get(design, "styles", (:)).at(style, default: none)
    if spec == none { return body }
    context {
        let rules = style-rules(design, spec, inherited-pitch())
        let inner = {
            set text(..rules.text)
            // A line box of its own has no leading between its lines.
            set par(..rules.par, ..if "top-edge" in rules.text {
                (leading: 0pt)
            })
            let body = letter-case(rules.case, body)
            if rules.align.len() == 0 { body }
            else { align(rules.align.first(), body) }
        }
        // Still a div: its paragraphs are not the text's around it.
        if rules.block.len() == 0 { return parbreak() + inner + parbreak() }
        // Inside `writer-doc`'s line-box model an unset space is the body
        // paragraph's, as in Word, whose custom styles are based on the
        // body's: the paragraph spacing below, and above the block space in
        // effect: none, under which the paragraph before keeps its spacing
        // (S under an item's text in a tight list, R13 §3.4 M4).
        let modelled = type(text.top-edge) == length
        let args = (
            ..if spec.space_before != none {
                (above: spec.space_before * 1pt)
            },
            below: if spec.space_after != none { spec.space_after * 1pt }
                else if modelled { par.spacing } else { auto },
            sticky: spec.keep_with_next or (
                spec.keep_together and last-heading-sticks(design, body)
            ),
            width: 100%,
            ..style-box(spec),
        )
        // C71: a block kept together that is taller than a page breaks.
        if spec.keep_together { kept-block(args, inner) }
        else { block(..args, inner) }
    }
}

// Preserve div semantics for templates; named design styles are applied in T85.
// The applied design comes from `writer-doc` through `design-state`; a body
// shown without `writer-doc` reads the `writer-design` input directly.
#let writer-div(style: none, classes: (), body) = {
    if style == none { return body }
    let styled = context {
        let design = design-state.get()
        if design == none { design = writer-design }
        writer-styled(design, style, body)
    }
    [#above-mark(style)#styled#below-mark(style)]
}

// A thematic break (design.md §8.7): an empty block in `Horizontal Rule`'s
// style, whose border is the line and counts in the flow between the
// style's spaces, as Word's empty bordered paragraph and HTML's `hr` do.
// The design is `writer-doc`'s, as for `writer-div`.
#let writer-rule() = {
    let rule = context {
        let design = design-state.get()
        if design == none { design = writer-design }
        writer-styled(design, "Horizontal Rule", [])
    }
    [#above-mark("Horizontal Rule")#rule#below-mark("Horizontal Rule")]
}

// A table in the design's look (`table-look`; R13 §3.4 M10, T114), the call
// writer writes for every table: `table`'s arguments, and the number of
// head, body and foot rows (counted from the cells' spans when not given).
// The spaces around it are `[design.table]`'s (`block-layout`), and its
// marks carry them out of a list item. The design is `writer-doc`'s, as for
// `writer-div`.
#let writer-table(head: auto, body: auto, foot: auto, ..args) = {
    let shown = context {
        let design = design-state.get()
        if design == none { design = writer-design }
        table-look(
            design, inherited-pitch(), (head, body, foot), args.named(),
            args.pos()
        )
    }
    [#above-mark((key: "table.space_before"))#shown#below-mark((
        key: "table.space_after"
    ))]
}

// A header cell outside the head rows (D31): a DataFrame's index, a row's
// header in a Typst source. It takes the head rows' `header_weight`.
// `cell` is a cell's content or a `table.cell`.
#let writer-th(cell) = {
    let bold(body) = if body == [] { body } else {
        context {
            let weight = applied-design("table.header_weight")
            if weight == none { body } else { text(weight: weight, body) }
        }
    }
    if type(cell) == content and cell.func() == table.cell {
        let fields = cell.fields()
        let body = fields.remove("body")
        table.cell(..fields, bold(body))
    } else { table.cell(bold(cell)) }
}

// The task box a task item's text starts with, "☐" or "☒" (writer writes
// either and a space before the item's text), or `none`.
#let task-box(body) = {
    let first = if body.func() == [].func() {
        body.children.at(0, default: none)
    } else { body }
    if first == none or first.func() != text { return none }
    for glyph in ("☐", "☒") {
        if first.text == glyph or first.text.starts-with(glyph + " ") {
            return glyph
        }
    }
    none
}

// A task item's text without its box and the space after it: nothing for
// an item with nothing after its box.
#let task-text(body) = {
    let children = if body.func() == [].func() { body.children }
        else { (body,) }
    let first = children.first()
    let rest = first.text.slice(task-box(body).len())
    let kept = if rest == "" { children.slice(calc.min(2, children.len())) }
        else { (text(rest.trim(" ", at: start)),) + children.slice(1) }
    kept.join(default: [])
}

// Lists, definition lists and block quotes (design.md §8.7; R13 §3.3,
// §3.4 M4 and M11). `gap` is the paragraph spacing P, `pitch` the
// document's.
//
// M4: a tight list's items are `lists.tight_spacing` (S) apart, and a
// block inside an item, a nested list's included, sits S under the item's
// text, which keeps S as its paragraph spacing; a list keeps the block
// spaces of a paragraph, none above and P below; a loose list's items are P
// apart. Typst lays out each item's body as a flow of its own and drops the
// space below its last block and above its first, so a block that keeps
// more than the space between the items (a figure, a rule, a design div, a
// quote; a heading too above) carries it out of its item: a strong space at
// the end of the item before makes up the difference to the larger of the
// two, and the list keeps the larger space below and its first item's
// block's space above.
//
// M11: an item's text starts `lists.indent` (I) from its parent's text, and
// its marker ends `lists.marker_gap` (G) before it, aligned to the end of a
// box I - G wide. Every level counts, bulleted or numbered, and the bullets
// cycle by level (C1): each list and enum hands the next bullet to the lists
// inside it, so a list keeps a marker it did not get from the design, as a
// template sets one. A task list's items take their box as the marker
// (D25): the list or enum becomes an enum whose numbers are the boxes, the
// bullet or the item's own number for an item without one, so the box keeps
// the label's tag in the PDF.
#let block-layout(design, gap, pitch, body) = {
    let points(key) = {
        let number = design-get(design, "lists." + key, none)
        if number == none { none } else { number * 1pt }
    }
    let spacing = points("tight_spacing")
    let indent = points("indent")
    let marker-gap = points("marker_gap")
    let bullets = design-get(design, "lists.bullets", ())
    let geometry = indent != none and marker-gap != none
    // The marker ends at the box's end, next to the text, in either
    // direction (D62).
    let marker-box(marker) = if geometry {
        box(width: calc.max(0pt, indent - marker-gap), align(end, marker))
    } else { marker }
    // Each level's marker carries its level: content equality compares the
    // metadata, so `next` finds the level below by depth, as Word's levels
    // and HTML's selectors do, even where the design repeats a glyph.
    let boxes = bullets.enumerate().map(((level, bullet)) => {
        [#metadata((writer-bullet: level))#marker-box(bullet)]
    })
    // The bullet after `marker`, the marker itself when the design did not
    // give it.
    let next(marker) = {
        let level = boxes.position(bullet => bullet == marker)
        if level == none { marker }
        else { boxes.at(calc.rem(level + 1, boxes.len())) }
    }
    set list(..if boxes.len() > 0 { (marker: boxes.first()) })
    set list(..if geometry { (indent: 0pt, body-indent: marker-gap) })
    set enum(..if geometry {
        (
            indent: 0pt, body-indent: marker-gap,
            numbering: (..numbers) => marker-box(
                std.numbering("1.", ..numbers)
            ),
        )
    })

    // The space below the block an item's body or a description ends with,
    // where it is more than the flow's own: a figure's (`Figure`'s space
    // after), a rule's, a design div's or a callout's (its style's, after
    // its `below-mark`), a quote's (`Block Text`'s, P when unset), a
    // table's (`[design.table] space_after`, after its mark), a code
    // block's or a notebook cell's (P, C22: a cell's mark is `auto`), a
    // display equation's (`Equation`'s), that of the block a nested list's
    // last item ends with, at least P when that list is loose (a list keeps
    // its paragraphs' space below, M4), and that of the block a definition
    // list's last description ends with, at least P (C148); otherwise none.
    let style-space(spec, key) = {
        let value = style-value(spec, key)
        if value == none { none } else { value * 1pt }
    }
    let style-below(name) = style-space(
        design-get(design, "styles", (:)).at(name, default: none),
        "space_after"
    )
    let style-above(name) = style-space(
        design-get(design, "styles", (:)).at(name, default: none),
        "space_before"
    )
    // The space a mark gives: its style's (`writer-div`, `writer-rule`, a
    // callout), a design key's (`(key: ..)`, `writer-table`), P for `auto`
    // and none for `none` (`code-cell`'s around a table output).
    let mark-space(mark, style-space) = {
        if mark == none { none }
        else if mark == auto { gap }
        else if type(mark) == dictionary {
            let value = design-get(design, mark.key, none)
            if value == none { none } else { value * 1pt }
        } else { style-space(mark) }
    }
    // Whether the bare items `children` ends with are parted by a paragraph
    // break, which makes the list realization groups them into loose.
    let parted(children) = {
        let kind = none
        let items = 0
        let broken = false
        for child in children.rev() {
            let func = child.func()
            if func == parbreak { broken = true }
            else if func in blank-content { continue }
            else if (
                func in (list.item, enum.item) and kind in (none, func)
            ) {
                if items > 0 and broken { return true }
                kind = func
                items += 1
                broken = false
            } else { break }
        }
        false
    }
    let loose-below(space) = if space == none { gap }
        else { calc.max(gap, space) }
    let below(body) = {
        let last = body
        let loose = false
        while last.func() in (content-sequence, styled-content) {
            if last.func() == styled-content { last = last.child } else {
                let blocks = last.children.filter(
                    child => child.func() not in blank-content
                )
                if blocks.len() == 0 { return none }
                loose = parted(last.children)
                last = blocks.last()
            }
        }
        let func = last.func()
        if func == metadata {
            let value = last.value
            if type(value) == dictionary and "writer-below" in value {
                mark-space(value.writer-below, style-below)
            }
        } else if func == figure {
            // An image's caption below the body brings its space (C105);
            // writer gives a table and a listing their kind, an image none.
            let image = last.at("kind", default: auto) in (auto, std.image)
            let captioned = last.at("caption", default: none) != none
            let space = if image and captioned {
                caption-bottom-space(design)
            }
            if space != none { space } else { style-below("Figure") }
        } else if func == raw and last.block { gap }
        else if func == math.equation and last.block {
            style-below("Equation")
        } else if func == quote and last.block {
            let value = style-below("Block Text")
            if value == none { gap } else { value }
        } else if func in (list, enum) and last.children.len() > 0 {
            // A list written in code may leave `tight` unset (true).
            let space = below(last.children.last().body)
            if last.at("tight", default: true) { space }
            else { loose-below(space) }
        } else if func in (list.item, enum.item) {
            // A nested list inside an item's body is still its bare items:
            // realization groups them into a list later.
            let space = below(last.body)
            if loose { loose-below(space) } else { space }
        } else if func == terms and last.children.len() > 0 {
            loose-below(below(last.children.last().description))
        } else if func == terms.item {
            // writer's markup gives bare items here too.
            loose-below(below(last.description))
        }
    }
    // The space above the block an item's body starts with, where the
    // flow's own may be less: a heading's (its style's, `Heading N
    // Unlisted`'s over `Heading N` when it is not outlined), a figure's
    // (with its caption's above the body, C97), a definition list's
    // (`Definition Term`'s), a rule's, a design div's, a callout's or a
    // notebook cell's prompt (its style's, after its `above-mark`), a
    // table's (`[design.table] space_before`), a quote's (`Block Text`'s), a
    // display equation's (`Equation`'s), and that of the block a nested
    // list's first item starts with; otherwise none. A code block has none,
    // and so has a notebook cell's table output.
    let heading-above(it) = {
        let level = it.at("level", default: auto)
        if level == auto {
            level = it.at("depth", default: 1) + it.at("offset", default: 0)
        }
        let name = "Heading " + str(level)
        let spec = design-style(design, name)
        if it.at("outlined", default: true) == false {
            spec = style-over(spec, design-style(design, name + " Unlisted"))
        }
        style-space(spec, "space_before")
    }
    let above(body) = {
        let first = body
        while first.func() in (content-sequence, styled-content) {
            if first.func() == styled-content { first = first.child } else {
                let blocks = first.children.filter(
                    child => child.func() not in blank-content
                )
                if blocks.len() == 0 { return none }
                first = blocks.first()
            }
        }
        let func = first.func()
        if func == metadata {
            let value = first.value
            if type(value) == dictionary and "writer-above" in value {
                mark-space(value.writer-above, style-above)
            }
        } else if func == heading { heading-above(first) }
        else if func == figure {
            // A caption above the body brings its space (C97).
            let top = if first.at("caption", default: none) != none {
                caption-top-space(design, first.at("kind", default: auto))
            }
            if top != none { top } else { style-above("Figure") }
        } else if func in (terms, terms.item) {
            style-above("Definition Term")
        } else if func == math.equation and first.block {
            style-above("Equation")
        } else if func == quote and first.block { style-above("Block Text") }
        else if func in (list, enum) and first.children.len() > 0 {
            above(first.children.first().body)
        } else if func in (list.item, enum.item) { above(first.body) }
    }
    // `it` with the space below each item's last block and above each
    // item's first block carried out of the item (M4), or `none` when no
    // item needs it. Between two items the larger of the two holds, as in
    // Word and CSS. `kind` is `list` or `enum`; the rebuilt one is
    // labelled, so that its own show rule takes it as it is and hands the
    // next bullet to the lists inside it.
    let carried(it, kind) = {
        let spaces = it.children.map(item => below(item.body))
        let tops = it.children.map(item => above(item.body))
        if spaces.all(space => space == none) and tops.all(top => top == none) {
            return none
        }
        let between = if not it.tight { gap }
            else if spacing != none { spacing } else { par.leading }
        let joins = range(spaces.len() - 1).map(index => {
            let pair = (spaces.at(index), tops.at(index + 1))
            let pair = pair.filter(space => space != none)
            if pair.len() == 0 { none } else { calc.max(..pair) }
        })
        let shown = if joins.all(join => join == none) {
            // `it` as it is, which no show rule takes again: the lists in
            // it take the next bullet here (C1).
            set list(marker: next(list.marker))
            it
        } else {
            let fields = it.fields()
            let _ = fields.remove("children")
            let items = it.children.zip(joins + (none,)).map(
                ((item, join)) => {
                    if join == none { return item }
                    let body = [#item.body#v(calc.max(0pt, join - between))]
                    // An item written in code may have no number field.
                    let number = item.at("number", default: none)
                    if kind == enum and type(number) == int {
                        enum.item(number, body)
                    } else { kind.item(body) }
                }
            )
            [#kind(..fields, ..items)<writer-carried>]
        }
        let first = tops.first()
        let last = spaces.last()
        if first == none and last == none { return shown }
        block(
            ..if first != none { (above: first) },
            ..if last != none { (below: calc.max(gap, last)) },
            shown
        )
    }
    // A task item's box as its marker (D25): `label(index)` is the marker of
    // an item without a box. The body fonts have neither box, so both come
    // from one font: the design's mono font, else the bundled DejaVu Sans
    // Mono, which has ☐, ☑ and ☒ (design.md §0.4, exception 19).
    let mono = design-get(design, "fonts.mono.family", none)
    let box-font = (..if mono != none { (mono,) }, "DejaVu Sans Mono")
    let task-enum(it, boxed, label) = enum(
        tight: it.tight,
        numbering: (..numbers) => {
            let index = numbers.pos().last() - 1
            let glyph = boxed.at(index)
            if glyph == none { label(index) }
            else { marker-box(text(font: box-font, glyph)) }
        },
        ..it.children.zip(boxed).map(((item, glyph)) => enum.item(
            if glyph == none { item.body } else { task-text(item.body) }
        ))
    )
    let boxed(it) = it.children.map(item => task-box(item.body))
    let rebuilt(it) = it.at("label", default: none) == <writer-carried>
    show list: it => context {
        let marker = list.marker
        let boxes = boxed(it)
        if boxes.any(glyph => glyph != none) {
            return task-enum(it, boxes, _ => marker)
        }
        let shown = if rebuilt(it) { none } else { carried(it, list) }
        if shown != none { return shown }
        set list(marker: next(marker))
        it
    }
    show enum: it => context {
        let boxes = boxed(it)
        if boxes.any(glyph => glyph != none) {
            // An item without a box keeps the number Typst gives it.
            let numbers = ()
            let number = if type(it.start) == int { it.start - 1 } else { 0 }
            for item in it.children {
                number = if type(item.number) == int { item.number }
                    else { number + 1 }
                numbers.push(number)
            }
            let numbering = enum.numbering
            return task-enum(it, boxes, index => {
                std.numbering(numbering, numbers.at(index))
            })
        }
        let shown = if rebuilt(it) { none } else { carried(it, enum) }
        if shown != none { return shown }
        set list(marker: next(list.marker))
        it
    }
    // A table (`writer-table`) has `[design.table]`'s spaces around it, the
    // larger of which and a neighbour's holds (C31). A quote, a div, a
    // callout or a notebook cell keeps its own at its edges (C39): a flow
    // drops its first block's space above and its last's below, and
    // `code-cell` gives a table output a code block's.
    let table-space(key) = {
        let value = design-get(design, "table." + key, none)
        if value == none { none } else { value * 1pt }
    }
    let before = table-space("space_before")
    let after = table-space("space_after")
    show <writer-table>: set block(
        ..if before != none { (above: before) },
        ..if after != none { (below: after) },
    )

    // A tight list's item text keeps S as its paragraph spacing, which a
    // block under it meets (C4); a quote and a table set their own space
    // above, S in a tight list too. The list's own block keeps the body's
    // spaces.
    let tight = if spacing != none { (spacing: spacing) }
    let tight-blocks(it) = {
        show quote.where(block: true): set block(
            ..if spacing != none { (above: spacing) }
        )
        show <writer-table>: set block(
            ..if spacing != none { (above: spacing) }
        )
        it
    }
    show list.where(tight: true): set list(..tight)
    show enum.where(tight: true): set enum(..tight)
    show list.where(tight: true): set par(..tight)
    show enum.where(tight: true): set par(..tight)
    show list.where(tight: true): tight-blocks
    show enum.where(tight: true): tight-blocks
    show list.where(tight: false): set list(spacing: gap)
    show enum.where(tight: false): set enum(spacing: gap)

    // Definitions: the term in `Definition Term`'s keys on a line of its
    // own, its description `Definition`'s indent from the term and the larger
    // of the two styles' spaces under it, the next term the larger of
    // `Definition`'s space after (P when unset), the term's before and the
    // space below the description's last block (C148). Typst's
    // own terms keep their tags in the PDF. The term is a sticky block that
    // stays with its description (C72): the item is indented by the
    // description's indent and the term's block moved back by it, as an
    // unindent before a block would start a line of its own. It stays only
    // while the style keeps it with the next (D44), as in HTML and Word.
    let term = design-style(design, "Definition Term")
    let entry = design-style(design, "Definition")
    let length(spec, key, default) = {
        let value = style-value(spec, key)
        if value == none { default } else { value * 1pt }
    }
    let hanging = style-value(entry, "indent")
    let hanging = if hanging == none { none }
        else { hanging.at("left", default: none) }
    let hanging = if hanging == none { 0pt } else { hanging * 1pt }
    let under-term = calc.max(
        length(entry, "space_before", 0pt), length(term, "space_after", 0pt)
    )
    let term-gap = calc.max(
        length(entry, "space_after", gap), length(term, "space_before", 0pt)
    )
    set terms(
        indent: hanging,
        hanging-indent: 0pt,
        separator: [#parbreak()#v(under-term, weak: true)],
        spacing: term-gap,
    )
    let term-text = style-rules(design, term, pitch).text
    let entry-text = style-rules(design, entry, pitch).text
    // C97: the first term's space before is the list's space above, at
    // least the list's own, as Word's first term paragraph and HTML's `dt`
    // margin, which collapses through the `dl`'s, have it. The list is
    // wrapped in a block of that space: a space set on the list itself would
    // reach the blocks in its descriptions too.
    // The last description's last block keeps its space below the list,
    // at least P (C148), as a list's last item's does.
    let term-above = style-value(term, "space_before")
    let above-terms(it) = {
        let last = if it.children.len() > 0 {
            below(it.children.last().description)
        }
        if term-above == none and last == none { return it }
        let own = block.above
        let above = if term-above != none { term-above * 1pt }
        let above = if above != none and type(own) == length {
            calc.max(own.to-absolute(), above)
        } else { above }
        block(
            ..if above != none { (above: above) },
            ..if last != none { (below: calc.max(gap, last)) },
            it
        )
    }
    // C148, `carried`'s counterpart for definitions: `it` with the space
    // below each description's last block carried out to the next term
    // (the terms spacing stands the rest of it) and the space above each
    // description's first block kept under its term, where it is more than
    // the term's own space below (the separator's weak space and this one
    // collapse to the larger), as Word and HTML stand them; `none` when no
    // item needs it. The rebuilt list is labelled, so that this rule takes
    // it as it is. Defined here, where `terms` is still the element.
    let carried-terms(it) = {
        let count = it.children.len()
        let spaces = it.children.enumerate().map(((index, item)) => {
            if index < count - 1 { below(item.description) }
        })
        let tops = it.children.map(item => {
            let top = above(item.description)
            if top != none and top > under-term { top }
        })
        if spaces.all(space => space == none) and tops.all(top => top == none) {
            return none
        }
        let fields = it.fields()
        let _ = fields.remove("children")
        let items = it.children.zip(spaces, tops).map(((item, space, top)) => {
            if space == none and top == none { return item }
            let description = item.description
            if top != none { description = [#v(top, weak: true)#description] }
            if space != none {
                description = [#description#v(calc.max(0pt, space - term-gap))]
            }
            terms.item(item.term, description)
        })
        [#terms(..fields, ..items)<writer-carried>]
    }
    show terms: it => context {
        if not rebuilt(it) {
            let shown = carried-terms(it)
            if shown != none { return shown }
        }
        // A key the description sets and the term does not is the
        // surrounding text's on the term, as Word bases both on the body.
        let around = (
            font: text.font, size: text.size, fill: text.fill,
            weight: text.weight, style: text.style, tracking: text.tracking,
            top-edge: text.top-edge, bottom-edge: text.bottom-edge,
        )
        let reset = (:)
        for key in entry-text.keys() {
            if key in around { reset.insert(key, around.at(key)) }
        }
        let terms = it.children.map(item => item.term)
        // The term moves back to the side the lines start at (D62).
        let back = if right-to-left() { (right: -hanging) }
            else { (left: -hanging) }
        set text(..entry-text)
        show strong: shown => if shown.body in terms {
            block(
                width: 100%, above: 0pt, below: 0pt,
                sticky: style-value(term, "keep_with_next") == true,
                pad(..back, text(..reset, ..term-text, shown.body)),
            )
        } else { shown }
        above-terms(it)
    }

    // Block quotes in `Block Text`'s style, as a div in it, with the block
    // spaces of the body: Typst's own quote sets 2.4em above and 1.8em
    // below it and the blocks in it, and pads them.
    show quote.where(block: true): set block(above: 0pt, below: gap)
    show quote.where(block: true): it => writer-styled(design, "Block Text", {
        set pad(left: 0pt, right: 0pt)
        it.body
    })
    body
}

// A code block's frame (R13 §4.3; T113): `[design.code]`'s background,
// padding and corner radius as `block` arguments, or `none` for a design
// without `[design.code]`. A notebook's error output or standard error
// (`error: true`, labelled `<writer-error>` by `code-cell`) has a 7% tint of
// `colors.error` over `colors.background` instead and a rule in
// `colors.error` on its left, 1.5pt (2px) wide, the text the code's padding
// beyond it, and square left corners (C23). Needs context.
#let code-frame(error: false) = {
    let code = applied-design("code")
    if code == none { return none }
    let length(value) = if value == none { 0pt } else { value * 1pt }
    let padding = code.at("padding", default: none)
    let side(key) = length(
        if padding == none { none } else { padding.at(key, default: none) }
    )
    let background = code.at("background", default: none)
    let frame = (
        fill: if background == none { none } else { rgb(background) },
        inset: (
            top: side("top"), right: side("right"),
            bottom: side("bottom"), left: side("left"),
        ),
        radius: length(code.at("radius", default: none)),
    )
    let ink = design-colour("colors.error")
    if not error or ink == none { return frame }
    let page = design-colour("colors.background")
    let rule = writer-constants.error_rule * 1pt
    let tint = writer-constants.error_tint
    frame.fill = color.mix(
        (ink, tint * 1%),
        (if page == none { white } else { page }, (100 - tint) * 1%),
        space: rgb
    )
    frame.insert("stroke", (left: rule + ink))
    frame.insert("outset", (left: -rule / 2))
    frame.inset.left += rule
    frame.radius = (right: frame.radius)
    frame
}

// Code (R13 §4.3, design.md §0.4; T113). A code block takes `Source Code`'s
// font, size, colour (else `colors.text`, not that of a quote around it, as
// Word's style and HTML's `pre` have it) and line box (its `line_height`,
// else `[design.code]`'s) inside `code-frame`'s box, with a paragraph's
// spaces: none above, under which the block before keeps its own (S under a
// tight item's text, C4), and P below; its lines are one paragraph without
// leading, one pitch apart. The box breaks between lines without its top or
// bottom padding at the break, as CSS's `box-decoration-break: slice`; the
// fill and the corners stay on each part. Inline code takes `Verbatim
// Char`'s face on the code background, padded 0.1em above and below and
// 0.3em at the sides with corners of 0.2em: the side padding takes room in
// the line, the top and bottom padding is painted outside the code's line
// box and leaves the line's pitch alone, as CSS's inline padding does. The
// syntax colours are `[design.code] theme`'s: writer's `writer.tmTheme`
// (InspiredGitHub, which HTML and Word read too; exception 16 keeps each
// engine's grammars) for "InspiredGitHub", none for "none", and for
// another name the theme a `code.theme_source` in the design holds (the
// tmTheme's XML; writer does not write one yet, so such a name keeps
// Typst's own theme in the PDF, while HTML and Word take it); Typst
// leaves a token in the theme's own foreground uncoloured, so plain code is
// `colors.text` (C17). A tab is 4 columns (C25). A design without `Source
// Code` and `[design.code]` keeps Typst's raw look. `mono` is the mono
// family in force (`writer-doc`'s `mono-font:`, else `fonts.mono`), which
// a style in the mono role takes, line box included.
#let code-layout(design, gap, pitch, mono, body) = {
    let spec = design-style(design, "Source Code")
    let code = design-get(design, "code", none)
    if spec == none and code == none { return body }
    let own = style-value(spec, "line_height")
    if own == none and code != none {
        own = code.at("line_height", default: none)
    }
    let spec = if own == none { spec }
        else { (..if spec != none { spec }, line_height: own) }
    let in-mono(spec) = if (
        mono != none and spec != none and style-value(spec, "font") == "mono"
    ) { (..spec, font: mono) } else { spec }
    let rules = style-rules(design, in-mono(spec), pitch)
    let ink = design-get(design, "colors.text", none)
    if "fill" not in rules.text and ink != none {
        rules.text.insert("fill", rgb(ink))
    }
    let theme = if code == none { none } else { code.at("theme", default: none) }
    let source = if code == none { none }
        else { code.at("theme_source", default: none) }
    let chosen = if theme == "none" { none }
        else if theme == "InspiredGitHub" { "writer.tmTheme" }
        else if source != none { bytes(source) }
        else { auto }
    let verbatim = style-text(
        design, in-mono(design-style(design, "Verbatim Char"))
    )
    set raw(tab-size: 4)
    set raw(theme: chosen) if chosen != auto
    show raw.where(block: true): set text(..rules.text)
    show raw.where(block: true): set par(spacing: 0pt)
    show raw.where(block: true): set block(above: 0pt, below: 0pt)
    // Code keeps its lines at the start in an aligned div, as HTML's `pre`
    // and Word's Source Code do (C68).
    show raw.where(block: true): set align(start)
    show raw.where(block: true): it => context {
        let error = it.at("label", default: none) == <writer-error>
        let frame = code-frame(error: error)
        if frame == none { return it }
        let inset = frame.remove("inset")
        block(
            width: 100%, breakable: true, above: 0pt, below: gap, ..frame,
            inset: (left: inset.left, right: inset.right),
            {
                v(inset.top, weak: false)
                it
                v(inset.bottom, weak: false)
            }
        )
    }
    show raw.where(block: false): set text(..verbatim)
    show raw.where(block: false): it => context {
        let background = applied-design("code.background")
        if background == none { return it }
        let size = text.size
        // The code's own ascent and descent plus its 0.1em of padding, as
        // CSS paints an inline box's content area and padding; the box's
        // frame is the line box of the text around it at the code's size.
        let mono = font-lines(design, (font: text.font))
        let top = text.top-edge
        let bottom = text.bottom-edge
        let resolve(edge) = edge.abs + edge.em * size
        let (above, below) = if (
            type(top) == length and type(bottom) == length
        ) { (resolve(top), -resolve(bottom)) }
            else {
                let share = writer-constants.exact_ascent
                (share * size, (1 - share) * size)
            }
        let pad = writer-constants.inline_code_padding_y
        box(
            fill: rgb(background),
            radius: writer-constants.inline_code_radius * size,
            inset: (x: writer-constants.inline_code_padding_x * size),
            outset: (
                top: (mono.ascent + pad) * size - above,
                bottom: (mono.single - mono.ascent + pad) * size - below,
            ),
            it
        )
    }
    body
}

// Footnotes (design.md §6.2; R13 §3.4 M12; T115, C45, C48, D32, D33): a
// note in `Footnote Text`'s keys on the body's line box, the design's gap
// between the separator and the first note, between two notes and between
// two paragraphs of one note, or a paragraph and a list or quote in it;
// `[design.footnotes]`'s separator and clearance; the number `Footnote
// Text`'s first-line indent in from the text's edge (`footnote-entry`), and
// the whole note within its left and right indents, aligned and justified
// as the style asks, as in Word. The mark in the body and the note's own
// number take `Footnote Reference`'s size, raised by `[design.footnotes]
// raise` at the size of the text around them (`note-raise`) instead of set
// in the font's superscript glyphs, so that neither grows a line, in the
// text colour (D20, C44, D36). A superscript in the note's text takes
// the scripts' look at the note's size (`inline-layout`, D54): the rule
// finds the number by the structure Typst 0.15 gives an entry (a
// superscript around a direct link), which needs checking again on a Typst
// bump.
// Typst's own show-set rule for an entry, 0.85em and a leading of 0.5em,
// yields only to show-set rules on it.
#let note-layout(design, model, body) = {
    let gap = model.note-gap
    let spec = design-style(design, "Footnote Text")
    let note = style-rules(design, spec, model.pitch)
    let mark = style-value(design-style(design, "Footnote Reference"), "size")
    let rises = design-get(design, "footnotes.raise", none) != none
    // The superscript's arguments at the size of the text around it.
    let raised() = {
        let args = if mark == none and not rises { (:) }
            else { (typographic: false) }
        if mark != none { args.insert("size", mark * 1pt) }
        let raise = note-raise(design)
        if raise != none { args.insert("baseline", -raise) }
        args
    }
    let sides = style-value(spec, "indent")
    let side(key) = {
        let value = if type(sides) == dictionary {
            sides.at(key, default: none)
        }
        if value == none { 0pt } else { value * 1pt }
    }
    let (left, right) = (side("left"), side("right"))
    // The first-line indent is the entry's indent before the number (D32).
    let justify = note.par.pairs().filter(((key, _)) => key == "justify")
    set footnote.entry(..footnote-entry(design, gap))
    show footnote.entry: set text(..note.text)
    show footnote.entry: set par(..justify.to-dict())
    show footnote.entry: set align(..note.align)
    show footnote.entry: set par(spacing: gap)
    show footnote.entry: set block(below: gap)
    // A loose list's items are paragraphs of the note: the gap apart too,
    // where the body's are P (`paragraph-layout`); a tight list's stay S.
    show footnote.entry: it => {
        show quote.where(block: true): set block(below: gap)
        show list.where(tight: false): set list(spacing: gap)
        show enum.where(tight: false): set enum(spacing: gap)
        show list.where(tight: false): set par(spacing: gap)
        show enum.where(tight: false): set par(spacing: gap)
        // The number alone; the label keeps the rule off its own output.
        show super: sup => {
            let number = repr(sup.body.func()) == "direct-link"
            let done = sup.at("label", default: none) == <writer-note-number>
            if (mark == none and not rises) or not number or done { sup }
            else {
                context [#super(..raised(), sup.body)<writer-note-number>]
            }
        }
        if left == 0pt and right == 0pt { it }
        // The style's left is the start: the right in RTL text (D62).
        else if right-to-left() { pad(left: right, right: left, it) }
        else { pad(left: left, right: right, it) }
    }
    show footnote: it => context {
        set super(..raised())
        it
    }
    body
}

// Scripts, highlights, overlines and emphasis (T118). A superscript or a
// subscript takes `text.script_size` of the text around it and moves up by
// `text.superscript_raise` or down by `text.subscript_lower` of that text,
// each rounded to 0.5 pt as Word holds them, in place of the font's script
// glyphs, so that the formats agree and no line grows (D54). A script whose
// source sets its size or baseline, or turns `typographic` off, keeps its
// own look, as a note's mark does (D36). A highlight fills in
// `colors.highlight` (D55); an overline sits at the font's ascender, where
// CSS draws it, unless it has its own offset (D56). Emphasis is italic in
// italic text too, as in HTML and Word, where Typst's own would turn
// upright (C92).
#let inline-layout(settings, body) = {
    let size = settings.at("script-size", default: none)
    let raise = settings.at("superscript-raise", default: none)
    let lower = settings.at("subscript-lower", default: none)
    let scripted = (size, raise, lower).any(value => value != none)
    let own(it) = (
        not it.typographic or it.at("size", default: auto) != auto
            or it.at("baseline", default: auto) != auto
    )
    // The script's arguments at the size of the text around it; `up` is
    // -1 for a superscript, whose baseline moves up.
    let script(shift, up) = {
        let args = (typographic: false)
        let amount = raise-at(size)
        if amount != none { args.insert("size", amount) }
        let amount = raise-at(shift)
        if amount != none { args.insert("baseline", up * amount) }
        args
    }
    show super: it => if not scripted or own(it) { it } else {
        context super(..script(raise, -1), it.body)
    }
    show sub: it => if not scripted or own(it) { it } else {
        context sub(..script(lower, 1), it.body)
    }
    let fill = settings.at("highlight", default: none)
    set highlight(fill: fill) if fill != none
    show overline: it => if it.offset != auto { it } else {
        context {
            let ascender = measure(
                text(top-edge: "ascender", bottom-edge: "baseline", "x")
            ).height
            overline(
                stroke: it.stroke, offset: -ascender, extent: it.extent,
                evade: it.evade, background: it.background, it.body,
            )
        }
    }
    show emph: it => text(style: "italic", it.body)
    body
}

// Lines and paragraphs (design.md §6.2). Every line is a line box as Word
// and HTML lay it out, with no leading between two of them, and every space
// is a block's, so that the larger of two adjacent spaces holds; explicit
// `leading` and `spacing` arguments set the pitch and the gap. The model
// measures the body font and so needs a context block; the page set-up of
// `layout` and `furniture-layout` stays outside it.
#let paragraph-layout(meta, settings, body) = context {
    let model = spacing-model(settings)
    set text(..model.edges)
    set par(leading: 0pt, spacing: model.gap)
    set block(above: 0pt, below: model.gap)
    show par: par-end
    // A tight list keeps its items together: a nested list or another
    // block sits right under its item's text, where Typst attaches it
    // (`block-layout` gives the text S). A loose list inside it has the
    // document's paragraphs again. writer's definition lists have no
    // tightness, and Typst takes every one-item `terms` that writer writes
    // as tight: a description's paragraphs and blocks keep P, as in Word and
    // HTML.
    show list.where(tight: true): set par(spacing: 0pt)
    show enum.where(tight: true): set par(spacing: 0pt)
    show list.where(tight: false): set par(spacing: model.gap)
    show enum.where(tight: false): set par(spacing: model.gap)
    show terms: set par(spacing: model.gap)
    show table.cell.where(body: []): empty-cell
    // Typst reads the leading in two more places. A footnote sets its
    // own, which would come on top of its lines' boxes, and keeps a gap
    // to the next note of which the box holds a part. A display equation
    // puts the leading between its rows: it keeps Typst's for this pitch.
    show footnote.entry: set par(leading: 0pt)
    // The scripts' rules wrap the notes', which set the marks' own (D36).
    show: inline-layout.with(settings)
    show: note-layout.with(settings.design, model)
    show math.equation.where(block: true): set par(leading: model.leading)
    // A display equation has `Equation`'s spaces above and below (R13 §4.3,
    // 1.5em; C27), around the box of its ink, and never breaks (Typst's
    // own).
    let equation = style-rules(
        settings.design, design-style(settings.design, "Equation"), model.pitch
    ).block
    show math.equation.where(block: true): set block(
        ..equation.pairs()
            .filter(((key, _)) => key in ("above", "below"))
            .to-dict()
    )
    // Headings in their own font take that font's line box.
    show heading: set text(..if settings.heading-font == none { (:) } else {
        line-edges(
            settings.design, model.pitch, (font: settings.heading-font)
        )
    })
    show: vocabulary-layout.with(settings.design, model.pitch)
    show: block-layout.with(settings.design, model.gap, model.pitch)
    show: code-layout.with(
        settings.design, model.gap, model.pitch, settings.mono-font
    )
    // Typst drops the space above the first block of a page. Word and
    // HTML keep it on the first page, so a block without height opens
    // the document there (`numbered-layout` places it).
    reference-layout(
        meta, (..settings, pitch: model.pitch, opening: flow-mark(0pt)),
        body
    )
}

// A declared slot takes the place of Typst's own header or footer: the
// footer side is always set, so `layout`'s numbering "1" draws no number of
// its own and still gives the PDF its page labels; an undeclared header is
// left to the template, whose own header set before `writer-doc` stays. An
// explicitly empty slot is no header or footer at all. The page background
// image, when declared, is the page's background.
#let furniture-layout(meta, settings, body) = {
    let design = settings.design
    let declared(name) = design-get(design, "page." + name, none) != none
    let slot(name) = {
        let spec = design-get(design, "page." + name, none)
        if spec != none and (spec.first != none or spec.rest != none) {
            furniture-slot(settings, name)
        }
    }
    let background = if declared("background") {
        (background: furniture-background(settings))
    } else { (:) }
    if declared("header") or declared("footer") {
        set page(
            ..if declared("header") { (header: slot("header")) } else { (:) },
            footer: slot("footer"), ..background,
        )
        paragraph-layout(meta, settings, body)
    } else if declared("background") {
        // A background alone keeps the built-in header, footer and numbering.
        set page(..background)
        paragraph-layout(meta, settings, body)
    } else { paragraph-layout(meta, settings, body) }
}

// Set across each contents entry, which repeats its heading's body: a link,
// reference or unresolved reference there keeps the entry's look (R13 D23).
#let in-contents = state("writer-in-contents", false)

// A link or a resolved reference: the link colour, underlined with the
// font's own line, solid and continuous, while `links.underline` is on (R13
// D20). The title block's email, labelled `<writer-plain>`, keeps its look;
// the contents' entries and the footnote marks are no `link` elements, and
// a link or reference a heading repeats in the contents is left plain.
#let writer-link(settings, it) = context {
    if it.has("label") and it.label == <writer-plain> { return it }
    if in-contents.get() { return it }
    let body = if settings.link-fill == none { it }
        else { text(fill: settings.link-fill, it) }
    if settings.link-underline { underline(evade: false, body) } else { body }
}

// An unresolved reference or citation, `[?label]`: the design's error colour,
// underlined like a link while `links.underline` is on (R13 D21); plain in
// the contents.
#let writer-unresolved(body) = context {
    if in-contents.get() { return body }
    let body = text(fill: design-colour("colors.error"), body)
    if applied-design("links.underline") == true {
        underline(evade: false, body)
    } else { body }
}

// A notebook panel's subcaption (D70): its text in the `Subcaption`
// character style, as HTML's `.subcaption` and Word's run.
#let writer-subcaption(body) = context {
    let design = design-state.get()
    if design == none { design = writer-design }
    text(..style-text(design, design-style(design, "Subcaption")), body)
}

// Citations and the bibliography as writer's own content (T115, C46, D34):
// writer renders both with its own CSL engine, as for HTML and Word, and the
// PDF shows that text instead of Typst's `cite` and `bibliography`. The
// citation locale (`cite-locale`, through `citation-locale`) is set on
// both; the bibliography's title keeps the document's language. Fragments,
// `.typ` sources and `writer-doc`'s `bibliography:` argument keep Typst's
// own.
#let citation-locale = state("writer-cite-locale", none)

// A citation: `source` is how the document wrote it (`@key`, `#cite(..)`),
// which only writer reads back (typst-dialect.md §5.6) and which is never
// shown, as a citation needs Typst's own bibliography; `rendered` is
// writer's text, in which each cited item links to its entry in the text
// colour (`<writer-plain>`, D20).
#let writer-cite(source, rendered) = context {
    let locale = citation-locale.get()
    if locale == none { rendered } else { text(..locale, rendered) }
}

// One bibliography entry, a paragraph in `Bibliography`'s style labelled
// `ref-KEY` for the citations' links, HTML's id. With a `prefix`, the label
// of a numeric style, the label sits in a column as wide as the style's
// hanging indent, or as the label when that is wider, and the text's later
// lines hang at the indent (C47); an entry without a label hangs only where
// the style asks for it (`hanging`), else stays flush. Needs the design of
// `writer-doc`, as `writer-div` does.
#let writer-bib-entry(key, prefix: none, hanging: false, body) = {
    let entry = context {
        let design = design-state.get()
        if design == none { design = writer-design }
        let indent = style-value(design-style(design, "Bibliography"), "indent")
        let column = if type(indent) == dictionary {
            indent.at("hanging", default: none)
        }
        let column = if column == none { 0pt } else { column * 1pt }
        let locale = citation-locale.get()
        set text(..locale) if locale != none
        let anchor = [#metadata(none)#label("ref-" + key)]
        if prefix != none {
            let width = calc.max(column, measure(prefix).width)
            par(hanging-indent: column)[#anchor#box(width: width, prefix)#body]
        } else {
            par(hanging-indent: if hanging { column } else { 0pt })[
                #anchor#body
            ]
        }
    }
    writer-div(style: "Bibliography", entry)
}

// The bibliography: its title as an unnumbered `Heading 1`, labelled
// `<refs>` as HTML's section is and listed in the contents, then its
// entries (`writer-bib-entry`). `sources` and `style` are what writer
// rendered the entries from; only writer reads them back.
#let writer-bibliography(sources: (), style: none, title: none, body) = {
    if title != none [#heading(level: 1, numbering: none, title)<refs>]
    body
}

#let design-layout(meta, settings, body) = {
    show link: it => writer-link(settings, it)
    // A citation is a reference without an element: it keeps its look.
    show ref: it => if it.element == none { it }
        else { writer-link(settings, it) }
    show outline.entry: it => {
        in-contents.update(true)
        it
        in-contents.update(false)
    }
    furniture-layout(meta, settings, body)
}

// The typography keys as `text`'s arguments, each written out at layer 0
// whatever Typst's own default (T118): hyphenation independent of the
// justification (D60), widows and orphans as costs, 1 line allowing a lone
// line and 2 none (D59), kerning and ligatures. A key without a value
// keeps Typst's.
#let typography(settings) = {
    let args = (:)
    let hyphenate = settings.at("hyphenate", default: none)
    if hyphenate != none { args.insert("hyphenate", hyphenate) }
    for key in ("kerning", "ligatures") {
        let value = settings.at(key, default: none)
        if value != none { args.insert(key, value) }
    }
    let costs = (:)
    for (key, cost) in (("widows", "widow"), ("orphans", "orphan")) {
        let lines = settings.at(key, default: none)
        if lines != none {
            costs.insert(cost, if lines > 1 { 100% } else { 0% })
        }
    }
    if costs.len() > 0 { args.insert("costs", costs) }
    args
}

#let layout(meta, settings, body) = {
    set document(
        title: meta.title,
        author: meta.authors.map(it => it.at("name", default: "")),
        date: document-date(meta.date), keywords: meta.keywords,
        description: meta.description
    )
    set page(
        paper: settings.paper, margin: settings.margin, numbering: "1",
        fill: settings.background,
    )
    set text(
        font: settings.font, size: settings.size,
        lang: settings.lang.lang, region: settings.lang.region,
        ..if settings.text-fill != none { (fill: settings.text-fill) }
    )
    set par(justify: settings.justify)
    // Headings and the contents are never justified (D64, C103): Typst lays
    // a heading out as wide as its widest line, so a wrapped one would
    // spread. They keep the alignment around them; a heading style's own
    // `align`, a later rule (`vocabulary-layout`), still wins.
    show heading: set par(justify: false)
    show outline.entry: set par(justify: false)
    set text(..typography(settings))
    // No punctuation hangs past a line's end, so that a centred or
    // right-aligned line ends where HTML's and Word's do (C73).
    set text(overhang: false)
    show std.math.equation: set text(font: settings.math-font)
    show raw: set text(font: settings.mono-font)
    // Code never hyphenates, whatever `text.hyphenate` says (D60).
    show raw: set text(hyphenate: false)
    // Links stay whole, whatever `text.hyphenate` says (D65). Typst's link
    // documents this as its default, but its rule never applies (0.15.1);
    // a reference and a contents entry are no `link` elements, so each
    // needs its own rule. A note's mark is a number.
    show link: set text(hyphenate: false)
    show ref: set text(hyphenate: false)
    show outline.entry: set text(hyphenate: false)
    design-state.update(settings.design)
    citation-locale.update(settings.cite-locale)
    if settings.heading-font != none {
        show heading: set text(font: settings.heading-font)
        design-layout(meta, settings, body)
    } else { design-layout(meta, settings, body) }
}

#let writer-doc(
            title: none, subtitle: none, author: none, authors: (), date: none,
            abstract: none, abstract-title: auto, keywords: (),
            description: none, lang: auto, toc: auto, toc-title: auto,
            numbering: auto, bibliography: none, reference-section-title: auto,
            cite-style: auto, csl: auto, cite-locale: auto, paper: auto,
            font: auto, heading-font: auto, mono-font: auto, size: auto,
            leading: auto, spacing: auto, justify: auto, margin: auto,
            text-fill: auto, link-fill: auto, background: auto, design: auto,
            title-block: auto,
            markdown: (:), math: (:), references: (:), html: (:), pdf: (:),
            docx: (:), latex: (:), typst: (:), notebook: (:), ..extra, body
        ) = {
    assert(
        extra.pos().len() == 0,
        message: "writer-doc: unexpected positional arguments"
    )
    let config = json(bytes(sys.inputs.at("writer-config", default: "{}")))
    let base-numbering = config.at("numbering", default: (:))
    let chosen-numbering = if numbering == auto { (:)}
        else if type(numbering) == bool { (headings: numbering,) }
        else { numbering }
    let numbers = (
        headings: false, figures: "document", equations: "labelled",
        ..base-numbering, ..chosen-numbering
    )
    let paths = if type(bibliography) == array { bibliography }
        else if bibliography == none { () } else { (bibliography,) }
    for item in paths {
        assert(
            type(item) != str,
            message: "writer-doc: pass bibliography: path(\"refs.bib\")"
        )
    }
    let locale = from-config(cite-locale, config, "cite_locale", "")
    assert(
        title-block in (auto, none) or type(title-block) == function,
        message: "writer-doc: title-block must be auto, none or a function"
    )
    let design = design-value(design)
    // A key the design sets to `none` keeps the built-in design's value.
    let from-design(key) = design-get(
        design, key, design-get(writer-builtin, key, none)
    )
    let meta = (
        title: title, subtitle: subtitle, authors: author-list(author, authors),
        date: date, abstract: abstract, keywords: keywords,
        description: description,
    )
    let body-size = if size == auto {
        from-design("text.size") * 1pt
    } else { size }
    let chosen-margin = if margin != auto { margin } else {
        let side(key) = from-design("page.margin." + key) * 1pt
        (top: side("top"), right: side("right"),
            bottom: side("bottom"), left: side("left"))
    }
    let colour(key) = {
        let value = from-design(key)
        if value == none { none } else { rgb(value) }
    }
    let settings = (
        font: if font == auto {
            from-design("fonts.body.family")
        } else { font },
        heading-font: if heading-font == auto {
            from-design("fonts.heading.family")
        } else { heading-font },
        mono-font: if mono-font == auto {
            from-design("fonts.mono.family")
        } else { mono-font },
        // `fonts.math` (R13 §3.4 M7; T113), Typst's own math font where a
        // design names none.
        math-font: {
            let family = from-design("fonts.math.family")
            if family == none { "New Computer Modern Math" } else { family }
        },
        size: body-size,
        // `auto` leaves the leading and spacing to `paragraph-layout`, which
        // derives them from `line-height` and `paragraph-spacing` (§6.2).
        leading: leading, spacing: spacing,
        line-height: from-design("text.line_height"),
        paragraph-spacing: from-design("text.paragraph_spacing"),
        justify: if justify == auto {
            from-design("text.justify")
        } else { justify },
        // The typography keys (T118): hyphenation, its own key whatever the
        // justification (D60), the lines a paragraph keeps at a page's
        // bottom and top (D59), kerning, ligatures and the scripts' size
        // and shifts in em of the text around them (D54).
        hyphenate: from-design("text.hyphenate"),
        widows: from-design("text.widows"),
        orphans: from-design("text.orphans"),
        kerning: from-design("text.kerning"),
        ligatures: from-design("text.ligatures"),
        script-size: from-design("text.script_size"),
        superscript-raise: from-design("text.superscript_raise"),
        subscript-lower: from-design("text.subscript_lower"),
        highlight: colour("colors.highlight"),
        margin: chosen-margin,
        text-fill: if text-fill == auto {
            colour("colors.text")
        } else { text-fill },
        link-fill: if link-fill == auto {
            colour("colors.link")
        } else { link-fill },
        link-underline: from-design("links.underline") == true,
        background: if background == auto {
            colour("colors.background")
        } else { background },
        design: design, title-block: title-block,
        lang: language(from-config(lang, config, "lang", "en")),
        toc: from-config(toc, config, "toc", false), toc-title: toc-title,
        numbering: numbers, bibliography: bibliography,
        paper: from-config(paper, pdf, "paper", from-design("page.paper")),
        style: if cite-style != auto { cite-style }
            else if csl != auto { csl } else { "ieee" },
        cite-locale: if locale == "" { none } else { language(locale) },
        abstract-title: abstract-title,
        reference-title: reference-section-title,
    )
    layout(meta, settings, body)
}

#let listing-raw(body) = {
    if body.func() == raw { return body }
    if body.has("children") {
        for child in body.children {
            let found = listing-raw(child)
            if found != none { return found }
        }
    }
    none
}

#let decimal-lte(a, b) = {
    a.len() < b.len() or (a.len() == b.len() and a <= b)
}

// Match CodeAttrs' u64 bounds without Typst's narrower integer conversion.
// One malformed item invalidates the entire range list.
#let highlight-ranges(spec) = {
    let ranges = ()
    for item in spec.replace("|", ",").split(",") {
        let bounds = item.split("-").map(part => part.trim())
        if (
            bounds.len() == 0 or bounds.len() > 2
            or not bounds.all(part => part.contains(regex("^[0-9]+$")))
        ) { return () }
        let first = bounds.first().replace(regex("^0+"), "")
        let last = bounds.last().replace(regex("^0+"), "")
        if (
            first == "" or last == "" or not decimal-lte(first, last)
            or not decimal-lte(last, "18446744073709551615")
        ) { return () }
        ranges.push((first, last))
    }
    ranges
}

// A strut as tall as a line of text, so that a blank line keeps its row:
// the line box where `writer-doc` sets one (`text.top-edge` a length), whose
// text edges a box of its own does not take, else 0.9em.
#let listing-strut = context {
    let (top, bottom) = (text.top-edge, text.bottom-edge)
    if type(top) == length and type(bottom) == length {
        box(height: top - bottom, baseline: -bottom)
    } else { box(height: 0.9em) }
}

// One line of a listing (T113): a row as wide as the code and one line box
// high, in the code's own size, so that numbers do not shrink it. Its number
// is right-aligned in a column max(3, digits) "0"s wide and 1.5 "0"s before
// the code, as HTML's `pre.numbered .line::before` and Word's tab stop, in
// `colors.muted`, an artifact of the tagged PDF; a wrapped line continues
// under the code. A highlighted line is filled in `colors.highlight` across
// the whole box, the code's padding included, as HTML's `.line` and Word's
// paragraph shading. The lines stay one raw element, highlighted together
// (so that lexer state carries across multiline strings and comments), and
// the PDF tags the block and its lines as code.
#let listing-line(line, numbered, start, ranges) = context {
    let display = str(start + line.number - 1)
    let lit = ranges.any(range => (
        decimal-lte(range.first(), display)
        and decimal-lte(display, range.last())
    ))
    let frame = code-frame()
    let reach(side) = if frame == none { 0pt } else { frame.inset.at(side) }
    let ch = measure([0]).width
    let last = str(start + line.count - 1)
    let fewest = writer-constants.line_number_digits
    let gap = writer-constants.line_number_gap
    let indent = if numbered { (calc.max(fewest, last.len()) + gap) * ch }
        else { 0pt }
    box(
        width: 100%, inset: (left: indent),
        outset: (left: reach("left"), right: reach("right")),
        fill: if lit { design-colour("colors.highlight") },
        {
            if numbered {
                place(top + left, dx: -indent, box(
                    width: indent, inset: (right: gap * ch),
                    align(right, pdf.artifact(
                        text(fill: design-colour("colors.muted"), display)
                    ))
                ))
            }
            [#line.body#listing-strut]
        }
    )
}

#let listing(numbered: false, start: 1, highlight: "", plain: false, body) = {
    let code = listing-raw(body)
    assert(code != none, message: "listing: expected one raw block")
    let content = if plain { raw(code.text, lang: none, block: true) }
        else { code }
    if not numbered and highlight == "" { content } else {
        let ranges = highlight-ranges(highlight)
        show raw.line: it => listing-line(it, numbered, start, ranges)
        content
    }
}
