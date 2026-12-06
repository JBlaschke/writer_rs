//! Design tokens in generated Word styles and section properties.

use std::collections::BTreeMap;

use crate::design::{
    BackgroundPages, Color, Design, LineHeight, Pt, Raise, Text, Weight,
    defaults, normalise_style_key,
};

use super::lines::{FaceQuery, WordFace, WordLines};
use super::validate::{XmlNode, parse_xml};
use super::xml::{PPR, Props, RPR, STYLE, escape};

/// Converts points to twentieths of a point.
pub fn twips(pt: Pt) -> u32 {
    (pt.0 * 20.0).round() as u32
}

/// Converts points to half-points.
pub fn half_points(pt: Pt) -> u32 {
    (pt.0 * 2.0).round() as u32
}

/// Converts points to eighths of a point.
pub fn eighths(pt: Pt) -> u32 {
    (pt.0 * 8.0).round() as u32
}

fn element(node: &XmlNode) -> String {
    let attrs = node
        .attrs
        .iter()
        .map(|(key, value)| format!(" {key}=\"{}\"", escape(value)))
        .collect::<String>();
    let contents = format!(
        "{}{}",
        escape(&node.text),
        node.children.iter().map(element).collect::<String>()
    );
    if contents.is_empty() {
        format!("<{}{attrs}/>", node.name)
    } else {
        format!("<{}{attrs}>{contents}</{}>", node.name, node.name)
    }
}

fn property(name: &str, attrs: &[(&str, String)]) -> String {
    let attrs = attrs
        .iter()
        .map(|(key, value)| format!(" {key}=\"{}\"", escape(value)))
        .collect::<String>();
    format!("<{name}{attrs}/>")
}

/// Starts an ordered property element from the children a node already has.
fn seeded(
    tag: &'static str, order: &'static [&'static str], node: Option<&XmlNode>,
) -> Props {
    let mut props = Props::new(tag, order);
    for child in node.into_iter().flat_map(|node| node.children.iter()) {
        if let Some(&tag) = order.iter().find(|&&tag| tag == child.name) {
            props.set(tag, element(child));
        }
    }
    props
}

/// Orders merged `w:spacing` attributes as the asset writes them.
fn spacing_attrs(attrs: &BTreeMap<String, String>) -> Vec<(&str, String)> {
    const FIRST: [&str; 4] = ["w:before", "w:after", "w:line", "w:lineRule"];
    let rest = attrs
        .iter()
        .filter(|(key, _)| !FIRST.contains(&key.as_str()))
        .map(|(key, value)| (key.as_str(), value.clone()));
    FIRST
        .iter()
        .filter_map(|key| attrs.get(*key).map(|value| (*key, value.clone())))
        .chain(rest)
        .collect()
}

fn run_props(
    node: &XmlNode, design: &Design, defaults: bool, scale: bool,
) -> String {
    let mut props = seeded("w:rPr", RPR, Some(node));
    // The headings and the title block take their faces from the design's
    // styles (T109); the asset's other run properties name a role's
    // stand-in.
    let font = if defaults {
        design.fonts.body.as_ref()
    } else {
        let family = node
            .children
            .iter()
            .find(|n| n.name == "w:rFonts")
            .and_then(|n| n.attr("w:ascii"));
        match family {
            Some("Calibri Light") => design.fonts.heading.as_ref(),
            Some("Calibri") => design.fonts.body.as_ref(),
            Some("Consolas") => design.fonts.mono.as_ref(),
            _ => None,
        }
    };
    if let Some(font) = font {
        props.set(
            "w:rFonts",
            property(
                "w:rFonts",
                &[
                    ("w:ascii", font.family.clone()),
                    ("w:hAnsi", font.family.clone()),
                    ("w:cs", font.family.clone()),
                ],
            ),
        );
    }
    if let Some(size) = design.text.size {
        for tag in ["w:sz", "w:szCs"] {
            let value = if defaults {
                Some(half_points(size))
            } else if scale {
                node.children
                    .iter()
                    .find(|n| n.name == tag)
                    .and_then(|n| n.attr("w:val"))
                    .and_then(|n| n.parse::<f64>().ok())
                    .map(|old| half_points(Pt(old / 2.0 * size.0 / 11.0)))
            } else {
                None
            };
            if let Some(value) = value {
                props.set(tag, property(tag, &[("w:val", value.to_string())]));
            }
        }
    }
    if defaults && let Some(color) = design.colors.text {
        props.set("w:color", property("w:color", &[("w:val", hex(color))]));
    }
    if defaults {
        // Kerning from 1 pt up and the standard ligatures, each written
        // when on and dropped when off, with any the source had (T118).
        if switch(design, |text| text.kerning) {
            props.set("w:kern", property("w:kern", &[("w:val", "2".into())]));
        } else {
            props.remove("w:kern");
        }
        if switch(design, |text| text.ligatures) {
            let value = ("w14:val", "standardContextual".into());
            props.set("w14:ligatures", property("w14:ligatures", &[value]));
        } else {
            props.remove("w14:ligatures");
        }
    }
    props.to_xml()
}

/// A `[design.text]` switch: the design's, else layer 0's.
fn switch(design: &Design, key: impl Fn(&Text) -> Option<bool>) -> bool {
    key(&design.text)
        .or_else(|| key(&defaults::builtin().text))
        .unwrap_or(false)
}

/// Whether Word hyphenates the document: `text.hyphenate`, else layer 0's
/// (D60).
pub(crate) fn hyphenate(design: &Design) -> bool {
    switch(design, |text| text.hyphenate)
}

/// A superscript's or a subscript's size and `w:position`, in half-points,
/// in text of `size` half-points: `text.script_size` and
/// `text.superscript_raise` or `text.subscript_lower` of that text, each
/// the design's, else layer 0's, and rounded to 0.5 pt (D54).
pub(crate) fn script(
    design: &Design, size: u32, superscript: bool,
) -> (u32, i32) {
    let around = Pt(f64::from(size) / 2.0);
    let at = |key: fn(&Text) -> Option<Raise>| {
        key(&design.text)
            .or_else(|| key(&defaults::builtin().text))
            .map_or(0, |length| half_points(length.at(around)))
    };
    let position = if superscript {
        at(|text| text.superscript_raise) as i32
    } else {
        -(at(|text| text.subscript_lower) as i32)
    };
    (at(|text| text.script_size), position)
}

fn paragraph_defaults(
    node: &XmlNode, design: &Design, line: Option<(u32, &str)>,
) -> String {
    let mut props = seeded("w:pPr", PPR, Some(node));
    // Word's one switch keeps two lines at either end of a page; it is off
    // only when both keys let a lone line stand (D59, exception 46).
    let kept = |key: fn(&Text) -> Option<u8>| {
        key(&design.text)
            .or_else(|| key(&defaults::builtin().text))
            .expect("layer 0 sets text.widows and text.orphans")
    };
    let control = [kept(|text| text.widows), kept(|text| text.orphans)]
        .into_iter()
        .any(|lines| lines > 1);
    props.set(
        "w:widowControl",
        if control {
            property("w:widowControl", &[])
        } else {
            property("w:widowControl", &[("w:val", "0".into())])
        },
    );
    if design.text.line_height.is_some()
        || design.text.paragraph_spacing.is_some()
    {
        let mut attrs = node
            .children
            .iter()
            .find(|n| n.name == "w:spacing")
            .map(|n| n.attrs.clone())
            .unwrap_or_default();
        if let Some(after) = design.text.paragraph_spacing {
            attrs.insert("w:after".into(), twips(after).to_string());
        }
        if let Some((line, rule)) = line {
            attrs.insert("w:line".into(), line.to_string());
            attrs.insert("w:lineRule".into(), rule.into());
        }
        props.set(
            "w:spacing",
            property(
                "w:spacing",
                &attrs
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.clone()))
                    .collect::<Vec<_>>(),
            ),
        );
    }
    if let Some(justify) = design.text.justify {
        props.set(
            "w:jc",
            property(
                "w:jc",
                &[(
                    "w:val",
                    if justify {
                        "both".into()
                    } else {
                        "left".into()
                    },
                )],
            ),
        );
    }
    props.to_xml()
}

/// Paragraph properties with no space before and `after` twips after.
///
/// Body Text's built-in 6 pt before and after would override the document
/// defaults, so under `text.paragraph_spacing` body paragraphs (and First
/// Paragraph, based on it) take that spacing after the paragraph only, as
/// HTML's `margin-block: 0 <spacing>` and Typst's paragraph spacing separate
/// paragraphs. The page furniture's footer lines take none, so they sit one
/// line apart as in the PDF and HTML rather than a paragraph apart.
fn spaced_paragraph(node: &XmlNode, after: u32) -> String {
    respaced_paragraph(node, |attrs| {
        attrs.insert("w:before".into(), "0".into());
        attrs.insert("w:after".into(), after.to_string());
    })
}

/// A style's `w:pPr` with its `w:spacing` attributes changed by `change`.
fn respaced_paragraph(
    node: &XmlNode, change: impl FnOnce(&mut BTreeMap<String, String>),
) -> String {
    let mut props = seeded("w:pPr", PPR, Some(node));
    let mut attrs = node
        .children
        .iter()
        .find(|n| n.name == "w:spacing")
        .map(|n| n.attrs.clone())
        .unwrap_or_default();
    change(&mut attrs);
    props.set("w:spacing", property("w:spacing", &spacing_attrs(&attrs)));
    props.to_xml()
}

/// The paragraph styles of a figure that take the design's `Figure` spaces
/// (design.md §8.5), by lower-case name.
const FIGURE_PARTS: [&str; 4] =
    ["figure", "caption", "image caption", "captioned figure"];

/// The design's `Figure` style, whose spaces surround each figure, table
/// and listing block.
pub(crate) fn figure_style(design: &Design) -> Option<&crate::design::Style> {
    design
        .styles
        .iter()
        .find(|(name, _)| crate::design::normalise_style_key(name) == "figure")
        .map(|(_, style)| style)
}

