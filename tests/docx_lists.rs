//! Lists, block quotes, definitions and rules in Word follow the built-in
//! design (design.md §0.4, T112; R13 §3.4 M4 and M11): tight items in
//! `List Item` S apart, the last item P above what follows, the text I per
//! level with the marker right-aligned G before it, Block Text's text after
//! its border and gap (D26), and the rule an exact line under a top border.
//! At layer 0's 11 pt: S 55 twips, P 253, I 605 and G 165.

use std::io::{Cursor, Read};

use writer::docx::{DocxOptions, Picture, Renderer, ValidateOptions};
use writer::error::{Error, Result};
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions};

struct NoRenderer;

impl Renderer for NoRenderer {
    fn equation(
        &mut self, _: &str, _: MathDialect, _: bool,
    ) -> Result<Picture> {
        Err(Error::Other("no equations in this fixture".into()))
    }
    fn image(
        &mut self, _: &[u8], _: &str, _: Option<f64>, _: Option<&str>,
    ) -> Result<Picture> {
        Err(Error::Other("no images in this fixture".into()))
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no equations in this fixture".into()))
    }
}

/// The document, styles and numbering parts of `body` built under the
/// configuration `config`.
struct Parts {
    document: String,
    styles: String,
    numbering: String,
}

fn build(config: &str, body: &str) -> Parts {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    let input = dir.path().join("doc.md");
    std::fs::write(&input, body).unwrap();
    let prepared = pipeline::prepare(&BuildOptions::new(input)).unwrap();
    let output = writer::docx::write(
        &prepared.document,
        &prepared.assets,
        &mut NoRenderer,
        &DocxOptions {
            design: &prepared.design,
            config: &prepared.config,
            reference: None,
            source_date_epoch: Some("0".into()),
            all_styles: false,
        },
    )
    .unwrap();
    let violations = writer::docx::validate(
        &output.bytes,
        &ValidateOptions { builtin_styles: true },
    );
    assert!(violations.is_empty(), "{violations:#?}");
    let mut archive = zip::ZipArchive::new(Cursor::new(&output.bytes)).unwrap();
    let mut part = |name: &str| {
        let mut xml = String::new();
        archive.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
        xml
    };
    Parts {
        document: part("word/document.xml"),
        styles: part("word/styles.xml"),
        numbering: part("word/numbering.xml"),
    }
}

/// The paragraph whose first text run starts with `text`.
fn paragraph<'a>(document: &'a str, text: &str) -> &'a str {
    let marker = format!("xml:space=\"preserve\">{text}");
    let at = document
        .find(&marker)
        .unwrap_or_else(|| panic!("no paragraph starts with {text:?}"));
    let start = document[..at].rfind("<w:p>").unwrap();
    let end = at + document[at..].find("</w:p>").unwrap();
    &document[start..end]
}

/// The properties of the paragraph whose first text starts with `text`,
/// without the enclosing `w:pPr` tags.
fn props<'a>(document: &'a str, text: &str) -> &'a str {
    paragraph(document, text)
        .split_once("<w:pPr>")
        .and_then(|(_, rest)| rest.split_once("</w:pPr>"))
        .map_or("", |(props, _)| props)
}

/// The style whose id is `id`, from its opening tag to its end.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let marker = format!("w:styleId=\"{id}\"");
    let at = styles.find(&marker).unwrap_or_else(|| panic!("no style {id}"));
    let start = styles[..at].rfind("<w:style ").unwrap();
    let end = at + styles[at..].find("</w:style>").unwrap();
    &styles[start..end]
}

/// The level `level` of the abstract list `id` in `numbering.xml`.
fn level<'a>(numbering: &'a str, id: &str, level: usize) -> &'a str {
    let marker = format!("<w:abstractNum w:abstractNumId=\"{id}\">");
    let abstract_num = &numbering[numbering.find(&marker).unwrap()..];
    let abstract_num =
        &abstract_num[..abstract_num.find("</w:abstractNum>").unwrap()];
    let marker = format!("<w:lvl w:ilvl=\"{level}\">");
    let at = abstract_num.find(&marker).unwrap();
    let end = at + abstract_num[at..].find("</w:lvl>").unwrap();
    &abstract_num[at + marker.len()..end]
}

