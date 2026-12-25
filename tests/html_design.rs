//! The shared design reaches HTML tokens, layout, context and copied fonts.

use std::fs;
use std::path::{Path, PathBuf};

use writer::assets::emit::OutputMode;
use writer::design::{APPLIED, Design, Layer, Origin, defaults, merge};
use writer::html::design::{defaults_css, styles_css, vocabulary_css};
use writer::html::{self, BuildInfo, RenderInput, RenderedDocument};
use writer::pipeline::{self, BuildOptions, Prepared};

fn render(
    prepared: &Prepared, opts: &BuildOptions, output: OutputMode,
    build: BuildInfo,
) -> (RenderedDocument, writer::assets::registry::AssetRegistry) {
    let theme = pipeline::resolve_theme(prepared, opts).unwrap();
    let mut assets = prepared.assets.clone();
    let result = html::render(RenderInput {
        document: &prepared.document,
        assets: &mut assets,
        theme: &theme,
        config: &prepared.config,
        design: &prepared.design,
        output,
        build,
        math: &mut html::emit::KatexOnly::default(),
    })
    .unwrap();
    (result, assets)
}

#[test]
fn letter_tokens_precede_theme_entries_and_layout_follows_them() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/design/letter/letter.md");
    let opts = BuildOptions::new(input);
    let prepared = pipeline::prepare(&opts).unwrap();
    let (rendered, _) = render(
        &prepared,
        &opts,
        OutputMode::Standalone,
        BuildInfo::build(true),
    );
    let css = &rendered.theme_css;
    assert!(css.starts_with("/* design: tokens */\n"));
    assert!(css.contains(
        ":root{--w-font-body:\"Source Sans 3\",system-ui,sans-serif;--w-font-heading:\"Source Sans 3\",system-ui,sans-serif;--w-font-mono:\"DejaVu Sans Mono\",ui-monospace,monospace;--w-font-size:1rem;--w-line-height:1.35;--w-measure:42rem;--w-text:#242424;--w-bg:#ffffff;--w-muted:#575757;--w-accent:#a96d4b;--w-link:#a96d4b;--w-border:#c8c9c3;--w-code-bg:#f2f1ec;--w-code-highlight:#fff0b3;--w-error:#cc0000;--w-callout-note:#326b9a;--w-callout-tip:#2c7758;--w-callout-important:#7954a1;--w-callout-warning:#946118;--w-callout-caution:#b24438;--w-callout-other:#5c626d}"
    ));
    let entries = css.find("/* @default/").unwrap();
    let layout = css.find("/* design: layout */").unwrap();
    assert!(entries < layout);
    // Built-in base tokens are a lower-priority baseline, while the theme's
    // dark palette remains unlayered and explicit custom entries can win.
    let layer = css.find("@layer writer-default {\n:root {").unwrap();
    let dark = css.find("@media (prefers-color-scheme: dark)").unwrap();
    assert!(entries < layer && layer < dark && dark < layout);
    assert!(css[layer..dark].ends_with("}\n\n"));
    assert!(css[layout..].contains(concat!(
        "[data-writer-document]{text-align:start}\n",
        ":where([data-writer-document]) p{",
        "margin-block:0 0.9277rem;text-align:inherit}\n",
    )));
    assert!(css[layout..].contains(
        "@page{size:A4;margin:141.732pt 62.362pt 107.717pt 62.362pt}"
    ));
    assert!(rendered.html.contains("id=\"writer-theme\""));
    insta::assert_snapshot!("letter_theme", css);
}

fn font_project() -> (tempfile::TempDir, BuildOptions, Prepared, Vec<u8>) {
    let root = tempfile::tempdir().unwrap();
    let (font, info) = writer::typst::fonts::embedded()
        .find(|(_, info)| {
            info.variant.style == typst::text::FontStyle::Normal
                && info.variant.weight.to_number() == 400
        })
        .unwrap();
    let bytes = font.data().as_slice().to_vec();
    fs::write(root.path().join("body.ttf"), &bytes).unwrap();
    let config = serde_json::json!({
        "design": {
            "fonts": {"body": {"family": info.family, "files": ["body.ttf"]}},
            "text": {"size": "12pt"},
        },
        "pdf": {"system_fonts": false},
    });
    fs::write(
        root.path().join("writer.toml"),
        toml::to_string(&config).unwrap(),
    )
    .unwrap();
    fs::write(root.path().join("document.md"), "# Font document\n").unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    (root, opts, prepared, bytes)
}

#[test]
fn font_faces_use_file_descriptors_and_copy_bytes_in_site_mode() {
    let (root, opts, prepared, bytes) = font_project();
    let (rendered, _) = render(
        &prepared,
        &opts,
        OutputMode::Site {
            assets_dir: root.path().join("site/assets"),
            url_prefix: "assets/".into(),
        },
        BuildInfo::build(false),
    );
    let css = &rendered.theme_css;
    assert!(css.contains("@font-face{font-family:"));
    assert!(css.contains(" format(\"truetype\");font-weight:400;font-style:normal;font-display:swap}"));
    assert!(css.contains("src:url(body-"));
    assert!(rendered.files.iter().any(|file| file.bytes == bytes));
    assert!(!css.contains("asset:"));
}

#[test]
fn preview_fonts_are_versioned_registered_document_assets() {
    let (_root, opts, prepared, bytes) = font_project();
    let (rendered, assets) =
        render(&prepared, &opts, OutputMode::Serve, BuildInfo::serve(1));
    let font = prepared.design.fonts.body.as_ref().unwrap();
    let mut expected = writer::assets::registry::AssetRegistry::new();
    let id = expected.register_file(&font.files[0]);
    assert_eq!(assets.read(&id).unwrap(), bytes);
    assert!(
        rendered.theme_css.contains(&format!("/__writer/doc-asset/{id}?v="))
    );
}

#[test]
fn dump_context_exposes_the_same_resolved_design() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let input = root.join("tests/fixtures/design/letter/letter.md");
    let output = assert_cmd::Command::new(env!("CARGO_BIN_EXE_writer"))
        .current_dir(&root)
        .args(["dump", "--context"])
        .arg(&input)
        .assert()
        .success()
        .get_output()
        .clone();
    let context: serde_json::Value =
        serde_json::from_slice(&output.stdout).unwrap();
    let prepared = pipeline::prepare(&BuildOptions::new(input)).unwrap();
    assert_eq!(
        context["theme"]["design"],
        prepared.design.to_json(writer::design::PathMode::Real)
    );
}

#[test]
fn explicit_theme_tokens_override_the_design_after_hoisted_imports() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("theme")).unwrap();
    fs::write(
        root.path().join("theme/theme.toml"),
        "name = 'override'\nextends = 'default'\n\
         [styles]\nentries = ['custom.css']\n\
         [design.colors]\ntext = '#123456'\n",
    )
    .unwrap();
    fs::write(
        root.path().join("theme/custom.css"),
        "@import url('https://example.com/fonts.css');\n:root{--w-text:#abcdef}\n",
    )
    .unwrap();
    fs::write(root.path().join("writer.toml"), "[html]\ntheme='theme'\n")
        .unwrap();
    fs::write(root.path().join("document.md"), "# Document\n").unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let (rendered, _) = render(
        &prepared,
        &opts,
        OutputMode::Standalone,
        BuildInfo::build(true),
    );
    let css = rendered.theme_css;
    let import = css.find("@import").unwrap();
    let design = css.find(";--w-text:#123456;").unwrap();
    let defaults = css.find("@layer writer-default").unwrap();
    let explicit = css.find(":root{--w-text:#abcdef}").unwrap();
    assert!(import < design && design < defaults && defaults < explicit);
    assert!(css[explicit..].starts_with(":root{--w-text:#abcdef}"));
}

