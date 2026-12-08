// The resolved design (design.md §3.3) inside Typst: the input, the rules that
// turn its values into Typst's, typed tokens for templates, and the named
// styles `writer-doc` applies to its own elements (design.md §8.7).

// writer's built-in design (design.md §0.4), as writer passes it for a
// document without `[design]`: what a template gets that calls `writer-doc`
// without writer's input (`tests/design_defaults_json.rs` keeps it equal).
#let writer-defaults = json("writer-defaults.json")

// The built-in design as a build applies it: its paper is `[pdf] paper` when
// writer passes one (design.md §2.2).
#let writer-builtin = {
    let config = json(bytes(sys.inputs.at("writer-config", default: "{}")))
    let builtin = writer-defaults
    if "paper" in config { builtin.at("page").insert("paper", config.paper) }
    builtin
}

// The resolved design is shared with HTML and DOCX. Without writer's input,
// the built-in design applies.
#let writer-design = if "writer-design" in sys.inputs {
    json(bytes(sys.inputs.at("writer-design")))
} else { writer-builtin }

// The values the spec fixes for every format, with no design key (design.md
// §3.3; D72, C134): writer's own, which a template's design dictionary does
// not change.
#let writer-constants = writer-design.at(
    "constants", default: writer-defaults.constants
)

// `top`'s keys laid over `base`'s, table by table.
#let design-merge(base, top) = {
    let merged = base
    for (key, value) in top {
        let below = merged.at(key, default: none)
        merged.insert(key, if (
            type(value) == dictionary and type(below) == dictionary
        ) { design-merge(below, value) } else { value })
    }
    merged
}

// A dotted lookup in one design dictionary; `default` stands in for a missing
// or `none` value.
#let design-get(design, key, default) = {
    let value = design
    for part in key.split(".") {
        if type(value) != dictionary { return default }
        value = value.at(part, default: none)
    }
    if value == none { default } else { value }
}

#let from-design(key, default) = design-get(writer-design, key, default)

// The design `writer-doc` applies: its explicit `design:` argument wins over
// the `writer-design` input, which wins over the built-in design. An exported
// source passes the JSON copied beside its main file here, so a plain compile
// needs no input; `none` ignores the input and keeps the built-in design. A
// dictionary is laid over the built-in design, whose em lengths stay those
// of its own 11pt; its body font is also its heading font unless it names
// one, as writer resolves a design.
#let design-value(design) = {
    if design == auto { writer-design }
    else if design == none { writer-builtin }
    else {
        assert(
            type(design) == dictionary,
            message: "writer-doc: design must be auto, none or a dictionary"
        )
        let fonts = design.at("fonts", default: (:))
        let own = type(fonts) == dictionary and "heading" not in fonts
        if own and "body" in fonts {
            design.insert("fonts", (..fonts, heading: fonts.body))
        }
        design-merge(writer-builtin, design)
    }
}

// Shares the applied design with `writer-div`, which the body calls outside
// `writer-doc`'s arguments; `none` until `writer-doc` records it.
#let design-state = state("writer-design", none)

// A value of the design `writer-doc` applies, else of the `writer-design`
// input, else the built-in design's. Needs context.
#let applied-design(key) = {
    let design = design-state.get()
    if design == none { design = writer-design }
    design-get(design, key, design-get(writer-builtin, key, none))
}

// A colour of the applied design's palette (T111). Needs context.
#let design-colour(key) = {
    let value = applied-design(key)
    if value == none { none } else { rgb(value) }
}

// A face's cap height: the line box Typst gives its lines by default
// (`top-edge: "cap-height"`, `bottom-edge: "baseline"`), which the design's
// line box replaces. `face` holds the `text` arguments of another face than
// the one in effect. Measured, so the font actually in use decides, a
// fallback font's included. Needs context.
#let cap-height(face) = measure(
    text(..face, top-edge: "cap-height", bottom-edge: "baseline")[H]
).height

// A face's line metrics in ems as Word reads them (design.md §7.4): `single`
// is the height of a single line, `ascent` the part of it above the
// baseline. Writer measures both and sends them in the design's `lines`
// table under the family in lower case; a family it did not send falls back
// to Typst's own ascender and descender. Needs context.
#let font-lines(design, face) = {
    let family = face.at("font", default: text.font)
    if type(family) == array { family = family.first() }
    if type(family) == dictionary { family = family.name }
    let sent = design-get(design, "lines", (:)).at(lower(family), default: none)
    if sent != none { return sent }
    let size = face.at("size", default: text.size)
    let reach(top, bottom) = measure(
        text(..face, top-edge: top, bottom-edge: bottom)[H]
    ).height / size
    let ascent = reach("ascender", "baseline")
    (single: ascent + reach("baseline", "descender"), ascent: ascent)
}

// The line box of a face's lines as `text`'s edges (design.md §6.2): Word's.
// An exact pitch `h` puts `0.8 h` above the baseline and `0.2 h` below it,
// whatever the font. A multiple `m` of the size keeps the font's ascent
// while the line is at least a single line and puts the rest below the
// baseline; a tighter line shrinks ascent and descent alike. The edges are
// in ems for a multiple, so the box follows the size of the text, as HTML's
// unitless `line-height` and Word's `auto` lines do. `pitch` is `none` for a
// design that sets no line height: the lines then keep Typst's own pitch,
// the cap height plus `0.65em`. Needs context.
#let line-edges(design, pitch, face) = {
    if pitch != none and "exact" in pitch {
        let above = writer-constants.exact_ascent
        return (
            top-edge: pitch.exact * above * 1pt,
            bottom-edge: pitch.exact * (above - 1) * 1pt,
        )
    }
    let multiple = if pitch == none {
        cap-height(face) / face.at("size", default: text.size) + 0.65
    } else { pitch.multiple }
    let lines = font-lines(design, face)
    let ascent = calc.min(1, multiple / lines.single) * lines.ascent
    (top-edge: ascent * 1em, bottom-edge: (ascent - multiple) * 1em)
}

