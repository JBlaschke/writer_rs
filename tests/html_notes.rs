//! Footnotes and the bibliography in HTML follow the built-in design
//! (T115): the endnotes in Footnote Text's size on the body's line height,
//! `[design.footnotes]`'s separator, clearance and gap, a note's paragraphs,
//! lists and quotes the gap apart (D33), marks in Footnote Reference's size
//! that grow no line (C45), raised by `[design.footnotes] raise` at the
//! size of the text around them (D36), the bibliography's entries in
//! Bibliography with its hanging indent as the label column (C47, C51), the
//! first-line and hanging indents of any paragraph style (C47), and a link
//! from every cited item to its entry (D34). At layer 0, 11 pt text: the
//! notes 10 pt (0.9091rem), the gap 5.5 pt (0.5rem), the clearance 11 pt
//! (1rem), the marks 7 pt (0.6364rem) raised 3 pt (0.2727rem) in body text,
//! the entries 10.5 pt and the column 21 pt (1.9091rem).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use scraper::{Html, Selector};
use serde_json::json;
use writer::assets::emit::OutputMode;
use writer::assets::registry::AssetRegistry;
use writer::cite::render::{ITEM_CLASS, ITEM_KEY};
use writer::config::Config;
use writer::design::{APPLIED, Design, Layer, Origin, defaults, merge};
use writer::error::Diagnostics;
use writer::html::design::{defaults_css, layout_css, styles_css};
use writer::html::emit::{EmitOptions, KatexOnly, emit};
use writer::html::styles::Targets;
use writer::html::{self, BuildInfo, RenderInput, RenderedDocument};
use writer::ir::*;
use writer::pipeline::{self, BuildOptions};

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

/// The lines of `css` whose selectors name the notes, their marks or the
/// bibliography.
fn note_lines(css: &str) -> Vec<&str> {
    css.lines()
        .filter(|line| {
            let selectors = line.split('{').next().unwrap_or("");
            ["footnote", "csl-", "doc-biblioref"]
                .iter()
                .any(|word| selectors.contains(word))
        })
        .collect()
}

/// The in-note blocks that stand the gap apart (D33).
const BLOCKS: &str = ":is(p,ul,ol,dl,blockquote)";
/// An item of an in-note loose list, one of whose items has a paragraph,
/// whose paragraphs are the note's (D33, C150).
const LOOSE: &str = ".footnotes>ol>li :is(ul,ol):has(>li>p)>li";
/// The blocks of an in-note quote, paragraphs of the note too (D33, C52).
const QUOTED: &str = ".footnotes>ol>li blockquote>:is(p,ul,ol,dl,blockquote)";
/// A div in a note, a design div's included, whose blocks are the note's
/// (C75), and those blocks with a div among them.
const DIV: &str = "div:not(.equation)";
const FLOW: &str = ":is(p,ul,ol,dl,blockquote,div:not(.equation))";

/// The selectors that put the note gap above a note or a block of one.
fn gapped() -> [String; 8] {
    let flow = format!(".footnotes>ol>li>{FLOW}");
    let divided = format!(".footnotes>ol>li {DIV}>{FLOW}");
    [
        ".footnotes>ol>li+li".to_string(),
        format!("{flow}+{BLOCKS}"),
        format!("{flow}+{DIV}>:first-child"),
        format!("{LOOSE}+li"),
        format!("{LOOSE}>{BLOCKS}+{BLOCKS}"),
        format!("{QUOTED}+{BLOCKS}"),
        format!("{divided}+{BLOCKS}"),
        format!("{divided}+{DIV}>:first-child"),
    ]
}

