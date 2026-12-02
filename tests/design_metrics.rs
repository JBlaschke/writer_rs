//! T106: bundled line metrics and the missing-family warning.

use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

use assert_cmd::Command;
use writer::design::metrics;

fn writer(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_writer"));
    command
        .current_dir(root)
        .env_remove("RUST_LOG")
        .env("SOURCE_DATE_EPOCH", "1700000000");
    command
}

#[test]
fn the_table_matches_r12s_measured_families() {
    // R12 §2.1's table: single line s and ascent A in em.
    let r12 = [
        ("Source Sans 3", 1.424, 1.024),
        ("Libertinus Serif", 1.140, 0.894),
        ("DejaVu Sans Mono", 2384.0 / 2048.0, 1901.0 / 2048.0),
        ("New Computer Modern", 1.417, 1.127),
        ("Arial", 1.1499, 0.938),
        ("Times New Roman", 1.1499, 0.934),
    ];
    for (family, s, a) in r12 {
        let row = metrics::lookup(family).unwrap_or_else(|| panic!("{family}"));
        assert!((row.s - s).abs() < 0.001, "{family}: s {}", row.s);
        assert!((row.a - a).abs() < 0.001, "{family}: a {}", row.a);
    }
    for family in
        ["Calibri", "Calibri Light", "Consolas", "Cambria Math", "Georgia"]
    {
        assert!(metrics::lookup(family).is_some(), "{family}");
    }
}

#[test]
fn every_row_has_the_six_ascent_and_descent_columns() {
    for (family, row) in metrics::table() {
        assert!(row.upm > 0, "{family}");
        assert!(row.hhea_ascent > 0 && row.hhea_descent < 0, "{family}");
        assert!(row.typo_ascent > 0 && row.typo_descent < 0, "{family}");
        assert!(row.win_ascent > 0 && row.win_descent > 0, "{family}");
        assert_eq!(family, &family.to_lowercase());
    }
}

#[test]
fn two_unknown_families_used_twice_give_two_warnings() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(root.join("document.md"), "Body only.\n").unwrap();
    fs::write(
        root.join("writer.toml"),
        "[pdf]\nsystem_fonts = false\n\n\
         [design.fonts]\n\
         body = \"Unknown Audit Serif\"\n\
         heading = \"Unknown Audit Serif\"\n\
         mono = \"Unknown Audit Mono\"\n\n\
         [design.styles.\"Source Code\"]\n\
         font = \"Unknown Audit Mono\"\n",
    )
    .unwrap();
    let output = writer(root)
        .args(["check", "document.md", "--target", "docx", "--format", "json"])
        .assert()
        .success()
        .get_output()
        .clone();
    let findings: serde_json::Value =
        serde_json::from_slice(&output.stdout).unwrap();
    let mut families: Vec<String> = findings
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["code"] == "design-font-metrics")
        .map(|finding| finding["message"].as_str().unwrap().to_owned())
        .collect();
    families.sort();
    assert_eq!(families.len(), 2, "{families:?}");
    assert!(families[0].contains("Unknown Audit Mono"));
    assert!(families[1].contains("Unknown Audit Serif"));
}

#[test]
fn a_known_family_gives_no_warning() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(root.join("document.md"), "Body only.\n").unwrap();
    fs::write(
        root.join("writer.toml"),
        "[pdf]\nsystem_fonts = false\n\n[design.fonts]\nbody = \"Georgia\"\n",
    )
    .unwrap();
    let output = writer(root)
        .args(["check", "document.md", "--target", "docx", "--format", "json"])
        .assert()
        .success()
        .get_output()
        .clone();
    let findings: serde_json::Value =
        serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        !findings
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["code"] == "design-font-metrics")
    );
}

fn docx_styles(bytes: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut styles = String::new();
    archive
        .by_name("word/styles.xml")
        .unwrap()
        .read_to_string(&mut styles)
        .unwrap();
    styles
}

/// Probe (h): Georgia at 1.4 needs Georgia's single line. Without the
/// system's fonts writer used to fall back to Calibri's (w:line 275); the
/// table gives 296 either way. The system's fonts may hold Georgia's faces,
/// which a style that sets a weight then names (T117, C76, C77): Georgia
/// Bold is Georgia, bold, so the builds differ in `w:rFonts` alone.
#[test]
fn probe_h_writes_the_same_lines_with_and_without_system_fonts() {
    let mut builds = Vec::new();
    for system_fonts in [true, false] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        fs::write(root.join("document.md"), "Body text.\n").unwrap();
        fs::write(
            root.join("writer.toml"),
            format!(
                "[pdf]\nsystem_fonts = {system_fonts}\n\n\
                 [design.fonts]\nbody = \"Georgia\"\n\n\
                 [design.text]\nline_height = 1.4\n"
            ),
        )
        .unwrap();
        writer(root)
            .args(["build", "document.md", "--to", "docx", "-o", "out.docx"])
            .assert()
            .success();
        builds.push(fs::read(root.join("out.docx")).unwrap());
    }
    let styles: Vec<_> =
        builds.iter().map(|build| docx_styles(build)).collect();
    assert!(styles[0].contains("w:line=\"296\""));
    assert!(!styles[0].contains("w:line=\"275\""));
    let faceless = |styles: &str| {
        let mut rest = styles;
        let mut kept = String::new();
        while let Some(at) = rest.find("<w:rFonts ") {
            kept.push_str(&rest[..at]);
            rest = &rest[at + rest[at..].find("/>").unwrap() + 2..];
        }
        kept + rest
    };
    assert_eq!(faceless(&styles[0]), faceless(&styles[1]));
}
