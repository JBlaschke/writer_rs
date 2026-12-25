//! T16 end-to-end HTML builds, output safety and milestone stubs.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::str::contains;
use regex::Regex;
use scraper::{Html, Selector};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn writer() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_writer"));
    cmd.current_dir(root())
        .env_remove("RUST_LOG")
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("SOURCE_DATE_EPOCH");
    cmd
}

fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, contents) in files {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    dir
}

fn copy_example(dir: &Path) -> PathBuf {
    let src = root().join("examples/basic");
    let dst = dir.join("basic");
    std::fs::create_dir_all(dst.join("figures")).unwrap();
    for file in ["document.md", "writer.toml", "figures/plot.png"] {
        std::fs::copy(src.join(file), dst.join(file)).unwrap();
    }
    dst
}

#[test]
fn example_builds_standalone() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("d.html");
    let output = writer()
        .args(["build", "examples/basic/document.md", "-o"])
        .arg(&out)
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        Regex::new(r"^Wrote .*d\.html \([0-9.]+ (B|kB|MB)\)\n$")
            .unwrap()
            .is_match(&stdout),
        "{stdout}"
    );
    let html = std::fs::read_to_string(out).unwrap();
    let page = Html::parse_document(&html);
    let document = Selector::parse("[data-writer-document]").unwrap();
    assert_eq!(page.select(&document).count(), 1);
    assert!(!html.contains("asset:"));
    assert!(!html.contains("/__writer/"));
    let start = html.find("<main data-writer-document").unwrap();
    let end = start + html[start..].find("</main>").unwrap() + "</main>".len();
    let mut settings = insta::Settings::clone_current();
    settings.add_filter(r#"data:[^"']+"#, "[data]");
    settings.bind(|| {
        insta::assert_snapshot!("example_basic_main", &html[start..end])
    });
}

#[test]
fn example_builds_into_dist() {
    let dir = tempfile::tempdir().unwrap();
    let example = copy_example(dir.path());
    writer()
        .current_dir(&example)
        .args(["build", "document.md"])
        .assert()
        .success();
    assert!(example.join("dist/document.html").is_file());
}

#[test]
fn site_mode_writes_index_and_assets() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("site");
    let output = writer()
        .args(["build", "examples/basic/document.md", "--site", "-o"])
        .arg(&out)
        .assert()
        .success()
        .get_output()
        .clone();
    assert!(out.join("index.html").is_file());
    assert!(out.join("assets").is_dir());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 2, "{stdout}");
    assert!(stdout.contains("index.html ("), "{stdout}");
    assert!(stdout.contains(" files, "), "{stdout}");
    let html = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(!html.contains("asset:"));
    assert!(html.contains("assets/"));
}

#[test]
fn missing_input_exits_1() {
    let dir = tempfile::tempdir().unwrap();
    writer()
        .arg("build")
        .arg(dir.path().join("missing.md"))
        .assert()
        .code(1)
        .stderr(contains("missing.md"));
}

#[test]
fn unknown_theme_exits_1() {
    writer()
        .args(["build", "examples/basic/document.md", "--theme", "nope"])
        .assert()
        .code(1)
        .stderr(contains("theme 'nope'"));
}

#[test]
fn unknown_extension_exits_2() {
    writer()
        .args(["build", "document.txt"])
        .assert()
        .code(2)
        .stderr(contains("--format md|ipynb|typ"));
}

#[test]
fn output_over_input_is_refused() {
    let dir = project(&[("document.md", "# Unchanged\n")]);
    let input = dir.path().join("document.md");
    let original = std::fs::read(&input).unwrap();
    writer()
        .arg("build")
        .arg(&input)
        .arg("-o")
        .arg(&input)
        .assert()
        .code(2)
        .stderr(contains("refusing to write"));
    assert_eq!(std::fs::read(input).unwrap(), original);
}