#[test]
fn layer_zeros_note_and_bibliography_rules_precede_the_theme() {
    let layer0 = design(json!({}));
    let gapped = gapped();
    let gapped = gapped.iter().map(String::as_str).collect::<Vec<_>>();
    let before = format!(".footnotes>ol>li>{BLOCKS}:has(+{FLOW})");
    let loose = format!("{LOOSE}>{BLOCKS}");
    let quoted = format!("{QUOTED}:has(+{BLOCKS})");
    let inner = format!(".footnotes>ol>li {DIV}>{BLOCKS}:has(+{FLOW})");
    let last = format!(".footnotes>ol>li {DIV}>:last-child");
    assert_eq!(
        note_lines(&defaults_css(&layer0)),
        [
            rule(
                &[
                    ".footnote-ref a", ".footnote-back",
                    "a[role=\"doc-biblioref\"]"
                ],
                "color:inherit;text-decoration-line:none"
            ),
            // The body's line height holds: 1.6 × 10 pt = 16 pt.
            rule(&[".footnotes"], "font-size:0.9091rem"),
            rule(&[".footnote-ref"], "font-size:0.6364rem"),
            // 0.25 em of the body's 11 pt, 2.75 rounded to half a point.
            rule(&[".footnote-ref"], "vertical-align:0.2727rem"),
            // And of the text around a mark of another size, as in the PDF
            // and Word: Heading 1's 20.5 pt 5 pt, Heading 2's 16 pt 4 pt,
            // Heading 3's and Subtitle's 13 pt 3.5 pt, Title's 26.5 pt
            // 6.5 pt, a caption's and a note's 10 pt 2.5 pt.
            rule(
                &[
                    "h1:where(:not(.title)) .footnote-ref",
                    ".references-title .footnote-ref"
                ],
                "vertical-align:0.4545rem"
            ),
            rule(&["h2 .footnote-ref"], "vertical-align:0.3636rem"),
            rule(&["h3 .footnote-ref"], "vertical-align:0.3182rem"),
            rule(&[".title .footnote-ref"], "vertical-align:0.5909rem"),
            rule(&["p.subtitle .footnote-ref"], "vertical-align:0.3182rem"),
            rule(&["figcaption .footnote-ref"], "vertical-align:0.2273rem"),
            rule(&[".footnotes .footnote-ref"], "vertical-align:0.2273rem"),
            rule(&[".footnote-ref", ".footnote-back"], "line-height:0"),
            rule(
                &[".footnotes>hr"],
                concat!(
                    "margin-inline:0 auto;border:0;width:33%;",
                    "border-top:0.5pt solid var(--w-border);",
                    "margin-top:1rem;margin-bottom:0.5rem"
                )
            ),
            rule(&gapped, "margin-top:0.5rem"),
            rule(
                &[
                    ".footnotes>ol>li>:last-child", &before, &loose, &quoted,
                    &inner, &last
                ],
                "margin-bottom:0"
            ),
            rule(
                &[".csl-entry"],
                "font-size:0.9545rem;margin-bottom:0.7159rem"
            ),
            rule(
                &[".csl-entry::after"],
                "content:\"\";display:block;clear:both"
            ),
            rule(
                &[".csl-left-margin"],
                "float:inline-start;text-indent:0;min-width:1.9091rem"
            ),
            rule(
                &[".csl-right-inline"],
                "text-indent:0;margin-inline-start:1.9091rem"
            ),
            rule(
                &[".hanging-indent .csl-entry"],
                "padding-inline-start:1.9091rem;text-indent:-1.9091rem"
            ),
            rule(
                &[".hanging-indent .csl-left-margin"],
                "margin-inline-start:-1.9091rem"
            ),
            rule(
                &[".hanging-indent .csl-right-inline"],
                "margin-inline-start:0"
            ),
        ]
    );
    // Nothing of the notes' or the bibliography's is the user's at layer 0.
    assert_eq!(note_lines(&layout(&layer0)), Vec::<&str>::new());
}

#[test]
fn note_and_bibliography_styles_reach_only_their_elements() {
    // C13 and C51: a div named after one of these styles does not take it.
    let css = styles_css(&design(json!({})));
    for name in ["Footnote Text", "Footnote Reference", "Bibliography"] {
        assert!(!css.contains(&format!("[data-style=\"{name}\"]")), "{name}");
    }
}

