//! Code, math, callouts and notebook cells in HTML follow the design
//! (T113): layer 0's values, a user's keys, the mono font's faces only where
//! there is code (R13 D27) and image math in em of the text size.

use std::fs;
use std::path::Path;

use regex::Regex;
use writer::config::Target;
use writer::design::{Design, Layer, Origin, merge};
use writer::html::design::{defaults_css, layout_css, styles_css};
use writer::pipeline::{self, BuildOptions, WorldSlot};

const SCOPE: &str = ":where([data-writer-document]) ";

/// Layer 0's built-in rules, before the theme's entries.
fn builtin() -> String {
    let layer = writer::design::defaults::layer(writer::design::APPLIED);
    defaults_css(&merge(&[layer]).unwrap())
}

/// A design of one front matter layer, over nothing.
fn design(table: serde_json::Value) -> Design {
    merge(&[Layer {
        table: table.as_object().unwrap().clone(),
        base_dir: Path::new(env!("CARGO_MANIFEST_DIR")),
        origin: Origin::FrontMatter,
    }])
    .unwrap()
}

fn layout(design: &Design) -> String {
    let mut registry = writer::assets::registry::AssetRegistry::new();
    let mut targets =
        writer::html::styles::Targets::Placeholders(&mut registry);
    let config = writer::config::Config::default();
    let sizing = writer::assets::natural_size::Sizing::new(&config, design);
    layout_css(design, &sizing, &mut targets).unwrap()
}

/// The declarations of each scoped rule for `selector`, in order.
fn rules<'a>(css: &'a str, selector: &str) -> Vec<Vec<&'a str>> {
    let head = format!("{SCOPE}{selector}{{");
    css.lines()
        .filter_map(|line| line.strip_prefix(&head))
        .map(|rule| rule.trim_end_matches('}').split(';').collect())
        .collect()
}

/// The declarations of the scoped rule for `selector`, which must be one.
fn rule<'a>(css: &'a str, selector: &str) -> Vec<&'a str> {
    let mut found = rules(css, selector);
    assert_eq!(found.len(), 1, "{selector}: {found:?}");
    found.remove(0)
}

/// A standalone page of `document` under `config`.
fn page(document: &str, config: &str) -> String {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("document.md"), document).unwrap();
    fs::write(root.path().join("writer.toml"), config).unwrap();
    let out = root.path().join("document.html");
    let mut opts = BuildOptions::new(root.path().join("document.md"));
    opts.cli.out = Some(out.clone());
    let mut worlds = WorldSlot::new();
    let report = pipeline::build_targets(&opts, &[Target::Html], &mut worlds);
    assert!(report.prepared.is_ok(), "prepare failed");
    assert!(report.targets[0].written.is_ok(), "{:?}", report.diagnostics);
    fs::read_to_string(out).unwrap()
}

#[test]
fn layer_zeros_code_block_is_source_code_on_the_code_background() {
    let css = builtin();
    // Source Code at 9.5 pt, its padding 1em of that (C12), a tab four
    // columns (C25), the text colour on the code background (C17).
    assert_eq!(rule(&css, "pre>code"), ["display:block", "font:inherit"]);
    let mut pre: Vec<&str> = rules(&css, "pre").concat();
    pre.sort_unstable();
    assert_eq!(
        pre,
        [
            "background-color:var(--w-code-bg)",
            "border-radius:0.25rem",
            "color:var(--w-text)",
            "font-family:var(--w-font-mono)",
            "font-size:0.8636rem",
            "line-height:1.5",
            "padding-bottom:0.8636rem",
            "padding-inline-end:0.8636rem",
            "padding-inline-start:0.8636rem",
            "padding-top:0.8636rem",
            "tab-size:4",
            "text-align:start",
        ]
    );
    // A paragraph's space below, as in Word and the PDF.
    let spacing = format!(
        "{SCOPE}pre,{SCOPE}.cell,{SCOPE}.cell-prompt{{margin-block:0 1.15rem}}"
    );
    assert!(css.lines().any(|line| line == spacing), "{css}");
    // Code and math stay left to right in a right-to-left page, and code
    // never hyphenates (C83, D60).
    for line in [
        format!(
            "{SCOPE}pre,{SCOPE}code{{-webkit-hyphens:manual;hyphens:manual}}"
        ),
        format!(
            "{SCOPE}pre,{SCOPE}code,{SCOPE}.katex\
             {{direction:ltr;unicode-bidi:isolate}}"
        ),
    ] {
        assert!(css.lines().any(|found| found == line), "{line}");
    }
}

