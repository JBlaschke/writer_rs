//! Element tables: geometry that no Word paragraph style holds (R13 §4.2).
//! Every key is optional; em lengths are of `text.size`, except the code
//! padding's, which are of the `Source Code` style's size (C12).

use serde::Serialize;
use serde_json::{Map, Value};

use super::resolve::{
    bad, boolean, color, font_size, keys, length, object, optional, sides,
    string,
};
use super::{Color, Colors, LineHeight, Margin, Pt, Weight, parse};
use crate::error::{Error, Result};

/// List geometry (`[design.lists]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Lists {
    /// Space between the items of a tight list.
    pub tight_spacing: Option<Pt>,
    /// Indent of each level.
    pub indent: Option<Pt>,
    /// Space between a marker and its item.
    pub marker_gap: Option<Pt>,
    /// Bullet characters by nesting level, repeating.
    pub bullets: Option<Vec<String>>,
}

/// Table rules and insets (`[design.table]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Tables {
    /// Rule widths.
    pub rules: TableRules,
    /// Rule colour.
    pub rule_color: Option<Color>,
    /// Space left and right of a cell's text.
    pub inset_x: Option<Pt>,
    /// Weight of the header row.
    pub header_weight: Option<Weight>,
    /// Background of the header row.
    pub header_fill: Option<Color>,
    /// How wide a table is.
    pub width: Option<TableWidth>,
    /// Space above a table that no caption heads.
    pub space_before: Option<Pt>,
    /// Space below a table that no caption heads.
    pub space_after: Option<Pt>,
}

/// The widths of a table's rules.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct TableRules {
    /// Above and below the table.
    pub outer: Option<Pt>,
    /// Below the header row.
    pub header: Option<Pt>,
}

/// How wide a table is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TableWidth {
    /// The text width.
    Full,
    /// As wide as its content needs.
    Content,
}

/// Code blocks (`[design.code]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Code {
    /// Block background.
    pub background: Option<Color>,
    /// Space between the background's edge and the code; em is of the
    /// `Source Code` style's size.
    pub padding: Option<Margin>,
    /// Corner radius.
    pub radius: Option<Pt>,
    /// Line pitch.
    pub line_height: Option<LineHeight>,
    /// Syntax highlighting theme.
    pub theme: Option<String>,
}

/// Callout boxes (`[design.callout]`); the colours are `colors.callout`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Callouts {
    /// Width of the kind-coloured left border.
    pub border_width: Option<Pt>,
    /// Tint of the kind colour behind the box, from 0 (none) to 1.
    pub fill: Option<f64>,
    /// Space between the border and the content.
    pub padding: Option<Margin>,
    /// Corner radius.
    pub radius: Option<Pt>,
}

/// Image sizing (`[design.image]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Images {
    /// Pixels per inch of an image without its own resolution.
    pub dpi: Option<f64>,
}

/// Footnotes in paged output (`[design.footnotes]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Footnotes {
    /// The rule above the footnotes.
    pub separator: Option<Separator>,
    /// Space between footnotes.
    pub gap: Option<Pt>,
    /// Space between the body and the separator.
    pub clearance: Option<Pt>,
    /// How far a mark and a note's own number rise above the baseline of
    /// the text they sit in (D36).
    pub raise: Option<Raise>,
}

/// A mark's raise (`[design.footnotes] raise`), or a superscript's or
/// subscript's size or shift (`[design.text] script_size`,
/// `superscript_raise` and `subscript_lower`, D54): em of the text the mark
/// or script sits in, so that it differs between body text, a caption and a
/// note, or a fixed length. Serialized as `{"em": 0.25}` or `{"pt": 3.0}`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Raise {
    /// A multiple of the size of the text the mark sits in.
    Em(f64),
    /// A fixed length.
    Pt(Pt),
}

impl Raise {
    /// The length at text of `size`, rounded to 0.5 pt, half up, as font
    /// sizes are (D19), so that Word's half-point `w:position` and `w:sz`
    /// hold it exactly (D36, D54).
    pub fn at(self, size: Pt) -> Pt {
        let length = match self {
            Self::Em(em) => em * size.0,
            Self::Pt(length) => length.0,
        };
        Pt((length * 2.0).round() / 2.0)
    }
}

/// The footnote separator rule.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Separator {
    /// Length as a fraction of the text width.
    pub length: Option<f64>,
    /// Stroke width.
    pub width: Option<Pt>,
    /// Stroke colour.
    pub color: Option<Color>,
}

/// Links (`[design.links]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Links {
    /// Whether links are underlined.
    pub underline: Option<bool>,
    /// Whether printed HTML shows each link's URL after it.
    pub print_url: Option<bool>,
}

