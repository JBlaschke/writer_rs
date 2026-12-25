//! Code, callouts and notebook cells in Word follow the built-in design
//! (T113): one Source Code paragraph per line in the code box (C12, C14),
//! the hybrid token runs (C18), the tab stops (C25) and the kept lines
//! (C26), code in containers (C20, C22), the callout's padding and bar
//! (C21, C24), the error box (C23), the prompts (D29) and the math font
//! (C19). At layer 0's 11 pt: the code's padding 9.5 pt (190 twips), P 253
//! twips, the callout's bar 2.75 pt with 9.35 pt and 12.65 pt of padding.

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
        Err(Error::Other("no equation pictures in this fixture".into()))
    }
    fn image(
        &mut self, _: &[u8], _: &str, _: Option<f64>, _: Option<&str>,
    ) -> Result<Picture> {
        Err(Error::Other("no images in this fixture".into()))
    }
    fn typst_mathml(&mut self, _: &str, _: bool) -> Result<String> {
        Err(Error::Other("no Typst math in this fixture".into()))
    }
}

/// The document, styles and settings parts of a build.
struct Parts {
    document: String,
    styles: String,
    settings: String,
    /// Empty when the build has no footnotes.
    footnotes: String,
}

/// Builds `body` under `config`, with `files` beside it.
fn build_with(config: &str, body: &str, files: &[(&str, &str)]) -> Parts {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("writer.toml"), config).unwrap();
    for (name, contents) in files {
        std::fs::write(dir.path().join(name), contents).unwrap();
    }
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
            all_styles: true,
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
        if let Ok(mut file) = archive.by_name(name) {
            file.read_to_string(&mut xml).unwrap();
        }
        xml
    };
    Parts {
        document: part("word/document.xml"),
        styles: part("word/styles.xml"),
        settings: part("word/settings.xml"),
        footnotes: part("word/footnotes.xml"),
    }
}

fn build(body: &str) -> Parts {
    build_with("", body, &[])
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

/// The run properties of the run whose text is `text`.
fn run<'a>(document: &'a str, text: &str) -> &'a str {
    let marker = format!("<w:t xml:space=\"preserve\">{text}</w:t>");
    let at =
        document.find(&marker).unwrap_or_else(|| panic!("no run of {text:?}"));
    let start = document[..at].rfind("<w:r>").unwrap() + "<w:r>".len();
    &document[start..at]
}

/// The style whose id is `id`, from its opening tag to its end.
fn style<'a>(styles: &'a str, id: &str) -> &'a str {
    let marker = format!("w:styleId=\"{id}\"");
    let at = styles.find(&marker).unwrap_or_else(|| panic!("no style {id}"));
    let start = styles[..at].rfind("<w:style ").unwrap();
    let end = at + styles[at..].find("</w:style>").unwrap();
    &styles[start..end]
}

/// A border in the order writer writes a code line's sides.
fn side(tag: &str, size: u32, space: u32, color: &str) -> String {
    format!(
        "<w:{tag} w:val=\"single\" w:sz=\"{size}\" w:space=\"{space}\" w:color=\"{color}\"/>"
    )
}

#[test]
fn each_code_line_is_a_paragraph_in_the_code_box() {
    let parts = build("Text\n\n```\nLA\nLB\nLC\n```\n\nAfter\n");
    assert!(!parts.document.contains("<w:br/>"));
    // C12, C14: the box's top on the first line and its bottom on the last,
    // a quarter point short of the 9.5 pt padding in the stroke; its sides
    // hair lines in the fill 9.5 pt from the text (Word adds 1.4 pt). C26:
    // the first line and the one before the last keep with the next.
    let (top, bottom) =
        (side("top", 4, 9, "F2F1EC"), side("bottom", 4, 9, "F2F1EC"));
    let (left, right) =
        (side("left", 2, 8, "F2F1EC"), side("right", 2, 8, "F2F1EC"));
    let ind = "<w:ind w:left=\"190\" w:right=\"190\"/>";
    assert_eq!(
        props(&parts.document, "LA"),
        format!(
            "<w:pStyle w:val=\"SourceCode\"/><w:keepNext/>\
             <w:pBdr>{top}{left}{right}</w:pBdr>\
             <w:spacing w:after=\"0\"/>{ind}"
        )
    );
    assert_eq!(
        props(&parts.document, "LB"),
        format!(
            "<w:pStyle w:val=\"SourceCode\"/><w:keepNext/>\
             <w:pBdr>{left}{right}</w:pBdr><w:spacing w:after=\"0\"/>{ind}"
        )
    );
    assert_eq!(
        props(&parts.document, "LC"),
        format!(
            "<w:pStyle w:val=\"SourceCode\"/>\
             <w:pBdr>{left}{bottom}{right}</w:pBdr>{ind}"
        )
    );
    // Plain text is the paragraph's: no character style.
    assert_eq!(run(&parts.document, "LB"), "");
    // The style holds the box's sides and fill, the code's line from the
    // font's metrics (1.5 of DejaVu Sans Mono's single line, 1.1641) and a
    // paragraph's space after; the design's palette, not the asset's.
    let source = style(&parts.styles, "SourceCode");
    assert!(source.contains("w:fill=\"F2F1EC\""), "{source}");
    assert!(source.contains("w:line=\"309\""), "{source}");
    assert!(source.contains("w:after=\"253\""), "{source}");
    assert!(!source.contains("<w:link"), "{source}");
}