#[test]
fn layer_zeros_line_numbers_and_highlight_span_the_block() {
    let css = builtin();
    let numbers = rule(&css, "pre.numbered .line::before");
    assert!(numbers.contains(&"min-width:calc(var(--_line-digits,3)*1ch)"));
    assert!(numbers.contains(&"color:var(--w-muted)"));
    assert!(numbers.contains(&"user-select:none"));
    // The highlight bar reaches the block's edges through its padding.
    let bars: Vec<&str> = css
        .lines()
        .filter(|line| {
            line.starts_with(&format!("{SCOPE}pre .line.highlight{{"))
        })
        .collect();
    assert_eq!(
        bars,
        [
            format!(
                "{SCOPE}pre .line.highlight{{\
                 background-color:var(--w-code-highlight)}}"
            ),
            format!(
                "{SCOPE}pre .line.highlight{{\
                 margin-inline-end:-0.8636rem;padding-inline-end:0.8636rem;\
                 margin-inline-start:-0.8636rem;\
                 padding-inline-start:0.8636rem}}"
            ),
        ]
    );
}

#[test]
fn layer_zeros_inline_code_prompt_and_equation() {
    let css = builtin();
    // Verbatim Char at 10 pt; the prompt is Cell Prompt, muted mono (D29).
    assert_eq!(
        rule(&css, ":not(pre)>code"),
        [
            "padding:0.1em 0.3em",
            "border-radius:0.2em",
            "background-color:var(--w-code-bg)",
            "font-family:var(--w-font-mono)",
            "font-size:0.9091rem",
        ]
    );
    assert_eq!(
        rule(&css, ".cell-prompt"),
        [
            "font-family:var(--w-font-mono)", "font-size:0.7727rem",
            "color:var(--w-muted)",
        ]
    );
    // An equation's space comes from Equation, not KaTeX (C27).
    assert_eq!(
        rule(&css, ".equation"),
        ["margin-top:1.5rem", "margin-bottom:1.5rem"]
    );
    assert_eq!(rule(&css, ".equation .katex-display"), ["margin:0"]);
}

#[test]
fn layer_zeros_error_outputs_have_a_rule_on_a_tint() {
    let css = builtin();
    // C23: a 1.5 pt rule in the error colour on a 7% tint of it.
    let frame = format!(
        "{SCOPE}pre.output-stream-stderr,{SCOPE}pre.output-error{{\
         border-inline-start:1.5pt solid var(--w-error);\
         border-start-start-radius:0;border-end-start-radius:0;\
         background-color:var(--w-error-bg,\
         color-mix(in srgb,var(--w-error) 7%,var(--w-bg)))}}"
    );
    assert!(css.lines().any(|line| line == frame), "{css}");
    // An input's outputs and each next output sit a paragraph apart.
    let outputs = format!(
        "{SCOPE}.cell-input+.cell-outputs,{SCOPE}.output+.output\
         {{margin-top:1.15rem}}"
    );
    assert!(css.lines().any(|line| line == outputs), "{css}");
}

#[test]
fn layer_zeros_callouts_have_a_bar_and_no_fill() {
    let css = builtin();
    // C24: a 2.75 pt bar in the kind's colour, the text 15.4 pt in, no
    // fill and no radius.
    assert_eq!(
        rules(&css, ".callout"),
        [
            vec!["--_callout:var(--w-callout-other)"],
            vec![
                "margin-top:1.5rem",
                "margin-bottom:1.5rem",
                "padding-top:0.85rem",
                "padding-inline-end:1.15rem",
                "padding-bottom:0.85rem",
                "padding-inline-start:1.4rem",
                "background-image:linear-gradient(var(--_callout),var(--_callout))",
                "background-size:0.25rem 100%",
                "background-repeat:no-repeat",
                "print-color-adjust:exact",
                "-webkit-print-color-adjust:exact",
            ],
        ]
    );
    for kind in ["note", "tip", "important", "warning", "caution"] {
        assert_eq!(
            rule(&css, &format!(".callout-{kind}")),
            [format!("--_callout:var(--w-callout-{kind})")]
        );
    }
    assert_eq!(
        rule(&css, ".callout-title"),
        [
            "font-family:var(--w-font-heading)",
            "font-weight:700",
            "margin-bottom:0.4rem",
        ]
    );
    assert!(!css.contains("border-left:0.25rem"));
    // A background has no logical side: the bar moves to the right in a
    // right-to-left page (D62).
    assert_eq!(rule(&css, ".callout:dir(rtl)"), ["background-position-x:100%"]);
}