#[test]
fn tight_items_take_list_item_and_the_last_one_keeps_p() {
    let parts = build(
        "",
        concat!(
            "Before\n\n",
            "- Alpha\n- Beta\n  - Gamma\n  - Delta\n- Epsilon\n\n",
            "After\n",
        ),
    );
    // M4 (D17, C3): before 0 and after S, written from
    // `[design.lists] tight_spacing`, the only key for it.
    assert!(
        style(&parts.styles, "ListItem").ends_with(concat!(
            "<w:name w:val=\"List Item\"/><w:basedOn w:val=\"BodyText\"/>",
            "<w:pPr><w:spacing w:before=\"0\" w:after=\"55\"/></w:pPr>",
        )),
        "{}",
        style(&parts.styles, "ListItem")
    );
    for (item, ilvl) in [("Alpha", 0), ("Beta", 0), ("Gamma", 1), ("Delta", 1)]
    {
        let props = props(&parts.document, item);
        assert!(
            props.starts_with(&format!(
                "<w:pStyle w:val=\"ListItem\"/><w:numPr><w:ilvl w:val=\"{ilvl}\"/>"
            )),
            "{item}: {props}"
        );
        assert!(!props.contains("<w:spacing"), "{item}: {props}");
        assert!(!props.contains("<w:ind"), "{item}: {props}");
    }
    // The last item of a top-level list is P above what follows, as the
    // list block's own space after is in HTML and the PDF.
    assert!(
        props(&parts.document, "Epsilon")
            .ends_with("<w:spacing w:after=\"253\"/>"),
        "{}",
        props(&parts.document, "Epsilon")
    );
    // Compact is layer 0's table-cell style since T114: written with the
    // other built-in styles, taken by no list item.
    assert!(!parts.document.contains("<w:pStyle w:val=\"Compact\"/>"));
}

#[test]
fn every_level_puts_its_marker_right_aligned_g_before_the_text() {
    let parts = build("", "- Bullet\n\n1. Number\n");
    for (id, ordered) in [("991", false), ("99411", true)] {
        for k in 0..9 {
            let left = 605 * (k + 1);
            let marker = if ordered {
                format!(
                    "<w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/>\
                     <w:lvlText w:val=\"%{}.\"/>",
                    k + 1
                )
            } else {
                // D24 and C1: the design's bullets by level, cycling.
                let bullet = ["•", "◦", "‣"][k % 3];
                format!(
                    "<w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"{bullet}\"/>"
                )
            };
            let expected = format!(
                "{marker}<w:lvlJc w:val=\"right\"/><w:pPr><w:tabs>\
                 <w:tab w:val=\"num\" w:pos=\"{left}\"/></w:tabs>\
                 <w:ind w:left=\"{left}\" w:hanging=\"165\"/></w:pPr>"
            );
            assert_eq!(level(&parts.numbering, id, k), expected, "{id} {k}");
        }
    }
    // C2: no level has run properties, so every marker takes the
    // paragraph's font, the body font's own bullets and digits.
    assert!(!parts.numbering.contains("<w:rPr>"));
    assert!(!parts.numbering.contains("Symbol"));
}

#[test]
fn levels_follow_the_designs_lists() {
    let parts = build(
        concat!(
            "[design.lists]\nindent = '20pt'\nmarker_gap = '5pt'\n",
            "bullets = ['–']\ntight_spacing = '1pt'\n",
        ),
        "- Bullet\n- Next\n",
    );
    assert_eq!(
        level(&parts.numbering, "991", 1),
        "<w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"–\"/>\
         <w:lvlJc w:val=\"right\"/><w:pPr><w:tabs>\
         <w:tab w:val=\"num\" w:pos=\"800\"/></w:tabs>\
         <w:ind w:left=\"800\" w:hanging=\"100\"/></w:pPr>"
    );
    assert!(
        style(&parts.styles, "ListItem")
            .contains("<w:spacing w:before=\"0\" w:after=\"20\"/>")
    );
}

