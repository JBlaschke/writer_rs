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

#let author-list(author, authors) = {
    let values = if type(authors) == str { (authors,) } else { authors }
    if values.len() == 0 and author != none { values = (author,) }
    values.map(value => if type(value) == str { (name: value,) } else { value })
}

// The title block (design.md §8.7): `Title`, `Subtitle`, one `Author`
// paragraph per author and `Date`, each in its own style, and the rule that
// closes the block (`[design.title_block]`), `rule_gap` under the last
// part's last line with `space_after` below it, as Word draws a paragraph's
// bottom border. An author's name has the block's `name_weight`, the
// affiliation and email lines its affiliation size and colour. Needs
// context.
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
        if affiliation != none { lines.push(text(..contact, affiliation)) }
        let email = author.at("email", default: none)
        if email != none {
            // The email keeps the contact line's look (R13 D20).
            lines.push(text(
                ..contact, [#link("mailto:" + email, email)<writer-plain>]
            ))
        }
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
        block(
            width: 100%,
            above: if spec.position == "below" { 0.3em } else { 0pt },
            below: if spec.position == "above" { 0.3em } else { 0pt },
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
            grid(
                columns: (1fr, auto), column-gutter: 1em,
                align: (left + top, right + top),
                spec.lines.map(item => furniture-line(item, spec))
                    .join(linebreak()),
                spec.right_lines.map(item => furniture-line(item, spec))
                    .join(linebreak()),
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

#let furniture-background(settings) = context {
    let first = counter(page).get().first() == 1
    let design = settings.design
    let background = design-get(design, "page.background", none)
    if background != none and (background.pages == "all" or first) {
        place(top + left, box(width: page.width, height: page.height,
            background-image(background.image)))
    }
    let side(key, axis) = {
        let value = settings.margin
        if type(value) == dictionary {
            value.at(key, default: value.at(axis, default: 2.5cm))
        } else { value }
    }
    let margin = (top: side("top", "y"), right: side("right", "x"),
        bottom: side("bottom", "y"), left: side("left", "x"))
    let text-width = page.width - margin.left - margin.right
    // The lines take the font and pitch of the `Header` and `footer` styles
    // (design.md §8.7), as Word's do; else the document's.
    let furniture(chosen, name) = {
        let style = design-style(design, name)
        let pitch = style-value(style, "line_height")
        writer-furniture(
            chosen, text-width, spacing: furniture-gap(settings),
            line-height: if pitch == none { settings.line-height }
                else { pitch },
            font: style-face(design, style).font, design: design,
        )
    }
    let header = design-get(design, "page.header", none)
    if header != none {
        let chosen = if first { header.first } else { header.rest }
        if chosen != none {
            let offset = design-get(design, "page.header_offset", none)
            let offset = if offset == none { margin.top * 0.3 }
                else { offset * 1pt }
            place(top + left, dx: margin.left, dy: offset,
                furniture(chosen, "Header"))
        }
    }
    let footer = design-get(design, "page.footer", none)
    if footer != none {
        let chosen = if first { footer.first } else { footer.rest }
        if chosen != none {
            let offset = design-get(design, "page.footer_offset", none)
            let offset = if offset == none { margin.bottom * 0.3 }
                else { offset * 1pt }
            let content = if chosen.size == none {
                text(size: 0.75em, furniture(chosen, "footer"))
            } else { furniture(chosen, "footer") }
            place(bottom + left, dx: margin.left, dy: -offset, content)
        }
    }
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
    // block sits right under its item's text, where Typst attaches it.
    // A loose list inside it has the document's paragraphs again.
    show list.where(tight: true): set par(spacing: 0pt)
    show enum.where(tight: true): set par(spacing: 0pt)
    show terms.where(tight: true): set par(spacing: 0pt)
    show list.where(tight: false): set par(spacing: model.gap)
    show enum.where(tight: false): set par(spacing: model.gap)
    show terms.where(tight: false): set par(spacing: model.gap)
    show table.cell.where(body: []): empty-cell
    // Typst reads the leading in two more places. A footnote sets its
    // own, which would come on top of its lines' boxes, and keeps a gap
    // to the next note of which the box holds a part. A display equation
    // puts the leading between its rows: it keeps Typst's for this pitch.
    show footnote.entry: set par(leading: 0pt)
    set footnote.entry(gap: model.note-gap)
    show math.equation.where(block: true): set par(leading: model.leading)
    // Headings in their own font take that font's line box.
    show heading: set text(..if settings.heading-font == none { (:) } else {
        line-edges(
            settings.design, model.pitch, (font: settings.heading-font)
        )
    })
    show: vocabulary-layout.with(settings.design, model.pitch)
    // Typst drops the space above the first block of a page. Word and
    // HTML keep it on the first page, so a block without height opens
    // the document there (`numbered-layout` places it).
    reference-layout(
        meta, (..settings, pitch: model.pitch, opening: flow-mark(0pt)),
        body
    )
}

#let furniture-layout(meta, settings, body) = {
    let design = settings.design
    if (
        design-get(design, "page.header", none) != none
        or design-get(design, "page.footer", none) != none
    ) {
        set page(
            header: none, footer: none, numbering: none,
            background: furniture-background(settings),
        )
        paragraph-layout(meta, settings, body)
    } else if design-get(design, "page.background", none) != none {
        // A background alone keeps the built-in header, footer and numbering.
        set page(background: furniture-background(settings))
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
    show std.math.equation: set text(font: "New Computer Modern Math")
    show raw: set text(font: settings.mono-font)
    design-state.update(settings.design)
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
        size: body-size,
        // `auto` leaves the leading and spacing to `paragraph-layout`, which
        // derives them from `line-height` and `paragraph-spacing` (§6.2).
        leading: leading, spacing: spacing,
        line-height: from-design("text.line_height"),
        paragraph-spacing: from-design("text.paragraph_spacing"),
        justify: if justify == auto {
            from-design("text.justify")
        } else { justify },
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

#let listing-grid(code, numbered, start, ranges) = context {
    let muted = design-colour("colors.muted")
    let marked = design-colour("colors.highlight")
    let rows = ()
    // These lines are highlighted together by Typst, preserving lexer state
    // across multiline strings and comments. Never re-highlight line by line.
    for line in code.lines {
        let number = start + line.number - 1
        if numbered {
            rows.push([
                #text(fill: muted, str(number))#listing-strut
            ])
        }
        let display = str(number)
        let highlighted = ranges.any(range => (
            decimal-lte(range.first(), display)
            and decimal-lte(display, range.last())
        ))
        rows.push(grid.cell(
            fill: if highlighted { marked } else { none },
            [#line.body#listing-strut]
        ))
    }
    block(width: 100%, inset: 0.6em, fill: design-colour("colors.code_bg"))[
        #set text(
            font: text.font,
            size: 0.9em,
        )
        // Put leading inside cells so adjacent highlights remain continuous.
        #context grid(
            columns: if numbered { (auto, 1fr) } else { (1fr,) },
            inset: (y: par.leading / 2),
            column-gutter: 0.8em, align: left, ..rows
        )
    ]
}

#let listing(numbered: false, start: 1, highlight: "", plain: false, body) = {
    let code = listing-raw(body)
    assert(code != none, message: "listing: expected one raw block")
    let content = if plain { raw(code.text, lang: none, block: true) }
        else { code }
    if not numbered and highlight == "" { content } else {
        let ranges = highlight-ranges(highlight)
        show raw: it => listing-grid(it, numbered, start, ranges)
        content
    }
}