#[test]
fn each_note_key_moves_its_own_declaration_after_the_theme() {
    let cases = [
        (
            json!({"footnotes": {"gap": "8pt"}}),
            vec![
                rule(&[".footnotes>hr"], "margin-bottom:0.7273rem"),
                rule(
                    &gapped().iter().map(String::as_str).collect::<Vec<_>>(),
                    "margin-top:0.7273rem",
                ),
            ],
        ),
        (
            json!({"footnotes": {"clearance": "2em"}}),
            vec![rule(&[".footnotes>hr"], "margin-top:2rem")],
        ),
        (
            json!({"footnotes": {"separator": {"color": "accent"}}}),
            vec![rule(
                &[".footnotes>hr"],
                "border-top:0.5pt solid var(--w-accent)",
            )],
        ),
        (
            json!({"footnotes": {"separator": {"length": "100%"}}}),
            vec![rule(&[".footnotes>hr"], "width:100%")],
        ),
        (
            // A mark in a note rises 0.25 em of 9 pt, 2.5 pt.
            json!({"styles": {"Footnote Text": {"size": "9pt"}}}),
            vec![
                rule(&[".footnotes"], "font-size:0.8182rem"),
                rule(&[".footnotes .footnote-ref"], "vertical-align:0.2273rem"),
            ],
        ),
        (
            // Its side indents move each note, as in Word and the PDF; em of
            // its own 10 pt.
            json!({"styles": {"Footnote Text": {
                "indent": {"left": "2em", "right": "4em"}
            }}}),
            vec![rule(
                &[".footnotes>ol>li"],
                "margin-inline-start:1.8182rem;margin-inline-end:3.6364rem",
            )],
        ),
        (
            json!({"styles": {"Footnote Reference": {"size": "6pt"}}}),
            vec![rule(&[".footnote-ref"], "font-size:0.5455rem")],
        ),
        (
            // A length raises every mark alike.
            json!({"footnotes": {"raise": "4pt"}}),
            vec![rule(&[".footnote-ref"], "vertical-align:0.3636rem")],
        ),
        (
            // 0.5 em of the body's 11 pt, 5.5 pt, and of the text around
            // a mark of another size, rounded to half a point: 10.5, 8,
            // 6.5, 13.5, 6.5, 5 and 5 pt.
            json!({"footnotes": {"raise": "0.5em"}}),
            vec![
                rule(&[".footnote-ref"], "vertical-align:0.5rem"),
                rule(
                    &[
                        "h1:where(:not(.title)) .footnote-ref",
                        ".references-title .footnote-ref",
                    ],
                    "vertical-align:0.9545rem",
                ),
                rule(&["h2 .footnote-ref"], "vertical-align:0.7273rem"),
                rule(&["h3 .footnote-ref"], "vertical-align:0.5909rem"),
                rule(&[".title .footnote-ref"], "vertical-align:1.2273rem"),
                rule(&["p.subtitle .footnote-ref"], "vertical-align:0.5909rem"),
                rule(&["figcaption .footnote-ref"], "vertical-align:0.4545rem"),
                rule(&[".footnotes .footnote-ref"], "vertical-align:0.4545rem"),
            ],
        ),
        (
            // 3em of the entry's 10.5 pt: 31.5 pt.
            json!({"styles": {"Bibliography": {"indent": {"hanging": "3em"}}}}),
            vec![
                rule(&[".csl-left-margin"], "min-width:2.8636rem"),
                rule(&[".csl-right-inline"], "margin-inline-start:2.8636rem"),
                rule(
                    &[".hanging-indent .csl-entry"],
                    "padding-inline-start:2.8636rem;text-indent:-2.8636rem",
                ),
                rule(
                    &[".hanging-indent .csl-left-margin"],
                    "margin-inline-start:-2.8636rem",
                ),
            ],
        ),
    ];
    for (keys, expected) in cases {
        let user = design(keys.clone());
        assert_eq!(note_lines(&layout(&user)), expected, "{keys}");
        // Layer 0 keeps the structural rules.
        let builtin = defaults_css(&user);
        let label = ".csl-left-margin{float:inline-start";
        assert!(builtin.contains(label), "{keys}");
        assert!(builtin.contains("{margin-inline:0 auto;border:0"), "{keys}");
    }
}

