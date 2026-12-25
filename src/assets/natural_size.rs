//! The natural size of an image (design.md §4.5): the size every backend
//! gives an image that sets neither a width nor a height, so that Word, the
//! PDF, HTML and LaTeX agree on it.
//!
//! A raster's own density sets it: a PNG's `pHYs`, a JPEG's JFIF density,
//! the larger of its two axes' within 10–2400 dpi, so the size keeps the
//! pixel aspect as browsers and Typst draw it; otherwise the design's
//! `[design.image] dpi`, else layer 0's ([`design_dpi`]). An SVG's
//! `width`, `height` and `viewBox` are CSS pixels, 96 to the inch; one
//! without a valid `viewBox` whose `width` or `height` is missing or a
//! percentage, its root read as usvg reads it, is as large as its content,
//! its text set in the PDF's fonts and family
//! ([`NaturalSize::sized_by_content`], [`Sizing::family`]). A PDF has no
//! natural size here: each backend keeps its own handling. EXIF densities
//! are not read; the EXIF Orientation is, as Typst and browsers turn the
//! image by it ([`NaturalSize::turned`]).
//!
//! A point is 12700 EMU in Word, 4/3 CSS pixel in HTML and one TeX big point
//! (`bp`) in LaTeX.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::SystemTime;

use flate2::read::GzDecoder;
use typst::World;
use typst::comemo::Track;
use typst::foundations::{Bytes, StyleChain, Styles};
use typst::visualize::SvgImage;

use crate::assets::registry::{AssetData, AssetRegistry};
use crate::config::Config;
use crate::design::{Design, Pt, defaults};
use crate::docx::lines::base_family;
use crate::typst::fonts::{FileStamp, FontWorld, stamped};

/// An image's natural width and height, as it is shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NaturalSize {
    /// The width.
    pub width: Pt,
    /// The height.
    pub height: Pt,
    /// The raster's EXIF Orientation turns it a quarter (5–8): `width` and
    /// `height` are its stored pixels' swapped, as Typst and browsers draw
    /// it. LaTeX and Word draw the stored pixels ([`Self::stored`]).
    pub turned: bool,
    /// The SVG is sized by its content: it has no valid `viewBox`, and its
    /// `width` or `height` is missing or a percentage. Its size reaches from
    /// the origin to its content's far edges, as usvg measures it for Typst.
    /// A browser gives such an SVG no ratio and draws its content unscaled,
    /// so HTML gives it the view from the origin to this size.
    pub sized_by_content: bool,
}

impl NaturalSize {
    /// The size of the stored pixels, before the EXIF Orientation turns
    /// them: what pdfLaTeX, XeLaTeX and Word draw.
    pub fn stored(self) -> NaturalSize {
        if self.turned {
            NaturalSize {
                width: self.height,
                height: self.width,
                turned: false,
                ..self
            }
        } else {
            self
        }
    }
}

/// What sizes an image besides its bytes: the density of a raster without
/// its own, and the fonts that set the text of an SVG sized by its content,
/// the PDF's.
#[derive(Debug, Clone, Copy)]
pub struct Sizing<'a> {
    /// The density of a raster without its own ([`design_dpi`]).
    dpi: f64,
    /// The design, with its font files and its body family, the text's
    /// around an image.
    design: &'a Design,
    /// `[pdf] font_paths`.
    font_paths: &'a [PathBuf],
    /// `[pdf] system_fonts`.
    system_fonts: bool,
    /// The family the PDF sets the image's text in where it names none the
    /// PDF has: a header's or footer's style's ([`Self::furniture`]), else
    /// the body's.
    family: Option<&'a str>,
}

impl<'a> Sizing<'a> {
    /// The sizing of a build with `config` and `design`.
    pub fn new(config: &'a Config, design: &'a Design) -> Self {
        Self {
            dpi: design_dpi(design),
            design,
            font_paths: &config.pdf.font_paths,
            system_fonts: config.pdf.system_fonts,
            family: None,
        }
    }

