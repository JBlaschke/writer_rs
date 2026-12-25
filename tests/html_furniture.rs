//! Screen furniture, print margin boxes, fixed copies and safe helper input.

use std::fs;
use std::path::Path;

use writer::assets::emit::OutputMode;
use writer::assets::natural_size::Sizing;
use writer::assets::registry::AssetRegistry;
use writer::config::Config;
use writer::design::Design;
use writer::html::design::{FurnitureSlot, FurnitureVariant, background_css};
use writer::html::styles::Targets;
use writer::html::{self, BuildInfo, RenderInput, RenderedDocument};
use writer::pipeline::{self, BuildOptions, Prepared};

/// [`html::design::furniture_css`] with the default configuration.
fn furniture_css(
    design: &Design, targets: &mut Targets<'_>,
) -> writer::Result<String> {
    let config = Config::default();
    let sizing = Sizing::new(&config, design);
    html::design::furniture_css(design, &sizing, targets)
}

/// [`html::design::furniture_html`] with the default configuration.
fn furniture_html(
    design: &Design, slot: FurnitureSlot, variant: FurnitureVariant,
    targets: &mut Targets<'_>,
) -> writer::Result<String> {
    let config = Config::default();
    let sizing = Sizing::new(&config, design);
    html::design::furniture_html(design, &sizing, slot, variant, targets)
}

fn render(
    prepared: &Prepared, opts: &BuildOptions,
) -> writer::Result<RenderedDocument> {
    let theme = pipeline::resolve_theme(prepared, opts)?;
    html::render(RenderInput {
        document: &prepared.document,
        assets: &mut prepared.assets.clone(),
        theme: &theme,
        config: &prepared.config,
        design: &prepared.design,
        output: OutputMode::Standalone,
        build: BuildInfo::build(true),
        math: &mut html::emit::KatexOnly::default(),
    })
}

fn stable_assets(text: &str) -> String {
    regex::Regex::new(r"asset:[0-9a-f]{12}")
        .unwrap()
        .replace_all(text, "asset:LOGO")
        .into_owned()
}

fn letter() -> (BuildOptions, Prepared) {
    let opts = BuildOptions::new(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/design/letter/letter.md"),
    );
    let prepared = pipeline::prepare(&opts).unwrap();
    (opts, prepared)
}

#[test]
fn the_letter_has_screen_furniture_and_distinct_print_headers() {
    let (opts, prepared) = letter();
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let header = furniture_html(
        &prepared.design,
        FurnitureSlot::Header,
        FurnitureVariant::First,
        &mut targets,
    )
    .unwrap();
    let footer = furniture_html(
        &prepared.design,
        FurnitureSlot::Footer,
        FurnitureVariant::First,
        &mut targets,
    )
    .unwrap();
    let css = furniture_css(&prepared.design, &mut targets).unwrap();
    insta::assert_snapshot!("letter_screen_header", stable_assets(&header));
    insta::assert_snapshot!("letter_screen_footer", stable_assets(&footer));
    insta::assert_snapshot!("letter_print_furniture", stable_assets(&css));
    assert!(header.contains("w-furniture w-header w-header-first"));
    assert!(header.contains("width:141.732pt;margin-bottom:10.205pt"));
    assert!(css.contains(
        "@page :first{@top-center{content:\"Generative Biology Institute\""
    ));
    // The logo's height plus the paragraph spacing that separates the line.
    assert!(css.contains("padding-top:151.937pt"));
    assert!(css.contains("@page{@top-center{content:\"EIT Oxford | Generative Biology Institute\""));
    assert!(css.contains("border-top:0.709pt solid #a96d4b"));
    assert!(css.contains(
        "@bottom-right{content:\"+44 1865 649525\\A oxford@eit.org\""
    ));
    assert!(css.contains("@bottom-center{content:none}"));
    // Both footer boxes end 10 mm plus Chrome's shift from the edge and are
    // as tall as the four-line column, so the right column's first line is
    // beside the left one's (C59).
    assert!(css.contains(
        "margin-top:36.266pt;margin-bottom:27.816pt;\
         border-top:0.709pt solid #a96d4b;padding-top:1.427pt;\
         padding-bottom:20.25pt}"
    ));
    let output = render(&prepared, &opts).unwrap();
    let header = output.html.find("w-header-first").unwrap();
    let main = output.html.find("<main").unwrap();
    // The letter's own footer stays on screen (D40 removes only layer 0's).
    let footer = output.html.find("w-footer-first").unwrap();
    assert!(header < main && main < footer);
    assert!(!output.html.contains("asset:"));
    assert!(
        !output
            .html
            .contains(prepared.document.source.base_dir.to_str().unwrap())
    );
}