#[test]
fn numbers_hang_in_a_column_sized_from_the_last_number() {
    let parts = build("```text {.numbered}\nNA\nNB\n```\n");
    // max(3, digits) + 1.5 digits of 9.5 pt DejaVu Sans Mono: 515 twips.
    let line = paragraph(&parts.document, "  1");
    assert!(
        line.contains("<w:tabs><w:tab w:val=\"left\" w:pos=\"705\"/></w:tabs>"),
        "{line}"
    );
    assert!(
        line.contains(
            "<w:ind w:left=\"705\" w:right=\"190\" w:hanging=\"515\"/>"
        ),
        "{line}"
    );
    assert!(
        line.contains(
            "<w:r><w:rPr><w:rStyle w:val=\"CodeLineNumber\"/></w:rPr>\
             <w:t xml:space=\"preserve\">  1</w:t></w:r><w:r><w:tab/></w:r>"
        ),
        "{line}"
    );
    let number = style(&parts.styles, "CodeLineNumber");
    assert!(number.contains("<w:color w:val=\"5C626D\"/>"), "{number}");
    // Four digits widen the column.
    let parts = build("```text {.numbered start=\"999\"}\nNA\nNB\n```\n");
    let line = paragraph(&parts.document, " 999");
    assert!(
        line.contains(
            "<w:ind w:left=\"819\" w:right=\"190\" w:hanging=\"629\"/>"
        ),
        "{line}"
    );
}

#[test]
fn a_highlighted_line_is_filled_across_the_box() {
    let parts = build("```text {highlight=\"2\"}\nHA\nHB\nHC\n```\n");
    let lit = props(&parts.document, "HB");
    assert!(
        lit.contains(
            "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FFF0B3\"/>"
        ),
        "{lit}"
    );
    assert!(lit.contains(&side("left", 2, 8, "FFF0B3")), "{lit}");
    assert!(lit.contains(&side("right", 2, 8, "FFF0B3")), "{lit}");
    for text in ["HA", "HC"] {
        let line = props(&parts.document, text);
        assert!(!line.contains("FFF0B3"), "{text}: {line}");
    }
}

#[test]
fn tokens_keep_their_style_and_add_only_what_differs() {
    let parts = build("```python\nclass A(Base): pass  # note\n```\n");
    // C18: a token style has its scope's look in the theme; a run adds
    // what its own scopes give it that the style does not.
    assert_eq!(
        run(&parts.document, "class"),
        "<w:rPr><w:rStyle w:val=\"KeywordTok\"/></w:rPr>"
    );
    assert_eq!(
        run(&parts.document, "A"),
        "<w:rPr><w:rStyle w:val=\"DataTypeTok\"/><w:b w:val=\"0\"/>\
         <w:bCs w:val=\"0\"/><w:color w:val=\"0086B3\"/></w:rPr>"
    );
    assert_eq!(
        run(&parts.document, "# note"),
        "<w:rPr><w:rStyle w:val=\"CommentTok\"/></w:rPr>"
    );
    for (id, look) in [
        ("KeywordTok", "<w:b/><w:bCs/><w:color w:val=\"A71D5D\"/>"),
        ("DataTypeTok", "<w:b/><w:bCs/><w:color w:val=\"A71D5D\"/>"),
        ("CommentTok", "<w:i/><w:iCs/><w:color w:val=\"969896\"/>"),
    ] {
        let token = style(&parts.styles, id);
        assert!(token.contains(look), "{token}");
        // The code's font and size are its paragraph's.
        assert!(
            token.contains("<w:basedOn w:val=\"DefaultParagraphFont\"/>"),
            "{token}"
        );
        assert!(!token.contains("w:rFonts"), "{token}");
    }
    assert!(!style(&parts.styles, "NormalTok").contains("<w:rPr"));
}

