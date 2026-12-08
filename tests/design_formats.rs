//! T113's acceptance 2 and 4 read in the three outputs of one build: the
//! callouts take one palette, `colors.callout`, with no fill and the title
//! of C24 in HTML, Word and the PDF, and the math font follows `fonts.math`
//! in the PDF, Word's `m:mathFont`, HTML's MathML and its equation images
//! (R13 §3.4 M7, D26, D28; the coordinator's C19, C24). T114's acceptance
//! 1 likewise: a table's three rules (R13 §3.4 M10). The PDF is read from
//! Typst's frames, Word from its XML and HTML from its page.

use std::fs;
use std::io::{Cursor, Read};
use std::path::PathBuf;

use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::visualize::{Geometry, Paint};
use writer::config::Target;
use writer::design::ELEMENT_STYLES;
use writer::pipeline::{self, BuildOptions, WorldSlot};
use writer::typst::compile::compile_document;

const CONFIG: &str = concat!(
    "[build]\nout_dir = 'out'\n",
    "[pdf]\nsystem_fonts = false\ntimestamp = '2026-11-27T12:00:00Z'\n",
);
/// The callout kinds, and the title each one gets in [`CALLOUTS`].
const KINDS: [(&str, &str); 5] = [
    ("note", "TITLEN"),
    ("tip", "TITLET"),
    ("important", "TITLEI"),
    ("warning", "TITLEW"),
    ("caution", "TITLEC"),
];
const CALLOUTS: &str = concat!(
    "BEFORE\n\n",
    "> [!NOTE] TITLEN\n> BODYN\n\n",
    "> [!TIP] TITLET\n> BODYT\n\n",
    "> [!IMPORTANT] TITLEI\n> BODYI\n\n",
    "> [!WARNING] TITLEW\n> BODYW\n\n",
    "> [!CAUTION] TITLEC\n> BODYC\n\n",
    "AFTER\n",
);
const MATH: &str = "BEFORE\n\n$$\nx^2 + \\alpha = 1\n$$\n\nAFTER\n";

/// A text run of the PDF's first page.
struct Run {
    text: String,
    left: f64,
    baseline: f64,
    size: f64,
    family: String,
    weight: u16,
    fill: String,
}

/// A filled shape of the PDF's first page; Typst draws a border as one.
#[derive(Debug)]
struct Shape {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    fill: Option<String>,
}

/// A stroked line of the PDF's first page: Typst draws a table's rules as
/// lines.
#[derive(Debug)]
struct Line {
    top: f64,
    bottom: f64,
    thickness: f64,
    paint: Option<String>,
}

/// What one build of the three formats wrote.
struct Outputs {
    html: String,
    styles: String,
    document: String,
    settings: String,
    fonts: Vec<String>,
    runs: Vec<Run>,
    shapes: Vec<Shape>,
    lines: Vec<Line>,
    /// The codes of the build's diagnostics.
    codes: Vec<&'static str>,
}

impl Outputs {
    /// The PDF's run of `text`, less the space that may end it.
    fn run(&self, text: &str) -> &Run {
        self.runs
            .iter()
            .find(|run| run.text.trim_end() == text)
            .unwrap_or_else(|| panic!("no run {text:?}"))
    }

    /// The Word style whose id is `id`.
    fn style(&self, id: &str) -> &str {
        let marker = format!("w:styleId=\"{id}\"");
        let at = self.styles.find(&marker).unwrap_or_else(|| panic!("{id}"));
        let start = self.styles[..at].rfind("<w:style ").unwrap();
        let end = at + self.styles[at..].find("</w:style>").unwrap();
        &self.styles[start..end]
    }

    /// The declarations of HTML's scoped rules for `selector`, in order.
    fn rules(&self, selector: &str) -> Vec<&str> {
        let head = format!(":where([data-writer-document]) {selector}{{");
        self.html
            .match_indices(&head)
            .map(|(at, _)| {
                let rest = &self.html[at + head.len()..];
                &rest[..rest.find('}').unwrap()]
            })
            .collect()
    }
}

fn hex(paint: &Paint) -> Option<String> {
    match paint {
        Paint::Solid(color) => Some(color.to_hex().to_string()),
        _ => None,
    }
}

