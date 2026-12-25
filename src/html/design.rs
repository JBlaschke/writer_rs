//! CSS generated from the shared design, around the theme's own entries.

use std::fmt::Write as _;
use std::path::Path;

use typst::text::{FontInfo, FontStyle};

use super::styles::Targets;
use super::webfonts;
use crate::assets::emit::{Emitter, OutputMode};
use crate::assets::natural_size::{NaturalSize, Sizing, design_image_size};
use crate::assets::registry::AssetRegistry;
use crate::config::HtmlFonts;
use crate::design::{
    Align, BorderSide, CONSTANTS, Callouts, Case, Code, Color, Design, Fit,
    FontRef, Footnotes, Furniture, Indent, Line, LineHeight, Pt, Raise, Style,
    TableWidth, Tables, defaults, metrics, normalise_style_key,
};
use crate::error::{Error, Result};

/// Font faces and CSS tokens, before the theme's entries: a baseline the
/// theme's own CSS may refine (design.md §5.2). `fonts` says whether the
/// families writer ships (Libertinus Serif, its semibold faces where weight
/// 600 applies to text set in it, T117, and DejaVu Sans Mono where `code`
/// says the page has code, R13 D27) come with their files.
pub fn tokens_css(
    design: &Design, targets: &mut Targets<'_>, fonts: HtmlFonts, code: bool,
) -> Result<String> {
    if !design.declared {
        return Ok(String::new());
    }
    let mut css = String::from("/* design: tokens */\n");
    let mut served = Vec::new();
    for font in [&design.fonts.body, &design.fonts.heading, &design.fonts.mono]
        .into_iter()
        .flatten()
    {
        if font.files.is_empty() {
            let family = font.family.to_lowercase();
            // DejaVu Sans Mono only where there is code (R13 D27).
            let wanted = webfonts::family(&font.family)
                .is_some_and(|served| code || !served.code_only);
            if fonts == HtmlFonts::Embed && wanted && !served.contains(&family)
            {
                let semibold = semibold(design, &font.family);
                web_font_faces(&mut css, &font.family, semibold, targets)?;
                served.push(family);
            }
            continue;
        }
        font_file_faces(&mut css, &font.family, &font.files, targets)?;
    }
    let units = Units::of(design);
    let mut tokens = Vec::new();
    for (font, property, fallback) in [
        (&design.fonts.body, "--w-font-body", "system-ui,sans-serif"),
        (&design.fonts.heading, "--w-font-heading", "system-ui,sans-serif"),
        (&design.fonts.mono, "--w-font-mono", "ui-monospace,monospace"),
    ] {
        if let Some(font) = font {
            // A family writer serves names its own fallback: Libertinus
            // Serif's is a serif.
            let fallback = webfonts::family(&font.family)
                .map_or(fallback, |served| served.fallback);
            tokens.push(format!(
                "{property}:{},{fallback}",
                css_string(&font.family)
            ));
        }
    }
    // The root element has `text.size` (the screen scale's on screen), so
    // the body text is one rem.
    if design.text.size.is_some() {
        tokens.push("--w-font-size:1rem".into());
    }
    if let Some(height) = design.text.line_height {
        tokens.push(format!("--w-line-height:{}", units.line_height(height)));
    }
    if let Some(measure) = design.text.measure {
        tokens.push(format!("--w-measure:{}", units.len(measure)));
    }
    tokens.extend(color_tokens(design));
    if !tokens.is_empty() {
        let _ = writeln!(css, ":root{{{}}}", tokens.join(";"));
    }
    Ok(css)
}

/// `@font-face` rules for a design font's declared `files`, one per face
/// each file holds, with the files registered as assets, or their document
/// asset URLs in serve mode. HTML's MathML font uses it too (R13 D28).
pub(crate) fn font_file_faces(
    css: &mut String, family: &str, files: &[std::path::PathBuf],
    targets: &mut Targets<'_>,
) -> Result<()> {
    for file in files {
        let bytes = std::fs::read(file)?;
        let url = file_url(file, targets)?;
        let format = match file.extension().and_then(|ext| ext.to_str()) {
            Some(ext) if ext.eq_ignore_ascii_case("ttf") => "truetype",
            Some(ext) if ext.eq_ignore_ascii_case("otf") => "opentype",
            Some(ext) if ext.eq_ignore_ascii_case("woff") => "woff",
            Some(ext) if ext.eq_ignore_ascii_case("woff2") => "woff2",
            _ => "",
        };
        let faces: Vec<_> = FontInfo::iter(&bytes).collect();
        for face in
            faces.iter().map(Some).chain(faces.is_empty().then_some(None))
        {
            let _ = write!(
                css,
                "@font-face{{font-family:{};src:url({})",
                css_string(family),
                url,
            );
            if !format.is_empty() {
                let _ = write!(css, " format(\"{format}\")");
            }
            css.push(';');
            if let Some(face) = face {
                let style = match face.variant.style {
                    FontStyle::Normal => "normal",
                    FontStyle::Italic => "italic",
                    FontStyle::Oblique => "oblique",
                };
                let _ = write!(
                    css,
                    "font-weight:{};font-style:{style};",
                    face.variant.weight.to_number(),
                );
            }
            css.push_str("font-display:swap}\n");
        }
    }
    Ok(())
}

/// Whether weight 600 applies to text set in `family`, which a browser sets
/// in a semibold face where the family has one, as Typst does, and in the
/// bold otherwise (T117, C79): a style whose `font` (or whose role's font)
/// is `family`, a style with no `font` counting for the body's and the
/// heading's family, which it may inherit; the title block's name, the
/// caption label or the table head in their style's family, else the
/// body's; a header or footer line in its slot's.
fn semibold(design: &Design, family: &str) -> bool {
    let semibold = |weight: Option<crate::design::Weight>| {
        weight.is_some_and(|weight| weight.0 == 600)
    };
    let ours = |name: Option<&str>| {
        name.is_some_and(|name| name.trim().eq_ignore_ascii_case(family))
    };
    let body = design.fonts.body.as_ref().map(|font| font.family.as_str());
    let heading =
        design.fonts.heading.as_ref().map(|font| font.family.as_str());
    // The family of text in `style`: its `font`'s, else `inherited`.
    let style_family = |style: Option<&Style>, inherited: &[Option<&str>]| {
        let font = style.and_then(|style| style.font.as_ref());
        match font {
            Some(FontRef::Family(name)) => ours(Some(name)),
            Some(role) => {
                ours(design.font_for(role).map(|f| f.family.as_str()).or(body))
            }
            None => inherited.iter().any(|name| ours(*name)),
        }
    };
    let styles = design.styles.values().any(|style| {
        semibold(style.weight) && style_family(Some(style), &[body, heading])
    });
    let named = |names: &[&str]| {
        names.iter().any(|name| {
            let key = normalise_style_key(name);
            let style = design
                .styles
                .iter()
                .find(|(declared, _)| normalise_style_key(declared) == key)
                .map(|(_, style)| style);
            style_family(style, &[body])
        })
    };
    let furniture = [
        (FurnitureSlot::Header, &design.page.header),
        (FurnitureSlot::Footer, &design.page.footer),
    ]
    .into_iter()
    .any(|(slot, furniture)| {
        let weighted = furniture
            .iter()
            .flat_map(|furniture| [&furniture.first, &furniture.rest])
            .flatten()
            .any(|furniture| {
                let mut lines =
                    furniture.lines.iter().chain(&furniture.right_lines);
                semibold(Some(furniture.weight))
                    || lines.any(|line| semibold(line.weight))
            });
        let family = slot_family(design, slot_style(design, slot));
        weighted && ours(family.as_deref())
    });
    styles
        || (semibold(design.title_block.name_weight) && named(&["Author"]))
        || (semibold(design.caption.label_weight)
            && named(&["Caption", "Table Caption", "Image Caption"]))
        || (semibold(design.table.header_weight) && named(&["Compact"]))
        || furniture
}

/// `@font-face` rules for the faces writer serves of `family` (none for a
/// family it does not ship), the semibold ones only where `semibold` says
/// the design asks for them, with the WOFF files registered as assets, or
/// their helper URLs in serve mode.
fn web_font_faces(
    css: &mut String, family: &str, semibold: bool, targets: &mut Targets<'_>,
) -> Result<()> {
    for face in webfonts::faces(family) {
        if face.semibold && !semibold {
            continue;
        }
        let key = format!("{}{}", webfonts::DIR, face.file);
        let url = match targets {
            Targets::Placeholders(registry) => {
                let bytes = webfonts::get(&key).ok_or_else(|| {
                    Error::Other(format!("embedded font not found: {key}"))
                })?;
                let id = registry.register_bytes(bytes, "font/woff", face.file);
                AssetRegistry::placeholder(&id)
            }
            Targets::ServeUrls => super::paths::serve_url(&key),
        };
        let style = if face.italic { "italic" } else { "normal" };
        let _ = writeln!(
            css,
            "@font-face{{font-family:{};src:url({url}) format(\"woff\");\
             font-weight:{};font-style:{style};font-display:swap}}",
            css_string(family),
            face.weight,
        );
    }
    Ok(())
}

/// The design's colours and their `--w-*` tokens, in §5.2's order.
fn palette(design: &Design) -> [(Option<Color>, &'static str); 15] {
    let colors = &design.colors;
    let callout = &colors.callout;
    [
        (colors.text, "--w-text"),
        (colors.background, "--w-bg"),
        (colors.muted, "--w-muted"),
        (colors.accent, "--w-accent"),
        (colors.link, "--w-link"),
        (colors.border, "--w-border"),
        (colors.code_bg, "--w-code-bg"),
        (colors.highlight, "--w-code-highlight"),
        (colors.error, "--w-error"),
        (callout.note, "--w-callout-note"),
        (callout.tip, "--w-callout-tip"),
        (callout.important, "--w-callout-important"),
        (callout.warning, "--w-callout-warning"),
        (callout.caution, "--w-callout-caution"),
        (callout.other, "--w-callout-other"),
    ]
}

/// The design's colours as `--w-*` declarations, in §5.2's order.
fn color_tokens(design: &Design) -> Vec<String> {
    palette(design)
        .into_iter()
        .filter_map(|(color, property)| {
            color.map(|color| format!("{property}:{}", css_color(color)))
        })
        .collect()
}

/// The design's colours once more for print, placed after the default
/// theme's print sheet and the dark-mode block before it, which may apply
/// in print, so a page printed from a dark browser keeps them.
pub fn print_colors_css(design: &Design) -> String {
    let tokens = color_tokens(design);
    if !design.declared || tokens.is_empty() {
        return String::new();
    }
    let mut body = Vec::new();
    if design.colors.background.is_some() {
        body.push("background:var(--w-bg)");
    }
    if design.colors.text.is_some() {
        body.push("color:var(--w-text)");
    }
    let body = if body.is_empty() {
        String::new()
    } else {
        format!("body{{{}}}", body.join(";"))
    };
    format!(
        "/* design: print colors */\n@media print{{:root{{{}}}{body}}}\n",
        tokens.join(";")
    )
}

/// Which of the design's values a block of rules holds (R13 D16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// Values only layer 0 set: before the theme's entries, which win.
    Builtin,
    /// Values a layer above set: after the entries, which they beat (D2).
    User,
}

impl Part {
    /// The part of a rule whose values come from the keys at `paths`: the
    /// user's as soon as a layer above layer 0 set one of them.
    fn of(design: &Design, paths: &[&[&str]]) -> Part {
        if paths.iter().any(|path| design.is_user(path)) {
            Part::User
        } else {
            Part::Builtin
        }
    }

    /// The part of one key of a style or element table: layer 0's when
    /// layer 0 alone set it, else the user's, as a key that a design built
    /// without layers set is.
    fn of_key(design: &Design, path: &[&str]) -> Part {
        if design.is_builtin(path) {
            Part::Builtin
        } else {
            Part::User
        }
    }
}

/// The keys of the style `name` that `part` holds, the others unset.
fn style_part(design: &Design, name: &str, style: &Style, part: Part) -> Style {
    let ours = |key: &str| Part::of_key(design, &["styles", name, key]) == part;
    Style {
        font: style.font.clone().filter(|_| ours("font")),
        size: style.size.filter(|_| ours("size")),
        line_height: style.line_height.filter(|_| ours("line_height")),
        color: style.color.filter(|_| ours("color")),
        weight: style.weight.filter(|_| ours("weight")),
        italic: style.italic.filter(|_| ours("italic")),
        align: style.align.filter(|_| ours("align")),
        space_before: style.space_before.filter(|_| ours("space_before")),
        space_after: style.space_after.filter(|_| ours("space_after")),
        keep_together: style.keep_together && ours("keep_together"),
        keep_with_next: style.keep_with_next && ours("keep_with_next"),
        frame: style.frame.filter(|_| ours("frame")),
        case: style.case.filter(|_| ours("case")),
        letter_spacing: style.letter_spacing.filter(|_| ours("letter_spacing")),
        indent: style.indent.filter(|_| ours("indent")),
        border: style.border.filter(|_| ours("border")),
        fill: style.fill.filter(|_| ours("fill")),
        padding: style.padding.filter(|_| ours("padding")),
    }
}

/// The rules of the design's built-in values, before the theme's entries,
/// so the theme's own CSS still wins over them (R13 D16): the body text,
/// the printed page's fill, the paragraph rule, the page and the page
/// number, each where no layer above layer 0 set its keys.
pub fn defaults_css(design: &Design) -> String {
    if !design.declared {
        return String::new();
    }
    let mut css = String::from("/* design: defaults */\n");
    // The body text takes the tokens, so a theme that names none of them
    // still sets its text in the design's font, size and colours.
    let mut body = Vec::new();
    for (set, declaration) in [
        (design.colors.background.is_some(), "background-color:var(--w-bg)"),
        (design.colors.text.is_some(), "color:var(--w-text)"),
        (design.fonts.body.is_some(), "font-family:var(--w-font-body)"),
        (design.text.size.is_some(), "font-size:var(--w-font-size)"),
        (design.text.line_height.is_some(), "line-height:var(--w-line-height)"),
    ] {
        if set {
            body.push(declaration);
        }
    }
    if !body.is_empty() {
        let _ = writeln!(css, "body{{{}}}", body.join(";"));
    }
    // The background fills the printed sheet too, its margins included,
    // and prints although the reader's browser omits backgrounds (C60).
    // The screen keeps the body's (D42).
    if design.colors.background.is_some() {
        css.push_str(
            "@page{background-color:var(--w-bg)}\n\
             @media print{html{print-color-adjust:exact;\
             -webkit-print-color-adjust:exact}}\n",
        );
    }
    direction_rules(&mut css);
    heading_rule(&mut css, design);
    rules(&mut css, design, Part::Builtin);
    css.push_str(&styles_part(design, Part::Builtin));
    css.push_str(&vocabulary_part(design, Part::Builtin));
    // Layer 0's furniture has no image, so it needs no targets and cannot
    // fail.
    css.push_str(
        &furniture_part(design, Part::Builtin, None).unwrap_or_default(),
    );
    css
}

/// Explicit geometry and paragraph layout, after the theme's generic rules:
/// the values a layer above layer 0 set (design.md §5.3), then the named
/// styles, the vocabulary styles, the furniture and the page background.
pub fn layout_css(
    design: &Design, sizing: &Sizing, targets: &mut Targets<'_>,
) -> Result<String> {
    if !design.declared {
        return Ok(String::new());
    }
    let mut css = String::from("/* design: layout */\n");
    rules(&mut css, design, Part::User);
    css.push_str(&styles_part(design, Part::User));
    css.push_str(&vocabulary_part(design, Part::User));
    // Layer 0's furniture is in the defaults; it sets no page background
    // that reaches the backends yet (T118).
    css.push_str(&furniture_part(
        design,
        Part::User,
        Some((&mut *targets, sizing)),
    )?);
    css.push_str(&background_css(design, sizing, targets)?);
    Ok(css)
}