// The pitch of the line box in effect, as a design writes one: what a style
// that sets no `line_height` inherits. `none` outside the line-box model
// (Typst's named edges). Needs context.
#let inherited-pitch() = {
    let top = text.top-edge
    let bottom = text.bottom-edge
    if type(top) != length or type(bottom) != length { return none }
    let pitch = top - bottom
    if pitch.abs == 0pt { (multiple: pitch.em) }
    else { (exact: pitch.abs.pt()) }
}

// How far a face's line box reaches beyond its capitals: `top` above the cap
// height and `bottom` below the baseline. An inset that should look as it
// did around Typst's own line box gives these up. Needs context.
#let line-trim(design, pitch, face) = {
    let edges = line-edges(design, pitch, face)
    let size = face.at("size", default: text.size)
    let resolve(edge) = edge.abs + edge.em * size
    (
        top: resolve(edges.top-edge) - cap-height(face),
        bottom: -resolve(edges.bottom-edge),
    )
}

// A style name's normalised key (design.md §8.1): its ASCII letters and
// digits in lower case, so `Heading-1` names `heading 1`.
#let style-key(name) = lower(name.replace(regex("[^A-Za-z0-9]"), ""))

// The design's style of this name, compared by normalised key, or `none`.
#let design-style(design, name) = {
    let wanted = style-key(name)
    for (declared, spec) in design-get(design, "styles", (:)) {
        if style-key(declared) == wanted { return spec }
    }
    none
}

#let style-value(spec, key) = {
    if spec == none { none } else { spec.at(key, default: none) }
}

// The document's line and paragraph model (design.md §6.2) from
// `writer-doc`'s settings: the pitch of its lines, the body's line box and
// the gap between two paragraphs' line boxes. An explicit `leading` or
// `spacing` argument is Typst's own measure, from one line's baseline to the
// next line's cap height, and is turned into the model's. An unset paragraph
// spacing keeps Typst's `1.2em`, measured the same way. Two values stay in
// Typst's measure for what `paragraph-layout` leaves outside the line boxes:
// `leading`, Typst's leading for this pitch (in ems unless the pitch is
// exact), which a display equation puts between its rows, and `note-gap`,
// the space between two notes' line boxes: `[design.footnotes] gap` (T115,
// C48), else what is left of the `0.5em` that Typst keeps from one note's
// last baseline to the next note's cap height once the note's line box, at
// `Footnote Text`'s size (Typst's `0.85em` without one), has taken its
// part. Needs context.
#let spacing-model(settings) = {
    let cap = cap-height((:))
    let pitch = if settings.leading == auto { settings.line-height } else {
        (multiple: (cap + settings.leading.to-absolute()) / text.size)
    }
    let exact = pitch != none and "exact" in pitch
    let height = if pitch == none { cap + 0.65em.to-absolute() }
        else if exact { pitch.exact * 1pt }
        else { pitch.multiple * text.size }
    let gap = if settings.spacing != auto {
        calc.max(0pt, settings.spacing.to-absolute() - (height - cap))
    } else if settings.paragraph-spacing != none {
        settings.paragraph-spacing * 1pt
    } else { calc.max(0pt, 1.2em.to-absolute() - (height - cap)) }
    let leading = if height <= cap { 0pt }
        else if exact { height - cap / text.size * 1em }
        else { (height - cap) / text.size * 1em }
    let note-size = style-value(
        design-style(settings.design, "Footnote Text"), "size"
    )
    let scale = if note-size == none { 0.85 }
        else { note-size * 1pt / text.size }
    let note = if exact { height - scale * cap } else { scale * (height - cap) }
    let declared = design-get(settings.design, "footnotes.gap", none)
    (
        pitch: pitch, gap: gap, leading: leading,
        note-gap: if declared != none { declared * 1pt }
            else { calc.max(0pt, 0.5em.to-absolute() - note) },
        edges: line-edges(settings.design, pitch, (:)),
    )
}

// The arguments of `footnote.entry` from the design (R13 §3.4 M12; T115,
// C48): `gap` between the separator and the first note and between two
// notes; `[design.footnotes]`'s clearance above the separator and the
// separator itself, a line of its length (a fraction of the column), width
// and colour; and `Footnote Text`'s first-line indent as the indent before
// each note's number (D32). They are written in points, as an em would
// resolve at the page's own size. A key the design leaves out keeps Typst's.
#let footnote-entry(design, gap) = {
    let opts = (gap: gap)
    let clearance = design-get(design, "footnotes.clearance", none)
    if clearance != none { opts.insert("clearance", clearance * 1pt) }
    let rule = design-get(design, "footnotes.separator", none)
    if rule != none {
        let length = rule.at("length", default: none)
        let width = rule.at("width", default: none)
        let colour = rule.at("color", default: none)
        let thickness = if width == none { 0.05em } else { width * 1pt }
        let stroke = (thickness: thickness)
        if colour != none { stroke.insert("paint", rgb(colour)) }
        opts.insert("separator", line(
            length: if length == none { 30% } else { length * 100% },
            stroke: stroke,
        ))
    }
    // An indent without a first-line indent puts the number at the edge,
    // as Word does; a design without the key keeps Typst's.
    let indent = style-value(design-style(design, "Footnote Text"), "indent")
    if type(indent) == dictionary {
        let first = indent.at("first_line", default: none)
        opts.insert("indent", if first == none { 0pt } else { first * 1pt })
    }
    opts
}

