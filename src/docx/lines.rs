//! Word's single line, the unit of `w:lineRule="auto"` spacing.
//!
//! HTML and Typst scale a `line_height` multiple by the font size. Word's
//! `auto` rule scales the font's single line instead: the OS/2 Windows
//! ascent plus descent, and any `hhea` line gap beyond them, per em (Calibri
//! 1.22, Source Sans 3 1.42). Writer divides the multiple by the single line
//! of the font it applies to, so a Word line is `n × size` as in the other
//! formats while still scaling with each paragraph's size.
//!
//! The PDF lays its lines out as Word's line box (design.md §6.2), so the
//! Typst package gets the same single line and the part of it above the
//! baseline for every family the design names ([`WordLines::to_json`]).
//!
//! The same sources give Word its faces (T117, C76, C77): a `weight` selects
//! the face Typst selects, which Word reaches by name ([`WordFace`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::OnceLock;

use typst::foundations::Bytes;
use typst::text::{
    Font, FontBook, FontInfo, FontStyle, FontVariant, FontWeight, StandardAxes,
};

use crate::design::{Design, FontRef, LineHeight, Weight};

/// Calibri's single line, 2500/2048 em. Calibri is the font of writer's
/// generated styles, and the value stands in for a family that neither the
/// bundled table nor a font file resolves (`check` warns of each one,
/// `design-font-metrics`).
pub const DEFAULT_SINGLE_LINE: f64 = 2500.0 / 2048.0;

/// A font's line metrics in ems, as Word reads them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineMetrics {
    /// The height of a single line.
    pub single: f64,
    /// The part of a single line above the baseline.
    pub ascent: f64,
}

/// Line metrics of the design's font families, in ems.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WordLines {
    /// Single lines, keyed by lowercase family name.
    single: BTreeMap<String, f64>,
    /// Ascents of the families read from a font, keyed the same way.
    ascent: BTreeMap<String, f64>,
    /// The families that no source resolved, in lower case.
    missing: BTreeSet<String>,
    /// The readable faces of each family the design names, by its lowercase
    /// name, each with how Word reaches it by itself (T117,
    /// [`Self::load_faces`]).
    faces: BTreeMap<String, Vec<(FontInfo, WordFace)>>,
    /// The family of each face Word reaches by a name of its own, by that
    /// name in lower case ("libertinus serif semibold"), so that a style
    /// whose `w:rFonts` names the face has its family's single line.
    aliases: BTreeMap<String, String>,
}

/// How Word reaches a face (T117, C77): by a family name, `w:rFonts`, and
/// the bold and italic bits, `w:b` and `w:i`. Word groups faces by their
/// legacy family, name ID 1, of up to four faces each, which OS/2
/// `fsSelection`'s bold (bit 5) and italic (bit 0) tell apart; it does not
/// read name ID 16, the typographic family Typst and CSS group faces by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordFace {
    /// The family `w:rFonts` names.
    pub name: String,
    /// The face is its legacy family's bold: `w:b`.
    pub bold: bool,
    /// The face is its legacy family's italic: `w:i`.
    pub italic: bool,
}

/// What a style or a run looks a face up by ([`WordLines::face`]): the
/// family it is set in, its weight and whether it is italic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceQuery {
    /// The family, as the design or the style names it.
    pub family: String,
    /// The design's weight.
    pub weight: Weight,
    /// Whether the text is italic.
    pub italic: bool,
}

impl FaceQuery {
    /// The query of Strong inside text of this query (C78): the same
    /// family and slant, 300 heavier up to 900, as Typst's `strong` adds
    /// 300 to the weight around it.
    #[must_use]
    pub fn stronger(&self) -> Self {
        let weight = Weight(self.weight.0.saturating_add(300).min(900));
        Self { weight, ..self.clone() }
    }
}

impl WordLines {
    /// Reads the single lines of the families the design names, when a
    /// `line_height` multiple needs them.
    ///
    /// The sources, nearest first: the design's font files, writer's
    /// bundled table (`src/design/metrics.toml`), the `font_paths`
    /// directories, writer's embedded fonts and, with `system_fonts`, the
    /// system's fonts. The table comes before every source that depends on
    /// the machine, so a family it holds gives the same lines everywhere. A
    /// family found in none of them uses [`DEFAULT_SINGLE_LINE`].
    pub fn load(
        design: &Design, font_paths: &[PathBuf], system_fonts: bool,
    ) -> Self {
        let multiple = |height: Option<LineHeight>| {
            matches!(height, Some(LineHeight::Multiple(_)))
        };
        if multiple(design.text.line_height)
            || design.styles.values().any(|style| multiple(style.line_height))
        {
            Self::load_declared(design, font_paths, system_fonts)
        } else {
            Self::default()
        }
    }