fn project(
    design: serde_json::Value,
) -> (tempfile::TempDir, BuildOptions, Prepared) {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("document.md"), "# Letter\n\nBody.\n").unwrap();
    fs::write(
        root.path().join("writer.toml"),
        toml::to_string(&serde_json::json!({
            "design": design,
        }))
        .unwrap(),
    )
    .unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    (root, opts, prepared)
}

#[test]
fn a_single_screen_column_spans_the_full_furniture_width() {
    let (_root, _opts, prepared) = project(serde_json::json!({
        "page": {"header": {"lines": ["Centered header"], "align": "center"}},
    }));
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let header = furniture_html(
        &prepared.design,
        FurnitureSlot::Header,
        FurnitureVariant::First,
        &mut targets,
    )
    .unwrap();
    let css = furniture_css(&prepared.design, &mut targets).unwrap();
    let selector = ".w-furniture>.w-furniture-lines:only-of-type";
    assert!(css.contains(&format!("{selector}{{grid-column:1/-1}}")));
    let markup = scraper::Html::parse_fragment(&header);
    let matched = scraper::Selector::parse(selector).unwrap();
    assert_eq!(markup.select(&matched).count(), 1);
    assert!(!header.contains("w-furniture-right"));
}

#[test]
fn screen_lines_beside_a_right_column_stay_flush_left() {
    let (_root, _opts, prepared) = project(serde_json::json!({
        "page": {"header": {
            "lines": ["Left one", "Left two"], "right_lines": ["Right"],
            "align": "center",
        }},
    }));
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let header = furniture_html(
        &prepared.design,
        FurnitureSlot::Header,
        FurnitureVariant::First,
        &mut targets,
    )
    .unwrap();
    let css = furniture_css(&prepared.design, &mut targets).unwrap();
    // The PDF and Word set `lines` flush left whenever `right_lines` is
    // set, whatever `align` says (design.md §9.1); the screen grid's left
    // column follows them, and the right column stays right-aligned.
    let rule = ".w-furniture-lines:has(~.w-furniture-right){text-align:left}";
    assert!(css.contains(rule));
    assert!(header.contains("data-align=\"center\""));
    let left = header.find("class=\"w-furniture-lines\"").unwrap();
    let right =
        header.find("class=\"w-furniture-lines w-furniture-right\"").unwrap();
    assert!(left < right);
    assert!(css.contains(".w-furniture-right{grid-column:2;text-align:right}"));
    // The sides are the page's in a right-to-left page too, and the lines
    // run in its direction (D62, C83).
    assert!(css.contains(
        ".w-furniture{display:grid;grid-template-columns:1fr auto;gap:0 1em;\
         direction:ltr}\n[dir=rtl] .w-furniture>*{direction:rtl}\n"
    ));
}

#[test]
fn image_only_svg_margin_boxes_reserve_the_logo_width_and_aspect_ratio() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("document.md"), "Body.\n").unwrap();
    fs::write(
        root.path().join("logo.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 20"><rect width="200" height="20"/></svg>"#,
    ).unwrap();
    fs::write(
        root.path().join("writer.toml"),
        concat!(
            "[design.page.header]\n",
            "image = { src = 'logo.svg', width = '20mm' }\n",
        ),
    )
    .unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let mut registry = AssetRegistry::new();
    let css = furniture_css(
        &prepared.design,
        &mut Targets::Placeholders(&mut registry),
    )
    .unwrap();
    assert!(css.contains("content:\"\""));
    assert!(css.contains("min-width:56.693pt"));
    // The logo's 5.669pt: without lines below it there is no gap, as in
    // the PDF.
    assert!(css.contains("padding-top:5.669pt"));
    assert!(css.contains("/56.693pt auto"));
    let output = render(&prepared, &opts).unwrap();
    assert!(output.html.contains("data:image/svg+xml"));
    assert!(!output.html.contains("asset:"));
}