// A length in ems of the text it sits in, at that text's size, rounded half
// up to half a point as Word's half-point `w:position` and `w:sz` hold it
// (D36, D54; writer's `Raise::at`); `none` for `none`. The design JSON
// gives `(em: n)` or `(pt: n)` (design.md §3.3); a template's dictionary
// may also give a length or a number of points. A dictionary laid over the
// built-in design keeps the built-in's `em` beside a `pt` it gives, so `pt`
// wins, as an exact line height wins over a multiple. Needs context.
#let raise-at(value) = {
    if value == none { return none }
    let amount = if type(value) == dictionary {
        if "pt" in value { value.pt * 1pt } else { value.em * text.size }
    } else if type(value) == length { value.to-absolute() }
    else { value * 1pt }
    let step = writer-constants.size_step * 1pt
    calc.round(amount / step) * step
}

// A note mark's or a note number's raise above the baseline of the text it
// sits in (D36): `[design.footnotes] raise` at that text's size
// (`raise-at`); `none` without the key. Needs context.
#let note-raise(design) = raise-at(design-get(design, "footnotes.raise", none))

// The languages Typst sets right to left (D61): typst-library's `Lang::dir`,
// which writer's `LangTag::is_rtl` follows for HTML and Word. A unit test
// (l10n.rs, `the_packages_right_to_left_list_is_typsts`) keeps them equal.
#let rtl-languages = (
    "ar", "dv", "fa", "he", "ks", "pa", "ps", "sd", "ug", "ur", "yi",
)

// Whether the text in effect runs right to left: its direction where one is
// set, else its language's, as Typst resolves `auto`. Needs context.
#let right-to-left() = {
    if text.dir == auto { text.lang in rtl-languages } else { text.dir == rtl }
}

// `sides` with its `left` and `right` swapped, the other keys kept: a
// style's sides in text that runs right to left, where a style's left is
// the side its lines start at (D62), as HTML's logical properties and
// Word's `w:bidi` paragraphs read them.
#let mirrored(sides) = {
    if type(sides) != dictionary { return sides }
    let swapped = sides
    for (from, to) in (("left", "right"), ("right", "left")) {
        let _ = swapped.remove(to, default: none)
        if from in sides { swapped.insert(to, sides.at(from)) }
    }
    swapped
}

// A block without height that carries `below` as its space below. Typst
// keeps a space above a block only when a frame precedes it on the page, and
// lets two blocks' spaces meet on equal terms; this block is that frame and
// that space.
#let flow-mark(below) = block(
    above: 0pt, below: below, height: 0pt, inset: 0pt, outset: 0pt,
    stroke: none, fill: none, sticky: false,
)

// Ends a paragraph in the line-box model: the paragraph, then its spacing as
// a block's space below. Typst gives a paragraph the same weak spacing above
// and below, and any block's own spacing replaces it outright; as a block's
// space the paragraph spacing meets the next block's space above on equal
// terms, and the larger of the two holds, as in Word and HTML. A paragraph
// without spacing needs no mark: every space next to it already holds.
#let par-end(it) = {
    if it.spacing == 0pt { it } else { it + flow-mark(it.spacing) }
}

// The elements content is made of where it holds set or show rules, several
// children or only white space. Typst has no names for them.
#let styled-content = {
    set par(justify: false)
    [x]
}.func()
#let content-sequence = [].func()
#let blank-content = ([ ].func(), parbreak)

// `body` with `mark` in front of its first element. Typst drops the space
// above the first block of a page; Word and HTML keep it on the first page,
// and a block without height in front of the document keeps it there
// (design.md §6.2). The mark goes inside the set and show rules `body`
// starts with: a page rule among them would otherwise find the mark before
// it and start a new page after it. A body that opens with a page or a page
// break of its own gets no mark.
#let open-flow(mark, body) = {
    if type(body) != content { return mark + body }
    let kind = body.func()
    if kind == styled-content {
        styled-content(open-flow(mark, body.child), body.styles)
    } else if kind == content-sequence {
        let children = body.children
        let at = children.position(child => child.func() not in blank-content)
        if at == none { return mark + body }
        (
            children.slice(0, at).join()
                + open-flow(mark, children.at(at))
                + children.slice(at + 1).join()
        )
    } else if kind in (page, pagebreak) { body } else { mark + body }
}

// `top` laid over `base`, key by key: what Word's `basedOn` does for a
// style that writer bases on another one (design.md §8.7).
#let style-over(base, top) = {
    if base == none { return top }
    if top == none { return base }
    let merged = base
    for (key, value) in top {
        if value != none and value != false { merged.insert(key, value) }
    }
    merged
}

// Word reaches a weight it has no flag for by the face's own name
// ("Source Sans 3 SemiBold"). Typst files that face under its family, having
// trimmed the weight name when it loaded the font, so a trailing weight name
// becomes the family and that weight.
#let face-weights = (
    thin: 100, hairline: 100, extralight: 200, ultralight: 200, light: 300,
    regular: 400, medium: 500, semibold: 600, demibold: 600, bold: 700,
    extrabold: 800, ultrabold: 800, black: 900, heavy: 900,
)

// The family and weight Typst selects a style's face by: a role names the
// design's family for it, and the heavier of a face name's weight and the
// style's own `weight` holds.
#let style-face(design, spec) = {
    let font = style-value(spec, "font")
    let weight = style-value(spec, "weight")
    if font in ("body", "heading", "mono") {
        font = design-get(design, "fonts." + font + ".family", none)
    }
    if font != none {
        let words = font.split(" ")
        let named = face-weights.at(
            lower(words.last().replace("-", "")), default: none
        )
        if words.len() > 1 and named != none {
            font = words.slice(0, -1).join(" ")
            weight = if type(weight) == int { calc.max(weight, named) }
                else { named }
        }
    }
    (font: font, weight: weight)
}