    /// Reads the line metrics of the families a declared design names,
    /// whatever its line heights: the PDF lays every line of a declared
    /// design out as Word's line box (design.md §6.2). The sources are
    /// those of [`load`](Self::load).
    pub fn load_declared(
        design: &Design, font_paths: &[PathBuf], system_fonts: bool,
    ) -> Self {
        let mut lines = Self::default();
        if !design.declared {
            return lines;
        }
        let mut missing = families(design);
        let files: Vec<Font> = design
            .font_files()
            .iter()
            .filter_map(|path| std::fs::read(path).ok())
            .flat_map(|data| Font::iter(Bytes::new(data)))
            .collect();
        lines.resolve(&mut missing, files.iter().map(Font::info), |index| {
            files.get(index).cloned()
        });
        lines.resolve_table(&mut missing);
        for dir in font_paths {
            if missing.is_empty() {
                break;
            }
            let found: Vec<_> = typst_kit::fonts::scan(dir)
                .map(|(path, info)| (path.path, path.index, info))
                .collect();
            lines.resolve_paths(&mut missing, &found);
        }
        if !missing.is_empty() {
            let embedded: Vec<_> = crate::typst::fonts::embedded().collect();
            lines.resolve(
                &mut missing,
                embedded.iter().map(|(_, info)| info),
                |index| embedded.get(index).map(|(font, _)| font.clone()),
            );
        }
        if system_fonts && !missing.is_empty() {
            lines.resolve_paths(&mut missing, system());
        }
        lines.missing = missing;
        lines
    }

    /// The families, in lower case, that neither the bundled table nor any
    /// font source resolved: their Word lines use [`DEFAULT_SINGLE_LINE`]
    /// and the PDF measures the face Typst selects.
    pub fn unresolved(&self) -> impl Iterator<Item = &str> {
        self.missing.iter().map(String::as_str)
    }

    /// Records a family's single line in ems.
    #[must_use]
    pub fn with(mut self, family: &str, single_line: f64) -> Self {
        self.single.insert(family.to_lowercase(), single_line);
        self
    }

    /// The family's single line in ems, or [`DEFAULT_SINGLE_LINE`]; a
    /// face's own name ([`WordFace`]) has its family's.
    pub fn single_line(&self, family: Option<&str>) -> f64 {
        family
            .map(str::to_lowercase)
            .and_then(|family| {
                let family = self.aliases.get(&family).unwrap_or(&family);
                self.single.get(family).copied()
            })
            .unwrap_or(DEFAULT_SINGLE_LINE)
    }

    /// The `w:line` value, in 240ths of a single line, that makes an `auto`
    /// line `n` times the font size in `family`.
    pub fn auto_line(&self, n: f64, family: Option<&str>) -> u32 {
        (n * 240.0 / self.single_line(family)).round() as u32
    }

    /// The metrics as the Typst package reads them (design.md §6.2): one
    /// `{"single": s, "ascent": a}` per family read from a font, under the
    /// family in lower case and in family order.
    pub fn to_json(&self) -> serde_json::Map<String, serde_json::Value> {
        self.single
            .iter()
            .filter_map(|(family, single)| {
                let ascent = self.ascent.get(family)?;
                let metrics =
                    serde_json::json!({"single": single, "ascent": ascent});
                Some((family.clone(), metrics))
            })
            .collect()
    }

    /// Reads the faces of the families the design names, for [`Self::face`]
    /// (T117, C76): from the PDF's font sources in the PDF's order,
    /// writer's embedded fonts, the `font_paths` directories, the design's
    /// font files and, with `system_fonts`, the system's fonts, all faces
    /// of a family together, as the PDF's one font book holds them: a face
    /// only the system has (Source Sans 3 Bold Italic beside a theme's four
    /// files) is one Typst may select, and an earlier source's face wins a
    /// tie, as there. A family that ends in a weight's name ("Source Sans 3
    /// SemiBold") is read under the family without it too.
    pub fn load_faces(
        &mut self, design: &Design, font_paths: &[PathBuf], system_fonts: bool,
    ) {
        if !design.declared {
            return;
        }
        let mut wanted = families(design);
        let bases: Vec<String> = wanted
            .iter()
            .filter_map(|family| base_family(family).map(str::to_owned))
            .collect();
        wanted.extend(bases);
        let mut fonts: Vec<Font> = crate::typst::fonts::embedded()
            .filter(|(_, info)| wanted.contains(&info.family.to_lowercase()))
            .map(|(font, _)| font)
            .collect();
        for dir in font_paths {
            let found: Vec<_> = typst_kit::fonts::scan(dir)
                .map(|(path, info)| (path.path, path.index, info))
                .collect();
            fonts.extend(read_wanted(&found, &wanted));
        }
        fonts.extend(
            design
                .font_files()
                .iter()
                .filter_map(|path| std::fs::read(path).ok())
                .flat_map(|data| Font::iter(Bytes::new(data))),
        );
        if system_fonts {
            fonts.extend(read_wanted(system(), &wanted));
        }
        self.take_faces(&wanted, &fonts);
    }