#[test]
fn tabs_stop_every_four_columns() {
    let parts = build("```\n\tTA\nab\tTB\n```\n");
    // C25: expanded to spaces, so Word's own tab stops play no part.
    assert!(parts.document.contains(">    TA</w:t>"));
    assert!(parts.document.contains(">ab  TB</w:t>"));
}

#[test]
fn code_in_a_quote_or_callout_takes_the_containers_bar() {
    let parts = build("> [!TIP]\n> ```\n> CA\n> ```\n\nAfter\n");
    // C20: the bar (2.75 pt, its space 11 pt) grows by the padding, in
    // whole points; the text sits as far inside the callout's text.
    let code = props(&parts.document, "CA");
    assert!(
        code.contains(
            "<w:left w:color=\"2C7758\" w:space=\"21\" w:sz=\"22\" w:val=\"single\"/>"
        ),
        "{code}"
    );
    assert!(code.contains("<w:ind w:left=\"508\" w:right=\"443\"/>"), "{code}");
}

#[test]
fn code_in_a_list_item_sits_at_the_items_text() {
    let parts = build("- KA\n  ```\n  KB\n  ```\n- KC\n");
    // C22: one I (605 twips) and the padding in.
    let code = props(&parts.document, "KB");
    assert!(code.contains("<w:ind w:left=\"795\" w:right=\"190\"/>"), "{code}");
}

#[test]
fn callouts_pad_their_title_and_last_paragraph() {
    let parts = build(concat!(
        "Text\n\n> [!NOTE]\n> CB one\n>\n> CB two\n\n",
        "> [!WARNING]\n> CW one\n\nAfter\n",
    ));
    // C21: above the title the top padding (9.35 pt) and the callout's
    // space (16.5 pt), 4.4 pt below it. The paragraph before holds the
    // space as its space after, so that Word's bar, drawn through the
    // title's space before beyond it, starts at the padding.
    assert_eq!(
        props(&parts.document, "Text"),
        "<w:pStyle w:val=\"FirstParagraph\"/><w:spacing w:after=\"330\"/>"
    );
    assert_eq!(
        props(&parts.document, "Note"),
        "<w:pStyle w:val=\"CalloutNote\"/><w:keepNext/>\
         <w:spacing w:before=\"517\" w:after=\"88\"/>"
    );
    // Callout after callout: both paddings and one space between, on the
    // first callout's last paragraph and the second's title.
    assert_eq!(
        props(&parts.document, "CB two"),
        "<w:pStyle w:val=\"CalloutNote\"/><w:spacing w:after=\"517\"/>"
    );
    assert!(
        props(&parts.document, "Warning")
            .contains("<w:spacing w:before=\"704\" w:after=\"88\"/>")
    );
    // Below the last paragraph the bottom padding alone, through which
    // Word draws the bar; the next paragraph's space before holds the
    // padding and the space.
    assert_eq!(
        props(&parts.document, "CW one"),
        "<w:pStyle w:val=\"CalloutWarning\"/><w:spacing w:after=\"187\"/>"
    );
    assert_eq!(
        props(&parts.document, "After"),
        "<w:pStyle w:val=\"FirstParagraph\"/><w:spacing w:before=\"517\"/>"
    );
    // C24: the kind's bar, no fill; the text the bar and the padding in.
    let base = style(&parts.styles, "Callout");
    assert!(base.contains("<w:ind w:left=\"308\" w:right=\"253\"/>"), "{base}");
    for (id, color) in [("CalloutNote", "326B9A"), ("CalloutWarning", "946118")]
    {
        let kind = style(&parts.styles, id);
        assert!(
            kind.contains(&format!(
                "<w:left w:color=\"{color}\" w:space=\"11\" w:sz=\"22\" w:val=\"single\"/>"
            )),
            "{kind}"
        );
        assert!(!kind.contains("w:shd"), "{kind}");
    }
    let title = style(&parts.styles, "CalloutTitle");
    assert!(title.contains("w:ascii=\"Libertinus Serif\""), "{title}");
    assert!(title.contains("<w:b/>"), "{title}");
}