/// The root size, the alignment, the paragraph rule and the page, each with
/// the declarations of `part`.
fn rules(css: &mut String, design: &Design, part: Part) {
    let units = Units::of(design);
    // D8: the root element has `text.size` in print and that times
    // `text.screen_scale` on screen, as a share of the reader's default
    // (16 px = 12 pt), and design lengths are in rem of it.
    if let Some(size) = design.text.size
        && Part::of(design, &[&["text", "size"], &["text", "screen_scale"]])
            == part
    {
        let scale = design.text.screen_scale.unwrap_or(1.0);
        let _ = writeln!(
            css,
            "html{{font-size:{}%}}\n@media print{{html{{font-size:{}}}}}",
            number(size.0 * scale / 12.0 * 100.0),
            css_pt(size),
        );
    }
    typography_rules(css, design, part);
    script_rules(css, design, part);
    // The alignment sits on the document and is inherited, so `.title-block`
    // and `div.center` still align their paragraphs. The paragraph rule has
    // one element's specificity: it replaces a theme's `p` margin and beats
    // a theme's bare `p { text-align }` by asking for the container's value
    // where it follows the theme, while the theme's class rules (`.date`, a
    // quote's or a cell's last child) keep their own (R13 §1.2). Code keeps
    // its spaces where print wraps it (`pre-wrap`). Headings and the
    // contents never justify (`heading_rule`, D64).
    let mut paragraph = Vec::new();
    if let Some(spacing) = design.text.paragraph_spacing
        && Part::of(design, &[&["text", "paragraph_spacing"]]) == part
    {
        paragraph.push(format!("margin-block:0 {}", units.len(spacing)));
    }
    if let Some(justify) = design.text.justify
        && Part::of(design, &[&["text", "justify"]]) == part
    {
        let align = if justify { "justify" } else { "start" };
        let _ = writeln!(css, "[data-writer-document]{{text-align:{align}}}");
        if justify {
            push_rule(css, &["pre"], &["text-align:start".into()]);
        }
        paragraph.push("text-align:inherit".into());
    }
    push_rule(css, &["p"], &paragraph);
    // A list, a definition list and a block quote are blocks with a
    // paragraph's spaces (R13 §3.4 M4); `pre`'s are T113's. A list in an
    // item of a loose list (one whose items hold paragraphs: HTML wraps
    // every paragraph of a loose list in `<p>` and none of a tight one's)
    // keeps P below it, before the next item or the item's next block, as
    // a loose list's items are P apart; one in a tight item is S from the
    // next item. A loose list's next item and a term's last definition's
    // next term stand P below at least, which collapses with what leaves
    // the item above (a closing div's or quote's space after, its last
    // block's given way, C127) to the larger, as the PDF's item spacing
    // does (C136, C148, C149, C150). Between two definitions of one term
    // the blocks' own spaces hold, as in the PDF's one description. A
    // `Definition` space after, written later at the same specificity,
    // replaces P there; so that it holds below P too, a term's last
    // definition's last paragraph or tight list gives way, the blocks
    // whose space the PDF's terms spacing replaces (C149).
    if let Some(spacing) = design.text.paragraph_spacing
        && Part::of(design, &[&["text", "paragraph_spacing"]]) == part
    {
        let space = units.len(spacing);
        push_rule(
            css,
            &["ul", "ol", "dl", "blockquote"],
            &[format!("margin-block:0 {space}")],
        );
        // An empty div whose style draws (C142) has no child to carry P
        // below it, where the PDF's `writer-styled` stands P as its `below`
        // for a style that sets no space after: its box stands P below
        // itself, C128's mirror (C157). Without specificity, a style's own
        // space after and a container's edge rules ([`LAST`]) win; only a
        // drawn empty div carries `data-style` (C139, C141).
        push_rule(
            css,
            &[":where(div:empty[data-style])"],
            &[format!("margin-bottom:{space}")],
        );
        push_rule(
            css,
            &[":is(ul,ol):has(>li>p)>li>:is(ul,ol)"],
            &[format!("margin-bottom:{space}")],
        );
        push_rule(
            css,
            &[":is(ul,ol):has(>li>p)>li+li"],
            &[format!("margin-top:{space}")],
        );
        push_rule(
            css,
            &["dd:where(:has(+dt))"],
            &[format!("margin-bottom:{space}")],
        );
        let last = "dd:where(:not(:has(+dd)))";
        push_rule(
            css,
            &[
                &format!("{last}>p{LAST}"),
                &format!("{last}>:is(ul,ol):where(:not(:has(>li>p))){LAST}"),
            ],
            &["margin-bottom:0".into()],
        );
    }
    list_rules(css, design, part);
    let mut page = Vec::new();
    if let Some(paper) = &design.page.paper
        && Part::of(design, &[&["page", "paper"]]) == part
    {
        page.push(format!("size:{}", css_size(paper)));
    }
    let margin = &design.page.margin;
    let sides: Vec<_> = [
        ("top", margin.top),
        ("right", margin.right),
        ("bottom", margin.bottom),
        ("left", margin.left),
    ]
    .into_iter()
    .filter(|(side, _)| Part::of(design, &[&["page", "margin", side]]) == part)
    .filter_map(|(side, value)| value.map(|value| (side, value)))
    .collect();
    if let [(_, top), (_, right), (_, bottom), (_, left)] = sides[..] {
        page.push(format!(
            "margin:{} {} {} {}",
            css_pt(top),
            css_pt(right),
            css_pt(bottom),
            css_pt(left),
        ));
    } else {
        for (side, value) in sides {
            page.push(format!("margin-{side}:{}", css_pt(value)));
        }
    }
    if !page.is_empty() {
        let _ = writeln!(css, "@page{{{}}}", page.join(";"));
    }
    link_rules(css, design, part);
}

/// What a right-to-left page needs whatever the design says (C83): code and
/// KaTeX's math stay left to right and isolated from the text around them,
/// as Typst sets them in the PDF. Code never hyphenates (D60), nor does a
/// link (D65): an external one, a cross-reference, a note's mark, a
/// citation or a contents entry, each an `a` (C100). The screen furniture's
/// are [`furniture_grid`]'s. A left-to-right page renders as it would
/// without them.
fn direction_rules(css: &mut String) {
    push_rule(
        css,
        &["pre", "code"],
        &["-webkit-hyphens:manual".into(), "hyphens:manual".into()],
    );
    push_rule(
        css,
        &["a"],
        &["-webkit-hyphens:manual".into(), "hyphens:manual".into()],
    );
    push_rule(
        css,
        &["pre", "code", ".katex"],
        &["direction:ltr".into(), "unicode-bidi:isolate".into()],
    );
}

/// Headings and the contents are never justified (D64, C103). Where some
/// text can be ([`justifies`]), they take the alignment of the nearest
/// container that aligns its text left, centre or right, which
/// `--_heading-align` carries ([`heading_align`]), else the start, as the
/// PDF keeps the alignment around a heading and drops only the
/// justification. The rule weighs nothing, so a heading style's own `align`
/// (C110), the title's and a theme's heading rule win.
fn heading_rule(css: &mut String, design: &Design) {
    if justifies(design) {
        push_rule(
            css,
            &[":where(h1,h2,h3,h4,h5,h6,nav.toc)"],
            &["text-align:var(--_heading-align,start)".into()],
        );
    }
}

/// Whether some text can be justified: `text.justify`, or a style aligned
/// `justify`.
fn justifies(design: &Design) -> bool {
    design.text.justify == Some(true)
        || design
            .styles
            .values()
            .any(|style| style.align == Some(Align::Justify))
}

/// `--_heading-align` for a container in `style`, where [`heading_rule`] is
/// written: the headings inside a container aligned left, centre or right
/// take its alignment; one aligned `justify` passes on the alignment around
/// it, since a heading is never justified (D64).
fn heading_align(design: &Design, style: &Style) -> Option<String> {
    let value = match style.align? {
        Align::Left => "start",
        Align::Center => "center",
        Align::Right => "end",
        Align::Justify => return None,
    };
    justifies(design).then(|| format!("--_heading-align:{value}"))
}

/// Hyphenation, widows and orphans, kerning and ligatures on the root
/// element (C84), which every block inherits and the printed page's margin
/// boxes too, each declaration in the part of its key: hyphenation off is
/// written as the PDF and Word write it (D60); a widow or orphan of 1 lets a
/// lone line stand and 2 keeps two (D59); `common-ligatures` is Typst's
/// pair, liga and clig, and leaves the contextual alternates on, as Typst's
/// `ligatures: false` does with `no-common-ligatures`.
fn typography_rules(css: &mut String, design: &Design, part: Part) {
    let text = &design.text;
    let ours = |key: &str| Part::of(design, &[&["text", key]]) == part;
    let mut root = Vec::new();
    if let Some(hyphenate) = text.hyphenate.filter(|_| ours("hyphenate")) {
        let value = if hyphenate { "auto" } else { "manual" };
        root.push(format!("-webkit-hyphens:{value}"));
        root.push(format!("hyphens:{value}"));
    }
    for (key, lines) in [("orphans", text.orphans), ("widows", text.widows)] {
        if let Some(lines) = lines.filter(|_| ours(key)) {
            root.push(format!("{key}:{lines}"));
        }
    }
    if let Some(kerning) = text.kerning.filter(|_| ours("kerning")) {
        let value = if kerning { "normal" } else { "none" };
        root.push(format!("font-kerning:{value}"));
    }
    if let Some(ligatures) = text.ligatures.filter(|_| ours("ligatures")) {
        let value = if ligatures {
            "common-ligatures"
        } else {
            "no-common-ligatures"
        };
        root.push(format!("font-variant-ligatures:{value}"));
    }
    if !root.is_empty() {
        let _ = writeln!(css, "html{{{}}}", root.join(";"));
    }
}

/// The lists' spaces and geometry (R13 §3.4 M4 and M11), each rule in the
/// part of its keys: items S apart, a nested list S from its parent's text
/// and from the next item, and a block after an item's text S below it
/// (C4); the text I per level from the parent's, the marker right-aligned G
/// before it (the list's padding, then the item's), D24's bullets by the
/// depth of every list level (C1), numbers with a full stop and no space
/// after them, and a task's box in the marker's place (D25), where a task
/// item draws no marker of its own; the other items of its list keep theirs.
/// The contents keep their own geometry.
fn list_rules(css: &mut String, design: &Design, part: Part) {
    let units = Units::of(design);
    let lists = &design.lists;
    if part == Part::Builtin {
        push_rule(css, &[".task-list-item"], &["list-style-type:none".into()]);
    }
    let ours = |keys: &[&str]| {
        let paths: Vec<[&str; 2]> =
            keys.iter().map(|key| ["lists", *key]).collect();
        let paths: Vec<&[&str]> = paths.iter().map(|path| &path[..]).collect();
        Part::of(design, &paths) == part
    };
    if let Some(space) =
        lists.tight_spacing.filter(|_| ours(&["tight_spacing"]))
    {
        let space = units.len(space);
        push_rule(css, &["li+li"], &[format!("margin-top:{space}")]);
        push_rule(
            css,
            &["li>ul", "li>ol"],
            &[format!("margin-block:{space} 0")],
        );
        // A code block under a tight item's text, which is no element of
        // its own, is S below it too (C22); one that starts an item adds
        // nothing, its space collapsing into the item's own.
        push_rule(
            css,
            &[
                "li>pre",
                concat!(
                    "li>:is(blockquote,dl,table,figure,div)",
                    ":where(:not(:first-child))"
                ),
            ],
            &[format!("margin-top:{space}")],
        );
    }
    if let (Some(indent), Some(gap)) = (lists.indent, lists.marker_gap) {
        if ours(&["indent", "marker_gap"]) {
            let start = Pt((indent.0 - gap.0).max(0.0));
            push_rule(
                css,
                &["ul", "ol"],
                &[format!("padding-inline-start:{}", units.len(start))],
            );
        }
        if ours(&["marker_gap"]) {
            push_rule(
                css,
                &["li:where(:not(nav.toc li))"],
                &[format!("padding-inline-start:{}", units.len(gap))],
            );
        }
        // A marker of text, without the space the browser's own decimal
        // style puts after the number, ends where the item's padding
        // starts.
        if part == Part::Builtin {
            css.push_str(
                "@counter-style w-decimal{system:extends decimal;suffix:\".\"}\n",
            );
            push_rule(css, &["ol"], &["list-style-type:w-decimal".into()]);
            push_rule(
                css,
                &[".task-list-item>input", ".task-list-item>p>input"],
                &[
                    "position:absolute".into(),
                    "inset-inline-start:auto".into(),
                    "inset-inline-end:100%".into(),
                    "margin-inline-end:0".into(),
                ],
            );
        }
    }
    let bullets = lists.bullets.as_ref().filter(|bullets| !bullets.is_empty());
    if let Some(bullets) = bullets.filter(|_| ours(&["bullets"])) {
        // Word's nine levels; a deeper list keeps the ninth level's bullet.
        for depth in 0..9 {
            let selector = format!("{}ul", ":where(ul,ol) ".repeat(depth));
            let bullet = css_string(&bullets[depth % bullets.len()]);
            push_rule(
                css,
                &[&selector],
                &[format!("list-style-type:{bullet}")],
            );
        }
    }
}

/// A cited item's link to its bibliography entry (D34), which the emitter
/// writes for each item of a citation, a note style's included.
const CITATION_LINK: &str = "a[role=\"doc-biblioref\"]";

/// Links and resolved references in `colors.link`, unresolved ones in
/// `colors.error`, each underlined while `[design.links] underline` is on
/// (R13 D20, D21); the contents entries in the text colour, the footnote
/// marks, the back-links and the cited items' links in their own colour
/// (C44, D34) and the title block's email in the title block's, none of
/// them underlined (D20, D23); and the URL after a printed link while
/// `print_url` is on (D11).
///
/// The colours and the exceptions are layer 0's and always sit before the
/// theme: the tokens carry a user's colours, the exceptions beat `a` and
/// `.unresolved` by specificity wherever those land, and the email's rule
/// comes before the title block's, whose colour it keeps, as in Word and the
/// PDF. Only the line follows the part of `links.underline`. Links that a
/// template places outside the document, such as an `html.toc` sidebar or a
/// link in `body_start`, take the theme's colours without the design's line.
fn link_rules(css: &mut String, design: &Design, part: Part) {
    let links = &design.links;
    if let Some(underline) = links.underline {
        let builtin = part == Part::Builtin;
        let line = if Part::of(design, &[&["links", "underline"]]) != part {
            Vec::new()
        } else if underline {
            underline_declarations(design)
        } else {
            vec!["text-decoration-line:none".into()]
        };
        let colored = |token: &str| {
            let mut declarations = Vec::new();
            if builtin {
                declarations.push(format!("color:var({token})"));
            }
            declarations.extend(line.iter().cloned());
            declarations
        };
        push_rule(css, &["a"], &colored("--w-link"));
        push_rule(
            css,
            &[".unresolved", ".unresolved-reference"],
            &colored("--w-error"),
        );
        if builtin {
            let plain = |color: &str| {
                vec![
                    format!("color:{color}"),
                    "text-decoration-line:none".into(),
                ]
            };
            push_rule(css, &[".toc a"], &plain("var(--w-text)"));
            push_rule(
                css,
                &[".toc .unresolved", ".toc .unresolved-reference"],
                &plain("inherit"),
            );
            push_rule(
                css,
                &[".footnote-ref a", ".footnote-back", CITATION_LINK],
                &plain("inherit"),
            );
            push_rule(
                css,
                &[".author-email"],
                &["text-decoration-line:none".into()],
            );
        }
    }
    if links.print_url == Some(true)
        && Part::of(design, &[&["links", "print_url"]]) == part
    {
        let _ = writeln!(
            css,
            "@media print{{{}{{content:\" (\" attr(href) \")\";font-size:85%}}}}",
            scoped(&["a[href^=\"http\"]::after"]),
        );
    }
}

/// The font's own underline, solid and continuous (R13 D20): the body
/// family's `post` metrics in em where writer knows them, which place the
/// line where Typst draws it, else `from-font`. In print, Chrome rounds
/// both to whole CSS px, so at body sizes the printed line is thicker and
/// lower than the PDF's; the em values land within 0.1 pt only at large
/// sizes (docs/spec/design.md §0.4 exception 17).
fn underline_declarations(design: &Design) -> Vec<String> {
    let metrics = design
        .fonts
        .body
        .as_ref()
        .and_then(|font| metrics::lookup(&font.family))
        .map(metrics::FamilyMetrics::underline);
    let (offset, thickness) = match metrics {
        Some((top, thickness)) => (em(top), em(thickness)),
        None => ("from-font".to_owned(), "from-font".to_owned()),
    };
    vec![
        "text-decoration-line:underline".into(),
        "text-decoration-style:solid".into(),
        "text-decoration-skip-ink:none".into(),
        format!("text-decoration-thickness:{thickness}"),
        format!("text-underline-offset:{offset}"),
    ]
}

