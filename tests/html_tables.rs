//! Tables take the design's rules, insets, header and spaces in HTML (T114):
//! layer 0's as scoped rules before the theme, a user's keys after it, and
//! the emitter's widths for columns that all have one (C37).

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::json;
use writer::assets::emit::OutputMode;
use writer::assets::registry::AssetRegistry;
use writer::config::Config;
use writer::design::{APPLIED, Design, Layer, Origin, defaults, merge};
use writer::error::Diagnostics;
use writer::html::design::{defaults_css, layout_css};
use writer::html::emit::{EmitOptions, KatexOnly, emit};
use writer::html::styles::Targets;
use writer::html::{self, BuildInfo, RenderInput};
use writer::ir::*;
use writer::pipeline::{self, BuildOptions};

/// The header rule's selector: a head with rows after it (C36).
const HEAD: &str = "thead:where(:not(:last-child))";

/// Layer 0 with `user`'s keys over it, as a project's `[design]` sets them.
fn design(user: serde_json::Value) -> Design {
    merge(&[
        defaults::layer(APPLIED),
        Layer {
            table: user.as_object().unwrap().clone(),
            base_dir: Path::new(env!("CARGO_MANIFEST_DIR")),
            origin: Origin::FrontMatter,
        },
    ])
    .unwrap()
}

fn layout(design: &Design) -> String {
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let config = writer::config::Config::default();
    let sizing = writer::assets::natural_size::Sizing::new(&config, design);
    layout_css(design, &sizing, &mut targets).unwrap()
}

/// One rule as the design writes it, each selector scoped to the document.
fn rule(selectors: &[&str], declarations: &str) -> String {
    let selectors: Vec<String> = selectors
        .iter()
        .map(|selector| format!(":where([data-writer-document]) {selector}"))
        .collect();
    format!("{}{{{declarations}}}", selectors.join(","))
}

fn has_rule(css: &str, selectors: &[&str], declarations: &str) -> bool {
    let rule = rule(selectors, declarations);
    css.lines().any(|line| line == rule)
}

/// The lines of `css` whose selectors name a table's elements.
fn table_lines(css: &str) -> Vec<&str> {
    let elements = ["table", "thead", "tbody", "tfoot", "tr", "th", "td"];
    css.lines()
        .filter(|line| {
            let selectors = line.split('{').next().unwrap_or("");
            selectors
                .split(|c: char| !(c.is_alphanumeric() || c == '-'))
                .any(|word| elements.contains(&word))
        })
        .collect()
}

#[test]
fn layer_zeros_table_rules_precede_the_theme() {
    let layer0 = design(json!({}));
    let builtin = defaults_css(&layer0);
    let table = concat!(
        "border-collapse:collapse;width:100%;",
        "margin-top:1.5rem;margin-bottom:1.5rem;",
        "border-top:1.5pt solid var(--w-text);",
        "border-bottom:1.5pt solid var(--w-text)"
    );
    assert!(has_rule(&builtin, &["table"], table), "{builtin}");
    assert!(has_rule(
        &builtin,
        &[HEAD],
        "border-bottom:0.75pt solid var(--w-text)"
    ));
    // Compact gives the cells their spaces above and below and their
    // alignment (C33); the table its insets beside the text, top-aligned.
    assert!(has_rule(
        &builtin,
        &["th", "td"],
        "text-align:start;padding-top:0.5rem;padding-bottom:0.5rem"
    ));
    assert!(has_rule(
        &builtin,
        &["th", "td"],
        "vertical-align:top;padding-inline:0.65rem"
    ));
    // The header cells in the body are bold too (D31); no head row is
    // filled at layer 0.
    assert!(has_rule(&builtin, &["th", "thead td"], "font-weight:700"));
    let fills = table_lines(&builtin)
        .into_iter()
        .filter(|line| line.contains("background"))
        .count();
    assert_eq!(fills, 0, "{builtin}");
    assert!(has_rule(
        &builtin,
        &[":is(ul,ol):has(>li>p)>li>table"],
        "margin-top:1.5rem"
    ));
    assert!(has_rule(&builtin, &[".output>table:first-child"], "margin-top:0"));
    // No rule above a foot (C36), and the digits are the font's own
    // (C34).
    assert!(!builtin.contains("tfoot"));
    assert!(!builtin.contains("tabular-nums"));
    // Nothing of a table's is the user's at layer 0.
    assert_eq!(table_lines(&layout(&layer0)), Vec::<&str>::new());
}