/// Lays the design's `Figure` spaces on the `w:spacing` attributes of the
/// paragraph style `name` (lower case) of a figure (design.md §8.5).
///
/// Word has no block around a figure's paragraphs, so the figure's space
/// before is its first paragraph's and its space after its last's, at
/// least, as HTML's margins collapse through `figure.figure`. A listing or
/// table figure starts with its caption (Table Caption is based on
/// Caption); an image figure ends with Image Caption, or is one Figure
/// paragraph, which has the spaces as its own. A captioned image keeps no
/// space after, so the gap to its caption is Image Caption's space before.
/// The code that ends a listing and the table that ends a table figure
/// take the space after as direct formatting (`Emitter::figure`). Table
/// Caption inherits Caption's floored space before; a space before of its
/// own takes the same floor.
///
/// An image's line is single spaced unless the design sets `Figure`'s
/// line height: Word's auto line box of a picture alone is its height plus
/// (L - 1) font lines, so at L = 1 it is the image's height, as in the
/// PDF and HTML (docs/dev/word-record, readings C2 and D31).
fn figure_spacing(
    name: &str, design: &Design, attrs: &mut BTreeMap<String, String>,
) {
    let Some(figure) = figure_style(design) else {
        return;
    };
    let own_before = attrs.contains_key("w:before");
    let mut at_least = |key: &str, space: Option<Pt>| {
        if let Some(space) = space {
            let old = attrs.get(key).and_then(|value| value.parse().ok());
            let new = twips(space).max(old.unwrap_or(0));
            attrs.insert(key.into(), new.to_string());
        }
    };
    match name {
        "figure" => {
            attrs.entry("w:line".into()).or_insert_with(|| "240".into());
            attrs.entry("w:lineRule".into()).or_insert_with(|| "auto".into());
        }
        "caption" => at_least("w:before", figure.space_before),
        "table caption" if own_before => {
            at_least("w:before", figure.space_before);
        }
        "image caption" => at_least("w:after", figure.space_after),
        "captioned figure" => {
            attrs.entry("w:after".into()).or_insert_with(|| "0".into());
        }
        _ => {}
    }
}

fn rewrite(
    node: &XmlNode, design: &Design, line: Option<(u32, &str)>, parent: &str,
    scale: bool,
) -> String {
    let mut spaced = None;
    let mut figure = None;
    let scale = if node.name == "w:style" {
        let name = node
            .children
            .iter()
            .find(|n| n.name == "w:name")
            .and_then(|n| n.attr("w:val"))
            .unwrap_or("")
            .to_ascii_lowercase();
        if name == "body text" {
            spaced = design.text.paragraph_spacing.map(twips);
        } else if name == "list item" {
            // A tight list's items: S apart, the only key for it (R13 §3.4
            // M4, D17).
            spaced = design
                .lists
                .tight_spacing
                .or(defaults::builtin().lists.tight_spacing)
                .map(twips);
        } else if name == "footer" {
            spaced = Some(0);
        } else if FIGURE_PARTS.contains(&name.as_str()) {
            figure = Some(name.clone());
        }
        // The asset's sizes that follow the body size; the headings, the
        // title block (T109) and the captions (T110) have none of their own.
        matches!(
            name.as_str(),
            "footnote text"
                | "footnote block text"
                | "footnote reference"
                | "source code"
                | "verbatim char"
        )
    } else {
        scale
    };
    if node.name == "w:rPr" {
        return run_props(node, design, parent == "w:rPrDefault", scale);
    }
    if node.name == "w:pPr" && parent == "w:pPrDefault" {
        return paragraph_defaults(node, design, line);
    }
    let attrs = node
        .attrs
        .iter()
        .map(|(key, value)| format!(" {key}=\"{}\"", escape(value)))
        .collect::<String>();
    let contents = format!(
        "{}{}",
        escape(&node.text),
        node.children
            .iter()
            .map(|n| match (spaced, &figure) {
                (Some(after), _) if n.name == "w:pPr" => {
                    spaced_paragraph(n, after)
                }
                (_, Some(name)) if n.name == "w:pPr" => {
                    respaced_paragraph(n, |attrs| {
                        figure_spacing(name, design, attrs);
                    })
                }
                _ => rewrite(n, design, line, &node.name, scale),
            })
            .collect::<String>()
    );
    if contents.is_empty() {
        format!("<{}{attrs}/>", node.name)
    } else {
        format!("<{}{attrs}>{contents}</{}>", node.name, node.name)
    }
}

pub(crate) fn hex(color: Color) -> String {
    format!("{:02X}{:02X}{:02X}", color.0[0], color.0[1], color.0[2])
}

/// Applies a design's tokens to parsed writer style definitions.
///
/// A declared design writes its tokens and edits, with the palette and the
/// Hyperlink underline taken from layer 0 where it sets none, and the
/// styles are rewritten in order. An undeclared design (a caller's
/// `Design::default()`) gets only layer 0's palette and Hyperlink underline
/// (T111); the asset's bytes are kept everywhere else.
///
/// `lines` converts a `line_height` multiple for Word's `auto` rule, in the
/// body font or, without one, the font the document defaults name.
pub fn apply_tokens(
    styles_xml: &str, design: &Design, lines: &WordLines,
) -> String {
    // A lone style is parsed inside a wrapper; `offset` is where the
    // style's source starts in what was parsed.
    let wrapped;
    let (mut tree, source, offset) = match parse_xml(styles_xml) {
        Ok(tree) => (tree, styles_xml, 0),
        Err(_) => {
            let offset;
            (wrapped, offset) = wrapper(styles_xml);
            (fragment(styles_xml), wrapped.as_str(), offset)
        }
    };
    let (start, end) = (tree.range.start - offset, tree.range.end - offset);
    let prefix = &styles_xml[..start];
    // The asset names no colours (see above).
    if !design.declared {
        let original = tree.clone();
        paint(&mut tree, defaults::builtin(), lines);
        let painted = preserved(&tree, &original, source);
        return format!("{prefix}{painted}{}", &styles_xml[end..]);
    }
    let family = design
        .fonts
        .body
        .as_ref()
        .map(|font| font.family.as_str())
        .or_else(|| default_family(&tree));
    let line =
        design.text.line_height.map(|height| word_line(height, lines, family));
    paint(&mut tree, design, lines);
    format!("{prefix}{}", rewrite(&tree, design, line, "", false))
}

/// The palette properties of writer's built-in styles (T111): the style's
/// lowercase name, the elements below `w:style`, the attribute and the
/// colour token. The asset names none of these colours; a border without
/// its colour would be Word's `auto`, so each is always written.
const PALETTE: &[(&str, &[&str], &str, &str)] = &[
    ("block text", &["w:pPr", "w:pBdr", "w:left"], "w:color", "border"),
    ("block text", &["w:rPr", "w:color"], "w:val", "muted"),
    ("verbatim char", &["w:rPr", "w:shd"], "w:fill", "code_bg"),
    ("footer", &["w:rPr", "w:color"], "w:val", "muted"),
    ("hyperlink", &["w:rPr", "w:color"], "w:val", "link"),
    ("horizontal rule", &["w:pPr", "w:pBdr", "w:top"], "w:color", "border"),
    ("cell prompt", &["w:rPr", "w:color"], "w:val", "muted"),
    ("code line number", &["w:rPr", "w:color"], "w:val", "muted"),
];

/// A `colors` token by its key below `colors.`.
fn token(colors: &crate::design::Colors, key: &str) -> Option<Color> {
    let callout = &colors.callout;
    match key {
        "text" => colors.text,
        "accent" => colors.accent,
        "muted" => colors.muted,
        "link" => colors.link,
        "background" => colors.background,
        "border" => colors.border,
        "code_bg" => colors.code_bg,
        "highlight" => colors.highlight,
        "error" => colors.error,
        "callout.note" => callout.note,
        "callout.tip" => callout.tip,
        "callout.important" => callout.important,
        "callout.warning" => callout.warning,
        "callout.caution" => callout.caution,
        "callout.other" => callout.other,
        _ => None,
    }
}

/// A palette colour as Word's hex: the design's, else layer 0's, so a
/// design built without layer 0 still names every colour (T111).
pub(crate) fn palette(design: &Design, key: &str) -> String {
    let color = token(&design.colors, key)
        .or_else(|| token(&defaults::builtin().colors, key))
        .expect("layer 0 sets every palette token");
    hex(color)
}

/// The family of `fonts.math`, else layer 0's: the font Word sets
/// equations in (`m:mathFont`, C19), under the name an installed copy
/// answers to ([`crate::design::installed_families`]): layer 0's New
/// Computer Modern Math is "NewComputerModernMath" to Word.
pub(crate) fn math_font(design: &Design) -> String {
    let family = design
        .fonts
        .math
        .as_ref()
        .or(defaults::builtin().fonts.math.as_ref())
        .map(|font| font.family.as_str())
        .expect("layer 0 sets fonts.math");
    crate::design::installed_families(family)
        .first()
        .map_or_else(|| family.to_owned(), |name| (*name).to_owned())
}

/// A `w:rFonts` naming `family` for the scripts writer sets.
pub(crate) fn fonts(family: &str) -> String {
    property(
        "w:rFonts",
        &[
            ("w:ascii", family.into()),
            ("w:hAnsi", family.into()),
            ("w:cs", family.into()),
        ],
    )
}

/// The face the design style `style`, of style id `id`, is set in for its
/// weight (T117, C77), with what it was looked up by: the family of its own
/// `font`, else the one its definition gives a run, else the body's, at its
/// weight and in its slant. `None` without a weight, or without a readable
/// file of the family (D52).
pub(crate) fn style_face(
    style: &crate::design::Style, design: &Design,
    ids: &super::styles::StyleTable, id: &str,
) -> Option<(FaceQuery, WordFace)> {
    use crate::design::FontRef;
    let weight = style.weight?;
    let family = match &style.font {
        Some(FontRef::Family(family)) => Some(family.clone()),
        Some(role) => design.font_for(role).map(|font| font.family.clone()),
        None => None,
    }
    .or_else(|| ids.family_of(id))
    .or_else(|| design.fonts.body.as_ref().map(|font| font.family.clone()))?;
    let italic = style.italic.unwrap_or_else(|| ids.italic_of(id));
    let query = FaceQuery { family, weight, italic };
    let face = ids.lines().query(&query)?;
    Some((query, face))
}

/// The run properties of text set at a weight of its own, in a paragraph
/// or character style that gives it `family` and `italic`: the title
/// block's name, a caption's label, a header cell, Strong (T117, C77,
/// C78). The face Typst selects, by the name and the bits Word reaches it
/// by, its slant written where the text is italic, since a face's own bit
/// may differ from it (Libertinus Serif Semibold Italic has none); without
/// a readable file of the family, `w:b` from 600 up (D52).
pub(crate) fn face_run(
    lines: &WordLines, family: Option<String>, weight: Weight, italic: bool,
) -> super::xml::RunProps {
    let query = family.map(|family| FaceQuery { family, weight, italic });
    let Some((query, face)) =
        query.and_then(|query| lines.query(&query).map(|face| (query, face)))
    else {
        return super::xml::RunProps {
            bold: weight.0 >= 600,
            ..Default::default()
        };
    };
    let mut props = super::xml::RunProps::default();
    set_face(&mut props, query, &face);
    props
}

/// Sets `props` in `face`, looked up by `query` (C77): the face's name and
/// the bits Word reaches it by, its slant written where the text is
/// italic, since a face's own bit may differ from it. [`face_run`], Strong
/// and Emph share it.
pub(crate) fn set_face(
    props: &mut super::xml::RunProps, query: FaceQuery, face: &WordFace,
) {
    props.fonts = Some(fonts(&face.name));
    props.bold = face.bold;
    props.bold_off = !face.bold;
    props.italic_off = (query.italic || face.italic) && !face.italic;
    props.italic = face.italic;
    props.face = Some(query);
}