#[test]
fn an_svg_logo_sized_by_its_content_scales_on_screen_and_paper() {
    // No viewBox, width or height: a browser would give the logo no ratio
    // and crop it to its width, so the image and its margin box background
    // both take the view the PDF draws it in, and its ratio or height, which
    // WebKit does not take from the view.
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("document.md"), "Body.\n").unwrap();
    fs::write(
        root.path().join("logo.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="200" height="20"/></svg>"#,
    ).unwrap();
    fs::write(
        root.path().join("writer.toml"),
        concat!(
            "[design.page.header]\n",
            "image = { src = 'logo.svg', width = '20mm' }\n",
            "lines = ['Line']\n",
        ),
    )
    .unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let header = furniture_html(
        &prepared.design,
        FurnitureSlot::Header,
        FurnitureVariant::Rest,
        &mut targets,
    )
    .unwrap();
    let view = "#svgView(viewBox(0,0,200,20))";
    assert!(header.contains(&format!("{view}\" alt")), "{header}");
    let style = "style=\"width:56.693pt;aspect-ratio:200/20;";
    assert!(header.contains(style), "{header}");
    let css = furniture_css(&prepared.design, &mut targets).unwrap();
    assert!(css.contains(&format!("{view}\") no-repeat")), "{css}");
    assert!(css.contains("/56.693pt 5.669pt"), "{css}");
    // The placeholder resolves before its view, inside the quotes.
    let output = render(&prepared, &opts).unwrap();
    assert!(output.html.contains(&format!("{view}\")")), "no view");
    assert!(!output.html.contains("asset:"));
    // As a page background it fills the page, where its view fits and
    // aligns the drawing as the PDF does: WebKit gives the image no ratio
    // from the view, and takes a lone `width` or `height` for its size.
    for (fit, align, aspect) in [
        ("contain", "center", "xMidYMid%20meet"),
        ("contain", "top left", "xMinYMin%20meet"),
        ("cover", "center", "xMidYMid%20slice"),
        ("cover", "bottom right", "xMaxYMax%20slice"),
        ("stretch", "top left", "none"),
    ] {
        let page = format!(
            "[design.page.background]\nimage = {{ src = 'logo.svg', fit = '{fit}', align = '{align}' }}\n"
        );
        fs::write(root.path().join("writer.toml"), page).unwrap();
        let prepared = pipeline::prepare(&opts).unwrap();
        let mut registry = AssetRegistry::new();
        let sizing = Sizing::new(&prepared.config, &prepared.design);
        let css = background_css(
            &prepared.design,
            &sizing,
            &mut Targets::Placeholders(&mut registry),
        )
        .unwrap();
        let view = "#svgView(viewBox(0,0,200,20);preserveAspectRatio";
        let view = format!("{view}({aspect}))\") ");
        assert!(css.contains(&view), "{fit} {align}: {css}");
        assert!(css.contains("/100% 100%;"), "{fit} {align}: {css}");
    }
}

#[test]
fn image_gap_is_the_screen_margin_and_grows_the_print_padding() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("document.md"), "Body.\n").unwrap();
    fs::write(
        root.path().join("logo.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 20"><rect width="200" height="20"/></svg>"#,
    ).unwrap();
    for (design, margin, padding) in [
        // An unset gap is the design's paragraph spacing, here the built-in
        // 1.15em of 11pt (T108).
        (
            "[design.page.header]\nimage = { src = 'logo.svg', width = '20mm' }\nlines = ['Line']\n",
            "margin-bottom:12.65pt",
            "padding-top:18.319pt",
        ),
        // A declared paragraph spacing fills the gap in.
        (
            "[design.text]\nparagraph_spacing = '6pt'\n[design.page.header]\nimage = { src = 'logo.svg', width = '20mm' }\nlines = ['Line']\n",
            "margin-bottom:6pt",
            "padding-top:11.669pt",
        ),
        // An explicit gap wins.
        (
            "[design.text]\nparagraph_spacing = '6pt'\n[design.page.header]\nimage = { src = 'logo.svg', width = '20mm', gap = '3mm' }\nlines = ['Line']\n",
            "margin-bottom:8.504pt",
            "padding-top:14.173pt",
        ),
    ] {
        fs::write(root.path().join("writer.toml"), design).unwrap();
        let opts = BuildOptions::new(root.path().join("document.md"));
        let prepared = pipeline::prepare(&opts).unwrap();
        let mut registry = AssetRegistry::new();
        let mut targets = Targets::Placeholders(&mut registry);
        let header = furniture_html(
            &prepared.design,
            FurnitureSlot::Header,
            FurnitureVariant::First,
            &mut targets,
        )
        .unwrap();
        let css = furniture_css(&prepared.design, &mut targets).unwrap();
        assert!(header.contains(margin), "{design}\n{header}");
        assert!(css.contains(padding), "{design}\n{css}");
    }
}