#[test]
fn an_untouched_ejected_default_theme_keeps_the_design_baseline() {
    let (root, _, prepared, _) = font_project();
    let mut writer = assert_cmd::Command::new(env!("CARGO_BIN_EXE_writer"));
    writer
        .current_dir(root.path())
        .args(["eject", "theme", "portable", "--design", "document.md"])
        .assert()
        .success();
    fs::write(
        root.path().join("writer.toml"),
        "[html]\ntheme='portable'\n[pdf]\nsystem_fonts=false\n",
    )
    .unwrap();
    let build = || {
        assert_cmd::Command::new(env!("CARGO_BIN_EXE_writer"))
            .current_dir(root.path())
            .args(["build", "document.md", "--to", "html", "-o", "result.html"])
            .assert()
            .success();
        fs::read_to_string(root.path().join("result.html")).unwrap()
    };
    let html = build();
    assert!(html.contains("@layer writer-default {"));
    // 12 pt text, on screen at the built-in scale of 12/11 (R13 D8).
    assert!(html.contains("html{font-size:109.091%}"));
    let family = &prepared.design.fonts.body.as_ref().unwrap().family;
    assert!(html.contains(&format!("--w-font-body:\"{family}\"")));
    let css_path = root.path().join("portable/styles/theme.css");
    let mut css = fs::read_to_string(&css_path).unwrap();
    css.push_str("\n:root{--w-font-size:16pt}\n");
    fs::write(&css_path, css).unwrap();
    let customized = build();
    assert!(!customized.contains("@layer writer-default {"));
    assert!(customized.contains(":root{--w-font-size:16pt}"));
}

#[test]
fn design_colors_follow_the_default_print_sheet_until_it_is_edited() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("writer.toml"),
        "[design.colors]\ntext = '#123456'\nbackground = '#fffefb'\n\
         accent = '#a96d4b'\n[pdf]\nsystem_fonts = false\n",
    )
    .unwrap();
    fs::write(root.path().join("document.md"), "# Document\n").unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let (rendered, _) = render(
        &prepared,
        &opts,
        OutputMode::Standalone,
        BuildInfo::build(true),
    );
    let css = rendered.theme_css;
    // The theme's dark palette may apply in print: the design's colours
    // follow the default print sheet, before the design's layout rules.
    let print = css.find("/* @default/styles/print.css */").unwrap();
    let colors = css.find("/* design: print colors */\n").unwrap();
    let layout = css.find("/* design: layout */").unwrap();
    assert!(print < colors && colors < layout);
    assert!(!css[print + 1..colors].contains("/* @"));
    let block = css[colors..].lines().nth(1).unwrap();
    assert_eq!(
        block,
        "@media print{:root{--w-text:#123456;--w-bg:#fffefb;\
         --w-muted:#5c626d;--w-accent:#a96d4b;--w-link:#235c93;\
         --w-border:#c8c9c3;--w-code-bg:#f2f1ec;--w-code-highlight:#fff0b3;\
         --w-error:#cc0000;--w-callout-note:#326b9a;--w-callout-tip:#2c7758;\
         --w-callout-important:#7954a1;--w-callout-warning:#946118;\
         --w-callout-caution:#b24438;--w-callout-other:#5c626d}\
         body{background:var(--w-bg);color:var(--w-text)}}"
    );

    // Without declared colours the built-in design's follow the print sheet.
    fs::write(
        root.path().join("writer.toml"),
        "[design.text]\nsize = '12pt'\n[pdf]\nsystem_fonts = false\n",
    )
    .unwrap();
    let prepared = pipeline::prepare(&opts).unwrap();
    let (rendered, _) = render(
        &prepared,
        &opts,
        OutputMode::Standalone,
        BuildInfo::build(true),
    );
    assert!(
        rendered
            .theme_css
            .contains("@media print{:root{--w-text:#23262b;--w-bg:#ffffff;")
    );
}

#[test]
fn an_edited_ejected_print_sheet_keeps_its_own_print_colors() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("writer.toml"),
        "[design.colors]\ntext = '#123456'\n[pdf]\nsystem_fonts = false\n",
    )
    .unwrap();
    fs::write(root.path().join("document.md"), "# Document\n").unwrap();
    assert_cmd::Command::new(env!("CARGO_BIN_EXE_writer"))
        .current_dir(root.path())
        .args(["eject", "theme", "portable", "--design", "document.md"])
        .assert()
        .success();
    let mut config =
        fs::read_to_string(root.path().join("writer.toml")).unwrap();
    config.push_str("[html]\ntheme = 'portable'\n");
    fs::write(root.path().join("writer.toml"), config).unwrap();
    let build = || {
        assert_cmd::Command::new(env!("CARGO_BIN_EXE_writer"))
            .current_dir(root.path())
            .args(["build", "document.md", "--to", "html", "-o", "result.html"])
            .assert()
            .success();
        fs::read_to_string(root.path().join("result.html")).unwrap()
    };
    // An untouched copy of the default print sheet is treated as the default.
    assert!(build().contains("@media print{:root{--w-text:#123456;"));
    let print = root.path().join("portable/styles/print.css");
    let mut css = fs::read_to_string(&print).unwrap();
    css.push_str("\n@media print{body{color:#000}}\n");
    fs::write(&print, css).unwrap();
    let edited = build();
    assert!(!edited.contains("design: print colors"));
    assert!(edited.contains("@media print{body{color:#000}}"));
}

fn design(table: serde_json::Value) -> Design {
    merge(&[Layer {
        table: table.as_object().unwrap().clone(),
        base_dir: Path::new(env!("CARGO_MANIFEST_DIR")),
        origin: Origin::FrontMatter,
    }])
    .unwrap()
}

/// One style for every element the vocabulary reaches in HTML, and three
/// (`Recipient`, `Closing`, `Note`) that only divs use.
fn vocabulary_design() -> Design {
    design(vocabulary_table())
}

/// [`vocabulary_design`]'s table.
fn vocabulary_table() -> serde_json::Value {
    serde_json::json!({
        "text": {"size": "11pt"},
        "styles": {
            "Heading 1": {
                "size": "14pt", "weight": 700, "color": "#0a2f41",
                "align": "left", "space_before": "20pt",
                "space_after": "6pt", "keep_with_next": true,
            },
            "Heading 2": {"size": "12pt", "line_height": 1.2},
            "Heading 1 Unlisted": {"size": "18pt"},
            "TOC Heading": {"size": "16pt", "weight": 400},
            "toc 1": {"weight": 700, "space_before": "6pt"},
            "toc 2": {"italic": true},
            "toc 3": {"keep_together": false},
            "Caption": {
                "size": "9pt", "italic": true, "space_before": "4pt",
            },
            "Table Caption": {"weight": 700},
            "Image Caption": {"color": "#575757"},
            "Compact": {
                "size": "9pt", "align": "left", "space_before": "2pt",
                "space_after": "3pt",
            },
            "Title": {
                "size": "30pt", "weight": 400, "align": "left",
                "space_before": "40pt",
            },
            "Subtitle": {"size": "13pt"},
            "Author": {
                "size": "10pt", "align": "left", "space_before": "4pt",
                "space_after": "8pt",
            },
            "Date": {"size": "9pt", "space_after": "12pt"},
            "Recipient": {
                "line_height": "12.1pt", "space_after": "6mm",
                "keep_together": true,
            },
            "Closing": {
                "space_before": "6mm", "space_after": "8mm",
                "keep_with_next": true,
            },
            "Note": {"align": "center"},
        },
    })
}