/// A mark rises 0.25 em of the text around it, as in the PDF and Word
/// (D36): a style that sets another size moves the raise of the marks in
/// its elements after the theme, and a style that sets none takes the raise
/// of the place it sits in, as an image or table caption takes Caption's
/// and an unlisted heading its level's.
#[test]
fn a_mark_rises_by_the_raise_at_its_text_s_size() {
    let cases = [
        (
            // 8 pt: 2 pt, against Caption's 2.5.
            json!({"styles": {"Table Caption": {"size": "8pt"}}}),
            vec![rule(
                &[".kind-table>figcaption .footnote-ref"],
                "vertical-align:0.1818rem",
            )],
        ),
        (
            // 9 pt rounds to Caption's 2.5 pt, so a table's caption needs
            // no rule of its own.
            json!({"styles": {"Table Caption": {"size": "9pt"}}}),
            vec![],
        ),
        (
            // The body's 11 pt, against Heading 1's 5 pt.
            json!({"styles": {"Heading 1 Unlisted": {"size": "11pt"}}}),
            vec![rule(
                &[
                    "h1.unlisted .footnote-ref",
                    "h1.notoc .footnote-ref",
                    "section.abstract h1 .footnote-ref",
                ],
                "vertical-align:0.2727rem",
            )],
        ),
        (
            json!({"styles": {"Heading 4": {"size": "16pt"}}}),
            vec![rule(&["h4 .footnote-ref"], "vertical-align:0.3636rem")],
        ),
        (
            json!({"styles": {
                "Compact": {"size": "9pt"},
                "Block Text": {"size": "13pt"},
            }}),
            vec![
                rule(&["blockquote .footnote-ref"], "vertical-align:0.3182rem"),
                rule(
                    &["th .footnote-ref", "td .footnote-ref"],
                    "vertical-align:0.2273rem",
                ),
            ],
        ),
    ];
    let marks = |css: &str| {
        note_lines(css)
            .into_iter()
            .filter(|line| line.contains("vertical-align"))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    for (keys, expected) in cases {
        assert_eq!(marks(&layout(&design(keys.clone()))), expected, "{keys}");
    }
    // A length raises every mark alike: one rule, after the theme.
    let user = design(json!({"footnotes": {"raise": "3pt"}}));
    assert_eq!(
        marks(&layout(&user)),
        [rule(&[".footnote-ref"], "vertical-align:0.2727rem")]
    );
    assert!(marks(&defaults_css(&user)).is_empty());
}

#[test]
fn paragraph_styles_take_first_line_and_hanging_indents() {
    // C47: em of the style's own size, which is the text's here (11 pt).
    let css = styles_css(&design(json!({"styles": {
        "Lead": {"indent": {"first_line": "2em"}},
        "Hang": {"indent": {"left": "1em", "hanging": "2em"}},
        "Boxed": {
            "indent": {"hanging": "1em"},
            "border": {"side": "left", "width": "1pt", "gap": "6pt"},
        },
    }})));
    let has = |expected: &str| css.lines().any(|line| line == expected);
    // The div's own paragraphs take them; CSS would pass an indent on the
    // div to the first line of a list or code block in it, where Word and
    // the PDF indent only the style's paragraphs.
    assert!(has("[data-style=\"Lead\"]>p{text-indent:2rem}"), "{css}");
    // Left is the text's start, the right in a right-to-left page (D62).
    let hang = "[data-style=\"Hang\"]";
    assert!(has(&format!("{hang}{{margin-inline-start:1rem}}")), "{css}");
    assert!(has(&format!(
        "{hang}>p{{padding-inline-start:2rem;text-indent:-2rem}}"
    )));
    // The border's gap stays the div's padding; the hanging indent is the
    // paragraphs' own.
    assert!(has(concat!(
        "[data-style=\"Boxed\"]{border-inline-start:1pt solid currentColor;",
        "padding-inline-start:0.5455rem}"
    )));
    assert!(has(
        "[data-style=\"Boxed\"]>p{padding-inline-start:1rem;text-indent:-1rem}"
    ));
    for line in css.lines().filter(|line| line.contains("text-indent")) {
        assert!(line.contains("]>p{"), "{line}");
    }
    // So do a quote's and a description's paragraphs.
    let user = design(json!({"styles": {
        "Block Text": {"indent": {"first_line": "1em"}},
        "Definition": {"indent": {"hanging": "1em"}},
    }}));
    let css = layout(&user);
    assert!(
        css.contains(&rule(&["blockquote>p"], "text-indent:1rem")),
        "{css}"
    );
    assert!(css.contains(&rule(
        &["dd>p"],
        "padding-inline-start:1rem;text-indent:-1rem"
    )));
    for line in css.lines().filter(|line| line.contains("text-indent")) {
        assert!(line.contains(">p{"), "{line}");
    }
}

/// A bibliography of three entries and four citations: a group, one with
/// a prefix and a locator, a bare one, and one in a note.
const BIB: &str = "\
@book{ua, author = {Ua, Anne}, title = {BA1 EFH}, publisher = {Pub},
  year = {2001}}
