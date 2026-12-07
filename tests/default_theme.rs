//! Default document theme layout, notebook, print and end-to-end contracts.

#[path = "common/theme_css.rs"]
mod theme_css;

use std::collections::BTreeSet;

use scraper::{Html, Selector};
use theme_css::*;
use writer::assets::registry::AssetRegistry;
use writer::design::{APPLIED, Design, normalise_style_key};
use writer::html::compile_theme_css;
use writer::html::emit::{FRONTEND_CLASSES, MARKUP_CLASSES, is_markup_class};
use writer::html::highlight::{builtin_code_theme, code_theme_css};
use writer::ir::Features;

const ENTRIES: &[&str] =
    &["styles/theme.css", "styles/notebook.css", "styles/print.css"];
const ANSI_NAMES: &[&str] =
    &["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
const PALETTE: &[&str] = &[
    "#3e424d", "#e75c58", "#00a250", "#ddb62b", "#208ffb", "#d160c4",
    "#60c6c8", "#c5c1b4", "#282c36", "#b22b31", "#007427", "#b27d12",
    "#0065ca", "#a03196", "#258f8f", "#a1a6b2",
];

fn expect(
    rules: &[Rule], context: &str, selector: &str, name: &str, value: &str,
) {
    assert_eq!(
        decl(rules, context, selector, name).as_deref(),
        Some(value),
        "{context} {selector} {{ {name}: {value} }}"
    );
}

fn base(rules: &[Rule], selector: &str, name: &str, value: &str) {
    expect(rules, "", selector, name, value);
}

/// A rule of the built-in design's, scoped to the document (R13 D16).
fn builtin(rules: &[Rule], selector: &str, name: &str, value: &str) {
    let selector = format!(":where([data-writer-document]) {selector}");
    base(rules, &selector, name, value);
}

/// Classes writer emits as hooks whose look is the built-in design's alone:
/// every output is a code block in `Source Code` (C13), a stream or error
/// one in the error frame (C23), whatever its kind; the bibliography's
/// section holds entries in `Bibliography` (T115); a div class that names
/// one of its styles takes that style's `[data-style]` rule (T117); an
/// equation shown as source is its `<code>`, in `Verbatim Char` (D70).
const HOOKS: &[&str] = &[
    "output-stream", "stdout", "stderr", "output-display", "output-result",
    "output-text", "output-stream-stdout", "output-json", "references",
    "csl-bib-body", "center", "small", "large", "left", "right", "math-source",
];

#[test]
fn every_required_class_has_a_selector() {
    let rules = rules(&css());
    let hooks = ["columns", "column"];
    let ansi = [
        "ansi-bold", "ansi-dim", "ansi-italic", "ansi-underline",
        "ansi-strike", "ansi-hidden", "ansi-default-inverse-fg",
        "ansi-default-inverse-bg",
    ];
    let frontend = FRONTEND_CLASSES.iter().copied();
    for class in
        MARKUP_CLASSES.iter().copied().chain(frontend).chain(hooks).chain(ansi)
    {
        if HOOKS.contains(&class) {
            continue;
        }
        assert!(has_class(&rules, class), "unstyled .{class}");
    }
    for name in ANSI_NAMES {
        for suffix in ["fg", "bg", "intense-fg", "intense-bg"] {
            let class = format!("ansi-{name}-{suffix}");
            assert!(has_class(&rules, &class), "unstyled .{class}");
        }
    }
    assert!(!has_class(&rules, "math-err"));
}

#[test]
fn every_class_the_theme_selects_is_listed() {
    // C153: a class the theme, the notebook and print sheets or the
    // built-in design's CSS select is writer's own markup
    // (`is_markup_class`), a layer-0 style's name, which a div class
    // selects (T117), or a hook a user writes on a div.
    let design = Design::default().view(APPLIED).unwrap();
    let styles: BTreeSet<String> =
        design.styles.keys().map(|name| normalise_style_key(name)).collect();
    let hooks = ["columns", "column", "no-print", "unlisted", "notoc"];
    let class = regex::Regex::new(r"\.(-?[A-Za-z_][A-Za-z0-9_-]*)").unwrap();
    let mut unlisted = BTreeSet::new();
    for rule in rules(&css()) {
        for found in class.captures_iter(&rule.selector) {
            let name = &found[1];
            if !is_markup_class(name)
                && !styles.contains(name)
                && !hooks.contains(&name)
            {
                unlisted.insert(name.to_owned());
            }
        }
    }
    assert!(unlisted.is_empty(), "unlisted classes: {unlisted:?}");
}

#[test]
fn layout_rules() {
    let rules = rules(&css());
    base(&rules, "body", "margin", "0");
    base(&rules, "body", "background-color", "var(--w-bg)");
    base(&rules, "body", "color", "var(--w-text)");
    base(&rules, "body", "font-family", "var(--w-font-body)");
    base(&rules, "[data-writer-document]", "max-width", "var(--w-measure)");
    base(&rules, "[data-writer-document]", "margin", "0 auto");
    base(&rules, "img", "max-width", "100%");
    base(&rules, "img", "height", "auto");
    base(&rules, ".columns", "display", "grid");
    base(&rules, ".columns", "grid-auto-flow", "column");
    base(&rules, ".columns", "grid-auto-columns", "1fr");
    base(&rules, ".column", "min-width", "0");
    assert!(
        rules.iter().any(|rule| {
            rule.context.contains("max-width")
                && complex_selectors(&rule.selector).contains(&".columns")
                && rule
                    .declarations
                    .get("grid-auto-flow")
                    .is_some_and(|value| value == "row")
        }),
        "columns must stack on narrow screens"
    );
}

#[test]
fn tables_are_booktabs_like() {
    // A table's width, rules, insets, cells' spaces and alignment and header
    // are the built-in design's ([design.table] and Compact; T114, C33).
    let rules = rules(&css());
    builtin(&rules, "table", "border-collapse", "collapse");
    builtin(&rules, "table", "width", "100%");
    for property in ["border-top", "border-bottom"] {
        builtin(&rules, "table", property, "1.5pt solid var(--w-text)");
    }
    // The header rule only above rows after the head (C36).
    let head = "thead:where(:not(:last-child))";
    builtin(&rules, head, "border-bottom", "0.75pt solid var(--w-text)");
    for cell in ["th", "td"] {
        builtin(&rules, cell, "vertical-align", "top");
        builtin(&rules, cell, "padding-inline", "0.65rem");
        // Left is the text's start, the right in a right-to-left page (D62).
        builtin(&rules, cell, "text-align", "start");
    }
    builtin(&rules, "th", "font-weight", "700");
    for rule in &rules {
        if !complex_selectors(&rule.selector).iter().any(|selector| {
            ["td", "th"].iter().any(|cell| selector.ends_with(cell))
        }) {
            continue;
        }
        for name in rule.declarations.keys() {
            assert!(
                !["border-left", "border-right", "border-inline"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix)),
                "vertical table rule: {rule:?}"
            );
        }
    }
    // The theme sets none of it, no rule above a foot (C36) and no digits
    // of its own (C34): it keeps a cell's last margin and the breaks, a
    // head kept with the first body row among them (D45). The forced
    // break's rule names a table among every block it starts a page with.
    let comments = regex::Regex::new(r"(?s)/\*.*?\*/").unwrap();
    let elements = ["table", "thead", "tbody", "tfoot", "tr", "th", "td"];
    for entry in ENTRIES {
        let source = comments.replace_all(&read(entry), "").into_owned();
        for rule in theme_css::rules(&source) {
            let words: Vec<&str> = rule
                .selector
                .split(|c: char| !(c.is_alphanumeric() || c == '-'))
                .collect();
            if !words.iter().any(|word| elements.contains(word))
                || rule.selector.contains(".page-break")
            {
                continue;
            }
            for name in rule.declarations.keys() {
                assert!(
                    ["margin-bottom", "break-inside", "break-after"]
                        .contains(&name.as_str()),
                    "{entry}: {} sets {name}",
                    rule.selector
                );
            }
        }
    }
    // A column's alignment is a physical side, as Typst's `left` and
    // `right` are in the PDF, in right-to-left text too (D62).
    for (class, value) in
        [("left", "left"), ("center", "center"), ("right", "right")]
    {
        base(&rules, &format!(".align-{class}"), "text-align", value);
    }
}