// The `text` arguments of a style: its set keys only, so that an unset key
// keeps whatever applies around it.
#let style-text(design, spec) = {
    let opts = (:)
    let face = style-face(design, spec)
    if face.font != none { opts.insert("font", face.font) }
    if face.weight != none { opts.insert("weight", face.weight) }
    let size = style-value(spec, "size")
    if size != none { opts.insert("size", size * 1pt) }
    let colour = style-value(spec, "color")
    if colour != none { opts.insert("fill", rgb(colour)) }
    let italic = style-value(spec, "italic")
    if italic != none {
        opts.insert("style", if italic { "italic" } else { "normal" })
    }
    let tracking = style-value(spec, "letter_spacing")
    if tracking != none { opts.insert("tracking", tracking * 1pt) }
    opts
}

// `body` in a style's letter case: "upper" or "smallcaps", else as it is.
#let letter-case(case, body) = {
    if case == "upper" { upper(body) }
    else if case == "smallcaps" { smallcaps(body) }
    else { body }
}

// A style's indents, border, fill and padding as a block's `inset`,
// `stroke`, `fill` and `outset` (design.md §8.3), laid out as HTML's box
// (D26): the indent, then the border's width, then its gap to the text,
// which is the padding on a side without a gap or a border. Typst centres a
// stroke on the block's edge, which a negative outset moves in by the
// indent and half the width; the fill stays inside the indent with it. An
// unset border colour is the text's. In text that runs right to left the
// style's left and right sides swap (D62, `mirrored`). Needs context.
#let style-box(spec) = {
    let sides = ("top", "right", "bottom", "left")
    let length(lengths, side) = {
        let value = if lengths == none { none }
            else { lengths.at(side, default: none) }
        if value == none { none } else { value * 1pt }
    }
    let flip = right-to-left()
    let padding = style-value(spec, "padding")
    let indent = style-value(spec, "indent")
    if flip {
        padding = mirrored(padding)
        indent = mirrored(indent)
    }
    let border = style-value(spec, "border")
    let bordered = ()
    let line = none
    let width = 0pt
    let gap = none
    if border != none {
        let colour = border.at("color", default: none)
        width = length(border, "width")
        if width == none { width = writer-constants.border_width * 1pt }
        line = width + if colour == none { text.fill } else { rgb(colour) }
        gap = length(border, "gap")
        let side = border.at("side", default: "all")
        if flip and side in ("left", "right") {
            side = if side == "left" { "right" } else { "left" }
        }
        bordered = if side == "all" { sides } else { (side,) }
    }
    let inset = (:)
    let outset = (:)
    let stroke = (:)
    for side in sides {
        let outer = if side in ("left", "right") { length(indent, side) }
        let outer = if outer == none { 0pt } else { outer }
        let inner = length(padding, side)
        if side in bordered {
            stroke.insert(side, line)
            if gap != none { inner = gap }
            if inner == none { inner = 0pt }
            inset.insert(side, outer + width + inner)
            outset.insert(side, -(outer + width / 2))
        } else {
            if inner != none or outer != 0pt {
                inset.insert(side, outer + if inner == none { 0pt } else { inner })
            }
            if outer != 0pt { outset.insert(side, -outer) }
        }
    }
    let result = (:)
    if inset.len() > 0 { result.insert("inset", inset) }
    if stroke.len() > 0 { result.insert("stroke", stroke) }
    let fill = style-value(spec, "fill")
    if fill != none { result.insert("fill", rgb(fill)) }
    if outset.len() > 0 { result.insert("outset", outset) }
    result
}

// A block that a style keeps together (C71): whole when it fits on a page,
// so that it moves to the next page whole, and breaking when it is taller
// than a page, so that none of it runs past the page's bottom. `args` are
// the block's arguments: its spaces and its stickiness stay on an outer
// block, which the blocks around it see; the inner one holds the rest.
#let kept-block(args, body) = {
    let spaces = ("above", "below", "sticky")
    let outer = args.pairs()
        .filter(((key, _)) => key in spaces)
        .to-dict()
    let inner = args.pairs()
        .filter(((key, _)) => key not in (..spaces, "breakable"))
        .to-dict()
    block(width: 100%, breakable: true, ..outer, layout(size => {
        let height = measure(block(..inner, width: size.width, body)).height
        block(
            ..inner, above: 0pt, below: 0pt,
            breakable: height > size.height, body,
        )
    }))
}

// What a style sets on the element it styles, as the arguments of
// `apply-rules`' show-set rules (design.md §8.7). A style that sets its own
// `line_height` or font gets its own line box; `pitch` is the pitch it
// inherits otherwise. The spaces are plain block spacing between line boxes,
// so the larger of two adjacent spaces holds. A first-line indent indents
// every paragraph's first line, the first after a heading too, as Word's
// and HTML's do; a hanging indent every line but the first (T115, C47).
// Needs context.
#let style-rules(design, spec, pitch) = {
    let face = style-text(design, spec)
    let own = style-value(spec, "line_height")
    let edges = if own != none { line-edges(design, own, face) }
        else if "font" in face { line-edges(design, pitch, face) }
        else { (:) }
    let align = style-value(spec, "align")
    let par = (:)
    if align != none { par.insert("justify", align == "justify") }
    let indent = style-value(spec, "indent")
    if type(indent) == dictionary {
        let first = indent.at("first_line", default: none)
        let hanging = indent.at("hanging", default: none)
        if first != none {
            par.insert("first-line-indent", (amount: first * 1pt, all: true))
        }
        if hanging != none { par.insert("hanging-indent", hanging * 1pt) }
    }
    let block = (:)
    let before = style-value(spec, "space_before")
    let after = style-value(spec, "space_after")
    if before != none { block.insert("above", before * 1pt) }
    if after != none { block.insert("below", after * 1pt) }
    if style-value(spec, "keep_with_next") == true {
        block.insert("sticky", true)
    }
    if style-value(spec, "keep_together") == true {
        block.insert("breakable", false)
    }
    (
        text: (: ..face, ..edges), par: par,
        block: (: ..block, ..style-box(spec)), case: style-value(spec, "case"),
        // A style's left is the side its lines start at, its right where
        // they end, in either direction (D62).
        align: if align in ("left", "center", "right") {
            ((left: start, center: center, right: end).at(align),)
        } else { () },
    )
}

