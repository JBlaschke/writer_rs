# Spec: Vendored assets, embedded data and dependencies

**Status:** contract. Implemented by T00 (`scripts/vendor.sh`, `assets/vendor/**`, `assets/licenses/**`,
`src/vendor.rs`, `build.rs`, `Cargo.toml`, `clippy.toml`, `.gitattributes`, CI, `tests/vendor_smoke.rs`,
`docs/dev/build-times.md`), T51 (`scripts/gen-unicode-latex.py`, `scripts/unicode-latex-overrides.toml`,
`assets/math/unicode-latex.toml`, §3.7) and T75 (release archives, §8). Consumers: T1A (KaTeX, Latin
Modern Math, `math.js`), T03 (embedded fonts, `@preview/mitex`, `vendor::typst_package_dir`), T21/T22
(morphdom: the `/__writer/live-reload.js` bundle and the client), T14 (`vendor::get`), T15/T19 (KaTeX
CSS rule §2.1), T16 (`--licenses`, §8.2), T20 (`vendor::disk_dir`), T30/T34 (`MITEX_VERSION`), T31
(`typst::package::eject`, §5.3), T30/T33 (`mitex` crate: emitter and `check` pre-flight), T72 (`eject typst-package` wiring), every task
(Cargo.toml §7.3).

Everything vendored is committed under `assets/vendor/`, regenerated from pinned, checksummed downloads
by `scripts/vendor.sh`, and embedded with `rust-embed` together with writer's own asset trees (§4).
Paths are relative to `assets/` unless they start with a repository directory; facts: 2026-10-25 (§10).

## 1. Pinned versions — T00

| package (VERSIONS.toml `name`) | version | license | role | source (exact URL) | SHA-256 of the download |
|---|---|---|---|---|---|
| `katex` | 0.19.1 | MIT (code); OFL-1.1 (the 20 fonts, per their `name` tables, §3.6) | `web` | `https://registry.npmjs.org/katex/-/katex-0.19.1.tgz` (1,499,956 B) | `24da5a599eb2fcede2e270b99a6ff48bca816beecc95feeb84e8cccbd1bb34fd` |
| `morphdom` | 2.7.8 | MIT | `web` | `https://registry.npmjs.org/morphdom/-/morphdom-2.7.8.tgz` (34,307 B) | `06bfcd3edc6dcb0fcaa4e6f2aab28656830fd29816bfc96553c6d221bfab4bf3` |
| `new-computer-modern-math` | 8.1 | GUST Font License 1.0 | `font` | built from the `typst-assets` crate below (§1.1) | the crate's |
| `mitex` (typst package) | 0.2.7 | Apache-2.0 | `typst-package` | `https://packages.typst.org/preview/mitex-0.2.7.tar.gz` (111,899 B) | `0159e214845e49cbdc332d9d572da112dae5ad248072e0a7680d38c8307c2e15` |
| `typst-assets` (crate) | 0.15.1 | Apache-2.0 + NOTICE | `license-only` | `https://static.crates.io/crates/typst-assets/typst-assets-0.15.1.crate` (6,671,805 B) | `bcee505dac6702dd1c5e65aa2e94a6179d19ee09e2e5637d7313db91765dc4e0` |
| `tylax` (crate) | 0.3.8 | Apache-2.0 | `license-only` | `https://static.crates.io/crates/tylax/tylax-0.3.8.crate` (487,995 B) | `145d65de1d49c044ae64c664edf034f4956c17dbddaa0cf2fad3afea85400672` |

> **Contract change (T113, R13 D28, 2026-11-27):** New Computer Modern Math replaces Latin Modern
> Math 1.959 (fred-wang/MathFonts at `9182b146…`, four files, 396,442 B) as HTML's MathML font
> under `[math] mathml_font = "embed"`, so that MathML follows `fonts.math` and layer 0's math font
> is the PDF's. It has no download of its own: §1.1.

### 1.1 New Computer Modern Math (T113)
`vendor.sh` builds `new-computer-modern-math/` from the `typst-assets` crate it already downloads
(`build_ncm`), so the font is the one writer's PDFs embed:

| file | bytes | SHA-256 | from |
|---|---|---|---|
| `NewCMMath-Book.woff2` | 760,576 | `48b4860d277f4cd4028bedc208811cb31322c3ed6fd4d38130c235a3ecd0d294` | `files/fonts/NewCMMath-Book.otf` (SHA-256 `2ea09ebc9167b1e1a66f31390dc917f2d4004ecfca72d51b28010e4ad6becd95`), re-encoded |
| `GUST-FONT-LICENSE.txt` | 1,377 | `49ea6cb9257bbee0a3979c48a774cd221550ac1c20c95549efe45fc99cc18050` | the GUST Font License 1.0 section of the crate's `NOTICE` (28 lines) |
| `README-New-Computer-Modern-Math.txt` | 1,144 | `2bdbac5231bf16f7629fb6e9c1475ceaf98eff41bc740d1d8150ad127066c64f` | written by `vendor.sh`: provenance, both hashes, the encoder |