/// What the head rows' face is looked up by (C77): `[design.table]
/// header_weight`, else layer 0's, in the family of the cells' Compact
/// paragraphs, their own `font`'s, else the body's.
pub(crate) fn table_head(design: &Design) -> Option<FaceQuery> {
    use crate::design::FontRef;
    let weight = design
        .table
        .header_weight
        .or(defaults::builtin().table.header_weight)?;
    let compact = design_style(design, "compact");
    let family = match compact.and_then(|style| style.font.as_ref()) {
        Some(FontRef::Family(family)) => Some(family.as_str()),
        Some(role) => design.font_for(role).map(|font| font.family.as_str()),
        None => None,
    }
    .or_else(|| design.fonts.body.as_ref().map(|font| font.family.as_str()))?;
    let italic = compact.and_then(|style| style.italic).unwrap_or(false);
    Some(FaceQuery { family: family.to_owned(), weight, italic })
}

/// Whether links and resolved references are underlined (R13 D20).
pub(crate) fn underlined(design: &Design) -> bool {
    design
        .links
        .underline
        .or(defaults::builtin().links.underline)
        .unwrap_or(true)
}

/// Writes the palette into the built-in styles' properties, and the
/// Hyperlink style's underline from `[design.links] underline`.
/// `tree` is a whole `w:styles` part or a single `w:style`.
fn paint(tree: &mut XmlNode, design: &Design, lines: &WordLines) {
    if tree.name == "w:style" {
        return paint_style(tree, design, lines);
    }
    for style in tree.children.iter_mut().filter(|n| n.name == "w:style") {
        paint_style(style, design, lines);
    }
}

fn paint_style(style: &mut XmlNode, design: &Design, lines: &WordLines) {
    let name = style
        .children
        .iter()
        .find(|n| n.name == "w:name")
        .and_then(|n| n.attr("w:val"))
        .unwrap_or("")
        .to_ascii_lowercase();
    for (_, path, attr, key) in PALETTE.iter().filter(|e| e.0 == name) {
        let node = descend(style, path);
        node.attrs.insert((*attr).to_owned(), palette(design, key));
    }
    if name == "hyperlink" {
        let rpr = descend(style, &["w:rPr"]);
        rpr.children.retain(|n| n.name != "w:u");
        if underlined(design) {
            let u = descend(rpr, &["w:u"]);
            u.attrs.insert("w:val".to_owned(), "single".to_owned());
        }
    }
    if name == "table" {
        paint_table(style, design, lines);
    }
    paint_code(style, &name, design);
    paint_heading(style, &name, design);
    paint_notes(style, &name, design);
}

/// Under justified text a heading and a contents entry stay ragged (D64,
/// C103), as in the PDF and HTML: `w:jc` `left`, the start under `w:bidi`,
/// on Heading 1-6 and toc 1-6 whose design style sets no alignment, since
/// its own replaces this one (C110). `Heading N Unlisted` and `TOC Heading`
/// take it through `basedOn`; one in an aligned container takes the
/// container's alignment but never its justification (C104,
/// `Emitter::inherit_look`).
fn paint_heading(style: &mut XmlNode, name: &str, design: &Design) {
    let level = name.strip_prefix("heading ").or(name.strip_prefix("toc "));
    let listed = matches!(level, Some("1" | "2" | "3" | "4" | "5" | "6"));
    let aligned = design_style(design, &normalise_style_key(name))
        .is_some_and(|style| style.align.is_some());
    if listed && !aligned && design.text.justify == Some(true) {
        set_attrs(descend(style, &["w:pPr", "w:jc"]), &[("w:val", "left")]);
    }
}

/// The design's style `key`, a [`crate::design::normalise_style_key`].
pub(crate) fn design_style<'a>(
    design: &'a Design, key: &str,
) -> Option<&'a crate::design::Style> {
    design
        .styles
        .iter()
        .find(|(name, _)| crate::design::normalise_style_key(name) == key)
        .map(|(_, style)| style)
}

/// The design's style `key`, else layer 0's, so that a design built
/// without layer 0 still gives writer's built-in styles the looks they
/// take from it (T115).
pub(crate) fn style_or_builtin<'a>(
    design: &'a Design, key: &str,
) -> Option<&'a crate::design::Style> {
    design_style(design, key).or_else(|| design_style(defaults::builtin(), key))
}

/// A note mark's or a note number's raise (`w:position`, half-points)
/// above the baseline of text of size `size`: `[design.footnotes] raise`,
/// else layer 0's, at that size (D36).
pub(crate) fn note_raise(design: &Design, size: Pt) -> i32 {
    let raise = design.footnotes.raise.or(defaults::builtin().footnotes.raise);
    raise.map_or(0, |raise| half_points(raise.at(size)) as i32)
}

/// The size of a note's text: Footnote Text's, else the body's.
pub(crate) fn note_size(design: &Design) -> Pt {
    style_or_builtin(design, "footnotetext")
        .and_then(|style| style.size)
        .or(design.text.size)
        .unwrap_or_else(defaults::text_size)
}

/// Writes `[design.footnotes]` and the note styles' looks into writer's
/// built-in styles (T115); the asset holds none of them. Footnote Text has
/// the gap above each paragraph of a note and none below, so two notes and
/// two paragraphs of one note are the gap apart (D33, C49). Footnote
/// Reference has its size and the raise above the body's baseline in place
/// of Word's superscript (C45, D36), and the text colour (C44). Footnote
/// Block Text has Block Text's bar, side indents and colour at the note's
/// size (C52).
fn paint_notes(style: &mut XmlNode, name: &str, design: &Design) {
    let builtin = defaults::builtin();
    match name {
        "footnote text" => {
            let gap = design.footnotes.gap.or(builtin.footnotes.gap);
            let before = gap.map_or(0, twips).to_string();
            let spacing = descend(style, &["w:pPr", "w:spacing"]);
            set_attrs(spacing, &[("w:before", &before), ("w:after", "0")]);
        }
        "footnote reference" => {
            let size = style_or_builtin(design, "footnotereference")
                .and_then(|style| style.size);
            let body = design.text.size.unwrap_or_else(defaults::text_size);
            let raise = note_raise(design, body).to_string();
            let rpr = descend(style, &["w:rPr"]);
            rpr.children.retain(|node| node.name != "w:vertAlign");
            set_attrs(descend(rpr, &["w:position"]), &[("w:val", &raise)]);
            if let Some(size) = size {
                for tag in ["w:sz", "w:szCs"] {
                    let value = half_points(size).to_string();
                    set_attrs(descend(rpr, &[tag]), &[("w:val", &value)]);
                }
            }
        }
        "footnote block text" => {
            let Some(quote) = style_or_builtin(design, "blocktext") else {
                return;
            };
            let ppr = descend(style, &["w:pPr"]);
            ppr.children
                .retain(|node| node.name != "w:pBdr" && node.name != "w:ind");
            if let Some(border) = &quote.border {
                for (tag, attrs) in border_lines(border, quote.padding) {
                    let side = descend(ppr, &["w:pBdr", tag]);
                    for (key, value) in attrs {
                        side.attrs.insert(key.to_owned(), value);
                    }
                }
            }
            let mut ind = BTreeMap::new();
            if let Some(indent) = quote.indent {
                for (key, side) in
                    [("w:left", indent.left), ("w:right", indent.right)]
                {
                    if let Some(side) = side {
                        ind.insert(key.to_owned(), twips(side).to_string());
                    }
                }
            }
            border_box(quote, &mut ind);
            if !ind.is_empty() {
                descend(ppr, &["w:ind"]).attrs.extend(ind);
            }
            if let Some(color) = quote.color {
                let node = descend(style, &["w:rPr", "w:color"]);
                set_attrs(node, &[("w:val", &hex(color))]);
            }
        }
        _ => {}
    }
}

/// Writes `[design.table]` into writer's Table style (T114): the outer
/// rules on the table's top and bottom, the cells' x inset with no y inset
/// (the cells' Compact paragraphs hold it, R12), and the head row's weight,
/// fill and rule. The asset holds none of these.
fn paint_table(style: &mut XmlNode, design: &Design, lines: &WordLines) {
    let look = super::tables::TableLook::of(design);
    style
        .children
        .retain(|node| node.name != "w:tblPr" && node.name != "w:tblStylePr");
    let rule = |sz: u32| {
        [
            ("w:val", "single".to_owned()),
            ("w:sz", sz.to_string()),
            ("w:space", "0".to_owned()),
            ("w:color", look.colour.clone()),
        ]
    };
    let set = |node: &mut XmlNode, attrs: &[(&str, String)]| {
        for (name, value) in attrs {
            node.attrs.insert((*name).to_owned(), value.clone());
        }
    };
    let table = descend(style, &["w:tblPr"]);
    if look.outer > 0 {
        for side in ["w:top", "w:bottom"] {
            set(descend(table, &["w:tblBorders", side]), &rule(look.outer));
        }
    }
    let inset = look.inset.to_string();
    for (side, width) in [
        ("w:top", "0"),
        ("w:left", inset.as_str()),
        ("w:bottom", "0"),
        ("w:right", inset.as_str()),
    ] {
        let margin = descend(table, &["w:tblCellMar", side]);
        set_attrs(margin, &[("w:w", width), ("w:type", "dxa")]);
    }
    // C77: the head rows' face, as a header cell's (`Emitter::table`).
    let query = table_head(design);
    let face = query.as_ref().and_then(|query| lines.query(query));
    if !look.bold && face.is_none() && look.header == 0 && look.fill.is_none() {
        return;
    }
    let head = descend(style, &["w:tblStylePr"]);
    set_attrs(head, &[("w:type", "firstRow")]);
    let rpr = descend(head, &["w:rPr"]);
    if let Some(face) = &face {
        let name = face.name.as_str();
        let fonts = descend(rpr, &["w:rFonts"]);
        let attrs = [("w:ascii", name), ("w:hAnsi", name), ("w:cs", name)];
        set_attrs(fonts, &attrs);
    }
    let bold = Some(face.as_ref().map_or(look.bold, |face| face.bold));
    // A face's slant is written where the cells are italic (`face_run`).
    let slanted = query.is_some_and(|query| query.italic);
    let italic = face
        .as_ref()
        .and_then(|face| (slanted || face.italic).then_some(face.italic));
    for (tags, on) in [(["w:b", "w:bCs"], bold), (["w:i", "w:iCs"], italic)] {
        for tag in tags {
            match on {
                Some(true) => {
                    descend(rpr, &[tag]);
                }
                Some(false) if face.is_some() => {
                    set_attrs(descend(rpr, &[tag]), &[("w:val", "0")]);
                }
                _ => {}
            }
        }
    }
    if rpr.children.is_empty() {
        head.children.retain(|node| node.name != "w:rPr");
    }
    if look.header > 0 {
        let border = descend(head, &["w:tcPr", "w:tcBorders", "w:bottom"]);
        set(border, &rule(look.header));
    }
    if let Some(fill) = &look.fill {
        let shading = descend(head, &["w:tcPr", "w:shd"]);
        set_attrs(
            shading,
            &[("w:val", "clear"), ("w:color", "auto"), ("w:fill", fill)],
        );
    }
}