#[test]
fn code_rules() {
    // The code's look is the built-in design's (T113, C12, C13, C25):
    // `Source Code` and `[design.code]` on `pre`, `Verbatim Char` on inline
    // code; the theme keeps the scrolling alone.
    let rules = rules(&css());
    for (name, value) in [
        ("color", "var(--w-text)"),
        ("background-color", "var(--w-code-bg)"),
        ("font-family", "var(--w-font-mono)"),
        ("font-size", "0.8636rem"),
        ("line-height", "1.5"),
        ("padding-top", "0.8636rem"),
        ("padding-inline-start", "0.8636rem"),
        ("border-radius", "0.25rem"),
        ("margin-block", "0 1.15rem"),
        ("tab-size", "4"),
        ("text-align", "start"),
    ] {
        builtin(&rules, "pre", name, value);
    }
    builtin(&rules, "pre>code", "font", "inherit");
    base(&rules, "pre.hl-code", "overflow-x", "auto");
    for property in [
        "color", "background-color", "background", "font-family", "font-size",
        "line-height", "padding", "margin", "border-radius",
    ] {
        for selector in ["pre", "pre.hl-code", ".hl-code", ":not(pre) > code"] {
            assert!(
                decl(&rules, "", selector, property).is_none(),
                "the theme's {selector} sets the design's {property}"
            );
        }
    }
    for (name, value) in [
        ("background-color", "var(--w-code-bg)"),
        ("font-family", "var(--w-font-mono)"),
        ("font-size", "0.9091rem"),
        ("padding", "0.1em 0.3em"),
        ("border-radius", "0.2em"),
    ] {
        builtin(&rules, ":not(pre)>code", name, value);
    }
    builtin(&rules, "pre.numbered", "counter-reset", "line");
    let number = "pre.numbered .line::before";
    builtin(&rules, number, "counter-increment", "line");
    builtin(&rules, number, "content", "counter(line)");
    builtin(&rules, number, "min-width", "calc(var(--_line-digits,3)*1ch)");
    builtin(&rules, number, "margin-right", "1.5ch");
    builtin(&rules, number, "color", "var(--w-muted)");
    builtin(&rules, "pre .line", "display", "inline-block");
    builtin(&rules, "pre .line", "min-width", "100%");
    // A highlighted line is filled across the box, its padding included.
    let lit = "pre .line.highlight";
    builtin(&rules, lit, "background-color", "var(--w-code-highlight)");
    for side in ["inline-start", "inline-end"] {
        builtin(&rules, lit, &format!("margin-{side}"), "-0.8636rem");
        builtin(&rules, lit, &format!("padding-{side}"), "0.8636rem");
    }
    base(
        &rules, "span.highlight", "background-color", "var(--w-code-highlight)",
    );
    // A code block under a tight item's text is S below it (C22).
    builtin(&rules, "li>pre", "margin-top", "0.25rem");
}

