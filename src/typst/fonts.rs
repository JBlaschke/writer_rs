//! The fonts every build has: typst-assets' font files (vendored-assets.md
//! §3.1), stored deflated by `build.rs` and inflated on first use.
//!
//! typst-kit's `embedded-fonts` feature would link the files as they are,
//! 3.1 MiB more than their deflated copies. [`embedded`] serves the same fonts
//! in the same order, so font selection and output are unchanged. The files
//! are inflated once per process, in parallel.
//!
//! A build's fonts add the configured ones to them (`store`): the PDF
//! compiles with them, and an SVG sized by its content is measured with them
//! (`FontWorld`).

use std::io::Read;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::{fs, panic, thread};

use flate2::read::DeflateDecoder;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook, FontInfo};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_kit::fonts::{FontPath, FontStore};

use crate::error::{Error, Result};

/// What tells a font file that changed in place from the one read before:
/// its modification time and length, `None` where it cannot be read.
pub(crate) type FileStamp = Option<(std::time::SystemTime, u64)>;

/// `files` with their [`FileStamp`]s, for a cache of what was read from
/// them: `writer serve`'s PDF world, an SVG's natural size.
pub(crate) fn stamped(files: Vec<PathBuf>) -> Vec<(PathBuf, FileStamp)> {
    files
        .into_iter()
        .map(|path| {
            let stamp = fs::metadata(&path)
                .ok()
                .and_then(|meta| Some((meta.modified().ok()?, meta.len())));
            (path, stamp)
        })
        .collect()
}

/// A build's fonts in the order Typst searches them: writer's embedded
/// fonts, the `font_paths` directories, the design's font files and, with
/// `system_fonts`, the system's. An unreadable font file is an error.
pub(crate) fn store(
    font_paths: &[PathBuf], font_files: &[PathBuf], system_fonts: bool,
) -> Result<FontStore> {
    let mut fonts = FontStore::new();
    fonts.extend(embedded());
    for dir in font_paths {
        fonts.extend(typst_kit::fonts::scan(dir));
    }
    for file in font_files {
        let bytes = fs::read(file).map_err(|error| {
            Error::Config(format!(
                "cannot read design font file {}: {error}",
                file.display()
            ))
        })?;
        // scan() accepts directories. Parse this file's faces, keeping
        // their actual collection indices for lazy FontPath loading.
        let faces = Font::iter(Bytes::new(bytes))
            .map(|font| {
                let path = FontPath { path: file.clone(), index: font.index() };
                (path, font.info().clone())
            })
            .collect::<Vec<_>>();
        // Web fonts and unreadable faces are still valid HTML assets.
        // An empty iterator leaves Typst's normal fallback fonts intact;
        // check reports an unavailable declared family for PDF targets.
        fonts.extend(faces);
    }
    if system_fonts {
        fonts.extend(typst_kit::fonts::system());
    }
    Ok(fonts)
}

/// A world that holds a build's fonts and no files, for Typst to measure an
/// SVG's text in (`src/assets/natural_size.rs`).
pub(crate) struct FontWorld {
    library: LazyHash<Library>,
    fonts: FontStore,
    main: FileId,
}

impl FontWorld {
    /// The world of `fonts`.
    pub(crate) fn new(fonts: FontStore) -> Self {
        Self {
            library: LazyHash::new(Library::builder().build()),
            fonts,
            main: super::world::project_id("/__writer-fonts.typ"),
        }
    }
}

impl World for FontWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, _id: FileId) -> FileResult<Source> {
        Err(FileError::AccessDenied)
    }

    fn file(&self, _id: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

/// The font files, one raw deflate stream each, back to back (`build.rs`).
static FONT_DATA: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/embedded-fonts.deflate"));

// `FONT_SIZES`: each file's deflated and original length, in order.
include!(concat!(env!("OUT_DIR"), "/embedded-fonts.rs"));

/// The embedded fonts with their metadata, face by face in the order of
/// `typst_assets::fonts()`: what `typst_kit::fonts::embedded()` yields with
/// typst-kit's `embedded-fonts` feature, which writer does not enable.
pub fn embedded() -> impl Iterator<Item = (Font, FontInfo)> {
    files().iter().flat_map(|data| {
        Font::iter(data.clone()).map(|font| {
            let info = font.info().clone();
            (font, info)
        })
    })
}

/// The inflated font files, kept for the rest of the process.
fn files() -> &'static [Bytes] {
    static FILES: OnceLock<Vec<Bytes>> = OnceLock::new();
    FILES.get_or_init(|| {
        let mut rest = FONT_DATA;
        let streams: Vec<(&[u8], usize)> = FONT_SIZES
            .iter()
            .map(|&(packed, size)| {
                let (stream, next) = rest.split_at(packed);
                rest = next;
                (stream, size)
            })
            .collect();
        // A thread per file: one after another, they added about 45 ms to
        // every build on a hosted Windows runner, in parallel 10-20 ms.
        thread::scope(|scope| {
            let threads: Vec<_> = streams
                .iter()
                .map(|&(stream, size)| {
                    thread::Builder::new()
                        .spawn_scoped(scope, move || inflate(stream, size))
                })
                .collect();
            threads
                .into_iter()
                .zip(&streams)
                .map(|(thread, &(stream, size))| match thread {
                    Ok(thread) => thread
                        .join()
                        .unwrap_or_else(|panic| panic::resume_unwind(panic)),
                    // No thread to spare: inflate the file here instead.
                    Err(_) => inflate(stream, size),
                })
                .collect()
        })
    })
}

/// One font file from its deflate stream and original length.
fn inflate(stream: &[u8], size: usize) -> Bytes {
    let mut data = Vec::with_capacity(size);
    DeflateDecoder::new(stream)
        .read_to_end(&mut data)
        .expect("build.rs writes complete deflate streams");
    Bytes::new(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inflated_files_are_typst_assets_fonts() {
        let expected: Vec<&[u8]> = typst_assets::fonts().collect();
        assert_eq!(files().len(), expected.len());
        for (file, expected) in files().iter().zip(expected) {
            assert!(file.as_slice() == expected);
        }
        let packed: usize = FONT_SIZES.iter().map(|(packed, _)| packed).sum();
        assert_eq!(packed, FONT_DATA.len());
    }

    #[test]
    fn faces_carry_their_metadata_in_file_order() {
        let mut families: Vec<String> = Vec::new();
        for (font, info) in embedded() {
            assert_eq!(font.info(), &info);
            if !families.contains(&info.family) {
                families.push(info.family);
            }
        }
        let expected = [
            "Libertinus Serif", "New Computer Modern Math",
            "New Computer Modern", "DejaVu Sans Mono",
        ];
        assert_eq!(families, expected);
    }
}