#[test]
fn vocabulary_styles_write_scoped_rules_in_a_fixed_order() {
    assert_eq!(
        vocabulary_css(&vocabulary_design()),
        concat!(
            ":where([data-writer-document]) td:empty::before,:where([data-writer-document]) th:empty::before{content:\"\\200b\"}\n",
            ":where([data-writer-document]) h1:where(:not(.title)),:where([data-writer-document]) .references-title{font-size:1.2727rem;color:#0a2f41;font-weight:700;text-align:start;margin-top:1.8182rem;margin-bottom:0.5455rem;break-inside:avoid;break-after:avoid}\n",
            ":where([data-writer-document]) h2{font-size:1.0909rem;line-height:1.2}\n",
            ":where([data-writer-document]) h1.unlisted,:where([data-writer-document]) h1.notoc,:where([data-writer-document]) section.abstract h1{font-size:1.6364rem}\n",
            ":where([data-writer-document]) p.toc-title{font-size:1.4545rem;color:#0a2f41;font-weight:400;text-align:start;margin-top:1.8182rem;margin-bottom:0.5455rem;break-inside:avoid;break-after:avoid}\n",
            ":where([data-writer-document]) nav.toc>ol>li>a{display:block;font-weight:700;margin-top:0.5455rem}\n",
            ":where([data-writer-document]) nav.toc>ol,:where([data-writer-document]) nav.toc>ol>li{margin-top:0}\n",
            ":where([data-writer-document]) nav.toc>ol>li>ol>li>a{display:block;font-style:italic}\n",
            ":where([data-writer-document]) figcaption{font-size:0.8182rem;font-style:italic;margin-top:0.3636rem}\n",
            ":where([data-writer-document]) .kind-table>figcaption{font-weight:700}\n",
            ":where([data-writer-document]) .kind-image>figcaption,:where([data-writer-document]) .kind-other>figcaption{color:#575757}\n",
            ":where([data-writer-document]) .kind-other>:has(+figcaption){margin-bottom:0}\n",
            ":where([data-writer-document]) th,:where([data-writer-document]) td{font-size:0.8182rem;text-align:start;padding-top:0.1818rem;padding-bottom:0.2727rem}\n",
            ":where([data-writer-document]) .title{font-size:2.7273rem;font-weight:400;text-align:start;margin-top:3.6364rem}\n",
            ":where([data-writer-document]) p.subtitle{font-size:1.1818rem}\n",
            ":where([data-writer-document]) p.author{font-size:0.9091rem;text-align:start;margin-top:0;margin-bottom:0}\n",
            ":where([data-writer-document]) .authors{margin-top:0.3636rem;margin-bottom:0.7273rem}\n",
            ":where([data-writer-document]) p.date{font-size:0.8182rem;margin-bottom:1.0909rem}\n",
        )
    );
}

#[test]
fn the_contents_title_lays_its_keys_over_heading_1s() {
    let toc = design(serde_json::json!({
        "styles": {"TOC Heading": {"size": "16pt"}}
    }));
    assert_eq!(
        vocabulary_css(&toc),
        concat!(
            ":where([data-writer-document]) td:empty::before,:where([data-writer-document]) th:empty::before{content:\"\\200b\"}\n",
            ":where([data-writer-document]) p.toc-title{font-size:16pt}\n",
        )
    );
    let heading = design(serde_json::json!({
        "styles": {"Heading 1": {"size": "14pt", "space_before": "20pt"}}
    }));
    assert_eq!(
        vocabulary_css(&heading),
        concat!(
            ":where([data-writer-document]) td:empty::before,:where([data-writer-document]) th:empty::before{content:\"\\200b\"}\n",
            ":where([data-writer-document]) h1:where(:not(.title)),:where([data-writer-document]) .references-title{font-size:14pt;margin-top:20pt}\n",
            ":where([data-writer-document]) p.toc-title{font-size:14pt;margin-top:20pt}\n",
        )
    );
}

#[test]
fn a_design_without_vocabulary_styles_writes_the_empty_cell_rule_alone() {
    let plain = design(serde_json::json!({"text": {"size": "11pt"}}));
    assert_eq!(
        vocabulary_css(&plain),
        ":where([data-writer-document]) td:empty::before,:where([data-writer-document]) th:empty::before{content:\"\\200b\"}\n"
    );
}

#[test]
fn vocabulary_names_match_by_key_and_justified_authors_stay_stacked() {
    let named = design(serde_json::json!({
        "styles": {
            "heading-2": {"size": "12pt"},
            "Author": {"align": "justify"},
        }
    }));
    assert_eq!(
        vocabulary_css(&named),
        concat!(
            ":where([data-writer-document]) td:empty::before,:where([data-writer-document]) th:empty::before{content:\"\\200b\"}\n",
            ":where([data-writer-document]) h2{font-size:12pt}\n",
            ":where([data-writer-document]) p.author{text-align:justify}\n",
        )
    );
}

/// A container's first block, past an empty div whose style draws
/// nothing, which is no block (C145).
const FIRST: &str =
    ":nth-child(1 of :where(:not(div:empty:not([data-style]))))";

/// A container's last block, past an empty div, as [`FIRST`].
const LAST: &str =
    ":nth-last-child(1 of :where(:not(div:empty:not([data-style]))))";

/// C127's rule for `container`: its last block gives way at any depth,
/// except inside a display equation.
fn closing(container: &str) -> String {
    format!(
        "{container}>{LAST},{container} {LAST}:where(:not({container} :not({LAST}):not({container}) *,.equation>*)){{margin-bottom:0}}"
    )
}

/// C146's rule for `container`, [`closing`]'s mirror: its first block
/// gives way at any depth, except inside a display equation and at a
/// nested list or code block in a list item (C160).
fn opening(container: &str) -> String {
    format!(
        "{container}>{FIRST},{container} {FIRST}:where(:not({container} :not({FIRST}):not({container}) *,.equation>*,li>:is(ul,ol,pre))){{margin-top:0}}"
    )
}

#[test]
fn a_divs_spaces_replace_its_first_and_last_childs_margins() {
    let css = styles_css(&vocabulary_design());
    let has = |expected: &str| css.lines().any(|line| line == expected);
    assert!(has(
        "[data-style=\"Closing\"]{margin-top:1.5462rem;margin-bottom:2.0616rem;break-inside:avoid;break-after:avoid}"
    ));
    // A caption or a term that opens the first block gives way too (C106).
    assert!(has(&format!(
        "[data-style=\"Closing\"]>{FIRST}>:is(figcaption,dt):first-child{{margin-top:0}}"
    )));
    // Its first and last blocks give way at any depth (C127, C146).
    assert!(has(&opening("[data-style=\"Closing\"]")));
    assert!(has(&closing("[data-style=\"Closing\"]")));
    assert!(has(&closing("[data-style=\"Recipient\"]")));
    assert!(has(&opening("[data-style=\"Caption\"]")));
    assert!(has("[data-style=\"Note\"]{text-align:center}"));
    assert!(has("[data-style=\"Note\"] p{text-align:inherit}"));
    // A space after alone gives the top to the paragraph before: the
    // first block gives way there too, as the PDF's block drops its above
    // (D73, C146).
    assert!(has(&opening("[data-style=\"Recipient\"]")));
    // The chain's first selector is the direct child's, written once
    // (C160).
    assert!(!css.contains(&format!(
        "[data-style=\"Recipient\"]>{FIRST}{{margin-top:0}}"
    )));
    // Without a paragraph spacing, a space before alone sets no bottom.
    assert!(!css.contains(&format!("[data-style=\"Caption\"]>{LAST}")));
    assert!(!css.contains("[data-style=\"Note\"]>"));
    assert!(!css.contains("[data-style=\"Subtitle\"]>"));
}

