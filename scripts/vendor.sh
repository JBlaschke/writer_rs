#!/usr/bin/env bash
# Re-download and trim the vendored assets (docs/spec/vendored-assets.md).
#
# Usage:
#   PYTHON=/path/to/python3 scripts/vendor.sh
# Run from anywhere; writes into <repo>/assets/vendor/.
#
# What it does:
#   1. downloads the pinned archives into a temporary directory,
#   2. verifies each download's SHA-256 against the value hard-coded below,
#   3. copies exactly the files listed in docs/spec/vendored-assets.md §2
#      (nothing else) into a staging directory, builds New Computer Modern
#      Math's WOFF2 from typst-assets' OTF (a local step, checked against its
#      pinned SHA-256 too), and writes VERSIONS.toml there,
#   4. only if every step succeeded, replaces assets/vendor/ with the staging
#      directory (a failure leaves the existing assets/vendor/ untouched).
#
# The output depends only on the pinned downloads and the pinned encoder, so
# rerunning produces no git diff.
# Requirements: bash, curl, tar, awk, sha256sum or shasum, and a Python 3 that
# imports fontTools 4.69.1 and brotli 1.2.1 (PYTHON, default python3; another
# encoder version may write other WOFF2 bytes, which the hash check rejects).
#
# Upgrading (vendored-assets.md §9): edit the versions, URLs, hashes and
# PINNED_DATE below, run the script, review `git diff`, then run the required
# tests from that procedure.

set -euo pipefail

KATEX_VERSION="0.19.1"
KATEX_URL="https://registry.npmjs.org/katex/-/katex-${KATEX_VERSION}.tgz"
KATEX_SHA256="24da5a599eb2fcede2e270b99a6ff48bca816beecc95feeb84e8cccbd1bb34fd"

MORPHDOM_VERSION="2.7.8"
MORPHDOM_URL="https://registry.npmjs.org/morphdom/-/morphdom-${MORPHDOM_VERSION}.tgz"
MORPHDOM_SHA256="06bfcd3edc6dcb0fcaa4e6f2aab28656830fd29816bfc96553c6d221bfab4bf3"

# New Computer Modern Math Book (R13 D28) is built from typst-assets' OTF, so
# it has no download of its own. The WOFF2 is the owner's 2026-11-27 build
# (fontTools 4.69.1, brotli 1.2.1); NCM_MODIFIED is that build's head.modified,
# which keeps a rebuild byte-identical.
NCM_VERSION="8.1"
NCM_OTF="files/fonts/NewCMMath-Book.otf"
NCM_OTF_SHA256="2ea09ebc9167b1e1a66f31390dc917f2d4004ecfca72d51b28010e4ad6becd95"
NCM_WOFF2_SHA256="48b4860d277f4cd4028bedc208811cb31322c3ed6fd4d38130c235a3ecd0d294"
NCM_MODIFIED="3878612137"
NCM_DATE="2026-11-27"
PYTHON="${PYTHON:-python3}"

MITEX_VERSION="0.2.7"
MITEX_URL="https://packages.typst.org/preview/mitex-${MITEX_VERSION}.tar.gz"
MITEX_SHA256="0159e214845e49cbdc332d9d572da112dae5ad248072e0a7680d38c8307c2e15"

TYPST_ASSETS_VERSION="0.15.1"
TYPST_ASSETS_URL="https://static.crates.io/crates/typst-assets/typst-assets-${TYPST_ASSETS_VERSION}.crate"
TYPST_ASSETS_SHA256="bcee505dac6702dd1c5e65aa2e94a6179d19ee09e2e5637d7313db91765dc4e0"

TYLAX_VERSION="0.3.8"
TYLAX_URL="https://static.crates.io/crates/tylax/tylax-${TYLAX_VERSION}.crate"
TYLAX_SHA256="145d65de1d49c044ae64c664edf034f4956c17dbddaa0cf2fad3afea85400672"