/// The callout styles by lower-case name, each with its colour token.
const CALLOUTS: [(&str, &str); 6] = [
    ("callout", "callout.other"),
    ("callout note", "callout.note"),
    ("callout tip", "callout.tip"),
    ("callout important", "callout.important"),
    ("callout warning", "callout.warning"),
    ("callout caution", "callout.caution"),
];

/// Writes `[design.code]`'s box, `[design.callout]`'s bar and the syntax
/// theme's token looks into writer's built-in styles (T113): the asset
/// holds none of their sizes or colours.
///
/// Source Code draws the box's left and right padding as hair lines in the
/// box's fill and has the fill; a code block's lines draw its top and
/// bottom (`Emitter::code_lines`). Between blocks Source Code keeps a
/// paragraph's space. A callout style draws the kind's bar, its width the
/// border's, its text the bar and the padding inside the column, with a
/// tint of the kind's colour only where `fill` asks for one (C24). A token
/// style takes its scope's look (C18).
fn paint_code(style: &mut XmlNode, name: &str, design: &Design) {
    let after = design
        .text
        .paragraph_spacing
        .or(defaults::builtin().text.paragraph_spacing)
        .map_or(0, twips)
        .to_string();
    // A prompt has no space above and a paragraph's below (D29).
    if name == "cell prompt" {
        let spacing = descend(style, &["w:pPr", "w:spacing"]);
        set_attrs(spacing, &[("w:before", "0"), ("w:after", &after)]);
    }
    if name == "source code" {
        let code = super::code::CodeBox::of(design);
        let ppr = descend(style, &["w:pPr"]);
        ppr.children.retain(|node| node.name != "w:pBdr");
        for (side, pad) in [("w:left", code.left), ("w:right", code.right)] {
            let border = descend(ppr, &["w:pBdr", side]);
            let space = super::code::side_space(pad).to_string();
            set_attrs(
                border,
                &[
                    ("w:val", "single"),
                    ("w:sz", &super::code::SIDE_SIZE.to_string()),
                    ("w:space", &space),
                    ("w:color", &code.fill),
                ],
            );
        }
        let shading = descend(ppr, &["w:shd"]);
        set_attrs(
            shading,
            &[("w:val", "clear"), ("w:color", "auto"), ("w:fill", &code.fill)],
        );
        let spacing = descend(ppr, &["w:spacing"]);
        set_attrs(spacing, &[("w:before", "0"), ("w:after", &after)]);
        let ind = descend(ppr, &["w:ind"]);
        set_attrs(
            ind,
            &[
                ("w:left", &code.inset_left().to_string()),
                ("w:right", &code.inset_right().to_string()),
            ],
        );
        // Justified text leaves code at its start, as HTML's `pre` and the
        // PDF's raw do: Word would justify a wrapped line (T118's Word
        // record).
        if design.text.justify == Some(true) {
            set_attrs(descend(ppr, &["w:jc"]), &[("w:val", "left")]);
        }
    }
    if let Some((_, key)) =
        CALLOUTS.iter().find(|(callout, _)| *callout == name)
    {
        paint_callout(style, name == "callout", key, design);
    }
    if super::code::is_token_style(name) {
        let look = super::code::theme(design)
            .map(|theme| super::code::token_look(theme, name))
            .unwrap_or_default();
        let rpr = descend(style, &["w:rPr"]);
        rpr.children.retain(|node| {
            !["w:b", "w:bCs", "w:i", "w:iCs", "w:color", "w:u"]
                .contains(&node.name.as_str())
        });
        for (on, tags) in
            [(look.bold, ["w:b", "w:bCs"]), (look.italic, ["w:i", "w:iCs"])]
        {
            if on {
                for tag in tags {
                    descend(rpr, &[tag]);
                }
            }
        }
        if let Some(color) = look.color {
            set_attrs(descend(rpr, &["w:color"]), &[("w:val", &hex(color))]);
        }
        if look.underline {
            set_attrs(descend(rpr, &["w:u"]), &[("w:val", "single")]);
        }
        // A token in the theme's text colour has no look of its own.
        if rpr.children.is_empty() {
            style.children.retain(|node| node.name != "w:rPr");
        }
    }
}

/// A callout style's bar (the left border in its kind's colour `key`) and,
/// on the base style, the inset of its text; `fill`'s tint where set.
fn paint_callout(style: &mut XmlNode, base: bool, key: &str, design: &Design) {
    let builtin = &defaults::builtin().callout;
    let callout = &design.callout;
    let width =
        callout.border_width.or(builtin.border_width).unwrap_or(Pt(0.0));
    let padding = callout.padding.or(builtin.padding).unwrap_or_default();
    let left = padding.left.unwrap_or(Pt(0.0));
    let ppr = descend(style, &["w:pPr"]);
    ppr.children.retain(|node| node.name != "w:shd");
    if eighths(width) == 0 {
        ppr.children.retain(|node| node.name != "w:pBdr");
    } else {
        let border = descend(ppr, &["w:pBdr", "w:left"]);
        let space = super::code::side_space(left).to_string();
        set_attrs(
            border,
            &[
                ("w:val", "single"),
                ("w:sz", &eighths(width).clamp(2, 96).to_string()),
                ("w:space", &space),
                ("w:color", &palette(design, key)),
            ],
        );
    }
    let fill = callout.fill.or(builtin.fill).unwrap_or(0.0);
    if fill > 0.0 {
        let tint =
            mix(&palette(design, key), &palette(design, "background"), fill);
        let shading = descend(ppr, &["w:shd"]);
        set_attrs(
            shading,
            &[("w:val", "clear"), ("w:color", "auto"), ("w:fill", &tint)],
        );
    }
    if base {
        let inset = Pt(width.0 + left.0);
        let ind = descend(ppr, &["w:ind"]);
        set_attrs(
            ind,
            &[
                ("w:left", &twips(inset).to_string()),
                (
                    "w:right",
                    &twips(padding.right.unwrap_or(Pt(0.0))).to_string(),
                ),
            ],
        );
    }
}

/// `amount` (0 to 1) of the colour `over` laid on `under`, both Word's hex,
/// as CSS `color-mix(in srgb, ...)` and Typst's `color.mix` mix them.
pub(crate) fn mix(over: &str, under: &str, amount: f64) -> String {
    let channel = |hex: &str, at: usize| {
        f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or(0))
    };
    let mixed = std::array::from_fn(|index| {
        let (over, under) =
            (channel(over, index * 2), channel(under, index * 2));
        (under + (over - under) * amount).round() as u8
    });
    hex(Color(mixed))
}

/// A paragraph style's definition with `<w:bidi w:val="0"/>`: writer's
/// Source Code stays left to right in a right-to-left document, as the
/// PDF's raw and HTML's code do (D61).
pub(crate) fn left_to_right(definition: &str) -> String {
    let (wrapped, _) = wrapper(definition);
    let root = parse_xml(&wrapped).expect("writer style definition is valid");
    let original = root.children.into_iter().next().expect("one style");
    let mut style = original.clone();
    set_attrs(descend(&mut style, &["w:pPr", "w:bidi"]), &[("w:val", "0")]);
    preserved(&style, &original, &wrapped)
}

/// Sets attributes of `node`, keeping its others.
fn set_attrs(node: &mut XmlNode, attrs: &[(&str, &str)]) {
    for (name, value) in attrs {
        node.attrs.insert((*name).to_owned(), (*value).to_owned());
    }
}

/// The element at `path` below `node`, inserting any that is missing in
/// schema order below a style and its paragraph and run properties.
fn descend<'a>(node: &'a mut XmlNode, path: &[&str]) -> &'a mut XmlNode {
    path.iter().fold(node, |node, name| {
        let index = match node.children.iter().position(|n| n.name == *name) {
            Some(index) => index,
            None => {
                // In schema order, which an undeclared design's styles
                // keep without the rewrite that reorders run properties.
                let order = match node.name.as_str() {
                    "w:rPr" => RPR,
                    "w:pPr" => PPR,
                    "w:style" => STYLE,
                    _ => &[],
                };
                let rank = |name: &str| order.iter().position(|&n| n == name);
                let index = match rank(name) {
                    Some(own) => node
                        .children
                        .iter()
                        .position(|n| rank(&n.name).is_some_and(|r| r > own))
                        .unwrap_or(node.children.len()),
                    None => node.children.len(),
                };
                let child = XmlNode {
                    name: (*name).to_owned(),
                    attrs: BTreeMap::new(),
                    children: Vec::new(),
                    text: String::new(),
                    range: 0..0,
                    open_end: 0,
                    close_start: 0,
                };
                node.children.insert(index, child);
                index
            }
        };
        &mut node.children[index]
    })
}

/// The `w:ascii` family of the document defaults' run properties.
fn default_family(tree: &XmlNode) -> Option<&str> {
    ["w:docDefaults", "w:rPrDefault", "w:rPr", "w:rFonts"]
        .iter()
        .try_fold(tree, |node, name| {
            node.children.iter().find(|child| child.name == *name)
        })
        .and_then(|fonts| fonts.attr("w:ascii"))
}

/// A line height as `w:spacing`'s `w:line` and `w:lineRule`.
///
/// A multiple uses the `auto` rule, which Word multiplies by the font's
/// single line rather than its size, so the value is divided by `family`'s
/// single line (see [`WordLines`]). An exact height is in twips.
pub(crate) fn word_line(
    height: LineHeight, lines: &WordLines, family: Option<&str>,
) -> (u32, &'static str) {
    match height {
        LineHeight::Multiple(n) => (lines.auto_line(n, family), "auto"),
        LineHeight::Exact(pt) => (twips(pt), "exact"),
    }
}

// A style/rPr extracted from the asset relies on its root's w namespace.
// The wrapper supplies that binding without adding xmlns to the fragment.
fn fragment(source: &str) -> XmlNode {
    let (wrapper, _) = wrapper(source);
    let root = parse_xml(&wrapper).expect("writer style fragment is valid");
    root.children.into_iter().next().expect("one style fragment")
}

/// `source` inside a root that binds the w namespace, and where `source`
/// starts in it.
fn wrapper(source: &str) -> (String, usize) {
    let open = format!("<root xmlns:w=\"{}\">", super::xml::NS_W);
    let offset = open.len();
    (format!("{open}{source}</root>"), offset)
}

