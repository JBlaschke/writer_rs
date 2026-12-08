//! The web fonts writer serves to HTML from the fonts every build embeds, as
//! WOFF files under the helper path `writer/fonts/`: the four faces of
//! Libertinus Serif, the built-in body and heading family (R13 D7), its two
//! semibold faces, which a page needs only when weight 600 applies to text
//! set in it (T117, [`Face::semibold`]), and the regular and bold
//! faces of DejaVu Sans Mono, the built-in mono family, which a page needs
//! only when it has code (R13 D27, [`Family::code_only`]).
//!
//! The files are made from the embedded OpenType files on first use, one
//! zlib stream per table (WOFF 1.0), and kept for the rest of the process.
//! `[html] fonts = "system"` names the families without serving them.

use std::io::Write as _;
use std::sync::OnceLock;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use typst::text::FontStyle;

/// The helper-path directory of the served files.
pub const DIR: &str = "writer/fonts/";

/// One face writer serves: its file under [`DIR`], weight and style.
#[derive(Debug)]
pub struct Face {
    /// The file name under [`DIR`].
    pub file: &'static str,
    /// The CSS weight.
    pub weight: u16,
    /// Whether the face is italic.
    pub italic: bool,
    /// Whether a page gets the face only when weight 600 applies to text
    /// set in its family, which a browser sets in it rather than in the
    /// bold face, as Typst does (T117, C79).
    pub semibold: bool,
}

/// One family writer serves.
#[derive(Debug)]
pub struct Family {
    /// The family name, as the embedded fonts give it.
    pub name: &'static str,
    /// The CSS fallback a stack naming the family ends with.
    pub fallback: &'static str,
    /// Whether a page gets the faces only when it has code, a code block,
    /// inline code or a notebook cell (`Features::code`; R13 D27).
    pub code_only: bool,
    /// The faces served.
    pub faces: &'static [Face],
}

const FAMILIES: [Family; 2] = [
    Family {
        name: "Libertinus Serif",
        fallback: "serif",
        code_only: false,
        faces: &[
            Face {
                file: "LibertinusSerif-Regular.woff",
                weight: 400,
                italic: false,
                semibold: false,
            },
            Face {
                file: "LibertinusSerif-Italic.woff",
                weight: 400,
                italic: true,
                semibold: false,
            },
            Face {
                file: "LibertinusSerif-Bold.woff",
                weight: 700,
                italic: false,
                semibold: false,
            },
            Face {
                file: "LibertinusSerif-BoldItalic.woff",
                weight: 700,
                italic: true,
                semibold: false,
            },
            Face {
                file: "LibertinusSerif-Semibold.woff",
                weight: 600,
                italic: false,
                semibold: true,
            },
            Face {
                file: "LibertinusSerif-SemiboldItalic.woff",
                weight: 600,
                italic: true,
                semibold: true,
            },
        ],
    },
    Family {
        name: "DejaVu Sans Mono",
        fallback: "ui-monospace,monospace",
        code_only: true,
        faces: &[
            Face {
                file: "DejaVuSansMono.woff",
                weight: 400,
                italic: false,
                semibold: false,
            },
            Face {
                file: "DejaVuSansMono-Bold.woff",
                weight: 700,
                italic: false,
                semibold: false,
            },
        ],
    },
];

/// Every face of [`FAMILIES`], in order, with its family.
fn all_faces() -> impl Iterator<Item = (&'static Family, &'static Face)> {
    FAMILIES
        .iter()
        .flat_map(|family| family.faces.iter().map(move |face| (family, face)))
}

/// The family writer serves of this name (compared without case), if any.
pub fn family(name: &str) -> Option<&'static Family> {
    let name = name.trim();
    FAMILIES.iter().find(|family| family.name.eq_ignore_ascii_case(name))
}

/// The faces writer serves for `family` (compared without case), none for a
/// family it does not serve.
pub fn faces(family: &str) -> &'static [Face] {
    self::family(family).map_or(&[], |family| family.faces)
}

