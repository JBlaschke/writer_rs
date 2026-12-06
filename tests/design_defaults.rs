//! T105: layer 0, the built-in design, behind the `APPLIED` switch.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::{Value, json};
use writer::design::{
    APPLIED, Align, Border, BorderSide, Case, Design, Domains, FontRef, Indent,
    Layer, LineHeight, Origin, PathMode, Pt, Raise, TableWidth, Weight,
    defaults, merge,
};
use writer::pipeline::{self, BuildOptions};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn layer(value: Value, origin: Origin) -> Layer<'static> {
    Layer {
        table: value.as_object().unwrap().clone(),
        base_dir: Path::new(env!("CARGO_MANIFEST_DIR")),
        origin,
    }
}

fn front(value: Value) -> Layer<'static> {
    layer(value, Origin::FrontMatter)
}

fn close(actual: Option<Pt>, expected: f64) {
    let actual = actual.expect("a length").0;
    assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
}

fn files(dir: &Path, extensions: &[&str], into: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files(&path, extensions, into);
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extensions.contains(&extension))
        {
            into.push(path);
        }
    }
}

/// The groups each task switches on, in the planned order (R13 §6.2).
const TASKS: [(&str, Domains); 11] = [
    (
        "T108",
        Domains::TEXT
            .union(Domains::FONTS)
            .union(Domains::COLORS)
            .union(Domains::PAGE),
    ),
    ("T109", Domains::HEADINGS),
    ("T110", Domains::CAPTIONS.union(Domains::IMAGES)),
    ("T111", Domains::PALETTE.union(Domains::LINKS)),
    ("T112", Domains::LISTS.union(Domains::QUOTES)),
    ("T113", Domains::CODE.union(Domains::CALLOUTS).union(Domains::MATH_FONT)),
    ("T114", Domains::TABLES),
    ("T115", Domains::FOOTNOTES),
    ("T116", Domains::PAGE_NUMBERS),
    ("T117", Domains::DIV_CLASSES),
    ("T118", Domains::TYPOGRAPHY),
];

#[test]
fn the_tasks_switch_on_every_group() {
    let all =
        TASKS.iter().fold(Domains::NONE, |all, (_, groups)| all | *groups);
    assert_eq!(all, Domains::ALL);
}

/// Criterion 2, documents: the pipeline's design is the view of `APPLIED`,
/// and the view without any group equals the design merged without layer
/// 0, `declared` included. While `APPLIED` is empty, the pipeline's design
/// is that design too. The checks hold for any `APPLIED`, so the domain
/// tasks keep them as they switch groups on.
#[test]
fn the_view_without_domains_is_the_design_without_layer_0() {
    let mut inputs = Vec::new();
    for dir in ["tests/fixtures", "examples"] {
        files(&root().join(dir), &["md", "ipynb", "typ"], &mut inputs);
    }
    let mut declared = 0;
    for input in &inputs {
        let Ok(prepared) = pipeline::prepare(&BuildOptions::new(input)) else {
            continue;
        };
        let design = &prepared.design;
        let name = input.display();
        let without = merge(&design.layers()).unwrap();
        assert_eq!(design.view(Domains::NONE).unwrap(), without, "{name}");
        assert_eq!(design.view(APPLIED).unwrap(), *design, "{name}");
        assert_eq!(design.user_declared, without.declared, "{name}");
        if APPLIED.is_empty() {
            assert_eq!(design, &without, "{name}");
            assert_eq!(design.declared, without.declared, "{name}");
            assert!(design.origins.values().all(|o| *o != Origin::Builtin));
        }
        declared += usize::from(without.declared);
    }
    assert!(inputs.len() > 100, "{} inputs", inputs.len());
    assert!(declared >= 2, "{declared} declared designs");
}

/// Criterion 2, design tables: every `[design]` in the fixtures, examples
/// and bundled themes merges the same with layer 0 present but unapplied,
/// errors included; with all of layer 0 merged first, its view still is.
#[test]
fn every_fixture_design_is_unchanged_by_an_unapplied_layer_0() {
    let mut tables = Vec::new();
    for dir in ["tests/fixtures", "examples", "assets/themes"] {
        files(&root().join(dir), &["toml"], &mut tables);
    }
    let mut seen = 0;
    for file in tables {
        let text = std::fs::read_to_string(&file).unwrap();
        let Ok(parsed) = toml::from_str::<toml::Table>(&text) else {
            continue;
        };
        let Some(design) = parsed.get("design") else {
            continue;
        };
        seen += 1;
        let origin = if file.ends_with("theme.toml") {
            Origin::Theme { file: file.clone() }
        } else {
            Origin::ProjectFile(file.clone())
        };
        let user = Layer {
            table: serde_json::to_value(design)
                .unwrap()
                .as_object()
                .unwrap()
                .clone(),
            base_dir: file.parent().unwrap(),
            origin,
        };
        let without = merge(std::slice::from_ref(&user));
        let unapplied = merge(&[defaults::layer(Domains::NONE), user.clone()]);
        match (&without, &unapplied) {
            (Ok(without), Ok(unapplied)) => {
                assert_eq!(without, unapplied, "{}", file.display());
                let full = merge(&[defaults::layer(Domains::ALL), user])
                    .unwrap_or_else(|e| panic!("{}: {e}", file.display()));
                assert_eq!(full.view(Domains::NONE).unwrap(), *without);
                assert!(full.declared && full.user_declared);
            }
            (Err(without), Err(unapplied)) => {
                assert_eq!(without.to_string(), unapplied.to_string());
            }
            _ => panic!("{}: {without:?} vs {unapplied:?}", file.display()),
        }
    }
    assert!(seen >= 6, "{seen} design tables");
}