# Date the pins above were verified (NCM_DATE for New Computer Modern Math).
# Fixed (not "today") for idempotent reruns.
PINNED_DATE="2026-10-25"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEST="${ROOT}/assets/vendor"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/writer-vendor.XXXXXX")"
trap 'rm -rf "${WORK}"' EXIT
# Everything is assembled here first and moved to ${DEST} at the very end.
OUT="${WORK}/out"

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d' ' -f1
    else
        shasum -a 256 "$1" | cut -d' ' -f1
    fi
}

# fetch NAME URL SHA256: download, verify and extract into $WORK/NAME/.
# npm uses package/, crates use <name>-<version>/, and mitex has no top
# directory.
fetch() {
    local name="$1"
    local url="$2"
    local expected="$3"
    local tarball="${WORK}/${name}.tgz"
    echo "downloading ${url}" >&2
    curl --fail --silent --show-error --location --output "${tarball}" "${url}"
    local actual
    actual="$(sha256_of "${tarball}")"
    if [[ "${actual}" != "${expected}" ]]; then
        echo "error: SHA-256 mismatch for ${url}" >&2
        echo "  expected ${expected}" >&2
        echo "  actual   ${actual}" >&2
        exit 1
    fi
    mkdir -p "${WORK}/${name}"
    tar -xzf "${tarball}" -C "${WORK}/${name}"
}

# copy SRC_ROOT DEST_ROOT REL...: copy relative paths; fail if one is missing.
copy() {
    local src_root="$1"
    local dest_root="$2"
    shift 2
    local rel
    for rel in "$@"; do
        rel="${rel#./}"
        if [[ ! -f "${src_root}/${rel}" ]]; then
            echo "error: expected file missing from package: ${rel}" >&2
            exit 1
        fi
        mkdir -p "$(dirname "${dest_root}/${rel}")"
        cp "${src_root}/${rel}" "${dest_root}/${rel}"
        chmod 0644 "${dest_root}/${rel}"
    done
}

# copy_found SRC_ROOT DEST_ROOT FIND-ARGS...: run `find FIND-ARGS -type f`
# inside SRC_ROOT and copy every file it prints (paths stay relative).
# Fails if nothing matches.
copy_found() {
    local src_root="$1"
    local dest_root="$2"
    shift 2
    local found
    local rel
    found="$(cd "${src_root}" && find "$@" -type f | LC_ALL=C sort)"
    if [[ -z "${found}" ]]; then
        echo "error: no files match: find $*" >&2
        exit 1
    fi
    while IFS= read -r rel; do
        copy "${src_root}" "${dest_root}" "${rel}"
    done <<<"${found}"
}

vendor_katex() {
    local src="${WORK}/katex/package"
    local dest="${OUT}/katex"
    copy "${src}" "${dest}" LICENSE
    copy "${src}/dist" "${dest}" katex.min.js katex.min.css
    copy_found "${src}/dist" "${dest}" fonts -maxdepth 1 -name '*.woff2'
}

vendor_morphdom() {
    local src="${WORK}/morphdom/package"
    local dest="${OUT}/morphdom"
    copy "${src}" "${dest}" LICENSE
    copy "${src}/dist" "${dest}" morphdom-umd.min.js
}

# gust_license NOTICE: the GUST Font License (version 1.0, 22 June 2009) as
# typst-assets' NOTICE quotes it for New Computer Modern.
gust_license() {
    awk '
        /^% This is version 1\.0, dated 22 June 2009, of the GUST Font License\.$/ { on = 1 }
        on { print }
        on && /^% is part of all distributions of LaTeX version 2006\/05\/20 or later\.$/ { exit }
    ' "$1"
}