#[test]
fn a_containers_last_block_gives_way_at_any_depth() {
    let css = styles_css(&design(serde_json::json!({
        "styles": {"ten": {"space_before": "10pt", "space_after": "10pt"}}
    })));
    let rule = closing("[data-style=\"ten\"]");
    assert!(css.lines().any(|line| line == rule), "{css}");
    // A block inside a display equation keeps its margin, which centres it.
    assert!(rule.contains(",.equation>*))"));
    // The chain weighs as much as the direct child's rule.
    let [last, deep] = selectors(&rule)[..] else {
        panic!("{rule}");
    };
    assert_eq!(specificity(last), (0, 2, 0));
    assert_eq!(specificity(deep), specificity(last));
}

/// D73, C146: [`opening`]'s chain, the last block's mirror: a container's
/// first block gives way at any depth, in a style that sets its space
/// before, in one that sets only its space after, whose top is the body's,
/// and in a quote.
#[test]
fn a_containers_first_block_gives_way_at_any_depth() {
    let css = styles_css(&design(serde_json::json!({"styles": {
        "ten": {"space_before": "10pt", "space_after": "10pt"},
        "aft": {"space_after": "12pt"},
    }})));
    for style in ["ten", "aft"] {
        let rule = opening(&format!("[data-style=\"{style}\"]"));
        assert!(css.lines().any(|line| line == rule), "{css}");
        assert!(rule.contains(",.equation>*,li>:is(ul,ol,pre)))"));
        let [first, deep] = selectors(&rule)[..] else {
            panic!("{rule}");
        };
        assert_eq!(specificity(first), (0, 2, 0));
        assert_eq!(specificity(deep), specificity(first));
    }
    let builtin = defaults_css(&over_layer_0(serde_json::json!({})));
    let rule = opening("blockquote");
    let [first, deep] = selectors(&rule)[..] else {
        panic!("{rule}");
    };
    let scope = ":where([data-writer-document])";
    let line = format!("{scope} {first},{scope} {deep}{{margin-top:0}}");
    assert!(builtin.lines().any(|found| found == line), "{builtin}");
    // The chain runs down first blocks and stops at the first that is not.
    // Where no empty div stands, [`FIRST`] is `:first-child`, which
    // `scraper` parses, as it does not `:nth-child(of)`.
    let html = page("> - IA\n>\n>   IB\n> - IC\n>\n> PA\n");
    let chain = format!("{first},{deep}").replace(FIRST, ":first-child");
    let chain = scraper::Selector::parse(&chain).unwrap();
    assert_eq!(matched(&html, &chain), ["ul", "li", "p"]);
    // It stops at a nested list or code block under a tight item's text,
    // which HTML writes as a bare text node that `:first-child` does not
    // count: they keep their S (C160). What it still reaches inside them,
    // a first item or the code's inline elements, has no margin above.
    let html = page("> - LA\n>   - LB\n> - LC\n");
    assert_eq!(matched(&html, &chain), ["ul", "li", "li"]);
    let html = page("> - LA\n>   ```\n>   C\n>   ```\n> - LC\n");
    assert_eq!(matched(&html, &chain), ["ul", "li", "code", "span.line"]);
}

/// C157: an empty div whose style draws (only such a div carries
/// `data-style`, C139, C141) stands P below its box, as the PDF's
/// `writer-styled` stands P as its `below` for a style that sets no space
/// after. The rule has no specificity, so a style's own space after and a
/// container's edge rules win.
#[test]
fn a_drawn_empty_div_stands_p_below() {
    let builtin = defaults_css(&merge(&[defaults::layer(APPLIED)]).unwrap());
    let space = builtin
        .lines()
        .find_map(|line| line.split_once("blockquote{margin-block:0 "))
        .and_then(|(_, value)| value.strip_suffix('}'))
        .unwrap();
    let rule = format!(
        ":where([data-writer-document]) :where(div:empty[data-style])\
         {{margin-bottom:{space}}}"
    );
    assert!(builtin.lines().any(|line| line == rule), "{builtin}");
    let [selector] = selectors(&rule)[..] else {
        panic!("{rule}");
    };
    assert_eq!(specificity(selector), (0, 0, 0));
    // A style's space after is a rule of one attribute's weight.
    let css = styles_css(&design(serde_json::json!({
        "styles": {"bar": {"space_after": "4pt"}}
    })));
    assert!(css.contains("[data-style=\"bar\"]{margin-bottom:4pt}"), "{css}");
}

/// C145: an empty div that takes no style is written with nothing inside,
/// so that `:empty` holds, and a container's first and last blocks are the
/// ones past it, as the PDF and Word show nothing for it.
#[test]
fn an_empty_div_is_no_edge() {
    let html =
        page("> ::: ten\n> :::\n>\n> PA\n>\n> PB\n>\n> ::: ten\n> :::\n");
    assert_eq!(html.matches("<div class=\"ten\"></div>\n").count(), 2);
    // Both divs are what [`FIRST`] and [`LAST`] pass over, and nothing
    // else in the quote is.
    let skipped = "div:empty:not([data-style])";
    let empty = format!("blockquote>{skipped}");
    let empty = scraper::Selector::parse(&empty).unwrap();
    assert_eq!(matched(&html, &empty), ["div.ten", "div.ten"]);
    let blocks = scraper::Selector::parse("blockquote>*").unwrap();
    assert_eq!(matched(&html, &blocks), ["div.ten", "p", "p", "div.ten"]);
    assert_eq!(FIRST, format!(":nth-child(1 of :where(:not({skipped})))"));
    assert_eq!(LAST, format!(":nth-last-child(1 of :where(:not({skipped})))"));
}

#[test]
fn a_space_before_alone_keeps_the_bodys_space_after() {
    // §0.3 key by key: the unset space after is the body's, as in the PDF,
    // and the last block gives way to it (C128).
    let css = styles_css(&design(serde_json::json!({
        "text": {"paragraph_spacing": "6pt"},
        "styles": {"pre": {"space_before": "10pt"}}
    })));
    let has = |expected: &str| css.lines().any(|line| line == expected);
    assert!(has("[data-style=\"pre\"]{margin-top:10pt;margin-bottom:6pt}"));
    assert!(has(&opening("[data-style=\"pre\"]")));
    assert!(has(&closing("[data-style=\"pre\"]")));
}

#[test]
fn a_users_space_before_keeps_layer_0s_space_after() {
    // Layer 0's Caption sets a space after; a user's space before adds no
    // space after over it, and the chain stays layer 0's, written once.
    let css = styles_css(&over_layer_0(serde_json::json!({
        "styles": {"Caption": {"space_before": "4pt"}}
    })));
    let rules: Vec<_> = css
        .lines()
        .filter(|line| line.starts_with("[data-style=\"Caption\"]{"))
        .collect();
    let [builtin, user] = rules[..] else {
        panic!("{css}");
    };
    assert!(builtin.contains("margin-bottom:"), "{builtin}");
    assert!(user.contains("margin-top:"), "{user}");
    assert!(!user.contains("margin-bottom"), "{user}");
    let chain = closing("[data-style=\"Caption\"]");
    assert_eq!(css.matches(&chain).count(), 1, "{css}");
    assert!(css.find(builtin) < css.find(&chain));
    assert!(css.find(&chain) < css.find(user));
}