#[test]
fn latex_builds_while_chrome_pdf_remains_pending() {
    let dir = tempfile::tempdir().unwrap();
    writer()
        .args(["build", "examples/basic/document.md", "--to", "latex", "-o"])
        .arg(dir.path().join("out.tex"))
        .assert()
        .success();
    let latex = std::fs::read_to_string(dir.path().join("out.tex")).unwrap();
    assert!(latex.contains("\\documentclass"), "{latex}");
    assert!(latex.contains("\\begin{document}"), "{latex}");
    assert!(dir.path().join("out_assets").is_dir());

    writer()
        .args([
            "build", "examples/basic/document.md", "--to", "pdf", "--engine",
            "chrome", "-o",
        ])
        .arg(dir.path().join("chrome.pdf"))
        .assert()
        .code(2)
        .stderr(contains("pdf --engine chrome: not implemented yet (T77)"));
    let mixed = dir.path().join("mixed");
    writer()
        .args(["build", "examples/basic/document.md", "--to", "html,pdf", "-o"])
        .arg(&mixed)
        .assert()
        .success();
    assert!(mixed.join("document.html").is_file());
    let pdf = std::fs::read(mixed.join("document.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(writer::pipeline::pdf::page_count(&pdf).is_some_and(|n| n > 0));
}

/// D68: a contents that lists nothing is left out of every output, which
/// then match a document's that turns the contents off, and a build of
/// every target warns once.
#[test]
fn an_empty_contents_is_left_out_of_every_output() {
    let config = "[pdf]\nsystem_fonts = false\n";
    let dir = project(&[
        ("toc/doc.md", "---\ntoc: true\n---\n\nPara.\n"),
        ("toc/writer.toml", config),
        ("plain/doc.md", "Para.\n"),
        ("plain/writer.toml", config),
    ]);
    let mut outputs = Vec::new();
    for name in ["toc", "plain"] {
        let project = dir.path().join(name);
        let output = writer()
            .current_dir(&project)
            .args(["build", "doc.md", "--to", "html,docx,latex,pdf"])
            .args(["-o", "out"])
            .assert()
            .success()
            .get_output()
            .clone();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let out = project.join("out");
        let read = |file: &str| std::fs::read_to_string(out.join(file));
        let docx = std::fs::File::open(out.join("doc.docx")).unwrap();
        let mut archive = zip::ZipArchive::new(docx).unwrap();
        let mut body = String::new();
        std::io::Read::read_to_string(
            &mut archive.by_name("word/document.xml").unwrap(),
            &mut body,
        )
        .unwrap();
        assert!(out.join("doc.pdf").is_file());
        outputs.push((
            stderr.matches("has no entries").count(),
            read("doc.html").unwrap(),
            read("doc.tex").unwrap(),
            body,
        ));
    }
    assert_eq!((outputs[0].0, outputs[1].0), (1, 0));
    assert!(!outputs[0].1.contains("<nav class=\"toc\""));
    assert!(!outputs[0].2.contains("tocdepth"));
    assert!(!outputs[0].3.contains("<w:sdt>"));
    assert_eq!(outputs[0].1, outputs[1].1, "HTML");
    assert_eq!(outputs[0].2, outputs[1].2, "LaTeX");
    assert_eq!(outputs[0].3, outputs[1].3, "Word");
}

#[test]
fn typst_target_on_typ_input_exits_2() {
    let dir = project(&[("document.typ", "Hello\n")]);
    writer()
        .arg("build")
        .arg(dir.path().join("document.typ"))
        .args(["--to", "typst"])
        .assert()
        .code(2)
        .stderr(contains("writer build part.md --to typst"));
}

#[test]
fn init_and_theme_ejection_are_available() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("report");
    writer().arg("init").arg(&project).assert().success();
    assert!(project.join("document.md").is_file());
    let theme = directory.path().join("theme");
    writer().args(["eject", "theme"]).arg(&theme).assert().success();
    assert!(theme.join("theme.toml").is_file());
}

#[test]
fn licenses_flag() {
    writer()
        .arg("--licenses")
        .assert()
        .success()
        .stdout(writer::vendor::licenses());
    writer().assert().code(2);
}

#[test]
fn version_flag() {
    let prefix = concat!("writer ", env!("CARGO_PKG_VERSION"));
    writer()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicates::str::starts_with(prefix));
}

#[test]
fn duplicate_targets_build_once() {
    let dir = tempfile::tempdir().unwrap();
    let output = writer()
        .args([
            "build", "examples/basic/document.md", "--to", "html,html", "-o",
        ])
        .arg(dir.path().join("out.html"))
        .assert()
        .success()
        .get_output()
        .clone();
    assert_eq!(String::from_utf8(output.stdout).unwrap().lines().count(), 1);
}