/// `node` as XML, with `source`'s bytes wherever it still equals
/// `original`, and elsewhere `original`'s attribute order and the text
/// between its children: an undeclared design's styles then differ from
/// the asset only by the palette written into them (T111).
fn preserved(node: &XmlNode, original: &XmlNode, source: &str) -> String {
    if node == original {
        return source[node.range.clone()].to_owned();
    }
    let order =
        attribute_order(&source[original.range.start..original.open_end]);
    let attrs = order
        .iter()
        .filter_map(|name| node.attrs.get_key_value(*name))
        .chain(
            node.attrs
                .iter()
                .filter(|(name, _)| !order.contains(&name.as_str())),
        )
        .map(|(name, value)| format!(" {name}=\"{}\"", escape(value)))
        .collect::<String>();
    // The text before an original child is what followed its original
    // predecessor; a new child has none.
    let gap = |index: usize| {
        let from = match index {
            0 => original.open_end,
            _ => original.children[index - 1].range.end,
        };
        let to = original
            .children
            .get(index)
            .map_or(original.close_start, |child| child.range.start);
        &source[from..to]
    };
    let mut contents = String::new();
    for child in &node.children {
        let old = original
            .children
            .iter()
            .position(|old| !old.range.is_empty() && old.range == child.range);
        match old {
            Some(index) => {
                contents.push_str(gap(index));
                contents.push_str(&preserved(
                    child, &original.children[index], source,
                ));
            }
            None => contents.push_str(&element(child)),
        }
    }
    contents.push_str(gap(original.children.len()));
    if contents.is_empty() {
        format!("<{}{attrs}/>", node.name)
    } else {
        format!("<{}{attrs}>{contents}</{}>", node.name, node.name)
    }
}

/// The attribute names of an element's start tag, in their order.
fn attribute_order(tag: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = tag;
    while let Some(equals) = rest.find("=\"") {
        let name = rest[..equals].rsplit(char::is_whitespace).next();
        names.push(name.unwrap_or_default());
        let value = &rest[equals + 2..];
        rest = &value[value.find('"').map_or(value.len(), |end| end + 1)..];
    }
    names
}

/// Page size in twips: the design paper, else the configured paper.
pub(crate) fn page_size(design: &Design, paper: &str) -> (u32, u32) {
    paper_twips(design.page.paper.as_deref().unwrap_or(paper))
}

/// A paper's size in twips, the PDF's page of that name (D70): A4 for an
/// unknown name.
pub(crate) fn paper_twips(name: &str) -> (u32, u32) {
    let paper = crate::design::paper(Some(name));
    let twips = |side: typst::layout::Abs| twips(Pt(side.to_pt()));
    (twips(paper.width()), twips(paper.height()))
}

/// Whether page one needs furniture references of its own (`w:titlePg`):
/// a slot whose variants differ, or a first-page-only background picture.
pub(crate) fn first_page(design: &Design) -> bool {
    [&design.page.header, &design.page.footer]
        .into_iter()
        .flatten()
        .any(|slot| slot.first != slot.rest)
        || design.page.background.as_ref().is_some_and(|background| {
            background.pages == BackgroundPages::First
        })
}

/// Columns and break type of one section of a multi-column document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionColumns {
    /// Number of columns; one is a full-width section.
    pub count: u8,
    /// Space between the columns, in twips.
    pub space: u32,
    /// The section starts on the same page as the one before it.
    pub continuous: bool,
}

/// Generates page geometry with references to the planned furniture parts.
pub fn section(
    design: &Design, paper: &str, header_refs: &[(&str, String)],
    footer_refs: &[(&str, String)],
) -> String {
    section_with(design, paper, header_refs, footer_refs, None)
}

/// [`section`] for one section of a multi-column document, or for the
/// document's only section when `columns` is `None`. Every section repeats
/// the header and footer references, so the furniture does not change at a
/// section break, and footnote numbers run on across them. Only the first
/// section has `w:titlePg`: a page takes its furniture from the first
/// section on it, and a continuous section that happens to start at the top
/// of a later page would otherwise show the first-page header and footer.
pub fn section_with(
    design: &Design, paper: &str, header_refs: &[(&str, String)],
    footer_refs: &[(&str, String)], columns: Option<SectionColumns>,
) -> String {
    let (width, height) = page_size(design, paper);
    let mut refs = String::new();
    for (kind, values) in [("header", header_refs), ("footer", footer_refs)] {
        for (page, id) in values {
            refs.push_str(&format!(
                "<w:{kind}Reference w:type=\"{}\" r:id=\"{}\"/>",
                escape(page),
                escape(id),
            ));
        }
    }
    // An unset side is layer 0's, as in the PDF and HTML (D70).
    let margins = design.page.margin;
    let builtin = defaults::builtin().page.margin;
    let side = |side: Option<Pt>, builtin: Option<Pt>| {
        twips(side.or(builtin).expect("layer 0 sets every page margin"))
    };
    let top = side(margins.top, builtin.top);
    let right = side(margins.right, builtin.right);
    let bottom = side(margins.bottom, builtin.bottom);
    let left = side(margins.left, builtin.left);
    let (header, footer) = design.page.offsets();
    let header = twips(header);
    let footer = twips(footer);
    let continuous = columns.is_some_and(|columns| columns.continuous);
    let title = if first_page(design) && !continuous {
        "<w:titlePg/>"
    } else {
        ""
    };
    let (restart, kind, cols) = match columns {
        None => {
            let space = twips(crate::design::COLUMN_GAP);
            ("eachSect", "", format!("<w:cols w:space=\"{space}\"/>"))
        }
        Some(columns) => {
            let kind = if columns.continuous {
                "<w:type w:val=\"continuous\"/>"
            } else {
                ""
            };
            let space = columns.space;
            let cols = if columns.count > 1 {
                format!(
                    "<w:cols w:num=\"{}\" w:space=\"{space}\"/>",
                    columns.count
                )
            } else {
                format!("<w:cols w:space=\"{space}\"/>")
            };
            ("continuous", kind, cols)
        }
    };
    format!(
        "<w:sectPr>{refs}<w:footnotePr><w:numRestart w:val=\"{restart}\"/></w:footnotePr>{kind}<w:pgSz w:w=\"{width}\" w:h=\"{height}\"/><w:pgMar w:top=\"{top}\" w:right=\"{right}\" w:bottom=\"{bottom}\" w:left=\"{left}\" w:header=\"{header}\" w:footer=\"{footer}\" w:gutter=\"0\"/>{cols}{title}</w:sectPr>"
    )
}

/// Formats a paragraph style over its registered definition.
///
/// A vocabulary name's definition is writer's built-in one with the design's
/// tokens applied, so every key the design leaves unset keeps its built-in
/// value: outline levels, indents and tabs survive. A custom definition has
/// no properties of its own, so the design's keys are all there is.
pub fn style_xml(
    name: &str, style: &crate::design::Style, design: &Design,
    ids: &super::styles::StyleTable,
) -> String {
    use super::styles::StyleKind;
    use super::xml::NS_W;
    use crate::design::{Align, FontRef};
    // A §2.3 character name (Verbatim Char, Callout Title) has only run
    // properties.
    let kind = match super::styles::vocabulary_character(name) {
        Some(_) => StyleKind::Character,
        None => StyleKind::Paragraph,
    };
    let id = ids
        .id_for(name, kind)
        .expect("design style registered before formatting");
    let fragment =
        ids.definition_xml(id).expect("registered design definition");
    let source = format!("<root xmlns:w=\"{NS_W}\">{fragment}</root>");
    let root = parse_xml(&source).expect("registered style XML");
    let tree = &root.children[0];
    let attrs = tree
        .attrs
        .iter()
        .map(|(key, value)| format!("{key}=\"{}\"", escape(value)))
        .collect::<Vec<_>>()
        .join(" ");
    let mut definition = Props::new("w:style", STYLE).with_attrs(&attrs);
    for child in &tree.children {
        if let Some(&tag) = STYLE.iter().find(|&&tag| tag == child.name)
            && !["w:pPr", "w:rPr"].contains(&tag)
        {
            definition.set(tag, &source[child.range.clone()]);
        }
    }
    // The definition keeps its own name: Word knows its built-in styles by
    // theirs ("heading 1", "toc 1"), which a design key need not spell.
    if tree.children.iter().all(|n| n.name != "w:name") {
        let name = property("w:name", &[("w:val", name.to_owned())]);
        definition.set("w:name", name);
    }
    definition.set("w:qFormat", "<w:qFormat/>");
    let child = |tag: &str| tree.children.iter().find(|n| n.name == tag);
    let mut paragraph = seeded("w:pPr", PPR, child("w:pPr"));
    if style.keep_with_next {
        paragraph.set("w:keepNext", "<w:keepNext/>");
    }
    if style.keep_together {
        paragraph.set("w:keepLines", "<w:keepLines/>");
    }
    if let Some(frame) = &style.frame {
        paragraph.set("w:framePr", frame_pr(frame));
    }
    let mut spacing = child("w:pPr")
        .and_then(|node| node.children.iter().find(|n| n.name == "w:spacing"))
        .map(|node| node.attrs.clone())
        .unwrap_or_default();
    // A callout's space keys are its outer margins, which its first and
    // last paragraphs carry (`Emitter::callout`); between its paragraphs
    // the base's space stays.
    let outer = super::styles::vocabulary_paragraph(name) == Some("Callout");
    if let Some(space) = style.space_before.filter(|_| !outer) {
        spacing.insert("w:before".into(), twips(space).to_string());
    }
    if let Some(space) = style.space_after.filter(|_| !outer) {
        spacing.insert("w:after".into(), twips(space).to_string());
    }
    figure_spacing(&name.to_ascii_lowercase(), design, &mut spacing);
    if style.space_after.is_some() {
        rule_spacing(name, &mut spacing);
    }
    let family = match &style.font {
        Some(FontRef::Family(family)) => Some(family.as_str()),
        Some(role) => design.font_for(role).map(|font| font.family.as_str()),
        None => None,
    };
    // Source Code's lines are `[design.code] line_height` apart where the
    // style names no height of its own.
    let height = style.line_height.or_else(|| {
        (super::styles::vocabulary_paragraph(name) == Some("Source Code"))
            .then_some(design.code.line_height)
            .flatten()
    });
    // A style in another family than the body's keeps the body's multiple
    // of its own size, as HTML and the PDF do. Word's `auto` rule
    // multiplies the font's single line, so the multiple is divided by the
    // style's font rather than inherited from the defaults' (Cell Prompt,
    // T113).
    let body = design.fonts.body.as_ref().map(|font| font.family.as_str());
    let height = height.or_else(|| {
        design.text.line_height.filter(|height| {
            matches!(height, LineHeight::Multiple(_))
                && family.is_some()
                && family != body
        })
    });
    if let Some(height) = height {
        // The style's own font, else the one its definition names, else
        // the body's.
        let family = family
            .or_else(|| {
                child("w:rPr")
                    .and_then(|run| {
                        run.children.iter().find(|n| n.name == "w:rFonts")
                    })
                    .and_then(|fonts| fonts.attr("w:ascii"))
            })
            .or_else(|| design.fonts.body.as_ref().map(|f| f.family.as_str()));
        let (line, rule) = word_line(height, ids.lines(), family);
        spacing.insert("w:line".into(), line.to_string());
        spacing.insert("w:lineRule".into(), rule.into());
    }
    if !spacing.is_empty() {
        let attrs = spacing_attrs(&spacing);
        paragraph.set("w:spacing", property("w:spacing", &attrs));
    }
    // The lines of one header or footer form one block whose outer margins
    // the space keys are, so no space separates the lines. The paragraphs
    // of one div form a block too, but keep their own space between
    // themselves, which the emitter writes on them (`Emitter::space_div`).
    // Writer selects the other built-in names per block (body paragraphs,
    // headings, contents entries, captions), so their space separates
    // consecutive paragraphs of the same style.
    let lines = name.eq_ignore_ascii_case(super::styles::HEADER)
        || super::styles::vocabulary_paragraph(name) == Some("footer");
    if lines && (style.space_before.is_some() || style.space_after.is_some()) {
        paragraph.set("w:contextualSpacing", "<w:contextualSpacing/>");
    }
    if style.indent.is_some() || style.border.is_some() {
        let mut attrs = child("w:pPr")
            .and_then(|node| node.children.iter().find(|n| n.name == "w:ind"))
            .map(|node| node.attrs.clone())
            .unwrap_or_default();
        if let Some(indent) = style.indent {
            for (key, side) in
                [("w:left", indent.left), ("w:right", indent.right)]
            {
                if let Some(side) = side {
                    attrs.insert(key.into(), twips(side).to_string());
                }
            }
            // A note's first line is its first paragraph's alone, which
            // the emitter indents (D32).
            let note = super::styles::vocabulary_paragraph(name)
                == Some("Footnote Text");
            line_indent(&indent, !note, &mut attrs);
        }
        border_box(style, &mut attrs);
        if !attrs.is_empty() {
            let attrs: Vec<_> = attrs
                .iter()
                .map(|(key, value)| (key.as_str(), value.clone()))
                .collect();
            paragraph.set("w:ind", property("w:ind", &attrs));
        }
    }
    if let Some(border) = &style.border {
        paragraph.set("w:pBdr", paragraph_border(border, style.padding));
    }
    if let Some(fill) = style.fill {
        paragraph.set(
            "w:shd",
            property(
                "w:shd",
                &[
                    ("w:val", "clear".into()),
                    ("w:color", "auto".into()),
                    ("w:fill", hex(fill)),
                ],
            ),
        );
    }
    if let Some(align) = style.align {
        let align = match align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify => "both",
        };
        paragraph.set("w:jc", property("w:jc", &[("w:val", align.into())]));
    }
    if kind == StyleKind::Paragraph {
        definition.set("w:pPr", paragraph.to_xml());
    }
    let mut run = seeded("w:rPr", RPR, child("w:rPr"));
    // C77: a weight names the face Typst selects, by the name and the bits
    // Word reaches it by; without a readable file of the family, the
    // style's own font and `w:b` from 600 up (D52).
    let face = style_face(style, design, ids, id);
    let named = match &face {
        Some((_, face)) => Some(face.name.as_str()),
        None => family.filter(|_| style.font.is_some()),
    };
    if let Some(family) = named {
        run.set("w:rFonts", fonts(family));
    }
    if let Some(weight) = style.weight {
        let bold = face.as_ref().map_or(weight.0 >= 600, |(_, face)| face.bold);
        for tag in ["w:b", "w:bCs"] {
            run.set(
                tag,
                if bold {
                    format!("<{tag}/>")
                } else {
                    format!("<{tag} w:val=\"0\"/>")
                },
            );
        }
    }
    let italic = match &face {
        Some((query, face)) if query.italic || face.italic => Some(face.italic),
        Some((_, face)) => style.italic.map(|_| face.italic),
        None => style.italic,
    };
    if let Some(italic) = italic {
        for tag in ["w:i", "w:iCs"] {
            run.set(
                tag,
                if italic {
                    format!("<{tag}/>")
                } else {
                    format!("<{tag} w:val=\"0\"/>")
                },
            );
        }
    }
    match style.case {
        Some(crate::design::Case::Upper) => {
            run.set("w:caps", "<w:caps/>");
        }
        Some(crate::design::Case::SmallCaps) => {
            run.set("w:smallCaps", "<w:smallCaps/>");
        }
        None => {}
    }
    if let Some(color) = style.color {
        run.set("w:color", property("w:color", &[("w:val", hex(color))]));
    }
    if let Some(spacing) = style.letter_spacing {
        // Twentieths of a point, signed.
        let value = (spacing.0 * 20.0).round() as i32;
        run.set(
            "w:spacing",
            property("w:spacing", &[("w:val", value.to_string())]),
        );
    }
    if let Some(size) = style.size {
        for tag in ["w:sz", "w:szCs"] {
            run.set(
                tag,
                property(tag, &[("w:val", half_points(size).to_string())]),
            );
        }
    }
    definition.set("w:rPr", run.to_xml());
    definition.to_xml()
}