/// A length in em, to four decimals.
fn em(value: f64) -> String {
    format!("{}em", (value * 10_000.0).round() / 10_000.0)
}

/// A named CSS paper size, or dimensions from Typst's full paper table.
pub fn css_size(paper: &str) -> String {
    match paper.to_ascii_lowercase().as_str() {
        "a3" => "A3".into(),
        "a4" => "A4".into(),
        "a5" => "A5".into(),
        "iso-b4" => "B4".into(),
        "iso-b5" => "B5".into(),
        "jis-b4" => "JIS-B4".into(),
        "jis-b5" => "JIS-B5".into(),
        "us-letter" => "letter".into(),
        "us-legal" => "legal".into(),
        "us-tabloid" => "ledger".into(),
        _ => match paper.parse::<typst::layout::Paper>() {
            Ok(paper) => format!(
                "{}mm {}mm",
                number(paper.width().to_mm()),
                number(paper.height().to_mm()),
            ),
            Err(_) => paper.to_string(),
        },
    }
}

pub(crate) fn css_pt(pt: Pt) -> String {
    format!("{}pt", number(pt.0))
}

pub(crate) fn css_line_height(height: LineHeight) -> String {
    match height {
        LineHeight::Multiple(value) => value.to_string(),
        LineHeight::Exact(value) => css_pt(value),
    }
}

/// How design lengths are written: in rem of `text.size` when the design
/// sets it, since the root element then has that size in print and the
/// screen scale's on screen (D8), else in points.
#[derive(Debug, Clone, Copy)]
struct Units {
    /// The body size, of which lengths are written in rem.
    size: Option<Pt>,
    /// The design's colour tokens, so that a style's colour that one of
    /// them holds is written as that token: a theme's dark scheme, which
    /// redefines the tokens, then recolours it. The first token that holds
    /// a colour names it.
    tokens: [(Option<Color>, &'static str); 15],
}

impl Units {
    fn of(design: &Design) -> Self {
        Units {
            size: design.text.size.filter(|size| size.0 > 0.0),
            tokens: palette(design),
        }
    }

    fn color(self, color: Color) -> String {
        self.tokens.iter().find(|(token, _)| *token == Some(color)).map_or_else(
            || css_color(color),
            |(_, property)| format!("var({property})"),
        )
    }

    fn len(self, length: Pt) -> String {
        match self.size {
            Some(size) => {
                let rem = (length.0 / size.0 * 10_000.0).round() / 10_000.0;
                if rem == 0.0 {
                    "0".into()
                } else {
                    format!("{rem}rem")
                }
            }
            None => css_pt(length),
        }
    }

    fn line_height(self, height: LineHeight) -> String {
        match height {
            LineHeight::Multiple(value) => value.to_string(),
            LineHeight::Exact(value) => self.len(value),
        }
    }
}

pub(crate) fn css_color(Color([r, g, b]): Color) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub(crate) fn css_string(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' | '\r' | '\u{000c}' => {
                let _ = write!(out, "\\{:x} ", character as u32);
            }
            '\0' => out.push('\u{fffd}'),
            value => out.push(value),
        }
    }
    out.push('"');
    out
}

fn number(value: f64) -> String {
    ((value * 1000.0).round() / 1000.0).to_string()
}

pub(crate) fn file_url(
    file: &Path, targets: &mut Targets<'_>,
) -> Result<String> {
    match targets {
        Targets::Placeholders(registry) => {
            let id = registry.register_file(file);
            Ok(AssetRegistry::placeholder(&id))
        }
        Targets::ServeUrls => {
            // Design files may be outside a theme. The existing document-asset
            // route safely serves only registered files and versions their bytes.
            let mut registry = AssetRegistry::new();
            let id = registry.register_file(file);
            Emitter::new(&registry, &OutputMode::Serve).url_for(&id)
        }
    }
}

/// A style's text keys and alignment as CSS declarations, each only when
/// set, in design.md §8.3's order.
fn text_declarations(style: &Style, units: Units) -> Vec<String> {
    let mut declarations = Vec::new();
    if let Some(font) = &style.font {
        let value = match font {
            FontRef::Body => "var(--w-font-body)".into(),
            FontRef::Heading => "var(--w-font-heading)".into(),
            FontRef::Mono => "var(--w-font-mono)".into(),
            FontRef::Family(family) => css_string(family),
        };
        declarations.push(format!("font-family:{value}"));
    }
    if let Some(size) = style.size {
        declarations.push(format!("font-size:{}", units.len(size)));
    }
    if let Some(height) = style.line_height {
        declarations.push(format!("line-height:{}", units.line_height(height)));
    }
    if let Some(color) = style.color {
        declarations.push(format!("color:{}", units.color(color)));
    }
    if let Some(weight) = style.weight {
        declarations.push(format!("font-weight:{}", weight.0));
    }
    if let Some(italic) = style.italic {
        declarations.push(format!(
            "font-style:{}",
            if italic { "italic" } else { "normal" }
        ));
    }
    match style.case {
        Some(Case::Upper) => {
            declarations.push("text-transform:uppercase".into());
        }
        Some(Case::SmallCaps) => {
            declarations.push("font-variant-caps:small-caps".into());
        }
        None => {}
    }
    if let Some(spacing) = style.letter_spacing {
        declarations.push(format!("letter-spacing:{}", units.len(spacing)));
    }
    if let Some(align) = style.align {
        // A style's left and right are the text's start and end, which a
        // right-to-left page mirrors, as Typst and Word do (D62).
        let value = match align {
            Align::Left => "start",
            Align::Center => "center",
            Align::Right => "end",
            Align::Justify => "justify",
        };
        declarations.push(format!("text-align:{value}"));
    }
    declarations
}

/// A style's spaces as declarations of the two given properties.
fn space_declarations(
    style: &Style, units: Units, before: &str, after: &str,
) -> Vec<String> {
    let mut declarations = Vec::new();
    if let Some(space) = style.space_before {
        declarations.push(format!("{before}:{}", units.len(space)));
    }
    if let Some(space) = style.space_after {
        declarations.push(format!("{after}:{}", units.len(space)));
    }
    declarations
}

/// A style's indents, border, fill and padding as declarations: the left
/// and right indents as margins outside the border, the border's gap as the
/// padding on its side, as Word's `w:space` is (design.md §8.3), and the
/// first-line indent as `text-indent`; a hanging indent pads the left side
/// by its width and pulls each first line back by as much (C47). These are
/// for an element that is a paragraph itself; a container's paragraphs take
/// the last two (`container_indent`). Left and right are the text's start
/// and end, logical properties that a right-to-left page mirrors (D62).
fn box_declarations(style: &Style, units: Units) -> Vec<String> {
    let mut declarations = Vec::new();
    let indent = style.indent.unwrap_or_default();
    for (side, value) in
        [("inline-start", indent.left), ("inline-end", indent.right)]
    {
        if let Some(value) = value {
            declarations.push(format!("margin-{side}:{}", units.len(value)));
        }
    }
    let mut padding = style.padding.unwrap_or_default();
    if let Some(border) = style.border {
        let width = border.width.unwrap_or(CONSTANTS.border_width);
        let color = border
            .color
            .map_or_else(|| "currentColor".into(), |color| units.color(color));
        let line = format!("{} solid {color}", css_pt(width));
        let sides: &[&str] = match border.side {
            BorderSide::Top => &["top"],
            BorderSide::Bottom => &["bottom"],
            BorderSide::Left => &["inline-start"],
            BorderSide::Right => &["inline-end"],
            BorderSide::All => &["top", "inline-end", "bottom", "inline-start"],
        };
        for side in sides {
            declarations.push(format!("border-{side}:{line}"));
            if let Some(gap) = border.gap {
                match *side {
                    "top" => padding.top = Some(gap),
                    "inline-end" => padding.right = Some(gap),
                    "bottom" => padding.bottom = Some(gap),
                    _ => padding.left = Some(gap),
                }
            }
        }
    }
    let mut text_indent = indent.first_line.map(|first| units.len(first));
    if let Some(hanging) = indent.hanging.filter(|hanging| hanging.0 > 0.0) {
        let left = padding.left.unwrap_or(Pt(0.0));
        padding.left = Some(Pt(left.0 + hanging.0));
        text_indent = Some(format!("-{}", units.len(hanging)));
    }
    for (side, value) in [
        ("top", padding.top),
        ("inline-end", padding.right),
        ("bottom", padding.bottom),
        ("inline-start", padding.left),
    ] {
        if let Some(value) = value {
            declarations.push(format!("padding-{side}:{}", units.len(value)));
        }
    }
    if let Some(indent) = text_indent {
        declarations.push(format!("text-indent:{indent}"));
    }
    if let Some(fill) = style.fill {
        declarations.push(format!("background-color:{}", units.color(fill)));
    }
    declarations
}

/// `style` without its first-line and hanging indents, for an element that
/// holds paragraphs, and those indents as the declarations of its own
/// paragraphs (`>p`). CSS inherits `text-indent`, which would indent the
/// first line of a list or a code block in the element too, where Word and
/// the PDF indent only the style's paragraphs (C47).
fn container_indent(style: &Style, units: Units) -> (Style, Vec<String>) {
    let Some(indent) = style.indent else {
        return (style.clone(), Vec::new());
    };
    let own = Indent {
        first_line: indent.first_line,
        hanging: indent.hanging,
        ..Indent::default()
    };
    let paragraphs = box_declarations(
        &Style { indent: Some(own), ..Style::default() },
        units,
    );
    let rest = Indent { first_line: None, hanging: None, ..indent };
    (Style { indent: Some(rest), ..style.clone() }, paragraphs)
}

/// Every key a style sets on a block of its own (design.md §8.3): the text
/// keys, the spaces as margins, the box and the keep flags.
fn block_declarations(style: &Style, units: Units) -> Vec<String> {
    let mut declarations = text_declarations(style, units);
    declarations.extend(space_declarations(
        style, units, "margin-top", "margin-bottom",
    ));
    declarations.extend(box_declarations(style, units));
    // D44: a block kept with the next stays whole too, as Typst's sticky
    // block and Word's keepLines keep it.
    if style.keep_together || style.keep_with_next {
        declarations.push("break-inside:avoid".into());
    }
    if style.keep_with_next {
        declarations.push("break-after:avoid".into());
    }
    declarations
}

/// Paragraph style rules selected by the resolved design's declared names:
/// layer 0's keys, then the user's.
pub fn styles_css(design: &Design) -> String {
    let mut css = styles_part(design, Part::Builtin);
    css.push_str(&styles_part(design, Part::User));
    css
}

/// [`styles_css`]' rules for the keys `part` holds.
fn styles_part(design: &Design, part: Part) -> String {
    let units = Units::of(design);
    let mut css = String::new();
    for (name, full) in &design.styles {
        // An element style is its element's alone (C13; every format since
        // D72, C133): `code_rules` and the others write it.
        if crate::design::is_element_style(name) {
            continue;
        }
        let mut style = style_part(design, name, full, part);
        // §0.3, key by key: a style that sets only its space before keeps
        // the body's space after below it, as `writer-styled`'s `below` is
        // the paragraph spacing in the PDF (C128). The merged style decides,
        // so a part that sets only the space before over a space after set
        // in another layer leaves that one alone.
        if style.space_before.is_some() && full.space_after.is_none() {
            style.space_after = design.text.paragraph_spacing;
        }
        let (style, paragraphs) = &container_indent(&style, units);
        let mut declarations = block_declarations(style, units);
        declarations.extend(heading_align(design, style));
        if declarations.is_empty() && paragraphs.is_empty() {
            continue;
        }
        let selector = format!("[data-style={}]", css_string(name));
        if !declarations.is_empty() {
            let _ = writeln!(css, "{selector}{{{}}}", declarations.join(";"));
        }
        if !paragraphs.is_empty() {
            let _ = writeln!(css, "{selector}>p{{{}}}", paragraphs.join(";"));
        }
        if style.align.is_some() {
            let _ = writeln!(css, "{selector} p{{text-align:inherit}}");
        }
        // A space the style sets is the whole space at that edge of the div:
        // the first or last block inside must not add its own margin to it.
        // A style that sets only its space after has the body's space
        // before, none, at its top, which replaces its first block's at any
        // depth as in the PDF (D73, C146; C128's mirror).
        let top = style.space_before.is_some()
            || full.space_before.is_none() && style.space_after.is_some();
        if top {
            // A caption or a term that opens the first block too (C106).
            let _ =
                writeln!(css, "{selector}>{FIRST}>{OPENING}{{margin-top:0}}");
            // The first block, at any depth ([`opening`], whose first
            // selector is the direct child's, C160).
            let _ = writeln!(
                css,
                "{}{{margin-top:0}}",
                opening(&selector).join(",")
            );
        }
        // Its space after, set or the body's (C128), is the whole space
        // below it: the last block gives way at any depth (C127).
        if style.space_after.is_some() {
            let _ = writeln!(
                css,
                "{}{{margin-bottom:0}}",
                closing(&selector).join(",")
            );
        }
    }
    css
}

/// A caption above a figure's body or a definition list's first term, whose
/// space before collapses out through the figure's or the list's top: in a
/// container whose own space holds at its top, it gives way as the
/// container's first block does (C106), as the PDF drops it there. Its
/// specificity, above [`opening`]'s chain, beats a caption's and a term's
/// own rules inside a quote.
const OPENING: &str = ":is(figcaption,dt):first-child";

/// A block of a container: any element but an empty div that takes no
/// style, which the PDF and Word show nothing for (C139, C145). The HTML
/// emitter writes such a div with nothing inside, so that `:empty` holds.
macro_rules! block {
    () => {
        ":where(:not(div:empty:not([data-style])))"
    };
}

/// A container's first block, past empty divs ([`block!`]); `:where` keeps
/// the specificity of `:first-child` (C145).
const FIRST: &str = concat!(":nth-child(1 of ", block!(), ")");

/// A container's last block, past empty divs, as [`FIRST`] (C145).
const LAST: &str = concat!(":nth-last-child(1 of ", block!(), ")");

/// [`closing`]'s mirror at the top (D73, C146): the selectors of the
/// blocks at the start of `container`, its first block and at any depth a
/// first block whose ancestors up to the container are first blocks too,
/// whose space before gives way to the container's own, as Typst's flow
/// drops a block's first child's space above at every depth. The chain
/// stops at a nested list or code block in a list item (C160): HTML
/// writes a tight item's text as a bare text node, which `:nth-child`
/// does not count, so the list or code under it keeps its S. The cost: an
/// item that starts with a code block or a nested list, at the top of a
/// bordered or padded div, keeps that S as before C146.
fn opening(container: &str) -> [String; 2] {
    [
        format!("{container}>{FIRST}"),
        format!(
            "{container} {FIRST}:where(:not({container} :not({FIRST}):not({container}) *,.equation>*,li>:is(ul,ol,pre)))"
        ),
    ]
}

/// C106's mirror (D71; §0.3, C39): the selectors of the blocks at the end
/// of `container`, a quote, a callout or a spaced design div, whose space
/// after gives way to the container's own, which holds at its edge. Its
/// last child, and at any depth a last child whose ancestors up to the
/// container are last children too, as Typst's flow drops a block's last
/// child's space below at every depth; otherwise a table's margin inside
/// its figure, or a definition list's or a loose list's last paragraph's,
/// collapses out through the container's bottom. A block inside a display
/// equation keeps its margin, which centres it (`.equation>.math.display`).
/// The chain stops at a non-last block, also one of an outer container of
/// the same kind, which leaves a nested one its last child only (exception
/// 57). `:where` keeps the specificity of `container>:last-child`.
fn closing(container: &str) -> [String; 2] {
    [
        format!("{container}>{LAST}"),
        format!(
            "{container} {LAST}:where(:not({container} :not({LAST}):not({container}) *,.equation>*))"
        ),
    ]
}

