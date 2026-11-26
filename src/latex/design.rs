//! The template's `design` variable: the resolved design's body text, fonts,
//! page and colours in TeX's terms (latex-output.md §2.2; design.md §0.4).
//!
//! Lengths keep the design's points, which TeX calls `bp` (1/72 in; TeX's
//! own `pt` is 1/72.27 in), or become millimetres, so the PDF that TeX makes
//! has the sizes and margins of the one Typst makes.

use std::borrow::Cow;

use serde_json::{Value, json};

use super::escape;
use crate::config::Config;
use crate::design::{Color, Design, LineHeight, Pt, defaults};

/// The design the LaTeX output reads: `design` when it is declared, else
/// layer 0 with the configured paper (design.md §1.1), as the pipeline
/// resolves it for a document without `[design]`.
pub fn effective<'a>(design: &'a Design, config: &Config) -> Cow<'a, Design> {
    if design.declared {
        Cow::Borrowed(design)
    } else {
        let builtin = defaults::builtin().clone();
        Cow::Owned(crate::pipeline::follow_pdf_paper(builtin, config))
    }
}

/// The class options the article class knows, in points.
const CLASS_SIZES: [f64; 3] = [10.0, 11.0, 12.0];

/// Callout kinds in the order of `colors.callout`.
const CALLOUT_KINDS: [&str; 6] =
    ["note", "tip", "important", "warning", "caution", "other"];

/// Builds the `design` template variable from an effective design. A key the
/// design leaves unset takes layer 0's value.
pub fn context(design: &Design) -> Value {
    // Layer 0's applied groups alone: the value of any key a declared
    // design leaves unset.
    let base = defaults::builtin();
    let text = &design.text;
    let size = text.size.or(base.text.size).expect("layer 0 sets text.size");
    let line_height = text
        .line_height
        .or(base.text.line_height)
        .expect("layer 0 sets text.line_height");
    let baselineskip = match line_height {
        LineHeight::Multiple(multiple) => Pt(multiple * size.0),
        LineHeight::Exact(pitch) => pitch,
    };
    let parskip = text
        .paragraph_spacing
        .or(base.text.paragraph_spacing)
        .expect("layer 0 sets text.paragraph_spacing");
    let justify = text.justify.or(base.text.justify).unwrap_or_default();
    let paper = design
        .page
        .paper
        .as_deref()
        .or(base.page.paper.as_deref())
        .and_then(|paper| paper.parse::<typst::layout::Paper>().ok())
        .unwrap_or(typst::layout::Paper::A4);
    let (width, height) =
        (mm(paper.width().to_mm()), mm(paper.height().to_mm()));
    let own = design.page.margin;
    let fallback = base.page.margin;
    let side = |own: Option<Pt>, fallback: Option<Pt>| {
        let pt = own.or(fallback).expect("layer 0 sets every margin");
        mm(pt.0 * 25.4 / 72.0)
    };
    let margin = [
        ("top", side(own.top, fallback.top)),
        ("right", side(own.right, fallback.right)),
        ("bottom", side(own.bottom, fallback.bottom)),
        ("left", side(own.left, fallback.left)),
    ];
    let mut geometry = format!("paperwidth={width},paperheight={height}");
    for (name, value) in &margin {
        geometry.push_str(&format!(",{name}={value}"));
    }
    let family = |own: &Option<crate::design::Font>,
                  fallback: &Option<crate::design::Font>| {
        own.as_ref()
            .or(fallback.as_ref())
            .map(|font| font.family.clone())
            .unwrap_or_default()
    };
    let body = family(&design.fonts.body, &base.fonts.body);
    let heading = family(&design.fonts.heading, &base.fonts.heading);
    let mono = family(&design.fonts.mono, &base.fonts.mono);
    let pdftex_fonts = [(&body, "rm"), (&mono, "tt")]
        .into_iter()
        .filter_map(|(family, role)| pdftex_font(family, role))
        .map(|(package, options)| {
            json!({"package": package, "options": options})
        })
        .collect::<Vec<_>>();
    let font_files = |family: &str| {
        font_files(family).map(|(probe, name, options)| {
            json!({"probe": probe, "name": name, "options": options})
        })
    };
    let colors = &design.colors;
    let token = |own: Option<Color>, fallback: Option<Color>| {
        own.or(fallback).map(hex).unwrap_or_default()
    };
    let background = colors
        .background
        .or(base.colors.background)
        .filter(|color| *color != Color([255, 255, 255]))
        .map(hex)
        .unwrap_or_default();
    let (own, fallback) = (colors.callout, base.colors.callout);
    let callouts = CALLOUT_KINDS
        .into_iter()
        .zip([
            (own.note, fallback.note),
            (own.tip, fallback.tip),
            (own.important, fallback.important),
            (own.warning, fallback.warning),
            (own.caution, fallback.caution),
            (own.other, fallback.other),
        ])
        .map(|(kind, (own, fallback))| {
            json!({"kind": kind, "color": token(own, fallback)})
        })
        .collect::<Vec<_>>();
    json!({
        "class_size": format!("{}pt", class_size(size)),
        "size": number(size.0),
        "baselineskip": number(baselineskip.0),
        "parskip": format!("{}bp", number(parskip.0)),
        "justify": justify,
        "paper": {"width": width, "height": height},
        "margin": Value::Object(
            margin
                .into_iter()
                .map(|(name, value)| (name.to_owned(), Value::String(value)))
                .collect(),
        ),
        "geometry": geometry,
        "fonts": {
            "body": font_name(&body),
            "heading": font_name(&heading),
            "mono": font_name(&mono),
        },
        "pdftex_fonts": pdftex_fonts,
        "font_files": {"body": font_files(&body), "mono": font_files(&mono)},
        "colors": {
            "text": token(colors.text, base.colors.text),
            "muted": token(colors.muted, base.colors.muted),
            "accent": token(colors.accent, base.colors.accent),
            "link": token(colors.link, base.colors.link),
            "border": token(colors.border, base.colors.border),
            "error": token(colors.error, base.colors.error),
            "background": background,
        },
        "callouts": callouts,
    })
}