#[test]
fn a_task_box_replaces_the_bullet_in_a_right_tab() {
    let parts = build("", "- [ ] Open\n- [x] Done\n\nAfter\n");
    // D25: no number; the box right-aligned at the tab G before the text,
    // the text at I.
    let open = paragraph(&parts.document, "Open");
    assert!(
        open.starts_with(concat!(
            "<w:p><w:pPr><w:pStyle w:val=\"ListItem\"/><w:tabs>",
            "<w:tab w:val=\"right\" w:pos=\"440\"/></w:tabs>",
            "<w:ind w:left=\"605\" w:hanging=\"605\"/></w:pPr>",
            "<w:r><w:tab/></w:r><w:r><w:rPr>",
            "<w:rFonts w:ascii=\"Segoe UI Symbol\" w:hAnsi=\"Segoe UI Symbol\"/>",
            "<w:sz w:val=\"18\"/><w:szCs w:val=\"18\"/></w:rPr>",
            "<w:t xml:space=\"preserve\">☐</w:t></w:r><w:r><w:tab/></w:r>",
        )),
        "{open}"
    );
    assert!(!open.contains("<w:numPr>"));
    let done = paragraph(&parts.document, "Done");
    assert!(done.contains("☒"), "{done}");
    assert!(done.contains("<w:spacing w:after=\"253\"/>"), "{done}");
}

#[test]
fn block_text_puts_its_text_after_the_border_and_gap() {
    let parts = build("", "Before\n\n> One\n>\n> > Two\n>\n> Three\n\nAfter\n");
    // D26: the text at indent + width + gap = 0 + 30 + 275 twips; the gap
    // less Word's 1.4 pt border offset in whole points (12.35 pt → 12).
    assert!(
        style(&parts.styles, "BlockText").contains(concat!(
            "<w:pPr><w:pBdr><w:left w:val=\"single\" w:sz=\"12\" ",
            "w:space=\"12\" w:color=\"C8C9C3\"/></w:pBdr>",
            "<w:ind w:left=\"305\" w:right=\"0\"/></w:pPr>",
            "<w:rPr><w:color w:val=\"5C626D\"/></w:rPr>",
        )),
        "{}",
        style(&parts.styles, "BlockText")
    );
    assert_eq!(
        props(&parts.document, "One"),
        "<w:pStyle w:val=\"BlockText\"/>"
    );
    // C5: a nested quote steps one more indent + width + gap.
    assert_eq!(
        props(&parts.document, "Two"),
        "<w:pStyle w:val=\"BlockText\"/><w:ind w:left=\"610\"/>"
    );
    assert_eq!(
        props(&parts.document, "Three"),
        "<w:pStyle w:val=\"BlockText\"/>"
    );
}

#[test]
fn a_list_in_a_quote_starts_at_the_quotes_text() {
    let parts = build("", "> Quote\n>\n> - Alpha\n> - Beta\n\nAfter\n");
    // C10: the container's left plus I, the marker G before it, and the
    // items' spaces direct, since they keep the quote's style.
    let tabs = concat!(
        "<w:tabs><w:tab w:val=\"clear\" w:pos=\"605\"/>",
        "<w:tab w:val=\"num\" w:pos=\"910\"/></w:tabs>",
    );
    for (item, after) in [("Alpha", 55), ("Beta", 253)] {
        assert!(
            props(&parts.document, item).ends_with(&format!(
                "{tabs}<w:spacing w:before=\"0\" w:after=\"{after}\"/>\
                 <w:ind w:left=\"910\" w:hanging=\"165\"/>"
            )),
            "{item}: {}",
            props(&parts.document, item)
        );
    }
}