fn walk(frame: &Frame, transform: Transform, out: &mut Outputs) {
    for (position, item) in frame.items() {
        let transform =
            transform.pre_concat(Transform::translate(position.x, position.y));
        match item {
            FrameItem::Group(group) => {
                walk(&group.frame, transform.pre_concat(group.transform), out)
            }
            FrameItem::Text(run) => {
                let origin = Point::zero().transform(transform);
                let info = run.font.font().info();
                out.runs.push(Run {
                    text: run.text.to_string(),
                    left: origin.x.to_pt(),
                    baseline: origin.y.to_pt(),
                    size: run.size.to_pt(),
                    family: info.family.clone(),
                    weight: info.variant.weight.to_number(),
                    fill: hex(&run.fill).unwrap_or_default(),
                });
            }
            FrameItem::Shape(shape, _) => {
                if let (Geometry::Line(to), Some(stroke)) =
                    (&shape.geometry, &shape.stroke)
                {
                    let start = Point::zero().transform(transform).y.to_pt();
                    let end = to.transform(transform).y.to_pt();
                    out.lines.push(Line {
                        top: start.min(end),
                        bottom: start.max(end),
                        thickness: stroke.thickness.to_pt(),
                        paint: hex(&stroke.paint),
                    });
                    continue;
                }
                let bounds = shape.bbox(false);
                let min = bounds.min.transform(transform);
                let max = bounds.max.transform(transform);
                out.shapes.push(Shape {
                    left: min.x.to_pt(),
                    top: min.y.to_pt(),
                    right: max.x.to_pt(),
                    bottom: max.y.to_pt(),
                    fill: shape.fill.as_ref().and_then(hex),
                });
            }
            _ => {}
        }
    }
}

/// The `BaseFont` names the PDF embeds, without their subset tags.
fn embedded_fonts(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    text.match_indices("/BaseFont/")
        .map(|(at, _)| {
            let name = &text[at + "/BaseFont/".len()..];
            let end = name
                .find(|c: char| {
                    !(c.is_ascii_alphanumeric() || "+-".contains(c))
                })
                .unwrap();
            let name = &name[..end];
            name.split_once('+').map_or(name, |(_, name)| name).to_owned()
        })
        .collect()
}

/// Builds `body` under `config` to HTML, the PDF and Word.
fn build(config: &str, body: &str) -> Outputs {
    build_source(config, "document.md", body)
}

/// [`build`] of a source named `name`, such as a `.typ` file.
fn build_source(config: &str, name: &str, body: &str) -> Outputs {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(name), body).unwrap();
    fs::write(dir.path().join("writer.toml"), format!("{CONFIG}{config}"))
        .unwrap();
    let opts = BuildOptions::new(dir.path().join(name));
    let mut worlds = WorldSlot::new();
    let targets = [Target::Html, Target::Pdf, Target::Docx];
    let report = pipeline::build_targets(&opts, &targets, &mut worlds);
    assert!(!report.diagnostics.has_errors(), "{:?}", report.diagnostics);
    let written = |target: Target| -> PathBuf {
        let result = report.targets.iter().find(|t| t.target == target);
        result.unwrap().written.as_ref().unwrap()[0].clone()
    };
    let docx = fs::read(written(Target::Docx)).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(docx)).unwrap();
    let mut part = |name: &str| {
        let mut xml = String::new();
        archive.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
        xml
    };
    let mut out = Outputs {
        html: fs::read_to_string(written(Target::Html)).unwrap(),
        styles: part("word/styles.xml"),
        document: part("word/document.xml"),
        settings: part("word/settings.xml"),
        fonts: embedded_fonts(&fs::read(written(Target::Pdf)).unwrap()),
        runs: Vec::new(),
        shapes: Vec::new(),
        lines: Vec::new(),
        codes: report.diagnostics.iter().map(|finding| finding.code).collect(),
    };
    let prepared = report.prepared.as_ref().unwrap();
    let world = worlds.get(Some(prepared), &opts).unwrap();
    world.reset();
    pipeline::load_typst_main(prepared, &opts, world).unwrap();
    let document = compile_document(world).output.unwrap();
    let frame = &document.pages()[0].frame;
    walk(frame, Transform::identity(), &mut out);
    out
}

/// The value HTML's `:root` gives the custom property `name`.
fn token<'a>(html: &'a str, name: &str) -> &'a str {
    let head = format!("{name}:");
    let at = html.find(&head).unwrap_or_else(|| panic!("no {name}"));
    let rest = &html[at + head.len()..];
    &rest[..rest.find([';', '}']).unwrap()]
}