#[test]
fn every_prefix_of_the_task_order_resolves() {
    let mut applied = Domains::NONE;
    for (task, groups) in TASKS {
        applied = applied | groups;
        assert!(applied.contains(applied.needs()), "{task}");
        let design = merge(&[defaults::layer(applied)])
            .unwrap_or_else(|error| panic!("after {task}: {error}"));
        assert!(design.declared && !design.user_declared, "{task}");
        assert!(design.sources == Default::default());
    }
    for (name, group) in Domains::GROUPS {
        let applied = group | group.needs();
        merge(&[defaults::layer(applied)])
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

/// Layer 0's heading font is its body font, so a declared body font is the
/// heading font too until a source names one (R13 §2.1, row 0.1).
#[test]
fn the_built_in_heading_font_follows_a_declared_body_font() {
    let family = |design: &Design, role: &str| {
        let font = match role {
            "body" => &design.fonts.body,
            _ => &design.fonts.heading,
        };
        font.as_ref().unwrap().family.clone()
    };
    let builtin = merge(&[defaults::layer(Domains::ALL)]).unwrap();
    assert_eq!(family(&builtin, "heading"), "Libertinus Serif");
    assert!(builtin.is_builtin(&["fonts", "heading"]));

    let body = front(json!({"fonts": {"body": "Source Sans 3"}}));
    let design = merge(&[defaults::layer(Domains::ALL), body]).unwrap();
    assert_eq!(family(&design, "heading"), "Source Sans 3");
    assert!(!design.is_builtin(&["fonts", "heading"]));
    assert_eq!(
        design.origin(&["fonts", "heading"]),
        Some(&Origin::FrontMatter)
    );

    let both = front(json!({"fonts": {"body": "A", "heading": "B"}}));
    let design = merge(&[defaults::layer(Domains::ALL), both]).unwrap();
    assert_eq!(family(&design, "heading"), "B");

    let heading = front(json!({"fonts": {"heading": "B"}}));
    let design = merge(&[defaults::layer(Domains::ALL), heading]).unwrap();
    assert_eq!(family(&design, "body"), "Libertinus Serif");
    assert_eq!(family(&design, "heading"), "B");
}

#[test]
fn layer_0_resolves_to_r13s_proposed_values() {
    let design = Design::default().view(Domains::ALL).unwrap();
    assert!(design.declared);
    assert!(!design.user_declared);
    close(design.text.size, 11.0);
    assert_eq!(design.text.line_height, Some(LineHeight::Multiple(1.6)));
    close(design.text.paragraph_spacing, 12.65);
    close(design.text.measure, 462.0);
    assert_eq!(design.text.widows, Some(2));
    let math = design.fonts.math.as_ref().unwrap();
    assert_eq!(math.family, "New Computer Modern Math");
    assert_eq!(design.colors.callout.other, design.colors.muted);
    close(design.page.margin.left, 25.0 * 72.0 / 25.4);
    let footer = design.page.footer.as_ref().unwrap();
    let footer = footer.first.as_ref().unwrap();
    // The Footer style's 0.75em of 11 pt, rounded to 0.5 pt (D19, D70).
    close(footer.size, 8.5);
    assert_eq!(footer.color, design.colors.muted);
    let heading = &design.styles["Heading 1"];
    // 1.85em of 11 pt is 20.35 pt, rounded to 20.5 pt (D19); its own ems
    // follow the rounded size.
    close(heading.size, 20.5);
    close(heading.space_before, 41.0);
    close(heading.space_after, 0.65 * 20.5);
    assert!(heading.keep_with_next);
    let abstract_title = &design.styles["Abstract Title"];
    assert_eq!(abstract_title.case, Some(Case::Upper));
    close(abstract_title.letter_spacing, 0.08 * 9.5);
    let quote = &design.styles["Block Text"];
    assert_eq!(
        quote.border,
        Some(Border {
            side: BorderSide::Left,
            width: Some(Pt(1.5)),
            color: design.colors.border,
            gap: Some(Pt(1.25 * 11.0)),
        })
    );
    let zero = Some(Pt(0.0));
    assert_eq!(
        quote.indent,
        Some(Indent { left: zero, right: zero, ..Indent::default() })
    );
    close(design.styles["toc 3"].indent.unwrap().left, 26.4);
    // The code padding is 1em of Source Code's 9.5 pt (0.85em of 11 pt,
    // rounded by D19), not of the body (C12).
    close(design.styles["Source Code"].size, 9.5);
    close(design.code.padding.unwrap().top, 9.5);
    close(design.code.padding.unwrap().left, 9.5);
    close(design.code.radius, 2.75);
    // Inline code is 0.9em, 9.9 pt rounded to 10 pt; a cell's prompt is
    // 0.75em, 8.25 pt rounded to 8.5 pt, in the muted colour (C13).
    close(design.styles["Verbatim Char"].size, 10.0);
    let prompt = &design.styles["Cell Prompt"];
    close(prompt.size, 8.5);
    assert_eq!(prompt.color, design.colors.muted);
    // A callout and a display equation are 1.5em from their neighbours;
    // a callout's title is bold in the heading font, 0.4em above the body.
    for name in ["Callout", "Equation"] {
        close(design.styles[name].space_before, 16.5);
        close(design.styles[name].space_after, 16.5);
    }
    let title = &design.styles["Callout Title"];
    assert_eq!(title.font, Some(FontRef::Heading));
    assert_eq!(title.weight, Some(Weight(700)));
    close(title.space_after, 4.4);
    let callout = design.callout.padding.unwrap();
    close(callout.top, 9.35);
    close(callout.left, 12.65);
    close(design.callout.border_width, 2.75);
    // A table (T114): three rules of 1.5 and 0.75 pt in the text colour,
    // cells 0.65em in at the sides and Compact's 0.5em above and below,
    // left-aligned, a bold header, the text width, 1.5em around it (C31).
    let table = &design.table;
    close(table.rules.outer, 1.5);
    close(table.rules.header, 0.75);
    assert_eq!(table.rule_color, design.colors.text);
    close(table.inset_x, 7.15);
    assert_eq!(table.header_weight, Some(Weight(700)));
    assert_eq!(table.header_fill, None);
    assert_eq!(table.width, Some(TableWidth::Full));
    close(table.space_before, 16.5);
    close(table.space_after, 16.5);
    let compact = &design.styles["Compact"];
    close(compact.space_before, 5.5);
    close(compact.space_after, 5.5);
    assert_eq!(compact.align, Some(Align::Left));
    // Image and table captions are 0.6em of Caption's 0.9em from the body:
    // 0.54em of the body, 5.94 pt, though D19 rounds Caption to 10 pt.
    close(design.styles["Caption"].size, 10.0);
    close(design.styles["Image Caption"].space_before, 0.54 * 11.0);
    close(design.styles["Table Caption"].space_after, 0.54 * 11.0);
    // Caption's own em is its 10 pt, so its 0.594em is the same 5.94 pt.
    close(design.styles["Caption"].space_after, 0.54 * 11.0);
    // The space around a figure (T110): 1.75em of the body.
    close(design.styles["Figure"].space_before, 1.75 * 11.0);
    close(design.styles["Figure"].space_after, 1.75 * 11.0);
    assert_eq!(design.caption.label_weight, Some(Weight(700)));
    // Footnotes (T115): notes at 0.9em, 9.9 pt rounded to 10 pt, their
    // number 1em of that in (D32); the mark 0.65em, 7.15 pt rounded to
    // 7 pt (D36); the bibliography at 0.95em, 10.5 pt, its entries 0.75em
    // of that apart and its label column and hanging indent 2em of it, the
    // later lines starting at the column (C47).
    let note = &design.styles["Footnote Text"];
    close(note.size, 10.0);
    let first_line = Indent { first_line: Some(Pt(10.0)), ..Indent::default() };
    assert_eq!(note.indent, Some(first_line));
    close(design.styles["Footnote Reference"].size, 7.0);
    let bibliography = &design.styles["Bibliography"];
    close(bibliography.size, 10.5);
    close(bibliography.space_after, 7.875);
    let hanging = Indent { hanging: Some(Pt(21.0)), ..Indent::default() };
    assert_eq!(bibliography.indent, Some(hanging));
    // The separator is a third of the text width, 0.5 pt in the border
    // colour; the notes start 1em below the body and 0.5em apart.
    let separator = design.footnotes.separator.unwrap();
    assert_eq!(separator.length, Some(0.33));
    close(separator.width, 0.5);
    assert_eq!(separator.color, design.colors.border);
    close(design.footnotes.gap, 5.5);
    close(design.footnotes.clearance, 11.0);
    // A mark rises 0.25em of the text it sits in, rounded to 0.5 pt, half
    // up (D36): 3 pt in 11 pt body text, 2.5 pt in a 10 pt note.
    let raise = design.footnotes.raise.unwrap();
    assert_eq!(raise, Raise::Em(0.25));
    assert_eq!(raise.at(Pt(11.0)), Pt(3.0));
    assert_eq!(raise.at(Pt(10.0)), Pt(2.5));
    assert_eq!(design.code.background, design.colors.code_bg);
    assert_eq!(design.image.dpi, Some(96.0));
    assert_eq!(design.links.print_url, Some(false));
    // The title block (T109): 0.9em of 11 pt, rounded to 10 pt (D19).
    let block = &design.title_block;
    assert_eq!(block.name_weight, Some(Weight(700)));
    close(block.affiliation_size, 10.0);
    assert_eq!(block.affiliation_color, design.colors.muted);
    close(block.rule_width, 0.75);
    assert_eq!(block.rule_color, design.colors.border);
    close(block.rule_gap, 22.0);
    close(block.space_after, 27.5);
    let json = design.to_json(PathMode::Real);
    let keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
    assert_eq!(
        keys,
        [
            "fonts", "text", "colors", "page", "styles", "lists", "table",
            "code", "callout", "image", "footnotes", "links", "title_block",
            "caption"
        ]
    );
    assert_eq!(json["styles"]["Abstract Title"]["case"], "upper");
    assert_eq!(json["table"]["width"], "full");
    assert_eq!(json["table"]["space_after"], 16.5);
    assert_eq!(json["table"]["header_fill"], Value::Null);
    // Every indent key serializes, null when unset, so the package's
    // design-merge replaces layer 0's first-line and hanging indents too.
    let indent = &json["styles"]["Bibliography"]["indent"];
    let expected = json!({
        "left": null, "right": null, "first_line": null, "hanging": 21.0
    });
    assert_eq!(*indent, expected);
    let indent = &json["styles"]["Block Text"]["indent"];
    let expected = json!({
        "left": 0.0, "right": 0.0, "first_line": null, "hanging": null
    });
    assert_eq!(*indent, expected);
}

/// A layer above that sets one side of a margin, padding or indent keeps
/// layer 0's other sides: layer 0 writes them as tables, which merge.
#[test]
fn a_users_side_keeps_layer_0s_other_sides() {
    let design = merge(&[front(json!({
        "page": {"margin": {"top": "50mm"}},
        "code": {"padding": {"left": "2pt"}},
        "styles": {"Abstract": {"indent": {"right": "1em"}},
            "Block Text": {"indent": {"left": "1em"}}},
    }))])
    .unwrap()
    .view(Domains::ALL)
    .unwrap();
    let margin = design.page.margin;
    close(margin.top, 50.0 * 72.0 / 25.4);
    for side in [margin.right, margin.bottom, margin.left] {
        close(side, 25.0 * 72.0 / 25.4);
    }
    let padding = design.code.padding.unwrap();
    close(padding.left, 2.0);
    // 1em of Source Code's 9.5 pt (C12).
    for side in [padding.top, padding.right, padding.bottom] {
        close(side, 9.5);
    }
    let indent = design.styles["Abstract"].indent.unwrap();
    close(indent.left, 3.5 * 11.0);
    close(indent.right, 11.0);
    let indent = design.styles["Block Text"].indent.unwrap();
    close(indent.left, 11.0);
    close(indent.right, 0.0);
    let top = design.origin(&["page", "margin", "top"]);
    assert_eq!(top, Some(&Origin::FrontMatter));
    assert!(design.is_builtin(&["page", "margin", "left"]));
}

/// Criterion 4: em at the top level is of `text.size`, else of layer 0's.
#[test]
fn em_lengths_at_the_top_level_are_of_the_text_size() {
    let design = merge(&[front(json!({
        "text": {"size": "12pt", "paragraph_spacing": "1.5em",
            "line_height": "1.25em", "measure": "40em"},
        "page": {"margin": {"top": "2em"}, "header_offset": "1em",
            "footer": {"lines": ["x"], "size": "0.5em",
                "rule": {"width": "0.1em"}}},
        "lists": {"indent": "2em"},
        "callout": {"padding": "1em"},
        "table": {"inset_x": "0.5em", "space_before": "1.5em",
            "space_after": "1em", "rules": {"outer": "0.125em"}},
    }))])
    .unwrap();
    close(design.text.paragraph_spacing, 18.0);
    assert_eq!(design.text.line_height, Some(LineHeight::Exact(Pt(15.0))));
    close(design.text.measure, 480.0);
    close(design.page.margin.top, 24.0);
    assert_eq!(design.page.margin.left, None);
    close(design.page.header_offset, 12.0);
    let footer = design.page.footer.unwrap().first.unwrap();
    close(footer.size, 6.0);
    close(Some(footer.rule.unwrap().width), 1.2);
    close(design.lists.indent, 24.0);
    close(design.callout.padding.unwrap().right, 12.0);
    close(design.table.inset_x, 6.0);
    close(design.table.space_before, 18.0);
    close(design.table.space_after, 12.0);
    close(design.table.rules.outer, 1.5);
    assert_eq!(design.table.rules.header, None);
    let no_size = front(json!({"text": {"paragraph_spacing": "1em"}}));
    let no_size = merge(&[no_size]).unwrap();
    close(no_size.text.paragraph_spacing, 11.0);
    assert_eq!(no_size.text.size, None);
}

/// Criterion 4: inside a style, em is of the style's size; the style's own
/// size is of `text.size`.
#[test]
fn em_lengths_inside_styles_are_of_the_style_size() {
    let design = merge(&[front(json!({
        "text": {"size": "10pt"},
        "styles": {
            "Big": {"size": "2em", "space_before": "0.5em",
                "line_height": "1.5em", "letter_spacing": "-0.1em",
                "indent": "1em", "padding": {"left": "0.25em"},
                "border": {"width": "0.05em", "gap": "1em"},
                "frame": {"width": "10em", "offset": "-1em"}},
            "Plain": {"space_after": "1em", "indent": {"right": "2em"}},
            "Note": {"size": "0.8em",
                "indent": {"left": "1em", "first_line": "1.5em"}},
            "Entry": {"size": "12pt", "indent": {"hanging": "2em"}},
        },
    }))])
    .unwrap();
    let big = &design.styles["Big"];
    close(big.size, 20.0);
    close(big.space_before, 10.0);
    assert_eq!(big.line_height, Some(LineHeight::Exact(Pt(30.0))));
    close(big.letter_spacing, -2.0);
    assert_eq!(
        big.indent,
        Some(Indent {
            left: Some(Pt(20.0)),
            right: Some(Pt(20.0)),
            ..Indent::default()
        })
    );
    close(big.padding.unwrap().left, 5.0);
    let border = big.border.unwrap();
    assert_eq!(border.side, BorderSide::All);
    close(border.width, 1.0);
    close(border.gap, 20.0);
    let frame = big.frame.unwrap();
    close(frame.width, 200.0);
    close(Some(frame.offset), -20.0);
    let plain = &design.styles["Plain"];
    close(plain.space_after, 10.0);
    assert_eq!(
        plain.indent,
        Some(Indent { left: None, right: Some(Pt(20.0)), ..Indent::default() })
    );
    // A first-line and a hanging indent are of the style's size too.
    let note = &design.styles["Note"];
    close(note.size, 8.0);
    assert_eq!(
        note.indent,
        Some(Indent {
            left: Some(Pt(8.0)),
            first_line: Some(Pt(12.0)),
            ..Indent::default()
        })
    );
    let entry = &design.styles["Entry"];
    assert_eq!(
        entry.indent,
        Some(Indent { hanging: Some(Pt(24.0)), ..Indent::default() })
    );
}

/// A paragraph has a first-line or a hanging indent, not both (Word holds
/// one): a user who gives `Bibliography` a first-line indent sets layer 0's
/// hanging indent to zero.
#[test]
fn a_first_line_and_a_hanging_indent_exclude_each_other() {
    let both = front(json!({"styles": {"Bibliography":
        {"indent": {"first_line": "1em"}}}}));
    let error = merge(&[both]).unwrap().view(Domains::ALL).unwrap_err();
    assert_eq!(
        error.to_string(),
        "config: design.styles.Bibliography.indent: first_line and hanging cannot both be set; set one to \"0pt\""
    );
    let zero = front(json!({"styles": {"Bibliography":
        {"indent": {"first_line": "1em", "hanging": "0pt"}}}}));
    let design = merge(&[zero]).unwrap().view(Domains::ALL).unwrap();
    assert_eq!(
        design.styles["Bibliography"].indent,
        Some(Indent {
            first_line: Some(Pt(10.5)),
            hanging: Some(Pt(0.0)),
            ..Indent::default()
        })
    );
    // One length is both sides and keeps no first-line or hanging indent.
    let both_sides =
        front(json!({"styles": {"Footnote Text": {"indent": "1em"}}}));
    let design = merge(&[both_sides]).unwrap().view(Domains::ALL).unwrap();
    let ten = Some(Pt(10.0));
    assert_eq!(
        design.styles["Footnote Text"].indent,
        Some(Indent { left: ten, right: ten, ..Indent::default() })
    );
}

#[test]
fn em_errors_name_the_key() {
    for (value, expected) in [
        (
            json!({"text": {"size": "1.2em"}}),
            "design.text.size: em is relative to text.size; expected a length with an absolute unit such as \"11pt\", got \"1.2em\"",
        ),
        (
            json!({"styles": {"X": {"space_after": "-1em"}}}),
            "design.styles.X.space_after: expected a length with a unit such as \"11pt\" or \"22mm\", got \"-1em\"",
        ),
        (
            json!({"styles": {"X": {"case": "lower"}}}),
            "design.styles.X.case: expected upper or smallcaps, got \"lower\"",
        ),
        (
            json!({"colors": {"text": "border"}}),
            "design.colors.text: colour token \"border\" is unset",
        ),
        (
            json!({"table": {"space_before": "-1em"}}),
            "design.table.space_before: expected a length with a unit such as \"11pt\" or \"22mm\", got \"-1em\"",
        ),
        (json!({"table": {"space": "1em"}}), "design.table.space: unknown key"),
        (
            json!({"styles": {"X": {"indent": {"hanging": "-1em"}}}}),
            "design.styles.X.indent.hanging: expected a length with a unit such as \"11pt\" or \"22mm\", got \"-1em\"",
        ),
        (
            json!({"styles": {"X": {"indent": {"first": "1em"}}}}),
            "design.styles.X.indent.first: unknown key",
        ),
        (
            json!({"footnotes": {"separator": {"length": "120%"}}}),
            "design.footnotes.separator.length: expected a percentage from 0% to 100%, got \"120%\"",
        ),
    ] {
        let error = merge(&[front(value)]).unwrap_err();
        assert_eq!(error.to_string(), format!("config: {expected}"));
    }
}

/// `[design.footnotes] raise` (D36): em of the text a mark sits in, kept
/// as a multiple until a backend knows that text's size, or a length; the
/// raise rounds to 0.5 pt, half up, and is never negative.
#[test]
fn a_raise_is_em_of_the_marks_text_or_a_length_and_never_negative() {
    for (raise, expected) in
        [("-0.25em", "\"-0.25em\""), ("-1pt", "\"-1pt\""), ("high", "\"high\"")]
    {
        let value = json!({"footnotes": {"raise": raise}});
        let error = merge(&[front(value)]).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "config: design.footnotes.raise: expected a length with a unit such as \"11pt\" or \"22mm\", got {expected}"
            )
        );
    }
    let design = merge(&[front(json!({"footnotes": {"raise": "0.25em"}}))]);
    let raise = design.unwrap().footnotes.raise.unwrap();
    // 2.25 pt above 9 pt text rounds up to 2.5 pt, 2.75 above 11 pt to 3.
    for (size, expected) in [(9.0, 2.5), (10.0, 2.5), (11.0, 3.0), (20.5, 5.0)]
    {
        assert_eq!(raise.at(Pt(size)), Pt(expected), "{size} pt");
    }
    let design =
        merge(&[front(json!({"footnotes": {"raise": "0.1in"}}))]).unwrap();
    assert_eq!(design.footnotes.raise, Some(Raise::Pt(Pt(7.2))));
    assert_eq!(design.footnotes.raise.unwrap().at(Pt(20.0)), Pt(7.0));
    let json = design.to_json(PathMode::Real);
    assert_eq!(json["footnotes"]["raise"], json!({"pt": 7.2}));
    let layer0 = merge(&[defaults::layer(APPLIED)]).unwrap();
    let json = layer0.to_json(PathMode::Real);
    assert_eq!(json["footnotes"]["raise"], json!({"em": 0.25}));
}