#[test]
fn a_users_rule_colour_moves_both_rules_after_the_theme() {
    let user = design(json!({"table": {"rule_color": "accent"}}));
    let builtin = defaults_css(&user);
    assert!(has_rule(
        &builtin,
        &["table"],
        concat!(
            "border-collapse:collapse;width:100%;",
            "margin-top:1.5rem;margin-bottom:1.5rem"
        )
    ));
    assert!(!builtin.contains(&format!("{HEAD}{{")), "{builtin}");
    let css = layout(&user);
    assert_eq!(
        table_lines(&css),
        [
            rule(
                &["table"],
                concat!(
                    "border-top:1.5pt solid var(--w-accent);",
                    "border-bottom:1.5pt solid var(--w-accent)"
                )
            ),
            rule(&[HEAD], "border-bottom:0.75pt solid var(--w-accent)"),
        ]
    );
}

#[test]
fn each_table_key_moves_its_own_declaration_after_the_theme() {
    let cases = [
        (json!({"width": "content"}), vec![rule(&["table"], "width:auto")]),
        (
            json!({"rules": {"outer": "0pt"}}),
            vec![rule(&["table"], "border-top:none;border-bottom:none")],
        ),
        (
            json!({"rules": {"header": "0.5pt"}}),
            vec![rule(&[HEAD], "border-bottom:0.5pt solid var(--w-text)")],
        ),
        (
            json!({"inset_x": "6pt"}),
            vec![rule(&["th", "td"], "padding-inline:0.5455rem")],
        ),
        (
            json!({"header_weight": "semibold"}),
            vec![rule(&["th", "thead td"], "font-weight:600")],
        ),
        (
            json!({"header_fill": "#eeeeee"}),
            vec![rule(&["thead th", "thead td"], "background-color:#eeeeee")],
        ),
        (
            json!({"space_before": "12pt"}),
            vec![
                rule(&["table"], "margin-top:1.0909rem"),
                rule(
                    &[":is(ul,ol):has(>li>p)>li>table"],
                    "margin-top:1.0909rem",
                ),
            ],
        ),
        (
            json!({"space_after": "12pt"}),
            vec![rule(&["table"], "margin-bottom:1.0909rem")],
        ),
    ];
    for (keys, expected) in cases {
        let user = design(json!({"table": keys}));
        assert_eq!(table_lines(&layout(&user)), expected, "{keys}");
        // Layer 0 keeps the rest, the structural rules among it, and sets
        // none of the keys' properties on the same elements.
        let builtin = defaults_css(&user);
        assert!(builtin.contains("table{border-collapse:collapse"), "{keys}");
        assert!(builtin.contains("td{vertical-align:top"), "{keys}");
        for line in expected {
            let (selectors, declarations) = line.split_once('{').unwrap();
            let names = declarations
                .trim_end_matches('}')
                .split(';')
                .map(|declaration| declaration.split(':').next().unwrap());
            for name in names {
                let set = builtin.lines().any(|rule| {
                    rule.split_once('{').is_some_and(|(written, body)| {
                        written == selectors
                            && body.split(';').any(|declaration| {
                                declaration.starts_with(&format!("{name}:"))
                            })
                    })
                });
                assert!(!set, "{keys}: layer 0 sets {selectors} {name}");
            }
        }
    }
    // The output's edge stays the cell's whatever the space (C39).
    let user = design(json!({"table": {"space_before": "12pt"}}));
    assert!(has_rule(
        &defaults_css(&user),
        &[".output>table:first-child"],
        "margin-top:0"
    ));
}