#[test]
fn furniture_text_is_escaped_and_page_placeholders_use_css_counters() {
    let (_root, opts, prepared) = project(serde_json::json!({
        "page": {"footer": {"lines": [
            "Page {page} of {pages}", "<b>literal</b> {other} \"quote\"",
            "</style><script id=furniture-injected>bad()</script>",
        ]}},
    }));
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let css = furniture_css(&prepared.design, &mut targets).unwrap();
    assert!(
        css.contains("content:\"Page \" counter(page) \" of \" counter(pages)")
    );
    let output = render(&prepared, &opts).unwrap();
    assert!(output.html.contains("Page 1 of 1"));
    assert!(output.html.contains("&lt;b&gt;literal&lt;/b&gt; {other}"));
    let dom = scraper::Html::parse_document(&output.html);
    let selector =
        scraper::Selector::parse(".w-furniture b, #furniture-injected")
            .unwrap();
    assert!(dom.select(&selector).next().is_none());
}

/// The page counter the default theme's print sheet had before the
/// built-in page number replaced it, as a child theme may have copied it.
const OLD_COUNTER: &str = "\
@page { @bottom-center { content: counter(page); font: 9pt system-ui; } }
@page :first { @bottom-center { content: none; } }
";

/// Uses a child theme of the default one with `OLD_COUNTER` as its entry.
fn old_counter_theme(root: &Path, prepared: &mut Prepared) {
    fs::create_dir_all(root.join("theme/styles")).unwrap();
    fs::write(
        root.join("theme/theme.toml"),
        "name = 'old-counter'\nextends = 'default'\n\
         [styles]\nentries = ['styles/counter.css']\n",
    )
    .unwrap();
    fs::write(root.join("theme/styles/counter.css"), OLD_COUNTER).unwrap();
    prepared.config.html.theme =
        root.join("theme").to_string_lossy().into_owned();
}

#[test]
fn an_empty_footer_removes_every_page_number() {
    let (root, opts, mut prepared) =
        project(serde_json::json!({"page":{"footer":{}}}));
    let mut registry = AssetRegistry::new();
    let css = furniture_css(
        &prepared.design,
        &mut Targets::Placeholders(&mut registry),
    )
    .unwrap();
    assert!(css.contains("@page{@bottom-left{content:none}@bottom-center{content:none}@bottom-right{content:none}}"));
    assert!(!css.contains("counter(page)"));
    let output = render(&prepared, &opts).unwrap();
    assert!(!output.html.contains("class=\"w-furniture"));
    assert!(!output.theme_css.contains("counter(page)"));
    // A child theme's own page number goes too: the user's empty footer
    // follows the theme's entries.
    old_counter_theme(root.path(), &mut prepared);
    let output = render(&prepared, &opts).unwrap();
    let original = output.theme_css.find("content: counter(page)").unwrap();
    let override_number =
        output.theme_css.rfind("@bottom-center{content:none}").unwrap();
    assert!(override_number > original);
    assert!(!output.theme_css.contains("content:counter(page)"));
}

/// Layer 0's page number (D6) prints on every page, page 1 included, from
/// the design's defaults before the theme (R13 D16); the screen has none
/// (D40), and a child theme that kept the old counter keeps it.
#[test]
fn the_built_in_page_number_prints_and_the_screen_has_none() {
    let (root, opts, mut prepared) = project(serde_json::json!({}));
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    for variant in [FurnitureVariant::First, FurnitureVariant::Rest] {
        let footer = furniture_html(
            &prepared.design,
            FurnitureSlot::Footer,
            variant,
            &mut targets,
        )
        .unwrap();
        assert_eq!(footer, "");
    }
    let output = render(&prepared, &opts).unwrap();
    assert!(!output.html.contains("w-furniture"), "{}", output.html);
    let css = &output.theme_css;
    assert!(!css.contains(".w-furniture{display:grid"));
    let defaults = css.find("/* design: defaults */").unwrap();
    let theme = css.find("/* @default/styles/theme.css */").unwrap();
    let layout = css.find("/* design: layout */").unwrap();
    // The number sits 12.5 mm plus Chrome's shift from the bottom edge, in
    // the Footer style's 8.5pt Libertinus Serif at the body's 1.6 (C59,
    // C63), with 1pt to spare above its line, and kerns and joins as the
    // text does though `font` resets both (C84).
    let number = "@bottom-center{content:counter(page);white-space:pre-line;\
        font:400 8.5pt/1.6 \"Libertinus Serif\",system-ui,sans-serif;\
        font-kerning:inherit;font-variant-ligatures:inherit;\
        color:#5c626d;text-align:center;vertical-align:bottom;\
        margin-top:19.432pt;margin-bottom:36.834pt}";
    for page in ["@page{", "@page :first{"] {
        let rule = format!("{page}{number}");
        let at = css.find(&rule).unwrap_or_else(|| panic!("{rule}\n{css}"));
        assert!(defaults < at && at < theme);
    }
    assert!(!css[layout..].contains("counter(page)"));
    // A child theme's copy of the old counter follows the built-in one and
    // wins over it.
    old_counter_theme(root.path(), &mut prepared);
    let output = render(&prepared, &opts).unwrap();
    let css = &output.theme_css;
    let builtin = css.find(&format!("@page{{{number}")).unwrap();
    let theirs = css.find(OLD_COUNTER).unwrap();
    assert!(builtin < theirs);
}