/// T118 applies the last group: every key of layer 0 reaches every format.
#[test]
fn layer_0_is_applied_whole() {
    assert_eq!(APPLIED, Domains::ALL);
}

/// T118: layer 0 writes its typography in every format, hyphenation off
/// (D60), two lines of a paragraph kept at a page's top and foot (D59),
/// kerning and ligatures on, and scripts 0.65 of their text, raised 0.25 em
/// or lowered 0.15 em of it, each rounded to 0.5 pt, half up (D54).
#[test]
fn layer_0s_typography_is_explicit_and_its_scripts_round_to_half_points() {
    let design = defaults::builtin();
    let json = design.to_json(PathMode::Real);
    for (key, expected) in [
        ("hyphenate", json!(false)),
        ("widows", json!(2)),
        ("orphans", json!(2)),
        ("kerning", json!(true)),
        ("ligatures", json!(true)),
        ("script_size", json!({"em": 0.65})),
        ("superscript_raise", json!({"em": 0.25})),
        ("subscript_lower", json!({"em": 0.15})),
    ] {
        assert_eq!(json["text"][key], expected, "{key}");
    }
    let text = &design.text;
    let scripts =
        [text.script_size, text.superscript_raise, text.subscript_lower]
            .map(Option::unwrap);
    // Body text, Heading 1, Heading 2 and a note: 11, 20.5, 16 and 10 pt.
    for (size, expected) in [
        (11.0, [7.0, 3.0, 1.5]),
        (20.5, [13.5, 5.0, 3.0]),
        (16.0, [10.5, 4.0, 2.5]),
        (10.0, [6.5, 2.5, 1.5]),
    ] {
        assert_eq!(scripts.map(|script| script.at(Pt(size)).0), expected);
    }
    // They are the typography's, which the body text's group leaves out.
    let text = merge(&[defaults::layer(Domains::TEXT)]).unwrap().text;
    assert_eq!(text.script_size, None);
    assert_eq!(text.hyphenate, None);
}

