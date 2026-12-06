//! The natural size of an image (design.md §4.5): the size every backend
//! gives an image that sets neither a width nor a height, so that Word, the
//! PDF, HTML and LaTeX agree on it.
//!
//! A raster's own density sets it: a PNG's `pHYs`, a JPEG's JFIF density,
//! the larger of its two axes' within 10–2400 dpi, so the size keeps the
//! pixel aspect as browsers and Typst draw it; otherwise the design's
//! `[design.image] dpi`, else layer 0's ([`design_dpi`]). An SVG's
//! `width`, `height` and `viewBox` are CSS pixels, 96 to the inch. A PDF
//! has no natural size here: each backend keeps its own handling. EXIF
//! densities are not read; the EXIF Orientation is, as Typst and browsers
//! turn the image by it ([`NaturalSize::turned`]).
//!
//! A point is 12700 EMU in Word, 4/3 CSS pixel in HTML and one TeX big point
//! (`bp`) in LaTeX.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use crate::assets::registry::{AssetData, AssetRegistry};
use crate::design::{Design, Pt, defaults};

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
            }
        } else {
            self
        }
    }
}

/// The natural size of an image of type `mime`, `dpi` being the density of
/// a raster without its own (layer 0's when it is not a positive number).
/// `None` for a PDF, an unknown type and bytes that are not an image of
/// that type.
pub fn natural_size(bytes: &[u8], mime: &str, dpi: f64) -> Option<NaturalSize> {
    let dpi = if dpi.is_finite() && dpi > 0.0 {
        dpi
    } else {
        design_dpi(defaults::builtin())
    };
    let (width, height, turned) = match mime {
        "image/png" | "image/jpeg" | "image/gif" | "image/webp" => {
            let (width, height) = pixel_size(bytes, mime)?;
            let density = match mime {
                "image/png" => png_dpi(bytes, dpi),
                "image/jpeg" => jpeg_dpi(bytes, dpi),
                _ => dpi,
            };
            let (width, height) =
                (width * 72.0 / density, height * 72.0 / density);
            if quarter_turn(bytes) {
                (height, width, true)
            } else {
                (width, height, false)
            }
        }
        "image/svg+xml" => {
            let bytes = typst::foundations::Bytes::new(bytes.to_vec());
            let svg = typst::visualize::SvgImage::new(bytes).ok()?;
            (svg.width() * 0.75, svg.height() * 0.75, false)
        }
        _ => return None,
    };
    let valid = |value: f64| value.is_finite() && value > 0.0;
    (valid(width) && valid(height)).then_some(NaturalSize {
        width: Pt(width),
        height: Pt(height),
        turned,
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
    assets: &AssetRegistry, id: &str, dpi: f64,
) -> Option<NaturalSize> {
    let asset = assets.get(id)?;
    match &asset.data {
        AssetData::Bytes(bytes) => natural_size(bytes, &asset.mime, dpi),
        AssetData::File(path) => file_natural_size(path, &asset.mime, dpi),
    }
}

/// The natural size of a design's image file (a header or footer image),
/// its type taken from the file name, at the design's `image.dpi`.
pub fn design_image_size(design: &Design, path: &Path) -> Option<NaturalSize> {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    file_natural_size(path, mime.essence_str(), design_dpi(design))
}

/// The natural size of the image file at `path`, of type `mime`.
///
/// A file is read once for each length and modification time it has:
/// `writer serve` writes a document's HTML again on every change, and an
/// image that did not change is not read again. A whole file is read, as an
/// SVG's size needs, and a raster's density may follow metadata of any
/// length. An asset id names a file's path, not its content, so the cache is
/// keyed by what changes with the content.
pub fn file_natural_size(
    path: &Path, mime: &str, dpi: f64,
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
        dpi.to_bits(),
    );
    static CACHE: OnceLock<Mutex<HashMap<CacheKey, Option<NaturalSize>>>> =
        OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(size) =
        cache.lock().ok().and_then(|cache| cache.get(&key).copied())
    {
        return size;
    }
    let size = natural_size(&std::fs::read(path).ok()?, mime, dpi);
    if let Ok(mut cache) = cache.lock() {
        cache.insert(key, size);
    }
    size
}

/// A file's path, length, modification time, type and the fallback density.
type CacheKey = (PathBuf, u64, Option<SystemTime>, String, u64);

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
        let size = natural_size(&bytes, "image/png", 96.0).unwrap();
        assert_eq!(size.width.0 / size.height.0, width / height);
    }

    #[test]
    fn a_quarter_turn_swaps_the_shown_size() {
        let plain = natural_size(JPEG, "image/jpeg", 96.0).unwrap();
        assert!(!plain.turned);
        let turned = oriented_jpeg(6);
        let size = natural_size(&turned, "image/jpeg", 96.0).unwrap();
        assert_eq!((size.width, size.height), (plain.height, plain.width));
        assert!(size.turned);
        assert_eq!(size.stored(), plain);
        let half = natural_size(&oriented_jpeg(3), "image/jpeg", 96.0);
        assert_eq!(half, Some(plain));
        assert_eq!(plain.stored(), plain);
    }

    #[test]
    fn natural_size_by_type() {
        let (width, height) = pixel_size(PNG, "image/png").unwrap();
        let size = natural_size(PNG, "image/png", 96.0).unwrap();
        assert_eq!(size.width, Pt(width * 0.5));
        assert_eq!(size.height, Pt(height * 0.5));
        assert_eq!(natural_size(PNG, "image/jpeg", 96.0), None);
        let svg =
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="48"/>"#;
        let size = natural_size(svg, "image/svg+xml", 300.0).unwrap();
        assert_eq!((size.width, size.height), (Pt(72.0), Pt(36.0)));
        let svg =
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"/>"#;
        let size = natural_size(svg, "image/svg+xml", 96.0).unwrap();
        assert_eq!((size.width, size.height), (Pt(30.0), Pt(15.0)));
        assert_eq!(natural_size(b"%PDF-1.7", "application/pdf", 96.0), None);
        assert_eq!(natural_size(PNG, "image/bmp", 96.0), None);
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