/// A header and a footer with rules, in the PDF's geometry (C59): the
/// header's line box 12 mm from the top less Chrome's 2.166pt shift at
/// 11pt and 1.6, its rule 0.3 em below the lines; the footer's rule
/// centred on the furniture's edge at half the 10 mm margin.
#[test]
fn margin_boxes_take_the_pdfs_offsets_and_rule_spaces() {
    let (_root, _opts, prepared) = project(serde_json::json!({
        "page": {
            "margin": {"bottom": "10mm"}, "header_offset": "12mm",
            "header": {"lines": ["Header"], "rule": {
                "position": "below", "width": "1pt",
            }},
            "footer": {"lines": ["Footer {page}"], "rule": {
                "position": "below", "width": "0.5pt",
            }},
        },
    }));
    let mut registry = AssetRegistry::new();
    let css = furniture_css(
        &prepared.design,
        &mut Targets::Placeholders(&mut registry),
    )
    .unwrap();
    // 0.3 em + 2.166pt − 0.5pt, less the 1pt kept free inside the box;
    // the box ends at the rule's outer edge, 70.866pt − 31.85pt − 23.566pt
    // from the bottom of the margin.
    let header = "margin-top:31.85pt;margin-bottom:15.45pt;\
        border-bottom:1pt solid";
    assert!(css.contains(header), "{css}");
    assert!(css.contains("padding-bottom:3.966pt}"), "{css}");
    // The rule's centre at 5 mm, 0.3 em + 1.401pt − 0.25pt below the line.
    // The footer needs more than the 10 mm margin, so its far margin is
    // negative and it reaches over the body, as in the PDF (exception 37).
    let footer = "margin-top:-4.378pt;margin-bottom:13.923pt;\
        border-bottom:0.5pt solid";
    assert!(css.contains(footer), "{css}");
    assert!(css.contains("padding-bottom:3.701pt}"), "{css}");
}

/// The page takes the background colour in print, margins included, and
/// prints it whatever the reader's browser does with backgrounds (C60).
#[test]
fn the_background_colour_fills_the_printed_page() {
    let page = "@page{background-color:var(--w-bg)}\n\
        @media print{html{print-color-adjust:exact;\
        -webkit-print-color-adjust:exact}}\n";
    let (_root, opts, prepared) = project(serde_json::json!({
        "colors": {"background": "#fffef8"},
    }));
    let output = render(&prepared, &opts).unwrap();
    let css = &output.theme_css;
    let at = css.find(page).unwrap();
    assert!(at < css.find("/* @default/styles/theme.css */").unwrap());
    assert!(css.contains("--w-bg:#fffef8"));
    let design = writer::design::Design {
        declared: true,
        ..writer::design::Design::default()
    };
    assert!(!writer::html::design::defaults_css(&design).contains("@page{"));
}

#[test]
fn fixed_mode_has_a_hidden_screen_copy_and_repeated_print_copy() {
    let (_root, opts, prepared) = project(serde_json::json!({
        "page": {
            "print": "fixed", "header_offset": "17mm", "footer_offset":"10mm",
            "header": {"first":{"lines":["First"]}, "rest":{"lines":["Rest"]}},
            "footer": {"lines": [
                {"text":"Legal", "weight":"bold"}, "Page {page}",
            ]},
        },
    }));
    let output = render(&prepared, &opts).unwrap();
    assert!(output.html.contains("w-header-first"));
    assert!(output.html.contains("w-header-rest\" data-print-copy"));
    assert!(output.html.contains("font-weight:700"));
    assert!(output.theme_css.contains("position:fixed;left:0;right:0"));
    assert!(output.theme_css.contains(".w-header-rest{top:48.189pt}"));
    assert!(output.theme_css.contains(".w-footer-rest{bottom:28.346pt}"));
    assert!(!output.theme_css.contains("content:\"First\""));
    assert!(output.html.contains("Page 1"));
    insta::assert_snapshot!(
        "fixed_furniture_css",
        output.theme_css.split("/* design: layout */").nth(1).unwrap()
    );
}