#[test]
fn definitions_and_the_rule_follow_the_design() {
    let parts = build("", "Term\n:   Description\n\nBefore\n\n---\n\nAfter\n");
    // C7: the term sits on its description, which is S below it and P
    // above what follows.
    assert!(
        style(&parts.styles, "DefinitionTerm")
            .contains("<w:spacing w:before=\"0\" w:after=\"0\"/>")
    );
    assert!(
        style(&parts.styles, "Definition").ends_with(
            "<w:pPr><w:spacing w:before=\"55\"/><w:ind w:left=\"330\"/></w:pPr>"
        ),
        "{}",
        style(&parts.styles, "Definition")
    );
    // C8: a top border on an exact line of 1 pt, whose height comes off
    // the space after: 2em above the line, 2em below it.
    assert!(
        style(&parts.styles, "HorizontalRule").ends_with(concat!(
            "<w:pPr><w:pBdr><w:top w:val=\"single\" w:sz=\"6\" w:space=\"0\" ",
            "w:color=\"C8C9C3\"/></w:pBdr><w:spacing w:before=\"440\" ",
            "w:after=\"420\" w:line=\"20\" w:lineRule=\"exact\"/></w:pPr>",
            "<w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr>",
        )),
        "{}",
        style(&parts.styles, "HorizontalRule")
    );
}

#[test]
fn a_larger_space_before_after_a_rule_gives_up_the_rules_line() {
    let parts = build(
        "",
        concat!(
            "Before\n\n***\n\n# Heading\n\n",
            "- Item\n\n  ***\n\n# Second\n\n***\n\nAfter\n",
        ),
    );
    // C8: Word adds the rule's exact line (20 twips) to the larger of its
    // space after (420) and the next paragraph's space before, where HTML
    // and the PDF hold the larger of 2em (440) and the space before. A
    // heading's 820 is the larger, so it gives up the line: 800, after a
    // rule at the top level or at the end of an item. A space before
    // under the rule's space after stays as it is.
    assert!(style(&parts.styles, "Heading1").contains("w:before=\"820\""));
    for heading in ["Heading", "Second"] {
        let props = props(&parts.document, heading);
        assert!(
            props.starts_with(concat!(
                "<w:pStyle w:val=\"Heading1\"/>",
                "<w:spacing w:before=\"800\"/>",
            )),
            "{heading}: {props}"
        );
    }
    let props = props(&parts.document, "After");
    assert!(!props.contains("<w:spacing"), "{props}");
}

#[test]
fn a_tight_list_in_a_loose_item_ends_p_above_what_follows() {
    let parts = build(
        "",
        concat!(
            "- LooseA\n\n  - TightA\n  - TightB\n\n  Continued\n\n",
            "- LooseB\n\n  - TightC\n  - TightD\n\n",
            "- LooseC\n  - TightE\n  - TightF\n\nAfter\n",
        ),
    );
    // M4: the loose item's paragraphs are P apart, so the tight list in it
    // ends P above the continuation, the next item or what follows the
    // list, as its block's space after does in HTML and the PDF.
    for item in ["TightB", "TightD", "TightF"] {
        assert!(
            props(&parts.document, item)
                .ends_with("<w:spacing w:after=\"253\"/>"),
            "{item}: {}",
            props(&parts.document, item)
        );
    }
    for item in ["TightA", "TightC", "TightE"] {
        let props = props(&parts.document, item);
        assert!(!props.contains("<w:spacing"), "{item}: {props}");
    }
}