    /// The sizing of a header's or footer's image, whose text the PDF sets
    /// in the `Header` or `Footer` style's font where it has one (C63),
    /// without the weight word that may end the family (design.md §8.7),
    /// else in the body's.
    pub fn furniture(self, header: bool) -> Self {
        use crate::design::FontRef;
        let design = self.design;
        let style = crate::design::furniture_style(design, header);
        let family = match style.and_then(|style| style.font.as_ref()) {
            Some(FontRef::Family(family)) => Some(family.as_str()),
            Some(role) => {
                design.font_for(role).map(|font| font.family.as_str())
            }
            None => None,
        };
        let family = family.map(|family| base_family(family).unwrap_or(family));
        Self { family: family.or(self.family), ..self }
    }

    /// The family the PDF sets an image's text in where the text names
    /// none it has, before Typst's own: the furniture style's
    /// ([`Self::furniture`]), else the design's body family. The image
    /// renditions take it too.
    pub fn family(&self) -> Option<&'a str> {
        let body = self.design.fonts.body.as_ref();
        let body = body.or(defaults::builtin().fonts.body.as_ref());
        self.family.or(body.map(|font| font.family.as_str()))
    }

    /// The PDF's font sources, and the families it sets an image's text in
    /// where the text names none it has: [`Self::family`], then Typst's
    /// own.
    fn fonts(&self) -> Fonts {
        let family = self.family();
        let styles = Styles::new();
        let typst = typst::text::families(StyleChain::new(&styles))
            .map(|family| family.as_str().to_owned());
        Fonts {
            font_paths: self.font_paths.to_vec(),
            font_files: stamped(self.design.font_files()),
            system_fonts: self.system_fonts,
            families: family
                .map(str::to_owned)
                .into_iter()
                .chain(typst)
                .collect(),
        }
    }
}

/// A build's font sources ([`crate::typst::fonts::store`]), the design's
/// font files with their stamps, as `writer serve`'s PDF world is rebuilt
/// by them, and the families an SVG's text falls back to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Fonts {
    font_paths: Vec<PathBuf>,
    font_files: Vec<(PathBuf, FileStamp)>,
    system_fonts: bool,
    families: Vec<String>,
}

impl Fonts {
    /// A world of these fonts, read the first time an SVG sized by its
    /// content needs it and kept for the rest of the process, until a font
    /// file changes: a font added later to a folder or to the system is not
    /// read (design.md §4.5). `None` where a font file cannot be read, which
    /// the build reports.
    fn world(&self) -> Option<Arc<FontWorld>> {
        type Sources = (Vec<PathBuf>, Vec<PathBuf>, bool);
        type Read = (Vec<FileStamp>, Option<Arc<FontWorld>>);
        static WORLDS: OnceLock<Mutex<HashMap<Sources, Read>>> =
            OnceLock::new();
        let (files, stamps): (Vec<_>, Vec<_>) =
            self.font_files.iter().cloned().unzip();
        let sources = (self.font_paths.clone(), files, self.system_fonts);
        let mut worlds = WORLDS
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let read = worlds.get(&sources).filter(|(read, _)| *read == stamps);
        if let Some((_, world)) = read {
            return world.clone();
        }
        let (paths, files, system_fonts) = &sources;
        let fonts = crate::typst::fonts::store(paths, files, *system_fonts);
        let world = fonts.ok().map(|fonts| Arc::new(FontWorld::new(fonts)));
        worlds.insert(sources, (stamps, world.clone()));
        world
    }
}