/// Acceptance 2: each kind's bar is the same `colors.callout` colour in
/// the three formats, a declared one included, no format fills the box,
/// and the title is the heading font, bold, in the text colour (C24).
#[test]
fn callouts_take_one_palette_and_no_fill_in_every_format() {
    let config = "[design.colors.callout]\nnote = '#123456'\n";
    let out = build(config, CALLOUTS);
    let text = out.run("BEFORE").fill.clone();
    let margin = out.run("BEFORE").left;
    // The bar shapes are the only shapes of the PDF's page: no fill.
    assert_eq!(out.shapes.len(), KINDS.len(), "{:#?}", out.shapes);
    for (kind, title) in KINDS {
        let colour = token(&out.html, &format!("--w-callout-{kind}"));
        if kind == "note" {
            assert_eq!(colour, "#123456");
        }
        // HTML: the kind's bar takes its token.
        assert_eq!(
            out.rules(&format!(".callout-{kind}")),
            [format!("--_callout:var(--w-callout-{kind})")]
        );
        // Word: the kind's style draws its bar in the colour, 2.75 pt.
        let id = format!("Callout{}{}", kind[..1].to_uppercase(), &kind[1..]);
        let style = out.style(&id);
        let bar = format!(
            "w:color=\"{}\" w:space=\"11\" w:sz=\"22\"",
            colour[1..].to_uppercase()
        );
        assert!(style.contains(&bar), "{id}: {style}");
        assert!(!style.contains("w:shd"), "{id}: {style}");
        // The PDF: the bar beside the title, 2.75 pt at the margin.
        let baseline = out.run(title).baseline;
        let bar = out
            .shapes
            .iter()
            .find(|shape| shape.top < baseline && baseline < shape.bottom)
            .unwrap_or_else(|| panic!("no bar beside {title}"));
        assert_eq!(bar.fill.as_deref(), Some(colour), "{kind}");
        assert!((bar.left - margin).abs() < 0.02, "{kind}: {bar:?}");
        assert!((bar.right - bar.left - 2.75).abs() < 0.02, "{kind}: {bar:?}");
        // C24: the title in the heading font, bold, the text colour.
        let run = out.run(title);
        assert_eq!(run.family, "Libertinus Serif", "{title}");
        assert_eq!(run.weight, 700, "{title}");
        assert_eq!(run.fill, text, "{title}");
    }
    // HTML: a bar of `border_width` and no fill; the title has no colour.
    let callout = out.rules(".callout");
    assert!(
        callout
            .iter()
            .any(|rule| rule.contains("background-size:0.25rem 100%")),
        "{callout:?}"
    );
    assert!(
        callout.iter().all(|rule| !rule.contains("background-color")),
        "{callout:?}"
    );
    assert_eq!(
        out.rules(".callout-title"),
        [
            "font-family:var(--w-font-heading);font-weight:700;margin-bottom:0.4rem"
        ]
    );
    // Word: no callout paragraph is shaded and the title has no colour.
    let base = out.style("Callout");
    assert!(!base.contains("w:shd"), "{base}");
    for paragraph in out.document.split("<w:p>") {
        if paragraph.contains("<w:pStyle w:val=\"Callout") {
            assert!(!paragraph.contains("w:shd"), "{paragraph}");
        }
    }
    let title = out.style("CalloutTitle");
    assert!(title.contains("<w:b/>"), "{title}");
    assert!(title.contains("w:ascii=\"Libertinus Serif\""), "{title}");
    assert!(!title.contains("w:color"), "{title}");
}

/// A declared `fill` tints each callout with its kind's colour over the
/// page, `colors.background`, in the three formats: Word's shading, the
/// PDF's box and HTML's transparent mix over the page are one colour.
#[test]
fn a_callout_fill_is_one_tint_over_the_page_in_every_format() {
    let config = concat!(
        "[design.callout]\nfill = 0.2\n",
        "[design.colors]\nbackground = '#fdfcf0'\n",
    );
    let out = build(config, "BEFORE\n\n> [!NOTE] TITLEN\n> BODYN\n\nAFTER\n");
    let note = token(&out.html, "--w-callout-note").to_owned();
    assert_eq!(token(&out.html, "--w-bg"), "#fdfcf0");
    let style = out.style("CalloutNote");
    let at = style.find("w:fill=\"").expect("a shading") + "w:fill=\"".len();
    let tint = format!("#{}", style[at..at + 6].to_lowercase());
    // 20 % of the note colour over the page, channel by channel.
    let channel = |hex: &str, at: usize| {
        f64::from(u8::from_str_radix(&hex[1 + at..3 + at], 16).unwrap())
    };
    for at in [0, 2, 4] {
        let mixed = 0.2 * channel(&note, at) + 0.8 * channel("#fdfcf0", at);
        assert!((channel(&tint, at) - mixed).abs() <= 1.0, "{tint} {note}");
    }
    // The PDF fills the box, behind the title, with the same colour.
    let baseline = out.run("TITLEN").baseline;
    let fills: Vec<_> = out
        .shapes
        .iter()
        .filter(|shape| shape.top < baseline && baseline < shape.bottom)
        .filter_map(|shape| shape.fill.clone())
        .collect();
    assert!(fills.contains(&tint), "{tint}: {fills:?}");
    assert!(fills.contains(&note), "{note}: {fills:?}");
    // HTML mixes the kind's colour with transparency over the page.
    assert!(
        out.rules(".callout").iter().any(|rule| rule.contains(
            "background-color:color-mix(in srgb,var(--_callout) 20%,transparent)"
        )),
        "{:?}",
        out.rules(".callout")
    );
}