    /// Files the faces of each wanted family among `fonts`, in order.
    fn take_faces(&mut self, wanted: &BTreeSet<String>, fonts: &[Font]) {
        for font in fonts {
            let family = font.info().family.to_lowercase();
            if !wanted.contains(&family) {
                continue;
            }
            if let Some(face) = word_face(font) {
                let name = face.name.to_lowercase();
                if name != family {
                    self.aliases.insert(name, family.clone());
                }
                let faces = self.faces.entry(family).or_default();
                faces.push((font.info().clone(), face));
            }
        }
    }

    /// The face Word sets `family` in at `weight` and `italic` (T117, C77):
    /// the face Typst selects among the family's readable faces
    /// ([`Self::load_faces`]), named by the design's `family` when it is in
    /// the legacy family of the family's regular face, else by its own name
    /// ID 1, with its own bold and italic bits. Source Sans 3 at 600 is
    /// "Source Sans 3 SemiBold", not bold; Libertinus Serif at 700 is
    /// "Libertinus Serif", bold. A family named by a face ("Source Sans 3
    /// SemiBold", design.md §8.7) that no source holds is its family
    /// without the weight's name, at that weight at least. A variable face
    /// (a `wght` axis) is named by the design's family, bold from 600 up,
    /// as D52 names a family without a file. `None` when no file of the
    /// family was read (D52).
    pub fn face(
        &self, family: &str, weight: Weight, italic: bool,
    ) -> Option<WordFace> {
        let family = family.trim();
        let lower = family.to_lowercase();
        let (key, name, weight) = if self.faces.contains_key(&lower) {
            (lower, family, weight.0)
        } else {
            let base = base_family(&lower)?;
            let (name, word) = family.rsplit_once(' ')?;
            let named = face_weight(&word.to_lowercase().replace('-', ""))?;
            (base.to_owned(), name, weight.0.max(named))
        };
        let faces = self.faces.get(&key)?;
        let book =
            FontBook::from_infos(faces.iter().map(|(info, _)| info.clone()));
        let select =
            |variant| book.select(&key, variant).map(|at| &faces[at].1);
        let style = if italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        };
        let variant = FontVariant {
            style,
            weight: FontWeight::from_number(weight),
            ..FontVariant::default()
        };
        let (info, face) = &faces[book.select(&key, variant)?];
        // A variable face (a `wght` axis) sets every weight of its range
        // from one file, whose bits are its default instance's: Word
        // reaches its instances only by the design's family and the bold
        // bit, as where no file is readable (D52).
        let axes = StandardAxes::parse(&info.axes);
        if axes.wght.is_some() {
            let slanted = axes.ital.is_some() || axes.slnt.is_some();
            return Some(WordFace {
                name: name.to_owned(),
                bold: weight >= 600,
                italic: face.italic || (italic && slanted),
            });
        }
        let regular = select(FontVariant::default());
        let name = match regular {
            Some(regular) if regular.name == face.name => name.to_owned(),
            _ => face.name.clone(),
        };
        Some(WordFace { name, ..face.clone() })
    }

    /// [`Self::face`] of a query.
    pub fn query(&self, query: &FaceQuery) -> Option<WordFace> {
        self.face(&query.family, query.weight, query.italic)
    }

    /// Picks each missing family's regular face from one source. A family
    /// that ends in a weight's name ("Source Sans 3 SemiBold", the name
    /// Word selects that face by) may be filed under the family alone, so
    /// it is also looked up without that word and recorded under both
    /// names.
    fn resolve<'a>(
        &mut self, missing: &mut BTreeSet<String>,
        infos: impl Iterator<Item = &'a FontInfo>,
        load: impl Fn(usize) -> Option<Font>,
    ) {
        if missing.is_empty() {
            return;
        }
        let book = FontBook::from_infos(infos.cloned());
        let read = |family: &str| {
            book.select(family, FontVariant::default())
                .and_then(&load)
                .and_then(|font| line_metrics(&font))
        };
        missing.retain(|family| {
            let base = base_family(family);
            let found = read(family).or_else(|| base.and_then(read));
            if let Some(metrics) = found {
                for name in [Some(family.as_str()), base].into_iter().flatten()
                {
                    self.single.entry(name.into()).or_insert(metrics.single);
                    self.ascent.entry(name.into()).or_insert(metrics.ascent);
                }
            }
            found.is_none()
        });
    }

    /// Takes each missing family that the bundled table holds, also under
    /// its name without a final weight word, as [`resolve`](Self::resolve)
    /// does for font files.
    fn resolve_table(&mut self, missing: &mut BTreeSet<String>) {
        missing.retain(|family| {
            let base = base_family(family);
            let found = crate::design::metrics::lookup(family)
                .or_else(|| base.and_then(crate::design::metrics::lookup));
            if let Some(row) = found {
                for name in [Some(family.as_str()), base].into_iter().flatten()
                {
                    self.single.entry(name.into()).or_insert(row.s);
                    self.ascent.entry(name.into()).or_insert(row.a);
                }
            }
            found.is_none()
        });
    }

    fn resolve_paths(
        &mut self, missing: &mut BTreeSet<String>,
        found: &[(PathBuf, u32, FontInfo)],
    ) {
        self.resolve(missing, found.iter().map(|(_, _, info)| info), |index| {
            let (path, face, _) = found.get(index)?;
            let data = std::fs::read(path).ok()?;
            Font::new(Bytes::new(data), *face)
        });
    }
}