/// The title block's author line and closing rule (`[design.title_block]`):
/// what no paragraph style of the title block holds.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TitleBlock {
    /// Weight of each author's name; the rest of the line has `Author`'s.
    pub name_weight: Option<Weight>,
    /// Size of an author's affiliation and contact lines.
    pub affiliation_size: Option<Pt>,
    /// Colour of an author's affiliation and contact lines.
    pub affiliation_color: Option<Color>,
    /// Width of the rule that closes the title block; zero draws none.
    pub rule_width: Option<Pt>,
    /// Colour of the closing rule.
    pub rule_color: Option<Color>,
    /// Space between the title block's last line and the rule.
    pub rule_gap: Option<Pt>,
    /// Space between the rule and what follows it.
    pub space_after: Option<Pt>,
}

/// A caption's label (`[design.caption]`): the run "Figure 1:" that no
/// paragraph style of a caption holds.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Captions {
    /// Weight of the label; the caption's text has its style's.
    pub label_weight: Option<Weight>,
}

/// Resolves the element tables of `table` into `design`; `em` is the body
/// size.
pub(super) fn resolve(
    table: &Map<String, Value>, design: &mut super::Design, em: Pt,
) -> Result<()> {
    let colors = design.colors.clone();
    if let Some(value) = table.get("lists") {
        design.lists = lists(value, em)?;
    }
    if let Some(value) = table.get("table") {
        design.table = tables(value, em, &colors)?;
    }
    if let Some(value) = table.get("code") {
        // The padding is in em of the code's own size (C12).
        let code_em = code_size(design).unwrap_or(em);
        design.code = code(value, em, code_em, &colors)?;
    }
    if let Some(value) = table.get("callout") {
        design.callout = callouts(value, em)?;
    }
    if let Some(value) = table.get("image") {
        let path = "design.image";
        let map = object(value, path)?;
        keys(map, path, &["dpi"])?;
        design.image = Images { dpi: positive(map, "dpi", path)? };
    }
    if let Some(value) = table.get("footnotes") {
        design.footnotes = footnotes(value, em, &colors)?;
    }
    if let Some(value) = table.get("links") {
        let path = "design.links";
        let map = object(value, path)?;
        keys(map, path, &["underline", "print_url"])?;
        design.links = Links {
            underline: boolean(map, "underline", path)?,
            print_url: boolean(map, "print_url", path)?,
        };
    }
    if let Some(value) = table.get("title_block") {
        design.title_block = title_block(value, em, &colors)?;
    }
    if let Some(value) = table.get("caption") {
        let path = "design.caption";
        let map = object(value, path)?;
        keys(map, path, &["label_weight"])?;
        design.caption = Captions {
            label_weight: optional(
                map,
                "label_weight",
                path,
                parse::parse_weight,
            )?,
        };
    }
    Ok(())
}

fn title_block(value: &Value, em: Pt, colors: &Colors) -> Result<TitleBlock> {
    let path = "design.title_block";
    let map = object(value, path)?;
    keys(
        map,
        path,
        &[
            "name_weight", "affiliation_size", "affiliation_color",
            "rule_width", "rule_color", "rule_gap", "space_after",
        ],
    )?;
    Ok(TitleBlock {
        name_weight: optional(map, "name_weight", path, parse::parse_weight)?,
        affiliation_size: font_size(map, "affiliation_size", path, em)?,
        affiliation_color: color(map, "affiliation_color", path, colors)?,
        rule_width: length(map, "rule_width", path, em)?,
        rule_color: color(map, "rule_color", path, colors)?,
        rule_gap: length(map, "rule_gap", path, em)?,
        space_after: length(map, "space_after", path, em)?,
    })
}