#[test]
fn config_errors_exit_2_and_quiet_hides_success() {
    writer()
        .args([
            "--config", "missing.toml", "build", "examples/basic/document.md",
        ])
        .assert()
        .code(2)
        .stderr(contains("config:"));
    let dir = tempfile::tempdir().unwrap();
    writer()
        .args(["-q", "build", "examples/basic/document.md", "-o"])
        .arg(dir.path().join("quiet.html"))
        .assert()
        .success()
        .stdout("")
        .stderr("");
}

#[test]
fn front_matter_controls_existing_directory_output() {
    let dir = project(&[
        ("document.md", "---\nhtml: {standalone: false}\n---\n# Site\n"),
        ("writer.toml", "[pdf]\nsystem_fonts = false\n"),
    ]);
    let out = dir.path().join("site");
    std::fs::create_dir(&out).unwrap();
    writer()
        .arg("build")
        .arg(dir.path().join("document.md"))
        .arg("-o")
        .arg(&out)
        .assert()
        .success();
    assert!(out.join("index.html").is_file());

    std::fs::write(
        dir.path().join("document.md"),
        "---\nhtml: {standalone: true}\n---\n# Standalone\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("writer.toml"),
        "[html]\nstandalone = false\n[pdf]\nsystem_fonts = false\n",
    )
    .unwrap();
    writer()
        .arg("build")
        .arg(dir.path().join("document.md"))
        .arg("-o")
        .arg(&out)
        .assert()
        .code(2)
        .stderr(contains("names a directory"));
}

#[test]
fn an_svg_with_text_takes_its_natural_size_without_font_warnings() {
    // Each output measures an image that sets no width by decoding its SVG
    // without fonts, where usvg warns "No match for '...' font-family." for
    // each run of text: none of it may reach the build's log. One process
    // per output, as the decode is memoized and a file's size cached: a
    // single `--to` list would measure once.
    let svg = concat!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="40">"#,
        r#"<text x="10" y="25" font-family="'Label Sans', sans-serif">"#,
        "Label</text></svg>",
    );
    let dir = project(&[
        ("document.md", "![A label.](label.svg)\n"),
        ("label.svg", svg),
        ("writer.toml", "[pdf]\nsystem_fonts = false\n"),
    ]);
    for target in ["html", "pdf", "docx", "latex", "typst"] {
        let output = writer()
            .arg("build")
            .arg(dir.path().join("document.md"))
            .args(["--to", target])
            .assert()
            .success()
            .get_output()
            .clone();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!stderr.contains("No match for"), "{target}: {stderr}");
    }
    // The decode still gives the size: 120 x 40 CSS px is 90 x 30 pt.
    let typst = dir.path().join("dist/document.typ");
    let typst = std::fs::read_to_string(typst).unwrap();
    assert!(typst.contains("calc.min(90pt,"), "{typst}");
}