// Marks the contents title: `show outline: set heading(supplement: ..)`
// makes it the one heading `heading.where(supplement: ..)` selects.
#let contents-title = [writer-contents-title]

// The show-set targets of the vocabulary styles (design.md §8.7), outermost
// first: a later entry wins over an earlier one key by key, the way Word's
// `Heading 1 Unlisted` is based on `heading 1`. `pitch` is the
// document's. Needs context.
#let vocabulary(design, pitch) = {
    let style(name) = design-style(design, name)
    let entry(target, spec) = (
        target: target, ..style-rules(design, spec, pitch)
    )
    let inline(target, spec) = (..entry(target, spec), block: (:))
    // An outline entry's indent is the outline's (`toc-indent`): Typst
    // gives the entry's block an inset of its own.
    let listed(target, spec) = {
        let rules = entry(target, spec)
        let block = rules.block
        let _ = block.remove("inset", default: none)
        let _ = block.remove("outset", default: none)
        (..rules, block: block)
    }
    // Typst's headings are sticky of their own: a level's style decides,
    // both ways, as HTML's `break-after` and Word's `keepNext` follow it
    // (D44). An unlisted level keeps its level's unless it keeps too.
    let kept(target, spec) = {
        let rules = entry(target, spec)
        let sticky = style-value(spec, "keep_with_next") == true
        (..rules, block: (..rules.block, sticky: sticky))
    }
    let levels = range(1, 7)
    (
        ..levels.map(level => kept(
            heading.where(level: level), style("Heading " + str(level))
        )),
        ..levels.map(level => entry(
            heading.where(level: level, outlined: false),
            style("Heading " + str(level) + " Unlisted")
        )),
        // Word bases `TOC Heading` on `heading 1`. The title is an unlisted
        // level-1 heading as well, so `Heading 1` is laid over that style
        // again before `TOC Heading`.
        entry(
            heading.where(supplement: contents-title),
            style-over(style("Heading 1"), style("TOC Heading"))
        ),
        ..levels.map(level => listed(
            outline.entry.where(level: level), style("toc " + str(level))
        )),
        inline(figure.caption, style("Caption")),
        inline(figure.caption.where(kind: table), style("Table Caption")),
        inline(figure.caption.where(kind: image), style("Image Caption")),
        inline(table.cell, style("Compact")),
    ).filter(rules => (
        rules.text.len() + rules.par.len() + rules.block.len()
            + rules.align.len() > 0 or rules.case != none
    ))
}

// The left indent of `toc N`, or `none`.
#let toc-left(design, level) = {
    let indent = style-value(design-style(design, "toc " + str(level)), "indent")
    if indent == none { none } else { indent.at("left", default: none) }
}

// The outline's `indent` when the design indents a contents level: the
// entries at nesting `depth` (0 for level 1) take `toc N`'s left indent,
// from the contents' edge as in Word, or Typst's `1.2em` per level where
// the design sets none. `auto`, Typst's own, otherwise.
#let toc-indent(design) = {
    if range(1, 7).all(level => toc-left(design, level) == none) { return auto }
    depth => {
        let left = toc-left(design, depth + 1)
        if left == none { depth * 1.2em } else { left * 1pt }
    }
}

// Table cells take `Compact`'s spaces as their inset above and below the
// cell's line box, as Word's rows do. A space the style leaves unset keeps
// the look of Typst's `5pt` around the capitals. Needs context.
#let cell-inset(design, pitch) = {
    let spec = design-style(design, "Compact")
    let own = style-value(spec, "line_height")
    let trim = line-trim(
        design, if own == none { pitch } else { own }, style-text(design, spec)
    )
    let before = style-value(spec, "space_before")
    let after = style-value(spec, "space_after")
    (inset: (
        top: if before != none { before * 1pt }
            else { calc.max(0pt, 5pt - trim.top) },
        bottom: if after != none { after * 1pt }
            else { calc.max(0pt, 5pt - trim.bottom) },
    ))
}

// An empty table cell holds one line box inside its inset, as in Word, where
// every cell holds a paragraph: a row of empty cells is as tall as a row of
// text. `it` is the cell, whose inset is one length or one per side.
#let empty-cell(it) = {
    let inset = it.inset
    if type(inset) == dictionary { pad(..inset, sym.zws) }
    else if inset == auto { sym.zws }
    else { pad(rest: inset, sym.zws) }
}

// `[design.table]` as Typst values (R13 §3.4 M10): the outer and header
// rules' widths, their colour (the text's where unset), the cells' x inset
// (Typst's `5pt` where unset), the head rows' weight and fill, and the
// width, "full" or "content". A rule the design leaves unset is not drawn.
// Needs context.
#let table-spec(design) = {
    let get(key) = design-get(design, "table." + key, none)
    let rules = get("rules")
    let rule(key) = {
        let width = if type(rules) == dictionary {
            rules.at(key, default: none)
        }
        if width == none { 0pt } else { width * 1pt }
    }
    let colour = get("rule_color")
    let inset = get("inset_x")
    let fill = get("header_fill")
    (
        outer: rule("outer"), header: rule("header"),
        colour: if colour == none { text.fill } else { rgb(colour) },
        x: if inset == none { 5pt } else { inset * 1pt },
        weight: get("header_weight"),
        fill: if fill == none { none } else { rgb(fill) },
        width: get("width"),
    )
}

// The grid slots a table child takes: a cell's columns times its rows, none
// for a line.
#let table-slots(child) = {
    let func = child.func()
    if func in (table.hline, table.vline) { 0 }
    else if func == table.cell {
        child.at("colspan", default: 1) * child.at("rowspan", default: 1)
    } else { 1 }
}