/// D59: Typst's widow and orphan costs are on or off and Word's switch
/// keeps two lines, so a paragraph keeps 1 or 2 lines and nothing else.
#[test]
fn widows_and_orphans_are_one_or_two_lines() {
    for key in ["widows", "orphans"] {
        for lines in [0, 3, 255] {
            let value = json!({"text": {key: lines}});
            let error = merge(&[front(value)]).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!(
                    "config: design.text.{key}: expected 1 or 2 lines: the PDF and Word keep at most two"
                )
            );
        }
        for lines in [1, 2] {
            let design = merge(&[front(json!({"text": {key: lines}}))]);
            let text = design.unwrap().text;
            let found = if key == "widows" {
                text.widows
            } else {
                text.orphans
            };
            assert_eq!(found, Some(lines), "{key}");
        }
    }
}

/// D54: a script's size and shifts are em of the text it sits in or a
/// length, never negative, as a note mark's raise is.
#[test]
fn script_keys_are_em_of_their_text_or_a_length() {
    let value = json!({"text": {
        "script_size": "6pt", "superscript_raise": "0.3em",
    }});
    let design = merge(&[front(value)]).unwrap();
    assert_eq!(design.text.script_size, Some(Raise::Pt(Pt(6.0))));
    assert_eq!(design.text.superscript_raise, Some(Raise::Em(0.3)));
    assert_eq!(design.text.subscript_lower, None);
    let json = design.to_json(PathMode::Real);
    assert_eq!(json["text"]["script_size"], json!({"pt": 6.0}));
    assert_eq!(json["text"]["superscript_raise"], json!({"em": 0.3}));
    assert_eq!(json["text"].get("subscript_lower"), None);
    for key in ["script_size", "superscript_raise", "subscript_lower"] {
        let value = json!({"text": {key: "-0.1em"}});
        let error = merge(&[front(value)]).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "config: design.text.{key}: expected a length with a unit such as \"11pt\" or \"22mm\", got \"-0.1em\""
            )
        );
    }
}