/// The natural size of an image of type `mime`, measured by `sizing`.
/// `None` for a PDF, an unknown type and bytes that are not an image of
/// that type.
pub fn natural_size(
    bytes: &[u8], mime: &str, sizing: &Sizing,
) -> Option<NaturalSize> {
    let (width, height, turned, sized_by_content) = match mime {
        "image/png" | "image/jpeg" | "image/gif" | "image/webp" => {
            let (width, height) = pixel_size(bytes, mime)?;
            let density = match mime {
                "image/png" => png_dpi(bytes, sizing.dpi),
                "image/jpeg" => jpeg_dpi(bytes, sizing.dpi),
                _ => sizing.dpi,
            };
            let (width, height) =
                (width * 72.0 / density, height * 72.0 / density);
            if quarter_turn(bytes) {
                (height, width, true, false)
            } else {
                (width, height, false, false)
            }
        }
        "image/svg+xml" => {
            let (width, height, content) = svg_size(bytes, &sizing.fonts())?;
            (width * 0.75, height * 0.75, false, content)
        }
        _ => return None,
    };
    let valid = |value: f64| value.is_finite() && value > 0.0;
    (valid(width) && valid(height)).then_some(NaturalSize {
        width: Pt(width),
        height: Pt(height),
        turned,
        sized_by_content,
    })
}

/// The density of a raster without its own: `[design.image] dpi`, else
/// layer 0's.
pub fn design_dpi(design: &Design) -> f64 {
    let valid = |dpi: &f64| dpi.is_finite() && *dpi > 0.0;
    design
        .image
        .dpi
        .filter(valid)
        .or(defaults::builtin().image.dpi)
        .expect("layer 0 sets image.dpi")
}

/// The natural size of asset `id`, as [`natural_size`] finds it; a file
/// asset's as [`file_natural_size`] reads it.
pub fn asset_natural_size(
    assets: &AssetRegistry, id: &str, sizing: &Sizing,
) -> Option<NaturalSize> {
    let asset = assets.get(id)?;
    match &asset.data {
        AssetData::Bytes(bytes) => natural_size(bytes, &asset.mime, sizing),
        AssetData::File(path) => file_natural_size(path, &asset.mime, sizing),
    }
}

/// The natural size of a design's image file (a header or footer image),
/// its type taken from the file name.
pub fn design_image_size(sizing: &Sizing, path: &Path) -> Option<NaturalSize> {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    file_natural_size(path, mime.essence_str(), sizing)
}

/// The natural size of the image file at `path`, of type `mime`.
///
/// A file is read once for each length and modification time it has:
/// `writer serve` writes a document's HTML again on every change, and an
/// image that did not change is not read again. A whole file is read, as an
/// SVG's size needs, and a raster's density may follow metadata of any
/// length. An asset id names a file's path, not its content, so the cache is
/// keyed by what changes with the content, and by what measures it: the
/// fallback density, and an SVG's fonts with their files' stamps.
pub fn file_natural_size(
    path: &Path, mime: &str, sizing: &Sizing,
) -> Option<NaturalSize> {
    if !matches!(
        mime,
        "image/png"
            | "image/jpeg"
            | "image/gif"
            | "image/webp"
            | "image/svg+xml"
    ) {
        return None;
    }
    let metadata = std::fs::metadata(path).ok()?;
    let key = (
        path.to_path_buf(),
        metadata.len(),
        metadata.modified().ok(),
        mime.to_owned(),
        sizing.dpi.to_bits(),
        (mime == "image/svg+xml").then(|| sizing.fonts()),
    );
    static CACHE: OnceLock<Mutex<HashMap<CacheKey, Option<NaturalSize>>>> =
        OnceLock::new();
    let cache = || {
        let cache = CACHE.get_or_init(Default::default);
        cache.lock().unwrap_or_else(PoisonError::into_inner)
    };
    if let Some(size) = cache().get(&key).copied() {
        return size;
    }
    let size = natural_size(&std::fs::read(path).ok()?, mime, sizing);
    cache().insert(key, size);
    size
}

/// A file's path, length, modification time and type, the fallback density
/// and an SVG's fonts.
type CacheKey = (PathBuf, u64, Option<SystemTime>, String, u64, Option<Fonts>);