/// Word's single line of `font` in ems: the OS/2 Windows ascent plus
/// descent and the external leading, the part of the `hhea` line gap that
/// exceeds their difference from the `hhea` ascent plus descent.
pub fn single_line(font: &Font) -> Option<f64> {
    line_metrics(font).map(|metrics| metrics.single)
}

/// Word's line metrics of `font` in ems: its [`single_line`] and the part
/// of it above the baseline. Word puts the `hhea` descent below the
/// baseline and the rest of the single line above it.
pub fn line_metrics(font: &Font) -> Option<LineMetrics> {
    sfnt_line_metrics(font.data(), font.index())
}

/// One face of an sfnt file or collection: its big-endian fields and its
/// table directory, read from the raw bytes (typst's [`Font`] does not
/// expose its parsed tables).
struct Sfnt<'a> {
    data: &'a [u8],
    /// Where the face's table directory starts.
    start: usize,
    /// The number of tables.
    count: usize,
}

impl<'a> Sfnt<'a> {
    /// Face `index` of the file `data`.
    fn new(data: &'a [u8], index: u32) -> Option<Self> {
        let mut sfnt = Self { data, start: 0, count: 0 };
        if data.get(..4)? == b"ttcf" {
            let at = 12 + 4 * usize::try_from(index).ok()?;
            sfnt.start = sfnt.u32_at(at)? as usize;
        }
        sfnt.count = usize::from(sfnt.u16_at(sfnt.start + 4)?);
        Some(sfnt)
    }