#[test]
fn origins_tell_built_in_values_from_the_users() {
    let theme = layer(
        json!({"colors": {"accent": "#112233"}}),
        Origin::Theme { file: "/themes/t/theme.toml".into() },
    );
    let project = layer(
        json!({"text": {"size": "12pt"},
            "styles": {"heading-1": {"size": "2em"}}}),
        Origin::ProjectFile("/p/writer.toml".into()),
    );
    let user = [theme, project, front(json!({"page": {"footer": {}}}))];
    let design = merge(&user).unwrap();
    assert!(design.user_declared && design.declared);
    let full = design.view(Domains::ALL).unwrap();
    assert!(full.user_declared);
    assert_eq!(
        full.origin(&["text", "size"]),
        Some(&Origin::ProjectFile("/p/writer.toml".into()))
    );
    assert_eq!(full.origin(&["text", "line_height"]), Some(&Origin::Builtin));
    assert!(full.is_builtin(&["text", "line_height"]));
    assert!(!full.is_builtin(&["text"]));
    assert!(full.is_builtin(&["lists"]));
    assert!(!full.is_builtin(&["page", "footer"]));
    assert!(!full.is_builtin(&["nothing"]));
    // The empty footer clears layer 0's page number.
    assert_eq!(full.page.footer, Some(Default::default()));
    assert_eq!(full.origin(&["page", "footer"]), Some(&Origin::FrontMatter));
    // The user's spelling of a built-in style merges into it.
    assert!(!full.styles.contains_key("Heading 1"));
    let heading = &full.styles["heading-1"];
    close(heading.size, 24.0);
    assert_eq!(heading.weight.map(|weight| weight.0), Some(700));
    assert!(full.is_builtin(&["styles", "heading-1", "weight"]));
    let origins = full.origins_json();
    assert_eq!(origins["colors"]["accent"], "theme /themes/t/theme.toml");
    assert_eq!(origins["colors"]["muted"], "builtin");
    assert_eq!(origins["page"]["footer"], "front matter");
    assert_eq!(
        origins["styles"]["heading-1"]["size"],
        "project /p/writer.toml"
    );
}

fn writer() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_writer"));
    cmd.current_dir(root())
        .env_remove("RUST_LOG")
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE");
    cmd
}

fn leaves(value: &Value, path: &mut Vec<String>, into: &mut Vec<Vec<String>>) {
    match value.as_object() {
        Some(map) if !map.is_empty() => {
            for (key, child) in map {
                path.push(key.clone());
                leaves(child, path, into);
                path.pop();
            }
        }
        _ => into.push(path.clone()),
    }
}

