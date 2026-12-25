//! A div of a design style is one block in Word (design.md §8.5): the
//! style's space keys are its outer margins, and its paragraphs keep their
//! own space between themselves.

use std::io::{Cursor, Read};

use writer::docx::{DocxOptions, Picture, Renderer, ValidateOptions};
use writer::error::{Error, Result};
use writer::ir::MathDialect;
use writer::pipeline::{self, BuildOptions};

const PNG: &[u8] = include_bytes!("fixtures/docx/images/dpi144.png");

const DESIGN: &str = concat!(
    "[design.text]\nparagraph_spacing = '10pt'\n",
    "[design.styles.Closing]\nspace_before = '17pt'\nspace_after = '23pt'\n",
    "[design.styles.Recipient]\nspace_after = '17pt'\n",
    "[design.styles.Plain]\nkeep_together = true\n",
);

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
        Err(Error::Other("PNG images need no renderer".into()))
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no equations in this fixture".into()))
    }
}

/// `word/document.xml` and `word/styles.xml` of `body` under `DESIGN` and
/// `extra` configuration.
fn build(extra: &str, body: &str) -> (String, String) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), format!("{DESIGN}{extra}"))
        .unwrap();
    std::fs::write(dir.path().join("pic.png"), PNG).unwrap();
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
    (part("word/document.xml"), part("word/styles.xml"))
}

/// The properties of the paragraph whose text starts with `text`, without
/// the enclosing `w:pPr` tags.
fn props<'a>(document: &'a str, text: &str) -> &'a str {
    let marker = format!("xml:space=\"preserve\">{text}");
    let at = document
        .find(&marker)
        .unwrap_or_else(|| panic!("no paragraph starts with {text:?}"));
    let paragraph = &document[document[..at].rfind("<w:p>").unwrap()..at];
    paragraph
        .split_once("<w:pPr>")
        .and_then(|(_, rest)| rest.split_once("</w:pPr>"))
        .map_or("", |(props, _)| props)
}