/// The built-in page number has no screen markup to copy, so it prints
/// as margin boxes in fixed mode too, before the theme, while the user's
/// header prints as a fixed copy.
#[test]
fn fixed_mode_prints_the_built_in_number_in_margin_boxes() {
    let (_root, opts, prepared) = project(serde_json::json!({
        "page": {"print": "fixed", "header": {"lines": ["Header"]}},
    }));
    let output = render(&prepared, &opts).unwrap();
    assert!(output.html.contains("w-header-rest\" data-print-copy"));
    assert!(!output.html.contains("class=\"w-furniture w-footer"));
    let css = &output.theme_css;
    let theme = css.find("/* @default/styles/theme.css */").unwrap();
    let number = css.find("@page{@bottom-center{content:counter(page);");
    assert!(number.unwrap() < theme, "{css}");
    let layout = &css[css.find("/* design: layout */").unwrap()..];
    assert!(layout.contains(".w-header-rest{top:35.433pt}"), "{layout}");
    assert!(layout.contains("@page{@top-left{content:none}"), "{layout}");
    assert!(!layout.contains("@bottom-"), "{layout}");
}

/// An empty `rest` only removes a variant of layer 0's footer: what is left
/// is still the built-in number, so the screen has none (D40) and page 1
/// prints it as a margin box in either print mode, after the theme, as the
/// user's trim.
#[test]
fn a_trimmed_built_in_footer_stays_off_screen_in_either_print_mode() {
    let number = "@page :first{@bottom-center{content:counter(page);";
    let cleared = "@page{@bottom-left{content:none}@bottom-center\
        {content:none}@bottom-right{content:none}}";
    for print in ["margin-boxes", "fixed"] {
        let (_root, opts, prepared) = project(serde_json::json!({
            "page": {"print": print, "footer": {"rest": {}}},
        }));
        let output = render(&prepared, &opts).unwrap();
        assert!(!output.html.contains("w-furniture"), "{print}");
        let css = &output.theme_css;
        assert!(!css.contains(".w-furniture{display:grid"), "{print}");
        assert!(!css.contains(".w-footer-rest{"), "{print}");
        let layout = &css[css.find("/* design: layout */").unwrap()..];
        assert!(layout.contains(number), "{print}: {layout}");
        assert!(layout.contains(cleared), "{print}: {layout}");
    }
}

/// The screen furniture and fixed print's copy take the `Footer` style's
/// font and line height, as the margin boxes, the PDF and Word do (D39);
/// a style that sets neither leaves the body's to inherit.
#[test]
fn screen_and_fixed_furniture_take_the_slot_styles_font_and_pitch() {
    let footer = serde_json::json!({"lines": ["Page {page}"]});
    let (_root, opts, prepared) = project(serde_json::json!({
        "page": {"print": "fixed", "footer": footer},
        "styles": {"Footer": {"font": "mono", "line_height": 2.0}},
    }));
    let output = render(&prepared, &opts).unwrap();
    // The opening tag of the furniture `variant` names.
    let div = |html: &str, variant: &str| {
        let (_, div) = html.split_once(variant).unwrap();
        div[..div.find('>').unwrap() + 1].to_owned()
    };
    let style = "font-family:&quot;DejaVu Sans Mono&quot;,system-ui,\
        sans-serif;line-height:2\">";
    for variant in ["w-footer-first\"", "w-footer-rest\" data-print-copy"] {
        let div = div(&output.html, variant);
        assert!(div.ends_with(style), "{div}");
    }
    let (_root, opts, prepared) =
        project(serde_json::json!({"page": {"footer": footer}}));
    let output = render(&prepared, &opts).unwrap();
    let div = div(&output.html, "w-footer-first\"");
    assert!(!div.contains("font-family"), "{div}");
    assert!(!div.contains("line-height"), "{div}");
}