#[test]
fn a_nested_callout_keeps_its_padding_inside_the_outer_one() {
    let parts = build(concat!(
        "Text\n\n> [!NOTE]\n> NA one\n>\n> > [!WARNING]\n> > NW one\n\n",
        "After\n\n> [!NOTE]\n> NB one\n>\n> > [!TIP]\n> > NT one\n\n",
        "# Heading after\n",
    ));
    // The inner callout's last paragraph ends both boxes: two bottom
    // paddings (9.35 pt each), as the boxes nest in HTML and the PDF, and
    // the next paragraph's space before holds them and the outer
    // callout's space, 16.5 pt.
    let inner = props(&parts.document, "NW one");
    assert!(inner.contains("<w:spacing w:after=\"374\"/>"), "{inner}");
    assert_eq!(
        props(&parts.document, "After"),
        "<w:pStyle w:val=\"FirstParagraph\"/>\
         <w:spacing w:before=\"704\" w:after=\"330\"/>"
    );
    // A larger space before after a nested callout adds both paddings to
    // its own (C21): Heading 1's space above.
    let heading = props(&parts.document, "Heading after");
    let before = heading
        .split_once("w:before=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(value, _)| value.parse::<u32>().unwrap());
    let own = style(&parts.styles, "Heading1")
        .split_once("w:before=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(value, _)| value.parse::<u32>().unwrap())
        .unwrap();
    assert_eq!(before, Some(own + 2 * 187), "{heading}");
}

#[test]
fn a_table_beside_a_callout_keeps_the_spaces_where_they_are() {
    let parts = build(concat!(
        "> [!NOTE]\n> TA one\n\n| TB | TC |\n|---|---|\n| TD | TE |\n\n",
        "> [!TIP]\n> TF one\n",
    ));
    // C21: only a paragraph next to the callout holds its space; a table
    // cell's paragraph is in another flow, so the callout's last paragraph
    // keeps the padding and the space, and the cell's space after stays.
    let last = props(&parts.document, "TA one");
    assert!(last.contains("<w:spacing w:after=\"517\"/>"), "{last}");
    let cell = props(&parts.document, "TE");
    assert!(!cell.contains("w:after"), "{cell}");
}

#[test]
fn a_callout_that_starts_a_list_respaces_the_paragraph_before_it() {
    // The paragraph before the list grows by its new space after, which
    // shifts the list the emitter is writing; text that ends in characters
    // of several bytes must not trip the list's end.
    let parts = build("Crème éé\n\n- > [!NOTE]\n  > LA one\n- LB\n\nLC\n");
    assert_eq!(
        props(&parts.document, "Crème éé"),
        "<w:pStyle w:val=\"FirstParagraph\"/><w:spacing w:after=\"330\"/>"
    );
    let title = props(&parts.document, "Note");
    assert!(title.contains("<w:spacing w:before=\"517\""), "{title}");
    let last = props(&parts.document, "LA one");
    assert!(last.contains("<w:spacing w:after=\"187\"/>"), "{last}");
}

#[test]
fn a_callout_that_ends_the_body_or_a_note_keeps_its_padding_below() {
    let parts = build(concat!(
        "EA[^n]\n\n[^n]: > [!NOTE]\n    > EN one\n\n",
        "> [!TIP]\n> EB one\n",
    ));
    // C21: nothing follows to take the callout's space below, so its last
    // paragraph keeps only the padding, where Word's bar ends.
    let last = props(&parts.document, "EB one");
    assert!(last.contains("<w:spacing w:after=\"187\"/>"), "{last}");
    let note = props(&parts.footnotes, "EN one");
    assert!(note.contains("<w:spacing w:after=\"187\"/>"), "{note}");
}

/// The `w:pBdr` of the paragraph whose first text starts with `text`.
fn borders<'a>(document: &'a str, text: &str) -> &'a str {
    let props = props(document, text);
    let start = props.find("<w:pBdr>").unwrap_or_else(|| panic!("{text}"));
    let end = start + props[start..].find("</w:pBdr>").unwrap();
    &props[start..end]
}

#[test]
fn adjacent_one_line_boxes_never_share_their_borders() {
    let notebook = concat!(
        r#"{"cells":[{"cell_type":"code","execution_count":1,"id":"c","#,
        r#""metadata":{},"outputs":["#,
        r#"{"name":"stdout","output_type":"stream","text":["NB2\n"]},"#,
        r#"{"data":{"text/plain":["NB3"]},"execution_count":1,"#,
        r#""metadata":{},"output_type":"execute_result"}],"#,
        r#""source":["NB1 = 1"]}],"#,
        r#""metadata":{"language_info":{"name":"python"}},"#,
        r#""nbformat":4,"nbformat_minor":5}"#,
    );
    let parts = build_with(
        "[notebook]\nshow_prompts = false\n",
        concat!(
            "PA\n\n```\nOA\n```\n\n```\nOB\n```\n\n```\nOC\n```\n\n",
            ":::include cell.ipynb\n",
        ),
        &[("cell.ipynb", notebook)],
    );
    // Word joins adjacent paragraphs with equal borders into one box
    // (ECMA-376 §17.3.1.24): every other box splits its top and bottom
    // the other way, at the same 9.5 pt from the text.
    let texts = ["OA", "OB", "OC", "NB1", "NB2", "NB3"];
    for pair in texts.windows(2) {
        let (one, two) = (
            borders(&parts.document, pair[0]),
            borders(&parts.document, pair[1]),
        );
        assert_ne!(one, two, "{pair:?}");
    }
    for text in texts {
        let xml = borders(&parts.document, text);
        for tag in ["top", "bottom"] {
            let at = xml.find(&format!("<w:{tag} ")).unwrap();
            let border = &xml[at..at + xml[at..].find("/>").unwrap()];
            let value = |name: &str| {
                let (_, rest) =
                    border.split_once(&format!("{name}=\"")).unwrap();
                rest[..rest.find('"').unwrap()].parse::<f64>().unwrap()
            };
            let outside = value("w:space") + value("w:sz") / 8.0;
            assert_eq!(outside, 9.5, "{text} {tag}: {border}");
        }
    }
}