#[test]
fn math_rules() {
    let rules = rules(&css());
    for (name, value) in
        [("display", "flex"), ("align-items", "center"), ("gap", "1em")]
    {
        base(&rules, ".equation", name, value);
    }
    for (name, value) in [
        ("flex", "1 1 auto"),
        ("min-width", "0"),
        ("padding-block", ".5em"),
        ("overflow-x", "auto"),
        ("overflow-y", "hidden"),
        ("text-align", "center"),
    ] {
        base(&rules, ".equation > .math.display", name, value);
    }
    base(&rules, ".equation-number", "flex", "none");
    base(&rules, ".equation-number", "margin-left", "auto");
    base(&rules, ".math-error", "color", "var(--w-error)");
    let dark = "@media (prefers-color-scheme: dark)";
    expect(&rules, dark, ".math img", "filter", "invert(1) hue-rotate(180deg)");
    assert_eq!(decl(&rules, "", ".math img", "filter"), None);
    for rule in rules.iter().filter(|rule| {
        rule.declarations
            .get("filter")
            .is_some_and(|value| value.contains("invert("))
    }) {
        assert_eq!(
            rule.context, dark,
            "inversion must apply only in dark mode"
        );
        for selector in complex_selectors(&rule.selector) {
            assert_eq!(
                selector, ".math img",
                "inversion must leave other figures unchanged"
            );
        }
    }
}

#[test]
fn callouts_have_an_edge_per_kind() {
    // The callouts are the built-in design's (T113, C24): `Callout`'s
    // spaces, `[design.callout]`'s padding and the kind's bar, drawn as a
    // background so that the text sits exactly the bar and the padding in.
    let rules = rules(&css());
    for (name, value) in [
        ("--_callout", "var(--w-callout-other)"),
        ("margin-top", "1.5rem"),
        ("margin-bottom", "1.5rem"),
        ("padding-top", "0.85rem"),
        ("padding-inline-end", "1.15rem"),
        ("padding-inline-start", "1.4rem"),
        (
            "background-image",
            "linear-gradient(var(--_callout),var(--_callout))",
        ),
        ("background-size", "0.25rem 100%"),
        ("background-repeat", "no-repeat"),
    ] {
        builtin(&rules, ".callout", name, value);
    }
    for kind in ["note", "tip", "important", "warning", "caution"] {
        builtin(
            &rules,
            &format!(".callout-{kind}"),
            "--_callout",
            &format!("var(--w-callout-{kind})"),
        );
    }
    // The bar is at the text's start, the right in a right-to-left page.
    builtin(&rules, ".callout:dir(rtl)", "background-position-x", "100%");
    builtin(&rules, ".callout-title", "font-family", "var(--w-font-heading)");
    builtin(&rules, ".callout-title", "font-weight", "700");
    builtin(&rules, ".callout-title", "margin-bottom", "0.4rem");
    // Its last block past empty divs (C145).
    let last =
        ":nth-last-child(1 of :where(:not(div:empty:not([data-style]))))";
    builtin(&rules, &format!(".callout>{last}"), "margin-bottom", "0");
    // No fill at layer 0, and no edge or spaces of the theme's own.
    assert!(decl(&rules, "", ".callout", "border-left").is_none());
    assert!(decl(&rules, "", ".callout", "margin").is_none());
    let scoped = ":where([data-writer-document]) .callout";
    assert!(decl(&rules, "", scoped, "background-color").is_none());
}