- **The encoder.** fontTools 4.69.1 with brotli 1.2.1, run as `"${PYTHON:-python3}" -I`:
  `TTFont(otf, recalcTimestamp=False)`, `font["name"]` (decompiled, so the name table is
  re-serialised as the owner's build did), `head.modified = 3878612137` (`NCM_MODIFIED`, the
  owner's 2026-11-27 build), `flavor = "woff2"`, save. Only the container and `head.modified`
  differ from the OTF; glyphs, metrics and names are the OTF's. `vendor.sh` checks the OTF's and
  the result's SHA-256 and aborts on a mismatch, as for a download; another fontTools or brotli may
  encode other bytes. The version is the OTF's `head.fontRevision`, 8.1; its name table says 4.0.
- **Why the Book face.** `@writer/doc` sets equations in New Computer Modern Math Book (typst-assets'
  default math font); Regular and Bold stay in the binary for Typst only (§3.1).
- **Size.** 760,576 B against Latin Modern Math's 388,212: about 1.01 MB per page as a base64 data
  URI under `mathml_font = "embed"` (§6), against 0.52 MB.

**SHA-256 policy.** `scripts/vendor.sh` hard-codes the full URL and SHA-256 of every download (the
values above), verifies each before extracting, and aborts with `error: SHA-256 mismatch for <url>`
(expected and actual printed) leaving `assets/vendor/` untouched. Pins were cross-checked against
npm `dist.integrity` (sha512) and the crates.io index `checksum` (= SHA-256 of the `.crate`); all
matched. packages.typst.org and raw.githubusercontent.com publish no checksum: trust-on-first-use,
recorded here and in VERSIONS.toml. Never pin a moving URL (a branch name, `latest`, an npm range).

**`assets/vendor/VERSIONS.toml`** (written by vendor.sh, never by hand; byte-stable):

```toml
# Generated by scripts/vendor.sh; do not edit by hand.
# See docs/spec/vendored-assets.md for what is copied and why.

[[package]]
name = "katex"
version = "0.19.1"
license = "MIT AND OFL-1.1"
role = "web"                 # web | font | typst-package | license-only
date = "2026-10-25"          # PINNED_DATE in vendor.sh: the day the pins were verified (fixed, not "today")
path = "katex"               # directory under assets/vendor/
[[package.source]]
url = "https://registry.npmjs.org/katex/-/katex-0.19.1.tgz"
sha256 = "24da5a599eb2fcede2e270b99a6ff48bca816beecc95feeb84e8cccbd1bb34fd"
```

Packages appear in the order of the table in §1; `new-computer-modern-math` has `date =
NCM_DATE` ("2026-11-27"), one `[[package.source]]`, the `typst-assets` crate's URL and SHA-256,
and a `note` naming the OTF, the encoder and both hashes; `license-only` packages add `note = "…"`
(`typst-assets`: "fonts embedded deflated by writer's build.rs; only LICENSE and NOTICE are copied";
`tylax`: "assets/math/unicode-latex.toml is derived from it; only LICENSE is copied"). Paths:
`katex`, `morphdom`, `new-computer-modern-math`, `typst-packages/preview/mitex/0.2.7`, `crates/typst-assets`,
`crates/tylax`.

## 2. Files copied, and nothing else — T00

Exactly these files exist under `assets/vendor/` (plus `VERSIONS.toml`); every file is written
with mode 0644. `tests/vendor_smoke.rs` asserts the list (§5.4).

| destination (under `vendor/`) | source in the download | bytes |
|---|---|---|
| `katex/LICENSE` | `package/LICENSE` | 1,107 |
| `katex/katex.min.js` | `package/dist/katex.min.js` | 273,081 |
| `katex/katex.min.css` | `package/dist/katex.min.css` | 24,793 |
| `katex/fonts/KaTeX_<face>.woff2` × 20 | `package/dist/fonts/*.woff2` | 259,792 total |
| `morphdom/LICENSE` | `package/LICENSE` | 1,117 |
| `morphdom/morphdom-umd.min.js` | `package/dist/morphdom-umd.min.js` | 12,396 |
| `new-computer-modern-math/` the three files of §1.1 | built from `typst-assets-0.15.1/` (§1.1) | 763,097 total |
| `typst-packages/preview/mitex/0.2.7/` **the whole package**: `typst.toml`, `lib.typ`, `mitex.typ`, `mitex.wasm` (280,797), `LICENSE`, `README.md`, `CHANGELOG.md`, `specs/README.md`, `specs/mod.typ`, `specs/prelude.typ`, `specs/latex/standard.typ` (11 files) | the tarball root (it has no top directory) | 359,535 total |
| `crates/typst-assets/LICENSE`, `crates/typst-assets/NOTICE` | `typst-assets-0.15.1/LICENSE`, `…/NOTICE` | 9,723 + 76,850 |
| `crates/tylax/LICENSE` | `tylax-0.3.8/LICENSE` | 10,768 |

The 20 KaTeX faces: AMS-Regular, Caligraphic-{Bold,Regular}, Fraktur-{Bold,Regular},
Main-{Bold,BoldItalic,Italic,Regular}, Math-{BoldItalic,Italic}, SansSerif-{Bold,Italic,Regular},
Script-Regular, Size{1,2,3,4}-Regular, Typewriter-Regular. Total under `vendor/`: 1,792,259 B plus
VERSIONS.toml (1,425,604 B with Latin Modern Math before T113).

**Not copied:** KaTeX `dist/contrib/**` (auto-render, mhchem, copy-tex: writer's `math.js` renders the
math elements itself, math.md §4.2), `dist/fonts/*.woff`/`*.ttf`, `katex.js`/`*.mjs`, `src/`, `cli.js`,
`types/`, source maps; morphdom `dist/morphdom.js`, `-esm.js`, `-factory.js`, `-umd.js`, `src/`,
`docs/`, `index.d.ts`; every other file of the two crates (typst-assets' fonts reach the binary
through `build.rs`, §3.1; `NewCMMath-Book.otf` only as §1.1's WOFF2).

### 2.1 Rules for the consumers
- `katex.min.css` references `fonts/KaTeX_*.woff2` first and `.woff`/`.ttf` fallbacks, which stay in
  the CSS and are never requested. `html::styles` (T15, html-output.md §5; presenter's
  `UrlRules::for_style(..).is_lenient()`, lifted) leaves an unresolvable `url()` in a stylesheet
  under `vendor/` unchanged, without error; in theme-chain stylesheets it is `Error::Style`.
- A standalone HTML file inlines by `Emitted.math` (`MathUsage`, html-output.md §4.3): KaTeX (js +
  css + fonts) only when `katex` (a LaTeX equation took the `katex` route); `NewCMMath-Book.woff2`
  when (`mathml` or `typst_mathml`) and `[math] mathml_font = "embed"` and the design's
  `fonts.math` is New Computer Modern Math without files (layer 0's), which includes
  typst-dialect equations under the default `html = "katex"` (the CSS rule is math.md §4.3's). A
  `fonts.math` with files embeds those instead, and another family without files nothing (T113,
  R13 D28).
- morphdom is served by `writer serve` only (live-reload.md), never in a build output. The UMD file
  defines `window.morphdom` (`global.morphdom=factory()`).
- mitex is served to the compiler only (§5.3) and written out by `eject typst-package`; emitted `.typ`
  imports `@preview/mitex:0.2.7` (`vendor::MITEX_VERSION`), which the plain typst CLI downloads from
  Universe, so exports stay portable.

## 3. Data compiled into the binary by dependencies, and its notices — T00 (T51 for §3.7)

### 3.1 `typst-assets` 0.15.1 (fonts via writer's `build.rs`, the rest via typst itself)

| data | files | bytes | license (crate `NOTICE` section) | used for |
|---|---|---|---|---|
| Libertinus Serif | `LibertinusSerif-{Regular,Bold,Italic,BoldItalic,Semibold,SemiboldItalic}.otf` | 1,857,316 | SIL OFL 1.1 (RFN "Linux Libertine", "Biolinum", "STIX Fonts") | `@writer/doc` body font |
| New Computer Modern | `NewCM10-{Bold,Italic,BoldItalic}.otf` | 1,959,464 | GUST Font License 1.0 | not used by `@writer/doc`; available to users' `.typ` |
| New Computer Modern | `NewCM10-Regular.otf` | 717,588 | **GPL-3.0-or-later with Font Exception and Distribution Exception** | same |
| New Computer Modern Math | `NewCMMath-{Regular,Book,Bold}.otf` | 3,970,484 | GUST Font License 1.0 | `@writer/doc` math font |
| DejaVu Sans Mono | `DejaVuSansMono{,-Bold,-Oblique,-BoldOblique}.ttf` | 1,178,216 | Bitstream Vera + Arev licenses, DejaVu changes public domain | `@writer/doc` raw font |
| PDF base-14 fonts | 14 `Foxit*.pfb` (`typst_assets::pdf`) | 264,741 | BSD-3-Clause (PDFium Authors) | PDF images (typst-svg, typst-render) |
| ICC profiles | `sRGB-v4.icc`, `sGrey-v4.icc`; `CMYK-to-XYZ.icc` | 840; 8,464 | CC0-1.0; not named in NOTICE (crate LICENSE) | colour conversion |
| ICU segmentation | `icu_cj_segment.postcard` | 30,135 | not named in NOTICE (crate LICENSE; generated with icu4x-datagen) | CJK line breaking |
| HTML/MathML tables | `files/html/data.rs`, `files/mathml/data.rs` (compiled) | — | CC-BY-4.0 / BSD-3-Clause (WHATWG), W3C Document License (ARIA, Referrer Policy, MathML Core) | `typst-html` |

The 17 font files total 9,683,068 B. `build.rs` stores them deflated (6,399,779 B, one raw deflate
stream per file) instead of enabling typst-kit's `embedded-fonts`, which links them as they are;
`writer::typst::fonts::embedded()` inflates them byte for byte once per process and yields what
`typst_kit::fonts::embedded()` would, in the same order: the four families "Libertinus Serif",
"New Computer Modern", "New Computer Modern Math", "DejaVu Sans Mono". The W3C
Document License requires "the full text of this NOTICE in a location viewable to users", and the
OFL/GUST/Bitstream terms require their notices with every copy, so the complete `NOTICE` and `LICENSE`
are vendored (§2), embedded and printed by `--licenses` (§8). NewCM10-Regular is distributed
unmodified inside an MIT program (GPL-3-compatible), so its Distribution Exception applies; documents
embedding it are covered by its Font Exception. writer never subsets, renames or edits these fonts
itself (typst-pdf subsets them inside PDFs, which the Font Exception covers).

### 3.2 two-face 0.5.2+bat-0.26.1 (writer's) and 0.4.5 (typst's)
213 syntax definitions (`two_face::syntax::extra_newlines()`, dump 959,011 B) and 32 themes
(`two_face::theme::extra()`, 62,593 B). `two_face::acknowledgement::listing().to_md()` returns the
per-file licenses that require acknowledgement: 66 syntax and 12 theme entries (61 MIT, 13
Apache-2.0, 3 BSD-2-Clause, 1 BSD-3-Clause), 200,481 B, committed as **`assets/licenses/two-face.md`**,
byte-identical (test §5.4). typst-library 0.15.1 links its own **two-face 0.4.5** (`^0.4.3`,
`syntect-fancy`) for typst's `raw` highlighting in PDF/SVG (`RAW_SYNTAXES` =
`two_face::syntax::extra_no_newlines()`, dump 920,515 B, 199 syntaxes; always linked, inside R1's
typst figure, §6). Its listing differs (59 syntax and 11 theme entries, 143,398 B) and is committed
as **`assets/licenses/two-face-0.4.md`**, byte-identical to `listing().to_md()` of the dev-dependency
`two-face-04` (§7.3; the package typst links, no second copy). The binary never calls `listing()`.

### 3.3 syntect 5.3.0 defaults — not linked
writer highlights only with two-face's sets (213 syntaxes; 32 themes including syntect's 7). syntect's
`SyntaxSet::load_defaults_newlines`, `…::load_defaults_nonewlines` and `ThemeSet::load_defaults` are
`disallowed-methods` in `clippy.toml` (reason: "use two-face's sets, vendored-assets.md §3.3"), so its
own dumps stay dead code and are stripped; its MIT license reaches the archive through `crates/`.

### 3.4 hayagriva 0.10.1 archive (CSL styles and locales)
Linked by typst-library (default features `biblatex`, `archive`): 80 styles
(`hayagriva::archive::ArchivedStyle::all()`; 79 "Creative Commons Attribution-ShareAlike 3.0", 1
`alphanumeric` "MIT OR Apache-2.0") and 63 locales (`hayagriva::archive::locales()`; the crate's
NOTICE names CC BY-SA 3.0 for `archive/`). **`assets/licenses/hayagriva-styles.md`** is generated by
the same bless test (§5.4): a fixed header naming CC BY-SA 3.0
(`https://creativecommons.org/licenses/by-sa/3.0/`) for styles and locales, then one entry per style
in `all()` order with `names()`, and from `style.get().info()`: `title.value`, `id`, `authors[].name`,
`contributors[].name`, `rights.name` and `rights.license` (≈ 28 KB).

### 3.5 codex 0.3.0, typst translations, hypher
- `codex` 0.3.0 (Apache-2.0, shared with typst-library and typst-pdf, one copy): symbol and emoji
  name tables. No notice beyond the crate LICENSE (archive `crates/`).
- typst-library 0.15.1 compiles 100 `translations/<lang>.txt` files (keys `figure`, `table`,
  `equation`, `bibliography`, `heading`, `outline`, `raw`, `page`, `footnote`, `email`, `telephone`),
  reachable as `typst::text::localized_str(lang: Lang, region: Option<Region>, key: &str) -> &'static
  str` (English fallback); they are **not copied** into `assets/` (§4).
- `hypher` (via typst-layout) embeds 48 hyphenation tries from patterns (LPPL, MPL, MIT, BSD-3) in
  `github.com/typst/hypher` `patterns/`, not in the crate; `assets/licenses/README.md` names that URL.
- `mitex.wasm` is compiled from the mitex Rust workspace (Apache-2.0) and the crates it links; it
  is shipped as Universe publishes it, with the package `LICENSE`.

### 3.6 Hand-written notices (T00)
`assets/licenses/README.md`, plain text, ≤ 80 columns: what the binary embeds (§3 in prose: vendored
web assets and fonts, the KaTeX fonts' OFL, the mitex package, the typst-assets fonts and data incl.
the NewCM10-Regular exceptions, both two-face listings, hayagriva styles, codex, typst translations,
hypher patterns with their URL, the tylax-derived table) and where each notice is; `--licenses` prints
it first. **`assets/licenses/katex-fonts-OFL.txt`**: every KaTeX font's `name` table says OFL-1.1 (the
npm package ships only an MIT `LICENSE`), so it holds "Copyright (c) 2009-2010, Design Science, Inc.
(<www.mathjax.org>)", "Copyright (c) 2014-2018 Khan Academy (<www.khanacademy.org>)", the Reserved
Font Names `KaTeX_AMS`, `_Caligraphic`, `_Fraktur`, `_Main`, `_Math`, `_SansSerif`, `_Script`,
`_Size1`–`_Size4`, `_Typewriter`, then the OFL 1.1 text from `vendor/crates/typst-assets/NOTICE`.
**`assets/licenses/inspired-github.txt`** (T113): `assets/typst/writer-doc/writer.tmTheme`, writer's
syntax theme, is two-face's InspiredGitHub theme unmodified, so it carries that theme's MIT notice
(Seth Lopez; the theme file repeats it in a comment after its DOCTYPE).

### 3.7 The Unicode→LaTeX table (`scripts/gen-unicode-latex.py`, T51)
`assets/math/unicode-latex.toml` is derived from tylax 0.3.8 (Apache-2.0; tylax states its maps
are derived from tex2typst, also Apache-2.0) by a stdlib-only Python ≥ 3.11 script, run by hand
and committed. math.md owns how the converter uses the table; this section owns its content.

Inputs, downloaded with pinned URL + SHA-256 (§1 policy) into a temporary directory; only these
members are read, with `tarfile` (never `extractall`; names include the `<name>-<version>/` top dir):

| crate | URL | SHA-256 | members read |
|---|---|---|---|
| tylax 0.3.8 | `https://static.crates.io/crates/tylax/tylax-0.3.8.crate` | `145d65de…0672` (§1) | `tylax-0.3.8/src/data/maps.rs`, `tylax-0.3.8/src/core/typst2latex/utils.rs` |
| codex 0.3.0 | `https://static.crates.io/crates/codex/codex-0.3.0.crate` | `0732ab1a27b4ea05e6f9f60a5122c9924dd5123defde0d8e907f58cf643d40e6` | `codex-0.3.0/src/modules/sym.txt` |
| typst-syntax 0.15.1 | `https://static.crates.io/crates/typst-syntax/typst-syntax-0.15.1.crate` | `92a20d79df5d10c7fb0b4f7c18e4b2671edfc21e5ed9ad9894e18cccefd1c70f` | `typst-syntax-0.15.1/src/ast.rs` |

Procedure (deterministic; any parse count different from the expected one aborts with exit 1):
1. **N** (name table): in `maps.rs`, from the line containing `pub static TYPST_TO_TEX` to the
   next line equal to `};`, every line matching `^\s*"((?:[^"\\]|\\.)*)"\s*=>\s*"((?:[^"\\]|\\.)*)",\s*$`
   (Rust escapes `\\` `\"` decoded), in source order. Expect 532.
2. **U** (char table): in `utils.rs`, from `pub static ref UNICODE_TO_LATEX` to the next line
   matching `^\s*};`, every `m.insert('C', "V");`, in source order. Expect 159.
3. **S** (shorthands): `LIST` after `struct MathShorthand` in `ast.rs`, each `("K", 'C')`. Expect 38.
4. **codex**: parse `sym.txt` as codex's `build.rs` does: strip `//` comments and blank lines;
   `@deprecated: …` applies to the next declaration (deprecated names still resolve); `name {`
   / `}` open/close a module (names inside get the `module.` prefix); `name [value]` declares a
   symbol; `.m1.m2 value` declares a variant of the current symbol with modifier set {m1, m2};
   values decode `\u{XXXX}` and `\vs{1..16|text|emoji}` (U+FE00…U+FE0F). Expect 1,206 names (each
   symbol line that carries a value, 288, plus each variant line, 918, written `symbol.m1.m2`)
   under 334 symbols (46 of them, such as `paren`, have variants only).
5. **normalise(v)**: starts with `\` → `v`; matches `^[A-Za-z]{2}` → `"\" + v`; else (a letter,
   punctuation) `v` unchanged.
