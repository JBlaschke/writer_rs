#import "design.typ": *

// Keep these writer-only words in sync with assets/l10n/*.toml.
#let writer-terms = (
    en: (
        abstract: "Abstract", note: "Note", tip: "Tip",
        important: "Important", warning: "Warning", caution: "Caution",
    ),
)

#let localized-term(words, key, lang, region: none) = {
    let codes = if region == none { (lang, "en") }
        else { (lang + "-" + upper(region), lang, "en") }
    for code in codes {
        let terms = words.at(code, default: (:))
        if key in terms { return terms.at(key) }
    }
    upper(key.slice(0, count: 1)) + key.slice(1)
}

#let writer-term(key) = context localized-term(
    writer-terms, key, text.lang, region: text.region
)

// A callout (R13 §4.3, D26; T113): a left border `[design.callout]
// border_width` wide in the design's `colors.callout` of its kind (`other`
// for a kind writer does not name, T111), the callout's `padding` inside it,
// laid out as D26's border box (`style-box`: the text the border's width and
// the left padding in), a fill of `fill` (a tint of the kind colour over the
// page background, `colors.background`, white when unset; none at 0) and
// `radius`. The title is a block in `Callout Title`'s style (C24: the
// heading font, bold, the text colour, 0.4em above the body), kept with the
// body; the box takes `Callout`'s spaces (1.5em above and below, the larger
// of it and a neighbour's space holding), and the marks around it let a list
// item that starts or ends with it carry them out of the item
// (`block-layout`, C22). The box breaks across pages, its border continuing.
// A design without `[design.callout]` keeps the earlier box.
#let callout(kind: "note", title: auto, body) = {
    let shown = context {
        let design = design-state.get()
        if design == none { design = writer-design }
        let kinds = ("note", "tip", "important", "warning", "caution")
        let accent = design-colour(
            "colors.callout." + if kind in kinds { kind } else { "other" }
        )
        let caption = if title == auto { writer-term(kind) } else { title }
        let titled = caption != none and caption != []
        let spec = applied-design("callout")
        if spec == none {
            // The bar on the side the lines start at (D62).
            let side = if right-to-left() { "right" } else { "left" }
            return block(
                breakable: true, width: 100%, inset: 0.8em,
                fill: accent.lighten(94%),
                stroke: ((side): 2pt + accent), radius: 2pt,
            )[
                #if titled {
                    strong(text(fill: accent, caption))
                    parbreak()
                }
                #body
            ]
        }
        let padding = spec.at("padding", default: none)
        let tint = spec.at("fill", default: none)
        // The tint is over the page, as Word mixes over colors.background
        // and HTML over the page behind a transparent mix.
        let page = design-colour("colors.background")
        let radius = spec.at("radius", default: none)
        let edge = spec.at("border_width", default: none)
        let pitch = inherited-pitch()
        let outer = style-rules(design, design-style(design, "Callout"), pitch)
        let head = style-rules(
            design, design-style(design, "Callout Title"), pitch
        )
        let frame = style-box((
            padding: padding,
            border: if edge != none and edge > 0 {
                (
                    side: "left", width: edge, color: accent.to-hex(),
                    gap: if padding == none { none }
                        else { padding.at("left", default: none) },
                )
            },
            fill: if tint != none and tint > 0 {
                color.mix(
                    (accent, tint * 100%),
                    (
                        if page == none { white } else { page },
                        100% - tint * 100%,
                    ),
                    space: rgb,
                ).to-hex()
            },
        ))
        let spaces = outer.block.pairs()
            .filter(((key, _)) => key in ("above", "below", "sticky"))
            .to-dict()
        // D46: the top and bottom padding are spacing in the box, as in a
        // code box, so that a box split across pages is sliced, with no
        // padding at the break, as in HTML.
        let inset = frame.remove("inset", default: (:))
        let top = inset.remove("top", default: 0pt)
        let bottom = inset.remove("bottom", default: 0pt)
        let args = (
            breakable: true, width: 100%, ..spaces, ..frame,
            ..if inset.len() > 0 { (inset: inset) },
            ..if radius != none and radius > 0 { (radius: radius * 1pt) },
        )
        let content = {
            v(top, weak: false)
            set text(..outer.text)
            set par(..outer.par)
            if titled {
                block(width: 100%, sticky: true, ..head.block, {
                    set text(..head.text)
                    set par(..head.par)
                    letter-case(head.case, caption)
                })
            }
            body
            v(bottom, weak: false)
        }
        // C71: `Callout`'s keep_together keeps the whole box on one page.
        if outer.block.at("breakable", default: true) { block(..args, content) }
        else { kept-block(args, content) }
    }
    [#metadata((writer-above: "Callout"))#shown#metadata((writer-below: "Callout"))]
}