// The cells of a table's `children` in grid order, each with whether it is
// one of the header's.
#let table-cells(children) = {
    let cells = ()
    for child in children {
        let func = child.func()
        if func in (table.header, table.footer) {
            for cell in child.children {
                cells.push((cell: cell, head: func == table.header))
            }
        } else { cells.push((cell: child, head: false)) }
    }
    cells.filter(entry => table-slots(entry.cell) > 0)
}

// The widest line of each of `count` columns (D30): each cell's body
// measured unbroken, bold in the header, plus `inset` (the cell's left and
// right insets together). A cell spanning columns is measured after the
// single cells, narrowest span first: where the columns it covers hold less
// than its line, each of them grows by an even share of the rest, as CSS's
// automatic table layout widens them, so that no column only spans cover is
// left without a share. Needs context.
#let column-widths(cells, count, inset, weight) = {
    let widths = (0pt,) * count
    let spanning = ()
    let taken = (:)
    let (row, column) = (0, 0)
    for entry in cells {
        let cell = entry.cell
        let spans = cell.func() == table.cell
        let colspan = if spans { cell.at("colspan", default: 1) } else { 1 }
        let rowspan = if spans { cell.at("rowspan", default: 1) } else { 1 }
        while taken.at(str(row) + "," + str(column), default: false) {
            column += 1
            if column >= count {
                column = 0
                row += 1
            }
        }
        for down in range(rowspan) {
            for across in range(colspan) {
                taken.insert(str(row + down) + "," + str(column + across), true)
            }
        }
        if column < count {
            let body = if spans { cell.body } else { cell }
            if entry.head and weight != none {
                body = text(weight: weight, body)
            }
            let width = measure(body).width + inset
            let end = calc.min(column + colspan, count)
            if end - column == 1 {
                widths.at(column) = calc.max(widths.at(column), width)
            } else { spanning.push((column, end, width)) }
        }
        column += colspan
        if column >= count {
            column = 0
            row += 1
        }
    }
    let narrow-first = spanning.sorted(key: span => span.at(1) - span.at(0))
    for (start, end, width) in narrow-first {
        let held = widths.slice(start, end).sum()
        if width > held {
            let share = (width - held) / (end - start)
            for column in range(start, end) {
                widths.at(column) += share
            }
        }
    }
    widths
}

// A full-width table's columns (D30): the source's widths kept, and the
// columns without one sharing the rest of `width` in proportion to their
// widest lines, as CSS's automatic table layout shares it when the content
// fits; Typst's own `auto` columns where it does not, or where a track is
// neither `auto` nor a relative length. Needs context.
#let full-columns(tracks, widths, width) = {
    if tracks.any(track => type(track) not in (
        type(auto), length, ratio, relative
    )) { return tracks }
    let given = tracks.filter(track => track != auto).map(track => {
        if type(track) == length { track.to-absolute() }
        else if type(track) == ratio { track * width }
        else { track.length.to-absolute() + track.ratio * width }
    }).sum(default: 0pt)
    let content = tracks.zip(widths)
        .filter(((track, _)) => track == auto)
        .map(((_, measured)) => measured)
        .sum(default: 0pt)
    if content == 0pt or content > width - given { return tracks }
    tracks.zip(widths).map(((track, measured)) => {
        if track == auto { measured / content * 1fr } else { track }
    })
}

// A table in the design's look (R13 §3.4 M10; C35): no grid, three rules
// in the rules' colour (the outer width above the first row and under the
// last, the header width under the head rows), every head row in the
// header's weight and fill, cells with `Compact`'s spaces above and below
// their line box (`cell-inset`) and the x inset beside it. A rule counts in
// the row pitch, as Word's borders do: each rule's halves join the insets of
// the rows on either side, and the outer rules' outer halves the inset of
// the block around the table (`writer-table`), so that a space around the
// table reaches the rule's ink. A body row keeps the header rule's lower
// half above its line box and gives it up below it, so that a row under a
// header repeated on a new page has it too. A full-width table's columns
// without a width share the width by their content (D30). `counts` holds the
// head, body and foot rows; `named` and `children` are `table`'s arguments.
// Needs context.
#let table-look(design, pitch, counts, named, children) = {
    let spec = table-spec(design)
    let pad = cell-inset(design, pitch).inset
    let columns = named.remove("columns", default: auto)
    let tracks = if type(columns) == int { (auto,) * columns }
        else if type(columns) == array { columns }
        else { (columns,) }
    let count = calc.max(1, tracks.len())
    let cells = table-cells(children)
    let rows-of(head) = calc.ceil(
        cells.filter(entry => entry.head == head)
            .map(entry => table-slots(entry.cell)).sum(default: 0) / count
    )
    let head = counts.at(0)
    if head == auto { head = rows-of(true) }
    let rest = counts.slice(1)
    let rows = head + if rest.contains(auto) { rows-of(false) }
        else { rest.sum() }
    let ruled = head > 0 and rows > head
    let outer = spec.outer / 2
    let header = if ruled { spec.header / 2 } else { 0pt }
    let inset(x, y) = (
        left: spec.x, right: spec.x,
        top: pad.top + (if y == 0 { outer } else { 0pt })
            + (if ruled and y >= head { header } else { 0pt }),
        bottom: pad.bottom + (if y == rows - 1 { outer } else { 0pt })
            + (
                if not ruled { 0pt }
                else if y == head - 1 { header }
                else if y >= head and y < rows - 1 { -header }
                else { 0pt }
            ),
    )
    let line(width) = if width > 0pt { width + spec.colour } else { none }
    let lines = if rows == 0 { () } else {
        (
            table.hline(y: 0, stroke: line(spec.outer)),
            ..if ruled {
                (table.hline(y: head, stroke: line(spec.header)),)
            },
            table.hline(y: rows, stroke: line(spec.outer)),
        )
    }
    let heads = children.filter(child => child.func() == table.header)
    let others = children.filter(child => child.func() != table.header)
    let weight = spec.weight
    let shown(tracks) = {
        show table.cell: it => {
            set text(weight: weight) if weight != none and it.y < head
            it
        }
        // A template's own arguments win over the design's.
        table(
            stroke: none, inset: inset,
            ..if spec.fill != none {
                (fill: (_, y) => if y < head { spec.fill })
            },
            ..named, columns: tracks, ..heads, ..lines, ..others
        )
    }
    let body = if spec.width == "full" and tracks.contains(auto) {
        let widths = column-widths(cells, count, 2 * spec.x, weight)
        std.layout(region => shown(full-columns(tracks, widths, region.width)))
    } else { shown(tracks) }
    // The spaces around the table are its label's (`block-layout`); the
    // blocks inside it keep the spaces around it.
    let above = block.above
    let below = block.below
    [#block(width: 100%, inset: (top: outer, bottom: outer), {
        set block(above: above, below: below)
        body
    })<writer-table>]
}