/// The width and height of an SVG in CSS pixels, as usvg measures it for
/// Typst, and whether it is sized by its content.
///
/// Its size is its `width`, `height` and `viewBox`, read without fonts. An
/// SVG sized by its content is as large as its content, its text set in
/// `fonts` as the PDF sets it. Without them, where a font file cannot be read
/// or the SVG links an image file, which is not read here, its text is left
/// out.
///
/// Without fonts, usvg warns for each run of text that no font matches its
/// family, though the build's fonts may hold it, so every record a decode
/// logs is dropped: tracing-log hands the `log` crate's records to the
/// calling thread's tracing dispatcher, a silent one for the call. Only the
/// decodes run under that dispatcher, after the fonts are read: a tracing
/// callsite first reached there would stay disabled. The decodes that draw
/// the SVG, for the PDF, LaTeX's PDF and Word's PNG fallback, keep their
/// records.
fn svg_size(bytes: &[u8], fonts: &Fonts) -> Option<(f64, f64, bool)> {
    let content = sized_by_content(bytes);
    let world = content.then(|| fonts.world()).flatten();
    let families: Vec<&str> =
        fonts.families.iter().map(String::as_str).collect();
    let data = Bytes::new(bytes.to_vec());
    let silent = tracing::Dispatch::none();
    let svg = tracing::dispatcher::with_default(&silent, || {
        let measured = world.and_then(|world| {
            let world: &dyn World = &*world;
            SvgImage::with_fonts_images(
                data.clone(),
                world.track(),
                &families,
                None,
            )
            .ok()
        });
        measured.or_else(|| SvgImage::new(data).ok())
    })?;
    Some((svg.width(), svg.height(), content))
}

/// Whether an SVG is sized by its content ([`NaturalSize::sized_by_content`]),
/// its root read as usvg reads it: inflated if it is compressed, with its
/// doctype's entities, an attribute in no namespace or in the SVG, XLink or
/// XML one. A `viewBox` whose first four numbers (svgtypes reads no more)
/// do not give edges that, in `f32`, are finite and enclose some area of a
/// finite width and height is none, and a `width` or `height` that is not a
/// length is missing.
fn sized_by_content(bytes: &[u8]) -> bool {
    const SVG: &str = "http://www.w3.org/2000/svg";
    const NAMESPACES: [&str; 3] = [
        SVG,
        "http://www.w3.org/1999/xlink",
        "http://www.w3.org/XML/1998/namespace",
    ];
    let mut inflated = Vec::new();
    let bytes = if bytes.starts_with(&[0x1f, 0x8b]) {
        if GzDecoder::new(bytes).read_to_end(&mut inflated).is_err() {
            return false;
        }
        &inflated
    } else {
        bytes
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let options =
        roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() };
    let Ok(document) = roxmltree::Document::parse_with_options(text, options)
    else {
        return false;
    };
    let root = document.root_element();
    let name = root.tag_name();
    if name.name() != "svg" || !name.namespace().is_none_or(|ns| ns == SVG) {
        return false;
    }
    let value = |name: &str| {
        let mut attributes = root.attributes();
        let attribute = attributes.find(|attribute| {
            attribute.name() == name
                && attribute
                    .namespace()
                    .is_none_or(|ns| NAMESPACES.contains(&ns))
        })?;
        Some(attribute.value())
    };
    let view_box = value("viewBox")
        .and_then(|value| svgtypes::ViewBox::from_str(value).ok())
        .filter(|view_box| {
            // usvg's `NonZeroRect::from_xywh`, with tiny-skia's
            // `checked_f32_sub` for the width and height.
            let (left, top) = (view_box.x as f32, view_box.y as f32);
            let right = view_box.w as f32 + left;
            let bottom = view_box.h as f32 + top;
            let edges = [left, top, right, bottom];
            let side = |low: f32, high: f32| {
                low < high
                    && f64::from(high) - f64::from(low) < f64::from(f32::MAX)
            };
            edges.iter().all(|edge| edge.is_finite())
                && side(left, right)
                && side(top, bottom)
        });
    let relative = |name: &str| {
        value(name)
            .and_then(|value| svgtypes::Length::from_str(value).ok())
            .is_none_or(|length| length.unit == svgtypes::LengthUnit::Percent)
    };
    view_box.is_none() && (relative("width") || relative("height"))
}