/// The article class option nearest to `size`; a size halfway between two
/// takes the larger.
fn class_size(size: Pt) -> f64 {
    size.0.round().clamp(CLASS_SIZES[0], CLASS_SIZES[2])
}

/// The pdfLaTeX package that sets `family` in its `role` (`rm` or `tt`),
/// with its options; `None` keeps Latin Modern.
fn pdftex_font(
    family: &str, role: &str,
) -> Option<(&'static str, &'static str)> {
    match (family.to_ascii_lowercase().as_str(), role) {
        ("libertinus serif", "rm") => Some(("libertinus-type1", "rm")),
        ("dejavu sans mono", "tt") => Some(("DejaVuSansMono", "")),
        _ => None,
    }
}

/// The TeX Live files of `family` for fontspec, which XeLaTeX needs where
/// the system's font lookup does not see TeX Live's fonts (macOS): a file to
/// test for, the name before `-Regular` and the like, and the options that
/// name each shape; `None` for a family TeX Live does not ship.
fn font_files(
    family: &str,
) -> Option<(&'static str, &'static str, &'static str)> {
    match family.to_ascii_lowercase().as_str() {
        "libertinus serif" => Some((
            "LibertinusSerif-Regular.otf",
            "LibertinusSerif",
            "Extension=.otf,UprightFont=*-Regular,ItalicFont=*-Italic,BoldFont=*-Bold,BoldItalicFont=*-BoldItalic",
        )),
        "dejavu sans mono" => Some((
            "DejaVuSansMono.ttf",
            "DejaVuSansMono",
            "Extension=.ttf,UprightFont=*,ItalicFont=*-Oblique,BoldFont=*-Bold,BoldItalicFont=*-BoldOblique",
        )),
        _ => None,
    }
}