#[test]
fn a_loose_list_in_a_tight_item_keeps_body_paragraphs() {
    let parts = build(
        "",
        concat!(
            "- OuterA\n  - LooseA\n\n  - LooseB\n- OuterB\n",
            "  - OneA\n\n    OneB\n- OuterC\n- OuterD\n\nAfter\n",
        ),
    );
    // M4: the innermost list decides. A loose list's paragraphs are body
    // paragraphs P apart, nested in a tight item too, so its last one is P
    // above the next outer item, as in HTML and the PDF; the tight items
    // around it stay `List Item`, S apart.
    for item in ["OuterA", "OuterB", "OuterC"] {
        let props = props(&parts.document, item);
        assert!(
            props.starts_with("<w:pStyle w:val=\"ListItem\"/>"),
            "{item}: {props}"
        );
        assert!(!props.contains("<w:spacing"), "{item}: {props}");
    }
    for (item, style) in [
        ("LooseA", "FirstParagraph"),
        ("LooseB", "FirstParagraph"),
        ("OneA", "FirstParagraph"),
        ("OneB", "BodyText"),
    ] {
        let props = props(&parts.document, item);
        assert!(
            props.starts_with(&format!("<w:pStyle w:val=\"{style}\"/>")),
            "{item}: {props}"
        );
        assert!(!props.contains("<w:spacing"), "{item}: {props}");
    }
}

#[test]
fn a_tight_lists_last_item_takes_p_when_p_is_below_s() {
    // M4 with P (2 pt, 40 twips) below S (55): the last item is P above
    // what follows, not the larger of the two, as the list block's space
    // after is in HTML and the PDF.
    let parts = build(
        "[design.text]\nparagraph_spacing = '2pt'\n",
        "- Alpha\n- Beta\n\nAfter\n\n> Quote\n>\n> - Gamma\n> - Delta\n\nEnd\n",
    );
    assert!(
        props(&parts.document, "Beta").ends_with("<w:spacing w:after=\"40\"/>"),
        "{}",
        props(&parts.document, "Beta")
    );
    assert!(
        props(&parts.document, "Delta")
            .contains("<w:spacing w:before=\"0\" w:after=\"40\"/>"),
        "{}",
        props(&parts.document, "Delta")
    );
}

#[test]
fn an_ordered_lists_items_after_a_task_keep_their_ordinals() {
    let parts = build("", "1. [ ] Open\n2. [x] Done\n3. Plain\n4. Four\n");
    // D25: the box replaces the number; the item after the tasks starts a
    // new instance at its own ordinal, and the next one continues it.
    for item in ["Open", "Done"] {
        let props = props(&parts.document, item);
        assert!(!props.contains("<w:numPr>"), "{item}: {props}");
    }
    let num_id = |item: &str| {
        let props = props(&parts.document, item);
        let (_, rest) = props
            .split_once("<w:numId w:val=\"")
            .unwrap_or_else(|| panic!("{item} is not numbered: {props}"));
        rest[..rest.find('"').unwrap()].to_string()
    };
    let plain = num_id("Plain");
    assert_eq!(num_id("Four"), plain);
    let marker = format!("<w:num w:numId=\"{plain}\">");
    let num = &parts.numbering[parts.numbering.find(&marker).unwrap()..];
    let num = &num[..num.find("</w:num>").unwrap()];
    assert!(
        num.contains(concat!(
            "<w:abstractNumId w:val=\"99411\"/><w:lvlOverride w:ilvl=\"0\">",
            "<w:startOverride w:val=\"3\"/></w:lvlOverride>",
        )),
        "{num}"
    );
}

#[test]
fn a_task_box_keeps_its_tab_inside_the_indent_with_no_marker_gap() {
    let parts = build(
        "[design.lists]\nmarker_gap = '0pt'\n",
        "- [ ] Open\n  - [ ] Nested\n",
    );
    // D25 with G 0: the box's right tab one twip before the text, as Word
    // drops a tab at the hanging indent's own position.
    for (item, tab, left) in [("Open", 604, 605), ("Nested", 1209, 1210)] {
        let props = props(&parts.document, item);
        let tab = format!("<w:tab w:val=\"right\" w:pos=\"{tab}\"/>");
        let ind = format!("<w:ind w:left=\"{left}\" w:hanging=\"605\"/>");
        assert!(props.contains(&tab), "{item}: {props}");
        assert!(props.contains(&ind), "{item}: {props}");
    }
}

