//! Images without a size take one natural size in every format (design.md
//! §4.5), whatever their URL's query or fragment and their EXIF Orientation.

use std::path::PathBuf;

use writer::assets::emit::OutputMode;
use writer::assets::registry::AssetRegistry;
use writer::config::Config;
use writer::design::Design;
use writer::error::Diagnostics;
use writer::html::{self, BuildInfo, RenderInput};
use writer::ir::{
    Attrs, Block, DocMeta, Document, Features, Inline, Resolved, SourceInfo,
    SourceKind,
};
use writer::latex;
use writer::pipeline::{self, BuildOptions, Prepared};
use writer::typst::emit::{AssetPaths, EmitOptions, emit};

/// 300 x 150 px at 300 dpi: 72 x 36 pt.
const JPEG: &[u8] = include_bytes!("fixtures/docx/images/jfif300.jpg");

/// [`JPEG`] with an EXIF APP1 segment after its JFIF APP0 whose IFD0 holds
/// the Orientation `value`.
fn oriented_jpeg(value: u16) -> Vec<u8> {
    let app0_end = 4 + usize::from(u16::from_be_bytes([JPEG[4], JPEG[5]]));
    // A big-endian TIFF header, IFD0 at 8 with one entry, Orientation
    // (0x0112) as one SHORT, and no next IFD.
    let mut tiff = b"MM\0*".to_vec();
    tiff.extend_from_slice(&8_u32.to_be_bytes());
    tiff.extend_from_slice(&1_u16.to_be_bytes());
    tiff.extend_from_slice(&[0x01, 0x12, 0, 3, 0, 0, 0, 1]);
    tiff.extend_from_slice(&value.to_be_bytes());
    tiff.extend_from_slice(&[0; 6]);
    let mut app1 = vec![0xff, 0xe1];
    app1.extend_from_slice(&(8 + tiff.len() as u16).to_be_bytes());
    app1.extend_from_slice(b"Exif\0\0");
    app1.extend_from_slice(&tiff);
    let mut bytes = JPEG[..app0_end].to_vec();
    bytes.extend_from_slice(&app1);
    bytes.extend_from_slice(&JPEG[app0_end..]);
    bytes
}

fn prepare(markdown: &str) -> (tempfile::TempDir, BuildOptions, Prepared) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::write(root.join("turned.jpg"), oriented_jpeg(6)).unwrap();
    std::fs::write(root.join("upright.jpg"), oriented_jpeg(3)).unwrap();
    std::fs::write(root.join("document.md"), markdown).unwrap();
    let options = BuildOptions::new(root.join("document.md"));
    let prepared = pipeline::prepare(&options).unwrap();
    (directory, options, prepared)
}

fn html_body(options: &BuildOptions, prepared: &Prepared) -> String {
    let theme = pipeline::resolve_theme(prepared, options).unwrap();
    let mut assets = prepared.assets.clone();
    html::render(RenderInput {
        document: &prepared.document,
        assets: &mut assets,
        theme: &theme,
        config: &prepared.config,
        design: &prepared.design,
        output: OutputMode::Standalone,
        build: BuildInfo::build(true),
        math: &mut html::emit::KatexOnly::default(),
    })
    .unwrap()
    .html
}

fn typst_source(prepared: &Prepared) -> String {
    let options = EmitOptions {
        config: &prepared.config,
        design: &prepared.design,
        assets: AssetPaths::Virtual,
        template: None,
        bibliography: Vec::new(),
        style: "ieee".into(),
        footnote_prefix: String::new(),
        fragment: false,
    };
    emit(&prepared.document, &prepared.assets, &options).unwrap().text
}

fn img_styles(html: &str) -> Vec<&str> {
    html.split("<img ")
        .skip(1)
        .map(|tag| {
            let tag = &tag[..tag.find('>').unwrap()];
            let style = tag.split(" style=\"").nth(1).unwrap_or("\"");
            &style[..style.find('"').unwrap()]
        })
        .collect()
}

#[test]
fn a_query_or_fragment_keeps_the_html_natural_width() {
    let mut assets = AssetRegistry::new();
    let id = assets.register_bytes(JPEG.to_vec(), "image/jpeg", "plot.jpg");
    let image = |suffix: &str| Inline::Image {
        alt: Vec::new(),
        url: format!("asset:{id}{suffix}"),
        title: None,
        attrs: Attrs::default(),
    };
    let document = Document {
        meta: DocMeta::default(),
        blocks: vec![Block::paragraph(vec![
            image(""),
            image("?v=2"),
            image("#frag"),
        ])],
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
    let config = Config::default();
    let design = Design::default();
    let mut math = html::emit::KatexOnly::default();
    let mut diagnostics = Diagnostics::new();
    let body = html::emit::emit(
        &document,
        &mut html::emit::EmitOptions {
            config: &config,
            design: &design,
            positions: false,
            includes: &document.includes,
            math: &mut math,
            assets: &mut assets,
            diagnostics: &mut diagnostics,
        },
    )
    .body;
    // 300 px at 300 dpi: 72 pt, 96 CSS px.
    assert!(body.contains("?v=2\"") && body.contains("#frag\""), "{body}");
    assert_eq!(img_styles(&body), ["width:96px"; 3], "{body}");
}

#[test]
fn a_quarter_turn_shows_turned_in_typst_and_html_and_stored_in_latex() {
    let (_directory, options, prepared) =
        prepare("![](turned.jpg)\n\n![](upright.jpg)\n");
    // Typst and Chrome turn the image: 36 x 72 pt shown, 72 x 36 upright.
    let source = typst_source(&prepared);
    let turned = "calc.min(36pt, region.width, region.height * 36 / 72)";
    let upright = "calc.min(72pt, region.width, region.height * 72 / 36)";
    let at = |call| source.find(call).unwrap_or_else(|| panic!("{source}"));
    assert!(at(turned) < at(upright), "{source}");
    let html = html_body(&options, &prepared);
    assert_eq!(img_styles(&html), ["width:48px", "width:96px"], "{html}");
    // pdfLaTeX and XeLaTeX draw the stored pixels: 72 pt wide either way.
    let tex = latex::render(
        &prepared.document, &prepared.assets, &prepared.config,
        &prepared.design, "document",
    )
    .unwrap()
    .tex;
    let width = "width=\\ifdim 72bp>\\linewidth\\linewidth\\else 72bp\\fi";
    assert_eq!(tex.matches(width).count(), 2, "{tex}");
}