/// Whether writer serves a WOFF file at the helper path `key`.
pub fn serves(key: &str) -> bool {
    key.strip_prefix(DIR)
        .is_some_and(|file| all_faces().any(|(_, face)| face.file == file))
}

/// The WOFF file at the helper path `key` (`writer/fonts/<file>`), if writer
/// serves one there.
pub fn get(key: &str) -> Option<Vec<u8>> {
    static FILES: [OnceLock<Option<Vec<u8>>>; 8] =
        [const { OnceLock::new() }; 8];
    let file = key.strip_prefix(DIR)?;
    let index = all_faces().position(|(_, face)| face.file == file)?;
    let (family, face) = all_faces().nth(index)?;
    FILES[index].get_or_init(|| encode(family, face)).clone()
}

/// The face's embedded OpenType file as WOFF. An upright face is the
/// family's normal style, not its oblique.
fn encode(family: &Family, face: &Face) -> Option<Vec<u8>> {
    let style = if face.italic {
        FontStyle::Italic
    } else {
        FontStyle::Normal
    };
    let (font, _) = crate::typst::fonts::embedded().find(|(_, info)| {
        info.family == family.name
            && info.variant.weight.to_number() == face.weight
            && info.variant.style == style
    })?;
    woff(&font.data()[..])
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn padded(length: usize) -> usize {
    length.next_multiple_of(4)
}

/// An sfnt file (TrueType or CFF outlines) as WOFF 1.0: the tables in the
/// order of the sfnt's directory, each zlib-compressed when that is smaller
/// and stored as it is otherwise, each on a 4-byte boundary. `None` when
/// the sfnt's directory is malformed.
pub fn woff(sfnt: &[u8]) -> Option<Vec<u8>> {
    let flavor = u32_at(sfnt, 0)?;
    let count = u16_at(sfnt, 4)?;
    let mut tables = Vec::with_capacity(count.into());
    let mut sfnt_size = 12 + 16 * usize::from(count);
    for index in 0..usize::from(count) {
        let entry = 12 + 16 * index;
        let tag = u32_at(sfnt, entry)?;
        let checksum = u32_at(sfnt, entry + 4)?;
        let offset = usize::try_from(u32_at(sfnt, entry + 8)?).ok()?;
        let length = usize::try_from(u32_at(sfnt, entry + 12)?).ok()?;
        let data = sfnt.get(offset..offset.checked_add(length)?)?;
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).ok()?;
        let packed = encoder.finish().ok()?;
        let packed = if packed.len() < data.len() {
            packed
        } else {
            data.into()
        };
        sfnt_size += padded(length);
        tables.push((tag, checksum, length, packed));
    }
    let directory = 44 + 20 * tables.len();
    let size = directory
        + tables.iter().map(|(.., packed)| padded(packed.len())).sum::<usize>();
    let mut out = Vec::with_capacity(size);
    let word = |out: &mut Vec<u8>, value: usize| {
        out.extend_from_slice(&u32::try_from(value).ok()?.to_be_bytes());
        Some(())
    };
    out.extend_from_slice(b"wOFF");
    out.extend_from_slice(&flavor.to_be_bytes());
    word(&mut out, size)?;
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(&[0, 0]);
    word(&mut out, sfnt_size)?;
    // Version 1.0, and no metadata or private block: five zero words.
    out.extend_from_slice(&[0, 1, 0, 0]);
    out.extend_from_slice(&[0; 20]);
    let mut offset = directory;
    for (tag, checksum, length, packed) in &tables {
        out.extend_from_slice(&tag.to_be_bytes());
        word(&mut out, offset)?;
        word(&mut out, packed.len())?;
        word(&mut out, *length)?;
        out.extend_from_slice(&checksum.to_be_bytes());
        offset += padded(packed.len());
    }
    for (.., packed) in &tables {
        out.extend_from_slice(packed);
        out.resize(padded(out.len()), 0);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use flate2::read::ZlibDecoder;

    use super::*;

    #[test]
    fn libertinus_is_served_in_four_faces() {
        let libertinus = faces("libertinus serif");
        assert_eq!(libertinus.iter().filter(|face| !face.semibold).count(), 4);
        assert!(faces("Source Sans 3").is_empty());
        assert!(get("writer/fonts/unknown.woff").is_none());
        let regular = get("writer/fonts/LibertinusSerif-Regular.woff")
            .expect("the regular face is embedded");
        assert_eq!(&regular[..8], b"wOFFOTTO");
        assert!(!family("Libertinus Serif").unwrap().code_only);
    }

    /// C79: the semibold faces at 600, upright and italic, from the
    /// embedded files, served where the design asks for them.
    #[test]
    fn libertinus_has_two_semibold_faces() {
        let semibold: Vec<_> = faces("Libertinus Serif")
            .iter()
            .filter(|face| face.semibold)
            .map(|face| (face.file, face.weight, face.italic))
            .collect();
        assert_eq!(
            semibold,
            [
                ("LibertinusSerif-Semibold.woff", 600, false),
                ("LibertinusSerif-SemiboldItalic.woff", 600, true),
            ]
        );
        for (file, ..) in semibold {
            let woff = get(&format!("{DIR}{file}")).expect("embedded");
            assert_eq!(&woff[..8], b"wOFFOTTO", "{file}");
        }
        assert!(!faces("DejaVu Sans Mono").iter().any(|face| face.semibold));
    }

    #[test]
    fn dejavu_sans_mono_is_served_upright_for_code() {
        let mono = family(" dejavu sans mono ").unwrap();
        assert!(mono.code_only);
        assert_eq!(mono.fallback, "ui-monospace,monospace");
        assert_eq!(faces("DejaVu Sans Mono").len(), 2);
        for (file, size) in [
            ("DejaVuSansMono.woff", 204_800),
            ("DejaVuSansMono-Bold.woff", 202_100),
        ] {
            let key = format!("{DIR}{file}");
            assert!(serves(&key), "{key}");
            let woff = get(&key).expect("the face is embedded");
            assert_eq!(&woff[..8], b"wOFF\0\x01\0\0", "{file}");
            assert_eq!(woff.len(), size, "{file}");
        }
        // The upright faces, not the obliques the family also embeds.
        let regular = get("writer/fonts/DejaVuSansMono.woff").unwrap();
        let (oblique, _) = crate::typst::fonts::embedded()
            .find(|(_, info)| {
                info.family == "DejaVu Sans Mono"
                    && info.variant.style != FontStyle::Normal
                    && info.variant.weight.to_number() == 400
            })
            .unwrap();
        assert_ne!(regular, woff(&oblique.data()[..]).unwrap());
    }

    /// Every table decodes to the sfnt's own bytes.
    #[test]
    fn woff_tables_decode_to_the_sfnt() {
        let (font, _) = crate::typst::fonts::embedded()
            .find(|(_, info)| info.family == FAMILIES[0].name)
            .unwrap();
        let sfnt = &font.data()[..];
        let woff = woff(sfnt).unwrap();
        assert_eq!(u32_at(&woff, 8).unwrap() as usize, woff.len());
        let count = usize::from(u16_at(&woff, 12).unwrap());
        assert_eq!(count, usize::from(u16_at(sfnt, 4).unwrap()));
        let mut total = 12 + 16 * count;
        for index in 0..count {
            let entry = 44 + 20 * index;
            let sfnt_entry = 12 + 16 * index;
            let offset = u32_at(&woff, entry + 4).unwrap() as usize;
            let packed = u32_at(&woff, entry + 8).unwrap() as usize;
            let length = u32_at(&woff, entry + 12).unwrap() as usize;
            assert_eq!(offset % 4, 0);
            let data = &woff[offset..offset + packed];
            let table = if packed < length {
                let mut out = Vec::new();
                ZlibDecoder::new(data).read_to_end(&mut out).unwrap();
                out
            } else {
                data.to_vec()
            };
            let at = u32_at(sfnt, sfnt_entry + 8).unwrap() as usize;
            assert_eq!(table, &sfnt[at..at + length]);
            total += padded(length);
        }
        assert_eq!(u32_at(&woff, 16).unwrap() as usize, total);
    }
}