#[test]
fn a_nested_task_box_hangs_one_indent() {
    let parts = build("", "- Parent\n    - [ ] Nested\n\nAfter\n");
    // D25: the first line starts at the parent's text, the box G before the
    // nested text at 2 I.
    let props = props(&parts.document, "Nested");
    assert!(
        props.contains("<w:tab w:val=\"right\" w:pos=\"1045\"/>"),
        "{props}"
    );
    assert!(
        props.contains("<w:ind w:left=\"1210\" w:hanging=\"605\"/>"),
        "{props}"
    );
}

#[test]
fn blocks_in_a_quote_start_at_the_quotes_text() {
    let parts = build(
        "",
        concat!(
            "> Quote\n>\n> Term\n> : Desc\n>\n> ***\n>\n",
            "> ```\n> Code\n> ```\n>\n> # Heading\n\nAfter\n",
        ),
    );
    // Exception 7: a term, a description, a rule, code and a heading keep
    // their own styles in a quote, inset by the quote's text (305 twips),
    // the description by its own indent (330) beyond it. Word draws a
    // border per paragraph, so each but the rule, which has a border of its
    // own, carries the quote's bar at its own indent: a description's bar
    // steps in, and the bar breaks at the rule.
    let bar = concat!(
        "<w:pBdr><w:left w:val=\"single\" w:sz=\"12\" w:space=\"12\" ",
        "w:color=\"C8C9C3\"/></w:pBdr>",
    );
    for (text, style, left) in
        [("Term", "DefinitionTerm", 305), ("Desc", "Definition", 635)]
    {
        assert_eq!(
            props(&parts.document, text),
            format!(
                "<w:pStyle w:val=\"{style}\"/>{bar}<w:ind w:left=\"{left}\"/>"
            ),
        );
    }
    // C20: the quote's bar is the code box's left side, its space grown by
    // the box's padding (9.5 pt, held in whole points: 10), as is the
    // text's indent; the top, bottom and right sides are the box's.
    assert_eq!(
        props(&parts.document, "Code"),
        concat!(
            "<w:pStyle w:val=\"SourceCode\"/><w:pBdr>",
            "<w:top w:val=\"single\" w:sz=\"4\" w:space=\"9\" ",
            "w:color=\"F2F1EC\"/>",
            "<w:left w:val=\"single\" w:sz=\"12\" w:space=\"22\" ",
            "w:color=\"C8C9C3\"/>",
            "<w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"9\" ",
            "w:color=\"F2F1EC\"/>",
            "<w:right w:val=\"single\" w:sz=\"2\" w:space=\"8\" ",
            "w:color=\"F2F1EC\"/></w:pBdr>",
            "<w:ind w:left=\"505\" w:right=\"190\"/>",
        ),
    );
    // C9: the heading ends the quote, so it has the quote's space after.
    assert_eq!(
        props(&parts.document, "Heading"),
        format!(
            "<w:pStyle w:val=\"Heading1\"/>{bar}\
             <w:spacing w:after=\"253\"/><w:ind w:left=\"305\"/>"
        ),
    );
    assert_eq!(
        props(&parts.document, "Quote"),
        "<w:pStyle w:val=\"BlockText\"/>"
    );
    let rule = "<w:pStyle w:val=\"HorizontalRule\"/><w:ind w:left=\"305\"/>";
    assert!(parts.document.contains(rule), "{}", parts.document);
    assert_eq!(
        props(&parts.document, "After"),
        "<w:pStyle w:val=\"FirstParagraph\"/>"
    );
}

/// The properties of the rule paragraphs, in order.
fn rules(document: &str) -> Vec<&str> {
    let marker = "<w:pPr><w:pStyle w:val=\"HorizontalRule\"/>";
    document
        .match_indices(marker)
        .map(|(at, _)| {
            let start = at + "<w:pPr>".len();
            let end = start + document[start..].find("</w:pPr>").unwrap();
            &document[start..end]
        })
        .collect()
}