/// The selectors, each limited to the document's own elements. `:where` adds
/// no specificity, so a rule keeps the specificity of the selector alone.
fn scoped(selectors: &[&str]) -> String {
    selectors
        .iter()
        .map(|selector| format!(":where([data-writer-document]) {selector}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Writes one rule for the scoped selectors; none without declarations.
fn push_rule(css: &mut String, selectors: &[&str], declarations: &[String]) {
    if !declarations.is_empty() {
        let _ = writeln!(
            css,
            "{}{{{}}}",
            scoped(selectors),
            declarations.join(";")
        );
    }
}

/// `top`'s keys laid over `base`'s, as Word's `basedOn` layers two styles.
fn layered(base: Option<&Style>, top: Option<&Style>) -> Option<Style> {
    let (Some(base), Some(top)) = (base, top) else {
        return base.or(top).cloned();
    };
    Some(Style {
        font: top.font.clone().or_else(|| base.font.clone()),
        size: top.size.or(base.size),
        line_height: top.line_height.or(base.line_height),
        color: top.color.or(base.color),
        weight: top.weight.or(base.weight),
        italic: top.italic.or(base.italic),
        align: top.align.or(base.align),
        space_before: top.space_before.or(base.space_before),
        space_after: top.space_after.or(base.space_after),
        keep_together: top.keep_together || base.keep_together,
        keep_with_next: top.keep_with_next || base.keep_with_next,
        frame: None,
        case: top.case.or(base.case),
        letter_spacing: top.letter_spacing.or(base.letter_spacing),
        indent: top.indent.or(base.indent),
        border: top.border.or(base.border),
        fill: top.fill.or(base.fill),
        padding: top.padding.or(base.padding),
    })
}

/// Rules that give writer's own elements the design's vocabulary styles
/// (design.md §8.8), as Word and the PDF apply them: headings, the contents
/// title and entries, captions, table cells, the title block and the
/// abstract. Layer 0's keys, then the user's.
pub fn vocabulary_css(design: &Design) -> String {
    let mut css = vocabulary_part(design, Part::Builtin);
    css.push_str(&vocabulary_part(design, Part::User));
    css
}

/// [`vocabulary_css`]' rules for the keys `part` holds.
fn vocabulary_part(design: &Design, part: Part) -> String {
    let units = Units::of(design);
    let style = |name: &str| {
        let key = normalise_style_key(name);
        design
            .styles
            .iter()
            .find(|(declared, _)| normalise_style_key(declared) == key)
            .map(|(declared, style)| style_part(design, declared, style, part))
    };
    let mut css = String::new();
    for level in 1..=6 {
        let Some(style) = style(&format!("Heading {level}")) else {
            continue;
        };
        let heading = format!("h{level}");
        // The document title is an `h1` of its own style, `Title`; the
        // bibliography title is a level-1 heading in Word as well.
        let selectors = if level == 1 {
            vec!["h1:where(:not(.title))", ".references-title"]
        } else {
            vec![heading.as_str()]
        };
        push_rule(&mut css, &selectors, &block_declarations(&style, units));
    }
    for level in 1..=6 {
        let Some(style) = style(&format!("Heading {level} Unlisted")) else {
            continue;
        };
        let selectors = [
            format!("h{level}.unlisted"),
            format!("h{level}.notoc"),
            format!("section.abstract h{level}"),
        ];
        let selectors: Vec<_> = selectors.iter().map(String::as_str).collect();
        push_rule(&mut css, &selectors, &block_declarations(&style, units));
    }
    let toc =
        layered(style("Heading 1").as_ref(), style("TOC Heading").as_ref());
    if let Some(style) = toc {
        push_rule(
            &mut css,
            &["p.toc-title"],
            &block_declarations(&style, units),
        );
    }
    for level in 1..=6 {
        let Some(style) = style(&format!("toc {level}")) else {
            continue;
        };
        let entry = Style { indent: None, ..style.clone() };
        let declarations = block_declarations(&entry, units);
        let list = format!("nav.toc{}>ol", ">ol>li".repeat(level - 1));
        let item = format!("{list}>li");
        if !declarations.is_empty() {
            let mut block = vec!["display:block".to_string()];
            block.extend(declarations);
            push_rule(&mut css, &[&format!("{item}>a")], &block);
        }
        // The entry's indent is from the contents' edge, as in Word and the
        // PDF: a nested list starts at its parent entry's indent and adds
        // the difference, not a list's padding.
        if let Some(mut indent) = style.indent {
            let parent = (level > 1)
                .then(|| style_indent(design, level - 1))
                .flatten()
                .unwrap_or(Pt(0.0));
            indent.left = indent.left.map(|left| Pt(left.0 - parent.0));
            let indent = Style { indent: Some(indent), ..Style::default() };
            let mut declarations = vec!["padding-inline-start:0".to_string()];
            declarations.extend(box_declarations(&indent, units));
            push_rule(&mut css, &[&list], &declarations);
        }
        // The entry's own space replaces the theme's list margins above it.
        if style.space_before.is_some() {
            push_rule(&mut css, &[&list, &item], &["margin-top:0".into()]);
        }
    }
    figure_rules(&mut css, design, part, &style);
    quote_rules(&mut css, design, part, &style);
    code_rules(&mut css, design, part, &style);
    callout_rules(&mut css, design, part, &style);
    if let Some(style) = style("Compact") {
        let mut declarations = text_declarations(&style, units);
        declarations.extend(space_declarations(
            &style, units, "padding-top", "padding-bottom",
        ));
        push_rule(&mut css, &["th", "td"], &declarations);
    }
    table_rules(&mut css, design, part);
    note_rules(&mut css, design, part, &style);
    bibliography_rules(&mut css, design, part, &style);
    // An empty cell holds one line, as every cell does in Word.
    if part == Part::Builtin {
        push_rule(
            &mut css,
            &["td:empty::before", "th:empty::before"],
            &["content:\"\\200b\"".into()],
        );
    }
    title_block_rules(&mut css, design, part, &style);
    css
}

/// The figure and caption rules for the keys `part` holds (design.md §8.8):
/// `Figure`'s spaces around every figure, each caption's text keys and the
/// gap it keeps from the figure's body, and the label's weight
/// (`[design.caption]`). A sub-figure group's caption is an image caption,
/// as in Word and the PDF.
fn figure_rules(
    css: &mut String, design: &Design, part: Part,
    style: &dyn Fn(&str) -> Option<Style>,
) {
    let units = Units::of(design);
    if let Some(figure) = style("Figure") {
        let declarations =
            space_declarations(&figure, units, "margin-top", "margin-bottom");
        push_rule(css, &["figure.figure"], &declarations);
    }
    let image = [".kind-image>figcaption", ".kind-other>figcaption"];
    let captions = [
        ("Caption", &["figcaption"][..]),
        ("Table Caption", &[".kind-table>figcaption"][..]),
        ("Image Caption", &image[..]),
    ];
    let (mut table, mut listing, mut image_gap) = (false, false, false);
    for (name, selectors) in captions {
        let Some(style) = style(name) else {
            continue;
        };
        let mut declarations = text_declarations(&style, units);
        declarations.extend(space_declarations(
            &style, units, "margin-top", "margin-bottom",
        ));
        push_rule(css, selectors, &declarations);
        let after = style.space_after.is_some();
        table |= after && name != "Image Caption";
        listing |= after && name == "Caption";
        image_gap |= style.space_before.is_some() && name != "Table Caption";
    }
    // A caption's space is the whole gap between it and the figure's body:
    // the body's own margin at that edge gives way, as a div's first and
    // last blocks do.
    let mut follow = Vec::new();
    if table {
        follow.push(".kind-table>figcaption+*");
    }
    if listing {
        follow.push(".kind-listing>figcaption+*");
    }
    if !follow.is_empty() {
        push_rule(css, &follow, &["margin-top:0".into()]);
    }
    if image_gap {
        push_rule(
            css,
            &[".kind-other>:has(+figcaption)"],
            &["margin-bottom:0".into()],
        );
    }
    // A notebook panel's subcaption, a span, in its character style (D70);
    // a div of the class stays plain (C118), and `:where` keeps a theme's
    // own `.subcaption` rule winning over layer 0's.
    if let Some(subcaption) = style("Subcaption") {
        let declarations = text_declarations(&subcaption, units);
        push_rule(css, &[":where(span).subcaption"], &declarations);
    }
    let label = design.caption.label_weight;
    let ours = Part::of_key(design, &["caption", "label_weight"]) == part;
    if let Some(weight) = label.filter(|_| ours) {
        push_rule(
            css,
            &[".caption-label"],
            &[format!("font-weight:{}", weight.0)],
        );
    }
}

/// Block quotes, definition lists and rules in their vocabulary styles
/// (design.md §8.8): Block Text on `blockquote`, whose first and last blocks
/// give way to its own spaces; Definition Term on `dt`; Definition on `dd`;
/// and Horizontal Rule on `hr`, whose own border the style's replaces.
fn quote_rules(
    css: &mut String, design: &Design, part: Part,
    style: &dyn Fn(&str) -> Option<Style>,
) {
    let units = Units::of(design);
    for (name, selector) in [
        ("Block Text", "blockquote"),
        ("Definition Term", "dt"),
        ("Definition", "dd"),
        ("Horizontal Rule", "hr"),
    ] {
        let Some(style) = style(name) else {
            continue;
        };
        if part == Part::Builtin && selector == "hr" {
            push_rule(css, &["hr"], &["border:0".into()]);
        }
        // A quote and a description hold paragraphs: theirs take the
        // style's first-line or hanging indent.
        let container = matches!(selector, "blockquote" | "dd");
        let (style, paragraphs) = if container {
            container_indent(&style, units)
        } else {
            (style, Vec::new())
        };
        let mut declarations = block_declarations(&style, units);
        if container {
            declarations.extend(heading_align(design, &style));
        }
        push_rule(css, &[selector], &declarations);
        push_rule(css, &[&format!("{selector}>p")], &paragraphs);
        if part == Part::Builtin && selector == "blockquote" {
            // A caption or a term that opens the quote's first block gives
            // way too (C106): its margin would collapse out through the
            // block's, where the PDF drops it at the quote's top.
            push_rule(
                css,
                &[&format!("blockquote>{FIRST}>{OPENING}")],
                &["margin-top:0".into()],
            );
            // Its first block gives way, the direct child and at any depth
            // (C146, C160).
            let [first, deep] = opening("blockquote");
            push_rule(css, &[&first, &deep], &["margin-top:0".into()]);
            // Its last block gives way at any depth (C127).
            let [last, deep] = closing("blockquote");
            push_rule(css, &[&last, &deep], &["margin-bottom:0".into()]);
        }
    }
}

/// Code, inline code, notebook cells and display equations in their
/// vocabulary styles and `[design.code]` (R13 §4.3, design.md §8.8; T113,
/// C12, C13, C22, C23, C25), each in the part of its keys: `Source Code` and
/// the code box on `pre`, which keeps a paragraph's spaces (none above, P
/// below) and the text colour inside a quote; line numbers in
/// `colors.muted`, in a column of max(3, digits) + 1.5 ch; a highlighted
/// line filled across the box, its padding included; a tab of 4 columns;
/// `Verbatim Char` on inline code, on the code background with 0.1em and
/// 0.3em of padding; a cell's parts P apart, its prompts in `Cell Prompt`
/// with a paragraph's spaces; standard error and error outputs on a 7% tint
/// of `colors.error` with a 1.5 pt rule in it on their left; and
/// `Equation`'s spaces around a display equation, whose box is its own.
fn code_rules(
    css: &mut String, design: &Design, part: Part,
    style: &dyn Fn(&str) -> Option<Style>,
) {
    let units = Units::of(design);
    let code = &design.code;
    let ours = |key: &str| Part::of_key(design, &["code", key]) == part;
    let source = style("Source Code");
    // The structure of a code block, where the design governs code at all.
    let governs = source.is_some() || *code != Code::default();
    if part == Part::Builtin && governs {
        let mut pre = vec!["text-align:start".into(), "tab-size:4".into()];
        if design.colors.text.is_some() {
            pre.insert(0, "color:var(--w-text)".into());
        }
        push_rule(css, &["pre"], &pre);
        push_rule(
            css,
            &["pre>code"],
            &["display:block".into(), "font:inherit".into()],
        );
        push_rule(
            css,
            &["pre .line"],
            &["display:inline-block".into(), "min-width:100%".into()],
        );
        push_rule(css, &["pre.numbered"], &["counter-reset:line".into()]);
        let mut number = vec![
            "counter-increment:line".to_string(),
            "content:counter(line)".into(),
            "display:inline-block".into(),
            format!(
                "min-width:calc(var(--_line-digits,{})*1ch)",
                CONSTANTS.line_number_digits
            ),
            format!("margin-right:{}ch", number(CONSTANTS.line_number_gap)),
        ];
        if design.colors.muted.is_some() {
            number.push("color:var(--w-muted)".into());
        }
        number.extend(["text-align:right".into(), "user-select:none".into()]);
        push_rule(css, &["pre.numbered .line::before"], &number);
    }
    if part == Part::Builtin {
        if design.colors.highlight.is_some() {
            push_rule(
                css,
                &["pre .line.highlight"],
                &["background-color:var(--w-code-highlight)".into()],
            );
        }
        // C23: the tint HTML's theme names `--w-error-bg`, else computed.
        if design.colors.error.is_some() {
            push_rule(
                css,
                &["pre.output-stream-stderr", "pre.output-error"],
                &[
                    format!(
                        "border-inline-start:{} solid var(--w-error)",
                        css_pt(CONSTANTS.error_rule)
                    ),
                    "border-start-start-radius:0".into(),
                    "border-end-start-radius:0".into(),
                    format!(
                        "background-color:var(--w-error-bg,\
                         color-mix(in srgb,var(--w-error) {}%,var(--w-bg)))",
                        CONSTANTS.error_tint
                    ),
                ],
            );
        }
        if design.text.paragraph_spacing.is_some() {
            push_rule(
                css,
                &[
                    ".cell>:last-child", ".cell-outputs>:last-child",
                    ".output>:last-child",
                ],
                &["margin-bottom:0".into()],
            );
        }
        // An equation's spaces are `Equation`'s alone.
        if style("Equation").is_some() {
            push_rule(css, &[".equation .katex-display"], &["margin:0".into()]);
        }
    }
    // A code block, a cell and a prompt keep a paragraph's spaces, and a
    // cell's parts are a paragraph apart (R13 row 3.45).
    if let Some(spacing) = design.text.paragraph_spacing
        && Part::of(design, &[&["text", "paragraph_spacing"]]) == part
    {
        let space = units.len(spacing);
        push_rule(
            css,
            &["pre", ".cell", ".cell-prompt"],
            &[format!("margin-block:0 {space}")],
        );
        push_rule(
            css,
            &[".cell-input+.cell-outputs", ".output+.output"],
            &[format!("margin-top:{space}")],
        );
    }
    let mut pre = Vec::new();
    if let Some(height) = code.line_height.filter(|_| ours("line_height"))
        && code_style_line_height(design).is_none()
    {
        pre.push(format!("line-height:{}", units.line_height(height)));
    }
    if let Some(padding) = code.padding.filter(|_| ours("padding")) {
        let mut sides = Vec::new();
        for (side, value) in [
            ("top", padding.top),
            ("inline-end", padding.right),
            ("bottom", padding.bottom),
            ("inline-start", padding.left),
        ] {
            if let Some(value) = value {
                pre.push(format!("padding-{side}:{}", units.len(value)));
                if side.starts_with("inline") {
                    sides.push((side, units.len(value)));
                }
            }
        }
        // The highlighted line's fill spans the box (R13 rows 3.18-3.19).
        let mut bar = Vec::new();
        for (side, value) in &sides {
            bar.push(format!("margin-{side}:-{value}"));
            bar.push(format!("padding-{side}:{value}"));
        }
        push_rule(css, &["pre .line.highlight"], &bar);
    }
    if let Some(radius) = code.radius.filter(|_| ours("radius")) {
        pre.push(format!("border-radius:{}", units.len(radius)));
    }
    let background = code
        .background
        .filter(|_| ours("background"))
        .map(|color| format!("background-color:{}", units.color(color)));
    pre.extend(background.clone());
    if let Some(source) = source {
        pre.extend(block_declarations(&source, units));
    }
    push_rule(css, &["pre"], &pre);
    let verbatim = style("Verbatim Char");
    let mut inline = Vec::new();
    if part == Part::Builtin && (governs || verbatim.is_some()) {
        inline.push(format!(
            "padding:{} {}",
            em(CONSTANTS.inline_code_padding_y),
            em(CONSTANTS.inline_code_padding_x)
        ));
        inline.push(format!(
            "border-radius:{}",
            em(CONSTANTS.inline_code_radius)
        ));
    }
    inline.extend(background);
    if let Some(verbatim) = verbatim {
        inline.extend(text_declarations(&verbatim, units));
    }
    push_rule(css, &[":not(pre)>code"], &inline);
    if let Some(prompt) = style("Cell Prompt") {
        push_rule(css, &[".cell-prompt"], &block_declarations(&prompt, units));
    }
    if let Some(equation) = style("Equation") {
        push_rule(css, &[".equation"], &block_declarations(&equation, units));
    }
}

/// `Source Code`'s line height, whichever layer set it: the code's own
/// line box, before `[design.code] line_height` (as the PDF reads them).
fn code_style_line_height(design: &Design) -> Option<LineHeight> {
    let key = normalise_style_key("Source Code");
    design
        .styles
        .iter()
        .find(|(declared, _)| normalise_style_key(declared) == key)
        .and_then(|(_, style)| style.line_height)
}

/// Callouts in `Callout`, `Callout Title` and `[design.callout]` (R13
/// §4.3, D26; T113, C24), each in the part of its keys: the callout's
/// spaces, its padding and its kind's bar at the text's start (the left,
/// the right in a right-to-left page, D62), drawn as a
/// background `border_width` wide so that the text sits exactly the bar and
/// the padding in, as in Word and the PDF (a CSS border would snap to whole
/// device pixels); a tint of the kind's colour behind it when `fill` is
/// above 0; the title in `Callout Title`. The bar's colour is the kind's
/// token, `--w-callout-other` for a kind without one.
fn callout_rules(
    css: &mut String, design: &Design, part: Part,
    style: &dyn Fn(&str) -> Option<Style>,
) {
    let units = Units::of(design);
    let callout = &design.callout;
    let ours = |key: &str| Part::of_key(design, &["callout", key]) == part;
    let governs = style("Callout").is_some() || *callout != Callouts::default();
    if part == Part::Builtin {
        let colours = &design.colors.callout;
        for (kind, colour) in [
            ("other", colours.other),
            ("note", colours.note),
            ("tip", colours.tip),
            ("important", colours.important),
            ("warning", colours.warning),
            ("caution", colours.caution),
        ] {
            if colour.is_none() {
                continue;
            }
            let selector = if kind == "other" {
                ".callout".to_string()
            } else {
                format!(".callout-{kind}")
            };
            push_rule(
                css,
                &[&selector],
                &[format!("--_callout:var(--w-callout-{kind})")],
            );
        }
    }
    if part == Part::Builtin && governs {
        push_rule(
            css,
            &[&format!(".callout>{FIRST}")],
            &["margin-top:0".into()],
        );
        // A last block's margin, which would add to the padding inside the
        // box, gives way at any depth, as in a quote (C127).
        let [last, deep] = closing(".callout");
        push_rule(css, &[&last, &deep], &["margin-bottom:0".into()]);
    }
    let mut declarations = Vec::new();
    if let Some(callout_style) = style("Callout") {
        let (callout_style, paragraphs) =
            container_indent(&callout_style, units);
        declarations.extend(block_declarations(&callout_style, units));
        declarations.extend(heading_align(design, &callout_style));
        // The title is a paragraph of the callout, as in Word, where its
        // style is a character style; `:where` lets its own rule win.
        push_rule(css, &[":where(.callout)>p"], &paragraphs);
    }
    let width = callout.border_width.unwrap_or(Pt(0.0));
    if let Some(padding) = callout.padding.filter(|_| ours("padding")) {
        for (side, value) in [
            ("top", padding.top),
            ("inline-end", padding.right),
            ("bottom", padding.bottom),
            ("inline-start", padding.left),
        ] {
            if let Some(value) = value {
                let value = if side == "inline-start" {
                    Pt(value.0 + width.0)
                } else {
                    value
                };
                declarations
                    .push(format!("padding-{side}:{}", units.len(value)));
            }
        }
    }
    if ours("border_width") && width.0 > 0.0 {
        declarations.extend([
            "background-image:linear-gradient(var(--_callout),var(--_callout))"
                .into(),
            format!("background-size:{} 100%", units.len(width)),
            "background-repeat:no-repeat".into(),
            "print-color-adjust:exact".into(),
            "-webkit-print-color-adjust:exact".into(),
        ]);
    }
    if let Some(fill) = callout.fill.filter(|fill| *fill > 0.0 && ours("fill"))
    {
        let percent = (fill.min(1.0) * 1000.0).round() / 10.0;
        declarations.push(format!(
            "background-color:color-mix(in srgb,var(--_callout) {percent}%,transparent)"
        ));
    }
    if let Some(radius) =
        callout.radius.filter(|radius| radius.0 > 0.0 && ours("radius"))
    {
        declarations.push(format!("border-radius:{}", units.len(radius)));
    }
    push_rule(css, &[".callout"], &declarations);
    // A background has no logical position.
    if ours("border_width") && width.0 > 0.0 {
        push_rule(
            css,
            &[".callout:dir(rtl)"],
            &["background-position-x:100%".into()],
        );
    }
    if let Some(title) = style("Callout Title") {
        push_rule(css, &[".callout-title"], &block_declarations(&title, units));
    }
}

/// Tables in `[design.table]` (R13 §3.4 M10; T114, D30, D31, C31-C39), each
/// declaration in the part of its keys; `Compact`'s rule gives the cells
/// their spaces above and below and their alignment (C33). The rules
/// collapse: the outer rule above and below the table and the header rule
/// under the head rows, in `rule_color` (the text's where unset), lie
/// between the table's margin and the cells' padding, so that a row's pitch
/// counts them as Word's borders do, and none is drawn below a foot (C36).
/// A table of head rows only has no header rule, the outer rule ending it,
/// as the PDF's and Word's (a body or a foot row after the head keeps it);
/// `:where` keeps the selector as weak as `thead` for a theme's own rules.
/// A full-width table shares the text width by its content (CSS's automatic
/// layout, D30), one as wide as its content is `auto`, and one whose columns
/// all have widths the emitter makes their sum wide (C37). The x inset is
/// beside every cell's text; the head rows and the header cells in the body
/// take `header_weight` (D31), the head rows `header_fill`; cells are
/// top-aligned (C32). The space around a table is its margin (C31), also
/// after a loose item's text, whose list rule would make it S (C39); at a
/// notebook output's edge the cell's own spaces hold (C39).
fn table_rules(css: &mut String, design: &Design, part: Part) {
    let table = &design.table;
    if *table == Tables::default() {
        return;
    }
    let units = Units::of(design);
    let ours = |paths: &[&[&str]]| Part::of(design, paths) == part;
    let colour = table
        .rule_color
        .map_or_else(|| "currentColor".into(), |colour| units.color(colour));
    let line = |width: Pt| {
        if width.0 > 0.0 {
            format!("{} solid {colour}", css_pt(width))
        } else {
            "none".into()
        }
    };
    let mut whole = Vec::new();
    if part == Part::Builtin {
        whole.push("border-collapse:collapse".to_string());
    }
    if let Some(width) = table.width.filter(|_| ours(&[&["table", "width"]])) {
        let width = match width {
            TableWidth::Full => "100%",
            TableWidth::Content => "auto",
        };
        whole.push(format!("width:{width}"));
    }
    let before = table
        .space_before
        .filter(|_| ours(&[&["table", "space_before"]]))
        .map(|space| format!("margin-top:{}", units.len(space)));
    whole.extend(before.clone());
    if let Some(space) =
        table.space_after.filter(|_| ours(&[&["table", "space_after"]]))
    {
        whole.push(format!("margin-bottom:{}", units.len(space)));
    }
    let rule =
        |key: &str| ours(&[&["table", "rules", key], &["table", "rule_color"]]);
    if let Some(outer) = table.rules.outer.filter(|_| rule("outer")) {
        whole.push(format!("border-top:{}", line(outer)));
        whole.push(format!("border-bottom:{}", line(outer)));
    }
    push_rule(css, &["table"], &whole);
    if let Some(header) = table.rules.header.filter(|_| rule("header")) {
        push_rule(
            css,
            &["thead:where(:not(:last-child))"],
            &[format!("border-bottom:{}", line(header))],
        );
    }
    let mut cells = Vec::new();
    if part == Part::Builtin {
        cells.push("vertical-align:top".to_string());
    }
    if let Some(inset) =
        table.inset_x.filter(|_| ours(&[&["table", "inset_x"]]))
    {
        cells.push(format!("padding-inline:{}", units.len(inset)));
    }
    push_rule(css, &["th", "td"], &cells);
    let head = ["th", "thead td"];
    if let Some(weight) =
        table.header_weight.filter(|_| ours(&[&["table", "header_weight"]]))
    {
        push_rule(css, &head, &[format!("font-weight:{}", weight.0)]);
    }
    if let Some(fill) =
        table.header_fill.filter(|_| ours(&[&["table", "header_fill"]]))
    {
        push_rule(
            css,
            &["thead th", "thead td"],
            &[format!("background-color:{}", units.color(fill))],
        );
    }
    // A loose item's text is a paragraph: the table under it keeps its own
    // space, larger than P, where a tight item's text has S below it (C4).
    if let Some(before) = before {
        push_rule(css, &[":is(ul,ol):has(>li>p)>li>table"], &[before]);
    }
    // An output scrolls on narrow screens, which keeps its first table's
    // space from collapsing through it: the output's edge is the cell's
    // (C39). Its last block's space is the notebook rules' already.
    if part == Part::Builtin && table.space_before.is_some() {
        push_rule(
            css,
            &[".output>table:first-child"],
            &["margin-top:0".into()],
        );
    }
}

/// The blocks of an endnote that stand the note gap apart (D33): its
/// paragraphs, lists and quotes. Code, tables, callouts, equations and
/// figures keep their own spaces.
const NOTE_BLOCKS: &str = ":is(p,ul,ol,dl,blockquote)";

/// A div in an endnote, a design div's included (C75): its blocks are the
/// note's, the note gap apart and from the blocks around it, as in the PDF
/// and Word. A display equation's div is no such div.
const NOTE_DIV: &str = "div:not(.equation)";

/// The blocks of [`NOTE_BLOCKS`] and a [`NOTE_DIV`]: what stands the note
/// gap from a block after it.
const NOTE_FLOW: &str = ":is(p,ul,ol,dl,blockquote,div:not(.equation))";

/// The endnotes and their marks for the keys `part` holds (R13 §3.4 M12;
/// T115, C45, C51, D33). HTML's notes stay a numbered list after the body,
/// with back-links (design.md §0.4 exception 1), in `Footnote Text`'s text
/// keys on the body's line height; the separator above them is
/// `[design.footnotes]`'s, `length` of the text width from the left, `width`
/// thick in `color`, `clearance` above it and `gap` below; two notes are
/// `gap` apart, and so are a note's paragraphs, lists and quotes, the
/// blocks of a quote in a note (D33, C52) and those of a div in a note,
/// which the gap separates from the blocks around it too (C75): its own
/// space, a design div's, holds where larger, as CSS collapses the gap
/// with it (design.md exception 33). The separator is a border, which
/// forced colours keep and Chrome draws at least a whole pixel thick
/// (exception 27). The marks in the body take `Footnote Reference`'s text
/// keys, raised as [`mark_raise_rules`] says, and neither they nor the
/// back-links grow a line (C45); both keep the text colour (`link_rules`,
/// C44).
fn note_rules(
    css: &mut String, design: &Design, part: Part,
    style: &dyn Fn(&str) -> Option<Style>,
) {
    let units = Units::of(design);
    let notes = &design.footnotes;
    let ours = |keys: &[&str]| {
        let paths: Vec<[&str; 3]> =
            keys.iter().map(|key| ["footnotes", "separator", *key]).collect();
        let paths: Vec<&[&str]> = paths.iter().map(|path| &path[..]).collect();
        Part::of(design, &paths) == part
    };
    let text = style("Footnote Text");
    let mark = style("Footnote Reference");
    // Where the design governs notes at all.
    let governs =
        text.is_some() || mark.is_some() || *notes != Footnotes::default();
    if let Some(text) = text {
        let mut declarations = text_declarations(&text, units);
        declarations.extend(heading_align(design, &text));
        push_rule(css, &[".footnotes"], &declarations);
        // Its left and right indents move each note, as in Word and the
        // PDF; its first-line indent places the number there (D32), which
        // HTML's numbered list keeps in its own column (exception 1).
        let indent = text.indent.unwrap_or_default();
        let mut sides = Vec::new();
        for (side, value) in
            [("inline-start", indent.left), ("inline-end", indent.right)]
        {
            if let Some(value) = value {
                sides.push(format!("margin-{side}:{}", units.len(value)));
            }
        }
        push_rule(css, &[".footnotes>ol>li"], &sides);
    }
    if let Some(mark) = mark {
        let mark = Style { line_height: None, ..mark };
        push_rule(css, &[".footnote-ref"], &text_declarations(&mark, units));
    }
    mark_raise_rules(css, design, part);
    if part == Part::Builtin && governs {
        push_rule(
            css,
            &[".footnote-ref", ".footnote-back"],
            &["line-height:0".into()],
        );
    }
    let mut rule = Vec::new();
    if let Some(separator) = notes.separator {
        if part == Part::Builtin {
            rule.push("margin-inline:0 auto".to_string());
            rule.push("border:0".to_string());
        }
        if let Some(length) = separator.length.filter(|_| ours(&["length"])) {
            rule.push(format!("width:{}%", number(length * 100.0)));
        }
        if ours(&["width", "color"]) {
            // A design without layer 0's key takes layer 0's, as Word does.
            let builtin =
                defaults::builtin().footnotes.separator.unwrap_or_default();
            if let Some(width) = separator.width.or(builtin.width) {
                let colour = separator.color.or(builtin.color).map_or_else(
                    || "currentColor".into(),
                    |colour| units.color(colour),
                );
                rule.push(format!(
                    "border-top:{} solid {colour}",
                    css_pt(width)
                ));
            }
        }
    }
    let key = |name: &str| Part::of(design, &[&["footnotes", name]]) == part;
    if let Some(clearance) = notes.clearance.filter(|_| key("clearance")) {
        rule.push(format!("margin-top:{}", units.len(clearance)));
    }
    let gap = notes.gap.filter(|_| key("gap")).map(|gap| units.len(gap));
    if let Some(gap) = &gap {
        rule.push(format!("margin-bottom:{gap}"));
    }
    push_rule(css, &[".footnotes>hr"], &rule);
    let blocks = format!(".footnotes>ol>li>{NOTE_BLOCKS}");
    // A loose list's items (a list whose items hold paragraphs, C150) and
    // the blocks after an item's first paragraph are paragraphs of the
    // note too, where the body's stand P apart; a tight list's items stay
    // S apart. So are the blocks of a quote in a note (C52), as in the PDF
    // and Word.
    let loose = ".footnotes>ol>li :is(ul,ol):has(>li>p)>li";
    let quoted = format!(".footnotes>ol>li blockquote>{NOTE_BLOCKS}");
    // A div's blocks too (C75), and the blocks before and after a div: the
    // gap goes on the block after it, or on the div's first block, so that
    // a design div's own space stays on the div.
    let flow = format!(".footnotes>ol>li>{NOTE_FLOW}");
    let divided = format!(".footnotes>ol>li {NOTE_DIV}>{NOTE_FLOW}");
    let inner = format!(".footnotes>ol>li {NOTE_DIV}>{NOTE_BLOCKS}");
    if let Some(gap) = gap {
        push_rule(
            css,
            &[
                ".footnotes>ol>li+li",
                &format!("{flow}+{NOTE_BLOCKS}"),
                &format!("{flow}+{NOTE_DIV}>:first-child"),
                &format!("{loose}+li"),
                &format!("{loose}>{NOTE_BLOCKS}+{NOTE_BLOCKS}"),
                &format!("{quoted}+{NOTE_BLOCKS}"),
                &format!("{divided}+{NOTE_BLOCKS}"),
                &format!("{divided}+{NOTE_DIV}>:first-child"),
            ],
            &[format!("margin-top:{gap}")],
        );
    }
    // The gap is the whole space between two notes and between two blocks
    // of one: the margin below a note's last block, and below a paragraph,
    // list or quote that another block follows, in the note, in its quote
    // or in its div, and below a div's last block, gives way to it.
    if part == Part::Builtin && notes.gap.is_some() {
        push_rule(
            css,
            &[
                ".footnotes>ol>li>:last-child",
                &format!("{blocks}:has(+{NOTE_FLOW})"),
                &format!("{loose}>{NOTE_BLOCKS}"),
                &format!("{quoted}:has(+{NOTE_BLOCKS})"),
                &format!("{inner}:has(+{NOTE_FLOW})"),
                &format!(".footnotes>ol>li {NOTE_DIV}>:last-child"),
            ],
            &["margin-bottom:0".into()],
        );
    }
}

/// The marks' raise for the keys `part` holds (D36): `[design.footnotes]
/// raise` as a `vertical-align` length, where `super` takes the browser's
/// own offset, at the size of the text around the mark, as the PDF and Word
/// take it. `.footnote-ref` has the raise at the body's size; a place in
/// [`mark_places`] whose style's size gives another raise than the place
/// whose rule it would otherwise take has its own rule. An em raise follows
/// those sizes, so its rules go with their keys too; a length raises every
/// mark alike.
fn mark_raise_rules(css: &mut String, design: &Design, part: Part) {
    let Some(raise) = design.footnotes.raise else {
        return;
    };
    let units = Units::of(design);
    let em = matches!(raise, Raise::Em(_));
    let style = |name: &str| {
        let key = normalise_style_key(name);
        design
            .styles
            .iter()
            .find(|(declared, _)| normalise_style_key(declared) == key)
    };
    let size = |name: &str| style(name).and_then(|(_, style)| style.size);
    // The rule for `selectors`, when the raise, and for an em raise the
    // body's size and the sizes of the styles `names`, are `part`'s.
    let mut rule = |selectors: &[&str], length: Pt, names: &[&str]| {
        let mut paths = vec![vec!["footnotes", "raise"]];
        if em {
            paths.push(vec!["text", "size"]);
            for (declared, _) in names.iter().filter_map(|&name| style(name)) {
                paths.push(vec!["styles", declared.as_str(), "size"]);
            }
        }
        let paths: Vec<&[&str]> = paths.iter().map(Vec::as_slice).collect();
        if Part::of(design, &paths) == part {
            let length = units.len(length);
            push_rule(css, selectors, &[format!("vertical-align:{length}")]);
        }
    };
    let body = design.text.size.unwrap_or_else(defaults::text_size);
    rule(&[".footnote-ref"], raise.at(body), &[]);
    if !em {
        return;
    }
    for (name, parent, selectors) in mark_places() {
        let outer = parent.as_deref().and_then(size).unwrap_or(body);
        let own = size(&name).unwrap_or(outer);
        if raise.at(own) == raise.at(outer) {
            continue;
        }
        let selectors: Vec<String> = selectors
            .iter()
            .map(|selector| format!("{selector} .footnote-ref"))
            .collect();
        let selectors: Vec<&str> =
            selectors.iter().map(String::as_str).collect();
        let mut names = vec![name.as_str()];
        names.extend(parent.as_deref());
        rule(&selectors, raise.at(own), &names);
    }
}

/// Superscripts and subscripts for the keys `part` holds (D54, C87):
/// `[design.text] script_size` of the text they sit in, raised by
/// `superscript_raise` or lowered by `subscript_lower`, each rounded to
/// 0.5 pt, half up, as the PDF and Word round them ([`Raise::at`]), with no
/// line grown. A registered property carries each element's own size to its
/// scripts, which take their parent's; the small nudge makes `round()`, which
/// rounds a tie up, round a length that is a tie in points up. The step is
/// 0.5 pt in rem of `text.size`, so that the screen scales the printed
/// values as it scales every design length and a note mark (D8). The marks'
/// own rules ([`mark_raise_rules`]) outrank these.
fn script_rules(css: &mut String, design: &Design, part: Part) {
    let text = &design.text;
    let scripts = [
        ("script_size", text.script_size, ":is(sup,sub)", "font-size"),
        ("superscript_raise", text.superscript_raise, "sup", "vertical-align"),
        ("subscript_lower", text.subscript_lower, "sub", "vertical-align"),
    ];
    if scripts.iter().all(|(_, value, ..)| value.is_none()) {
        return;
    }
    let units = Units::of(design);
    if part == Part::Builtin {
        css.push_str(
            "@property --_script-base{syntax:\"<length>\";inherits:true;\
             initial-value:0px}\n",
        );
        push_rule(css, &["*"], &["--_script-base:1em".into()]);
        push_rule(
            css,
            &[":is(sup,sub)"],
            &["--_script-base:inherit".into(), "line-height:0".into()],
        );
    }
    let step = units.size.map_or_else(
        || css_pt(CONSTANTS.size_step),
        |size| format!("calc(1rem/{})", number(size.0 * 2.0)),
    );
    for (key, value, selector, property) in scripts {
        let Some(value) = value else {
            continue;
        };
        // An em value rounds at the text's size, whose step is in rem.
        let mut paths = vec![["text", key]];
        if matches!(value, Raise::Em(_)) {
            paths.push(["text", "size"]);
        }
        let paths: Vec<&[&str]> = paths.iter().map(|path| &path[..]).collect();
        if Part::of(design, &paths) != part {
            continue;
        }
        let length = match value {
            Raise::Em(em) => format!(
                "round(calc({} * var(--_script-base) + 0.001pt),{step})",
                number(em)
            ),
            Raise::Pt(_) => units.len(value.at(Pt(0.0))),
        };
        // A subscript's shift is a drop.
        let length = if key == "subscript_lower" {
            format!("calc(-1 * {length})")
        } else {
            length
        };
        push_rule(css, &[selector], &[format!("{property}:{length}")]);
    }
}

/// The places a mark can sit in text of a style that may set its own size
/// (D36): each style, the style whose place a mark there otherwise takes
/// its rule from in the cascade (none: `.footnote-ref`'s), and the
/// selectors the vocabulary gives the style (`vocabulary_part`,
/// `title_block_rules`, `figure_rules`, `quote_rules`, `note_rules`).
fn mark_places() -> Vec<(String, Option<String>, Vec<String>)> {
    let mut places = Vec::new();
    for level in 1..=6 {
        // The bibliography title is a level-1 heading, as in Word.
        let selectors = if level == 1 {
            vec!["h1:where(:not(.title))".into(), ".references-title".into()]
        } else {
            vec![format!("h{level}")]
        };
        places.push((format!("Heading {level}"), None, selectors));
    }
    for level in 1..=6 {
        places.push((
            format!("Heading {level} Unlisted"),
            Some(format!("Heading {level}")),
            vec![
                format!("h{level}.unlisted"),
                format!("h{level}.notoc"),
                format!("section.abstract h{level}"),
            ],
        ));
    }
    let image = [".kind-image>figcaption", ".kind-other>figcaption"];
    for (name, parent, selectors) in [
        ("Title", None, &[".title"][..]),
        ("Subtitle", None, &["p.subtitle"][..]),
        ("Caption", None, &["figcaption"][..]),
        ("Table Caption", Some("Caption"), &[".kind-table>figcaption"][..]),
        ("Image Caption", Some("Caption"), &image[..]),
        ("Block Text", None, &["blockquote"][..]),
        ("Compact", None, &["th", "td"][..]),
        ("Footnote Text", None, &[".footnotes"][..]),
    ] {
        places.push((
            name.into(),
            parent.map(Into::into),
            selectors.iter().map(|&selector| selector.into()).collect(),
        ));
    }
    places
}

/// The bibliography's entries for the keys `part` holds (R13 §4.3; T115,
/// C47, C51): `Bibliography`'s keys on each entry, whose hanging indent is
/// also the label column of a numeric style. A label sits in that column,
/// or runs as wide as it is where it is wider, and the entry's text and its
/// later lines start at the column; an author-date style's entries hang by
/// the indent alone, and one that does not hang stays flush.
fn bibliography_rules(
    css: &mut String, design: &Design, part: Part,
    style: &dyn Fn(&str) -> Option<Style>,
) {
    let units = Units::of(design);
    let Some(entry) = style("Bibliography") else {
        return;
    };
    let column = entry.indent.and_then(|indent| indent.hanging);
    let indent = entry.indent.map(|indent| Indent { hanging: None, ..indent });
    let declarations = block_declarations(&Style { indent, ..entry }, units);
    push_rule(css, &[".csl-entry"], &declarations);
    let column =
        column.filter(|column| column.0 > 0.0).map(|column| units.len(column));
    let (mut label, mut text) = (Vec::new(), Vec::new());
    if part == Part::Builtin {
        push_rule(
            css,
            &[".csl-entry::after"],
            &["content:\"\";display:block;clear:both".into()],
        );
        label.push("float:inline-start".to_string());
        label.push("text-indent:0".to_string());
        text.push("text-indent:0".to_string());
    }
    if let Some(column) = &column {
        label.push(format!("min-width:{column}"));
        text.push(format!("margin-inline-start:{column}"));
    }
    push_rule(css, &[".csl-left-margin"], &label);
    push_rule(css, &[".csl-right-inline"], &text);
    if let Some(column) = column {
        push_rule(
            css,
            &[".hanging-indent .csl-entry"],
            &[format!("padding-inline-start:{column};text-indent:-{column}")],
        );
        push_rule(
            css,
            &[".hanging-indent .csl-left-margin"],
            &[format!("margin-inline-start:-{column}")],
        );
    }
    if part == Part::Builtin {
        push_rule(
            css,
            &[".hanging-indent .csl-right-inline"],
            &["margin-inline-start:0".into()],
        );
    }
}

/// The left indent of the contents entries at `level`, as the design sets
/// it, whichever layer set it.
fn style_indent(design: &Design, level: usize) -> Option<Pt> {
    let key = normalise_style_key(&format!("toc {level}"));
    design
        .styles
        .iter()
        .find(|(declared, _)| normalise_style_key(declared) == key)
        .and_then(|(_, style)| style.indent)
        .and_then(|indent| indent.left)
}

/// The title block's rules for the keys `part` holds: each part's style,
/// the authors' runs and the rule that closes the block
/// (`[design.title_block]`). Each part has its own alignment, as in Word,
/// where none is based on `Title`.
fn title_block_rules(
    css: &mut String, design: &Design, part: Part,
    style: &dyn Fn(&str) -> Option<Style>,
) {
    let units = Units::of(design);
    let part_style = |name: &str| style(name).unwrap_or_default();
    push_rule(
        css,
        &[".title"],
        &block_declarations(&part_style("Title"), units),
    );
    push_rule(
        css,
        &["p.subtitle"],
        &block_declarations(&part_style("Subtitle"), units),
    );
    // The authors share one block, one author under another as in the PDF
    // and Word (D58): its edges take the style's spaces, and each author's
    // own margin gives way to them.
    let author = part_style("Author");
    let mut declarations = text_declarations(&author, units);
    if author.space_before.is_some() {
        declarations.push("margin-top:0".into());
    }
    if author.space_after.is_some() {
        declarations.push("margin-bottom:0".into());
    }
    push_rule(css, &["p.author"], &declarations);
    let authors =
        space_declarations(&author, units, "margin-top", "margin-bottom");
    push_rule(css, &[".authors"], &authors);
    push_rule(
        css,
        &["p.date"],
        &block_declarations(&part_style("Date"), units),
    );
    // The abstract's title sits inside the abstract's indent, as Word's
    // `Abstract Title` is based on `Abstract`.
    let (abstract_style, paragraphs) =
        container_indent(&part_style("Abstract"), units);
    let mut declarations = block_declarations(&abstract_style, units);
    declarations.extend(heading_align(design, &abstract_style));
    push_rule(css, &["section.abstract"], &declarations);
    // `:where` lets `Abstract Title`'s own indent win over the one it
    // inherits.
    push_rule(css, &[":where(section.abstract)>p"], &paragraphs);
    push_rule(
        css,
        &[".abstract-title"],
        &block_declarations(&part_style("Abstract Title"), units),
    );
    let block = &design.title_block;
    let ours = |key: &str| Part::of_key(design, &["title_block", key]) == part;
    if let Some(weight) = block.name_weight.filter(|_| ours("name_weight")) {
        push_rule(
            css,
            &[".author-name"],
            &[format!("font-weight:{}", weight.0)],
        );
    }
    let mut contact = Vec::new();
    if let Some(size) =
        block.affiliation_size.filter(|_| ours("affiliation_size"))
    {
        contact.push(format!("font-size:{}", units.len(size)));
    }
    if let Some(color) =
        block.affiliation_color.filter(|_| ours("affiliation_color"))
    {
        contact.push(format!("color:{}", units.color(color)));
    }
    push_rule(
        css,
        &[".author-affiliation", ".author-email", ".author-id"],
        &contact,
    );
    // The rule goes under the block's last part, before the abstract: the
    // gap above it as that part's padding, the space after as its margin.
    let mut rule = Vec::new();
    let width = block.rule_width.filter(|width| width.0 > 0.0);
    if ours("rule_width") || ours("rule_color") {
        if let Some(width) = width {
            let color = block.rule_color.map_or_else(
                || "currentColor".into(),
                |color| units.color(color),
            );
            rule.push(format!("border-bottom:{} solid {color}", css_pt(width)));
        } else if block.rule_width.is_some() && ours("rule_width") {
            // A zero width removes a rule a part before drew.
            rule.push("border-bottom:0".into());
        }
    }
    if let Some(gap) = block.rule_gap.filter(|_| ours("rule_gap")) {
        rule.push(format!("padding-bottom:{}", units.len(gap)));
    }
    if let Some(after) = block.space_after.filter(|_| ours("space_after")) {
        rule.push(format!("margin-bottom:{}", units.len(after)));
    }
    push_rule(
        css,
        &[".title-block>:nth-last-child(1 of .title,.subtitle,.authors,.date)"],
        &rule,
    );
}

/// A page furniture slot exposed to HTML templates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FurnitureSlot {
    /// The page header.
    Header,
    /// The page footer.
    Footer,
}

/// Which page class a furniture helper renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FurnitureVariant {
    /// The first printed page or continuous screen page.
    First,
    /// The continuation pages.
    Rest,
}

impl FurnitureSlot {
    fn name(self) -> &'static str {
        match self {
            Self::Header => "header",
            Self::Footer => "footer",
        }
    }

    fn slot(self, design: &Design) -> Option<&crate::design::Slot> {
        match self {
            Self::Header => design.page.header.as_ref(),
            Self::Footer => design.page.footer.as_ref(),
        }
    }

    /// Whether only layer 0 set this slot: its print boxes may precede the
    /// theme (D16).
    fn is_builtin(self, design: &Design) -> bool {
        design.is_builtin(&["page", self.name()])
    }

    /// Whether a layer above layer 0 gave this slot content of its own: a
    /// key under it other than an empty `first` or `rest`, which only
    /// removes a variant of layer 0's slot. Only such a slot shows on
    /// screen (R13 D40) and may print fixed.
    fn on_screen(self, design: &Design) -> bool {
        design.origins.iter().any(|(key, origin)| {
            let under =
                key.len() >= 2 && key[0] == "page" && key[1] == self.name();
            // A leaf at a variant is an empty table: a non-empty one has
            // deeper leaves.
            let trim =
                key.len() == 3 && matches!(key[2].as_str(), "first" | "rest");
            *origin != crate::design::Origin::Builtin && under && !trim
        })
    }

    /// The part that holds this slot's print boxes: layer 0's while no
    /// layer above set the slot or its offset.
    fn part(self, design: &Design) -> Part {
        let offset = match self {
            Self::Header => "header_offset",
            Self::Footer => "footer_offset",
        };
        if self.is_builtin(design) && !design.is_user(&["page", offset]) {
            Part::Builtin
        } else {
            Part::User
        }
    }
}