# build_ncm SRC DEST: New Computer Modern Math Book as WOFF2, with its licence
# and a README of provenance. SRC is the extracted typst-assets crate.
build_ncm() {
    local src="$1"
    local dest="$2"
    local otf="${src}/${NCM_OTF}"
    local woff2="${dest}/NewCMMath-Book.woff2"
    local actual
    actual="$(sha256_of "${otf}")"
    if [[ "${actual}" != "${NCM_OTF_SHA256}" ]]; then
        echo "error: SHA-256 mismatch for ${NCM_OTF}" >&2
        exit 1
    fi
    mkdir -p "${dest}"
    # Decompiling the name table and pinning head.modified reproduce the
    # owner's `TTFont(otf).flavor = "woff2"; save` build byte for byte.
    "${PYTHON}" -I - "${otf}" "${woff2}" "${NCM_MODIFIED}" <<'PY'
import sys
from fontTools.ttLib import TTFont
otf, woff2, modified = sys.argv[1], sys.argv[2], int(sys.argv[3])
font = TTFont(otf, recalcTimestamp=False)
font["name"]
font["head"].modified = modified
font.flavor = "woff2"
font.save(woff2)
PY
    actual="$(sha256_of "${woff2}")"
    if [[ "${actual}" != "${NCM_WOFF2_SHA256}" ]]; then
        echo "error: SHA-256 mismatch for the built NewCMMath-Book.woff2" >&2
        echo "  expected ${NCM_WOFF2_SHA256}" >&2
        echo "  actual   ${actual} (fontTools 4.69.1 and brotli 1.2.1?)" >&2
        exit 1
    fi
    chmod 0644 "${woff2}"
    gust_license "${src}/NOTICE" >"${dest}/GUST-FONT-LICENSE.txt"
    if [[ "$(wc -l <"${dest}/GUST-FONT-LICENSE.txt")" -ne 28 ]]; then
        echo "error: typst-assets' NOTICE has no complete GUST section" >&2
        exit 1
    fi
    chmod 0644 "${dest}/GUST-FONT-LICENSE.txt"
    cat >"${dest}/README-New-Computer-Modern-Math.txt" <<EOF
New Computer Modern Math Book ${NCM_VERSION}
(C) 2019-2026 Antonis Tsolomitis, under the GUST Font License
(GUST-FONT-LICENSE.txt here: version 1.0 of 22 June 2009, as quoted in the
NOTICE of typst-assets ${TYPST_ASSETS_VERSION}).

NewCMMath-Book.woff2 is the math font writer embeds in HTML under
[math] html = "mathml" with mathml_font = "embed" (R13 D28), the font of
writer's PDF equations. It is NewCMMath-Book.otf from the typst-assets
${TYPST_ASSETS_VERSION} crate
(${TYPST_ASSETS_URL},
SHA-256 ${TYPST_ASSETS_SHA256}),
re-encoded as WOFF2 by scripts/vendor.sh with fontTools 4.69.1 and
brotli 1.2.1:

  ${NCM_OTF}
    SHA-256 ${NCM_OTF_SHA256}
  NewCMMath-Book.woff2
    SHA-256 ${NCM_WOFF2_SHA256}

The glyphs, metrics, names and other tables are the OTF's; only the WOFF2
container and the head table's modification time (${NCM_MODIFIED}, the
2026-11-27 build) differ, so the font keeps its names. The OTF's head table
gives revision ${NCM_VERSION}; its name table's version string is 4.0.
EOF
    chmod 0644 "${dest}/README-New-Computer-Modern-Math.txt"
}