/// A family name for `\setmainfont` and friends: TeX's special characters
/// escaped, everything else as written.
fn font_name(family: &str) -> String {
    escape::text(family, false).into_owned()
}

/// A colour for xcolor's `HTML` model.
fn hex(color: Color) -> String {
    let [red, green, blue] = color.0;
    format!("{red:02X}{green:02X}{blue:02X}")
}

/// Millimetres with their unit.
fn mm(value: f64) -> String {
    format!("{}mm", number(value))
}

/// A number TeX reads: no exponent, at most three decimals, no trailing
/// zeros.
fn number(value: f64) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 {
        "0".into()
    } else {
        rounded.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{APPLIED, Layer, Origin, merge};

    fn design(user: Value) -> Design {
        merge(&[
            defaults::layer(APPLIED),
            Layer {
                table: user.as_object().unwrap().clone(),
                base_dir: std::path::Path::new("/"),
                origin: Origin::FrontMatter,
            },
        ])
        .unwrap()
    }

    #[test]
    fn layer_0_gives_every_value_in_bp_and_millimetres() {
        let config = Config::default();
        let undeclared = Design::default();
        let design = effective(&undeclared, &config);
        assert!(matches!(design, Cow::Owned(_)));
        let context = context(&design);
        assert_eq!(
            context,
            json!({
                "class_size": "11pt", "size": "11", "baselineskip": "17.6",
                "parskip": "12.65bp", "justify": false,
                "paper": {"width": "210mm", "height": "297mm"},
                "margin": {
                    "top": "25mm", "right": "25mm", "bottom": "25mm",
                    "left": "25mm",
                },
                "geometry": "paperwidth=210mm,paperheight=297mm,top=25mm,right=25mm,bottom=25mm,left=25mm",
                "fonts": {
                    "body": "Libertinus Serif", "heading": "Libertinus Serif",
                    "mono": "DejaVu Sans Mono",
                },
                "pdftex_fonts": [
                    {"package": "libertinus-type1", "options": "rm"},
                    {"package": "DejaVuSansMono", "options": ""},
                ],
                "font_files": {
                    "body": {
                        "probe": "LibertinusSerif-Regular.otf",
                        "name": "LibertinusSerif",
                        "options": "Extension=.otf,UprightFont=*-Regular,ItalicFont=*-Italic,BoldFont=*-Bold,BoldItalicFont=*-BoldItalic",
                    },
                    "mono": {
                        "probe": "DejaVuSansMono.ttf",
                        "name": "DejaVuSansMono",
                        "options": "Extension=.ttf,UprightFont=*,ItalicFont=*-Oblique,BoldFont=*-Bold,BoldItalicFont=*-BoldOblique",
                    },
                },
                "colors": {
                    "text": "23262B", "muted": "5C626D", "accent": "366B76",
                    "link": "235C93", "border": "C8C9C3", "error": "CC0000",
                    "background": "",
                },
                "callouts": [
                    {"kind": "note", "color": "326B9A"},
                    {"kind": "tip", "color": "2C7758"},
                    {"kind": "important", "color": "7954A1"},
                    {"kind": "warning", "color": "946118"},
                    {"kind": "caution", "color": "B24438"},
                    {"kind": "other", "color": "5C626D"},
                ],
            })
        );
    }

    #[test]
    fn an_undeclared_design_follows_the_configured_paper() {
        let mut config = Config::default();
        config.pdf.paper = "us-letter".into();
        let undeclared = Design::default();
        let design = effective(&undeclared, &config);
        let context = context(&design);
        assert_eq!(context["paper"]["width"], "215.9mm");
        assert_eq!(context["paper"]["height"], "279.4mm");
        assert!(
            context["geometry"]
                .as_str()
                .unwrap()
                .starts_with("paperwidth=215.9mm,paperheight=279.4mm,")
        );
    }

    #[test]
    fn a_declared_design_is_read_as_resolved() {
        let design = design(json!({
            "text": {
                "size": "10.5pt", "line_height": "14pt",
                "paragraph_spacing": "0.5em", "justify": true,
            },
            "page": {
                "paper": "a5",
                "margin": {"top": "1in", "right": "18pt", "left": "2cm"},
            },
            "fonts": {"body": "Source Sans 3", "mono": "Mono_&_Co"},
            "colors": {
                "text": "#010203", "background": "#fffefb",
                "callout": {"warning": "#aabbcc", "note": "#112233"},
            },
        }));
        assert!(design.declared);
        let config = Config::default();
        let design = effective(&design, &config);
        assert!(matches!(design, Cow::Borrowed(_)));
        let context = context(&design);
        assert_eq!(context["class_size"], "11pt");
        assert_eq!(context["size"], "10.5");
        assert_eq!(context["baselineskip"], "14");
        assert_eq!(context["parskip"], "5.25bp");
        assert_eq!(context["justify"], true);
        assert_eq!(
            context["geometry"],
            "paperwidth=148mm,paperheight=210mm,top=25.4mm,right=6.35mm,bottom=25mm,left=20mm"
        );
        assert_eq!(context["fonts"]["body"], "Source Sans 3");
        assert_eq!(context["fonts"]["heading"], "Source Sans 3");
        assert_eq!(context["fonts"]["mono"], r"Mono\_\&\_Co");
        assert_eq!(context["pdftex_fonts"], json!([]));
        assert_eq!(context["font_files"], json!({"body": null, "mono": null}));
        assert_eq!(context["colors"]["text"], "010203");
        assert_eq!(context["colors"]["link"], "235C93");
        assert_eq!(context["colors"]["background"], "FFFEFB");
        assert_eq!(
            context["callouts"],
            json!([
                {"kind": "note", "color": "112233"},
                {"kind": "tip", "color": "2C7758"},
                {"kind": "important", "color": "7954A1"},
                {"kind": "warning", "color": "AABBCC"},
                {"kind": "caution", "color": "B24438"},
                {"kind": "other", "color": "5C626D"},
            ])
        );
    }

    #[test]
    fn unset_keys_of_a_declared_design_take_layer_0s_values() {
        let design = Design { declared: true, ..Design::default() };
        let context = context(&design);
        assert_eq!(context["size"], "11");
        assert_eq!(context["margin"]["left"], "25mm");
        assert_eq!(context["paper"]["width"], "210mm");
        assert_eq!(context["colors"]["muted"], "5C626D");
        assert_eq!(context["fonts"]["mono"], "DejaVu Sans Mono");
    }

    #[test]
    fn class_sizes_round_to_the_nearest_option() {
        for (size, class) in [
            (8.0, 10.0),
            (10.0, 10.0),
            (10.4, 10.0),
            (10.5, 11.0),
            (11.0, 11.0),
            (12.0, 12.0),
            (14.0, 12.0),
        ] {
            assert_eq!(class_size(Pt(size)), class, "{size}");
        }
    }

    #[test]
    fn numbers_have_no_exponent_and_no_trailing_zeros() {
        for (value, text) in [
            (11.0, "11"),
            (17.6, "17.6"),
            (12.649_999_9, "12.65"),
            (0.000_01, "0"),
            (-0.000_1, "0"),
            (1e7, "10000000"),
            (70.866_141_732_283_47 * 25.4 / 72.0, "25"),
        ] {
            assert_eq!(number(value), text, "{value}");
        }
    }

    #[test]
    fn only_libertinus_serif_and_dejavu_sans_mono_have_pdftex_packages() {
        assert_eq!(
            pdftex_font("Libertinus Serif", "rm"),
            Some(("libertinus-type1", "rm"))
        );
        assert_eq!(
            pdftex_font("DejaVu Sans Mono", "tt"),
            Some(("DejaVuSansMono", ""))
        );
        assert_eq!(pdftex_font("Libertinus Serif", "tt"), None);
        assert_eq!(pdftex_font("Charter", "rm"), None);
    }
}