#[test]
fn lists_and_toc_have_no_markers() {
    let rules = rules(&css());
    for selector in [".task-list > .task-list-item", ".toc ol"] {
        base(&rules, selector, "list-style", "none");
    }
    // A task list's other items keep the design's bullets and numbers.
    assert!(decl(&rules, "", ".task-list", "list-style").is_none());
    assert!(decl(&rules, "", ".task-list", "list-style-type").is_none());
}

#[test]
fn bibliography_hangs_and_aligns() {
    // The built-in design's Bibliography (T115, C47): its hanging indent,
    // 2em of 10.5 pt = 21 pt = 1.9091rem of 11 pt, is also the label
    // column; the theme keeps no literal of its own.
    let rules = rules(&css());
    let column = "1.9091rem";
    // The label column is at the text's start (D62).
    let entry = ".hanging-indent .csl-entry";
    builtin(&rules, entry, "padding-inline-start", column);
    builtin(&rules, entry, "text-indent", "-1.9091rem");
    builtin(&rules, ".csl-left-margin", "float", "inline-start");
    builtin(&rules, ".csl-left-margin", "min-width", column);
    builtin(&rules, ".csl-right-inline", "margin-inline-start", column);
    builtin(&rules, ".csl-entry", "font-size", "0.9545rem");
    builtin(&rules, ".csl-entry", "margin-bottom", "0.7159rem");
    builtin(&rules, ".csl-entry::after", "clear", "both");
    for selector in [".csl-entry", ".csl-left-margin", ".references"] {
        assert!(decl(&rules, "", selector, "min-width").is_none());
        assert!(decl(&rules, "", selector, "margin-bottom").is_none());
    }
}

#[test]
fn bibliography_prefixes_do_not_stack_hanging_indents() {
    let rules = rules(&css());
    let left = ".hanging-indent .csl-left-margin";
    builtin(&rules, left, "margin-inline-start", "-1.9091rem");
    builtin(&rules, ".csl-left-margin", "text-indent", "0");
    builtin(&rules, ".csl-right-inline", "text-indent", "0");
    let inline = ".hanging-indent .csl-right-inline";
    builtin(&rules, inline, "margin-inline-start", "0");
}

#[test]
fn endnotes_and_marks_come_from_the_design() {
    // Footnote Text, Footnote Reference and [design.footnotes] (T115, C45,
    // C51, D33, D36): 10 pt notes 5.5 pt apart under a third-wide 0.5 pt
    // rule, 7 pt marks raised 3 pt in body text and 0.25 em of the text
    // around them elsewhere, which grow no line; the theme keeps the
    // back-link's nowrap alone.
    let rules = rules(&css());
    builtin(&rules, ".footnotes", "font-size", "0.9091rem");
    builtin(&rules, ".footnote-ref", "font-size", "0.6364rem");
    builtin(&rules, ".footnote-ref", "vertical-align", "0.2727rem");
    builtin(&rules, "h2 .footnote-ref", "vertical-align", "0.3636rem");
    builtin(&rules, "figcaption .footnote-ref", "vertical-align", "0.2273rem");
    let hr = ".footnotes>hr";
    builtin(&rules, hr, "width", "33%");
    builtin(&rules, hr, "border-top", "0.5pt solid var(--w-border)");
    builtin(&rules, hr, "margin-top", "1rem");
    builtin(&rules, hr, "margin-bottom", "0.5rem");
    builtin(&rules, ".footnotes>ol>li+li", "margin-top", "0.5rem");
    builtin(&rules, ".footnotes>ol>li>:last-child", "margin-bottom", "0");
    base(&rules, ".footnote-back", "white-space", "nowrap");
    for selector in [".footnotes", ".footnote-ref"] {
        assert!(decl(&rules, "", selector, "font-size").is_none());
        assert!(decl(&rules, "", selector, "margin-top").is_none());
    }
    assert!(decl(&rules, "", ".footnote-ref", "vertical-align").is_none());
}