#[test]
fn vocabulary_rules_stand_between_named_styles_and_furniture() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/design/letter/letter.md");
    let opts = BuildOptions::new(input);
    let prepared = pipeline::prepare(&opts).unwrap();
    let (rendered, _) = render(
        &prepared,
        &opts,
        OutputMode::Standalone,
        BuildInfo::build(true),
    );
    let css = &rendered.theme_css;
    let css = &css[css.find("/* design: layout */").unwrap()..];
    let named = css.find(&closing("[data-style=\"Signature\"]")).unwrap();
    let date = css
        .find(
            ":where([data-writer-document]) p.date{font-size:0.9091rem;margin-bottom:0.7731rem}",
        )
        .unwrap();
    let furniture = css.find(".w-furniture{").unwrap();
    assert!(named < date && date < furniture);
    // The empty-cell rule is layer 0's: it precedes the theme.
    assert!(!css.contains("td:empty::before"));
}

#[test]
fn title_block_parts_keep_their_own_alignment() {
    let aligned = design(serde_json::json!({
        "styles": {
            "Title": {"align": "right"},
            "Date": {"align": "center"},
        }
    }));
    assert_eq!(
        vocabulary_css(&aligned),
        concat!(
            ":where([data-writer-document]) td:empty::before,:where([data-writer-document]) th:empty::before{content:\"\\200b\"}\n",
            ":where([data-writer-document]) .title{text-align:end}\n",
            ":where([data-writer-document]) p.date{text-align:center}\n",
        )
    );
}

fn layout(design: &Design) -> String {
    let mut registry = writer::assets::registry::AssetRegistry::new();
    let mut targets =
        writer::html::styles::Targets::Placeholders(&mut registry);
    let config = writer::config::Config::default();
    let sizing = writer::assets::natural_size::Sizing::new(&config, design);
    writer::html::design::layout_css(design, &sizing, &mut targets).unwrap()
}

/// A selector's specificity as (ids, classes, elements), as Selectors 4
/// counts it: `:where()` adds none, `:is()`, `:not()` and `:has()` their
/// most specific argument, and `:nth-child(… of S)` a class and S's most
/// specific. Enough for the selectors the design and the default theme
/// write.
fn specificity(selector: &str) -> (u32, u32, u32) {
    let chars: Vec<char> = selector.chars().collect();
    let name = |mut at: usize| {
        while at < chars.len()
            && (chars[at].is_alphanumeric() || chars[at] == '-')
        {
            at += 1;
        }
        at
    };
    let group = |mut at: usize| {
        let mut depth = 0;
        while at < chars.len() {
            match chars[at] {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                _ => {}
            }
            at += 1;
            if depth == 0 {
                break;
            }
        }
        at
    };
    let (mut ids, mut classes, mut elements) = (0, 0, 0);
    let mut at = 0;
    while at < chars.len() {
        at = match chars[at] {
            '#' => {
                ids += 1;
                name(at + 1)
            }
            '.' => {
                classes += 1;
                name(at + 1)
            }
            '[' => {
                classes += 1;
                group(at)
            }
            ':' if chars.get(at + 1) == Some(&':') => {
                elements += 1;
                name(at + 2)
            }
            ':' => {
                let end = name(at + 1);
                let pseudo: String = chars[at + 1..end].iter().collect();
                let close = if chars.get(end) == Some(&'(') {
                    group(end)
                } else {
                    end
                };
                let argument: String = if close > end {
                    chars[end + 1..close - 1].iter().collect()
                } else {
                    String::new()
                };
                let argument = argument.as_str();
                // The most specific of a selector list.
                let most = |list: &str| {
                    theme_css::complex_selectors(list)
                        .into_iter()
                        .map(specificity)
                        .max()
                        .unwrap_or_default()
                };
                let (a, b, c) = match pseudo.as_str() {
                    "where" => (0, 0, 0),
                    "is" | "not" | "has" => most(argument),
                    "nth-child" | "nth-last-child" => {
                        let of = argument.split_once(" of ");
                        let (a, b, c) = of.map_or((0, 0, 0), |(_, s)| most(s));
                        (a, b + 1, c)
                    }
                    _ => (0, 1, 0),
                };
                ids += a;
                classes += b;
                elements += c;
                close
            }
            c if c.is_alphabetic() => {
                elements += 1;
                name(at)
            }
            _ => at + 1,
        };
    }
    (ids, classes, elements)
}

#[path = "common/theme_css.rs"]
mod theme_css;

/// The selectors of one rule written as `selectors{declarations}`.
fn selectors(rule: &str) -> Vec<&str> {
    theme_css::complex_selectors(&rule[..rule.find('{').unwrap()])
}

#[test]
fn the_paragraph_rule_is_scoped_and_the_alignment_inherited() {
    let both = design(serde_json::json!({
        "text": {"paragraph_spacing": "6pt", "justify": true}
    }));
    let css = layout(&both);
    assert!(css.starts_with(concat!(
        "/* design: layout */\n",
        "[data-writer-document]{text-align:justify}\n",
        ":where([data-writer-document]) pre{text-align:start}\n",
        ":where([data-writer-document]) p{",
        "margin-block:0 6pt;text-align:inherit}\n",
    )));
    // No rule of the design's own gives every paragraph an alignment.
    assert!(!css.contains("[data-writer-document] p{"));
    assert_eq!(css.matches("text-align").count(), 3);

    let start =
        layout(&design(serde_json::json!({"text": {"justify": false}})));
    assert!(start.contains(concat!(
        "\n[data-writer-document]{text-align:start}\n",
        ":where([data-writer-document]) p{text-align:inherit}\n",
    )));
    assert!(!start.contains("pre{"));
    assert!(!start.contains("margin-block"));

    let spacing = layout(&design(serde_json::json!({
        "text": {"paragraph_spacing": "3.6mm"}
    })));
    assert!(spacing.contains(
        "\n:where([data-writer-document]) p{margin-block:0 10.205pt}\n"
    ));
    assert!(!spacing.contains("text-align"));
}

#[test]
fn the_themes_class_rules_outrank_the_paragraph_rule() {
    let css = layout(&design(serde_json::json!({
        "text": {"paragraph_spacing": "6pt", "justify": true}
    })));
    let rule = css.lines().find(|line| line.contains(" p{")).unwrap();
    let paragraph = specificity(selectors(rule)[0]);
    assert_eq!(paragraph, (0, 0, 1));
    let code = css.lines().find(|line| line.contains(" pre{")).unwrap();
    assert_eq!(specificity(selectors(code)[0]), paragraph);
    // Both come after the theme and weigh as much as its `p` and `pre`, so
    // they replace the theme's bare `p` margin and win over a theme's bare
    // `p { text-align }`.
    assert_eq!(specificity("p"), paragraph);
    // The default theme's own margins for these paragraphs win over it.
    let theme = theme_css::rules(&theme_css::css());
    for selector in ["th > :last-child", "td > :last-child"] {
        let margins = ["margin", "margin-top", "margin-bottom"]
            .map(|property| theme_css::decl(&theme, "", selector, property));
        assert!(margins.iter().any(Option::is_some), "no margin: {selector}");
        assert!(specificity(selector) > paragraph, "{selector}");
    }
    // So do layer 0's for the title block and the contents title (T109),
    // although they precede the theme.
    let builtin = writer::html::design::defaults_css(
        &merge(&[writer::design::defaults::layer(writer::design::APPLIED)])
            .unwrap(),
    );
    for class in ["p.subtitle", "p.author", "p.date", "p.toc-title"] {
        let rule = builtin
            .lines()
            .find(|line| line.contains(&format!(") {class}{{")))
            .unwrap_or_else(|| panic!("no rule: {class}"));
        assert!(rule.contains("margin-top:"), "{rule}");
        assert!(specificity(selectors(rule)[0]) > paragraph, "{rule}");
    }
    // And layer 0's for a block quote's last block at any depth (T112,
    // C127), a callout's title and last block (T113, C127) and a cell's
    // last part (T113).
    let [quote, callout] = ["blockquote", ".callout"].map(|container| {
        format!(
            "{container} {LAST}:where(:not({container} :not({LAST}):not({container}) *,.equation>*))"
        )
    });
    for (selector, margin) in [
        (quote.as_str(), "{margin-bottom:0}"),
        (callout.as_str(), "{margin-bottom:0}"),
        (".callout-title", ";margin-bottom:0.4rem}"),
        (".output>:last-child", "{margin-bottom:0}"),
    ] {
        let rule = builtin
            .lines()
            .find(|line| line.contains(&format!(") {selector}{{")))
            .unwrap_or_else(|| panic!("no rule: {selector}"));
        assert!(rule.ends_with(margin), "{rule}");
        assert!(specificity(selectors(rule)[0]) > paragraph, "{rule}");
    }
}