#[test]
fn bad_helper_arguments_are_actionable_template_errors() {
    for (slot, variant, expected) in [
        ("side", "first", "slot must be header or footer"),
        ("footer", "other", "variant must be first or rest"),
    ] {
        let (root, opts, mut prepared) = project(serde_json::json!({}));
        fs::create_dir_all(root.path().join("theme/templates")).unwrap();
        fs::write(
            root.path().join("theme/theme.toml"),
            "name='bad-helper'\nextends='default'\n",
        )
        .unwrap();
        fs::write(root.path().join("theme/templates/document.html"), format!(
            "{{{{ design_furniture('{slot}', '{variant}') }}}}<main data-writer-document></main>"
        )).unwrap();
        prepared.config.html.theme =
            root.path().join("theme").to_string_lossy().into_owned();
        let message = render(&prepared, &opts).err().unwrap().to_string();
        assert!(
            message.contains("design_furniture") && message.contains(expected),
            "{message}"
        );
    }
}

#[test]
fn an_undeclared_design_adds_no_furniture_markup_or_css() {
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let design = writer::design::Design::default();
    assert!(furniture_css(&design, &mut targets).unwrap().is_empty());
    for slot in [FurnitureSlot::Header, FurnitureSlot::Footer] {
        for variant in [FurnitureVariant::First, FurnitureVariant::Rest] {
            assert!(
                furniture_html(&design, slot, variant, &mut targets)
                    .unwrap()
                    .is_empty()
            );
        }
    }
    assert!(registry.is_empty());
}

#[cfg(all(feature = "browser-tests", unix))]
#[test]
fn chromium_prints_first_and_continuation_furniture_on_two_pages() {
    use std::time::Duration;
    use writer::pdf::devtools::{Page, find_chrome, readable_temp_dir};
    let Some(chrome) = find_chrome(None) else {
        assert!(
            std::env::var_os("WRITER_REQUIRE_CHROME").is_none(),
            "Chrome required"
        );
        eprintln!("skipping furniture print smoke: Chrome not installed");
        return;
    };
    let base = readable_temp_dir(&chrome)
        .expect("Chrome-readable temporary directory");
    let root = tempfile::tempdir_in(base).unwrap();
    let config = serde_json::json!({
        "design": {
            "text": {"size":"11pt"},
            "page": {
                "paper":"a4", "margin":"25mm", "header_offset":"5mm", "footer_offset":"5mm",
                "header": {
                    "first":{"image":{"src":"logo.png", "width":"5mm"}, "lines":["First page letterhead"]},
                    "rest":{"lines":["Continuation letterhead"]},
                },
                "footer":{"lines":["Legal footer", "Page {page} of {pages}"], "rule":true},
            },
        },
    });
    fs::write(
        root.path().join("writer.toml"),
        toml::to_string(&config).unwrap(),
    )
    .unwrap();
    fs::write(
        root.path().join("document.md"),
        "Page one.\n\n<p style=\"break-before:page\">Page two.</p>\n",
    )
    .unwrap();
    let logo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/design/letter/theme/assets/logo.png");
    fs::copy(logo, root.path().join("logo.png")).unwrap();
    let opts = BuildOptions::new(root.path().join("document.md"));
    let prepared = pipeline::prepare(&opts).unwrap();
    let output = render(&prepared, &opts).unwrap();
    let html_path = root.path().join("printed.html");
    fs::write(&html_path, output.html).unwrap();
    let mut page = Page::launch(&chrome, Duration::from_secs(60)).unwrap();
    page.set_timeout(Duration::from_secs(30));
    let url = html_path
        .to_string_lossy()
        .replace('%', "%25")
        .replace(' ', "%20")
        .replace('#', "%23");
    page.navigate(&format!("file://{url}")).unwrap();
    let ready = page.evaluate("Promise.all([document.fonts.ready, ...[...document.images].map(image => image.decode())]).then(() => true)").unwrap();
    assert_eq!(ready, true);
    let pdf = page.print_pdf().unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let pages = regex::Regex::new(r"/Type\s*/Page\b")
        .unwrap()
        .find_iter(&String::from_utf8_lossy(&pdf))
        .count();
    assert_eq!(pages, 2, "the fixture should print exactly two pages");
    let pdf_path = root.path().join("printed.pdf");
    fs::write(&pdf_path, &pdf).unwrap();
    #[cfg(target_os = "macos")]
    {
        let script = root.path().join("inspect.swift");
        fs::write(
            &script,
            r#"import Foundation
import PDFKit
let document = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1]))!
let pages = (0..<document.pageCount).map { document.page(at: $0)?.string ?? "" }
let data = try! JSONSerialization.data(withJSONObject: pages)
print(String(data: data, encoding: .utf8)!)
"#,
        )
        .unwrap();
        match std::process::Command::new("swift")
            .env("SWIFT_MODULECACHE_PATH", "/tmp/writer-swift-cache")
            .arg(&script)
            .arg(&pdf_path)
            .output()
        {
            Ok(output) => {
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let text: Vec<String> =
                    serde_json::from_slice(&output.stdout).unwrap();
                assert_eq!(text.len(), 2);
                assert!(
                    text[0].contains("First page letterhead"),
                    "{}",
                    text[0]
                );
                assert!(!text[0].contains("Continuation letterhead"));
                assert!(
                    text[1].contains("Continuation letterhead"),
                    "{}",
                    text[1]
                );
                assert!(!text[1].contains("First page letterhead"));
                for (index, page) in text.iter().enumerate() {
                    assert!(page.contains("Legal footer"));
                    assert!(
                        page.contains(&format!("Page {} of 2", index + 1)),
                        "{page}"
                    );
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                eprintln!("Swift unavailable; PDF content inspection skipped");
            }
            Err(error) => panic!("could not inspect printed PDF: {error}"),
        }
    }
}