/// The sides a border draws, each with its `w:pBdr` tag.
fn border_sides(
    border: &crate::design::Border,
) -> &'static [(&'static str, crate::design::BorderSide)] {
    use crate::design::BorderSide;
    match border.side {
        BorderSide::All => &[
            ("w:top", BorderSide::Top),
            ("w:left", BorderSide::Left),
            ("w:bottom", BorderSide::Bottom),
            ("w:right", BorderSide::Right),
        ],
        BorderSide::Top => &[("w:top", BorderSide::Top)],
        BorderSide::Left => &[("w:left", BorderSide::Left)],
        BorderSide::Bottom => &[("w:bottom", BorderSide::Bottom)],
        BorderSide::Right => &[("w:right", BorderSide::Right)],
    }
}

/// A border's stroke width: its own, else 0.75 pt.
fn border_width(border: &crate::design::Border) -> Pt {
    border.width.unwrap_or(Pt(0.75))
}

/// The space between a border's stroke and the text on `side`: the
/// border's gap, else the padding on that side, else 0.
fn border_gap(
    border: &crate::design::Border, padding: Option<crate::design::Margin>,
    side: crate::design::BorderSide,
) -> Pt {
    use crate::design::BorderSide;
    let padding = padding.and_then(|padding| match side {
        BorderSide::Top => padding.top,
        BorderSide::Left => padding.left,
        BorderSide::Bottom => padding.bottom,
        _ => padding.right,
    });
    border.gap.or(padding).unwrap_or(Pt(0.0))
}

/// A style's first-line or hanging indent (C47) on `attrs`, its `w:ind`
/// attributes so far: `w:firstLine`, or `w:hanging` with the left indent
/// moved in by it, since Word's `w:left` is where the lines after the
/// first start and `hanging` is measured from the left indent. A zero
/// hanging gives way to a first-line indent set beside it.
/// `first_line` is false where the style's first-line indent is not
/// written on the style.
fn line_indent(
    indent: &crate::design::Indent, first_line: bool,
    attrs: &mut BTreeMap<String, String>,
) {
    let hanging = indent.hanging.map(twips);
    let first = indent.first_line.filter(|_| first_line).map(twips);
    let value = |attrs: &BTreeMap<String, String>, key: &str| {
        attrs.get(key).and_then(|value| value.parse::<i64>().ok())
    };
    // Where the first line starts with no first-line indent.
    let left = match indent.left {
        Some(left) => Some(i64::from(twips(left))),
        None => value(attrs, "w:left")
            .map(|left| left - value(attrs, "w:hanging").unwrap_or(0)),
    };
    match (first, hanging) {
        (_, Some(hanging)) if hanging > 0 || first.is_none() => {
            let left = left.unwrap_or(0) + i64::from(hanging);
            attrs.remove("w:firstLine");
            attrs.insert("w:left".into(), left.to_string());
            attrs.insert("w:hanging".into(), hanging.to_string());
        }
        (Some(first), _) => {
            attrs.remove("w:hanging");
            if let Some(left) = left {
                attrs.insert("w:left".into(), left.to_string());
            }
            attrs.insert("w:firstLine".into(), first.to_string());
        }
        _ => {}
    }
}

/// HTML's border box on a bordered left or right side (D26): the indent,
/// then the stroke, then the gap, then the text. Word's `w:ind` is where
/// the text starts and Word draws the stroke `w:space` outside it, so the
/// indent grows by the stroke's width and the gap. `attrs` holds the
/// definition's `w:ind` attributes so far.
fn border_box(
    style: &crate::design::Style, attrs: &mut BTreeMap<String, String>,
) {
    use crate::design::BorderSide;
    let Some(border) = &style.border else {
        return;
    };
    for &(_, side) in border_sides(border) {
        let key = match side {
            BorderSide::Left => "w:left",
            BorderSide::Right => "w:right",
            _ => continue,
        };
        let inset =
            border_width(border).0 + border_gap(border, style.padding, side).0;
        let base = attrs
            .get(key)
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(0);
        let left = base + i64::from(twips(Pt(inset)));
        attrs.insert(key.into(), left.to_string());
    }
}

/// The Horizontal Rule's paragraph is the stroke and an exact line below
/// it (C8); the line comes out of the design's space after, so that the
/// stroke sits the style's space before and after from the paragraphs
/// around it (the asset's space after is already short of its line).
fn rule_spacing(name: &str, spacing: &mut BTreeMap<String, String>) {
    if super::styles::vocabulary_paragraph(name) != Some("Horizontal Rule")
        || spacing.get("w:lineRule").map(String::as_str) != Some("exact")
    {
        return;
    }
    let value = |key: &str| {
        spacing.get(key).and_then(|value| value.parse::<u32>().ok())
    };
    if let (Some(after), Some(line)) = (value("w:after"), value("w:line")) {
        spacing
            .insert("w:after".into(), after.saturating_sub(line).to_string());
    }
}

/// How much further from the text Word draws a left border's stroke than
/// its `w:space` says (design.md §0.4, D26): 1.40 pt.
///
/// Word for Mac 16.115.2 read it on 2026-11-26
/// (`docs/dev/word-record/t112/readings.json`, every line with a
/// `border`): the predicted inner edge, the first-line indent less
/// `w:space`, less the edge read in the capture is 1.39 or 1.40 pt on 17 of
/// the 20 bordered lines and 1.24 or 1.25 pt on the other three (the nested
/// quote and, in both lists documents, the second-level item in a quote),
/// with a median of 1.40 and a mean of 1.375. It is the same for `w:space`
/// 0, 4 and 14 and for `w:sz` 4 and 12 (the variant's lines), so it is
/// neither the whole-point `w:space` nor the stroke's width. Read again
/// after the fix (`readings-round2.json`), a right border stands 1.44 pt
/// out and a left one 1.41, so one offset serves both sides.
const WORD_BORDER_OFFSET: Pt = Pt(1.4);

/// A style's border as `w:pBdr`: one line per bordered side, its gap (else
/// the padding on that side) as the space to the text, which Word holds in
/// whole points up to 31. On a left or right side that space is the gap
/// less [`WORD_BORDER_OFFSET`], so that Word's stroke ends the gap before
/// the text, as HTML's and the PDF's do (D26); a top or bottom side keeps
/// the gap.
pub(crate) fn paragraph_border(
    border: &crate::design::Border, padding: Option<crate::design::Margin>,
) -> String {
    let lines = border_lines(border, padding)
        .into_iter()
        .map(|(tag, attrs)| property(tag, &attrs))
        .collect::<String>();
    format!("<w:pBdr>{lines}</w:pBdr>")
}