#[test]
fn error_outputs_take_the_error_box() {
    let parts = build("```{.text .output-stream-stderr}\nEA\n```\n");
    // C23: a 1.5 pt rule in colors.error on 7 % of it over the background,
    // the text 11 pt in.
    let error = props(&parts.document, "EA");
    assert!(error.contains(&side("left", 12, 8, "CC0000")), "{error}");
    assert!(error.contains(&side("right", 2, 8, "FBEDED")), "{error}");
    assert!(error.contains("w:fill=\"FBEDED\""), "{error}");
    assert!(
        error.contains("<w:ind w:left=\"220\" w:right=\"190\"/>"),
        "{error}"
    );
}

#[test]
fn a_prompt_sits_above_its_input() {
    let notebook = concat!(
        r#"{"cells":[{"cell_type":"code","execution_count":1,"id":"c","#,
        r#""metadata":{},"outputs":[],"source":["PX = 1"]}],"#,
        r#""metadata":{"language_info":{"name":"python"}},"#,
        r#""nbformat":4,"nbformat_minor":5}"#,
    );
    let parts = build_with(
        "[notebook]\nshow_prompts = true\n",
        "PA\n\n:::include cell.ipynb\n",
        &[("cell.ipynb", notebook)],
    );
    // D29: a muted mono line at 0.75em, no space above and P below. Its
    // line is the body's 1.6 of its own size, as in HTML and the PDF: 330
    // for DejaVu Sans Mono's single line, not the 337 of the defaults,
    // which are Libertinus Serif's.
    assert_eq!(
        props(&parts.document, "In [1]:"),
        "<w:pStyle w:val=\"CellPrompt\"/>"
    );
    let prompt = style(&parts.styles, "CellPrompt");
    assert!(prompt.contains("<w:keepNext/>"), "{prompt}");
    assert!(
        prompt.contains(
            "<w:spacing w:before=\"0\" w:after=\"253\" w:line=\"330\" \
             w:lineRule=\"auto\"/>"
        ),
        "{prompt}"
    );
    assert!(prompt.contains("<w:color w:val=\"5C626D\"/>"), "{prompt}");
    assert!(prompt.contains("<w:sz w:val=\"17\"/>"), "{prompt}");
}

#[test]
fn inline_code_equations_and_the_math_font_follow_the_design() {
    let parts = build("VA `code` VB\n");
    // C15: inline code at 10 pt on the code's background.
    let verbatim = style(&parts.styles, "VerbatimChar");
    assert!(verbatim.contains("<w:sz w:val=\"20\"/>"), "{verbatim}");
    assert!(verbatim.contains("w:fill=\"F2F1EC\""), "{verbatim}");
    assert!(verbatim.contains("w:ascii=\"DejaVu Sans Mono\""), "{verbatim}");
    // C27: 1.5em above and below a display equation.
    let equation = style(&parts.styles, "Equation");
    assert!(
        equation.contains("<w:spacing w:before=\"330\" w:after=\"330\""),
        "{equation}"
    );
    // C19: fonts.math, under the name an installed copy of layer 0's
    // answers to (its name table's, not Typst's alias).
    assert!(
        parts
            .settings
            .contains("<m:mathFont m:val=\"NewComputerModernMath\"/>"),
        "{}",
        parts.settings
    );
    let declared = "[design.fonts]\nmath = 'STIX Two Math'\n";
    let parts = build_with(declared, "VA $x$ VB\n", &[]);
    assert!(
        parts.settings.contains("<m:mathFont m:val=\"STIX Two Math\"/>"),
        "{}",
        parts.settings
    );
}