#[test]
fn a_quotes_first_and_last_blocks_give_way_to_its_spaces() {
    // C9: a quote's spaces are its outer spaces, as HTML's `blockquote >
    // :first-child` and `:last-child` and the PDF's block have them. A
    // heading or a rule at a quote's top takes Block Text's space before
    // (0 at layer 0) in place of its own, and at its end Block Text's space
    // after (P, 253 twips), less a rule's exact line (20). A rule there
    // still hands its line to a larger space before after it (C8).
    let parts = build(
        "",
        concat!(
            "Before\n\n> ***\n>\n> QuoteA\n\nMiddle\n\n",
            "> QuoteB\n>\n> ***\n\nAfterRule\n\n",
            "> # HeadTop\n>\n> QuoteC\n\n",
            "> QuoteD\n>\n> # HeadEnd\n\nAfterHead\n\n",
            "> QuoteE\n>\n> ***\n\n# Next\n",
        ),
    );
    let rule = |spacing: &str| {
        format!(
            "<w:pStyle w:val=\"HorizontalRule\"/><w:spacing {spacing}/>\
             <w:ind w:left=\"305\"/>"
        )
    };
    assert_eq!(
        rules(&parts.document),
        [
            rule("w:before=\"0\""),
            rule("w:after=\"233\""),
            rule("w:after=\"233\"")
        ]
    );
    let bar = concat!(
        "<w:pBdr><w:left w:val=\"single\" w:sz=\"12\" w:space=\"12\" ",
        "w:color=\"C8C9C3\"/></w:pBdr>",
    );
    assert_eq!(
        props(&parts.document, "HeadTop"),
        format!(
            "<w:pStyle w:val=\"Heading1\"/>{bar}\
             <w:spacing w:before=\"0\"/><w:ind w:left=\"305\"/>"
        ),
    );
    assert_eq!(
        props(&parts.document, "HeadEnd"),
        format!(
            "<w:pStyle w:val=\"Heading1\"/>{bar}\
             <w:spacing w:after=\"253\"/><w:ind w:left=\"305\"/>"
        ),
    );
    for quote in ["QuoteA", "QuoteB", "QuoteC", "QuoteD", "QuoteE"] {
        assert_eq!(
            props(&parts.document, quote),
            "<w:pStyle w:val=\"BlockText\"/>",
            "{quote}"
        );
    }
    for text in ["Middle", "AfterRule", "AfterHead"] {
        let props = props(&parts.document, text);
        assert!(!props.contains("<w:spacing"), "{text}: {props}");
    }
    assert_eq!(
        props(&parts.document, "Next"),
        "<w:pStyle w:val=\"Heading1\"/><w:spacing w:before=\"800\"/>"
    );
    // The rule's space after is the quote's, so a space before between
    // the two (15 pt, 300 twips, over 233 and under the style's 420) gives
    // up the line too.
    let parts = build(
        "[design.styles.\"Heading 2\"]\nspace_before = '15pt'\n",
        "> Quote\n>\n> ***\n\n## Small\n",
    );
    assert_eq!(
        props(&parts.document, "Small"),
        "<w:pStyle w:val=\"Heading2\"/><w:spacing w:before=\"280\"/>"
    );
}

#[test]
fn a_rule_that_ends_a_quote_at_any_depth_gives_up_its_line() {
    // C137: a rule that ends a quote's last loose item or last definition
    // takes Block Text's space after (P, 253 twips) less its exact line
    // (20), as a rule that ends the quote itself does (C9).
    let parts = build(
        "",
        concat!(
            "> QuoteA\n>\n> - ItemA\n>\n> - ItemB\n>\n>   ***\n\n",
            "AfterList\n\n",
            "> QuoteB\n>\n> Term\n> : Definition\n>\n>   ***\n\n",
            "AfterTerms\n",
        ),
    );
    let rules = rules(&parts.document);
    assert_eq!(rules.len(), 2);
    for rule in rules {
        assert!(rule.contains("<w:spacing w:after=\"233\"/>"), "{rule}");
    }
    for text in ["AfterList", "AfterTerms"] {
        let props = props(&parts.document, text);
        assert!(!props.contains("<w:spacing"), "{text}: {props}");
    }
}