write_versions() {
    cat >"${OUT}/VERSIONS.toml" <<EOF
# Generated by scripts/vendor.sh; do not edit by hand.
# See docs/spec/vendored-assets.md for what is copied and why.

[[package]]
name = "katex"
version = "${KATEX_VERSION}"
license = "MIT AND OFL-1.1"
role = "web"
date = "${PINNED_DATE}"
path = "katex"
[[package.source]]
url = "${KATEX_URL}"
sha256 = "${KATEX_SHA256}"

[[package]]
name = "morphdom"
version = "${MORPHDOM_VERSION}"
license = "MIT"
role = "web"
date = "${PINNED_DATE}"
path = "morphdom"
[[package.source]]
url = "${MORPHDOM_URL}"
sha256 = "${MORPHDOM_SHA256}"

[[package]]
name = "new-computer-modern-math"
version = "${NCM_VERSION}"
license = "GUST Font License"
role = "font"
date = "${NCM_DATE}"
path = "new-computer-modern-math"
note = "NewCMMath-Book.woff2 is built from typst-assets' ${NCM_OTF} (SHA-256 ${NCM_OTF_SHA256}) by fontTools 4.69.1 and brotli 1.2.1 (SHA-256 ${NCM_WOFF2_SHA256}); GUST-FONT-LICENSE.txt is quoted from its NOTICE"
[[package.source]]
url = "${TYPST_ASSETS_URL}"
sha256 = "${TYPST_ASSETS_SHA256}"

[[package]]
name = "mitex"
version = "${MITEX_VERSION}"
license = "Apache-2.0"
role = "typst-package"
date = "${PINNED_DATE}"
path = "typst-packages/preview/mitex/${MITEX_VERSION}"
[[package.source]]
url = "${MITEX_URL}"
sha256 = "${MITEX_SHA256}"

[[package]]
name = "typst-assets"
version = "${TYPST_ASSETS_VERSION}"
license = "Apache-2.0"
role = "license-only"
date = "${PINNED_DATE}"
path = "crates/typst-assets"
note = "fonts embedded deflated by writer's build.rs; only LICENSE and NOTICE are copied"
[[package.source]]
url = "${TYPST_ASSETS_URL}"
sha256 = "${TYPST_ASSETS_SHA256}"

[[package]]
name = "tylax"
version = "${TYLAX_VERSION}"
license = "Apache-2.0"
role = "license-only"
date = "${PINNED_DATE}"
path = "crates/tylax"
note = "assets/math/unicode-latex.toml is derived from it; only LICENSE is copied"
[[package.source]]
url = "${TYLAX_URL}"
sha256 = "${TYLAX_SHA256}"
EOF
    chmod 0644 "${OUT}/VERSIONS.toml"
}

main() {
    fetch katex "${KATEX_URL}" "${KATEX_SHA256}"
    fetch morphdom "${MORPHDOM_URL}" "${MORPHDOM_SHA256}"
    fetch mitex "${MITEX_URL}" "${MITEX_SHA256}"
    fetch typst-assets "${TYPST_ASSETS_URL}" "${TYPST_ASSETS_SHA256}"
    fetch tylax "${TYLAX_URL}" "${TYLAX_SHA256}"
    mkdir -p "${OUT}"
    vendor_katex
    vendor_morphdom
    build_ncm "${WORK}/typst-assets/typst-assets-${TYPST_ASSETS_VERSION}" \
        "${OUT}/new-computer-modern-math"
    copy_found \
        "${WORK}/mitex" "${OUT}/typst-packages/preview/mitex/${MITEX_VERSION}" .
    copy "${WORK}/typst-assets/typst-assets-${TYPST_ASSETS_VERSION}" \
        "${OUT}/crates/typst-assets" LICENSE NOTICE
    copy "${WORK}/tylax/tylax-${TYLAX_VERSION}" "${OUT}/crates/tylax" LICENSE
    write_versions
    # Swap in the complete tree only now; any failure above left DEST unchanged.
    rm -rf "${DEST}"
    mkdir -p "$(dirname "${DEST}")"
    mv "${OUT}" "${DEST}"
    echo "vendored KaTeX ${KATEX_VERSION}, morphdom ${MORPHDOM_VERSION}," \
        "New Computer Modern Math ${NCM_VERSION}, mitex ${MITEX_VERSION}," \
        "and the licenses of typst-assets ${TYPST_ASSETS_VERSION} and" \
        "tylax ${TYLAX_VERSION}, into ${DEST}" >&2
}

# Sourcing the script defines its steps without running them, which the
# offline check of build_ncm and write_versions (vendored-assets.md §9) uses.
if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    main "$@"
fi