/// Criterion 3.
#[test]
fn dump_design_defaults_lists_every_key_with_its_origin() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(
        &input,
        "---\ndesign:\n  text:\n    size: 12pt\n---\n# Test\n",
    )
    .unwrap();
    let output = writer()
        .args(["dump", "--design", "--defaults"])
        .arg(&input)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let value: Value = serde_json::from_slice(&output).unwrap();
    let keys: Vec<_> = value.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["design", "origins"]);
    assert_eq!(value["design"]["text"]["size"], 12.0);
    // 1.85em of 12 pt, rounded to 0.5 pt (D19).
    assert_eq!(value["design"]["styles"]["Heading 1"]["size"], 22.0);
    let origins = &value["origins"];
    assert_eq!(origins["text"]["size"], "front matter");
    let mut paths = Vec::new();
    leaves(
        &Value::Object(defaults::table().clone()),
        &mut Vec::new(),
        &mut paths,
    );
    for path in paths {
        let origin = path.iter().fold(origins, |node, key| &node[key]);
        let expected = if path == ["text", "size"] {
            "front matter"
        } else {
            "builtin"
        };
        assert_eq!(origin, expected, "{path:?}");
    }
    let mut paths = Vec::new();
    leaves(origins, &mut Vec::new(), &mut paths);
    assert!(paths.iter().all(|path| {
        let mut node = &Value::Object(defaults::table().clone());
        path.iter().all(|key| {
            node = &node[key];
            !node.is_null()
        })
    }));
}

/// Criterion 3: without the flag, the dump is the view the backends read:
/// `null` for an undeclared design while `APPLIED` is empty, as before.
#[test]
fn dump_design_without_defaults_is_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(&input, "# Test\n").unwrap();
    let output = writer()
        .args(["dump", "--design"])
        .arg(&input)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let output = String::from_utf8(output).unwrap();
    let design = pipeline::prepare(&BuildOptions::new(&input)).unwrap().design;
    let json = design.to_json(PathMode::Real);
    let expected = serde_json::to_string_pretty(&json).unwrap();
    assert_eq!(output, format!("{expected}\n"));
    if APPLIED.is_empty() {
        assert_eq!(output, "null\n");
    }
    writer().args(["dump", "--defaults"]).arg(&input).assert().code(2);
}

/// Criterion 5: the backends and the JSON read the view's `declared`;
/// `writer check` reads `user_declared` (R13 §1.4).
#[test]
fn each_declared_reader_uses_one_flag() {
    let declared = regex::Regex::new(r"\.declared\b").unwrap();
    let mut backends = Vec::new();
    for dir in ["src/html", "src/docx", "src/typst", "src/assets", "src/pdf"] {
        files(&root().join(dir), &["rs"], &mut backends);
    }
    backends.push(root().join("src/design/json.rs"));
    for file in &backends {
        let text = std::fs::read_to_string(file).unwrap();
        assert!(!text.contains("user_declared"), "{}", file.display());
    }
    let json = std::fs::read_to_string(root().join("src/design/json.rs"));
    assert!(declared.is_match(&json.unwrap()));
    for file in ["src/check/design.rs", "src/check/targets.rs"] {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        let text = text.replace("user_declared", "");
        assert!(!declared.is_match(&text), "{file}");
    }
    let design = std::fs::read_to_string(root().join("src/check/design.rs"));
    // `problems`, `pdf_problems` and `metrics_problems` (T106).
    assert_eq!(design.unwrap().matches(".user_declared").count(), 3);
    let targets = std::fs::read_to_string(root().join("src/check/targets.rs"));
    assert_eq!(targets.unwrap().matches(".user_declared").count(), 1);
}

/// Ejection writes the user's design only, whatever `APPLIED` holds: the
/// pipeline leaves layer 0 out of `merged_design_table`.
#[test]
fn ejection_leaves_layer_0_out() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(
        &input,
        "---\ndesign:\n  text:\n    size: 12pt\n---\n# Test\n",
    )
    .unwrap();
    let options = BuildOptions::new(&input);
    let prepared = pipeline::prepare(&options).unwrap();
    let table = pipeline::merged_design_table(&prepared, &options).unwrap();
    assert_eq!(Value::Object(table), json!({"text": {"size": "12pt"}}));
    // merged_table itself keeps every layer it is given.
    let table = writer::design::merged_table(&[
        defaults::layer(Domains::TEXT),
        front(json!({"text": {"size": "12pt"}})),
    ])
    .unwrap();
    assert_eq!(table["text"]["size"], "12pt");
    assert_eq!(table["text"]["line_height"], 1.6);
}

/// Ejection copies the files of every font role, `fonts.math` included,
/// and points the ejected theme at the copies.
#[test]
fn ejection_rewrites_the_files_of_every_font_role() {
    let dir = tempfile::tempdir().unwrap();
    let roles = ["body", "heading", "mono", "math"];
    let mut source = String::from("---\ndesign:\n  fonts:\n");
    for role in roles {
        std::fs::write(dir.path().join(format!("{role}.ttf")), role).unwrap();
        source.push_str(&format!(
            "    {role}:\n      family: X {role}\n      files: [{role}.ttf]\n"
        ));
    }
    source.push_str("---\n# Test\n");
    std::fs::write(dir.path().join("doc.md"), source).unwrap();
    writer()
        .current_dir(dir.path())
        .args(["eject", "theme", "out", "--design", "doc.md"])
        .assert()
        .success();
    let out = dir.path().join("out");
    let theme = std::fs::read_to_string(out.join("theme.toml")).unwrap();
    let theme: toml::Table = toml::from_str(&theme).unwrap();
    let fonts = &theme["design"]["fonts"];
    for role in roles {
        let file = format!("assets/design/{role}.ttf");
        let files = fonts[role]["files"].as_array().unwrap();
        assert_eq!(files[0].as_str(), Some(file.as_str()), "{role}");
        let copy = std::fs::read(out.join(&file)).unwrap();
        assert_eq!(copy, role.as_bytes());
    }
}

/// `writer check` reports what the user declared: layer 0's styles are
/// never unused and its values never shadowed, whatever `APPLIED` holds.
#[test]
fn check_findings_leave_layer_0_out() {
    use writer::check::design::{docx_shadowed, unused_styles};
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(&input, "# Test\n").unwrap();
    let document =
        pipeline::prepare(&BuildOptions::new(&input)).unwrap().document;
    let reference = dir.path().join("reference.docx");
    let bytes = writer::docx::custom_style::reference_docx().unwrap();
    std::fs::write(&reference, bytes).unwrap();
    let with_layer_0 = |user: Value| {
        merge(&[defaults::layer(Domains::ALL), front(user)]).unwrap()
    };

    let design = with_layer_0(json!({
        "colors": {"accent": "#112233"},
        "styles": {"mine": {"size": "2em"}},
    }));
    let unused: Vec<_> = unused_styles(&design, &document)
        .into_iter()
        .map(|finding| finding.message)
        .collect();
    assert_eq!(unused, ["design style \"mine\" is not selected by any div"]);
    let notes = docx_shadowed(&design, &reference);
    assert!(notes.is_empty(), "{notes:?}");

    let design = with_layer_0(json!({
        "page": {"margin": "1in"},
        "text": {"size": "12pt"},
        "styles": {"Heading 1": {"size": "2em"}},
    }));
    let notes = docx_shadowed(&design, &reference);
    assert_eq!(notes.len(), 1, "{notes:?}");
    let message = &notes[0].message;
    assert!(message.contains("page setup"), "{message}");
    assert!(!message.contains("header/footer"), "{message}");
    assert!(message.contains("document defaults"), "{message}");
    assert!(message.contains("styles: Heading 1"), "{message}");
}