#[test]
fn a_rule_that_ends_a_div_as_spaced_as_itself_gives_up_its_line() {
    // C137: a div whose space after equals the rule's own (2em, 420
    // twips) still takes its line off a rule that ends its last item;
    // only `rule_before` tells, since the spaces are equal.
    let parts = build(
        "[design.styles.box]\nspace_before = '21pt'\nspace_after = '21pt'\n",
        "::: box\nFirst\n\n- ItemA\n\n- ItemB\n\n  ***\n:::\n\nAfterList\n",
    );
    let rule = style(&parts.styles, "HorizontalRule");
    assert!(rule.contains("w:after=\"420\""), "{rule}");
    let rules = rules(&parts.document);
    assert_eq!(rules.len(), 1);
    assert!(rules[0].contains("<w:spacing w:after=\"400\"/>"), "{}", rules[0]);
    let props = props(&parts.document, "AfterList");
    assert!(!props.contains("<w:spacing"), "{props}");
}

/// The value (twips) of `key` in the `w:spacing` of `xml`, if any.
fn spacing(xml: &str, key: &str) -> Option<u32> {
    let (_, rest) = xml.split_once(&format!(" {key}=\""))?;
    rest[..rest.find('"')?].parse().ok()
}

#[test]
fn a_definition_that_ends_in_a_callout_a_table_or_a_rule_keeps_p_under_it() {
    // C151: P (30 pt, 600 twips) is over the callout's space after (1.5em,
    // 330), a table's and the rule's (2em, 420), so the next term stands P
    // below whatever ends a definition but the last, as the PDF's and
    // HTML's spacing between definitions has it.
    let config = "[design.text]\nparagraph_spacing = '30pt'\n";
    let parts = build(
        config,
        concat!(
            "TA1\n: DA1\n\n  > [!NOTE]\n  > DA2\n\nTA2\n: DA3\n\n",
            "Between\n\n",
            "TB1\n: DB1\n\n  | TH1 |\n  |-----|\n  | TD1 |\n\nTB2\n: DB2\n\n",
            "Between\n\n",
            "TC1\n: DC1\n\n  ***\n\nTC2\n: DC2\n",
        ),
    );
    // After the callout, its bottom padding under its last paragraph and
    // the padding and P above the term (C21).
    let padding = spacing(props(&parts.document, "DA2"), "w:after").unwrap();
    assert!(padding > 0 && padding < 330, "{padding}");
    assert_eq!(
        spacing(props(&parts.document, "TA2"), "w:before"),
        Some(padding + 600)
    );
    // After the table, the term holds P (C38).
    assert_eq!(spacing(props(&parts.document, "TB2"), "w:before"), Some(600));
    // The rule's space after is P less its exact line (20 twips, C8).
    let rules = rules(&parts.document);
    assert_eq!(rules.len(), 1);
    assert!(rules[0].contains("<w:spacing w:after=\"580\"/>"), "{}", rules[0]);
    let props = props(&parts.document, "TC2");
    assert!(!props.contains("w:before"), "{props}");
}

#[test]
fn a_term_holds_definitions_space_before_over_what_opens_its_description() {
    // C158: Word has no block for a description, so where a quote, a list
    // or code opens one, the term holds `Definition`'s space before (0.25em
    // of 11 pt, 55 twips) as its space after, as the PDF's separator and
    // HTML's `dd` margin stand it above the opening block; a paragraph
    // that opens it keeps its own.
    let parts = build(
        "",
        concat!(
            "TA1\n: > DA1\n\n", "TB1\n: - DB1\n\n",
            "TC1\n: ```\n  DC1\n  ```\n\n", "TD1\n: DD1\n",
        ),
    );
    for term in ["TA1", "TB1", "TC1"] {
        let props = props(&parts.document, term);
        assert_eq!(spacing(props, "w:after"), Some(55), "{term}: {props}");
    }
    let props = props(&parts.document, "TD1");
    assert_eq!(spacing(props, "w:after"), None, "{props}");
}