/// The number in `text` right after the first `prefix`.
fn number_after(text: &str, prefix: &str) -> f64 {
    let start = text.find(prefix).unwrap_or_else(|| panic!("{prefix}: {text}"));
    let rest = &text[start + prefix.len()..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(rest.len());
    rest[..end].parse().unwrap_or_else(|_| panic!("{prefix}: {text}"))
}

#[test]
fn an_svg_sized_by_its_content_takes_the_size_typst_draws_everywhere() {
    // No viewBox and no width or height: usvg sizes the SVG from the origin
    // to its content's far edges. Measured without fonts, it drops the text
    // and keeps the rectangle's 30 x 15 pt; every output measures it with
    // the PDF's fonts instead, without a warning, and draws it in them: the
    // text names no family, so it takes the body's, which is not Typst's
    // own first.
    let svg = concat!(
        r#"<svg xmlns="http://www.w3.org/2000/svg">"#,
        r#"<rect width="40" height="20"/>"#,
        r#"<text x="10" y="80" font-size="40">Wide text here</text></svg>"#,
    );
    let config = concat!(
        "[pdf]\nsystem_fonts = false\n",
        "[design.fonts]\nbody = \"DejaVu Sans Mono\"\n",
    );
    let document = concat!(
        "![A label.](bare.svg)\n\n",
        "![Both sides.](bare.svg){width=600px height=200px}\n",
    );
    let dir = project(&[
        ("document.md", document),
        ("bare.svg", svg),
        ("writer.toml", config),
    ]);
    for target in ["html", "pdf", "docx", "latex", "typst"] {
        let output = writer()
            .arg("build")
            .arg(dir.path().join("document.md"))
            .args(["--to", target])
            .assert()
            .success()
            .get_output()
            .clone();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!stderr.contains("No match for"), "{target}: {stderr}");
    }
    let dist = dir.path().join("dist");
    // LaTeX's rendition is Typst's drawing of the SVG at its own size, in
    // the body's family: Typst's own, Libertinus Serif, would make it
    // 188.49 x 67.38 pt.
    let rendition = std::fs::read(dist.join("document_assets/bare.svg.pdf"));
    let rendition = String::from_utf8_lossy(&rendition.unwrap()).into_owned();
    assert!(rendition.contains("DejaVuSansMono"), "{rendition}");
    let width = number_after(&rendition, "MediaBox[0 0 ");
    let height = number_after(&rendition, &format!("MediaBox[0 0 {width} "));
    assert!(width > 250.0 && height > 60.0, "{width} x {height}");
    let near = |value: f64, expected: f64, unit: f64| {
        assert!((value - expected).abs() <= unit, "{value} != {expected}");
    };
    let typst = std::fs::read_to_string(dist.join("document.typ")).unwrap();
    near(number_after(&typst, "calc.min("), width, 0.01);
    let ratio = typst.split("region.height * ").nth(1).unwrap();
    near(number_after(ratio, " / "), height, 0.01);
    // HTML gives the SVG the view Typst draws it in, without which a
    // browser crops it where the PDF scales it, and its ratio, which WebKit
    // does not take from the view.
    let html = std::fs::read_to_string(dist.join("document.html")).unwrap();
    let image = html.split("<img ").nth(1).unwrap();
    near(number_after(image, "width:") * 0.75, width, 0.01);
    let view = image.split("#svgView(viewBox(0,0,").nth(1).unwrap();
    near(number_after(view, "") * 0.75, width, 0.01);
    near(number_after(view, ",") * 0.75, height, 0.01);
    let ratio = image.split("aspect-ratio:").nth(1).unwrap();
    near(number_after(ratio, "") * 0.75, width, 0.01);
    near(number_after(ratio, "/") * 0.75, height, 0.01);
    // With both sides set, the view stretches the drawing to the box, as
    // every output does, and the box takes no ratio from the drawing.
    let both = html.split("<img ").nth(2).unwrap();
    let both = both.split('>').next().unwrap();
    let view = both.split("#svgView(viewBox(0,0,").nth(1).unwrap();
    near(number_after(view, "") * 0.75, width, 0.01);
    near(number_after(view, ",") * 0.75, height, 0.01);
    assert!(view.contains(";preserveAspectRatio(none))\""), "{both}");
    assert!(both.contains("width:600px;height:200px\""), "{both}");
    assert!(!both.contains("aspect-ratio"), "{both}");
    let docx = std::fs::File::open(dist.join("document.docx")).unwrap();
    let mut archive = zip::ZipArchive::new(docx).unwrap();
    let mut body = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("word/document.xml").unwrap(),
        &mut body,
    )
    .unwrap();
    near(number_after(&body, "<wp:extent cx=\"") / 12700.0, width, 0.01);
    near(number_after(&body, "\" cy=\"") / 12700.0, height, 0.01);
    // Word's PNG fallback, at two pixels per point, has that size too.
    let mut png = Vec::new();
    std::io::Read::read_to_end(
        &mut archive.by_name("word/media/w1.png").unwrap(),
        &mut png,
    )
    .unwrap();
    let pixels = |at: usize| {
        f64::from(u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
    };
    near(pixels(16) / 2.0, width, 1.0);
    near(pixels(20) / 2.0, height, 1.0);
    let tex = std::fs::read_to_string(dist.join("document.tex")).unwrap();
    near(number_after(&tex, "\\ifdim "), width, 0.01);
    // The PDF clips the image to the box Typst gives it, and draws the SVG
    // in it at 0.75 pt per CSS pixel: unscaled, in the box's size.
    let pdf = std::fs::read(dist.join("document.pdf")).unwrap();
    let page = inflated_streams(&pdf)
        .into_iter()
        .find(|stream| stream.contains("/Alt(A label.)"))
        .unwrap();
    let clip = page.split("/Alt(A label.)>>BDC").nth(1).unwrap();
    let corner: Vec<f64> = clip
        .split_whitespace()
        .filter_map(|token| token.parse().ok())
        .take(6)
        .collect();
    near(corner[2] - corner[0], width, 0.01);
    near(corner[1] - corner[5], height, 0.01);
    let drawing = clip.split("W\nn\nq ").nth(1).unwrap();
    assert!(drawing.starts_with("0.75 0 0 -0.75 "), "{drawing}");
}