// A body block in one of `design`'s named styles (design.md §8), or `body`
// itself when the style is unknown.
#let writer-styled(design, style, body) = {
    let spec = design-get(design, "styles", (:)).at(style, default: none)
    if spec == none { return body }
    context {
        let rules = style-rules(design, spec, inherited-pitch())
        // Inside `writer-doc`'s line-box model an unset space is the body
        // paragraph's, as in Word, whose custom styles are based on the
        // body's: none above, the paragraph spacing below.
        let modelled = type(text.top-edge) == length
        block(
            above: if spec.space_before != none { spec.space_before * 1pt }
                else if modelled { 0pt } else { auto },
            below: if spec.space_after != none { spec.space_after * 1pt }
                else if modelled { par.spacing } else { auto },
            breakable: not spec.keep_together,
            sticky: spec.keep_with_next,
            width: 100%,
            ..style-box(spec),
            {
                set text(..rules.text)
                // A line box of its own has no leading between its lines.
                set par(..rules.par, ..if "top-edge" in rules.text {
                    (leading: 0pt)
                })
                let body = letter-case(rules.case, body)
                if rules.align.len() == 0 { body }
                else { align(rules.align.first(), body) }
            }
        )
    }
}

// Preserve div semantics for templates; named design styles are applied in T85.
// The applied design comes from `writer-doc` through `design-state`; a body
// shown without `writer-doc` reads the `writer-design` input directly.
#let writer-div(style: none, classes: (), body) = {
    if style == none { return body }
    context {
        let design = design-state.get()
        if design == none { design = writer-design }
        writer-styled(design, style, body)
    }
}