/// The lines of [`paragraph_border`]: each bordered side's tag and
/// attributes, in schema order.
fn border_lines(
    border: &crate::design::Border, padding: Option<crate::design::Margin>,
) -> Vec<(&'static str, Vec<(&'static str, String)>)> {
    use crate::design::BorderSide;
    let width = border_width(border);
    let mut lines = Vec::new();
    for &(tag, side) in border_sides(border) {
        let gap = border_gap(border, padding, side);
        let space = match side {
            BorderSide::Left | BorderSide::Right => {
                gap.0 - WORD_BORDER_OFFSET.0
            }
            _ => gap.0,
        };
        let attrs = vec![
            ("w:val", "single".to_string()),
            ("w:sz", eighths(width).clamp(2, 96).to_string()),
            ("w:space", (space.round().clamp(0.0, 31.0) as u32).to_string()),
            ("w:color", border.color.map(hex).unwrap_or_else(|| "auto".into())),
        ];
        lines.push((tag, attrs));
    }
    lines
}

/// A div style's frame (design.md §8.6): placed between the margins,
/// vertically from the paragraph it is anchored to, with text around it.
fn frame_pr(frame: &crate::design::Frame) -> String {
    use crate::design::Align;
    let mut attrs = Vec::new();
    if let Some(width) = frame.width {
        attrs.push(("w:w", twips(width).to_string()));
    }
    if let Some(gap) = frame.gap {
        attrs.push(("w:hSpace", twips(gap).to_string()));
    }
    attrs.push(("w:wrap", "around".into()));
    attrs.push(("w:vAnchor", "text".into()));
    attrs.push(("w:hAnchor", "margin".into()));
    let align = match frame.align {
        Align::Center => "center",
        Align::Right => "right",
        Align::Left | Align::Justify => "left",
    };
    attrs.push(("w:xAlign", align.into()));
    let offset = (frame.offset.0 * 20.0).round() as i32;
    attrs.push(("w:y", offset.to_string()));
    property("w:framePr", &attrs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{Color, Font, Margin};

    fn design() -> Design {
        let mut design = Design { declared: true, ..Design::default() };
        design.fonts.body =
            Some(Font { family: "Body Family".into(), files: Vec::new() });
        design.fonts.heading =
            Some(Font { family: "Heading Family".into(), files: Vec::new() });
        design.fonts.mono =
            Some(Font { family: "Code Family".into(), files: Vec::new() });
        design.text.size = Some(Pt(12.0));
        design.text.line_height = Some(LineHeight::Multiple(1.35));
        design.text.paragraph_spacing = Some(Pt(3.6 * 72.0 / 25.4));
        design.colors.text = Some(Color([36; 3]));
        design.colors.link = Some(Color([169, 109, 75]));
        design
    }

    fn descendant<'a>(node: &'a XmlNode, path: &[&str]) -> &'a XmlNode {
        if let Some((first, rest)) = path.split_first() {
            descendant(
                node.children.iter().find(|n| n.name == *first).unwrap(),
                rest,
            )
        } else {
            node
        }
    }

    #[test]
    fn tokens_edit_defaults_and_relative_vocabulary_styles() {
        let source = crate::vendor::get_str("docx/styles.xml").unwrap();
        let tree =
            parse_xml(&apply_tokens(&source, &design(), &WordLines::default()))
                .unwrap();
        let defaults = descendant(&tree, &["w:docDefaults"]);
        let font = descendant(defaults, &["w:rPrDefault", "w:rPr", "w:rFonts"]);
        assert_eq!(font.attr("w:ascii"), Some("Body Family"));
        assert_eq!(
            descendant(defaults, &["w:rPrDefault", "w:rPr", "w:sz"])
                .attr("w:val"),
            Some("24")
        );
        // 1.35 lines in Calibri's single line, which stands in for the
        // unread Body Family: 1.35 × 240 / 1.2207.
        let spacing =
            descendant(defaults, &["w:pPrDefault", "w:pPr", "w:spacing"]);
        assert_eq!(spacing.attr("w:line"), Some("265"));
        assert_eq!(spacing.attr("w:lineRule"), Some("auto"));
        assert_eq!(spacing.attr("w:after"), Some("204"));
        // The headings and the title block have no run properties to edit:
        // their faces are the design's styles (T109).
        let heading = tree
            .children
            .iter()
            .find(|n| n.attr("w:styleId") == Some("Heading1"))
            .unwrap();
        assert!(heading.children.iter().all(|n| n.name != "w:rPr"));
        let code = tree
            .children
            .iter()
            .find(|n| n.attr("w:styleId") == Some("SourceCode"))
            .unwrap();
        assert_eq!(
            descendant(code, &["w:rPr", "w:rFonts"]).attr("w:ascii"),
            Some("Code Family")
        );
        let link = tree
            .children
            .iter()
            .find(|n| n.attr("w:styleId") == Some("Hyperlink"))
            .unwrap();
        assert_eq!(
            descendant(link, &["w:rPr", "w:color"]).attr("w:val"),
            Some("A96D4B")
        );

        // The paragraph spacing replaces Body Text's own 6 pt before and
        // after; First Paragraph inherits it and Compact keeps its own.
        let style = |tree: &XmlNode, id: &str| {
            tree.children
                .iter()
                .find(|n| n.attr("w:styleId") == Some(id))
                .unwrap()
                .clone()
        };
        let body = style(&tree, "BodyText");
        let spacing = descendant(&body, &["w:pPr", "w:spacing"]);
        assert_eq!(spacing.attr("w:before"), Some("0"));
        assert_eq!(spacing.attr("w:after"), Some("204"));
        assert!(
            style(&tree, "FirstParagraph")
                .children
                .iter()
                .all(|n| n.name != "w:pPr")
        );
        let compact = style(&tree, "Compact");
        let spacing = descendant(&compact, &["w:pPr", "w:spacing"]);
        assert_eq!(spacing.attr("w:before"), Some("36"));
        assert_eq!(spacing.attr("w:after"), Some("36"));

        // Without the token Body Text keeps its built-in spacing.
        let mut unset = design();
        unset.text.paragraph_spacing = None;
        let tree =
            parse_xml(&apply_tokens(&source, &unset, &WordLines::default()))
                .unwrap();
        let body = style(&tree, "BodyText");
        let spacing = descendant(&body, &["w:pPr", "w:spacing"]);
        assert_eq!(spacing.attr("w:before"), Some("120"));
        assert_eq!(spacing.attr("w:after"), Some("120"));
    }

    #[test]
    fn line_multiples_divide_by_the_single_line_of_the_body_font() {
        let source = crate::vendor::get_str("docx/styles.xml").unwrap();
        let line = |design: &Design, lines: &WordLines| {
            let tree =
                parse_xml(&apply_tokens(&source, design, lines)).unwrap();
            descendant(
                &tree,
                &["w:docDefaults", "w:pPrDefault", "w:pPr", "w:spacing"],
            )
            .attr("w:line")
            .map(str::to_owned)
        };
        let lines =
            WordLines::default().with("Body Family", 1.5).with("Calibri", 1.25);
        // 1.35 × 240 / 1.5.
        assert_eq!(line(&design(), &lines).as_deref(), Some("216"));
        // Without a body font, the family the document defaults name.
        let mut unset = design();
        unset.fonts.body = None;
        assert_eq!(line(&unset, &lines).as_deref(), Some("259"));
        unset.text.line_height = Some(LineHeight::Exact(Pt(15.0)));
        assert_eq!(line(&unset, &lines).as_deref(), Some("300"));
    }

    #[test]
    fn style_lines_use_their_font_and_furniture_lines_sit_together() {
        use crate::design::{FontRef, Style};
        use crate::docx::{StyleKind, StyleTable};
        let lines = WordLines::default()
            .with("Body Family", 1.5)
            .with("Heading Family", 1.2)
            .with("Display Face", 1.6);
        let mut design = design();
        let multiple = |n| Some(LineHeight::Multiple(n));
        design.styles = [
            (
                "Heading 2",
                Style {
                    font: Some(FontRef::Heading),
                    line_height: multiple(1.2),
                    ..Style::default()
                },
            ),
            (
                "Pull Quote",
                Style {
                    font: Some(FontRef::Family("Display Face".into())),
                    line_height: multiple(1.5),
                    ..Style::default()
                },
            ),
            (
                "Postscript",
                Style { line_height: multiple(1.5), ..Style::default() },
            ),
            (
                "Signature",
                Style {
                    line_height: Some(LineHeight::Exact(Pt(12.1))),
                    ..Style::default()
                },
            ),
        ]
        .into_iter()
        .map(|(name, style)| (name.to_owned(), style))
        .collect();
        let mut table =
            StyleTable::generated_with_lines(&design, lines.clone());
        table.ensure("footer", StyleKind::Paragraph);
        table.ensure(super::super::styles::HEADER, StyleKind::Paragraph);
        let tree = parse_xml(&table.to_xml()).unwrap();
        let spacing = |id: &str| {
            let style = tree
                .children
                .iter()
                .find(|n| n.attr("w:styleId") == Some(id))
                .unwrap_or_else(|| panic!("missing style {id}"));
            let spacing = descendant(style, &["w:pPr", "w:spacing"]);
            ["w:before", "w:after", "w:line", "w:lineRule"]
                .map(|key| spacing.attr(key).map(str::to_owned))
        };
        let some = |value: &str| Some(value.to_owned());
        // The heading role's font, an explicit family, the body font, and
        // an exact height in twips.
        assert_eq!(spacing("Heading2")[2..], [some("240"), some("auto")]);
        assert_eq!(spacing("PullQuote")[2..], [some("225"), some("auto")]);
        assert_eq!(spacing("Postscript")[2..], [some("240"), some("auto")]);
        assert_eq!(spacing("Signature")[2..], [some("242"), some("exact")]);
        // Furniture lines take neither the document defaults' paragraph
        // spacing nor Body Text's, and inherit the line height.
        assert_eq!(spacing("Footer"), [some("0"), some("0"), None, None]);
        assert_eq!(spacing("Header"), [some("0"), some("0"), None, None]);

        // A theme's Header and footer keys still win, key by key.
        design.styles = [
            (
                "footer",
                Style { space_after: Some(Pt(2.0)), ..Style::default() },
            ),
            (
                "Header",
                Style { space_before: Some(Pt(3.0)), ..Style::default() },
            ),
        ]
        .into_iter()
        .map(|(name, style)| (name.to_owned(), style))
        .collect();
        let tree = parse_xml(
            &StyleTable::generated_with_lines(&design, lines).to_xml(),
        )
        .unwrap();
        let spacing = |id: &str| {
            let style = tree
                .children
                .iter()
                .find(|n| n.attr("w:styleId") == Some(id))
                .unwrap_or_else(|| panic!("missing style {id}"));
            let spacing = descendant(style, &["w:pPr", "w:spacing"]);
            ["w:before", "w:after"]
                .map(|key| spacing.attr(key).map(str::to_owned))
        };
        assert_eq!(spacing("Footer"), [some("0"), some("40")]);
        assert_eq!(spacing("Header"), [some("60"), some("0")]);
    }

    #[test]
    fn vocabulary_styles_keep_unset_built_in_properties() {
        use crate::design::{Align, FontRef, Style, Weight};
        use crate::docx::StyleTable;
        let mut design = design();
        let styles = [
            (
                "TOC Heading",
                Style {
                    font: Some(FontRef::Family("Display Face".into())),
                    size: Some(Pt(18.0)),
                    weight: Some(Weight(400)),
                    color: Some(Color([10, 47, 65])),
                    ..Style::default()
                },
            ),
            ("toc 2", Style { space_after: Some(Pt(0.0)), ..Style::default() }),
            (
                "Body Text",
                Style { space_before: Some(Pt(3.0)), ..Style::default() },
            ),
            (
                "footer",
                Style { space_after: Some(Pt(0.0)), ..Style::default() },
            ),
            ("Title", Style { size: Some(Pt(30.0)), ..Style::default() }),
            (
                "Heading 3",
                Style {
                    weight: Some(Weight(400)),
                    align: Some(Align::Left),
                    ..Style::default()
                },
            ),
            (
                "Postscript",
                Style {
                    space_before: Some(Pt(6.0)),
                    keep_with_next: true,
                    ..Style::default()
                },
            ),
        ];
        design.styles =
            styles.into_iter().map(|(name, s)| (name.to_owned(), s)).collect();
        let xml = StyleTable::generated(&design).to_xml();
        let tree = parse_xml(&xml).unwrap();
        let style = |id: &str| {
            tree.children
                .iter()
                .find(|n| n.attr("w:styleId") == Some(id))
                .unwrap_or_else(|| panic!("missing style {id}"))
        };
        let names = |node: &XmlNode| {
            node.children.iter().map(|n| n.name.clone()).collect::<Vec<_>>()
        };

        // A design rPr over a definition without one, keeping its pPr.
        let toc_heading = style("TOCHeading");
        assert_eq!(
            descendant(toc_heading, &["w:basedOn"]).attr("w:val"),
            Some("Heading1")
        );
        assert_eq!(
            descendant(toc_heading, &["w:pPr", "w:outlineLvl"]).attr("w:val"),
            Some("9")
        );
        let run = descendant(toc_heading, &["w:rPr"]);
        assert_eq!(
            names(run),
            ["w:rFonts", "w:b", "w:bCs", "w:color", "w:sz", "w:szCs"]
        );
        assert_eq!(
            descendant(run, &["w:rFonts"]).attr("w:ascii"),
            Some("Display Face")
        );
        assert_eq!(descendant(run, &["w:b"]).attr("w:val"), Some("0"));
        assert_eq!(descendant(run, &["w:sz"]).attr("w:val"), Some("36"));

        // Only the set side is written, and a built-in name gets no
        // contextual spacing (consecutive contents entries keep the space
        // the design gives them). A contents entry is never hyphenated
        // (C102).
        let toc2 = descendant(style("TOC2"), &["w:pPr"]);
        assert_eq!(names(toc2), ["w:suppressAutoHyphens", "w:spacing"]);
        let spacing = descendant(toc2, &["w:spacing"]);
        assert_eq!(spacing.attr("w:before"), None);
        assert_eq!(spacing.attr("w:after"), Some("0"));

        // A Body Text key overrides the paragraph spacing's before and keeps
        // its after, without contextual spacing between body paragraphs.
        let body = descendant(style("BodyText"), &["w:pPr"]);
        assert_eq!(names(body), ["w:spacing"]);
        let spacing = descendant(body, &["w:spacing"]);
        assert_eq!(spacing.attr("w:before"), Some("60"));
        assert_eq!(spacing.attr("w:after"), Some("204"));

        // The footer's lines form one block, so it does get it.
        let footer = descendant(style("Footer"), &["w:pPr"]);
        assert!(names(footer).contains(&"w:contextualSpacing".to_owned()));

        // Unset keys keep the built-in keeps; the set size is written.
        let title = style("Title");
        assert_eq!(
            names(descendant(title, &["w:pPr"]))[..2],
            ["w:keepNext", "w:keepLines"]
        );
        assert_eq!(
            descendant(title, &["w:rPr", "w:sz"]).attr("w:val"),
            Some("60")
        );

        // A set key replaces the built-in child of the same name.
        let heading = style("Heading3");
        assert_eq!(
            descendant(heading, &["w:pPr", "w:jc"]).attr("w:val"),
            Some("left")
        );
        assert_eq!(
            descendant(heading, &["w:pPr", "w:outlineLvl"]).attr("w:val"),
            Some("2")
        );
        assert_eq!(
            descendant(heading, &["w:rPr", "w:b"]).attr("w:val"),
            Some("0")
        );
        assert_eq!(
            descendant(heading, &["w:rPr", "w:bCs"]).attr("w:val"),
            Some("0")
        );

        // A custom name starts from an empty definition, as before.
        let custom = style("Postscript");
        assert_eq!(
            descendant(custom, &["w:basedOn"]).attr("w:val"),
            Some("BodyText")
        );
        // No contextual spacing: the emitter spaces a div's paragraphs. No
        // keep either: the emitter keeps a div's paragraphs (C70).
        assert_eq!(names(descendant(custom, &["w:pPr"])), ["w:spacing"]);
        assert!(custom.children.iter().all(|n| n.name != "w:rPr"));
    }

    #[test]
    fn only_header_and_footer_lines_get_contextual_spacing() {
        use crate::design::Style;
        use crate::docx::styles::{StyleKind, StyleTable};
        let mut design = design();
        let spaced = Style { space_after: Some(Pt(6.0)), ..Style::default() };
        for name in ["Header", "footer", "Closing", "Caption"] {
            design.styles.insert(name.into(), spaced.clone());
        }
        let table = StyleTable::generated(&design);
        let contextual = |name: &str| {
            let id = table.id_for(name, StyleKind::Paragraph).unwrap();
            table.definition_xml(id).unwrap().contains("w:contextualSpacing")
        };
        assert!(contextual("Header"));
        assert!(contextual("footer"));
        assert!(!contextual("Closing"));
        assert!(!contextual("Caption"));
    }

    #[test]
    fn bare_vocabulary_fragments_keep_their_enclosing_namespace_contract() {
        let source = "<w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/><w:rPr><w:color w:val=\"0000FF\"/></w:rPr></w:style>";
        let xml = apply_tokens(source, &design(), &WordLines::default());
        assert!(!xml.contains("xmlns:"));
        let root = fragment(&xml);
        assert_eq!(root.name, "w:style");
        assert_eq!(
            descendant(&root, &["w:rPr", "w:color"]).attr("w:val"),
            Some("A96D4B")
        );
    }

    #[test]
    fn undeclared_styles_keep_the_asset_bytes_besides_the_palette() {
        let source = concat!(
            "<w:style w:type=\"paragraph\" w:styleId=\"BlockText\">",
            "<w:name w:val=\"Block Text\"/><w:pPr><w:pBdr>",
            "<w:left w:val=\"single\" w:sz=\"18\" w:space=\"8\"/></w:pBdr>",
            "<w:ind w:left=\"480\" w:right=\"480\"/></w:pPr><w:rPr/></w:style>",
        );
        let xml =
            apply_tokens(source, &Design::default(), &WordLines::default());
        assert_eq!(
            xml,
            concat!(
                "<w:style w:type=\"paragraph\" w:styleId=\"BlockText\">",
                "<w:name w:val=\"Block Text\"/><w:pPr><w:pBdr>",
                "<w:left w:val=\"single\" w:sz=\"18\" w:space=\"8\" ",
                "w:color=\"C8C9C3\"/></w:pBdr>",
                "<w:ind w:left=\"480\" w:right=\"480\"/></w:pPr>",
                "<w:rPr><w:color w:val=\"5C626D\"/></w:rPr></w:style>",
            )
        );
        let normal = concat!(
            "\n<w:style w:type=\"paragraph\" w:default=\"1\" ",
            "w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\n",
        );
        let xml =
            apply_tokens(normal, &Design::default(), &WordLines::default());
        assert_eq!(xml, normal);
    }

    #[test]
    fn geometry_uses_unrounded_points_and_layer_zero_for_unset_sides() {
        let mut design = design();
        design.page.margin = Margin {
            top: Some(Pt(50.0 * 72.0 / 25.4)),
            left: Some(Pt(22.0 * 72.0 / 25.4)),
            ..Margin::default()
        };
        let xml = section(
            &design,
            "us-letter",
            &[],
            &[("default", "rFooter".into())],
        );
        assert!(xml.contains("w:w=\"12240\" w:h=\"15840\""));
        assert!(xml.contains(
            "w:top=\"2835\" w:right=\"1417\" w:bottom=\"1417\" w:left=\"1247\""
        ));
        assert_eq!(twips(Pt(0.025)), 1);
        assert_eq!(half_points(Pt(0.25)), 1);
        assert_eq!(eighths(Pt(0.0625)), 1);
    }

    #[test]
    fn side_borders_leave_word_its_offset_out_of_the_gap() {
        use crate::design::{Border, BorderSide};
        let space = |side, gap| {
            let border = Border {
                side,
                width: Some(Pt(1.5)),
                color: None,
                gap: Some(Pt(gap)),
            };
            let xml = paragraph_border(&border, None);
            let at = xml.find("w:space=\"").unwrap() + "w:space=\"".len();
            let end = at + xml[at..].find('"').unwrap();
            xml[at..end].parse::<u32>().unwrap()
        };
        // Word draws a side border 1.4 pt further out than `w:space`
        // (D26): layer 0's quote, a 13.75 pt gap, is 12.35 → 12.
        assert_eq!(space(BorderSide::Left, 13.75), 12);
        assert_eq!(space(BorderSide::Right, 13.75), 12);
        assert_eq!(space(BorderSide::Left, 4.0), 3);
        // Clamped to Word's 0 to 31 points.
        assert_eq!(space(BorderSide::Left, 1.0), 0);
        assert_eq!(space(BorderSide::Left, 40.0), 31);
        // Top and bottom borders matched the model: the gap itself.
        assert_eq!(space(BorderSide::Top, 13.75), 14);
        assert_eq!(space(BorderSide::Bottom, 4.0), 4);
        let all = paragraph_border(
            &Border {
                side: BorderSide::All,
                width: None,
                color: None,
                gap: Some(Pt(6.0)),
            },
            None,
        );
        for (tag, space) in
            [("top", 6), ("left", 5), ("bottom", 6), ("right", 5)]
        {
            assert!(
                all.contains(&format!(
                    "<w:{tag} w:val=\"single\" w:sz=\"6\" w:space=\"{space}\""
                )),
                "{all}"
            );
        }
    }
}