6. **names table** = `{key: normalise(v)}` for N, then the `[names]` overrides (step 9).
7. **resolve(key)**: if `key` is in S → that char; else split on `.`, take the longest prefix that
   is a symbol, the rest is the requested modifier set R; among the symbol's variants whose set ⊇ R
   (the plain value counts as the empty set) pick the one with the fewest modifiers, the first listed
   on ties (codex's `best_match_in`); strip trailing U+FE0E/U+FE0F; not one scalar → *unresolved*.
8. **chars table**: for each names-table entry (N order, then names added by overrides in key
   order) whose key resolves to `c`, set `chars[c]` unless already set (first wins); then each U
   entry, in source order and with its value as written, overwrites `chars[c]`; then the
   `[chars]` overrides. A *conflict* is a set or overwrite that meets a different LaTeX string.
   Then **alnum**, for each assigned code point `c` in U+1D400–U+1D7FF still unset and not deleted by
   an override, in order: `style` = the words of `unicodedata.name(c)` after `MATHEMATICAL ` among
   BOLD ITALIC SCRIPT FRAKTUR DOUBLE-STRUCK SANS-SERIF MONOSPACE; `b` = NFKC of `c`; `x` = `b` if ASCII
   alphanumeric, else `chars[b]` (unset: skip). BOLD → `\mathbf{x}` (non-ASCII `b`: `\boldsymbol{x}`),
   ITALIC `\mathit`, BOLD ITALIC `\boldsymbol`, SCRIPT `\mathcal`, FRAKTUR `\mathfrak`, DOUBLE-STRUCK
   `\mathbb`, SANS-SERIF (ITALIC) `\mathsf`, MONOSPACE `\mathtt`, BOLD SCRIPT / BOLD FRAKTUR /
   SANS-SERIF BOLD (ITALIC) → `\boldsymbol{\mathcal{x}}` / `…{\mathfrak{x}}` / `…{\mathsf{x}}`;
   SCRIPT, BOLD SCRIPT and DOUBLE-STRUCK only for ASCII capitals (amssymb has no others).
9. Overrides: `scripts/unicode-latex-overrides.toml` (hand-written, T51): `[names]` and `[chars]`
   (strings; a value replaces, `""` deletes) and `[packages]` (`"\\coloneqq" = "mathtools"`: command →
   the package defining it beyond amsmath+amssymb); after step 8 every entry whose `tex` contains such
   a command (not followed by a letter) gets that `package` (two packages in one value abort).
   Required initial content (pdflatex-verified): `[names]` `paragraph = "\\P"`, `section = "\\S"`,
   `thin = "\\,"`, `med = "\\:"`, `thick = "\\;"`, `AA = "\\mathbb{A}"`, `EE = "\\mathbb{E}"` (tylax:
   `forall`, `exists`); `[chars]` `"U+2605" = "\\bigstar"`, `"U+27E6" = "\\llbracket"`, `"U+27E7" =
   "\\rrbracket"`, `"U+03BF" = "o"`; `[packages]` mathtools: `\coloneqq` `\Coloneqq` `\eqqcolon`;
   stmaryrd: `\llbracket` `\rrbracket` `\mapsfrom` `\Mapsto` `\bigsqcap`; esint: `\oiint`; mathdots:
   `\iddots`; gensymb: `\degree`; eurosym: `\euro`. Overrides act only here: the committed file is
   final (math.md §3.3's "hand overrides consulted first" are these).
10. Report on stderr: the counts, every conflict and every unresolved key. With an **empty**
    overrides file the expected report is: names 532, chars 1,292 (405 from N and U, 887 alnum),
    conflicts 17, unresolved 87 (54 undotted keys such as `Pr`, `arccos`; 33 dotted keys codex
    0.3.0 no longer has, such as `angle.l`, `circle.plus`). `--check` regenerates in memory and
    exits 1 if the committed file differs (CI, §5.5).

Output, UTF-8, LF, no trailing spaces, sorted (`[names]` by key in code-point order, `[chars]`
by code point), TOML basic strings with `\\`, `\"` and `\uXXXX` for U+0000–U+001F/U+007F:

```toml
# Generated by scripts/gen-unicode-latex.py; do not edit. Change scripts/unicode-latex-overrides.toml.
# Derived from tylax 0.3.8 (Apache-2.0, https://github.com/scipenai/tylax): TYPST_TO_TEX in
# src/data/maps.rs and UNICODE_TO_LATEX in src/core/typst2latex/utils.rs, modified by writer
# (normalised, resolved through codex 0.3.0, merged, overridden). License: vendor/crates/tylax/LICENSE.

[source]
tylax = "0.3.8"
codex = "0.3.0"
typst-syntax = "0.15.1"

[names]
"!=" = { tex = "\\neq" }
":=" = { tex = "\\coloneqq", package = "mathtools" }

[chars]
"U+2192" = { char = "→", tex = "\\rightarrow", from = "chars" }
"U+1D400" = { char = "𝐀", tex = "\\mathbf{A}", from = "alnum" }
```

Keys in the order `char`, `tex`, `package` (only when set), `from`; `from` is `"names:<key>"`,
`"chars"`, `"override"` or `"alnum"`. The loader fills math.md §3.3's `Sym { tex, package }` and
ignores `char`/`from`. Acceptance (T51 test): the key's code point equals `char`; with the required
overrides U+00A7 → `\S`, U+00B6 → `\P`, U+03B1 → `\alpha`, U+03B5 → `\varepsilon`, U+2192 →
`\rightarrow`, U+2605 → `\bigstar`, U+211D → `\mathbb{R}`, U+1D400 → `\mathbf{A}`, U+1D538 and
`AA` → `\mathbb{A}`, U+2254 and `:=` → `\coloneqq` + `mathtools`; with `pdflatex` installed (else
`skipping`) every distinct `tex`, as `$x <tex> y$` under `amsmath`, `amssymb` and its `package`,
compiles (33 values fail with an empty overrides file, 23 with the required ones, e.g. `\eq`, `\lt`,
`\argmax`, `\napprox`: T51 overrides them). tylax is not a Cargo dependency, normal or dev (it pins
typst-syntax 0.14).

## 4. writer's own asset trees — owners per PLAN §3.2

| path under `assets/` | owner | content |
|---|---|---|
| `writer/{live-reload.js, pages.js, math.js}` | T22, T24, T1A | client scripts (live-reload.md, math.md) |
| `themes/default/{theme.toml, templates/**}` | T15 → T19; `styles/**`, `README.md`: T19 | the built-in HTML theme (html-output.md) |
| `typst/writer-doc/**` | T31 (`cells.typ`: T53, additive) | the `@writer/doc` package (typst-dialect.md) |
| `docx/{styles.xml, numbering.xml, settings.xml}` | T04 | DOCX defaults (docx-output.md) |
| `latex/writer-template.tex` | T61 | sample LaTeX template (latex-output.md) |
| `math/unicode-latex.toml` | T51 | §3.7 (generated) |
| `l10n/<lang>[-<REGION>].toml` | T01 (creates `en.toml`, with `src/resolve/l10n.rs`; html-output.md Deviations) | writer-only UI strings that typst's translations lack: `abstract`, `note`, `tip`, `important`, `warning`, `caution`; flat `key = "string"`; lookup `<lang>-<REGION>`, then `<lang>`, then `en` (references.md §4.5) |
| `scaffold/**` | T72 | `writer init` files (dotfiles included) |
| `licenses/{README.md, katex-fonts-OFL.txt, two-face.md, two-face-0.4.md, hayagriva-styles.md}` | T00 | §3.2, §3.4, §3.6 |
| `licenses/inspired-github.txt` | T113 | §3.6 (`typst/writer-doc/writer.tmTheme`'s notice) |
| `vendor/**` | T00 (`scripts/vendor.sh` only) | §1–§2 |

Supplement words typst has (`figure`, `table`, `equation`, `heading`, `raw`, `bibliography`, `outline`,
`footnote`, `page`) come from `typst::text::localized_str` (the compiler's exact words), never `l10n/`.

## 5. Embedding (`src/vendor.rs`, `build.rs`) — T00

### 5.1 The embed and its API
```rust
#[derive(rust_embed::Embed)]
#[folder = "assets/"]
#[include = "vendor/**/*"]   #[include = "licenses/**/*"] #[include = "writer/**/*"]
#[include = "themes/**/*"]   #[include = "typst/**/*"]    #[include = "docx/**/*"]
#[include = "latex/**/*"]    #[include = "math/**/*"]     #[include = "l10n/**/*"]
#[include = "scaffold/**/*"]
#[exclude = "**/*.map"]      #[exclude = "**/.DS_Store"]  #[exclude = "**/._*"]
#[exclude = "**/Thumbs.db"]  #[exclude = "**/*.swp"]      #[exclude = "**/*~"]
pub struct Assets;

pub fn get(path: &str) -> Option<std::borrow::Cow<'static, [u8]>>;  // lifted from presenter verbatim
pub fn get_str(path: &str) -> crate::error::Result<String>;         // UTF-8 or Error::Other
pub fn list(prefix: &str) -> Vec<String>;                            // sorted, plain string prefix
/// Debug: `Some(<CARGO_MANIFEST_DIR>/assets)` (serve watches the theme/package dirs); release: `None`.
pub fn disk_dir() -> Option<&'static std::path::Path>;
/// `Some("vendor/typst-packages/<namespace>/<name>/<version>/")` iff that dir's `typst.toml` is embedded.
pub fn typst_package_dir(namespace: &str, name: &str, version: &str) -> Option<String>;
/// The embedded notice files, §8.1 order.
pub fn license_paths() -> Vec<String>;
/// The text `writer --licenses` prints (§8.2).
pub fn licenses() -> String;

pub const KATEX_VERSION: &str = "0.19.1";
pub const MORPHDOM_VERSION: &str = "2.7.8";
/// `@preview/mitex` version: the embedded package and every emitted `#import "@preview/mitex:…"`.
pub const MITEX_VERSION: &str = "0.2.7";
```
`vendor::Assets` is the crate's only `rust_embed::Embed` derive: `typst::package` reads
`typst/writer-doc/` and the mitex tree through `get`, `list` and `typst_package_dir`, and
`typst::MITEX_VERSION` (typst-dialect.md §1) is `pub use crate::vendor::MITEX_VERSION;`, never a second
literal. Path rules (lifted with presenter's three `normalize` unit tests): `/` and `\` separate
segments, empty and `.` segments are dropped, `..` pops a segment, an empty path or one climbing above
`assets/` is `None`; the final lookup is exact and case-sensitive in debug **and** release builds
(debug builds read the disk, then check the key against a kept `Assets::iter()` listing, which `list`
reports; `get` takes the listing again only when it and the disk disagree about the key, so it sees
files added or removed while the process runs, and no other lookup walks `assets/`).

### 5.2 Debug from disk, release embedded
`rust-embed = { version = "8.13.0", features = ["include-exclude"] }` reads `assets/` from disk in
debug builds (editing `assets/themes/default/*` or `assets/typst/writer-doc/*` under `cargo run --
serve` live-reloads) and embeds in release builds. `build.rs` (lifted, env var `WRITER_GIT_SHA`)
prints `cargo::rerun-if-changed=assets` when `CARGO_CFG_DEBUG_ASSERTIONS` is unset, so added or
removed files re-embed.

### 5.3 Typst packages served from the embed (consumed by T03, T31, T72)
The World answers `World::source` (the package's `.typ` files) and `World::file` (`typst.toml`,
`mitex.wasm`, any other file) for `VirtualRoot::Package(spec)` with namespace `preview` from
`vendor::typst_package_dir("preview", name, version)` + the file's vpath (typst-eval reads the manifest
through `file`, every imported module through `source`), with no network and regardless of `[pdf]
allow_packages`; other `@preview` packages follow typst-dialect.md's downloader rules. `@writer/doc` is
served from `typst/writer-doc/` (T31). `typst::package::eject` (T31; `writer eject typst-package DIR`,
wired by T72) writes `DIR/preview/mitex/0.2.7/<p>` for every `p` in
`list("vendor/typst-packages/preview/mitex/0.2.7/")` with that prefix stripped (11 files).

### 5.4 `tests/vendor_smoke.rs` (T00; runs in debug and, in CI, `release-test`)
1. `list("vendor/")` equals the §2 list plus `vendor/VERSIONS.toml`, exactly.
2. VERSIONS.toml parses (`toml`), has the §1 packages in order with every field, and its
   versions equal `KATEX_VERSION`, `MORPHDOM_VERSION`, `MITEX_VERSION`; its `typst-assets`
   version equals the `typst-assets` version in `Cargo.lock` (the NOTICE matches what is linked);
   `Cargo.lock` holds exactly two `two-face` packages, 0.4.5 and 0.5.2+bat-0.26.1 (§3.2).
3. `katex.min.js` contains `version:"<KATEX_VERSION>"`; `katex.min.css` contains
   `url(fonts/KaTeX_<face>.woff2)` for all 20 faces; every `.woff2` starts with `wOF2`.
4. `morphdom-umd.min.js` contains `global.morphdom=factory()`.
5. mitex: `typst.toml` has `name = "mitex"`, `version = MITEX_VERSION`, `entrypoint = "lib.typ"`;
   `mitex.wasm` starts with `\0asm`; `typst_package_dir`: `Some` for mitex 0.2.7, `None` for cetz 0.4.0.
6. `licenses/two-face.md == two_face::acknowledgement::listing().to_md()`, `licenses/two-face-0.4.md
   == two_face_04::acknowledgement::listing().to_md()` and `licenses/hayagriva-styles.md` equals
   its generator (§3.4); with `WRITER_BLESS=1` the test rewrites the three files instead of failing.
7. `license_paths()` equals the §8.1 list; `licenses()` contains `==> <path> <==` for each.
8. No path from `list("")` has a junk name (§5.1 excludes); CI plants `.DS_Store`, `._x`,
   `Thumbs.db`, `x.swp`, `x~` under `vendor/`, `themes/default/` and `writer/` before testing.
9. No `Cargo.toml` dependency table names `image`, `resvg`, `usvg`, `svg2pdf`, `tylax`, `lol_html`,
   `grass` (§7.2).
10. No file under `src/` other than `src/vendor.rs` contains `rust_embed` (§5.1).

### 5.5 Repository plumbing (T00)
- `.gitattributes`: `* text=auto eol=lf`; `assets/vendor/** -text -whitespace linguist-vendored` (stored byte
  for byte, as downloaded); `*.woff2 binary`; `*.wasm binary`;
  `assets/licenses/two-face*.md -text -whitespace linguist-generated`;
  `assets/licenses/hayagriva-styles.md -whitespace linguist-generated`;
  `assets/math/unicode-latex.toml linguist-generated`.

> **Contract change (coordinator, 2026-10-25):** preserve the two-face listings with `-text`.
> Their generated bytes include CRLF; newline normalization would violate §5.4's exact-byte
> check after checkout. This adopts T00's documented correction.
> Vendored payloads and generated notices also use `-whitespace`: upstream
> trailing spaces, CRLF, and final blank lines must survive byte for byte rather
> than being edited to satisfy Git's whitespace diagnostics.

- CI job `vendor-drift` (ubuntu): a venv with fontTools 4.69.1 and brotli 1.2.1 (T113, §1.1), then
  `PYTHON=<venv>/bin/python scripts/vendor.sh`, then `python3 -I scripts/gen-unicode-latex.py
  --check` when that script exists, then `git diff --exit-code` and an empty `git status --porcelain`.
- `scripts/vendor.sh` (lift presenter's structure; bash, curl, tar, awk, `sha256sum` or `shasum -a
  256`): pins at the top (`*_VERSION`, `*_URL`, `*_SHA256`, `PINNED_DATE="2026-10-25"`), `fetch`
  (download + verify + extract npm `package/`, crate `<name>-<version>/`, typst package root),
  `copy` (explicit list, fails on a missing file), `copy_found` (mitex whole tree), `build_ncm` (§1.1;
  `fetch_file`, single raw file + verify, went with Latin Modern Math in T113), staging dir, swap into
  `assets/vendor/` only after every step succeeded. Rerunning produces no diff. Sourced rather than run,
  it defines its steps without running `main` (§9's offline check).

## 6. Size budget — T00 measures, T32/T75 re-measure

| item | size | when it ships |
|---|---|---|
| typst embedding (typst + kit + pdf/svg/render/html + typst-assets fonts), R1 | 47,355,536 B (45.2 MiB; fonts +9,773,744 B as typst-kit linked them, about 3.1 MiB less deflated, §3.1; incl. typst's two-face 0.4.5 syntaxes, 920,515 B) | always |
| two-face 0.5.2 syntaxes + themes | ≈ +1.0 MiB (measured +1,073,456 B with syntect's dumps also linked) | always |
| `assets/vendor/**` | 1,792,259 B (T113; 1,425,604 B before) | always (embedded) |
| `assets/licenses/**` | ≈ 385 KB (two-face.md 200,481 B, two-face-0.4.md 143,398 B) | always |
| **whole release binary** (`dist` profile, fat LTO) | 48.7–60.8 MiB per target (dry run 43445630875, 2026-11-13, Rust 1.100.0, fonts deflated; v0.1.1 built 51.9–63.9 MiB; thin LTO on 2026-11-04 built 54.9–65.8 MiB); x86_64 Windows is 63,788,544 B, 3,320,320 B under the ceiling (v0.1.1: 67,048,960 B, 59,904 B under); **ceiling 64 MiB** (67,108,864 B) | T75 fails a release build above it |

Standalone HTML additions from vendored files (html-output.md owns the base budget, ≈ 45–60 KB;
rows add up, e.g. LaTeX and typst equations under the defaults get the first two):

| `Emitted.math` (§2.1) | added vendored bytes |
|---|---|
| `katex` | 644,746 B: `katex.min.js` 273,081 + `katex.min.css` 24,793 + 20 woff2 as data URIs 346,872 |
| `mathml` or `typst_mathml`, `mathml_font = "embed"` | 1,014,127 B (New Computer Modern Math data URI, T113; Latin Modern Math's was 517,639 B) + the `math` font rule |
| `mathml` or `typst_mathml`, `mathml_font = "system"` | 0 (the font rule only) |
| `image` | 0 (2.6–12.7 KB SVG per equation, R4) |

PDF sizes (fonts subset by typst-pdf): 1 page ≈ 31 KB, 25 pages ≈ 256 KB (R1); the one-page
mitex probe document of §10 (three LaTeX equations, two figures, a table) 23,044 B.

**`docs/dev/build-times.md`** (owner T00; T32 and T75 append rows): `date | commit | machine | rustc |
measurement | value`. T00 records cold `cargo build --release --locked` (wall, CPU, crate count), cold
`cargo build`, cold `cargo test --no-run`, release rebuild after touching `src/lib.rs`, the skeleton's
binary size and the byte total of `list("")` (reference: 58 s, 295 crates, 45.2 MiB, R1, typst alone);
T32 appends the binary size once the PDF pipeline links the compiler, T75 the size per release target.

## 7. Recorded decisions

### 7.1 ZIP (DOCX)
`zip = { version = "=9.0.5", default-features = false, features = ["deflate"] }` (`deflate` = zopfli +
flate2/zlib-rs, pure Rust). The exact pin keeps DOCX bytes stable; 9.1.0 (2026-10-24) is not taken
without a deliberate upgrade. Entry rules (fixed `DateTime`, `[Content_Types].xml` first) are
docx-output.md's.

### 7.2 No raster/vector crates of writer's own
writer names none of `image`, `resvg`, `usvg`, `svg2pdf` in `Cargo.toml` (test §5.4 #9). SVG, GIF and
WebP figures become PNG (DOCX) or PDF (LaTeX), and equations SVG/PNG, through `typst::render` (T03)
with the embedded fonts. `image` 0.25 is linked transitively by typst-library; that is allowed.

### 7.3 `Cargo.toml` (T00 writes it complete; any later change is a contract change)
`[package]`: `name = "writer"`, `version = "0.1.0"`, `edition = "2024"`, `rust-version = "1.96"`
(math-core), `license = "MIT"`, `repository = "https://github.com/JBlaschke/writer_rs"`, `publish =
false`; `[lib] name = "writer"`, `[[bin]] name = "writer"`. Requirements are written verbatim as below;
`=` marks crates whose output feeds snapshots or must match typst; every other requirement is a caret
minimum at the verified version. `Cargo.lock` is committed and CI builds with `--locked`.

| crate | requirement | features (`df` = `default-features = false`) | for |
|---|---|---|---|
| anyhow / thiserror | `1.0.104` / `2.0.21` | | binary top level / `error.rs` (T01) |
| clap | `4.6.7` | `derive`, `wrap_help` | CLI (T16) |
| serde / serde_json | `1.0.229` / `1.0.154` | `derive` / `preserve_order` | everywhere / IR JSON, `dump` |
| toml | `1.1.8` | | config, VERSIONS.toml, l10n, unicode-latex.toml |
| serde_norway | `0.9.42` | | front matter (T10) |
| comrak | `=0.57.0` | df, `attributes` | Markdown (T11, T12) |
| minijinja | `2.24.0` | `loader`, `json`, `loop_controls`, `custom_syntax` | themes (T15), LaTeX templates (T61) |
| rust-embed | `8.13.0` | `include-exclude` | §5 |
| notify | `8.2` | | watcher (T20) |
| tokio / axum / tokio-stream | `1.54.1` / `0.8.9` / `0.1.19` | `rt-multi-thread`, `macros`, `sync`, `signal`, `time`, `fs` / — / `sync` | serve (T21), SSE |
| tracing / tracing-subscriber | `0.1.44` / `0.3.23` | — / `env-filter` | logging |
| base64 / blake3 / mime_guess | `0.23.1` / `1.8.7` / `2.0.5` | | data URIs / asset ids / assets |
| html-escape | `0.2.15` | | lifted HTML code (0.3.0 not taken) |
| regex / walkdir / open | `1.13.1` / `2.5.0` / `5.4.5` | | — / eject, init, theme listing / `serve --open` |
| sha1_smol | `1.0.1` | | `resolve::anchor` (references.md §1.4) |
| time | `0.3.55` | `parsing`, `formatting` | `[pdf] timestamp` (RFC 3339, `SOURCE_DATE_EPOCH`) |
| scraper | `=0.29.0` | df | notebook HTML tables (T18) |
| anstyle / anstyle-parse | `=1.0.14` / `=1.0.0` | | notebook ANSI style types / parser (T18, notebook-mapping.md §5) |
| caseless | `0.2.2` | | footnote names folded as comrak folds them (T18, notebook-mapping.md §2.4) |
| syntect / two-face | `=5.3.0` / `=0.5.2` | df, `default-fancy` / df, `syntect-fancy` | highlighting (T13, T40, T60) |
| hayagriva | `=0.10.1` | (defaults: `biblatex`, `archive`) | citations (T70); must equal typst's |
| math-core / mitex / codex | `=0.9.0` / `=0.2.4` / `=0.3.0` | | LaTeX→MathML (T1A, T42) / emitter pre-flight (T30) and `check` (T33), math.md §6 / typst→LaTeX (T51) |
| typst, typst-syntax, typst-layout, typst-pdf, typst-svg, typst-render, typst-html | `=0.15.1` each | | compiler (T03, T32, T50) |
| typst-kit | `=0.15.1` | df, `scan-fonts`, `system-packages`, `universe-packages` (not `embedded-fonts`, §3.1) | World (T03) |
| zip / quick-xml | `=9.0.5` / `0.42.0` | df, `deflate` / — | DOCX (T04; quick-xml also T43) |
| imagesize | `0.15.0` | | image sizes (T41) |
| ureq | `3.5.0` | (defaults: `rustls`, `gzip`) | writer's `Downloader` (T03) |
| flate2 | `1.1.10` | | inflates the embedded fonts (§3.1) |

`[build-dependencies]`: `flate2 = "1.1.10"`, `typst-assets = { version = "=0.15.1", features =
["fonts"] }` (`build.rs` deflates the fonts, §3.1; the version typst links).
`[dev-dependencies]`: `insta = { version = "1.49.0", features = ["json", "filters", "redactions"] }`,
`assert_cmd = "2.2.2"`, `predicates = "3.1.4"`, `tempfile = "3.27.0"`, `docx-rs = { version =
"=0.4.22", default-features = false }` (read-back helper `tests/common/docx.rs`, T04; used by T40–T43,
docx-output.md §7.2), `two-face-04 = { package = "two-face", version
= "=0.4.5", default-features = false, features = ["syntect-fancy"] }` (§3.2; equals typst-library's),
`typst-assets` as under `[build-dependencies]` (the fonts the inflated copies must equal).
`[features]`: `browser-tests = []` (T25). Profiles: `[profile.dev.package."*"] opt-level = 2`;
`[profile.release]` `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`;
`[profile.dist]` `inherits = "release"`, `lto = "fat"` (the archived executable, §6).
`clippy.toml`: presenter's `too-many-arguments-threshold = 8` plus §3.3's `disallowed-methods`.

> **Contract change (release size, 2026-11-13):** typst-kit drops `embedded-fonts`, `flate2` joins
> the dependencies, and `[build-dependencies]` and the `typst-assets` dev dependency are new:
> `build.rs` stores typst-assets' fonts deflated (§3.1), about 3.1 MiB less on every target. The
> x86_64 Windows executable had been 59,904 B under §6's ceiling (v0.1.1, Rust 1.100.0).

Not dependencies (decided): `comemo`, `ecow` (use `typst::comemo`, `typst::ecow`; a direct `ecow` would
add 0.3.1 next to typst's 0.2.6), `typst-library`, `typst-assets` at run time (re-exported by typst;
only `build.rs` and the tests use it), `tylax`, `katex`/`katex-rs`, `pulldown-latex`, `ansi-to-html`,
`cansi`, `lol_html`, `grass`, `codemap` (R8: dropped with SCSS, T79), `chrono` (typst-kit `datetime`
off), `similar`, `sha1` (references.md uses `sha1_smol`). Majors left behind on purpose: minijinja
3.0.3 (T79), notify 9.0.0-rc.6, html-escape 0.3.0, zip 9.1.0.

## 8. Third-party notices: `--licenses` and release archives — T00, T16, T75

### 8.1 The notice set
`vendor::license_paths()` = every embedded path under `licenses/`, plus `vendor/VERSIONS.toml`,
plus every embedded path under `vendor/` whose lowercase file name contains `licen`, `notice` or
`copying`, or starts with `manifest-` or `readme-`; byte-order sorted. Today (15 paths):
`licenses/README.md`, `licenses/hayagriva-styles.md`, `licenses/inspired-github.txt`,
`licenses/katex-fonts-OFL.txt`,
`licenses/two-face-0.4.md`, `licenses/two-face.md`, `vendor/VERSIONS.toml`,
`vendor/crates/tylax/LICENSE`, `vendor/crates/typst-assets/{LICENSE,NOTICE}`, `vendor/katex/LICENSE`,
`vendor/morphdom/LICENSE`,
`vendor/new-computer-modern-math/{GUST-FONT-LICENSE,README-New-Computer-Modern-Math}.txt`,
`vendor/typst-packages/preview/mitex/0.2.7/LICENSE` (vendor_smoke pins it). T113 added
`licenses/inspired-github.txt` (§3.6) and replaced Latin Modern Math's three notices with New
Computer Modern Math's two.

### 8.2 `writer --licenses` (T00 writes `licenses()`, T16 wires the flag)
A top-level flag like `--version`: prints `vendor::licenses()` to stdout and exits 0. The text
(deterministic, ≈ 500 KB) is two fixed header lines, a blank line, then one block per §8.1 path
(the file's bytes, a final `\n` added if missing, then one blank line):

```text
writer <CARGO_PKG_VERSION>: third-party notices for the files and data embedded in this binary.
Licenses of the linked Rust crates: THIRD-PARTY-LICENSES/ in the release archive, or each crate's source on crates.io.

==> licenses/README.md <==
<bytes of assets/licenses/README.md>
…
```

### 8.3 Release archive layout (T75, lifting presenter's "third-party licenses" step)
```
writer-v<version>-<target>/THIRD-PARTY-LICENSES/
├── EMBEDDED.txt     output of the archived binary's `writer --licenses`
├── assets/<path>    a copy of every §8.1 file at its assets/ path
├── crates.txt       "<name> <version>: <license> (<crates.io URL or path>)" per linked crate, sorted
└── crates/<name>-<version>/   LICENSE*, COPYING*, NOTICE*, UNLICENSE* of each linked crate
```
"Linked" = `cargo tree -e normal,no-proc-macro --target <target>`. Join that target's
uncolored package identities to metadata exactly. Registry notices are searched
recursively; workspace/path crates use root notices plus explicit license_file,
without sweeping build/test/embedded-asset trees. Copy actual notices byte-exact.

If no notices exist, generated `LICENSE-MIT` is permitted only when the parsed
Cargo expression can be satisfied by plain MIT alone. OR and Cargo's legacy
`/` allow a choice; AND preserves all obligations. Thus `Apache-2.0/MIT`
qualifies but `MIT AND Apache-2.0` does not. SPDX grouping/precedence and
case-sensitive operators apply; canonical MIT identity is case-insensitive.
WITH-qualified terms, MIT-0, LicenseRef/DocumentRef, substrings, exception tokens,
ANSI and malformed syntax cannot stand in for plain MIT. This is syntax/choice
evaluation, not a complete SPDX identifier/exception registry validator. Preserve
the declared expression in crates.txt and invent no copyright owner or non-MIT
license. Sources: [Cargo legacy convention](https://doc.rust-lang.org/stable/style-guide/cargo.html#metadata-conventions),
[Cargo operators](https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields)
and [SPDX syntax/case/precedence](https://spdx.github.io/spdx-spec/v2.3.1/SPDX-license-expressions/).

**Reviewed immutable source-copy exceptions:** only the exact 21 package/version
records in [release notice sources](../dev/release-notice-sources.json) may copy
the following additional reviewed notices when published source notices are absent:

- mitex, mitex-glob, mitex-lexer, mitex-parser, mitex-spec and mitex-spec-gen 0.2.4:
  existing embedded mitex package LICENSE, verified identical to their pinned
  workspace root LICENSE; no upstream NOTICE exists.
- roman-numerals-rs 3.1.0: exact upstream `LICENCE.rst`, retaining both declared
  0BSD/CC0 alternatives and attribution.
- typst, typst-eval, typst-html, typst-kit, typst-layout, typst-library, typst-pdf,
  typst-realize, typst-render, typst-svg, typst-syntax, typst-timing and typst-utils
  0.15.1: existing embedded typst-assets LICENSE (verified identical) plus exact
  upstream Typst NOTICE. The typst-assets NOTICE is a different file and is not
  a replacement for this NOTICE.
- selectors 0.41.0: exact official versioned MPL 2.0 full text, its verbatim
  published source header and source provenance. No upstream root LICENSE is
  invented. Its normal crates.txt URL field must contain the pinned complete
  source archive URL `https://static.crates.io/crates/selectors/selectors-0.41.0.crate`;
  a landing-page-only attribution is insufficient.

One shared guard requires exact package source/repository/license declarations
and absent license_file, unique Cargo.lock identity and reviewed checksum,
proof of the crate source, and exact clean revision/package path in its VCS
record. A crate vendored under the repository's root `vendor/` (a direct child
of the directory that the workspace's `.cargo/config.toml` substitutes for
crates.io) must give the reviewed checksum in `.cargo-checksum.json`, hold
exactly the listed files with their listed SHA-256, and have the reviewed
SHA-256 of that file table. Cargo's record alone proves nothing, since Cargo
builds a copy edited together with it, and the guard runs for such a crate
even if its copy holds a notice. A registry source needs the actual cached
archive SHA-256 and one regular archive VCS record identical to extracted
source bytes. Each reused
notice must match its reviewed runtime SHA-256. Release-only copies live under
`docs/release/notice-sources/<project-version>/`, canonically confined beneath
the helper checkout; metadata's workspace root still owns the lock, vendoring
configuration and crate source guards.
They remain outside embedded assets, with `-text -whitespace` preserving their
exact legal bytes. There is no runtime notice download or broad non-MIT
generation. Each linked crate retains its own declared expression/attribution;
unlinked pin records add no rows. Other missing notices or evidence fail.

The step also fails when a linked crate is absent or ambiguous in metadata,
when embedded copies/stdout differ, or when the binary exceeds the §6 ceiling.
`docs/dev/release.md` (T75) describes archive validation and evidence boundaries.

## 9. Upgrade procedure
Each upgrade ends with `cargo test`, `cargo test --profile release-test` and a contract-change update of this spec.
1. **KaTeX / morphdom:** check npm `dist-tags.latest`; edit version, URL, SHA-256 (cross-check
   `dist.integrity`) and `PINNED_DATE` in `vendor.sh`; run it; review `git diff`; update
   `KATEX_VERSION`/`MORPHDOM_VERSION`, §1–§2, §10; KaTeX: diff the CSS class names (0.16 → 0.18
   renamed them, R4 §4.1), the font list and the fonts' license; run the browser tests.
2. **mitex package:** read `https://packages.typst.org/preview/index.json` (`name == "mitex"`);
   download, list and hash the tarball; update the pin, `MITEX_VERSION`, §2 and the vendor_smoke
   list; compile the T03 mitex test and T33's corpus; check for a newer `mitex` crate (§10).
3. **New Computer Modern Math:** follows the `typst-assets` pin (step 4). When the crate's
   `NewCMMath-Book.otf` changes, update `NCM_OTF_SHA256`, `NCM_VERSION` (its `head.fontRevision`)
   and `NCM_DATE`, run `vendor.sh` with the pinned fontTools and brotli and a new `NCM_MODIFIED`
   if wanted, and pin the new `NCM_WOFF2_SHA256`; check the GUST section of the NOTICE. A new
   encoder version is also a new `NCM_WOFF2_SHA256`. **Offline check** of the build step: source
   `vendor.sh` (it then runs nothing), point `build_ncm` at the crate as `cargo vendor` keeps
   it (`vendor/typst-assets`, linked as `${WORK}/typst-assets/typst-assets-<version>`) and compare
   its three files and `write_versions`' output with the committed ones (T113 did, 2026-11-27:
   identical).
4. **typst family:** bump all seven crates and typst-kit together, then hayagriva and codex to the
   versions the new typst-library requires; re-inventory `typst-assets` (`src/lib.rs` `fonts()`,
   `files/`, `NOTICE`) into §3.1; update its pin in vendor.sh; move `two-face-04` to the two-face
   version the new typst-library resolves (§3.2, §5.4 #2); rerun the bless tests; re-measure §6.
5. **two-face / hayagriva:** bump, `WRITER_BLESS=1 cargo test --test vendor_smoke`, review the diffs.
6. **tylax / codex / typst-syntax:** update the generator's pins; run it with an empty overrides
   file, compare with §3.7 step 10, then with the overrides; update the counts here and in the script.

## 10. Verified facts (2026-10-25)
- npm: `katex` latest 0.19.1 (2026-10-23), `morphdom` latest 2.7.8 (2026-01-14). `otfinfo -i` on the
  20 KaTeX `.ttf` (the woff2s' build): `http://scripts.sil.org/OFL`, §3.6's copyright lines and RFNs.
- Universe lists mitex 0.1.0 … 0.2.7; 0.2.7 (2026-04-07) has no `compiler` bound and 11 files. Probe
  (`mitex_probe.rs`, typst 0.15.1, in-memory World serving the package's 7 code files `typst.toml`,
  `lib.typ`, `mitex.typ`, `mitex.wasm`, `specs/{mod,prelude}.typ`, `specs/latex/standard.typ`):
  `#mi`/`#mitex` (fractions, roots, `pmatrix`, `aligned`, `\mathbb`, `\operatorname`) compile cold in
  15–20 ms (three runs), 38 µs unchanged, 0.7 ms after one edit; `\undefinedmacro` fails with "plugin
  errored with: error: unknown command: \undefinedmacro" traced through `mitex-convert` → `mimath` →
  `mitex`; an unbalanced `\frac{a}{` compiles. The `mitex` crate is still 0.2.4 (2024-06-17), older
  than the WASM, so the pre-flight (T30's emitter, T33's `check`) can reject commands the package
  accepts (math.md §6).
- `cargo info`: every §7.3 version is current except the held majors (new since R6: zip 9.1.0, notify
  8.2.1). typst-library 0.15.1 depends on `codex 0.3.0`, `hayagriva 0.10.1`, `two-face 0.4.3+` (0.4.5:
  `cargo tree -i two-face@0.4.5`), `time 0.3.20+`, `toml 0.8`, `serde_yaml 0.9`, `image 0.25.5`;
  typst-pdf 0.15.1 on `codex 0.3.0`; typst-kit's `system-downloader` would pull ureq 2 + native-tls +
  OpenSSL (not enabled). §7.3 resolves with one copy each of two-face 0.4.5, anstyle-parse 1.0.0
  (also clap's) and caseless 0.2.2 (also comrak's).
- two-face 0.5.2: listing 200,481 B, 78 entries; 0.4.5: 143,398 B, 70 entries (its
  `acknowledgements_full.bin`, 10,250 B, differs from 0.5.2's 11,715 B). tex2typst and tylax are
  Apache-2.0; tylax ships no NOTICE. §3.7: prototype generators gave step 10's counts; pdflatex (TeX
  Live 2026) gave step 9's packages and the acceptance's failing counts.
- No vendored text file contains CR; `katex.min.js`, `morphdom/LICENSE`, `morphdom-umd.min.js` and
  mitex's `lib.typ`, `LICENSE`, `typst.toml`, `CHANGELOG.md` lack a final newline (kept byte for byte).

## Fixtures
No files under `tests/fixtures/` belong to this spec. `tests/vendor_smoke.rs` (T00) keeps its expected
lists as constants; CI plants the junk files of §5.4 #8. T03 owns a unit test in `src/typst/world.rs`
that compiles `#import "@preview/mitex:0.2.7": mi` + `#mi("\frac{a}{b}")` from the embedded store with
networking off; T51 owns §3.7's acceptance (`--check` in CI plus a Rust test over the committed table,
which also asserts its `[source]` codex and typst-syntax versions equal `Cargo.lock`'s); T33 owns the
LaTeX math corpus.

## Open points (a task may decide locally)
- T00: the exact Markdown shape of `hayagriva-styles.md` (fields fixed by §3.4); internal helper
  names in `vendor.sh`; whether `license_paths()` is cached.
- T51: the generator's internal structure; overrides and `[packages]` beyond the required ones.
- T75: the wording of `docs/dev/release.md` and of the step's log lines.

## Deviations from PLAN.md and the brief
- `--licenses` is not in the frozen `cli.md`. Closest workable rule: §8.2 defines it as a top-level
  flag next to `--version`; the coordinator adds one line to cli.md "Global flags" before T16 starts
  (`cargo install` users get no archive, and the OFL/GUST/W3C/CC BY-SA notices must be viewable with
  the binary; R6 already names `writer --licenses`).
- PLAN §3.2 does not list these paths; owners assigned here: `assets/licenses/**` → T00 (§4),
  `assets/l10n/**` → T01 (§4; with the l10n code, so T13 in wave 2 can use it, html-output.md Deviations),
  `scripts/gen-unicode-latex.py`, `scripts/unicode-latex-overrides.toml`
  → T51 (§3.7), `docs/dev/build-times.md` → T00 (§6; `docs/dev/` is otherwise T74's).
- "Unicode→LaTeX table from tylax": tylax's data is mostly name-keyed (532 names, 159 chars), so
  the file carries both a `[names]` and a `[chars]` table (§3.7).
- zip: the brief's 9.0.5 is kept as an exact pin because 9.1.0 appeared on 2026-10-24.
- KaTeX's fonts carry OFL-1.1 in their `name` tables although the npm package ships only an MIT
  `LICENSE` and PLAN §1 says "KaTeX 0.19.1 (MIT)"; writer records `MIT AND OFL-1.1` and ships the
  OFL notice in `licenses/katex-fonts-OFL.txt` (§3.6).
- `scripts/vendor.sh` also builds New Computer Modern Math's WOFF2 (GUST FL; for config.md's
  `mathml_font = "embed"`; Latin Modern Math 1.959 until T113) and fetches, `license-only`, the
  typst-assets 0.15.1 and tylax 0.3.8 crates for their LICENSE/NOTICE; PLAN §1 and T00 name only
  KaTeX, morphdom and mitex.