impl FurnitureVariant {
    fn name(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Rest => "rest",
        }
    }

    fn furniture(
        self, slot: &crate::design::Slot,
    ) -> Option<&crate::design::Furniture> {
        match self {
            Self::First => slot.first.as_ref(),
            Self::Rest => slot.rest.as_ref(),
        }
    }
}

/// Escaped screen markup for one declared furniture variant; none for a
/// slot whose content only layer 0 set, such as the built-in page number,
/// which a continuous screen page has no use for (R13 D40) and print still
/// has. The lines take the `Header` or `Footer` style's font and line
/// height when it sets them, as the margin boxes, the PDF and Word do (D39);
/// fixed print mode prints this markup.
pub fn furniture_html(
    design: &Design, sizing: &Sizing, slot: FurnitureSlot,
    variant: FurnitureVariant, targets: &mut Targets<'_>,
) -> Result<String> {
    use super::emit::escape;
    use crate::design::RulePosition;
    if !design.declared || !slot.on_screen(design) {
        return Ok(String::new());
    }
    let Some(furniture) =
        slot.slot(design).and_then(|slot| variant.furniture(slot))
    else {
        return Ok(String::new());
    };
    let mut props = vec![
        format!("font-weight:{}", furniture.weight.0),
        format!(
            "font-style:{}",
            if furniture.italic { "italic" } else { "normal" }
        ),
    ];
    if let Some(size) = furniture.size {
        props.push(format!("font-size:{}", css_pt(size)));
    }
    if let Some(color) = furniture.color {
        props.push(format!("color:{}", css_color(color)));
    }
    // Only what the style sets: else the body's, inherited.
    let style = slot_style(design, slot);
    if style.is_some_and(|style| style.font.is_some())
        && let Some(family) = slot_family(design, style)
    {
        props.push(format!(
            "font-family:{},system-ui,sans-serif",
            css_string(&family)
        ));
    }
    if let Some(height) = style.and_then(|style| style.line_height) {
        props.push(format!("line-height:{}", css_line_height(height)));
    }
    let mut html = format!(
        "<div class=\"w-furniture w-{} w-{}-{}\" data-align=\"{}\" style=\"{}\">",
        slot.name(),
        slot.name(),
        variant.name(),
        furniture_align(furniture.align),
        escape(&props.join(";")),
    );
    if let Some(rule) =
        furniture.rule.filter(|rule| rule.position == RulePosition::Above)
    {
        html.push_str(&rule_html(rule));
    }
    if let Some(image) = &furniture.image {
        let mut style = Vec::new();
        // Without a width the image has its natural size, which the
        // theme's `img{max-width:100%}` clamps to the text width. An SVG
        // sized by its content takes the view the PDF draws it in.
        let header = slot == FurnitureSlot::Header;
        let natural = design_image_size(&sizing.furniture(header), &image.path);
        let mut url = file_url(&image.path, targets)?;
        if let Some(width) = image.width.or(natural.map(|size| size.width)) {
            style.push(format!("width:{}", css_pt(width)));
        }
        if let Some((view, ratio)) = super::emit::svg_view(&url, natural, None)
        {
            url = view;
            style.push(ratio);
        }
        if let Some(align) = image.align {
            style.push(format!("justify-self:{}", furniture_align(align)));
        }
        style.push(format!("margin-bottom:{}", image_gap(image.gap)));
        let _ = write!(
            html,
            "<img class=\"w-furniture-image\" src=\"{}\" alt=\"\"",
            escape(&url)
        );
        if !style.is_empty() {
            let _ = write!(html, " style=\"{}\"", escape(&style.join(";")));
        }
        html.push('>');
    }
    for (lines, class) in [
        (&furniture.lines, "w-furniture-lines"),
        (&furniture.right_lines, "w-furniture-lines w-furniture-right"),
    ] {
        if lines.is_empty() {
            continue;
        }
        let _ = write!(html, "<div class=\"{class}\">");
        for line in lines {
            let mut props = Vec::new();
            if let Some(weight) = line.weight {
                props.push(format!("font-weight:{}", weight.0));
            }
            if let Some(italic) = line.italic {
                props.push(format!(
                    "font-style:{}",
                    if italic { "italic" } else { "normal" }
                ));
            }
            if let Some(size) = line.size {
                props.push(format!("font-size:{}", css_pt(size)));
            }
            if let Some(color) = line.color {
                props.push(format!("color:{}", css_color(color)));
            }
            html.push_str("<p class=\"w-furniture-line\"");
            if !props.is_empty() {
                let _ = write!(html, " style=\"{}\"", escape(&props.join(";")));
            }
            html.push('>');
            for segment in crate::design::segments(&line.text) {
                html.push_str(&match segment {
                    crate::design::Segment::Text(text) => escape(&text),
                    crate::design::Segment::Page
                    | crate::design::Segment::Pages => "1".into(),
                });
            }
            html.push_str("</p>");
        }
        html.push_str("</div>");
    }
    if let Some(rule) =
        furniture.rule.filter(|rule| rule.position == RulePosition::Below)
    {
        html.push_str(&rule_html(rule));
    }
    html.push_str("</div>");
    Ok(html)
}