/// The body of the `<style>` that HTML's MathML route writes.
fn math_style(html: &str) -> &str {
    let at = html.find("math { font-family:").expect("a math rule");
    let start = html[..at].rfind("<style").unwrap();
    &html[start..at + html[at..].find('}').unwrap()]
}

/// The equation image of HTML's image route, decoded.
fn equation_image(html: &str) -> String {
    use base64::Engine;
    let head = "<div class=\"equation\"><span class=\"math display\"";
    let at = html.find(head).expect("an equation");
    let marker = "data:image/svg+xml;base64,";
    let start = at + html[at..].find(marker).unwrap() + marker.len();
    let end = start + html[start..].find('"').unwrap();
    let svg = base64::engine::general_purpose::STANDARD
        .decode(&html[start..end])
        .unwrap();
    String::from_utf8(svg).unwrap()
}

/// Acceptance 4: layer 0's New Computer Modern Math, and a declared
/// `fonts.math`, in the PDF's fonts, Word's settings, HTML's MathML font
/// rule and its equation images.
#[test]
fn the_math_font_follows_fonts_math_in_every_format() {
    let mathml = "[math]\nhtml = 'mathml'\n";
    let image = "[math]\nhtml = 'image'\n";
    let declared = "[design.fonts]\nmath = 'DejaVu Sans Mono'\n";
    let ncm = "New Computer Modern Math";
    let layer0 = build(mathml, MATH);
    assert!(layer0.fonts.iter().any(|font| font == "NewCMMath-Book"));
    // Word names the font as an installed copy's name table does.
    let setting = "<m:mathFont m:val=\"NewComputerModernMath\"/>";
    assert!(layer0.settings.contains(setting), "{}", layer0.settings);
    let style = math_style(&layer0.html);
    let face = format!("@font-face {{ font-family: \"{ncm}\"; src: url(");
    assert!(style.contains(&face), "{style:.300}");
    assert!(style.contains("data:font/woff2;base64,"), "{style:.300}");
    assert!(style.contains(&format!(
        "math {{ font-family: \"{ncm}\", \"NewComputerModernMath\", "
    )));
    let mono = build(&format!("{mathml}{declared}"), MATH);
    // Typst takes the glyphs the family lacks from its own math font.
    let between = |out: &Outputs| {
        let (top, bottom) =
            (out.run("BEFORE").baseline, out.run("AFTER").baseline);
        out.runs
            .iter()
            .filter(|run| top < run.baseline && run.baseline < bottom)
            .map(|run| run.family.clone())
            .collect::<Vec<_>>()
    };
    assert!(between(&layer0).iter().all(|family| family == ncm));
    assert!(between(&mono).iter().any(|family| family == "DejaVu Sans Mono"));
    let setting = "<m:mathFont m:val=\"DejaVu Sans Mono\"/>";
    assert!(mono.settings.contains(setting), "{}", mono.settings);
    let style = math_style(&mono.html);
    assert!(!style.contains(ncm), "{style:.300}");
    assert!(style.contains("math { font-family: \"DejaVu Sans Mono\", "));
    // The image route sets the equation in the design's math font: its
    // glyphs, and so its picture, change with it.
    let plain = equation_image(&build(image, MATH).html);
    let declared =
        equation_image(&build(&format!("{image}{declared}"), MATH).html);
    assert_ne!(plain, declared);
}

const CODE: &str = "BEFORE\n\n```\nLINEA\nLINEB\n```\n\nAFTER\n";

/// The PDF's distance between the two code lines, HTML's `pre` rules and
/// Word's `Source Code` style, for one build of [`CODE`].
fn code_lines(config: &str) -> (f64, String, String) {
    let out = build(config, CODE);
    let pitch = out.run("LINEB").baseline - out.run("LINEA").baseline;
    (pitch, out.rules("pre").join(";"), out.style("SourceCode").to_owned())
}