#[test]
fn page_background_paints_the_first_sheet_and_prints_once_or_fixed() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("document.md"), "Body.\n").unwrap();
    fs::write(root.path().join("cover.jpg"), b"\xff\xd8\xff\xe0cover").unwrap();
    for (page, rules) in [
        (
            serde_json::json!({"background": {"image": "cover.jpg"}}),
            [
                "height:841.89pt;margin-bottom:-841.89pt;",
                "no-repeat center center/cover;",
                "@media print{body::before{position:absolute;top:0;left:0;width:100%;height:100%;margin:0}}",
            ],
        ),
        (
            serde_json::json!({
                "paper": "a5",
                "background": {
                    "image": {"src": "cover.jpg", "fit": "contain", "align": "top left"},
                    "pages": "all",
                },
            }),
            [
                "height:595.276pt;margin-bottom:-595.276pt;",
                "no-repeat left top/contain;",
                "@media print{body::before{position:fixed;",
            ],
        ),
        (
            serde_json::json!({
                "background": {
                    "image": {"src": "cover.jpg", "fit": "stretch", "align": "bottom"},
                },
            }),
            [
                "body::before{content:\"\";display:block;",
                "no-repeat center bottom/100% 100%;print-color-adjust:exact;-webkit-print-color-adjust:exact}",
                "position:absolute;",
            ],
        ),
    ] {
        fs::write(
            root.path().join("writer.toml"),
            toml::to_string(&serde_json::json!({"design": {"page": page}}))
                .unwrap(),
        )
        .unwrap();
        let opts = BuildOptions::new(root.path().join("document.md"));
        let prepared = pipeline::prepare(&opts).unwrap();
        let mut registry = AssetRegistry::new();
        let sizing = Sizing::new(&prepared.config, &prepared.design);
        let css = background_css(
            &prepared.design,
            &sizing,
            &mut Targets::Placeholders(&mut registry),
        )
        .unwrap();
        assert!(
            stable_assets(&css).contains("background:url(\"asset:LOGO\") "),
            "{css}"
        );
        for rule in rules {
            assert!(css.contains(rule), "{rule} missing from {css}");
        }
        assert!(!registry.is_empty());
        let output = render(&prepared, &opts).unwrap();
        assert!(output.html.contains("body::before{content:\"\""));
        assert!(output.html.contains("data:image/jpeg"));
        assert!(!output.html.contains("asset:"));
    }
    // Neither a design without a background nor an undeclared one adds CSS.
    let (_root, _opts, prepared) = project(serde_json::json!({
        "page": {"header": {"lines": ["Header"]}},
    }));
    let mut registry = AssetRegistry::new();
    let mut targets = Targets::Placeholders(&mut registry);
    let sizing = Sizing::new(&prepared.config, &prepared.design);
    let empty = background_css(&prepared.design, &sizing, &mut targets);
    assert!(empty.unwrap().is_empty());
    let mut design = writer::design::Design::default();
    design.page.background = Some(writer::design::Background {
        image: writer::design::BackgroundImage {
            path: root.path().join("cover.jpg"),
            fit: Default::default(),
            align: Default::default(),
        },
        pages: Default::default(),
    });
    let sizing = Sizing::new(&prepared.config, &design);
    let empty = background_css(&design, &sizing, &mut targets);
    assert!(empty.unwrap().is_empty());
    assert!(registry.is_empty());
}