// The lines below an image are a paragraph of their own: an unset gap is the
// paragraph spacing, which resolve.rs fills in, else layer 0's.
fn image_gap(gap: Option<Pt>) -> String {
    let spacing = defaults::builtin().text.paragraph_spacing;
    css_pt(gap.or(spacing).expect("layer 0 sets text.paragraph_spacing"))
}

fn rule_html(rule: crate::design::Rule) -> String {
    format!(
        "<hr class=\"w-furniture-rule\" style=\"border-color:{};border-width:{}\">",
        css_color(rule.color),
        css_pt(rule.width),
    )
}

fn furniture_align(align: crate::design::Align) -> &'static str {
    match align {
        crate::design::Align::Left => "left",
        crate::design::Align::Center => "center",
        crate::design::Align::Right => "right",
        crate::design::Align::Justify => "justify",
    }
}

/// The screen furniture's layout, for the slots a layer above layer 0 set:
/// its sides are the page's, left to right in any language (D62, D38), and
/// its lines run in the page's direction (C83). Its two columns are
/// [`CONSTANTS`]' gutter apart, as in the PDF (D72, C134).
fn furniture_grid() -> String {
    let gutter = em(CONSTANTS.furniture_gutter);
    format!(
        ".w-furniture{{display:grid;grid-template-columns:1fr auto;\
         gap:0 {gutter};direction:ltr}}\n{FURNITURE_LAYOUT}"
    )
}