/// The Flate streams of a PDF, inflated.
fn inflated_streams(pdf: &[u8]) -> Vec<String> {
    let find = |from: usize, needle: &[u8]| {
        let found = pdf[from..].windows(needle.len()).position(|w| w == needle);
        found.map(|at| from + at)
    };
    let mut streams = Vec::new();
    let mut at = 0;
    while let Some(start) = find(at, b"stream\n").map(|at| at + 7) {
        let Some(end) = find(start, b"endstream") else {
            break;
        };
        let mut inflated = Vec::new();
        let mut decoder = flate2::read::ZlibDecoder::new(&pdf[start..end]);
        if std::io::Read::read_to_end(&mut decoder, &mut inflated).is_ok() {
            streams.push(String::from_utf8_lossy(&inflated).into_owned());
        }
        at = end + b"endstream".len();
    }
    streams
}

#[test]
fn a_header_svg_sized_by_its_content_is_drawn_in_the_header_font_in_word() {
    // Word's PNG of a header image is drawn at the image's width in the
    // `Header` style's family, as the PDF draws it and natural_size measures
    // it: in the body's, the text would be narrower, and the PNG, scaled to
    // the same width, taller than its box.
    let svg = concat!(
        r#"<svg xmlns="http://www.w3.org/2000/svg">"#,
        r#"<rect width="40" height="20"/>"#,
        r#"<text x="10" y="80" font-size="40">Wide text here</text></svg>"#,
    );
    let config = concat!(
        "[pdf]\nsystem_fonts = false\n",
        "[design.styles.Header]\nfont = \"DejaVu Sans Mono\"\n",
        "[design.page.header]\nimage = { src = 'bare.svg' }\n",
    );
    let dir = project(&[
        ("document.md", "Body.\n"),
        ("bare.svg", svg),
        ("writer.toml", config),
    ]);
    writer()
        .arg("build")
        .arg(dir.path().join("document.md"))
        .args(["--to", "docx"])
        .assert()
        .success();
    let docx = std::fs::File::open(dir.path().join("dist/document.docx"));
    let mut archive = zip::ZipArchive::new(docx.unwrap()).unwrap();
    let mut header = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("word/header1.xml").unwrap(),
        &mut header,
    )
    .unwrap();
    let width = number_after(&header, "<wp:extent cx=\"") / 12700.0;
    let height = number_after(&header, "\" cy=\"") / 12700.0;
    // DejaVu Sans Mono's 1233/2048 em a glyph, 14 of them at 40 px.
    let expected = (10.0 + 14.0 * 40.0 * 1233.0 / 2048.0) * 0.75;
    assert!((width - expected).abs() <= 0.01, "{width} != {expected}");
    let names: Vec<String> =
        archive.file_names().map(|name| name.unwrap().into_owned()).collect();
    let mut pngs = names.iter().filter(|name| name.ends_with(".png"));
    let name = pngs.next().unwrap();
    assert_eq!(pngs.next(), None, "{names:?}");
    let mut png = Vec::new();
    std::io::Read::read_to_end(&mut archive.by_name(name).unwrap(), &mut png)
        .unwrap();
    let pixels = |at: usize| {
        f64::from(u32::from_be_bytes(png[at..at + 4].try_into().unwrap()))
    };
    assert!((pixels(16) / 2.0 - width).abs() <= 1.0, "{width}");
    assert!((pixels(20) / 2.0 - height).abs() <= 1.0, "{height}");
}