#[test]
fn a_users_code_and_callout_keys_follow_the_theme() {
    let design = design(serde_json::json!({
        "text": {"size": "10pt"},
        "code": {"padding": "5pt", "radius": "2pt", "line_height": 1.25},
        "callout": {"fill": 0.1, "radius": "3pt", "border_width": "2pt"},
    }));
    let css = layout(&design);
    let pre = rule(&css, "pre");
    assert!(pre.contains(&"padding-top:0.5rem"), "{pre:?}");
    assert!(pre.contains(&"border-radius:0.2rem"), "{pre:?}");
    assert!(pre.contains(&"line-height:1.25"), "{pre:?}");
    let callout = rule(&css, ".callout");
    assert!(callout.contains(&"background-size:0.2rem 100%"), "{callout:?}");
    assert!(callout.contains(&"border-radius:0.3rem"), "{callout:?}");
    assert!(
        callout.contains(&"background-color:color-mix(in srgb,var(--_callout) 10%,transparent)"),
        "{callout:?}"
    );
    // The built-in structure stays before the theme, not in its layout.
    assert!(!css.contains("tab-size"));
    assert!(defaults_css(&design).contains("tab-size:4"));
}

#[test]
fn element_styles_reach_their_elements_not_data_style() {
    let mut styles = serde_json::Map::new();
    for name in [
        "Source Code", "Verbatim Char", "Cell Prompt", "Equation", "Callout",
        "Callout Title",
    ] {
        styles.insert(name.into(), serde_json::json!({"color": "#123456"}));
    }
    let design = design(serde_json::json!({
        "text": {"size": "11pt"},
        "styles": styles,
    }));
    // C13: the vocabulary maps them to elements; no dead attribute rules.
    let named = styles_css(&design);
    assert!(!named.contains("data-style"), "{named}");
    let css = layout(&design);
    for selector in [
        "pre", ":not(pre)>code", ".cell-prompt", ".equation", ".callout",
        ".callout-title",
    ] {
        assert!(rule(&css, selector).contains(&"color:#123456"), "{selector}");
    }
}

#[test]
fn the_mono_faces_come_only_with_code() {
    let faces = Regex::new(r#"font-family:"([^"]+)";src:url\(data:"#).unwrap();
    let families = |html: &str| -> Vec<String> {
        faces.captures_iter(html).map(|c| c[1].to_string()).collect()
    };
    let config = "[html]\nfonts = \"embed\"\n";
    let plain = page("# Plain\n\nNo code here.\n", config);
    assert_eq!(families(&plain), ["Libertinus Serif"; 4]);
    // Inline code alone is code (R13 D27): DejaVu Sans Mono's two faces.
    let inline = page("# Inline\n\nSome `code` here.\n", config);
    let mut expected = vec!["Libertinus Serif"; 4];
    expected.extend(["DejaVu Sans Mono"; 2]);
    assert_eq!(families(&inline), expected);
    let block = page("# Block\n\n```\nlet x = 1;\n```\n", config);
    assert_eq!(families(&block), expected);
}

#[test]
fn line_numbers_widen_past_three_digits() {
    let tag = Regex::new(r"<pre [^>]*>").unwrap();
    let pre = |document: &str| -> String {
        tag.find(&page(document, "")).unwrap().as_str().to_owned()
    };
    // 998 to 1000: the numbers' column is four digits wide, as in the PDF.
    let long =
        pre("```python {.numbered start=998}\na = 1\nb = 2\nc = 3\n```\n");
    assert!(long.contains("counter-reset:line 997;--_line-digits:4"), "{long}");
    let short = pre("```python {.numbered start=10}\na = 1\nb = 2\n```\n");
    assert!(short.contains("style=\"counter-reset:line 9\""), "{short}");
}

#[test]
fn image_math_is_sized_in_em_of_the_text_size() {
    let geometry =
        Regex::new(r#"style="height:([0-9.]+)em;vertical-align:-([0-9.]+)em""#)
            .unwrap();
    let measure = |size: &str| -> (f64, f64) {
        let config = format!(
            "[math]\nhtml = \"image\"\n\n[design.text]\nsize = '{size}'\n"
        );
        let html = page("Inline $x^2 + 1/2$ math.\n", &config);
        let captures = geometry.captures(&html).unwrap();
        (captures[1].parse().unwrap(), captures[2].parse().unwrap())
    };
    let (height, descent) = measure("11pt");
    assert!(height > 0.5 && descent > 0.0, "{height} {descent}");
    // Typst sets it at the text size, so its em are the same at 14 pt.
    let (larger, lower) = measure("14pt");
    assert!((larger - height).abs() <= 0.002, "{larger} vs {height}");
    assert!((lower - descent).abs() <= 0.002, "{lower} vs {descent}");
}