fn body(columns: &[Option<f32>], attrs: Attrs) -> String {
    let cell = |value: &str| TableCell {
        inlines: vec![Inline::text(value)],
        header: false,
        colspan: 1,
        rowspan: 1,
        align: None,
    };
    let table = Block::Table {
        columns: columns
            .iter()
            .map(|&width| ColumnSpec { align: Align::Default, width })
            .collect(),
        head: Vec::new(),
        body: vec![Row { cells: columns.iter().map(|_| cell("x")).collect() }],
        foot: Vec::new(),
        attrs,
        span: None,
    };
    let document = Document {
        meta: DocMeta::default(),
        blocks: vec![table],
        features: Features::default(),
        source: SourceInfo {
            path: PathBuf::from("/document.md"),
            kind: SourceKind::Markdown,
            base_dir: PathBuf::from("/"),
        },
        assets: Vec::new(),
        includes: Vec::new(),
        resolved: Resolved::default(),
    };
    let mut diagnostics = Diagnostics::new();
    emit(
        &document,
        &mut EmitOptions {
            config: &Config::default(),
            design: &Design::default(),
            positions: false,
            includes: &document.includes,
            math: &mut KatexOnly::default(),
            assets: &mut AssetRegistry::new(),
            diagnostics: &mut diagnostics,
        },
    )
    .body
}

#[test]
fn columns_that_all_have_widths_make_the_table_their_sum_wide() {
    // Under the text width: the table is their sum wide, as in Word and the
    // PDF, and each column its share of it (C37).
    let html = body(&[Some(0.2), Some(0.3)], Attrs::default());
    assert!(html.starts_with(concat!(
        "<table style=\"width:50%\">\n<colgroup>\n",
        "<col style=\"width:40%\">\n<col style=\"width:60%\">\n</colgroup>\n"
    )));
    // The whole text width is the design's width.
    let html = body(&[Some(0.25), Some(0.75)], Attrs::default());
    assert!(html.starts_with(concat!(
        "<table>\n<colgroup>\n",
        "<col style=\"width:25%\">\n<col style=\"width:75%\">\n</colgroup>\n"
    )));
    // A column without a width leaves the table's to the design, and the
    // others are shares of the text width.
    let html = body(&[Some(0.3), None], Attrs::default());
    assert!(html.starts_with(concat!(
        "<table>\n<colgroup>\n",
        "<col style=\"width:30%\">\n<col>\n</colgroup>\n"
    )));
    // An author's style follows the table's own width.
    let attrs = Attrs {
        id: None,
        classes: Vec::new(),
        pairs: [("style".into(), "color:red".into())].into(),
    };
    let html = body(&[Some(0.2), Some(0.3)], attrs);
    assert!(html.starts_with("<table style=\"width:50%;color:red\">\n"));
}

#[test]
fn a_rendered_page_draws_the_rules_in_the_texts_colour() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("document.md"),
        "| A | B |\n|---|--:|\n| 1 | 2 |\n",
    )
    .unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let theme = pipeline::resolve_theme(&prepared, &opts).unwrap();
    let mut assets = prepared.assets.clone();
    let rendered = html::render(RenderInput {
        document: &prepared.document,
        assets: &mut assets,
        theme: &theme,
        config: &prepared.config,
        design: &prepared.design,
        output: OutputMode::Standalone,
        build: BuildInfo::build(true),
        math: &mut KatexOnly::default(),
    })
    .unwrap();
    let css = &rendered.theme_css;
    assert!(css.contains("--w-text:#23262b;"));
    let outer = rule(
        &["table"],
        concat!(
            "border-collapse:collapse;width:100%;",
            "margin-top:1.5rem;margin-bottom:1.5rem;",
            "border-top:1.5pt solid var(--w-text);",
            "border-bottom:1.5pt solid var(--w-text)"
        ),
    );
    let at = css.find(&outer).unwrap();
    let entries = css.find("/* @default/").unwrap();
    let layout = css.find("/* design: layout */").unwrap();
    assert!(at < entries);
    // The theme's entries and the layout rule nothing of a table's but the
    // cells' last margins and the print breaks. The forced break's rule
    // names a table among every block it starts a page with (twice).
    let comments = Regex::new(r"(?s)/\*.*?\*/").unwrap();
    let rest = comments.replace_all(&css[entries..], "");
    let blocks = "            div, section, nav, aside, figure, figcaption, table, ul, ol,";
    assert_eq!(
        table_lines(&rest),
        [
            "th > :last-child, td > :last-child { margin-bottom: 0; }",
            "  .callout-title, .cell-prompt, figcaption:first-child, thead { break-after: avoid; }",
            blocks,
            blocks,
        ]
    );
    assert!(table_lines(&css[layout..]).is_empty());
    assert!(rendered.html.contains("<td class=\"align-right\">2</td>"));
}