#[test]
fn paragraphs_of_one_div_keep_body_spacing_between_themselves() {
    let (document, styles) = build(
        "",
        concat!(
            "Before\n\n",
            ":::closing\nFirst\n\nMiddle\n\nLast\n:::\n\n",
            ":::closing\nAlone\n:::\n\n",
            ":::recipient\nName\n\nStreet\n:::\n\n",
            ":::plain\nOne\n\nTwo\n:::\n\nAfter\n",
        ),
    );
    // Body Text has no space before and 10 pt (200 twips) after under
    // `text.paragraph_spacing`. The div's own 17 pt and 23 pt stay on its
    // first and last paragraph, from the style.
    assert_eq!(
        props(&document, "First"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "Middle"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:before=\"0\" w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "Last"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:before=\"0\"/>"
    );
    // One paragraph is the whole block: the style says it all.
    assert_eq!(props(&document, "Alone"), "<w:pStyle w:val=\"Closing\"/>");
    // A style with one space key is a block too.
    assert_eq!(
        props(&document, "Name"),
        "<w:pStyle w:val=\"Recipient\"/><w:spacing w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "Street"),
        "<w:pStyle w:val=\"Recipient\"/><w:spacing w:before=\"0\"/>"
    );
    // A style without space keys inherits Body Text's spacing, as before;
    // its keep is the block's (row 5.9, C70).
    assert_eq!(
        props(&document, "One"),
        "<w:pStyle w:val=\"Plain\"/><w:keepNext/><w:keepLines/>"
    );
    assert_eq!(
        props(&document, "Two"),
        "<w:pStyle w:val=\"Plain\"/><w:keepLines/>"
    );
    // Two divs of one style in a row are two blocks, so nothing may drop
    // the space between paragraphs of the same style.
    assert!(!styles.contains("w:contextualSpacing"));
    assert!(styles.contains(concat!(
        "<w:name w:val=\"Closing\"/><w:basedOn w:val=\"BodyText\"/>",
        "<w:qFormat/><w:pPr><w:spacing w:before=\"340\" w:after=\"460\"/>",
        "</w:pPr>",
    )));
}

#[test]
fn tight_list_items_in_a_div_keep_list_item_spacing() {
    let (document, styles) =
        build("", ":::closing\nIntro\n\n- Alpha\n- Beta\n\nOutro\n:::\n");
    assert_eq!(
        props(&document, "Intro"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:after=\"200\"/>"
    );
    // List Item's spaces (T112, R13 §3.4 M4): none before and S after,
    // layer 0's 0.25em of 11 pt (55 twips); the list's last item is the
    // paragraphs' P above what follows it in the div.
    for (item, after) in [("Alpha", 55), ("Beta", 200)] {
        let props = props(&document, item);
        assert!(props.starts_with("<w:pStyle w:val=\"Closing\"/><w:numPr>"));
        assert!(
            props.ends_with(&format!(
                "<w:spacing w:before=\"0\" w:after=\"{after}\"/>"
            )),
            "{props}"
        );
    }
    assert_eq!(
        props(&document, "Outro"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:before=\"0\"/>"
    );
    assert!(styles.contains("w:styleId=\"ListItem\""));
    // Compact is layer 0's table-cell style since T114: written with the
    // other built-in styles, taken by no list item.
    assert!(!document.contains("<w:pStyle w:val=\"Compact\"/>"));
}

#[test]
fn nested_divs_are_blocks_of_their_own() {
    let (document, _) = build(
        "",
        concat!(
            "::::closing\nOuter one\n\n",
            ":::recipient\nInner one\n\nInner two\n:::\n\n",
            "Outer two\n::::\n",
        ),
    );
    assert_eq!(
        props(&document, "Outer one"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "Inner one"),
        "<w:pStyle w:val=\"Recipient\"/><w:spacing w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "Inner two"),
        "<w:pStyle w:val=\"Recipient\"/><w:spacing w:before=\"0\"/>"
    );
    assert_eq!(
        props(&document, "Outer two"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:before=\"0\"/>"
    );
}

#[test]
fn a_section_break_after_a_div_stays_in_its_last_paragraph() {
    // The spacing is written once the div has ended, which moves the bytes
    // after it. The break before a full-width figure must still land in the
    // div's last paragraph instead of an empty paragraph of its own.
    let (document, _) = build(
        "[design.page]\ncolumns = 2\n",
        concat!(
            ":::closing\nFirst\n\nLast\n:::\n\n",
            "![A wide figure](pic.png){#fig-wide width=100%}\n\n",
            "After\n",
        ),
    );
    let last = props(&document, "Last");
    assert!(
        last.starts_with(concat!(
            "<w:pStyle w:val=\"Closing\"/><w:spacing w:before=\"0\"/>",
            "<w:sectPr>",
        )),
        "{last}"
    );
    assert_eq!(document.matches("<w:sectPr>").count(), 3);
}

#[test]
fn a_div_after_a_rule_keeps_its_inner_spacing() {
    // C8 and C9: a quote or a div whose space before is larger than a
    // rule's space after (420 twips) gives up the rule's exact line on its
    // first paragraph (600 - 20), and still keeps Body Text's spacing
    // between its paragraphs; a paragraph after a rule inside a div keeps
    // the div's inner space before, which is not larger.
    let (document, _) = build(
        concat!(
            "[design.styles.\"Block Text\"]\n",
            "space_before = '30pt'\nspace_after = '30pt'\n",
            "[design.styles.Spaced]\n",
            "space_before = '30pt'\nspace_after = '30pt'\n",
        ),
        concat!(
            "Before\n\n***\n\n> QuoteA\n>\n> QuoteB\n\n",
            "Between\n\n***\n\n:::spaced\nDivA\n\nDivB\n:::\n\n",
            ":::spaced\nDivC\n\n***\n\nDivD\n\nDivE\n:::\n",
        ),
    );
    for (first, second, style) in
        [("QuoteA", "QuoteB", "BlockText"), ("DivA", "DivB", "Spaced")]
    {
        assert_eq!(
            props(&document, first),
            format!(
                "<w:pStyle w:val=\"{style}\"/>\
                 <w:spacing w:before=\"580\" w:after=\"200\"/>"
            )
        );
        assert_eq!(
            props(&document, second),
            format!("<w:pStyle w:val=\"{style}\"/><w:spacing w:before=\"0\"/>")
        );
    }
    assert_eq!(
        props(&document, "DivC"),
        "<w:pStyle w:val=\"Spaced\"/><w:spacing w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "DivD"),
        "<w:pStyle w:val=\"Spaced\"/><w:spacing w:before=\"0\" w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "DivE"),
        "<w:pStyle w:val=\"Spaced\"/><w:spacing w:before=\"0\"/>"
    );
}

#[test]
fn a_heading_or_code_at_a_divs_edge_takes_its_space() {
    // C74: as a quote's (C9), a spaced div's space before goes to the
    // heading or the code that opens it and its space after to the code
    // that closes it, as the PDF's block and HTML's margins put them; the
    // div's own paragraphs then keep the space between on both sides.
    let (document, _) = build(
        "",
        concat!(
            "Before\n\n:::closing\n## Top\n\nInsideA\n\nInsideB\n\n",
            "```\nCodeLast\n```\n:::\n\nMiddle\n\n",
            ":::closing\n```\nCodeFirst\n```\n\nOnly\n:::\n\nAfter\n",
        ),
    );
    assert_eq!(
        props(&document, "Top"),
        "<w:pStyle w:val=\"Heading2\"/><w:spacing w:before=\"340\"/>"
    );
    for text in ["InsideA", "InsideB"] {
        assert_eq!(
            props(&document, text),
            "<w:pStyle w:val=\"Closing\"/>\
             <w:spacing w:before=\"0\" w:after=\"200\"/>"
        );
    }
    // The last paragraph closes its div and keeps the style's space after.
    assert_eq!(
        props(&document, "Only"),
        "<w:pStyle w:val=\"Closing\"/><w:spacing w:before=\"0\"/>"
    );
    let last = props(&document, "CodeLast");
    assert!(last.contains("<w:spacing w:after=\"460\"/>"), "{last}");
    let first = props(&document, "CodeFirst");
    assert!(first.contains("<w:spacing w:before=\"340\"/>"), "{first}");
}

/// The design of the keep tests: a div kept with the next (row 5.8) and a
/// spaced one kept together (row 5.9), beside `DESIGN`'s `Plain`.
const KEEPS: &str = concat!(
    "[design.styles.sticky]\nkeep_with_next = true\n",
    "[design.styles.spaced]\nkeep_together = true\n",
    "space_before = '20pt'\nspace_after = '20pt'\n",
);

#[test]
fn a_div_kept_together_keeps_each_paragraph_but_the_last_with_the_next() {
    // Row 5.9 (C70): every paragraph keeps its lines, and each but the
    // last keeps with the next; the definition carries no keep.
    let (document, styles) =
        build(KEEPS, ":::plain\nKA1\n\nKA2\n\nKA3\n:::\n\nKB1\n");
    for text in ["KA1", "KA2"] {
        assert_eq!(
            props(&document, text),
            "<w:pStyle w:val=\"Plain\"/><w:keepNext/><w:keepLines/>"
        );
    }
    assert_eq!(
        props(&document, "KA3"),
        "<w:pStyle w:val=\"Plain\"/><w:keepLines/>"
    );
    assert_eq!(props(&document, "KB1"), "<w:pStyle w:val=\"FirstParagraph\"/>");
    assert!(styles.contains(concat!(
        "<w:name w:val=\"Plain\"/><w:basedOn w:val=\"BodyText\"/>",
        "<w:qFormat/></w:style>",
    )));
}

#[test]
fn a_div_kept_with_the_next_keeps_every_paragraph_whole_and_with_the_next() {
    // Row 5.8 (D44): the block stays whole and with the next block.
    let (document, styles) =
        build(KEEPS, ":::sticky\nKA1\n\nKA2\n\nKA3\n:::\n\nKB1\n");
    for text in ["KA1", "KA2", "KA3"] {
        assert_eq!(
            props(&document, text),
            "<w:pStyle w:val=\"sticky\"/><w:keepNext/><w:keepLines/>"
        );
    }
    assert_eq!(props(&document, "KB1"), "<w:pStyle w:val=\"FirstParagraph\"/>");
    assert!(styles.contains(concat!(
        "<w:name w:val=\"sticky\"/><w:basedOn w:val=\"BodyText\"/>",
        "<w:qFormat/></w:style>",
    )));
}

#[test]
fn a_table_in_a_kept_div_keeps_its_rows_whole_and_together() {
    // D47, C70: inside the div every row cannot split and keeps with the
    // next; the div's last block, here the table, lets its last row go.
    let (document, _) = build(
        KEEPS,
        concat!(
            ":::plain\nKA1\n\n| KT1 | h |\n|---|---|\n| KT2 | x |\n",
            "| KT3 | y |\n:::\n\nKB1\n",
        ),
    );
    // KA1 also carries the table's space before (330 twips).
    assert_eq!(
        props(&document, "KA1"),
        "<w:pStyle w:val=\"Plain\"/><w:keepNext/><w:keepLines/>\
         <w:spacing w:after=\"330\"/>"
    );
    let rows: Vec<&str> = document.split("<w:tr>").skip(1).collect();
    assert_eq!(rows.len(), 3);
    for row in &rows {
        assert!(row.starts_with("<w:trPr><w:cantSplit/>"), "{row}");
    }
    for text in ["KT1", "KT2", "h", "x"] {
        let found = props(&document, text);
        assert!(found.contains("<w:keepNext/><w:keepLines/>"), "{found}");
    }
    for text in ["KT3", "y"] {
        let found = props(&document, text);
        assert!(!found.contains("<w:keepNext/>"), "{found}");
        assert!(found.contains("<w:keepLines/>"), "{found}");
    }
}

#[test]
fn a_head_row_keeps_with_the_next_row_outside_a_kept_div() {
    // D45: a table breaks between rows, its head row kept with the first
    // body row; its rows may split (D47).
    let (document, _) =
        build(KEEPS, "| TA1 | h |\n|---|---|\n| TB1 | x |\n| TB2 | y |\n");
    assert!(props(&document, "TA1").contains("<w:keepNext/>"));
    for text in ["TB1", "TB2"] {
        assert!(!props(&document, text).contains("<w:keep"));
    }
    assert!(!document.contains("<w:cantSplit/>"));
}

#[test]
fn a_kept_div_inside_a_spaced_kept_div_keeps_with_the_outer_rest() {
    // Only the outermost block with a keep lets its last paragraph go: the
    // inner block's last keeps with what follows inside the outer one.
    let (document, _) = build(
        KEEPS,
        concat!(
            "::::spaced\nKA1\n\n:::plain\nKN1\n\nKN2\n:::\n\n",
            "KA2\n::::\n\nKB1\n",
        ),
    );
    for text in ["KA1", "KN1", "KN2"] {
        let found = props(&document, text);
        assert!(found.contains("<w:keepNext/><w:keepLines/>"), "{found}");
    }
    let last = props(&document, "KA2");
    assert!(!last.contains("<w:keepNext/>"), "{last}");
    assert!(last.contains("<w:keepLines/>"), "{last}");
}

#[test]
fn a_listing_caption_keeps_with_its_code() {
    // D45: a listing's caption above stays with the code, as a table's
    // caption does by Table Caption's definition.
    let (document, _) =
        build("", "```text {#lst-one caption=\"LC1\"}\nLA1\n```\n");
    let at = document.find("LC1").unwrap();
    let start = document[..at].rfind("<w:p>").unwrap();
    assert!(
        document[start..at].contains("<w:keepNext/>"),
        "{}",
        &document[start..at]
    );
}

#[test]
fn a_callout_kept_together_keeps_its_paragraphs() {
    // C70: `Callout`'s keep is the whole callout's.
    let (document, styles) = build(
        "[design.styles.Callout]\nkeep_together = true\n",
        "> [!NOTE] CT1\n> CA1\n>\n> CA2\n\nKB1\n",
    );
    let first = props(&document, "CA1");
    assert!(first.contains("<w:keepNext/><w:keepLines/>"), "{first}");
    let last = props(&document, "CA2");
    assert!(!last.contains("<w:keepNext/>"), "{last}");
    assert!(last.contains("<w:keepLines/>"), "{last}");
    let callout = styles.split("w:styleId=\"Callout\"").nth(1).unwrap();
    let callout = callout.split("</w:style>").next().unwrap();
    assert!(!callout.contains("<w:keepLines/>"), "{callout}");
}

#[test]
fn a_paragraph_after_a_table_in_a_div_keeps_the_space_between() {
    // C38 and C74: the paragraph after a table that opens a spaced div
    // takes the table's space after as its space before, and keeps Body
    // Text's space after between the div's paragraphs, not the style's.
    let (document, _) = build(
        "[design.styles.boxed]\nspace_before = '30pt'\nspace_after = '30pt'\n",
        concat!(
            ":::boxed\n| TH1 |\n|-----|\n| TD1 |\n\n",
            "TP1\n\nTP2\n:::\n\nAfter\n",
        ),
    );
    assert_eq!(
        props(&document, "TP1"),
        "<w:pStyle w:val=\"boxed\"/><w:spacing w:before=\"330\" w:after=\"200\"/>"
    );
    assert_eq!(
        props(&document, "TP2"),
        "<w:pStyle w:val=\"boxed\"/><w:spacing w:before=\"0\"/>"
    );
}

/// The divs of C129's tests, whose space after differs from the body's.
const ENDS: &str = concat!(
    "[design.styles.six]\nspace_before = '6pt'\nspace_after = '6pt'\n",
    "[design.styles.forty]\nspace_before = '40pt'\nspace_after = '40pt'\n",
);

/// The value (twips) of `key` in the `w:spacing` of `xml`, if any.
fn spacing(xml: &str, key: &str) -> Option<u32> {
    let (_, rest) = xml.split_once(&format!(" {key}=\""))?;
    rest[..rest.find('"')?].parse().ok()
}

/// The space after (twips) of the paragraph whose text starts with `text`:
/// its own, else its style's.
fn space_after(document: &str, styles: &str, text: &str) -> u32 {
    let props = props(document, text);
    spacing(props, "w:after").unwrap_or_else(|| {
        let (_, rest) = props.split_once("<w:pStyle w:val=\"").unwrap();
        let id = &rest[..rest.find('"').unwrap()];
        let (_, style) =
            styles.split_once(&format!("w:styleId=\"{id}\"")).unwrap();
        let style = &style[..style.find("</w:style>").unwrap()];
        spacing(style, "w:after").unwrap_or(0)
    })
}

#[test]
fn a_containers_space_after_replaces_its_last_blocks() {
    // C129: a definition list, an image figure, a loose list or a quote
    // that ends a spaced div ends with the div's space after, at any
    // depth, as the PDF drops the block's own there and HTML's chain does
    // (C127).
    for (style, after) in [("six", 120), ("forty", 800)] {
        for (body, last) in [
            ("Term\n: Last one", "Last one"),
            ("![Last one](pic.png){#fig-a}", "Figure"),
            ("- Item\n\n- Last one", "Last one"),
            ("> Quoted\n>\n> Last one", "Last one"),
        ] {
            let (document, styles) = build(
                ENDS,
                &format!(":::{style}\nFirst\n\n{body}\n:::\n\nAfter\n"),
            );
            assert_eq!(
                space_after(&document, &styles, last),
                after,
                "{style}: {body}"
            );
        }
    }
    // An image figure that ends a quote: Block Text's space after, the
    // body's under `DESIGN`.
    let (document, styles) =
        build("", "> Quoted\n>\n> ![Last one](pic.png){#fig-a}\n\nAfter\n");
    assert_eq!(space_after(&document, &styles, "Figure"), 200);
}

#[test]
fn a_callout_that_ends_a_container_keeps_its_padding_under_it() {
    // C21, C129: the callout's last paragraph keeps its bottom padding, and
    // the next paragraph stands the padding and the div's space after
    // below it, as the callout's box ends at the padding in the PDF and
    // HTML and the div's space holds under it.
    for (style, after) in [("six", 120), ("forty", 800)] {
        let (document, _) = build(
            ENDS,
            &format!(
                ":::{style}\nFirst\n\n> [!NOTE]\n> Last one\n:::\n\nAfter\n"
            ),
        );
        let padding = spacing(props(&document, "Last one"), "w:after").unwrap();
        assert!(padding > 0, "{document}");
        assert_eq!(
            spacing(props(&document, "After"), "w:before"),
            Some(padding + after),
            "{style}"
        );
    }
}

#[test]
fn a_callout_in_a_spaced_div_stands_as_in_the_body() {
    // C138: the paragraphs around a callout inside a spaced div keep the
    // div's inner spacing, so the callout stands from them as it does in
    // the body, not the div's outer space away.
    let callout = "PV1\n\n> [!NOTE]\n> QV1\n\nPV2\n\nPV3\n";
    let (body, _) = build(ENDS, callout);
    let (div, _) = build(ENDS, &format!(":::forty\n{callout}:::\n\nPV4\n"));
    for document in [&body, &div] {
        assert_eq!(spacing(props(document, "PV1"), "w:after"), Some(330));
        assert_eq!(spacing(props(document, "Note"), "w:before"), Some(517));
        assert_eq!(spacing(props(document, "PV2"), "w:before"), Some(517));
    }
    // The paragraph after the callout, whose only direct spacing is the
    // callout's gap, is still the div's: it keeps P (200 twips) below it,
    // not the div's outer 40 pt.
    assert_eq!(spacing(props(&div, "PV2"), "w:after"), Some(200));
}

#[test]
fn a_spaced_divs_inner_spacing_starts_with_its_first_paragraph() {
    // C152: until a paragraph or a table has begun a spaced div, the
    // paragraph that opens it keeps the style's space before (40 pt, 800
    // twips) and the one above it is outside it.
    let (document, _) = build(
        ENDS,
        concat!(
            "PA1\n\n> [!NOTE]\n> QA1\n\n:::forty\nPA2\n\nPA3\n:::\n\n",
            "| TH1 |\n|-----|\n| TD1 |\n\n:::forty\nPB2\n\nPB3\n:::\n\n",
            ":::forty\nPC2\n\nPC3\n:::\n\n",
            ":::forty\n> [!NOTE] TE1\n> QE1\n\nPE2\n:::\n\nPE3\n",
        ),
    );
    // After a callout, its bottom padding (187 twips) and the div's space
    // before (C21).
    assert_eq!(spacing(props(&document, "QA1"), "w:after"), Some(187));
    assert_eq!(spacing(props(&document, "PA2"), "w:before"), Some(987));
    assert_eq!(spacing(props(&document, "PA3"), "w:before"), Some(0));
    // After a table, the larger of its space below and the div's (C38).
    assert_eq!(spacing(props(&document, "PB2"), "w:before"), Some(800));
    assert_eq!(spacing(props(&document, "PB3"), "w:before"), Some(0));
    // Two adjacent divs: the second's callout reads the first's last
    // paragraph's own space after, the style's, not the inner P, and
    // stands its top padding and the div's space below it.
    assert_eq!(spacing(props(&document, "PC3"), "w:after"), None);
    assert_eq!(spacing(props(&document, "TE1"), "w:before"), Some(987));
}

#[test]
fn a_nested_div_of_the_same_style_keeps_p_under_a_loose_item() {
    // C152 (F8): the last paragraph of a closed div nested in a div of the
    // same style keeps its style's space after (6 pt, 120 twips), which
    // `space_div` leaves alone, so a loose item's end raises it to P (200).
    for outer in ["six", "forty"] {
        let (document, styles) = build(
            ENDS,
            &format!(
                "::::: {outer}\n- LB1\n\n  ::: six\n  PB2\n  :::\n\n- LB2\n\
                 :::::\n\nAfter\n"
            ),
        );
        assert_eq!(space_after(&document, &styles, "PB2"), 200, "{outer}");
    }
}

#[test]
fn a_loose_item_or_definition_ending_in_a_div_keeps_p_under_it() {
    // C136: a non-last loose item or definition stands P (200 twips) from
    // the next, as HTML's loose `li+li` (C150) and the PDF's gap have it,
    // even when it ends in a div whose own space after (6 pt, 120) is
    // smaller.
    let (document, styles) = build(
        ENDS,
        concat!(
            "- LP1\n\n  :::six\n  PP2\n  :::\n\n- LP2\n\n",
            "Term DS1\n: PS2\n\n  :::six\n  PS3\n  :::\n\n",
            "Term DS4\n: DS5\n",
        ),
    );
    for text in ["PP2", "PS3"] {
        assert_eq!(space_after(&document, &styles, text), 200, "{text}");
    }
}

/// The design of C147's tests: a div spaced on both sides and one spaced
/// below only.
const TOPS: &str = concat!(
    "[design.styles.ten]\nspace_before = '10pt'\nspace_after = '10pt'\n",
    "[design.styles.aft]\nspace_after = '12pt'\n",
);

/// The space before (twips) of the paragraph that holds `needle`, as
/// direct formatting.
fn before_of(document: &str, needle: &str) -> Option<u32> {
    let at = document
        .find(needle)
        .unwrap_or_else(|| panic!("no {needle:?} in {document}"));
    let start = document[..at].rfind("<w:p>").unwrap();
    let props = document[start..at].split_once("</w:pPr>").unwrap().0;
    spacing(props, "w:before")
}

#[test]
fn whatever_opens_a_container_takes_its_space_before() {
    // C147 (D73): a caption above, a term, an image or a callout that
    // opens a quote or a spaced div, at any depth, takes the container's
    // space before in place of its own, as the PDF's block and HTML's
    // first-child rules have it: Block Text's 0, ten's 10 pt (200 twips),
    // and the 0 of a div spaced below only, under which the paragraph
    // above keeps its own space after (P, 200).
    let kinds = [
        ("```text {#lst-a caption=\"CA1\"}\nCB1\n```", "CA1"),
        ("TT1\n: TD1", "TT1"),
        ("![IM1](pic.png){#fig-a}", "<w:drawing>"),
        (":::callout note title=\"CT1\"\nCC1\n:::", "CT1"),
    ];
    for (container, top) in [("quote", 0), ("ten", 200), ("aft", 0)] {
        for (block, needle) in kinds {
            let wrapped = match container {
                "quote" => {
                    block.lines().map(|line| format!("> {line}\n")).collect()
                }
                div => format!(":::{div}\n{block}\n:::\n"),
            };
            let (document, _) =
                build(TOPS, &format!("Before\n\n{wrapped}\nAfter\n"));
            // A callout stands its top padding (187) and the larger of the
            // container's top and the paragraph above's space after (200)
            // above its title.
            let padding = if needle == "CT1" { 187 } else { 0 };
            assert_eq!(
                before_of(&document, needle),
                Some(padding + top.max(if needle == "CT1" { 200 } else { 0 })),
                "{container}: {block}"
            );
            // The paragraph above keeps its style's space after (P, 200):
            // only a callout raises it, to the space above its bar
            // (exception 23), and here the container's top (0 or 200), not
            // Callout's own 1.5em (330), stands there, which is no more.
            assert_eq!(
                spacing(props(&document, "Before"), "w:after"),
                None,
                "{container}: {block}"
            );
        }
    }
    // Nested containers: the outermost's space before wins, as Typst drops
    // an inner block's above at an outer top.
    let (document, _) = build(
        TOPS,
        concat!(
            "Before\n\n> :::ten\n> ```text {#lst-b caption=\"CN1\"}\n",
            "> CN2\n> ```\n> :::\n\nAfter\n",
        ),
    );
    assert_eq!(before_of(&document, "CN1"), Some(0));
    // An empty div, nested empty divs included, is no block (C141, C145):
    // the heading after it opens the quote and takes its 0.
    for empty in ["> :::ten\n> :::\n", "> ::::ten\n> :::aft\n> :::\n> ::::\n"] {
        let (document, _) = build(
            TOPS,
            &format!("Before\n\n{empty}>\n> ### HE1\n>\n> QE1\n\nAfter\n"),
        );
        assert_eq!(before_of(&document, "HE1"), Some(0), "{empty}");
    }
    // A callout that opens a forty div stands its top padding and the
    // div's 40 pt (800 twips) below the paragraph above, which holds the
    // 40 pt too, so that Word's bar starts at the padding (exception 23).
    let (document, _) = build(
        ENDS,
        concat!(
            "PF1\n\n::::forty\n:::callout note title=\"CF1\"\nCF2\n:::\n",
            "::::\n\nAfter\n",
        ),
    );
    assert_eq!(before_of(&document, "CF1"), Some(987));
    assert_eq!(spacing(props(&document, "PF1"), "w:after"), Some(800));
}
