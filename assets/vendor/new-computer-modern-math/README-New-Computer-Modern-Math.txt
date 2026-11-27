New Computer Modern Math Book 8.1
(C) 2019-2026 Antonis Tsolomitis, under the GUST Font License
(GUST-FONT-LICENSE.txt here: version 1.0 of 22 June 2009, as quoted in the
NOTICE of typst-assets 0.15.1).

NewCMMath-Book.woff2 is the math font writer embeds in HTML under
[math] html = "mathml" with mathml_font = "embed" (R13 D28), the font of
writer's PDF equations. It is NewCMMath-Book.otf from the typst-assets
0.15.1 crate
(https://static.crates.io/crates/typst-assets/typst-assets-0.15.1.crate,
SHA-256 bcee505dac6702dd1c5e65aa2e94a6179d19ee09e2e5637d7313db91765dc4e0),
re-encoded as WOFF2 by scripts/vendor.sh with fontTools 4.69.1 and
brotli 1.2.1:

  files/fonts/NewCMMath-Book.otf
    SHA-256 2ea09ebc9167b1e1a66f31390dc917f2d4004ecfca72d51b28010e4ad6becd95
  NewCMMath-Book.woff2
    SHA-256 48b4860d277f4cd4028bedc208811cb31322c3ed6fd4d38130c235a3ecd0d294

The glyphs, metrics, names and other tables are the OTF's; only the WOFF2
container and the head table's modification time (3878612137, the
2026-11-27 build) differ, so the font keeps its names. The OTF's head table
gives revision 8.1; its name table's version string is 4.0.