/// [`furniture_grid`]'s rules past the grid's own.
const FURNITURE_LAYOUT: &str = "\
[dir=rtl] .w-furniture>*{direction:rtl}\n\
.w-furniture[data-align=left]{text-align:left}\n\
.w-furniture[data-align=center]{text-align:center}\n\
.w-furniture[data-align=right]{text-align:right}\n\
.w-furniture-lines{grid-column:1}\n\
.w-furniture-right{grid-column:2;text-align:right}\n\
.w-furniture-lines:has(~.w-furniture-right){text-align:left}\n\
.w-furniture>.w-furniture-lines:only-of-type{grid-column:1/-1}\n\
.w-furniture-image,.w-furniture-rule{grid-column:1/-1}\n\
.w-furniture-image{justify-self:center}\n\
.w-furniture[data-align=left] .w-furniture-image{justify-self:left}\n\
.w-furniture[data-align=right] .w-furniture-image{justify-self:right}\n\
.w-furniture-line{margin:0}\n\
.w-furniture-rule{width:100%;margin:0;border-style:solid none none}\n\
.w-furniture[data-print-copy]{display:none}\n";

/// Screen furniture and either print margin boxes or fixed copies: the
/// slots only layer 0 set, which [`defaults_css`] writes before the theme,
/// then the others, which [`layout_css`] writes after it (R13 D16).
pub fn furniture_css(
    design: &Design, sizing: &Sizing, targets: &mut Targets<'_>,
) -> Result<String> {
    let mut css = furniture_part(design, Part::Builtin, None)?;
    css.push_str(&furniture_part(design, Part::User, Some((targets, sizing)))?);
    Ok(css)
}