    fn u16_at(&self, at: usize) -> Option<u16> {
        let bytes = self.data.get(at..at + 2)?;
        Some(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn u32_at(&self, at: usize) -> Option<u32> {
        let bytes = self.data.get(at..at + 4)?;
        Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Where the table `tag` starts in the file.
    fn table(&self, tag: &[u8; 4]) -> Option<usize> {
        (0..self.count)
            .map(|record| self.start + 12 + 16 * record)
            .find(|&record| self.data.get(record..record + 4) == Some(&tag[..]))
            .and_then(|record| self.u32_at(record + 8))
            .map(|offset| offset as usize)
    }
}

/// [`line_metrics`] read from the `head`, `hhea` and `OS/2` tables of face
/// `index` in an sfnt file or collection.
fn sfnt_line_metrics(data: &[u8], index: u32) -> Option<LineMetrics> {
    let sfnt = Sfnt::new(data, index)?;
    let signed =
        |at: usize| sfnt.u16_at(at).map(|value| f64::from(value as i16));
    let units = f64::from(sfnt.u16_at(sfnt.table(b"head")? + 18)?);
    let hhea = sfnt.table(b"hhea")?;
    let ascent = signed(hhea + 4)?;
    let descent = -signed(hhea + 6)?;
    let gap = signed(hhea + 8)?.max(0.0);
    let height = match sfnt.table(b"OS/2") {
        Some(os2) => {
            let windows = f64::from(sfnt.u16_at(os2 + 74)?)
                + f64::from(sfnt.u16_at(os2 + 76)?);
            windows + (gap - (windows - ascent - descent)).max(0.0)
        }
        None => ascent + descent + gap,
    };
    let single = height / units;
    let ascent = (height - descent) / units;
    (single.is_finite() && single > 0.0)
        .then_some(LineMetrics { single, ascent })
}

/// How Word reaches `font` by itself ([`WordFace`]): its name ID 1, from
/// the Windows names, US English first, else the Macintosh Roman one, and
/// the bold and italic bits of its OS/2 `fsSelection` (none without that
/// table).
fn word_face(font: &Font) -> Option<WordFace> {
    let sfnt = Sfnt::new(font.data(), font.index())?;
    let selection =
        sfnt.table(b"OS/2").and_then(|os2| sfnt.u16_at(os2 + 62)).unwrap_or(0);
    let names = sfnt.table(b"name")?;
    let strings = names + usize::from(sfnt.u16_at(names + 4)?);
    // The rank of each kind of record, lowest first, and its text.
    let mut best: Option<(u8, String)> = None;
    for record in 0..usize::from(sfnt.u16_at(names + 2)?) {
        let at = names + 6 + 12 * record;
        let [platform, encoding, language, id, length, offset] =
            [0, 2, 4, 6, 8, 10].map(|field| sfnt.u16_at(at + field));
        if id != Some(1) {
            continue;
        }
        let (length, offset) = (usize::from(length?), usize::from(offset?));
        let start = strings + offset;
        let raw = sfnt.data.get(start..start + length)?;
        let (rank, text) = match (platform?, encoding?, language?) {
            (3, _, language) => {
                let units: Vec<u16> = raw
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| u16::from_be_bytes(*pair))
                    .collect();
                let rank = if language == 0x0409 { 0 } else { 1 };
                (rank, String::from_utf16_lossy(&units))
            }
            (1, 0, 0) => (2, raw.iter().copied().map(char::from).collect()),
            _ => continue,
        };
        if best.as_ref().is_none_or(|(held, _)| rank < *held) {
            best = Some((rank, text));
        }
    }
    let (_, name) = best?;
    Some(WordFace {
        name: name.trim().to_owned(),
        bold: selection & 1 << 5 != 0,
        italic: selection & 1 != 0,
    })
}

/// The fonts among `found` of a family in `wanted`, read from their files.
fn read_wanted(
    found: &[(PathBuf, u32, FontInfo)], wanted: &BTreeSet<String>,
) -> Vec<Font> {
    found
        .iter()
        .filter(|(_, _, info)| wanted.contains(&info.family.to_lowercase()))
        .filter_map(|(path, index, _)| {
            let data = std::fs::read(path).ok()?;
            Font::new(Bytes::new(data), *index)
        })
        .collect()
}

/// The weight a word at the end of a family name names (design.md §8.7),
/// given in lower case and without hyphens; `None` for another word. The
/// one list of the weight words.
fn face_weight(word: &str) -> Option<u16> {
    let weight = match word {
        "thin" | "hairline" => 100,
        "extralight" | "ultralight" => 200,
        "light" => 300,
        "regular" => 400,
        "medium" => 500,
        "semibold" | "demibold" => 600,
        "bold" => 700,
        "extrabold" | "ultrabold" => 800,
        "black" | "heavy" => 900,
        _ => return None,
    };
    Some(weight)
}

/// A family name without the weight's name it ends in, in any case, when
/// one follows at least one other word: the family Typst selects a style's
/// face by (`style-face`).
pub(crate) fn base_family(family: &str) -> Option<&str> {
    let (base, last) = family.rsplit_once(' ')?;
    face_weight(&last.to_lowercase().replace('-', "")).and(Some(base))
}

/// The design's font families, lowercase as [`FontBook::select`] expects.
fn families(design: &Design) -> BTreeSet<String> {
    [&design.fonts.body, &design.fonts.heading, &design.fonts.mono]
        .into_iter()
        .flatten()
        .map(|font| font.family.as_str())
        .chain(design.styles.values().filter_map(|style| match &style.font {
            Some(FontRef::Family(family)) => Some(family.as_str()),
            _ => None,
        }))
        .map(str::to_lowercase)
        .collect()
}

/// The system's fonts, scanned once per process.
fn system() -> &'static [(PathBuf, u32, FontInfo)] {
    static SYSTEM: OnceLock<Vec<(PathBuf, u32, FontInfo)>> = OnceLock::new();
    SYSTEM.get_or_init(|| {
        typst_kit::fonts::system()
            .map(|(path, info)| (path.path, path.index, info))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::Font as DesignFont;

    fn embedded(family: &str) -> Font {
        crate::typst::fonts::embedded()
            .find(|(_, info)| info.family == family)
            .map(|(font, _)| font)
            .expect("embedded family")
    }

    #[test]
    fn single_line_reads_windows_metrics_and_external_leading() {
        // DejaVu Sans Mono: Windows ascent 1901 and descent 483, the same
        // hhea ascent and descent, no line gap, 2048 units per em.
        let value = single_line(&embedded("DejaVu Sans Mono")).unwrap();
        assert!((value - 2384.0 / 2048.0).abs() < 1e-9, "{value}");
    }

    #[test]
    fn line_metrics_put_the_hhea_descent_below_the_baseline() {
        // DejaVu Sans Mono: a single line of 2384 units with an hhea
        // descent of 483. Libertinus Serif: 1140 with a descent of 246.
        let mono = line_metrics(&embedded("DejaVu Sans Mono")).unwrap();
        assert!((mono.single - 2384.0 / 2048.0).abs() < 1e-9, "{mono:?}");
        assert!((mono.ascent - 1901.0 / 2048.0).abs() < 1e-9, "{mono:?}");
        let serif = line_metrics(&embedded("Libertinus Serif")).unwrap();
        assert!((serif.single - 1.14).abs() < 1e-9, "{serif:?}");
        assert!((serif.ascent - 0.894).abs() < 1e-9, "{serif:?}");
    }

    #[test]
    fn auto_line_divides_the_multiple_by_the_single_line() {
        let lines = WordLines::default().with("Source Sans 3", 1.424);
        assert_eq!(lines.auto_line(1.35, Some("source sans 3")), 228);
        assert_eq!(lines.auto_line(1.35, Some("Unknown")), 265);
        assert_eq!(lines.auto_line(1.35, None), 265);
        assert_eq!(
            WordLines::default().auto_line(1.0, None),
            (240.0 / DEFAULT_SINGLE_LINE).round() as u32
        );
    }

    #[test]
    fn load_reads_declared_families_only_for_multiples() {
        let mut design = Design { declared: true, ..Design::default() };
        design.fonts.body = Some(DesignFont {
            family: "DejaVu Sans Mono".into(),
            files: Vec::new(),
        });
        assert_eq!(WordLines::load(&design, &[], false), WordLines::default());
        design.text.line_height = Some(LineHeight::Multiple(1.35));
        let lines = WordLines::load(&design, &[], false);
        let expected = 2384.0 / 2048.0;
        assert!(
            (lines.single_line(Some("DejaVu Sans Mono")) - expected).abs()
                < 1e-9
        );
        assert_eq!(lines.single_line(Some("Calibri")), DEFAULT_SINGLE_LINE);
    }

    #[test]
    fn load_declared_reads_families_without_a_multiple() {
        let mut design = Design { declared: true, ..Design::default() };
        design.fonts.body = Some(DesignFont {
            family: "DejaVu Sans Mono".into(),
            files: Vec::new(),
        });
        design.fonts.heading = Some(DesignFont {
            family: "No Such Family".into(),
            files: Vec::new(),
        });
        let lines = WordLines::load_declared(&design, &[], false);
        assert_eq!(
            serde_json::Value::Object(lines.to_json()),
            serde_json::json!({"dejavu sans mono": {
                "single": 2384.0 / 2048.0, "ascent": 1901.0 / 2048.0,
            }})
        );
        let undeclared = Design { declared: false, ..design };
        assert_eq!(
            WordLines::load_declared(&undeclared, &[], false),
            WordLines::default()
        );
        // A single line recorded by hand has no ascent to send.
        let by_hand = WordLines::default().with("Calibri", 1.25);
        assert!(by_hand.to_json().is_empty());
    }

    #[test]
    fn a_family_named_by_a_weight_takes_its_familys_lines() {
        assert_eq!(
            base_family("source sans 3 semibold"),
            Some("source sans 3")
        );
        assert_eq!(base_family("inter extra-bold"), Some("inter"));
        assert_eq!(base_family("Inter Extra-Bold"), Some("Inter"));
        assert_eq!(base_family("source sans 3"), None);
        assert_eq!(base_family("black"), None);
        assert_eq!(base_family("source sans 3 book"), None);
        assert_eq!(face_weight("regular"), Some(400));
        assert_eq!(face_weight("book"), None);
        let mut design = Design { declared: true, ..Design::default() };
        design.styles.insert(
            "Heading 3".into(),
            crate::design::Style {
                font: Some(FontRef::Family("DejaVu Sans Mono Bold".into())),
                line_height: Some(LineHeight::Multiple(1.2)),
                ..Default::default()
            },
        );
        let lines = WordLines::load(&design, &[], false);
        let expected = 2384.0 / 2048.0;
        for family in ["DejaVu Sans Mono Bold", "DejaVu Sans Mono"] {
            assert!(
                (lines.single_line(Some(family)) - expected).abs() < 1e-9,
                "{family}"
            );
        }
        assert_eq!(
            lines.to_json().keys().collect::<Vec<_>>(),
            ["dejavu sans mono", "dejavu sans mono bold"]
        );
    }

    /// A copy of `font` whose OS/2 Windows ascent is `ascent`.
    fn patched(font: &Font, ascent: u16) -> Vec<u8> {
        let mut data = font.data().to_vec();
        let count = u16::from_be_bytes([data[4], data[5]]) as usize;
        let os2 = (0..count)
            .map(|index| 12 + 16 * index)
            .find(|&record| &data[record..record + 4] == b"OS/2")
            .map(|record| {
                let bytes = &data[record + 8..record + 12];
                u32::from_be_bytes(bytes.try_into().unwrap()) as usize
            })
            .expect("OS/2 table");
        data[os2 + 74..os2 + 76].copy_from_slice(&ascent.to_be_bytes());
        data
    }

    #[test]
    fn load_prefers_declared_files_then_the_table_over_font_paths() {
        // Libertinus Serif: Windows ascent 894 and descent 246 per 1000.
        let font = embedded("Libertinus Serif");
        assert_eq!(single_line(&font), Some(1.14));
        let files = tempfile::tempdir().unwrap();
        let path = files.path().join("libertinus.otf");
        std::fs::write(&path, patched(&font, 1054)).unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("libertinus.otf"), patched(&font, 954))
            .unwrap();
        let mut design = Design { declared: true, ..Design::default() };
        design.text.line_height = Some(LineHeight::Multiple(1.2));
        design.fonts.body = Some(DesignFont {
            family: "Libertinus Serif".into(),
            files: vec![path],
        });
        let paths = [dir.path().to_path_buf()];
        let lines = WordLines::load(&design, &paths, false);
        assert_eq!(lines.single_line(Some("Libertinus Serif")), 1.3);
        design.fonts.body.as_mut().unwrap().files.clear();
        // The bundled table holds Libertinus Serif: a font path on this
        // machine does not change its lines.
        let lines = WordLines::load(&design, &paths, false);
        assert_eq!(lines.single_line(Some("Libertinus Serif")), 1.14);
        let lines = WordLines::load(&design, &[], false);
        assert_eq!(lines.single_line(Some("Libertinus Serif")), 1.14);
    }

    #[test]
    fn the_table_resolves_families_without_a_font_file() {
        let mut design = Design { declared: true, ..Design::default() };
        design.fonts.body =
            Some(DesignFont { family: "Georgia".into(), files: Vec::new() });
        design.fonts.heading = Some(DesignFont {
            family: "Calibri Light".into(),
            files: Vec::new(),
        });
        design.fonts.mono = Some(DesignFont {
            family: "No Such Family".into(),
            files: Vec::new(),
        });
        design.text.line_height = Some(LineHeight::Multiple(1.4));
        let lines = WordLines::load(&design, &[], false);
        // Probe (h): Georgia at 1.4 is w:line 296, not Calibri's 275.
        assert_eq!(lines.auto_line(1.4, Some("Georgia")), 296);
        assert_eq!(lines.single_line(Some("Calibri Light")), 2500.0 / 2048.0);
        assert_eq!(lines.unresolved().collect::<Vec<_>>(), ["no such family"]);
    }

    /// A declared design whose body is `family`, from `files`.
    fn bodied(family: &str, files: Vec<PathBuf>) -> Design {
        let mut design = Design { declared: true, ..Design::default() };
        design.fonts.body = Some(DesignFont { family: family.into(), files });
        design
    }

    fn word(name: &str, bold: bool, italic: bool) -> Option<WordFace> {
        Some(WordFace { name: name.into(), bold, italic })
    }

    /// r12's four faces of Source Sans 3: Regular, Italic, SemiBold, Bold.
    fn r12() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/xfmt/r12/theme/assets/fonts")
    }

    #[test]
    fn libertinus_serif_is_bold_at_700_and_its_semibold_at_600() {
        let mut lines = WordLines::default();
        lines.load_faces(&bodied("Libertinus Serif", Vec::new()), &[], false);
        let face = |weight, italic| {
            lines.face("Libertinus Serif", Weight(weight), italic)
        };
        assert_eq!(face(400, false), word("Libertinus Serif", false, false));
        assert_eq!(face(700, false), word("Libertinus Serif", true, false));
        assert_eq!(face(700, true), word("Libertinus Serif", true, true));
        // The semibold faces are legacy families of their own; the italic
        // one has no italic bit.
        assert_eq!(
            face(600, false),
            word("Libertinus Serif Semibold", false, false)
        );
        assert_eq!(
            face(600, true),
            word("Libertinus Serif Semibold Italic", false, false)
        );
        // A face's own name has its family's single line.
        let lines = lines.with("Libertinus Serif", 1.14);
        let semibold = Some("Libertinus Serif Semibold Italic");
        assert_eq!(lines.single_line(semibold), 1.14);
    }

    #[test]
    fn new_computer_modern_keeps_the_designs_family_name() {
        // Its faces' name ID 1 is "NewComputerModern10", its regular's too.
        let family = "New Computer Modern";
        let mut lines = WordLines::default();
        lines.load_faces(&bodied(family, Vec::new()), &[], false);
        let face = |weight, italic| lines.face(family, Weight(weight), italic);
        assert_eq!(face(700, false), word(family, true, false));
        assert_eq!(face(400, true), word(family, false, true));
    }

    #[test]
    fn source_sans_3_at_600_is_its_semibold_from_files_or_font_paths() {
        let files = ["Regular", "Italic", "SemiBold", "Bold"]
            .map(|face| r12().join(format!("SourceSans3-{face}.ttf")));
        let files = bodied("Source Sans 3", files.to_vec());
        let paths = bodied("Source Sans 3", Vec::new());
        for (design, paths) in [(files, vec![]), (paths, vec![r12()])] {
            let mut lines = WordLines::default();
            lines.load_faces(&design, &paths, false);
            let face = |family: &str, weight, italic| {
                lines.face(family, Weight(weight), italic)
            };
            let semibold = word("Source Sans 3 SemiBold", false, false);
            assert_eq!(face("Source Sans 3", 600, false), semibold);
            assert_eq!(
                face("Source Sans 3", 700, false),
                word("Source Sans 3", true, false)
            );
            // r12 has no semibold italic: Typst selects the italic.
            assert_eq!(
                face("Source Sans 3", 600, true),
                word("Source Sans 3", false, true)
            );
            // A family named by its face (design.md §8.7) is that face, at
            // its weight at least, named as the design spells it.
            assert_eq!(face("Source Sans 3 SemiBold", 400, false), semibold);
            assert_eq!(
                face("source sans 3 semibold", 700, false),
                word("source sans 3", true, false)
            );
        }
    }

    #[test]
    fn a_family_without_a_readable_file_has_no_face() {
        let mut lines = WordLines::default();
        lines.load_faces(&bodied("Source Sans 3", Vec::new()), &[], false);
        assert_eq!(lines.face("Source Sans 3", Weight(600), false), None);
        let semibold = lines.face("Source Sans 3 SemiBold", Weight(400), false);
        assert_eq!(semibold, None);
        // An undeclared design reads none.
        let mut undeclared = bodied("Libertinus Serif", Vec::new());
        undeclared.declared = false;
        let mut lines = WordLines::default();
        lines.load_faces(&undeclared, &[], false);
        assert_eq!(lines, WordLines::default());
    }

    /// The face of a variable file with a `wght` axis from 400 to 700, and
    /// an `ital` axis where `ital` says: its default instance is the
    /// regular, without the bold or the italic bit.
    fn variable(ital: bool) -> (FontInfo, WordFace) {
        use typst::text::{AxisValue, Coverage, FontAxis, FontFlags, Tag};
        let axis = |tag: Tag, min, max| FontAxis {
            tag,
            min: AxisValue(min),
            max: AxisValue(max),
            default: AxisValue(min),
        };
        let mut axes = vec![axis(StandardAxes::WGHT, 400.0, 700.0)];
        if ital {
            axes.push(axis(StandardAxes::ITAL, 0.0, 1.0));
        }
        let info = FontInfo {
            family: "X Var".into(),
            variant: FontVariant::default(),
            flags: FontFlags::VARIABLE,
            axes,
            coverage: Coverage::from_vec(Vec::new()),
        };
        (info, WordFace { name: "X Var".into(), bold: false, italic: false })
    }

    #[test]
    fn a_variable_face_is_its_family_bold_from_600() {
        let mut lines = WordLines::default();
        lines.faces.insert("x var".into(), vec![variable(false)]);
        let face = |weight, italic| lines.face("X Var", Weight(weight), italic);
        assert_eq!(face(700, false), word("X Var", true, false));
        assert_eq!(face(600, false), word("X Var", true, false));
        assert_eq!(face(400, false), word("X Var", false, false));
        // No italic axis and no italic file: upright, as Typst sets it.
        assert_eq!(face(400, true), word("X Var", false, false));
        let mut lines = WordLines::default();
        lines.faces.insert("x var".into(), vec![variable(true)]);
        let face = lines.face("X Var", Weight(700), true);
        assert_eq!(face, word("X Var", true, true));
    }

    #[test]
    fn stronger_adds_300_up_to_900() {
        let query = |weight| FaceQuery {
            family: "Libertinus Serif".into(),
            weight: Weight(weight),
            italic: true,
        };
        assert_eq!(query(400).stronger(), query(700));
        assert_eq!(query(700).stronger(), query(900));
        assert_eq!(query(300).stronger(), query(600));
    }
}