#[test]
fn links_and_unresolved_marks_come_from_the_design() {
    // The built-in design's rules (R13 D20, D21): the link and error colours
    // with a solid, continuous line in the body font's own metrics.
    let rules = rules(&css());
    for (selector, colour) in [
        ("a", "var(--w-link)"),
        (".unresolved", "var(--w-error)"),
        (".unresolved-reference", "var(--w-error)"),
    ] {
        let selector = format!(":where([data-writer-document]) {selector}");
        base(&rules, &selector, "color", colour);
        base(&rules, &selector, "text-decoration-line", "underline");
        base(&rules, &selector, "text-decoration-style", "solid");
        base(&rules, &selector, "text-decoration-skip-ink", "none");
        base(&rules, &selector, "text-decoration-thickness", "0.04em");
        base(&rules, &selector, "text-underline-offset", "0.058em");
    }
    // The theme keeps hover and focus and no geometry of its own, and
    // colours the links a layout places outside the document (D23).
    base(&rules, "a", "color", "var(--w-link)");
    base(&rules, ".toc a", "color", "var(--w-text)");
    base(&rules, "a:hover", "color", "var(--w-accent)");
    assert_eq!(decl(&rules, "", "a", "text-underline-offset"), None);
    assert_eq!(decl(&rules, "", "a", "text-decoration-thickness"), None);
}

#[test]
fn typst_frontend_rules() {
    let rules = rules(&css());
    base(&rules, "span.overline", "text-decoration", "overline");
    base(
        &rules, "span.highlight", "background-color", "var(--w-code-highlight)",
    );
    // The div classes are the built-in design's styles (T117): a div's
    // alignment reaches the paragraphs in it, and the sizes are 9.5 and
    // 14 pt of the 11 pt root. A span takes none of them (D50).
    // Left and right are the text's start and end (D62).
    for (direction, align) in
        [("left", "start"), ("center", "center"), ("right", "end")]
    {
        let style = format!("[data-style=\"{direction}\"]");
        base(&rules, &style, "text-align", align);
        base(&rules, &format!("{style} p"), "text-align", "inherit");
        assert_eq!(
            decl(&rules, "", &format!("div.{direction}"), "text-align"),
            None
        );
    }
    base(&rules, "[data-style=\"small\"]", "font-size", "0.8636rem");
    base(&rules, "[data-style=\"large\"]", "font-size", "1.2727rem");
    assert_eq!(decl(&rules, "", ".small", "font-size"), None);
    assert_eq!(decl(&rules, "", ".large", "font-size"), None);
    // Small caps keep the root's ligatures, which `font-variant` resets.
    base(&rules, ".smallcaps", "font-variant-caps", "small-caps");
    assert_eq!(decl(&rules, "", ".smallcaps", "font-variant"), None);
}

#[test]
fn notebook_rules() {
    let rules = rules(&css());
    // The prompt's look and spaces are `Cell Prompt`'s (D29), the parts of
    // a cell a paragraph apart (C22) and the error frame C23's.
    builtin(&rules, ".cell-prompt", "font-family", "var(--w-font-mono)");
    builtin(&rules, ".cell-prompt", "font-size", "0.7727rem");
    builtin(&rules, ".cell-prompt", "color", "var(--w-muted)");
    builtin(&rules, ".cell-prompt", "margin-block", "0 1.15rem");
    builtin(&rules, ".cell", "margin-block", "0 1.15rem");
    builtin(&rules, ".cell-input+.cell-outputs", "margin-top", "1.15rem");
    builtin(&rules, ".output+.output", "margin-top", "1.15rem");
    builtin(&rules, ".output>:last-child", "margin-bottom", "0");
    for context in ["", "@media (max-width: 64rem)", "@media print"] {
        for property in ["font-family", "font-size", "color", "margin-bottom"] {
            assert!(
                decl(&rules, context, ".cell-prompt", property).is_none(),
                "{context} .cell-prompt sets the design's {property}"
            );
        }
    }
    base(&rules, ".cell-prompt", "position", "absolute");
    base(&rules, ".cell-prompt", "text-align", "right");
    assert!(decl(&rules, "", ".cell-prompt", "right").is_some());
    expect(
        &rules, "@media (max-width: 64rem)", ".cell-prompt", "position",
        "static",
    );
    expect(
        &rules, "@media (max-width: 64rem)", ".cell-prompt", "text-align",
        "left",
    );
    for selector in ["pre.output-stream-stderr", "pre.output-error"] {
        builtin(
            &rules,
            selector,
            "background-color",
            "var(--w-error-bg,color-mix(in srgb,var(--w-error) 7%,var(--w-bg)))",
        );
        let rule = "1.5pt solid var(--w-error)";
        builtin(&rules, selector, "border-inline-start", rule);
    }
    // Subcaption's 0.85em of 11 pt, 9.5 pt (D19, D70).
    builtin(&rules, ":where(span).subcaption", "font-size", "0.8636rem");
}