/// The Windows-platform names (name ID, text) of an OpenType font's `name`
/// table.
fn font_names(data: &[u8]) -> Vec<(u16, String)> {
    let u16_at = |at: usize| u16::from_be_bytes([data[at], data[at + 1]]);
    let u32_at = |at: usize| {
        u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
    };
    let tables = usize::from(u16_at(4));
    let Some(record) = (0..tables)
        .map(|index| 12 + 16 * index)
        .find(|&record| &data[record..record + 4] == b"name")
    else {
        return Vec::new();
    };
    let table = u32_at(record + 8) as usize;
    let count = usize::from(u16_at(table + 2));
    let strings = table + usize::from(u16_at(table + 4));
    (0..count)
        .map(|index| table + 6 + 12 * index)
        .filter(|&record| u16_at(record) == 3)
        .map(|record| {
            let length = usize::from(u16_at(record + 8));
            let at = strings + usize::from(u16_at(record + 10));
            let units: Vec<u16> = data[at..at + length]
                .chunks(2)
                .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                .collect();
            (u16_at(record + 6), String::from_utf16_lossy(&units))
        })
        .collect()
}

/// Layer 0's `fonts.math` is Typst's alias of New Computer Modern Math:
/// an installed copy answers only to its name table's families, which
/// Word's `m:mathFont` and HTML's MathML stack name (design.md §0.4).
#[test]
fn the_math_fonts_installed_names_are_its_name_tables() {
    let design = Design::default().view(Domains::ALL).unwrap();
    let family = &design.fonts.math.as_ref().unwrap().family;
    let installed = writer::design::installed_families(family);
    let names = typst_assets::fonts()
        .map(font_names)
        .find(|names| {
            names.iter().any(|(id, name)| *id == 6 && name == "NewCMMath-Book")
        })
        .expect("typst-assets has New Computer Modern Math Book");
    let families: Vec<&str> = names
        .iter()
        .filter(|(id, _)| [1, 16].contains(id))
        .map(|(_, name)| name.as_str())
        .collect();
    assert_eq!(installed, ["NewComputerModernMath", "NewComputerModern Math"]);
    for name in installed {
        assert!(families.contains(name), "{name}: {families:?}");
    }
    assert!(names.iter().all(|(_, name)| name != family), "{names:?}");
    assert!(writer::design::installed_families("STIX Two Math").is_empty());
}

const MM: f64 = 72.0 / 25.4;

/// T116 switches the page furniture on: the page-number footer, the print
/// mode and the Header and Footer styles, with no offset of layer 0's own
/// (D37, C66).
#[test]
fn the_page_furniture_is_applied_without_offsets() {
    assert!(APPLIED.contains(Domains::PAGE_NUMBERS));
    assert!(APPLIED.contains(APPLIED.needs()));
    let table = defaults::layer(APPLIED).table;
    let mut keys: Vec<_> = table["page"].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["footer", "margin", "paper", "print"]);
    let design = defaults::builtin();
    assert_eq!(design.page.header_offset, None);
    assert_eq!(design.page.footer_offset, None);
    assert_eq!(design.page.header, None);
    let footer = design.page.footer.as_ref().unwrap();
    assert_eq!(footer.first, footer.rest);
    let footer = footer.rest.as_ref().unwrap();
    assert_eq!(footer.lines[0].text, "{page}");
    assert_eq!(footer.align, Align::Center);
    close(design.styles["Footer"].size, 8.5);
    close(design.styles["Header"].size, 11.0);
    assert_eq!(design.styles["Footer"].font, None);
    assert_eq!(design.styles["Header"].font, None);
    let json = design.to_json(PathMode::Real);
    assert_eq!(json["page"]["header_offset"], Value::Null);
    assert_eq!(json["page"]["footer_offset"], Value::Null);
}

/// D37: an unset offset is half of that side's margin, layer 0's where the
/// design sets none; an explicit offset is kept as given.
#[test]
fn an_unset_offset_is_half_of_its_margin() {
    let (header, footer) = defaults::builtin().page.offsets();
    close(Some(header), 12.5 * MM);
    close(Some(footer), 12.5 * MM);
    let design = merge(&[
        defaults::layer(APPLIED),
        front(json!({"page": {"margin": {"top": "40mm", "bottom": "10mm"}}})),
    ])
    .unwrap();
    let (header, footer) = design.page.offsets();
    close(Some(header), 20.0 * MM);
    close(Some(footer), 5.0 * MM);
    let design = merge(&[
        defaults::layer(APPLIED),
        front(json!({"page": {"margin": {"bottom": "10mm"},
            "header_offset": "3mm", "footer_offset": "9mm"}})),
    ])
    .unwrap();
    let (header, footer) = design.page.offsets();
    close(Some(header), 3.0 * MM);
    close(Some(footer), 9.0 * MM);
    let (header, footer) = merge(&[front(json!({"text": {"size": "10pt"}}))])
        .unwrap()
        .page
        .offsets();
    close(Some(header), 12.5 * MM);
    close(Some(footer), 12.5 * MM);
    // The letter's offsets are its own: 17 mm and 10 mm.
    let opts = BuildOptions::new(
        root().join("tests/fixtures/design/letter/letter.md"),
    );
    let letter = pipeline::prepare(&opts).unwrap().design;
    let (header, footer) = letter.page.offsets();
    close(Some(header), 17.0 * MM);
    close(Some(footer), 10.0 * MM);
}