/// The furniture CSS of the slots in `part`. A slot whose content only
/// layer 0 set, an empty `first` or `rest` of a user's aside, has no screen
/// markup (D40) and prints as margin boxes in either print mode; the others
/// have their screen grid and print as `page.print` says. An image needs
/// `images`, the targets of its URL and what measures it, which layer 0's
/// slots, having none, do without.
fn furniture_part(
    design: &Design, part: Part,
    mut images: Option<(&mut Targets<'_>, &Sizing)>,
) -> Result<String> {
    use crate::design::PrintMode;
    if !design.declared {
        return Ok(String::new());
    }
    let slots: Vec<FurnitureSlot> =
        [FurnitureSlot::Header, FurnitureSlot::Footer]
            .into_iter()
            .filter(|slot| {
                slot.slot(design).is_some() && slot.part(design) == part
            })
            .collect();
    let screen: Vec<FurnitureSlot> =
        slots.iter().copied().filter(|slot| slot.on_screen(design)).collect();
    let fixed = design.page.print == PrintMode::Fixed;
    let mut css = String::new();
    if !screen.is_empty() {
        css.push_str(&furniture_grid());
        if !fixed {
            css.push_str("@media print{.w-furniture{display:none}}\n");
        }
    }
    for &slot in &slots {
        if !(fixed && screen.contains(&slot)) {
            let images = images
                .as_mut()
                .map(|(targets, sizing)| (&mut **targets, *sizing));
            page_boxes(&mut css, design, slot, images)?;
        }
    }
    if fixed && !screen.is_empty() {
        css.push_str("@media print{.w-furniture[data-print-copy]{display:grid}.w-header-rest,.w-footer-rest{position:fixed;left:0;right:0}");
        let (header, footer) = design.page.offsets();
        for &slot in &screen {
            let (edge, offset) = match slot {
                FurnitureSlot::Header => ("top", header),
                FurnitureSlot::Footer => ("bottom", footer),
            };
            let _ = write!(
                css,
                ".w-{}-rest{{{edge}:{}}}",
                slot.name(),
                css_pt(offset),
            );
        }
        css.push_str("}\n");
        if screen.contains(&FurnitureSlot::Footer) {
            css.push_str("@page{@bottom-left{content:none}@bottom-center{content:none}@bottom-right{content:none}}\n");
        }
        if screen.contains(&FurnitureSlot::Header) {
            css.push_str("@page{@top-left{content:none}@top-center{content:none}@top-right{content:none}}\n");
        }
    }
    Ok(css)
}

/// One slot's margin boxes on the continuation pages and on the first.
/// Every box the slot leaves unused is cleared, so that a slot declared
/// empty removes a theme's own page number too.
fn page_boxes(
    css: &mut String, design: &Design, slot: FurnitureSlot,
    mut images: Option<(&mut Targets<'_>, &Sizing)>,
) -> Result<()> {
    let Some(resolved) = slot.slot(design) else {
        return Ok(());
    };
    for variant in [FurnitureVariant::Rest, FurnitureVariant::First] {
        let page = if variant == FurnitureVariant::First {
            " :first"
        } else {
            ""
        };
        let _ = write!(css, "@page{page}{{");
        let mut occupied = Vec::new();
        if let Some(furniture) = variant.furniture(resolved) {
            let image = match (&furniture.image, images.as_mut()) {
                (Some(image), Some((targets, sizing))) => {
                    let url = file_url(&image.path, targets)?;
                    let sizing =
                        sizing.furniture(slot == FurnitureSlot::Header);
                    Some((url, design_image_size(&sizing, &image.path)))
                }
                _ => None,
            };
            let image = image.as_ref().map(|(url, size)| (url.as_str(), *size));
            for (position, props) in
                margin_boxes(design, slot, furniture, image)
            {
                let _ = write!(css, "@{}{{{props}}}", box_name(slot, position));
                occupied.push(position);
            }
        }
        for position in ["left", "center", "right"] {
            if !occupied.contains(&position) {
                let _ = write!(
                    css,
                    "@{}{{content:none}}",
                    box_name(slot, position)
                );
            }
        }
        css.push_str("}\n");
    }
    Ok(())
}

/// The page background image behind the first sheet on screen, printed once
/// on the first page or repeated as a fixed box on every page. An SVG sized
/// by its content, measured by `sizing`, fills the box with the view the
/// PDF draws it in, which fits and aligns the drawing as the PDF does:
/// WebKit gives the image no ratio from the view, and takes a lone `width`
/// or `height` on its root for its size, so `contain` and `cover` would
/// size it wrongly.
pub fn background_css(
    design: &Design, sizing: &Sizing, targets: &mut Targets<'_>,
) -> Result<String> {
    use crate::design::{Align, BackgroundPages, VerticalAlign};
    let Some(background) = &design.page.background else {
        return Ok(String::new());
    };
    if !design.declared {
        return Ok(String::new());
    }
    let image = &background.image;
    let url = file_url(&image.path, targets)?;
    let (horizontal, x) = match image.align.horizontal {
        Align::Left => ("left", "xMin"),
        Align::Right => ("right", "xMax"),
        Align::Center | Align::Justify => ("center", "xMid"),
    };
    let (vertical, y) = match image.align.vertical {
        VerticalAlign::Top => ("top", "YMin"),
        VerticalAlign::Center => ("center", "YMid"),
        VerticalAlign::Bottom => ("bottom", "YMax"),
    };
    let (size, aspect) = match image.fit {
        Fit::Cover => ("cover", format!("{x}{y} slice")),
        Fit::Contain => ("contain", format!("{x}{y} meet")),
        Fit::Stretch => ("100% 100%", "none".into()),
    };
    let natural = design_image_size(sizing, &image.path);
    let view = super::emit::svg_view(&url, natural, Some(&aspect));
    let (url, size) = match view {
        Some((view, _)) => (view, "100% 100%"),
        None => (url, size),
    };
    let height = css_pt(paper_height(design.page.paper.as_deref()));
    let position = match background.pages {
        BackgroundPages::First => "absolute",
        BackgroundPages::All => "fixed",
    };
    // Browsers ignore `background` on `@page :first`. A block before the
    // content paints the first sheet on screen; in print an absolute box
    // appears once on page one and a fixed box on every page, both confined
    // to the page area.
    let mut css = format!(
        "body::before{{content:\"\";display:block;height:{height};margin-bottom:-{height};background:url(\"{url}\") no-repeat {horizontal} {vertical}/{size};print-color-adjust:exact;-webkit-print-color-adjust:exact}}\n"
    );
    let _ = writeln!(
        css,
        "@media print{{body::before{{position:{position};top:0;left:0;width:100%;height:100%;margin:0}}}}"
    );
    Ok(css)
}

/// The paper height in points; A4 for an unset or unknown paper name.
fn paper_height(paper: Option<&str>) -> Pt {
    Pt(crate::design::paper(paper).height().to_pt())
}

fn box_name(slot: FurnitureSlot, position: &str) -> String {
    let edge = if slot == FurnitureSlot::Header {
        "top"
    } else {
        "bottom"
    };
    format!("{edge}-{position}")
}

/// The free space a margin box keeps on its far side, so that Chrome still
/// anchors the content at the box's near edge: content that fills its box
/// exactly is laid out from the top (C59).
const BOX_SLACK: f64 = 1.0;

/// The page margin at a slot's edge: the design's, else layer 0's.
fn slot_margin(design: &Design, slot: FurnitureSlot) -> Pt {
    let margin = &design.page.margin;
    let builtin = &defaults::builtin().page.margin;
    let side = match slot {
        FurnitureSlot::Header => margin.top.or(builtin.top),
        FurnitureSlot::Footer => margin.bottom.or(builtin.bottom),
    };
    side.unwrap_or(Pt(0.0))
}

/// The named style of a slot's lines, `Header` or `Footer`.
fn slot_style(design: &Design, slot: FurnitureSlot) -> Option<&Style> {
    crate::design::furniture_style(design, slot == FurnitureSlot::Header)
}

/// The family of a slot's lines: its style's font, else the body's (C63),
/// as the PDF's and Word's lines take it.
fn slot_family(design: &Design, style: Option<&Style>) -> Option<String> {
    let body = design.fonts.body.as_ref();
    let font = match style.and_then(|style| style.font.as_ref()) {
        Some(FontRef::Family(family)) => return Some(family.clone()),
        Some(role) => design.font_for(role).or(body),
        None => body,
    };
    font.map(|font| font.family.clone())
}

/// How much lower Chrome sets a line's baseline in its box than the PDF and
/// Word do, in pt (R13 §3.2, C59). Chrome puts the baseline round(ascent) +
/// floor(half-leading) CSS px below the box's top, from the family's `hhea`
/// metrics; the PDF and Word at the single line's ascent, scaled down for a
/// line tighter than a single line, or at 0.8 of an exact height. A family
/// the bundled metrics lack takes the value without Chrome's rounding and
/// with Calibri's metrics, which Word assumes for an unknown family too.
fn line_shift(family: Option<&str>, size: Pt, height: LineHeight) -> f64 {
    let size = size.0;
    let pitch = match height {
        LineHeight::Multiple(times) => times * size,
        LineHeight::Exact(pitch) => pitch.0,
    };
    let known = family.and_then(metrics::lookup);
    let Some(row) = known.or_else(|| metrics::lookup("calibri")) else {
        return 0.0;
    };
    let word = match height {
        LineHeight::Multiple(times) => (times / row.s).min(1.0) * row.a * size,
        LineHeight::Exact(pitch) => CONSTANTS.exact_ascent * pitch.0,
    };
    let chrome = if known.is_some() {
        let px = |pt: f64| pt / 0.75;
        let upm = f64::from(row.upm);
        let ascent = px(f64::from(row.hhea_ascent) / upm * size).round();
        let descent = px(-f64::from(row.hhea_descent) / upm * size).round();
        let half = ((px(pitch) - ascent - descent) / 2.0).floor();
        (ascent + half) * 0.75
    } else {
        row.a * size + (pitch - row.s * size) / 2.0
    };
    chrome - word
}

/// One furniture's print margin boxes (design.md §9.3) as `(position,
/// declarations)`: one box placed by `align`, or a `left` and a `right` box
/// when it has right lines. The image is the left box's background, given
/// as its URL and natural size.
///
/// The boxes take the PDF's geometry. The lines have the `Header` or
/// `Footer` style's font and line height, else the body's (C63). The PDF
/// and Word hang a line from its font's ascent, while Chrome centres the
/// font in the line's box and so sets the baseline [`line_shift`] lower
/// (C59): the box's edge at the offset is the offset less that shift for a
/// header and plus it for a footer, or the rule's centre when the rule lies
/// on that side. A rule's padding is 0.3 em of the furniture's size, less
/// the shift above the lines and plus it below them, less half the rule.
/// The far margin makes both boxes as tall as the tallest column, with
/// [`BOX_SLACK`] to spare: a footer's right column then starts beside its
/// first line, a rule runs on across both boxes, and a rule on the far side
/// stays 0.3 em from the lines. That margin may be negative, so furniture
/// taller than its margin reaches over the body, as in the PDF (exception
/// 37). The image sits where the PDF puts it, whatever the shift.
fn margin_boxes(
    design: &Design, slot: FurnitureSlot, furniture: &Furniture,
    image: Option<(&str, Option<NaturalSize>)>,
) -> Vec<(&'static str, String)> {
    use crate::design::RulePosition;
    let header = slot == FurnitureSlot::Header;
    let style = slot_style(design, slot);
    let builtin = defaults::builtin();
    let body = design.text.size.unwrap_or_else(defaults::text_size);
    let size = furniture.size.unwrap_or(body);
    let height = style
        .and_then(|style| style.line_height)
        .or(design.text.line_height)
        .or(builtin.text.line_height)
        .expect("layer 0 sets text.line_height");
    let family = slot_family(design, style);
    let pitch = match height {
        LineHeight::Multiple(times) => times * size.0,
        LineHeight::Exact(pitch) => pitch.0,
    };
    let single = furniture.right_lines.is_empty();
    let columns = if single {
        vec![(furniture_align(furniture.align), &furniture.lines)]
    } else {
        vec![("left", &furniture.lines), ("right", &furniture.right_lines)]
    };
    let tall = |lines: &[Line]| lines.len() as f64 * pitch;
    let tallest =
        columns.iter().map(|(_, lines)| tall(lines)).fold(0.0, f64::max);
    // The shift and the image's gap belong to lines: furniture without any
    // has neither.
    let shift = if tallest > 0.0 {
        line_shift(family.as_deref(), size, height)
    } else {
        0.0
    };
    let em = CONSTANTS.furniture_rule_gap * size.0;
    let rule = furniture.rule;
    let stroke = rule.map_or(0.0, |rule| rule.width.0);
    let above = rule.is_some_and(|rule| rule.position == RulePosition::Above);
    let below = rule.is_some_and(|rule| rule.position == RulePosition::Below);
    // The rule's padding on the lines' side, before any clamping.
    let half = stroke / 2.0;
    let over = if above { em - shift - half } else { 0.0 };
    let under = if below { em + shift - half } else { 0.0 };
    // The image: its declarations, and its height and gap above the lines.
    let mut image_props = Vec::new();
    let mut image_height = 0.0;
    let mut gap = 0.0;
    if let (Some(image), Some((url, natural))) = (&furniture.image, image) {
        // Without a width the image has its natural size, at most the text
        // width, as in Word and the PDF.
        let width = image.width.or_else(|| {
            let width = natural?.width;
            Some(
                text_width(design)
                    .map_or(width, |text| Pt(width.0.min(text.0))),
            )
        });
        if let (Some(width), Some(natural)) = (width, natural) {
            image_height = width.0 * natural.height.0 / natural.width.0;
        }
        // An unset gap is the paragraph spacing, as in the PDF.
        if tallest > 0.0 {
            gap = image
                .gap
                .or(design.text.paragraph_spacing)
                .or(builtin.text.paragraph_spacing)
                .expect("layer 0 sets text.paragraph_spacing")
                .0;
        }
        let align = furniture_align(image.align.unwrap_or(furniture.align));
        // From the padding box's edge, where the rule or the shift lies.
        let position = if header {
            let top = if above { em - half } else { shift };
            format!("{align} top {}", css_pt(Pt(top)))
        } else {
            let edge = if below { em - half } else { -shift };
            format!("{align} bottom {}", css_pt(Pt(tallest + gap + edge)))
        };
        // An SVG sized by its content takes the view the PDF draws it in,
        // which has brackets, so the URL is quoted, and its height, which
        // WebKit does not take from the view.
        let view = super::emit::svg_view(url, natural, None);
        let height = match (&view, width) {
            (Some(_), Some(_)) => css_pt(Pt(image_height)),
            _ => "auto".into(),
        };
        let url = view.map_or_else(|| url.to_owned(), |(view, _)| view);
        image_props.push(format!(
            "background:url(\"{url}\") no-repeat {position}/{} {height}",
            width.map_or_else(|| "auto".into(), css_pt),
        ));
        // A CSS background has no intrinsic width. Keep an image-only box
        // wide enough for its logo without fixing wider text to that width.
        if let Some(width) = width {
            image_props.push(format!("min-width:{}", css_pt(width)));
        }
    }
    // The paddings above the lines (both boxes alike) and below them, where
    // a shorter column adds what it lacks of the tallest.
    let mut top = image_height + gap + over.max(0.0);
    let mut bottom = under.max(0.0);
    let total = stroke + top + tallest + bottom;
    let (header_offset, footer_offset) = design.page.offsets();
    let near = match (header, above, below) {
        (true, true, _) => header_offset.0 - half,
        (true, false, _) => header_offset.0 - shift,
        (false, _, true) => footer_offset.0 - half,
        (false, _, false) => footer_offset.0 + shift,
    };
    // A rule on the far side keeps its place, so the slack comes out of its
    // padding there; else it lies outside the box.
    let mut far = slot_margin(design, slot).0 - near - total;
    if header && below {
        bottom -= BOX_SLACK.min(bottom);
    } else if !header && above {
        top -= BOX_SLACK.min(top);
    } else {
        far -= BOX_SLACK;
    }
    let (edge, margins) = if header {
        ("top", (near, far))
    } else {
        ("bottom", (far, near))
    };
    let mut font = format!(
        "font:{} {}{}/{} ",
        furniture.weight.0,
        if furniture.italic { "italic " } else { "" },
        css_pt(size),
        css_line_height(height),
    );
    match &family {
        Some(family) => {
            let _ = write!(font, "{},system-ui,sans-serif", css_string(family));
        }
        None => font.push_str("var(--w-font-body,system-ui,sans-serif)"),
    }
    columns
        .into_iter()
        .enumerate()
        .map(|(index, (position, lines))| {
            let mut props = vec![
                format!("content:{}", furniture_content(lines)),
                "white-space:pre-line".into(),
            ];
            if index == 0 {
                props.extend(image_props.iter().cloned());
            }
            props.push(font.clone());
            // The `font` shorthand resets these: the root's (C84) again.
            props.push("font-kerning:inherit".into());
            props.push("font-variant-ligatures:inherit".into());
            if let Some(color) = furniture.color {
                props.push(format!("color:{}", css_color(color)));
            }
            props.push(format!("text-align:{position}"));
            props.push(format!("vertical-align:{edge}"));
            props.push(format!("margin-top:{}", css_pt(Pt(margins.0))));
            props.push(format!("margin-bottom:{}", css_pt(Pt(margins.1))));
            // Both boxes have the rule, so a two-column rule is continuous.
            if let Some(rule) = rule {
                props.push(format!(
                    "border-{}:{} solid {}",
                    if above { "top" } else { "bottom" },
                    css_pt(rule.width),
                    css_color(rule.color)
                ));
            }
            let short = tallest - tall(lines);
            for (side, padding) in [("top", top), ("bottom", bottom + short)] {
                if padding > 0.0005 {
                    props.push(format!(
                        "padding-{side}:{}",
                        css_pt(Pt(padding))
                    ));
                }
            }
            (position, props.join(";"))
        })
        .collect()
}

/// The paper width less the left and right margins, when the design sets
/// both; A4 for an unset or unknown paper name.
fn text_width(design: &Design) -> Option<Pt> {
    let paper = crate::design::paper(design.page.paper.as_deref());
    let paper = paper.width().to_pt();
    let margin = &design.page.margin;
    Some(Pt(paper - margin.left?.0 - margin.right?.0))
}

fn furniture_content(lines: &[crate::design::Line]) -> String {
    use crate::design::Segment;
    let mut parts = Vec::new();
    let mut text = String::new();
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        for segment in crate::design::segments(&line.text) {
            match segment {
                Segment::Text(value) => text.push_str(&value),
                Segment::Page | Segment::Pages => {
                    if !text.is_empty() {
                        parts.push(css_string(&text).replace("\\a ", "\\A "));
                        text.clear();
                    }
                    parts.push(
                        if segment == Segment::Page {
                            "counter(page)"
                        } else {
                            "counter(pages)"
                        }
                        .into(),
                    );
                }
            }
        }
    }
    if !text.is_empty() || parts.is_empty() {
        parts.push(css_string(&text).replace("\\a ", "\\A "));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_and_strings_keep_their_css_meaning() {
        assert_eq!(css_pt(Pt(11.0)), "11pt");
        assert_eq!(css_pt(Pt(141.732283)), "141.732pt");
        assert_eq!(css_string("A\"B\\C\nD"), "\"A\\\"B\\\\C\\a D\"");
    }

    #[test]
    fn paper_names_and_the_full_typst_table_are_supported() {
        for (name, css) in [
            ("a3", "A3"),
            ("a4", "A4"),
            ("a5", "A5"),
            ("iso-b4", "B4"),
            ("iso-b5", "B5"),
            ("jis-b4", "JIS-B4"),
            ("jis-b5", "JIS-B5"),
            ("us-letter", "letter"),
            ("us-legal", "legal"),
            ("us-tabloid", "ledger"),
            ("a6", "105mm 148mm"),
        ] {
            assert_eq!(css_size(name), css);
        }
    }

    #[test]
    fn an_undeclared_design_emits_no_css() {
        let mut registry = AssetRegistry::new();
        let mut targets = Targets::Placeholders(&mut registry);
        let design = Design::default();
        let config = crate::config::Config::default();
        let sizing = Sizing::new(&config, &design);
        let tokens = tokens_css(&design, &mut targets, HtmlFonts::Embed, true);
        assert_eq!(tokens.unwrap(), "");
        assert_eq!(defaults_css(&design), "");
        assert_eq!(layout_css(&design, &sizing, &mut targets).unwrap(), "");
        assert!(registry.is_empty());
    }

    #[test]
    fn partial_margins_do_not_reset_the_other_sides() {
        let mut design = Design { declared: true, ..Design::default() };
        design.page.margin.left = Some(Pt(22.0));
        let css = defaults_css(&design);
        assert!(css.contains("@page{margin-left:22pt}"));
        assert!(!css.contains("margin-top") && !css.contains("size:"));
    }

    /// A side the user sets follows the theme; layer 0's others precede it.
    #[test]
    fn built_in_rules_precede_the_theme_and_the_users_follow_it() {
        let user = serde_json::json!({"page": {"margin": {"left": "22pt"}}});
        let design = crate::design::merge(&[
            crate::design::defaults::layer(crate::design::APPLIED),
            crate::design::Layer {
                table: user.as_object().unwrap().clone(),
                base_dir: std::path::Path::new("/"),
                origin: crate::design::Origin::FrontMatter,
            },
        ])
        .unwrap();
        let mut registry = AssetRegistry::new();
        let mut targets = Targets::Placeholders(&mut registry);
        let config = crate::config::Config::default();
        let sizing = Sizing::new(&config, &design);
        let layout = layout_css(&design, &sizing, &mut targets).unwrap();
        assert!(layout.contains("@page{margin-left:22pt}"), "{layout}");
        assert!(!layout.contains("margin-top"), "{layout}");
        let defaults = defaults_css(&design);
        let page =
            defaults.lines().find(|l| l.starts_with("@page{size")).unwrap();
        assert!(page.contains("margin-top:70.866pt"), "{defaults}");
        assert!(!page.contains("margin-left"), "{defaults}");
        assert!(defaults.contains("html{font-size:"), "{defaults}");
        let tokens =
            tokens_css(&design, &mut targets, HtmlFonts::System, true).unwrap();
        assert!(!tokens.contains("@font-face"), "{tokens}");
        let tokens =
            tokens_css(&design, &mut targets, HtmlFonts::Embed, false).unwrap();
        assert_eq!(tokens.matches("@font-face").count(), 4, "{tokens}");
        // Code adds DejaVu Sans Mono's regular and bold faces (D27).
        let tokens =
            tokens_css(&design, &mut targets, HtmlFonts::Embed, true).unwrap();
        assert_eq!(tokens.matches("@font-face").count(), 6, "{tokens}");
        assert!(
            tokens.contains(
                "--w-font-mono:\"DejaVu Sans Mono\",ui-monospace,monospace"
            ),
            "{tokens}"
        );
    }

    /// T117, C79: weight 600 adds Libertinus Serif's semibold faces, which
    /// a browser sets it in, as Typst does.
    #[test]
    fn a_semibold_weight_adds_the_semibold_faces() {
        let user =
            serde_json::json!({"styles": {"Heading 2": {"weight": 600}}});
        let layer = |user: &serde_json::Value| crate::design::Layer {
            table: user.as_object().unwrap().clone(),
            base_dir: std::path::Path::new("/"),
            origin: crate::design::Origin::FrontMatter,
        };
        let applied = crate::design::defaults::layer(crate::design::APPLIED);
        let mut registry = AssetRegistry::new();
        let mut targets = Targets::Placeholders(&mut registry);
        let mut faces = |user: &serde_json::Value| {
            let layers = [applied.clone(), layer(user)];
            let design = crate::design::merge(&layers).unwrap();
            let tokens =
                tokens_css(&design, &mut targets, HtmlFonts::Embed, false);
            tokens.unwrap().matches("@font-face").count()
        };
        assert_eq!(faces(&user), 6);
        let user = serde_json::json!({"caption": {"label_weight": "semibold"}});
        assert_eq!(faces(&user), 6);
        let user = serde_json::json!({"caption": {"label_weight": "medium"}});
        assert_eq!(faces(&user), 4);
        // Only where the 600 text is set in Libertinus Serif: not a heading
        // in another family, but a style with no font, which may inherit
        // the body's.
        let user = serde_json::json!({
            "fonts": {"heading": "STIX Two Text"},
            "styles": {"Heading 3": {"weight": 600}}
        });
        assert_eq!(faces(&user), 4);
        let user = serde_json::json!({"styles": {"Lead": {"weight": 600}}});
        assert_eq!(faces(&user), 6);
    }
}