/// `[design.code] line_height` sets the code's pitch where `Source Code`
/// names none, and a `Source Code` line height wins over it, in every
/// format: layer 0 keeps the code's 1.5 in `[design.code]` alone, so that a
/// user's value is not hidden behind the built-in style's.
#[test]
fn the_code_line_height_follows_design_code_in_every_format() {
    // Word's auto rule divides by DejaVu Sans Mono's single line, 1.165 of
    // its size: 309 at the built-in 1.5.
    let (pitch, pre, style) = code_lines("");
    assert!((pitch - 14.25).abs() < 0.01, "{pitch}");
    assert!(pre.contains("line-height:1.5"), "{pre}");
    assert!(style.contains("w:line=\"309\""), "{style}");
    let (pitch, pre, style) = code_lines("[design.code]\nline_height = 2\n");
    assert!((pitch - 19.0).abs() < 0.01, "{pitch}");
    assert!(pre.contains("line-height:2"), "{pre}");
    assert!(style.contains("w:line=\"412\""), "{style}");
    let (pitch, pre, style) = code_lines(concat!(
        "[design.code]\nline_height = 2\n",
        "[design.styles.'Source Code']\nline_height = 1.2\n",
    ));
    assert!((pitch - 11.4).abs() < 0.01, "{pitch}");
    assert!(pre.contains("line-height:1.2"), "{pre}");
    assert!(!pre.contains("line-height:2"), "{pre}");
    assert!(style.contains("w:line=\"247\""), "{style}");
}

/// Code whose names a specific rule of writer's syntax theme gives the
/// theme's own foreground, over a more general rule's colour.
const TOKENS: &str = concat!(
    "BEFORE\n\n",
    "```python\ndef compute_total(items):\n    return items\n```\n\n",
    "```js\nconst add = (a, b) => a + b;\n```\n\n",
    "```css\na { color: rgb(1, 2, 3); }\n```\n\n",
    "AFTER\n",
);