@book{ub, author = {Ub, Anne}, title = {BB1 EFH}, publisher = {Pub},
  year = {2002}}
@book{uc, author = {Uc, Anne}, title = {BC1 EFH}, publisher = {Pub},
  year = {2003}}
";

const CITES: &str = "\
CA1 EFH [@ua; @ub].

CB1 EFH [see @uc, p. 4].

CC1 EFH @ua.

CD1 EFH[^1] and [@zz].

[^1]: @uc

::: bibliography
:::
";

fn render(style: Option<&str>) -> RenderedDocument {
    let root = tempfile::tempdir().unwrap();
    let mut config = String::from(concat!(
        "[markdown]\nreferences = true\n\n",
        "[references]\nbibliography = [\"refs.bib\"]\n",
    ));
    if let Some(style) = style {
        config.push_str(&format!("style = \"{style}\"\n"));
    }
    fs::write(root.path().join("writer.toml"), config).unwrap();
    fs::write(root.path().join("refs.bib"), BIB).unwrap();
    fs::write(root.path().join("document.md"), CITES).unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let theme = pipeline::resolve_theme(&prepared, &opts).unwrap();
    let mut assets = prepared.assets.clone();
    html::render(RenderInput {
        document: &prepared.document,
        assets: &mut assets,
        theme: &theme,
        config: &prepared.config,
        design: &prepared.design,
        output: OutputMode::Standalone,
        build: BuildInfo::build(true),
        math: &mut KatexOnly::default(),
    })
    .unwrap()
}

#[test]
fn every_cited_item_links_to_its_entry() {
    let link = Selector::parse("a[role=\"doc-biblioref\"]").unwrap();
    let citation = Selector::parse(".citation").unwrap();
    let identified = Selector::parse("[id]").unwrap();
    let nested = Selector::parse("a a").unwrap();
    for (style, items) in [
        (None, vec!["[1]", "[2]", "[3, p. 4]", "[1]", "[3]"]),
        (
            Some("apa"),
            vec!["Ua, 2001", "Ub, 2002", "Uc, 2003, p. 4", "Ua, 2001", "Uc"],
        ),
    ] {
        let rendered = render(style);
        let page = Html::parse_document(&rendered.html);
        let ids: BTreeSet<_> = page
            .select(&identified)
            .filter_map(|element| element.value().attr("id"))
            .collect();
        let links: Vec<_> = page.select(&link).collect();
        assert!(!rendered.html.contains("#ref-zz"), "{style:?}");
        let texts: Vec<String> =
            links.iter().map(|link| link.text().collect::<String>()).collect();
        // One link per cited item, the note's citation among them.
        let found: Vec<&str> = texts.iter().map(String::as_str).collect();
        assert_eq!(found.len(), items.len(), "{style:?}: {found:?}");
        for (text, item) in found.iter().zip(&items) {
            assert!(text.starts_with(item), "{style:?}: {text} for {item}");
        }
        for link in &links {
            let href = link.value().attr("href").unwrap();
            let id = href.strip_prefix('#').unwrap();
            assert!(id.starts_with("ref-"), "{href}");
            assert!(ids.contains(id), "{style:?}: {href} names no id");
        }
        // Each citation links each of its keys once; the unknown key, which
        // renders as no citation, links nowhere.
        for cited in page.select(&citation) {
            let keys = cited.value().attr("data-cites").unwrap();
            let hrefs: Vec<_> = cited
                .select(&link)
                .map(|link| link.value().attr("href").unwrap())
                .collect();
            let expected: Vec<_> =
                keys.split(' ').map(|key| format!("#ref-{key}")).collect();
            assert_eq!(hrefs, expected, "{style:?}");
        }
        assert_eq!(page.select(&nested).count(), 0, "{style:?}");
    }
}