#[test]
fn vocabulary_rules_follow_the_paragraph_rule_and_outrank_it() {
    let mut table = vocabulary_table();
    table["text"]["paragraph_spacing"] = "6pt".into();
    table["text"]["justify"] = true.into();
    let full = design(table);
    let css = layout(&full);
    let rule = ":where([data-writer-document]) p{\
                margin-block:0 0.5455rem;text-align:inherit}\n";
    let paragraph = css.find(rule).unwrap();
    let vocabulary = vocabulary_css(&full);
    // Layer 0's structural rules, such as the empty cell's and a notebook
    // cell's last part's, precede the theme.
    let builtin = writer::html::design::defaults_css(&full);
    let first = vocabulary.lines().find(|l| !builtin.contains(l)).unwrap();
    assert!(paragraph + rule.len() <= css.find(first).unwrap());
    let floor = specificity(selectors(rule)[0]);
    for rule in vocabulary.lines() {
        for selector in selectors(rule) {
            assert!(specificity(selector) >= floor, "{selector}");
        }
    }
}

#[test]
fn layer_zeros_lists_cycle_the_body_fonts_bullets() {
    let builtin = writer::html::design::defaults_css(
        &merge(&[writer::design::defaults::layer(writer::design::APPLIED)])
            .unwrap(),
    );
    // D24 and C1: • ◦ ‣ at every level of a bullet list, as text markers.
    let bullets: Vec<&str> = builtin
        .lines()
        .filter(|line| line.contains("ul{list-style-type:"))
        .map(|line| line.rsplit(':').next().unwrap())
        .collect();
    assert_eq!(bullets, ["\"•\"}", "\"◦\"}", "\"‣\"}"].repeat(3));
    // No rule gives a marker a font of its own, so it is the item's: the
    // body font, as in Word and the PDF.
    assert!(!builtin.contains("marker{"));
    assert!(!theme_css::css().contains("::marker"));
    // The text I (2.75em) from its list's, the marker's end G (0.75em)
    // before it: the list's padding is I - G and the item's G.
    assert!(builtin.contains(concat!(
        ":where([data-writer-document]) ul,:where([data-writer-document]) ",
        "ol{padding-inline-start:2rem}\n",
        ":where([data-writer-document]) li:where(:not(nav.toc li))",
        "{padding-inline-start:0.75rem}\n",
    )));
    // D25: a task item draws no marker; the other items of its list keep
    // theirs.
    assert!(builtin.contains(
        ":where([data-writer-document]) .task-list-item{list-style-type:none}\n"
    ));
    // M4: a list in a loose item (one with paragraphs) is P above the next
    // item or block, as a list is above what follows it.
    let space = builtin
        .lines()
        .find_map(|line| line.split_once("blockquote{margin-block:0 "))
        .and_then(|(_, value)| value.strip_suffix('}'))
        .unwrap();
    assert!(builtin.contains(&format!(
        ":where([data-writer-document]) :is(ul,ol):has(>li>p)>li>:is(ul,ol)\
         {{margin-bottom:{space}}}\n"
    )));
    // C136, C150: an item of a loose list, a list one of whose items has
    // a paragraph, is P above the next whatever it ends with, as the PDF's
    // gap holds; so is a definition above the next term (C149).
    assert!(builtin.contains(&format!(
        ":where([data-writer-document]) :is(ul,ol):has(>li>p)>li+li\
         {{margin-top:{space}}}\n"
    )));
    assert!(builtin.contains(&format!(
        ":where([data-writer-document]) dd:where(:has(+dt))\
         {{margin-bottom:{space}}}\n"
    )));
    // A list's last definition ends in its last block's own space, which
    // the list's P below replaces (C149): its paragraph and its tight
    // list give way there.
    let last = "dd:where(:not(:has(+dd)))";
    assert!(builtin.contains(&format!(
        ":where([data-writer-document]) {last}>p{LAST},\
         :where([data-writer-document]) \
         {last}>:is(ul,ol):where(:not(:has(>li>p))){LAST}{{margin-bottom:0}}\n"
    )));

    let css = layout(&design(serde_json::json!({
        "text": {"size": "10pt"},
        "lists": {
            "indent": "20pt", "marker_gap": "5pt", "bullets": ["–"],
            "tight_spacing": "1pt"
        }
    })));
    // A design's own keys write the same rules after the theme, in rem of
    // its text size; the decimal marker and the task box stay layer 0's.
    assert!(css.contains(concat!(
        ":where([data-writer-document]) li+li{margin-top:0.1rem}\n",
        ":where([data-writer-document]) li>ul,:where([data-writer-document]) ",
        "li>ol{margin-block:0.1rem 0}\n",
    )));
    assert!(css.contains("ol{padding-inline-start:1.5rem}\n"));
    assert!(css.contains("nav.toc li)){padding-inline-start:0.5rem}\n"));
    assert_eq!(css.matches("ul{list-style-type:\"–\"}").count(), 9);
    assert!(!css.contains("@counter-style") && !css.contains("task-list"));
}

#[test]
fn a_table_after_a_loose_items_text_keeps_its_own_space() {
    let builtin = writer::html::design::defaults_css(
        &merge(&[writer::design::defaults::layer(writer::design::APPLIED)])
            .unwrap(),
    );
    let find = |needle: &str| {
        builtin
            .lines()
            .find(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("no rule: {needle}"))
    };
    // A tight item's text is no element: a table under it is S below it
    // (C22). A loose item's text is a paragraph, and the table under it
    // keeps its own space (C39).
    let list = find("li>:is(blockquote,dl,table,figure,div)");
    let table = find(":is(ul,ol):has(>li>p)>li>table{");
    assert!(list.ends_with("{margin-top:0.25rem}"), "{list}");
    assert!(table.ends_with("{margin-top:1.5rem}"), "{table}");
    assert!(builtin.find(list).unwrap() < builtin.find(table).unwrap());
    // `:is()` and `:has()` count their most specific argument (Selectors
    // 4), so the loose item's table, (0,0,5), outranks the tight one's,
    // (0,0,2).
    let tight = selectors(list)
        .into_iter()
        .find(|selector| selector.contains(":is("))
        .unwrap();
    assert!(specificity(selectors(table)[0]) > specificity(tight));
}