// A caption's label, "Figure 1:", in `weight` (`[design.caption]`), the
// separator's trailing space after it, then the caption's text. An empty
// caption is the label alone, as writer writes a numbered figure without a
// caption. `number` is the figure's own, read at the figure (`figure-layout`):
// a sub-figure group's caption follows its sub-figures, which step the same
// counter, so the caption's own context would read theirs. `it` is the
// caption.
#let caption-label(weight, number, it) = {
    if it.numbering == none or it.supplement == none { return it }
    let empty = it.body == []
    let separator = if empty { "" }
        else if it.separator.has("text") { it.separator.text }
        else { none }
    let head = if separator == none { it.separator }
        else { separator.trim(" ", at: end) }
    let tail = if separator == none { "" }
        else { separator.slice(head.len()) }
    let label = [#it.supplement#sym.space.nobreak#number#head]
    if weight != none { label = text(weight: weight, label) }
    let shown = if empty { label } else { [#label#tail#it.body] }
    // D45: a caption above a table or a listing stays with it, which
    // breaks across pages; the gap under the caption is the figure's.
    if it.kind in (table, raw) {
        block(width: 100%, sticky: true, above: 0pt, below: 0pt, shown)
    } else { shown }
}

// The space above a figure of `kind` whose caption stands above its body, a
// table's (Table Caption over Caption) or a listing's (Caption), where the
// caption's space before is larger than Figure's, else `none` (C97). It
// meets the block before the figure as any block's space does, so the
// larger of the two holds, as HTML's margins collapse through
// `figure.figure` and Word floors the caption's space before with Figure's.
#let caption-top-space(design, kind) = {
    let caption = design-style(design, "Caption")
    let spec = if kind == table {
        style-over(caption, design-style(design, "Table Caption"))
    } else if kind == raw { caption } else { return none }
    let own = style-value(spec, "space_before")
    let figure = style-value(design-style(design, "Figure"), "space_before")
    if own == none or (figure != none and own <= figure) { none }
    else { own * 1pt }
}

// The space below an image figure or a sub-figure group whose caption stands
// below its body, where the caption's space after (Image Caption over
// Caption) is larger than Figure's, else `none` (C105): the mirror of
// `caption-top-space`.
#let caption-bottom-space(design) = {
    let spec = style-over(
        design-style(design, "Caption"), design-style(design, "Image Caption")
    )
    let own = style-value(spec, "space_after")
    let figure = style-value(design-style(design, "Figure"), "space_after")
    if own == none or (figure != none and own <= figure) { none }
    else { own * 1pt }
}

// The figures' spaces and captions (design.md §8.7; R13 §3.3). `Figure`
// holds the space around every figure block, so that the larger of it and
// a neighbouring paragraph's spacing holds; the gap between a figure's body
// and its caption is the caption's: Image Caption's space before, Table
// Caption's space after, and Caption's space after above a listing. A
// caption spans the column, so that its alignment is the column's.
#let figure-layout(design, body) = {
    let style(name) = design-style(design, name)
    // The set keys among `keys`, each a style key and the argument it is.
    let lengths(spec, keys) = {
        let found = (:)
        for (key, argument) in keys {
            let value = style-value(spec, key)
            if value != none { found.insert(argument, value * 1pt) }
        }
        found
    }
    let caption = style("Caption")
    let image = style-over(caption, style("Image Caption"))
    let table = style-over(caption, style("Table Caption"))
    let weight = design-get(design, "caption.label_weight", none)
    show figure: set block(..lengths(
        style("Figure"),
        (("space_before", "above"), ("space_after", "below")),
    ))
    show figure.where(kind: std.image): set figure(
        ..lengths(image, (("space_before", "gap"),))
    )
    show figure.where(kind: std.table): set figure(
        ..lengths(table, (("space_after", "gap"),))
    )
    show figure.where(kind: raw): set figure(
        ..lengths(caption, (("space_after", "gap"),))
    )
    show figure.caption: set block(width: 100%)
    // D45: a table or a listing figure breaks across pages as its body
    // does, its caption above kept with the body (`caption-label`).
    show figure.where(kind: std.table): set block(breakable: true)
    show figure.where(kind: raw): set block(breakable: true)
    // Each figure styles its own caption with its own number; a nested
    // figure's rule is the innermost for its caption.
    show figure: it => {
        if it.numbering == none or it.caption == none { return it }
        context {
            let number = std.numbering(
                it.numbering, ..it.counter.at(it.location())
            )
            show figure.caption: caption-label.with(weight, number)
            it
        }
    }
    // C97: a caption above its figure's body brings its space before to the
    // figure's (`caption-top-space`). A figure without a caption, or with
    // its caption moved below the body, keeps its own.
    let tops = (std.table, raw).filter(kind => {
        caption-top-space(design, kind) != none
    })
    // An image's caption below its body brings its space after down to the
    // figure's in the same way (`caption-bottom-space`, C105).
    let image-below = caption-bottom-space(design)
    if tops.len() == 0 and image-below == none { body } else {
        show figure: it => {
            if it.caption == none { return it }
            let position = figure.caption.position
            if position == top and it.kind in tops {
                set block(above: caption-top-space(design, it.kind))
                it
            } else if (
                position == bottom and it.kind == std.image
                and image-below != none
            ) {
                set block(below: image-below)
                it
            } else { it }
        }
        body
    }
}