#[test]
fn ansi_classes_use_the_palette() {
    let rules = rules(&css());
    let mut checked = 0;
    for (index, name) in ANSI_NAMES.iter().enumerate() {
        for (intense, offset) in [("", 0), ("-intense", 8)] {
            for (suffix, property) in
                [("fg", "color"), ("bg", "background-color")]
            {
                let selector = format!(".ansi-{name}{intense}-{suffix}");
                let value = decl(&rules, "", &selector, property).unwrap();
                assert_eq!(
                    value.to_ascii_lowercase(),
                    PALETTE[index + offset],
                    "{selector}"
                );
                assert_eq!(
                    rules
                        .iter()
                        .filter(|rule| rule.selector == selector)
                        .count(),
                    1,
                    "one rule for {selector}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 32);
    base(&rules, ".ansi-default-inverse-fg", "color", "var(--w-bg)");
    base(
        &rules, ".ansi-default-inverse-bg", "background-color", "var(--w-text)",
    );
    for (class, name, value) in [
        ("bold", "font-weight", "bold"),
        ("dim", "opacity", ".7"),
        ("italic", "font-style", "italic"),
        ("underline", "text-decoration", "underline"),
        ("strike", "text-decoration", "line-through"),
        ("hidden", "visibility", "hidden"),
    ] {
        base(&rules, &format!(".ansi-{class}"), name, value);
    }
}

#[test]
fn page_break_is_hidden_on_screen_only() {
    let rules = rules(&css());
    expect(&rules, "@media screen", ".page-break", "display", "none");
    expect(&rules, "@media print", ".page-break", "display", "block");
    expect(&rules, "@media print", ".page-break", "break-after", "page");
    for rule in &rules {
        if complex_selectors(&rule.selector).contains(&".page-break")
            && rule
                .declarations
                .get("display")
                .is_some_and(|value| value == "none")
        {
            assert_eq!(rule.context, "@media screen", "{rule:?}");
        }
    }
}

#[test]
fn print_rules() {
    let css = css();
    let rules = rules(&css);
    let text = normalize(&css);
    // The paper and margins are the built-in design's (R13 D5).
    assert!(
        text.contains(
            "@page{size:A4;margin:70.866pt 70.866pt 70.866pt 70.866pt}"
        )
    );
    // The page number is the built-in design's, on every page (R13 D6),
    // not the print sheet's.
    for page in ["@page{@bottom-center{", "@page :first{@bottom-center{"] {
        assert!(text.contains(&format!("{page}content:counter(page);")));
    }
    assert!(!text.contains("content: counter(page)"));
    let print = |selector, name, value| {
        expect(&rules, "@media print", selector, name, value)
    };
    print("html", "font-size", "11pt");
    for selector in ["body", "[data-writer-document]"] {
        print(selector, "max-width", "none");
    }
    print("body", "background", "var(--w-bg)");
    print("body", "color", "var(--w-text)");
    // A heading stays whole and with the next block by the built-in
    // design's keep (D44), not the print sheet's.
    for heading in ["h1:where(:not(.title))", "h2", "h3"] {
        builtin(&rules, heading, "break-inside", "avoid");
        builtin(&rules, heading, "break-after", "avoid");
        assert_eq!(decl(&rules, "@media print", heading, "break-after"), None);
    }
    // Code, callouts, list items, cells, tables and their figures break;
    // images, other figures and equations do not (D45, D47). A callout's
    // title, a cell's prompt, a caption above and a table's head stay
    // with what follows.
    for selector in ["figure.kind-image", "figure.kind-other", ".equation"] {
        print(selector, "break-inside", "avoid");
    }
    for selector in ["figure", "table", "pre", ".callout", ".cell", "li"] {
        assert_eq!(
            decl(&rules, "@media print", selector, "break-inside"),
            None
        );
    }
    for selector in
        [".callout-title", ".cell-prompt", "figcaption:first-child", "thead"]
    {
        print(selector, "break-after", "avoid");
    }
    // Widows and orphans are the design's, on the root (D59, C84).
    for name in ["orphans", "widows"] {
        assert_eq!(decl(&rules, "@media print", "p", name), None);
        base(&rules, "html", name, "2");
    }
    print(".no-print", "display", "none");
    // Printed HTML keeps its contents (D10).
    assert_eq!(decl(&rules, "@media print", "nav.toc", "display"), None);
    print("pre", "white-space", "pre-wrap");
    print("pre.hl-code .line", "width", "100%");
    print("pre.hl-code .line", "overflow-wrap", "anywhere");
    print("*", "print-color-adjust", "exact");
    print("*", "-webkit-print-color-adjust", "exact");
    // Printed URLs are the design's (`[design.links] print_url`, D11).
    assert_eq!(
        decl(&rules, "@media print", "a[href^=\"http\"]::after", "content"),
        None
    );
    for rule in &rules {
        assert_ne!(
            rule.declarations.get("break-before").map(String::as_str),
            Some("page")
        );
    }
}

#[test]
fn print_resets_dark_scheme_colours_and_gutters() {
    let rules = rules(&css());
    let light = root_tokens(&rules, "");
    let print = root_tokens(&rules, "@media print");
    for (name, value) in
        light.iter().filter(|(_, value)| value.starts_with('#'))
    {
        assert_eq!(
            print.get(name),
            Some(value),
            "print must restore light {name}"
        );
    }
    expect(&rules, "@media print", ":root", "color-scheme", "light");
    expect(&rules, "@media print", "[data-writer-document]", "padding", "0");
    expect(&rules, "@media print", ".cell-prompt", "position", "static");
    // A printed prompt starts where its line does, right to left too.
    expect(&rules, "@media print", ".cell-prompt", "text-align", "start");
    expect(&rules, "@media print", ".math img", "filter", "none");
}

/// A forced break starts the next page without space before, as in the
/// PDF (T119): the block after the break or after a div that ends with it,
/// unless that holder is `.no-print`, its first blocks two levels down
/// from a list of block elements (a caption and a term among them), and
/// each column's first block. No other print rule moves a top margin.
#[test]
fn a_forced_break_drops_the_next_blocks_space() {
    let rules = rules(&css());
    let after =
        ":is(.page-break, :has(> .page-break:last-child)):not(.no-print)";
    let blocks = "div, section, nav, aside, figure, figcaption, table, ul, \
                  ol, li, dl, dt, blockquote, pre, hr, p, h1, h2, h3, h4, \
                  h5, h6";
    let selectors = [
        format!("{after} + *"),
        format!("{after} + * > :first-child:is( {blocks} )"),
        format!("{after} + * > :first-child > :first-child:is( {blocks} )"),
        format!("{after} + .columns > .column > :first-child"),
    ];
    for selector in &selectors {
        expect(&rules, "@media print", selector, "margin-top", "0");
    }
    let margins =
        ["margin", "margin-top", "margin-block", "margin-block-start"];
    for rule in rules.iter().filter(|rule| rule.context == "@media print") {
        if margins.iter().any(|name| rule.declarations.contains_key(*name)) {
            assert_eq!(
                complex_selectors(&rule.selector),
                selectors,
                "{rule:?}"
            );
        }
    }
}

#[test]
fn print_keeps_the_syntax_colours() {
    // One theme, in colour in print (C16): print takes the design's code
    // colours and syntax theme, with no monochrome or colour rules of its
    // own, and the dark syntax theme is the screen's alone.
    let rules = rules(&css());
    for rule in rules.iter().filter(|rule| rule.context == "@media print") {
        for selector in complex_selectors(&rule.selector) {
            if !selector.contains("hl-") && !selector.contains("output") {
                continue;
            }
            for property in ["color", "background-color", "background"] {
                assert!(
                    !rule.declarations.contains_key(property),
                    "print sets {selector} {{ {property} }}"
                );
            }
        }
    }
    for name in ["InspiredGitHub", "OneHalfDark"] {
        let generated = code_theme_css(builtin_code_theme(name).unwrap());
        assert!(generated.contains(".hl-code {"));
        assert!(!generated.contains("!important"), "{name}");
    }
    // A highlighted line keeps its fill under the syntax colours.
    let example = Html::parse_fragment(
        r#"<pre class="hl-code"><code><span class="line highlight"><span class="hl-keyword">let</span></span></code></pre>"#,
    );
    let lit = Selector::parse("pre .line.highlight").unwrap();
    assert_eq!(example.select(&lit).count(), 1);
    builtin(
        &rules, "pre .line.highlight", "background-color",
        "var(--w-code-highlight)",
    );
}

#[test]
fn entries_fit_the_size_budget() {
    let size: usize = stylesheets().iter().map(|entry| read(entry).len()).sum();
    eprintln!("default stylesheet entries: {size} B / 24576 B");
    assert!(size <= 24_576, "{size} B exceeds 24 KiB");
}

#[test]
fn theme_toml_matches_the_spec() {
    let manifest: toml::Table = read("theme.toml").parse().unwrap();
    assert_eq!(manifest["name"].as_str(), Some("default"));
    assert!(!manifest["description"].as_str().unwrap().is_empty());
    assert!(!manifest.contains_key("vars"));
    assert_eq!(stylesheets(), ENTRIES);
    // The light code theme is the design's (R13 D16, T113).
    assert!(!manifest["styles"].as_table().unwrap().contains_key("code_theme"));
    assert_eq!(
        manifest["styles"]["code_theme_dark"].as_str(),
        Some("OneHalfDark")
    );
    assert!(manifest["scripts"]["entries"].as_array().unwrap().is_empty());
}

#[test]
fn default_theme_compiles() {
    let theme = writer::theme::resolve("default", &[]).unwrap();
    assert!(theme.problems().is_empty(), "{:?}", theme.problems());
    let mut registry = AssetRegistry::default();
    let plain = compile_theme_css(
        &theme,
        &writer::design::Design::default(),
        &Features::default(),
        &mut registry,
    )
    .unwrap();
    let mut previous = 0;
    for entry in ENTRIES {
        let found = plain.find(&format!("/* @default/{entry} */")).unwrap();
        assert!(found >= previous, "{entry} out of cascade order");
        previous = found;
    }
    assert!(!plain.contains("code theme"));
    let code = compile_theme_css(
        &theme,
        &writer::design::Design::default(),
        &Features { code: true, ..Features::default() },
        &mut registry,
    )
    .unwrap();
    for marker in [
        "/* code theme: InspiredGitHub */",
        "/* code theme (dark): OneHalfDark */",
    ] {
        assert!(code.find(marker).unwrap() > previous);
    }
}

const SHOWCASE: &str = r#"---
title: A document showcase
subtitle: Typography and document features
authors:
  - name: Ada Reader
    affiliation: Example Institute
    email: ada@example.org
date: "2026-10-26"
abstract: A short abstract for the showcase.
toc: true
numbering: { headings: "1.1" }
---

# Features

A paragraph with *emphasis*, **strong text**, ~~struck text~~, `inline code`,
a [link](https://example.com), inline $x^2$ and a note.[^one]

- [x] A completed task
- [ ] An open task

3. First ordered item
4. Second ordered item

Term
: A definition.

> A block quote.

***

![A dot](dot.svg){#fig-dot width=30%}

Table: Aligned values

| left | centre | right |
|:-----|:------:|------:|
| one  | two    | three |

```python {.numbered start=5 highlight="6"}
value = 1
print(value)
```

$$ E = mc^2 $$ {#eq-e}

> [!NOTE]
> A note.

> [!TIP]
> A tip.

> [!IMPORTANT]
> Important information.

> [!WARNING]
> A warning.

> [!CAUTION]
> A caution.

:::callout kind=remark
A custom remark.
:::

::::columns
:::column
The first column.
:::
:::column
The second column.
:::
::::

:::center
Centred content.
:::

:::small
Small content.
:::

:::large
Large content.
:::

:::pagebreak
:::

The page after the break.

[^one]: A footnote body.
"#;

#[test]
fn showcase_builds_and_every_class_is_styled() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("dot.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><circle cx="4" cy="4" r="3"/></svg>"#
    )
    .unwrap();
    std::fs::write(dir.path().join("showcase.md"), SHOWCASE).unwrap();
    assert_cmd::Command::new(env!("CARGO_BIN_EXE_writer"))
        .current_dir(dir.path())
        .args(["build", "showcase.md", "-o", "out.html"])
        .env_remove("RUST_LOG")
        .env_remove("SOURCE_DATE_EPOCH")
        .assert()
        .success();
    let text = std::fs::read_to_string(dir.path().join("out.html")).unwrap();
    assert!(text.contains("<style id=\"writer-theme\">"));
    assert!(text.contains("/* @default/styles/theme.css */"));
    let html = Html::parse_document(&text);
    assert_showcase_constructs(&html);
    let rules = rules(&css());
    let mut classes = BTreeSet::new();
    for element in html.select(&Selector::parse("*").unwrap()) {
        if ["style", "script"].contains(&element.value().name()) {
            continue;
        }
        classes.extend(element.value().classes());
    }
    for class in classes {
        if class.starts_with("hl-")
            || class.starts_with("language-")
            || class == "callout-remark"
            || HOOKS.contains(&class)
        {
            continue;
        }
        assert!(
            has_class(&rules, class),
            "showcase class .{class} has no selector"
        );
    }
}

fn assert_showcase_constructs(html: &Html) {
    for selector in [
        "header.title-block",
        ".subtitle",
        ".authors",
        ".date",
        ".abstract",
        "nav.toc",
        "em",
        "strong",
        "del",
        ":not(pre) > code",
        "a[href=\"https://example.com\"]",
        ".footnote-ref",
        ".footnotes",
        ".task-list input[type=\"checkbox\"][disabled]",
        "ol[start=\"3\"]",
        "dl dt",
        "dl dd",
        "blockquote",
        "hr",
        "figure#fig-dot.kind-image",
        "figure.kind-table table",
        "th.align-left",
        "th.align-center",
        "th.align-right",
        "pre.numbered[style=\"counter-reset:line 4\"]",
        ".line.highlight",
        ".math.inline",
        "#eq-e.equation .math.display",
        ".callout-note",
        ".callout-tip",
        ".callout-important",
        ".callout-warning",
        ".callout-caution",
        ".callout-remark",
        ".columns > .column",
        "div.center[data-style=\"center\"]",
        "div.small[data-style=\"small\"]",
        "div.large[data-style=\"large\"]",
        ".page-break",
    ] {
        assert!(
            html.select(&Selector::parse(selector).unwrap()).next().is_some(),
            "showcase lost {selector}"
        );
    }
}