/// A cited item as the citation renderer writes it.
fn item(key: &str, inlines: Vec<Inline>) -> Inline {
    let attrs = Attrs {
        classes: vec![ITEM_CLASS.into()],
        pairs: [(ITEM_KEY.into(), key.into())].into(),
        ..Attrs::default()
    };
    Inline::Span { attrs, inlines }
}

fn link(inlines: Vec<Inline>) -> Inline {
    Inline::Link {
        inlines,
        url: "https://example.org".into(),
        title: None,
        attrs: Attrs::default(),
    }
}

/// The body of a paragraph of `inlines` with a bibliography of `ua` only.
fn paragraph(inlines: Vec<Inline>) -> String {
    let entry = BibEntry {
        key: "ua".into(),
        prefix: None,
        inlines: vec![Inline::text("BA1")],
    };
    let document = Document {
        meta: DocMeta::default(),
        blocks: vec![Block::Paragraph { inlines, span: None }],
        features: Features::default(),
        source: SourceInfo {
            path: PathBuf::from("/document.md"),
            kind: SourceKind::Markdown,
            base_dir: PathBuf::from("/"),
        },
        assets: Vec::new(),
        includes: Vec::new(),
        resolved: Resolved {
            bibliography: Some(Bibliography {
                style: "ieee".into(),
                hanging_indent: false,
                entries: vec![entry],
            }),
            ..Resolved::default()
        },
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
fn an_item_links_only_to_an_entry_and_never_inside_a_link() {
    let linked = "<a href=\"#ref-ua\" role=\"doc-biblioref\">[1]</a>";
    let html = paragraph(vec![item("ua", vec![Inline::text("[1]")])]);
    assert_eq!(html, format!("<p>{linked}</p>\n"));
    // A key with no entry, a citation inside a link and an item that holds
    // a link keep their text unlinked, as in Word.
    let html = paragraph(vec![item("zz", vec![Inline::text("[2]")])]);
    assert_eq!(html, "<p>[2]</p>\n");
    let html =
        paragraph(vec![link(vec![item("ua", vec![Inline::text("[1]")])])]);
    assert_eq!(html, "<p><a href=\"https://example.org\">[1]</a></p>\n");
    let html = paragraph(vec![item(
        "ua",
        vec![Inline::text("see "), link(vec![Inline::text("here")])],
    )]);
    assert_eq!(html, "<p>see <a href=\"https://example.org\">here</a></p>\n");
}

#[test]
fn a_page_s_theme_keeps_no_note_or_bibliography_literal() {
    let rendered = render(None);
    let css = &rendered.theme_css;
    let entries = css.find("/* @default/").unwrap();
    let comments = Regex::new(r"(?s)/\*.*?\*/").unwrap();
    let rest = comments.replace_all(&css[entries..], "");
    let lines: Vec<&str> = rest
        .lines()
        .filter(|line| {
            ["footnote", "csl-", "references", "citation"]
                .iter()
                .any(|word| line.contains(word))
        })
        .collect();
    // Only what is structural: the back-link's count on its line and the
    // tabular digits of references.
    assert_eq!(
        lines,
        [
            ".footnote-back { white-space: nowrap; }",
            ".citation, .ref { font-variant-numeric: tabular-nums; }",
        ]
    );
}