fn lists(value: &Value, em: Pt) -> Result<Lists> {
    let path = "design.lists";
    let map = object(value, path)?;
    keys(map, path, &["tight_spacing", "indent", "marker_gap", "bullets"])?;
    let bullets = map
        .get("bullets")
        .map(|value| {
            let bad_list = || {
                Error::Config(format!(
                    "{path}.bullets: expected a non-empty list of marker strings, got {value}"
                ))
            };
            // An empty list would leave each backend its own bullets.
            value
                .as_array()
                .ok_or_else(bad_list)?
                .iter()
                .map(|marker| marker.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .filter(|markers| !markers.is_empty())
                .ok_or_else(bad_list)
        })
        .transpose()?;
    Ok(Lists {
        tight_spacing: length(map, "tight_spacing", path, em)?,
        indent: length(map, "indent", path, em)?,
        marker_gap: length(map, "marker_gap", path, em)?,
        bullets,
    })
}

fn tables(value: &Value, em: Pt, colors: &Colors) -> Result<Tables> {
    let path = "design.table";
    let map = object(value, path)?;
    keys(
        map,
        path,
        &[
            "rules", "rule_color", "inset_x", "header_weight", "header_fill",
            "width", "space_before", "space_after",
        ],
    )?;
    let rules = match map.get("rules") {
        Some(value) => {
            let path = format!("{path}.rules");
            let map = object(value, &path)?;
            keys(map, &path, &["outer", "header"])?;
            TableRules {
                outer: length(map, "outer", &path, em)?,
                header: length(map, "header", &path, em)?,
            }
        }
        None => TableRules::default(),
    };
    let width = match string(map, "width", path)?.as_deref() {
        None => None,
        Some("full") => Some(TableWidth::Full),
        Some("content") => Some(TableWidth::Content),
        Some(other) => {
            return bad(
                &format!("{path}.width"),
                &format!("expected full or content, got {other:?}"),
            );
        }
    };
    Ok(Tables {
        rules,
        rule_color: color(map, "rule_color", path, colors)?,
        inset_x: length(map, "inset_x", path, em)?,
        header_weight: optional(
            map,
            "header_weight",
            path,
            parse::parse_weight,
        )?,
        header_fill: color(map, "header_fill", path, colors)?,
        width,
        space_before: length(map, "space_before", path, em)?,
        space_after: length(map, "space_after", path, em)?,
    })
}

/// The resolved size of the `Source Code` style, matched by normalised key.
fn code_size(design: &super::Design) -> Option<Pt> {
    let key = super::normalise_style_key("Source Code");
    design
        .styles
        .iter()
        .find(|(name, _)| super::normalise_style_key(name) == key)
        .and_then(|(_, style)| style.size)
}

fn code(value: &Value, em: Pt, code_em: Pt, colors: &Colors) -> Result<Code> {
    let path = "design.code";
    let map = object(value, path)?;
    keys(
        map,
        path,
        &["background", "padding", "radius", "line_height", "theme"],
    )?;
    Ok(Code {
        background: color(map, "background", path, colors)?,
        padding: padding(map, path, code_em)?,
        radius: length(map, "radius", path, em)?,
        line_height: optional(map, "line_height", path, |value| {
            parse::line_height(value, em)
        })?,
        theme: optional(map, "theme", path, |value| {
            let name = value.as_str().ok_or_else(|| {
                Error::Config(format!("expected a string, got {value}"))
            })?;
            crate::syntax::check_design_theme(name).map_err(Error::Config)?;
            Ok(name.to_owned())
        })?,
    })
}

fn callouts(value: &Value, em: Pt) -> Result<Callouts> {
    let path = "design.callout";
    let map = object(value, path)?;
    keys(map, path, &["border_width", "fill", "padding", "radius"])?;
    let fill = optional(map, "fill", path, |value| {
        value.as_f64().filter(|tint| (0.0..=1.0).contains(tint)).ok_or_else(
            || {
                Error::Config(format!(
                    "expected a tint from 0 to 1, got {value}"
                ))
            },
        )
    })?;
    Ok(Callouts {
        border_width: length(map, "border_width", path, em)?,
        fill,
        padding: padding(map, path, em)?,
        radius: length(map, "radius", path, em)?,
    })
}

fn footnotes(value: &Value, em: Pt, colors: &Colors) -> Result<Footnotes> {
    let path = "design.footnotes";
    let map = object(value, path)?;
    keys(map, path, &["separator", "gap", "clearance", "raise"])?;
    let separator = match map.get("separator") {
        Some(value) => {
            let path = format!("{path}.separator");
            let map = object(value, &path)?;
            keys(map, &path, &["length", "width", "color"])?;
            Some(Separator {
                length: optional(map, "length", &path, fraction)?,
                width: length(map, "width", &path, em)?,
                color: color(map, "color", &path, colors)?,
            })
        }
        None => None,
    };
    Ok(Footnotes {
        separator,
        gap: length(map, "gap", path, em)?,
        clearance: length(map, "clearance", path, em)?,
        raise: optional(map, "raise", path, raise)?,
    })
}

/// A non-negative raise: em of the text the mark sits in, kept as a
/// multiple, or a length in points.
pub(super) fn raise(value: &Value) -> Result<Raise> {
    let text = value.as_str().ok_or_else(|| {
        Error::Config(format!("{}, got {value}", parse::LENGTH))
    })?;
    if let Some(number) = text.trim().strip_suffix("em")
        && let Ok(number) = number.trim().parse::<f64>()
        && number.is_finite()
        && number >= 0.0
    {
        return Ok(Raise::Em(number));
    }
    parse::parse_length(text).map(Raise::Pt)
}

fn padding(
    map: &Map<String, Value>, path: &str, em: Pt,
) -> Result<Option<Margin>> {
    map.get("padding")
        .map(|value| sides(value, &format!("{path}.padding"), em))
        .transpose()
}

/// A percentage such as `"33%"`, as a fraction from 0 to 1.
fn fraction(value: &Value) -> Result<f64> {
    value
        .as_str()
        .and_then(|text| text.trim().strip_suffix('%'))
        .and_then(|number| number.trim().parse::<f64>().ok())
        .filter(|percent| (0.0..=100.0).contains(percent))
        .map(|percent| percent / 100.0)
        .ok_or_else(|| {
            Error::Config(format!(
                "expected a percentage from 0% to 100%, got {value}"
            ))
        })
}

pub(super) fn positive(
    map: &Map<String, Value>, key: &str, path: &str,
) -> Result<Option<f64>> {
    optional(map, key, path, |value| {
        value
            .as_f64()
            .filter(|number| number.is_finite() && *number > 0.0)
            .ok_or_else(|| {
                Error::Config(format!(
                    "expected a positive number, got {value}"
                ))
            })
    })
}