/// The colour the light syntax theme's rules give the innermost span whose
/// text is `text`, as a browser's cascade picks it: the most specific rule
/// with a colour (the last of equals) on the span, else on its nearest
/// span ancestor; `None` where no rule colours any of them, so the `pre`'s
/// colour holds. The rules are compound class selectors joined by
/// descendant combinators, as syntect writes them.
fn html_token_colour(html: &str, text: &str) -> Option<String> {
    use scraper::{ElementRef, Html, Selector};

    let start = html.find("/* code theme: ").expect("a code theme");
    let end = start + html[start..].find("/* code theme (dark)").unwrap();
    let css = regex::Regex::new(r"(?s)/\*.*?\*/")
        .unwrap()
        .replace_all(&html[start..end], "");
    let rule = regex::Regex::new(r"([^{}]+)\{([^{}]*)\}").unwrap();
    let colour = regex::Regex::new(r"(?:^|[\s;])color:\s*([^;]+);").unwrap();
    // Each rule: its selectors, as compound class sets, and its colour.
    let mut rules = Vec::new();
    for caps in rule.captures_iter(&css) {
        let Some(value) = colour.captures(&caps[2]) else {
            continue;
        };
        for selector in caps[1].split(',') {
            let compounds: Vec<Vec<String>> = selector
                .split_whitespace()
                .map(|compound| {
                    compound
                        .split('.')
                        .filter(|class| !class.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .collect();
            rules.push((compounds, value[1].trim().to_owned()));
        }
    }
    let page = Html::parse_document(html);
    let spans = Selector::parse("pre span").unwrap();
    let span = page
        .select(&spans)
        .find(|span| {
            span.text().collect::<String>() == text
                && span.children().all(|child| !child.value().is_element())
        })
        .unwrap_or_else(|| panic!("no span {text:?}"));
    // The span and its span ancestors' classes, innermost first.
    let chain: Vec<Vec<&str>> = std::iter::successors(Some(span), |span| {
        span.parent().and_then(ElementRef::wrap)
    })
    .take_while(|element| element.value().name() == "span")
    .map(|element| element.value().classes().collect())
    .collect();
    let matches = |compound: &[String], classes: &[&str]| {
        compound.iter().all(|class| classes.contains(&class.as_str()))
    };
    for (at, classes) in chain.iter().enumerate() {
        let mut best: Option<(usize, &str)> = None;
        for (compounds, value) in &rules {
            let Some((last, before)) = compounds.split_last() else {
                continue;
            };
            if !matches(last, classes) {
                continue;
            }
            // Descendant combinators: each earlier compound on an ancestor,
            // outward in order.
            let mut ancestors = chain[at + 1..].iter();
            let found = before.iter().rev().all(|compound| {
                ancestors.any(|classes| matches(compound, classes))
            });
            let specificity = compounds.iter().map(Vec::len).sum::<usize>();
            if found && best.is_none_or(|(most, _)| specificity >= most) {
                best = Some((specificity, value));
            }
        }
        if let Some((_, value)) = best {
            return Some(value.to_owned());
        }
    }
    None
}

/// The colour Word gives the code run whose text is `text`: its direct
/// colour, else its character style's, else `None` (the code's own).
fn word_token_colour(out: &Outputs, text: &str) -> Option<String> {
    let marker = format!(">{text}</w:t>");
    let at = out.document.find(&marker).unwrap_or_else(|| panic!("{text}"));
    let start = out.document[..at].rfind("<w:r>").unwrap();
    let run = &out.document[start..at];
    let colour = |xml: &str| {
        let at = xml.find("<w:color w:val=\"")? + "<w:color w:val=\"".len();
        Some(xml[at..at + 6].to_owned())
    };
    colour(run).or_else(|| {
        let at = run.find("<w:rStyle w:val=\"")? + "<w:rStyle w:val=\"".len();
        let id = &run[at..at + run[at..].find('"').unwrap()];
        colour(out.style(id))
    })
}

/// C17: a token whose full style has the syntax theme's own foreground is
/// in `colors.text` in every format, though a more general rule colours
/// its scope: Python's `def` name, a JavaScript binding and a CSS
/// function, while the `def` keyword keeps its colour everywhere.
#[test]
fn a_token_in_the_themes_own_colour_is_the_text_colour_in_every_format() {
    let out = build("", TOKENS);
    let text = out.run("BEFORE").fill.clone();
    assert_eq!(text, "#23262b");
    let word_text = text[1..].to_uppercase();
    for name in ["compute_total", "add", "rgb"] {
        let pdf = out
            .runs
            .iter()
            .find(|run| run.text.trim() == name)
            .unwrap_or_else(|| panic!("no PDF run {name}"));
        assert_eq!(pdf.fill, text, "PDF {name}");
        let word = word_token_colour(&out, name);
        assert!(
            word.is_none() || word.as_deref() == Some(word_text.as_str()),
            "Word {name}: {word:?}"
        );
        let html = html_token_colour(&out.html, name);
        assert_eq!(html.as_deref(), Some("var(--w-text)"), "HTML {name}");
    }
    let keyword = out.runs.iter().find(|run| run.text.trim() == "def");
    assert_eq!(keyword.unwrap().fill, "#a71d5d");
    assert_eq!(word_token_colour(&out, "def").as_deref(), Some("A71D5D"));
    assert_eq!(html_token_colour(&out.html, "def").as_deref(), Some("#a71d5d"));
}

const TABLE: &str = concat!(
    "BEFORE\n\n| HEADA | HEADB |\n|-------|-------|\n",
    "| BODYA | BODYB |\n| BODYC | BODYD |\n\nAFTER\n",
);

/// T114's acceptance 1: a table has three rules, 1.5 pt above it and below
/// it and 0.75 pt under its head row, in `colors.text`, a declared one
/// included, in the three formats: the PDF's strokes, Word's `Table` style
/// and HTML's rules, whose `--w-text` is the colour (C35, C36).
#[test]
fn a_tables_three_rules_are_in_the_text_colour_in_every_format() {
    let declared = "[design.colors]\ntext = '#123456'\n";
    for (config, colour) in [("", "#23262b"), (declared, "#123456")] {
        let out = build(config, TABLE);
        assert_eq!(out.run("BEFORE").fill, colour);
        // The PDF: three horizontal rules between the paragraphs, top to
        // bottom, and no other line.
        let mut rules: Vec<_> = out.lines.iter().collect();
        rules.sort_by(|a, b| a.top.total_cmp(&b.top));
        let widths: Vec<_> = rules.iter().map(|rule| rule.thickness).collect();
        assert_eq!(widths, [1.5, 0.75, 1.5], "{rules:#?}");
        for rule in &rules {
            assert!(rule.bottom - rule.top < 0.01, "{rule:?}");
            assert_eq!(rule.paint.as_deref(), Some(colour), "{rule:?}");
        }
        let head = out.run("HEADA").baseline;
        let body = out.run("BODYA").baseline;
        assert!(out.run("BEFORE").baseline < rules[0].top);
        assert!(rules[0].top < head && head < rules[1].top);
        assert!(rules[1].top < body);
        assert!(out.run("BODYC").baseline < rules[2].top);
        assert!(rules[2].top < out.run("AFTER").baseline);
        // Word: the style's borders above and below the table and under
        // its first row, in eighths of a point.
        let word = colour[1..].to_uppercase();
        let style = out.style("Table");
        for side in ["top", "bottom"] {
            let rule = format!(
                "<w:{side} w:color=\"{word}\" w:space=\"0\" w:sz=\"12\" \
                 w:val=\"single\"/>"
            );
            assert!(style.contains(&rule), "{side}: {style}");
        }
        let header = format!(
            "<w:tcBorders><w:bottom w:color=\"{word}\" w:space=\"0\" \
             w:sz=\"6\" w:val=\"single\"/></w:tcBorders>"
        );
        assert!(style.contains(&header), "{style}");
        assert!(!out.document.contains("w:tblBorders"), "no direct rule");
        // HTML: the table's and the head's rules in the text's token.
        assert_eq!(token(&out.html, "--w-text"), colour);
        let table = out.rules("table").join(";");
        for side in ["top", "bottom"] {
            let rule = format!("border-{side}:1.5pt solid var(--w-text)");
            assert!(table.contains(&rule), "{side}: {table}");
        }
        assert_eq!(
            out.rules("thead:where(:not(:last-child))"),
            ["border-bottom:0.75pt solid var(--w-text)"]
        );
        assert_eq!(out.rules("thead"), Vec::<&str>::new());
    }
}

/// A table of head rows only has no header rule in any format, the outer
/// rule ending it, also where the outer rule is narrower than the header
/// rule or none (C36): the PDF's strokes, Word's head row and HTML's rule,
/// which only a head with rows after it takes.
#[test]
fn a_table_of_head_rows_only_ends_with_its_outer_rule_in_every_format() {
    let body = "BEFORE\n\n| HEADA | HEADB |\n|-------|-------|\n\nAFTER\n";
    for (outer, sz) in [("0pt", None), ("0.5pt", Some(4))] {
        let config = format!("[design.table]\nrules.outer = '{outer}'\n");
        let out = build(&config, body);
        // The PDF: the outer rules alone, above and below the row.
        let mut rules: Vec<_> = out.lines.iter().collect();
        rules.sort_by(|a, b| a.top.total_cmp(&b.top));
        let widths: Vec<_> = rules.iter().map(|rule| rule.thickness).collect();
        let expected: &[f64] = if sz.is_some() { &[0.5, 0.5] } else { &[] };
        assert_eq!(widths, expected, "{outer}: {rules:#?}");
        // Word: the head row's own bottom border is the outer rule, which
        // the Table style's firstRow header rule would otherwise replace.
        let bottom = match sz {
            Some(sz) => format!(
                "<w:bottom w:val=\"single\" w:sz=\"{sz}\" w:space=\"0\" \
                 w:color=\"23262B\"/>"
            ),
            None => "<w:bottom w:val=\"nil\"/>".to_string(),
        };
        assert!(out.document.contains(&bottom), "{outer}: {}", out.document);
        // HTML: the head is the table's last child, which the header rule
        // does not reach.
        assert!(out.html.contains("</thead>\n</table>"), "{}", out.html);
        assert_eq!(
            out.rules("thead:where(:not(:last-child))"),
            ["border-bottom:0.75pt solid var(--w-text)"]
        );
        assert_eq!(out.rules("thead"), Vec::<&str>::new(), "{outer}");
        let line = sz.map_or("none".to_string(), |_| {
            format!("{outer} solid var(--w-text)")
        });
        let table = out.rules("table").join(";");
        let rule = format!("border-top:{line};border-bottom:{line}");
        assert!(table.contains(&rule), "{outer}: {table}");
    }
}

/// A notebook whose group panels have the subcaptions `SUBCAP` and
/// `OTHER`, after a Markdown cell `BEFORE`.
const SUBCAPTIONS: &str = r##"{"nbformat": 4, "nbformat_minor": 5,
 "metadata": {"kernelspec": {"name": "python3", "display_name": "Python 3",
  "language": "python"}, "language_info": {"name": "python"}},
 "cells": [
  {"cell_type": "markdown", "id": "a", "metadata": {}, "source": ["BEFORE\n"]},
  {"cell_type": "code", "id": "b", "metadata": {}, "execution_count": 1,
   "source": ["#| fig-cap: Group\n", "#| fig-subcap: [SUBCAP, OTHER]\n", "x"],
   "outputs": [
   {"output_type": "display_data", "metadata": {}, "data": {
    "image/png": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mPQqnr0HwAE3gKGkp+jugAAAABJRU5ErkJggg==",
    "text/plain": "<Figure size 1x1>"}},
   {"output_type": "display_data", "metadata": {}, "data": {
    "image/png": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mPQqnr0HwAE3gKGkp+jugAAAABJRU5ErkJggg==",
    "text/plain": "<Figure size 1x1>"}}]}
 ]}"##;

/// D70: a notebook panel's subcaption is the `Subcaption` character style
/// in every format: layer 0's 0.85em of 11 pt is 9.5 pt (D19), and a
/// theme's size reaches all three.
#[test]
fn a_subcaption_takes_its_style_in_every_format() {
    // Markdown has no subcaption span. A Typst source's call writes one,
    // whose PDF Typst compiles as written and which the frontend reads back
    // for HTML and Word; a notebook's group panels write one, whose PDF
    // comes from the Typst writer emits.
    let typst = concat!(
        "#import \"@writer/doc:0.7.0\": *\n",
        "#show: writer-doc.with()\n",
        "BEFORE #writer-subcaption[SUBCAP] AFTER\n",
    );
    let own = "[design.styles.Subcaption]\nsize = '8pt'\n";
    let sources = [("document.typ", typst), ("document.ipynb", SUBCAPTIONS)];
    for (name, body) in sources {
        for (config, size, rem) in
            [("", 9.5, "0.8636rem"), (own, 8.0, "0.7273rem")]
        {
            let out = build_source(config, name, body);
            // The PDF: the run's size, the body's around it.
            assert_eq!(out.run("SUBCAP").size, size, "{name}");
            assert_eq!(out.run("BEFORE").size, 11.0, "{name}");
            // Word: the run takes the style, which holds the size.
            let run = "<w:rStyle w:val=\"Subcaption\"/>";
            assert!(out.document.contains(run), "{name}");
            let half = format!("<w:sz w:val=\"{}\"/>", size * 2.0);
            assert!(out.style("Subcaption").contains(&half), "{}", out.styles);
            // HTML: the style's rule, the user's after layer 0's.
            let rules = out.rules(":where(span).subcaption");
            let last = format!("font-size:{rem}");
            assert_eq!(rules.last(), Some(&last.as_str()), "{name}");
        }
    }
}

/// D72, C133: a div never takes one of writer's element styles
/// (`design::ELEMENT_STYLES`), by a class in any spelling or by
/// `custom-style`, so it stays a plain div in every format, as it was in
/// HTML (C13, C51; a subcaption's since D70). A theme that sizes every one
/// of them reaches no div, and Word makes no paragraph twin of a character
/// style for one.
#[test]
fn a_div_never_takes_an_element_style() {
    let mut own = String::new();
    let mut classes = String::from("BEFORE\n\n");
    let mut custom = String::from("BEFORE\n\n");
    for (index, name) in ELEMENT_STYLES.into_iter().enumerate() {
        own.push_str(&format!("[design.styles.{name:?}]\nsize = '20pt'\n"));
        // Two spellings, neither a directive's name (`::: callout`).
        let title = name.replace(' ', "-");
        let upper = name.to_uppercase().replace(' ', "");
        classes.push_str(&format!(
            "::: {title}\nTITLE{index}\n:::\n\n::: {upper}\nUPPER{index}\n:::\n\n"
        ));
        custom.push_str(&format!(
            "::: other {{custom-style=\"{name}\"}}\nOWN{index}\n:::\n\n"
        ));
    }
    let markers = |body: &str| -> Vec<String> {
        body.lines()
            .filter(|line| {
                ["TITLE", "UPPER", "OWN"]
                    .iter()
                    .any(|prefix| line.starts_with(prefix))
            })
            .map(str::to_owned)
            .collect()
    };
    for body in [&classes, &custom] {
        let out = build(&own, body);
        for text in markers(body) {
            // The PDF: every div at the body's size.
            assert_eq!(out.run(&text).size, 11.0, "{text}");
            // Word: every div's one paragraph is First Paragraph, a body
            // paragraph, in no element style.
            let end = out.document.find(&text).unwrap();
            let start = out.document[..end].rfind("<w:pPr>").unwrap();
            let props = &out.document[start..end];
            let style = props.split('"').nth(1).unwrap();
            assert_eq!(style, "FirstParagraph", "{text}: {props}");
        }
        // Word: no paragraph twin of a character style, and no warning.
        let characters =
            ["VerbatimChar", "CalloutTitle", "FootnoteReference", "Subcaption"];
        for id in characters {
            assert!(!out.styles.contains(&format!("{id}Paragraph")), "{id}");
        }
        let codes = &out.codes;
        assert!(!codes.contains(&"docx-style-kind-mismatch"), "{codes:?}");
        // HTML: no div names an element style.
        for name in ELEMENT_STYLES {
            let attribute = format!("data-style=\"{name}\"");
            assert!(!out.html.contains(&attribute), "{name}");
        }
        assert_eq!(out.rules(".subcaption"), Vec::<&str>::new());
    }
    // The Typst writer emits: no div's style is an element style.
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("document.md"), format!("{classes}{custom}"))
        .unwrap();
    fs::write(dir.path().join("writer.toml"), format!("{CONFIG}{own}"))
        .unwrap();
    let opts = BuildOptions::new(dir.path().join("document.md"));
    let mut worlds = WorldSlot::new();
    let report = pipeline::build_targets(&opts, &[Target::Typst], &mut worlds);
    let written = report.targets[0].written.as_ref().unwrap();
    let typst = fs::read_to_string(&written[0]).unwrap();
    assert!(!typst.contains("#writer-div(style: \""), "{typst}");
    assert_eq!(typst.matches("#writer-div(style: none").count(), 30);
}