/// The pixel width and height of a raster whose bytes are of type `mime`.
fn pixel_size(bytes: &[u8], mime: &str) -> Option<(f64, f64)> {
    let kind = imagesize::image_type(bytes).ok()?;
    let matches_mime = matches!(
        (mime, kind),
        ("image/png", imagesize::ImageType::Png)
            | ("image/jpeg", imagesize::ImageType::Jpeg)
            | ("image/gif", imagesize::ImageType::Gif)
            | ("image/webp", imagesize::ImageType::Webp)
    );
    if !matches_mime {
        return None;
    }
    let size = imagesize::blob_size(bytes).ok()?;
    if size.width == 0 || size.height == 0 {
        return None;
    }
    Some((size.width as f64, size.height as f64))
}

/// Whether a raster's EXIF Orientation (JPEG APP1, PNG `eXIf`, WebP EXIF)
/// turns it a quarter, 5 to 8, read as Typst reads it.
fn quarter_turn(bytes: &[u8]) -> bool {
    exif::Reader::new()
        .read_from_container(&mut std::io::Cursor::new(bytes))
        .ok()
        .and_then(|exif| {
            exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY)?
                .value
                .get_uint(0)
        })
        .is_some_and(|value| (5..=8).contains(&value))
}

/// The larger of a raster's two axis densities within 10–2400 dpi, else
/// `dpi`: one density for both axes keeps the pixel aspect, as browsers,
/// Typst (which also takes the larger) and LaTeX draw an image.
fn density(x: f64, y: f64, dpi: f64) -> f64 {
    [x, y]
        .into_iter()
        .filter(|value| (10.0..=2_400.0).contains(value))
        .reduce(f64::max)
        .unwrap_or(dpi)
}

/// A PNG's `pHYs` density, in dots per inch ([`density`]); `dpi` without
/// a valid one.
fn png_dpi(bytes: &[u8], dpi: f64) -> f64 {
    let mut offset = 8;
    while let Some(header) = bytes.get(offset..offset + 8) {
        let length =
            u32::from_be_bytes([header[0], header[1], header[2], header[3]])
                as usize;
        let Some(end) =
            offset.checked_add(12).and_then(|n| n.checked_add(length))
        else {
            break;
        };
        let Some(data) = bytes.get(offset + 8..end.saturating_sub(4)) else {
            break;
        };
        if &header[4..] == b"pHYs" && data.len() == 9 && data[8] == 1 {
            let x = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
            let y = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
            return density(
                (f64::from(x) * 0.0254).round(),
                (f64::from(y) * 0.0254).round(),
                dpi,
            );
        }
        offset = end;
    }
    dpi
}

