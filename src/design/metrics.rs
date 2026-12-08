//! Bundled line metrics of common font families (T106, design.md §7.4).
//!
//! Word's `w:line` and the PDF's line box depend on a family's single line
//! and the part of it above the baseline. writer looks a family up in
//! `metrics.toml` before it reads any font file, so the same document gives
//! the same DOCX and PDF on a machine that lacks the family's files.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// One family's line metrics: Word's single line and its ascent in em, and
/// the regular face's own ascents and descents in font units.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyMetrics {
    /// Word's single line in em (design.md §7.4).
    pub s: f64,
    /// The part of the single line above the baseline, in em.
    pub a: f64,
    /// Font units per em.
    pub upm: u16,
    /// `hhea` ascender.
    pub hhea_ascent: i32,
    /// `hhea` descender (negative below the baseline).
    pub hhea_descent: i32,
    /// `hhea` line gap.
    pub hhea_gap: i32,
    /// OS/2 `sTypoAscender`.
    pub typo_ascent: i32,
    /// OS/2 `sTypoDescender` (negative below the baseline).
    pub typo_descent: i32,
    /// OS/2 `usWinAscent`.
    pub win_ascent: i32,
    /// OS/2 `usWinDescent` (positive below the baseline).
    pub win_descent: i32,
    /// `post` `underlinePosition`: the underline's centre, negative below
    /// the baseline, as Typst draws it.
    pub underline_position: i32,
    /// `post` `underlineThickness`.
    pub underline_thickness: i32,
    /// The advance of U+200A (hair space) in font units, where the face
    /// has the character.
    #[serde(default)]
    pub hair_space: Option<i32>,
    /// `s` and `a` are Word's measured lines, not the formula's: Cambria
    /// Math, whose tall win metrics Word does not use (T103).
    #[serde(default)]
    pub measured: bool,
}

impl FamilyMetrics {
    /// The underline's top edge below the baseline and its thickness, in
    /// em: the line Typst draws centred on `underline_position`, as CSS's
    /// `text-underline-offset` and `text-decoration-thickness` give it.
    pub fn underline(&self) -> (f64, f64) {
        let upm = f64::from(self.upm);
        let thickness = f64::from(self.underline_thickness) / upm;
        let centre = -f64::from(self.underline_position) / upm;
        (centre - thickness / 2.0, thickness)
    }
}

/// The bundled table, keyed by the family in lower case.
pub fn table() -> &'static BTreeMap<String, FamilyMetrics> {
    static TABLE: OnceLock<BTreeMap<String, FamilyMetrics>> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("metrics.toml"))
            .expect("src/design/metrics.toml is valid")
    })
}

/// The bundled metrics of `family`, matched without regard to case.
pub fn lookup(family: &str) -> Option<&'static FamilyMetrics> {
    table().get(&family.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_follows_the_formula() {
        for (family, row) in table() {
            let win = f64::from(row.win_ascent + row.win_descent);
            let hhea = f64::from(row.hhea_ascent - row.hhea_descent);
            let gap = f64::from(row.hhea_gap.max(0));
            let upm = f64::from(row.upm);
            // A measured row is the face's hhea line (Cambria Math).
            let s = if row.measured {
                (hhea + gap) / upm
            } else {
                (win + (gap - (win - hhea)).max(0.0)) / upm
            };
            let a = s + f64::from(row.hhea_descent) / upm;
            assert!((row.s - s).abs() < 1e-9, "{family}: s {} vs {s}", row.s);
            assert!((row.a - a).abs() < 1e-9, "{family}: a {} vs {a}", row.a);
        }
    }

    #[test]
    fn the_underline_is_centred_on_the_post_position() {
        // Libertinus Serif: position -78, thickness 40 of 1000 units, which
        // Typst draws 0.44 pt thick, centred 0.858 pt below an 11 pt
        // baseline (T111).
        let (top, thickness) = lookup("Libertinus Serif").unwrap().underline();
        assert!((top - 0.058).abs() < 1e-9, "{top}");
        assert!((thickness - 0.04).abs() < 1e-9, "{thickness}");
    }

    #[test]
    fn lookup_ignores_case() {
        assert_eq!(lookup("Libertinus Serif").map(|row| row.s), Some(1.14));
        assert!(lookup("No Such Family").is_none());
    }
}