/// Layer 0 with `user`'s keys over it, as a project's `[design]` sets them.
fn over_layer_0(user: serde_json::Value) -> Design {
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

/// The root's typography rules in `css`, without its size.
fn root_rules(css: &str) -> Vec<&str> {
    css.lines()
        .filter(|line| line.starts_with("html{"))
        .filter(|line| !line.starts_with("html{font-size:"))
        .collect()
}

/// C84: hyphenation, widows and orphans, kerning and ligatures are one
/// rule on the root, which every block and the margin boxes inherit; each
/// declaration is in the part of its key, hyphenation off written as the
/// PDF and Word write it (D60), widows and orphans 2 (D59).
#[test]
fn the_typography_is_one_root_rule_in_the_part_of_each_key() {
    let layer0 = over_layer_0(serde_json::json!({}));
    assert_eq!(
        root_rules(&defaults_css(&layer0)),
        [concat!(
            "html{-webkit-hyphens:manual;hyphens:manual;orphans:2;widows:2;",
            "font-kerning:normal;font-variant-ligatures:common-ligatures}",
        )]
    );
    assert_eq!(root_rules(&layout(&layer0)), Vec::<&str>::new());
    let user = over_layer_0(serde_json::json!({"text": {
        "hyphenate": true, "widows": 1, "kerning": false, "ligatures": false,
    }}));
    assert_eq!(root_rules(&defaults_css(&user)), ["html{orphans:2}"]);
    assert_eq!(
        root_rules(&layout(&user)),
        [concat!(
            "html{-webkit-hyphens:auto;hyphens:auto;widows:1;",
            "font-kerning:none;font-variant-ligatures:no-common-ligatures}",
        )]
    );
}

/// The standalone page of `document`.
fn page(document: &str) -> String {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("document.md"), document).unwrap();
    fs::write(root.path().join("writer.toml"), "[pdf]\nsystem_fonts = false\n")
        .unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let (rendered, _) = render(
        &prepared,
        &opts,
        OutputMode::Standalone,
        BuildInfo::build(true),
    );
    rendered.html
}

/// C82, D61: the page turns right to left where the PDF does, from the
/// language alone, and a left-to-right page names no direction.
#[test]
fn a_right_to_left_language_turns_the_page() {
    for (lang, root) in [
        ("ar", "<html lang=\"ar\" dir=\"rtl\">"),
        ("he-IL", "<html lang=\"he-IL\" dir=\"rtl\">"),
        ("fa", "<html lang=\"fa\" dir=\"rtl\">"),
        ("de", "<html lang=\"de\">"),
    ] {
        let html = page(&format!("---\nlang: {lang}\n---\n\nText.\n"));
        assert!(html.contains(root), "{lang}");
    }
    assert!(page("Text.\n").contains("<html lang=\"en\">"));
}

/// C83, D60, D65: code and KaTeX's math stay left to right and isolated
/// from the text around them, and code and links never hyphenate, whatever
/// the design: an external link, a cross-reference, a note's mark, a
/// citation and a contents entry are each an `a` (C100).
#[test]
fn code_and_math_are_isolated_and_code_and_links_never_hyphenate() {
    let scope = ":where([data-writer-document])";
    let expected = [
        format!(
            "{scope} pre,{scope} code{{-webkit-hyphens:manual;hyphens:manual}}"
        ),
        format!("{scope} a{{-webkit-hyphens:manual;hyphens:manual}}"),
        format!(
            "{scope} pre,{scope} code,{scope} .katex\
             {{direction:ltr;unicode-bidi:isolate}}"
        ),
    ];
    for user in [
        serde_json::json!({}),
        serde_json::json!({"text": {"hyphenate": true}}),
    ] {
        let css = defaults_css(&over_layer_0(user));
        for line in &expected {
            assert!(css.lines().any(|found| found == line), "{line}\n{css}");
        }
    }
}

/// D64, C103: where some text can be justified, headings and the contents
/// take the alignment of the nearest container aligned left, centre or
/// right, else the start, by one rule that weighs nothing, so a heading
/// style's own `align` wins (C110). A design that justifies nothing writes
/// neither the rule nor the containers' property.
#[test]
fn headings_and_the_contents_are_never_justified() {
    let rule = concat!(
        ":where([data-writer-document]) :where(h1,h2,h3,h4,h5,h6,nav.toc)",
        "{text-align:var(--_heading-align,start)}",
    );
    let has = |css: &str, line: &str| css.lines().any(|found| found == line);
    let ragged = over_layer_0(serde_json::json!({}));
    assert!(!has(&defaults_css(&ragged), rule));
    let justified = over_layer_0(serde_json::json!({
        "text": {"justify": true}
    }));
    assert!(has(&defaults_css(&justified), rule));
    assert!(!layout(&justified).contains("h1"));
    assert_eq!(specificity(selectors(rule)[0]), (0, 0, 0));
    // A style aligned `justify` can justify some text as well.
    let one_style = over_layer_0(serde_json::json!({
        "styles": {"Wide": {"align": "justify"}}
    }));
    assert!(has(&defaults_css(&one_style), rule));

    let containers = serde_json::json!({
        "Centred": {"align": "center"},
        "Raised": {"align": "right"},
        "Plain": {"align": "left"},
        "Wide": {"align": "justify"},
        "Spaced": {"space_before": "6pt"},
        "Block Text": {"align": "center"},
        "Definition": {"align": "right"},
    });
    let both = design(serde_json::json!({
        "text": {"justify": true}, "styles": containers,
    }));
    let styles = styles_css(&both);
    for line in [
        "[data-style=\"Centred\"]{text-align:center;--_heading-align:center}",
        "[data-style=\"Raised\"]{text-align:end;--_heading-align:end}",
        "[data-style=\"Plain\"]{text-align:start;--_heading-align:start}",
        "[data-style=\"Wide\"]{text-align:justify}",
        "[data-style=\"Spaced\"]{margin-top:6pt}",
    ] {
        assert!(has(&styles, line), "{line}\n{styles}");
    }
    let vocabulary = vocabulary_css(&both);
    let scope = ":where([data-writer-document])";
    for line in [
        format!(
            "{scope} blockquote{{text-align:center;--_heading-align:center}}"
        ),
        format!("{scope} dd{{text-align:end;--_heading-align:end}}"),
    ] {
        assert!(has(&vocabulary, &line), "{line}\n{vocabulary}");
    }
    // Without `Wide`, nothing is justified.
    let mut ragged = containers.clone();
    ragged.as_object_mut().unwrap().remove("Wide");
    let start = design(serde_json::json!({
        "text": {"justify": false}, "styles": ragged,
    }));
    let css = styles_css(&start) + &vocabulary_css(&start);
    assert!(!css.contains("--_heading-align"), "{css}");
    let centred = "[data-style=\"Centred\"]{text-align:center}";
    assert!(has(&css, centred), "{css}");
}

/// C106: a caption or a term that opens a quote's first block gives way to
/// the quote's own space, as the quote's first block does.
#[test]
fn a_caption_or_a_term_that_opens_a_quote_gives_way() {
    let css = defaults_css(&over_layer_0(serde_json::json!({})));
    let scope = ":where([data-writer-document])";
    let line = format!(
        "{scope} blockquote>{FIRST}>:is(figcaption,dt):first-child\
         {{margin-top:0}}"
    );
    assert!(css.lines().any(|found| found == line), "{css}");
}