/// A JPEG's JFIF density, in dots per inch ([`density`]); `dpi` without a
/// valid one.
fn jpeg_dpi(bytes: &[u8], dpi: f64) -> f64 {
    let mut offset = 2;
    while bytes.get(offset) == Some(&0xff) {
        offset += 1;
        while bytes.get(offset) == Some(&0xff) {
            offset += 1;
        }
        let Some(&marker) = bytes.get(offset) else {
            break;
        };
        offset += 1;
        if matches!(marker, 0xd9 | 0xda) {
            break;
        }
        if matches!(marker, 0x01 | 0xd0..=0xd7) {
            continue;
        }
        let Some(length) = bytes.get(offset..offset + 2) else {
            break;
        };
        let length = usize::from(u16::from_be_bytes([length[0], length[1]]));
        if length < 2 {
            break;
        }
        let Some(data) = bytes.get(offset + 2..offset + length) else {
            break;
        };
        if marker == 0xe0 && data.len() >= 12 && data.starts_with(b"JFIF\0") {
            let factor = match data[7] {
                1 => 1.0,
                2 => 2.54,
                _ => return dpi,
            };
            let x = f64::from(u16::from_be_bytes([data[8], data[9]]));
            let y = f64::from(u16::from_be_bytes([data[10], data[11]]));
            return density(x * factor, y * factor, dpi);
        }
        offset += length;
    }
    dpi
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] =
        include_bytes!("../../tests/fixtures/docx/images/dpi144.png");
    const JPEG: &[u8] =
        include_bytes!("../../tests/fixtures/docx/images/jfif300.jpg");

    /// [`JPEG`] with an EXIF APP1 segment after its JFIF APP0 whose IFD0
    /// holds the Orientation `value`.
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

    /// The sizing of a build with the default configuration and design, at
    /// `dpi`.
    fn at(dpi: f64) -> Sizing<'static> {
        static CONFIG: OnceLock<Config> = OnceLock::new();
        static DESIGN: OnceLock<Design> = OnceLock::new();
        let config = CONFIG.get_or_init(Config::default);
        let design = DESIGN.get_or_init(Design::default);
        Sizing { dpi, ..Sizing::new(config, design) }
    }

    #[test]
    fn png_density_units_ranges_and_truncation() {
        assert_eq!(png_dpi(PNG, 96.0), 144.0);
        let offset =
            PNG.windows(4).position(|bytes| bytes == b"pHYs").unwrap() + 4;
        let mut bytes = PNG.to_vec();
        bytes[offset..offset + 4].copy_from_slice(&1_u32.to_be_bytes());
        assert_eq!(png_dpi(&bytes, 96.0), 144.0);
        assert_eq!(png_dpi(&bytes, 72.0), 144.0);
        bytes[offset..offset + 4].copy_from_slice(&200_000_u32.to_be_bytes());
        assert_eq!(png_dpi(&bytes, 96.0), 144.0);
        bytes[offset + 8] = 0;
        assert_eq!(png_dpi(&bytes, 96.0), 96.0);
        for end in 0..PNG.len() {
            let _ = png_dpi(&PNG[..end], 96.0);
        }
    }

    #[test]
    fn jpeg_density_units_ranges_and_truncation() {
        assert_eq!(jpeg_dpi(JPEG, 96.0), 300.0);
        let offset =
            JPEG.windows(5).position(|bytes| bytes == b"JFIF\0").unwrap();
        let mut bytes = JPEG.to_vec();
        bytes[offset + 7] = 2;
        bytes[offset + 8..offset + 10].copy_from_slice(&100_u16.to_be_bytes());
        bytes[offset + 10..offset + 12].copy_from_slice(&100_u16.to_be_bytes());
        assert_eq!(jpeg_dpi(&bytes, 96.0), 254.0);
        bytes[offset + 8..offset + 10].copy_from_slice(&1_u16.to_be_bytes());
        assert_eq!(jpeg_dpi(&bytes, 96.0), 254.0);
        bytes[offset + 7] = 0;
        assert_eq!(jpeg_dpi(&bytes, 96.0), 96.0);
        assert_eq!(jpeg_dpi(&bytes, 150.0), 150.0);
        for end in 0..JPEG.len() {
            let _ = jpeg_dpi(&JPEG[..end], 96.0);
        }
    }

    #[test]
    fn unequal_densities_keep_the_pixel_aspect() {
        // A 200 x 200 PNG at 100 x 200 dpi is square at 200 dpi, as Typst
        // reads it and browsers draw it.
        let offset =
            PNG.windows(4).position(|bytes| bytes == b"pHYs").unwrap() + 4;
        let mut bytes = PNG.to_vec();
        bytes[offset..offset + 4].copy_from_slice(&3937_u32.to_be_bytes());
        bytes[offset + 4..offset + 8].copy_from_slice(&7874_u32.to_be_bytes());
        assert_eq!(png_dpi(&bytes, 96.0), 200.0);
        let (width, height) = pixel_size(&bytes, "image/png").unwrap();
        let size = natural_size(&bytes, "image/png", &at(96.0)).unwrap();
        assert_eq!(size.width.0 / size.height.0, width / height);
    }

    #[test]
    fn a_quarter_turn_swaps_the_shown_size() {
        let plain = natural_size(JPEG, "image/jpeg", &at(96.0)).unwrap();
        assert!(!plain.turned);
        let turned = oriented_jpeg(6);
        let size = natural_size(&turned, "image/jpeg", &at(96.0)).unwrap();
        assert_eq!((size.width, size.height), (plain.height, plain.width));
        assert!(size.turned);
        assert_eq!(size.stored(), plain);
        let half = natural_size(&oriented_jpeg(3), "image/jpeg", &at(96.0));
        assert_eq!(half, Some(plain));
        assert_eq!(plain.stored(), plain);
    }

    #[test]
    fn natural_size_by_type() {
        let (width, height) = pixel_size(PNG, "image/png").unwrap();
        let size = natural_size(PNG, "image/png", &at(96.0)).unwrap();
        assert_eq!(size.width, Pt(width * 0.5));
        assert_eq!(size.height, Pt(height * 0.5));
        assert_eq!(natural_size(PNG, "image/jpeg", &at(96.0)), None);
        let svg =
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="48"/>"#;
        let size = natural_size(svg, "image/svg+xml", &at(300.0)).unwrap();
        assert_eq!((size.width, size.height), (Pt(72.0), Pt(36.0)));
        let svg =
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"/>"#;
        let size = natural_size(svg, "image/svg+xml", &at(96.0)).unwrap();
        assert_eq!((size.width, size.height), (Pt(30.0), Pt(15.0)));
        assert_eq!(
            natural_size(b"%PDF-1.7", "application/pdf", &at(96.0)),
            None
        );
        assert_eq!(natural_size(PNG, "image/bmp", &at(96.0)), None);
    }

    #[test]
    fn what_sizes_an_svg_by_its_content() {
        let svg = |attrs: &str| {
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg"{attrs}/>"#)
        };
        for (attrs, content) in [
            ("", true),
            (r#" width="40""#, true),
            (r#" width="40" height="100%""#, true),
            (r#" width="auto" height="20""#, true),
            (r#" width="40" height="20""#, false),
            (r#" width="40px" height="2em""#, false),
            (r#" viewBox="0 0 40 20""#, false),
            (r#" viewBox="0 0 40 20" width="50%""#, false),
            (r#" viewBox="0 0 0 20""#, true),
            (r#" viewBox="0 0 -40 20""#, true),
            // No area in f32, where usvg reads it, edges past its range, or
            // a width that is not below its largest number.
            (r#" viewBox="1e9 0 1e-3 20""#, true),
            (r#" viewBox="0 0 1e39 20""#, true),
            (r#" viewBox="0 0 3.4028235e38 20""#, true),
            (r#" viewBox="0 0 3.4e38 20""#, false),
            (r#" viewBox="0 0 0 20" width="40" height="20""#, false),
        ] {
            let bytes = svg(attrs);
            assert_eq!(sized_by_content(bytes.as_bytes()), content, "{attrs}");
        }
        let prolog = "\u{feff}<?xml version=\"1.0\"?>\n<!-- note -->\n\
                      <!DOCTYPE svg>\n";
        let bytes = format!("{prolog}{}", svg(""));
        assert!(sized_by_content(bytes.as_bytes()));
        // A `viewBox` from the doctype's entity, or in the SVG namespace.
        let entity = "<!DOCTYPE svg [<!ENTITY box \"20 10 40 20\">]>";
        let bytes = format!("{entity}{}", svg(r#" viewBox="&box;""#));
        assert!(!sized_by_content(bytes.as_bytes()));
        // An attribute in no namespace or the SVG, XLink or XML one, the
        // first of a name, as usvg copies and looks them up.
        let s = r#" xmlns:s="http://www.w3.org/2000/svg""#;
        let l = r#" xmlns:l="http://www.w3.org/1999/xlink""#;
        for (attrs, content) in [
            (format!(r#"{s} s:viewBox="0 0 40 20""#), false),
            (format!(r#"{l} l:viewBox="0 0 40 20""#), false),
            (r#" xml:viewBox="0 0 40 20""#.into(), false),
            (r#" xmlns:o="urn:other" o:viewBox="0 0 40 20""#.into(), true),
            (format!(r#"{s} viewBox="junk" s:viewBox="0 0 40 20""#), true),
            (format!(r#"{s} s:viewBox="0 0 40 20" viewBox="junk""#), false),
        ] {
            let bytes = svg(&attrs);
            assert_eq!(sized_by_content(bytes.as_bytes()), content, "{attrs}");
        }
        // A root in no namespace is usvg's too.
        assert!(sized_by_content(br#"<svg width="40"/>"#));
        assert!(!sized_by_content(br#"<svg viewBox="0 0 40 20"/>"#));
        // Compressed, as `.svgz` is.
        let mut gzip = flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::default(),
        );
        std::io::Write::write_all(&mut gzip, svg("").as_bytes()).unwrap();
        assert!(sized_by_content(&gzip.finish().unwrap()));
        assert!(!sized_by_content(br#"<svg xmlns="urn:other"/>"#));
        assert!(!sized_by_content(b"<html/>"));
        assert!(!sized_by_content(b"not xml"));
    }

    #[test]
    fn an_svg_sized_by_its_content_measures_its_text() {
        // Without fonts usvg drops the text and keeps the rectangle,
        // 40 x 20 px or 30 x 15 pt.
        let bare =
            br#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="40" height="20"/><text x="10" y="80" font-size="40">Wide text here</text></svg>"#;
        let size = natural_size(bare, "image/svg+xml", &at(96.0)).unwrap();
        assert!(size.sized_by_content);
        assert!(size.width.0 > 150.0, "{size:?}");
        assert!(size.height.0 > 60.0, "{size:?}");
        // An SVG with its own size keeps it, whatever its text.
        let fixed =
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="40"><text y="30" font-size="40">Wide text here</text></svg>"#;
        let size = natural_size(fixed, "image/svg+xml", &at(96.0)).unwrap();
        assert!(!size.sized_by_content);
        assert_eq!((size.width, size.height), (Pt(90.0), Pt(30.0)));
    }

    #[test]
    fn a_header_svg_sets_its_text_in_the_header_style_font() {
        // The PDF sets a header's image in the `Header` style's family, its
        // weight word dropped: DejaVu Sans Mono, 1233/2048 em a glyph.
        let bare =
            br#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="40" height="20"/><text x="10" y="80" font-size="40">Wide text here</text></svg>"#;
        let config = Config::default();
        let mut design = Design::default();
        let family = "DejaVu Sans Mono Bold".to_owned();
        let font = Some(crate::design::FontRef::Family(family));
        let style = crate::design::Style { font, ..Default::default() };
        design.styles.insert("Header".into(), style);
        let sizing = Sizing::new(&config, &design);
        let size = |sizing: &Sizing| {
            natural_size(bare, "image/svg+xml", sizing).unwrap()
        };
        let header = size(&sizing.furniture(true));
        let width = (10.0 + 14.0 * 40.0 * 1233.0 / 2048.0) * 0.75;
        assert!((header.width.0 - width).abs() < 0.01, "{header:?}");
        // A footer without a style of its own takes the body's family.
        let body = size(&sizing);
        assert_eq!(size(&sizing.furniture(false)), body);
        assert!(body.width.0 < width - 10.0, "{body:?}");
    }

    #[test]
    fn design_dpi_falls_back_to_layer_zero() {
        let mut design = Design::default();
        assert_eq!(design_dpi(&design), 96.0);
        design.image.dpi = Some(150.0);
        assert_eq!(design_dpi(&design), 150.0);
        design.image.dpi = Some(f64::NAN);
        assert_eq!(design_dpi(&design), 96.0);
    }
}