#let apply-rules(entries, body) = {
    if entries.len() == 0 { return body }
    let rules = entries.first()
    show rules.target: set text(..rules.text)
    show rules.target: set par(..rules.par)
    show rules.target: set block(..rules.block)
    show rules.target: set align(..rules.align)
    if rules.case != none {
        show rules.target: it => letter-case(rules.case, it)
        apply-rules(entries.slice(1), body)
    } else { apply-rules(entries.slice(1), body) }
}

// Applies the design's vocabulary styles to `body` as show-set rules, so a
// rule that a template adds after `show: writer-doc.with(..)` still wins key
// by key. `pitch` is the document's. Needs context.
#let vocabulary-layout(design, pitch, body) = {
    let entries = vocabulary(design, pitch)
    set table(..cell-inset(design, pitch))
    set outline(indent: toc-indent(design))
    show: figure-layout.with(design)
    if entries.any(rules => (
        rules.target == heading.where(supplement: contents-title)
    )) {
        show outline: set heading(supplement: contents-title)
        apply-rules(entries, body)
    } else { apply-rules(entries, body) }
}

// A style's keys as Typst values (see `design-tokens`): lengths, a colour and
// the family and weight of its face, `none` for an unset key, and under `text`
// the arguments of `text(..)` that set its face. Every key is unset for `none`.
#let typed-style(design, spec) = {
    let points(key) = {
        let number = style-value(spec, key)
        if number == none { none } else { number * 1pt }
    }
    let pitch = style-value(spec, "line_height")
    let hex = style-value(spec, "color")
    (
        ..style-face(design, spec),
        size: points("size"),
        line_height: if pitch != none and "exact" in pitch {
            (exact: pitch.exact * 1pt)
        } else { pitch },
        color: if hex == none { none } else { rgb(hex) },
        italic: style-value(spec, "italic"),
        align: style-value(spec, "align"),
        space_before: points("space_before"),
        space_after: points("space_after"),
        keep_together: style-value(spec, "keep_together") == true,
        keep_with_next: style-value(spec, "keep_with_next") == true,
        text: style-text(design, spec),
    )
}

// The design as Typst values, for a template's own rules: lengths, colours
// and font families instead of the JSON's numbers and strings, under the
// JSON's key names, `none` for an unset key. Takes `writer-doc`'s arguments,
// so a template passes its own on (`design-tokens(..args)`) and gets the
// design `writer-doc` applies: the `design:` argument, else the input.
#let design-tokens(design: auto, ..rest) = {
    let design = design-value(design)
    let value(key) = design-get(design, key, none)
    let length(key) = {
        let number = value(key)
        if number == none { none } else { number * 1pt }
    }
    let colour(key) = {
        let hex = value(key)
        if hex == none { none } else { rgb(hex) }
    }
    let pitch = value("text.line_height")
    let styles = (:)
    for (name, spec) in design-get(design, "styles", (:)) {
        styles.insert(name, typed-style(design, spec))
    }
    (
        declared: design.len() > 0,
        fonts: (
            body: value("fonts.body.family"),
            heading: value("fonts.heading.family"),
            mono: value("fonts.mono.family"),
        ),
        text: (
            size: length("text.size"),
            line_height: if pitch != none and "exact" in pitch {
                (exact: pitch.exact * 1pt)
            } else { pitch },
            paragraph_spacing: length("text.paragraph_spacing"),
            justify: value("text.justify"),
        ),
        colors: (
            text: colour("colors.text"), accent: colour("colors.accent"),
            muted: colour("colors.muted"), link: colour("colors.link"),
            background: colour("colors.background"),
            border: colour("colors.border"), code_bg: colour("colors.code_bg"),
            highlight: colour("colors.highlight"),
            error: colour("colors.error"),
            callout: (
                note: colour("colors.callout.note"),
                tip: colour("colors.callout.tip"),
                important: colour("colors.callout.important"),
                warning: colour("colors.callout.warning"),
                caution: colour("colors.callout.caution"),
                other: colour("colors.callout.other"),
            ),
        ),
        links: (
            underline: value("links.underline"),
            print_url: value("links.print_url"),
        ),
        lists: (
            tight_spacing: length("lists.tight_spacing"),
            indent: length("lists.indent"),
            marker_gap: length("lists.marker_gap"),
            bullets: value("lists.bullets"),
        ),
        page: (
            paper: value("page.paper"),
            margin: (
                top: length("page.margin.top"),
                right: length("page.margin.right"),
                bottom: length("page.margin.bottom"),
                left: length("page.margin.left"),
            ),
            header_offset: length("page.header_offset"),
            footer_offset: length("page.footer_offset"),
        ),
        styles: styles,
    )
}

// The style of this name out of `design-tokens`' result, compared by
// normalised key. A style the design does not declare has every key unset, so
// `text(..style-tokens(theme, "Title").text, ..)` is then plain text.
#let style-tokens(tokens, name) = {
    let wanted = style-key(name)
    for (declared, style) in tokens.styles {
        if style-key(declared) == wanted { return style }
    }
    typed-style((:), none)
}