/// D54, C87: superscripts and subscripts are 0.65 of the text they sit in,
/// raised 0.25 em or lowered 0.15 em of it, each rounded to 0.5 pt (a
/// 22nd of the 11 pt root), with no line grown; a registered property
/// carries the size of the text around them. A key the user sets moves
/// its rule after the theme, and a new text size the em ones.
#[test]
fn scripts_take_their_texts_size_rounded_to_half_points() {
    let scope = ":where([data-writer-document])";
    let base = "var(--_script-base) + 0.001pt";
    let builtin = defaults_css(&over_layer_0(serde_json::json!({})));
    for line in [
        "@property --_script-base{syntax:\"<length>\";inherits:true;\
         initial-value:0px}"
            .to_string(),
        format!("{scope} *{{--_script-base:1em}}"),
        format!("{scope} :is(sup,sub){{--_script-base:inherit;line-height:0}}"),
        format!(
            "{scope} :is(sup,sub){{font-size:round(calc(0.65 * {base}),\
             calc(1rem/22))}}"
        ),
        format!(
            "{scope} sup{{vertical-align:round(calc(0.25 * {base}),\
             calc(1rem/22))}}"
        ),
        format!(
            "{scope} sub{{vertical-align:calc(-1 * \
             round(calc(0.15 * {base}),calc(1rem/22)))}}"
        ),
    ] {
        assert!(
            builtin.lines().any(|found| found == line),
            "{line}\n{builtin}"
        );
    }
    let scripts = |css: &str| -> Vec<String> {
        css.lines()
            .filter(|line| {
                [" :is(sup,sub){", " sup{", " sub{"]
                    .iter()
                    .any(|head| line.contains(head))
            })
            .map(String::from)
            .collect()
    };
    let layer0 = layout(&over_layer_0(serde_json::json!({})));
    assert_eq!(scripts(&layer0), Vec::<String>::new());
    // A length is fixed: 3 pt of the 12 pt root.
    let user = over_layer_0(serde_json::json!({
        "text": {"size": "12pt", "superscript_raise": "3pt"}
    }));
    let builtin = defaults_css(&user);
    assert!(builtin.contains("@property --_script-base{"));
    assert!(!builtin.contains("sup{vertical-align"), "{builtin}");
    assert_eq!(
        scripts(&layout(&user)),
        [
            format!(
                "{scope} :is(sup,sub){{font-size:round(calc(0.65 * {base}),\
                 calc(1rem/24))}}"
            ),
            format!("{scope} sup{{vertical-align:0.25rem}}"),
            format!(
                "{scope} sub{{vertical-align:calc(-1 * \
                 round(calc(0.15 * {base}),calc(1rem/24)))}}"
            ),
        ]
    );
}

/// The elements of `html` that `selector` matches, in document order, each
/// as its tag and its id, else its classes.
fn matched(html: &str, selector: &scraper::Selector) -> Vec<String> {
    scraper::Html::parse_document(html)
        .select(selector)
        .map(|element| {
            let element = element.value();
            match element.id() {
                Some(id) => format!("{}#{id}", element.name()),
                None => std::iter::once(element.name())
                    .chain(element.classes())
                    .collect::<Vec<_>>()
                    .join("."),
            }
        })
        .collect()
}

/// T119: the block after a forced break, or after a div that ends with
/// one, its first blocks two levels down (a table's or a listing's caption
/// and a definition list's term among them) and each column's first block
/// start the page without space before, as in the PDF; a display
/// equation's inner math keeps its margin, and blocks without a break
/// before them keep theirs, after a `.no-print` div that ends with a break
/// too (hidden in print, it forces none). The rule's `:is()` and `:has()`
/// count as `.page-break:last-child`, (0,2,0) (Selectors 4), and
/// `:not(.no-print)` adds a class, (0,3,0); every rule that gives a block a
/// top margin stays below (0,2,0), the layout's `spaced`, a caption's and a
/// term's space before included.
#[test]
fn a_forced_break_drops_the_space_before_the_next_block() {
    let rules = theme_css::rules(&theme_css::css());
    let forced = rules
        .iter()
        .filter(|rule| rule.context == "@media print")
        .find(|rule| rule.declarations.contains_key("margin-top"))
        .expect("the forced-break rule");
    assert_eq!(forced.declarations["margin-top"], "0");
    let selector = scraper::Selector::parse(&forced.selector).unwrap();
    let html = page(concat!(
        "PA\n\nPB\n\n::: pagebreak\n:::\n\n# HA\n\n",
        "::: box\nPC\n\n::: pagebreak\n:::\n:::\n\n## HB\n\n",
        "::: pagebreak\n:::\n\n$$x$$\n\n",
        "::: pagebreak\n:::\n\n:::: columns\n::: column\n## HC\n\nPD\n:::\n\n",
        "::: column\n## HD\n:::\n::::\n\n",
        "::: pagebreak\n:::\n\n:::: box\n::: center\n### HE\n\nPE\n:::\n::::\n",
        "\n::: pagebreak\n:::\n\nTable: TC {#tbl-x}\n\n",
        "| A | B |\n|---|---|\n| 1 | 2 |\n\n",
        "::: pagebreak\n:::\n\n```text {#lst-x caption=\"LC\"}\nCODE\n```\n\n",
        "::: pagebreak\n:::\n\nTerm\n: Definition\n\n",
        ":::: no-print\nPX\n\n::: pagebreak\n:::\n::::\n\n## HX\n",
    ));
    assert_eq!(
        matched(&html, &selector),
        [
            "h1#ha", "h2#hb", "div.equation", "div.columns", "div.column",
            "h2#hc", "h2#hd", "div.box", "div.center", "h3#he", "figure#tbl-x",
            "figcaption", "figure#lst-x", "figcaption", "dl", "dt",
        ]
    );
    let prefix =
        ":is(.page-break, :has(> .page-break:last-child)):not(.no-print)";
    for complex in theme_css::complex_selectors(&forced.selector) {
        assert!(complex.starts_with(prefix), "{complex}");
    }
    let floor = specificity(".page-break:last-child");
    assert_eq!(floor, (0, 2, 0));
    let spaced = layout(&over_layer_0(serde_json::json!({"styles": {
        "spaced": {"space_before": "30pt", "space_after": "30pt"},
        "Table Caption": {"space_before": "12pt"},
        "Caption": {"space_before": "12pt"},
        "Definition Term": {"space_before": "12pt"},
    }})));
    let comments = regex::Regex::new(r"(?s)/\*.*?\*/").unwrap();
    let layout_rules = theme_css::rules(&comments.replace_all(&spaced, ""));
    let top = |rule: &theme_css::Rule| {
        let longhand = ["margin-top", "margin-block-start"]
            .map(|name| rule.declarations.get(name).map(String::as_str));
        let shorthand = ["margin-block", "margin"].map(|name| {
            rule.declarations
                .get(name)
                .and_then(|value| value.split_whitespace().next())
        });
        longhand.into_iter().chain(shorthand).flatten().any(|v| v != "0")
    };
    let mut checked = Vec::new();
    for rule in rules.iter().chain(&layout_rules).filter(|rule| top(rule)) {
        for complex in theme_css::complex_selectors(&rule.selector) {
            // The element list spares the equation's math. A rule for a
            // block after a sibling (`+`: cell outputs, list items, a note's
            // blocks) spaces it from that sibling, not from a break.
            if complex == ".equation > .math.display" || complex.contains('+') {
                continue;
            }
            assert!(specificity(complex) < floor, "{complex}");
            checked.push(complex);
        }
    }
    let scope = ":where([data-writer-document])";
    for expected in [
        format!("{scope} h1:where(:not(.title))"),
        format!("{scope} figure.figure"),
        format!("{scope} .callout"),
        format!("{scope} figcaption"),
        format!("{scope} .kind-table>figcaption"),
        format!("{scope} dt"),
        "[data-style=\"spaced\"]".to_string(),
    ] {
        assert!(checked.contains(&expected.as_str()), "{expected}");
    }
}