/// D38: a slot with content from a layer above layer 0 replaces layer 0's
/// slot whole; an empty slot clears it; an empty variant clears that
/// variant of layer 0's slot; a theme over a theme still deep-merges.
#[test]
fn a_users_slot_replaces_layer_0s_whole() {
    let theme = |file: &str, value: Value| {
        layer(value, Origin::Theme { file: file.into() })
    };
    let footer = |layers: &[Layer<'_>]| {
        let mut all = vec![defaults::layer(APPLIED)];
        all.extend_from_slice(layers);
        merge(&all).unwrap().page.footer.unwrap()
    };
    // The user's lines, with none of layer 0's centring or page number.
    let slot = footer(&[front(json!({"page": {"footer": {"lines": ["x"]}}}))]);
    let rest = slot.rest.unwrap();
    assert_eq!(rest.lines.len(), 1);
    assert_eq!(rest.lines[0].text, "x");
    assert_eq!(rest.align, Align::Left);
    // A slot that sets only a colour has no lines left.
    let slot =
        footer(&[front(json!({"page": {"footer": {"color": "accent"}}}))]);
    assert!(slot.rest.is_none_or(|rest| rest.lines.is_empty()));
    // A non-empty variant is content too: the other variant is not
    // layer 0's.
    let first = json!({"page": {"footer": {"first": {"lines": ["one"]}}}});
    let slot = footer(&[front(first)]);
    assert_eq!(slot.first.unwrap().lines[0].text, "one");
    assert!(slot.rest.is_none_or(|rest| rest.lines.is_empty()));
    // An empty slot clears; an empty variant clears that variant only.
    let slot = footer(&[front(json!({"page": {"footer": {}}}))]);
    assert_eq!(slot, Default::default());
    let slot = footer(&[front(json!({"page": {"footer": {"first": {}}}}))]);
    assert_eq!(slot.first, None);
    let rest = slot.rest.unwrap();
    assert_eq!(
        (rest.lines[0].text.as_str(), rest.align),
        ("{page}", Align::Center)
    );
    // A theme over a theme deep-merges: the second keeps the first's lines
    // and alignment, and the project's empty variant clears page 1's.
    let slot = footer(&[
        theme(
            "/a/theme.toml",
            json!({"page": {"footer": {
            "lines": ["a"], "align": "right"}}}),
        ),
        theme("/b/theme.toml", json!({"page": {"footer": {"size": "9pt"}}})),
        layer(
            json!({"page": {"footer": {"first": {}}}}),
            Origin::ProjectFile("/p/writer.toml".into()),
        ),
    ]);
    assert_eq!(slot.first, None);
    let rest = slot.rest.unwrap();
    assert_eq!(rest.lines[0].text, "a");
    assert_eq!(rest.align, Align::Right);
    close(rest.size, 9.0);
    // An earlier user layer that only empties a variant leaves layer 0's
    // slot below, so a later user slot still replaces it whole and keeps
    // that empty variant, in either layer order.
    for variant in ["first", "rest"] {
        let lines = json!({"page": {"footer": {"lines": ["Page {page}"]}}});
        let slot = footer(&[
            theme("/a/theme.toml", json!({"page": {"footer": {variant: {}}}})),
            layer(lines, Origin::ProjectFile("/p/writer.toml".into())),
        ]);
        let (gone, kept) = if variant == "first" {
            (slot.first, slot.rest)
        } else {
            (slot.rest, slot.first)
        };
        assert_eq!(gone, None, "{variant}");
        let kept = kept.unwrap();
        assert_eq!(kept.lines[0].text, "Page {page}", "{variant}");
        assert_eq!(kept.align, Align::Left, "{variant}");
    }
    let slot = footer(&[
        layer(
            json!({"page": {"footer": {"first": {}}}}),
            Origin::ProjectFile("/p/writer.toml".into()),
        ),
        front(json!({"page": {"footer": {"lines": ["x"]}}})),
    ]);
    assert_eq!(slot.first, None);
    let rest = slot.rest.unwrap();
    assert_eq!((rest.lines[0].text.as_str(), rest.align), ("x", Align::Left));
    // The letter's footer is its own: left-aligned, its four lines and two
    // right lines, its rule; as it was without layer 0.
    let opts = BuildOptions::new(
        root().join("tests/fixtures/design/letter/letter.md"),
    );
    let letter = pipeline::prepare(&opts).unwrap().design;
    let without = letter.view(Domains::NONE).unwrap();
    let slot = letter.page.footer.as_ref().unwrap();
    assert_eq!(slot.first, slot.rest);
    let rest = slot.rest.as_ref().unwrap();
    let own = without.page.footer.unwrap().rest.unwrap();
    assert_eq!(rest.align, Align::Left);
    assert_eq!(rest.lines, own.lines);
    assert_eq!(rest.right_lines, own.right_lines);
    assert_eq!(rest.rule, own.rule);
    assert_eq!(rest.lines.len(), 4);
    assert_eq!(rest.right_lines.len(), 2);
    assert!(!letter.is_builtin(&["page", "footer"]));
    assert!(!letter.is_user(&["page", "footer", "align"]));
}

/// D70: a header's or footer's lines take the `Header` or `Footer` style's
/// size and colour unless the slot sets its own, so one value sets both,
/// layer 0's footer and a user's slot alike.
#[test]
fn a_slot_without_a_size_takes_its_styles() {
    let resolve = |value: Value| {
        merge(&[defaults::layer(APPLIED), front(value)]).unwrap()
    };
    let styles = json!({
        "styles": {
            "Footer": {"size": "10pt", "color": "accent"},
            "Header": {"size": "9pt"}
        }
    });
    let design = resolve(styles.clone());
    let footer = design.page.footer.as_ref().unwrap().rest.clone().unwrap();
    close(footer.size, 10.0);
    assert_eq!(footer.color, design.colors.accent);
    let mut slots = styles;
    slots["page"] = json!({
        "header": {"lines": ["Head"]},
        "footer": {"lines": ["Own"], "size": "7pt", "color": "text"}
    });
    let design = resolve(slots);
    let header = design.page.header.as_ref().unwrap().rest.clone().unwrap();
    close(header.size, 9.0);
    // Layer 0's Header style is in the text's colour.
    assert_eq!(header.color, design.colors.text);
    let footer = design.page.footer.as_ref().unwrap().rest.clone().unwrap();
    close(footer.size, 7.0);
    assert_eq!(footer.color, design.colors.text);
    // Without the styles a slot has no size or colour of its own: each
    // format sets the text around it.
    let bare = merge(&[front(json!({"page": {"footer": {"lines": ["x"]}}}))]);
    let footer = bare.unwrap().page.footer.unwrap().rest.unwrap();
    assert_eq!((footer.size, footer.color), (None, None));
}

/// D38: `dump --design --defaults` shows the slots as the backends see
/// them, the document keys filled, and no offset of layer 0's.
#[test]
fn dump_design_defaults_shows_the_filled_furniture() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(
        &input,
        concat!(
            "---\ntitle: The Title\ndesign:\n  page:\n    header:\n",
            "      lines: ['{title}, {page}']\n---\n# Test\n",
        ),
    )
    .unwrap();
    for flags in
        [&["dump", "--design", "--defaults"][..], &["dump", "--design"]]
    {
        let output = writer()
            .args(flags)
            .arg(&input)
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let value: Value = serde_json::from_slice(&output).unwrap();
        let design = value.get("design").unwrap_or(&value);
        let header = &design["page"]["header"]["rest"]["lines"][0]["text"];
        assert_eq!(header, "The Title, {page}", "{flags:?}");
        let footer = &design["page"]["footer"]["rest"]["lines"][0]["text"];
        assert_eq!(footer, "{page}", "{flags:?}");
        assert_eq!(design["page"]["footer_offset"], Value::Null, "{flags:?}");
    }
}
