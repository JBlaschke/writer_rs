// T118's highlight and small-caps probe for the Word reading (D63): a
// Typst source, since Markdown writes neither. Highlight shading (D55)
// on one line and over three; small caps beside the same letters
// unstyled. Every line starts with its tag.
#import "@writer/doc:0.7.0": *
#show: writer-doc.with(
  title: "HT1 EFH", lang: "en-GB", toc: false, pdf: (system-fonts: false),
)

HA1 EFH

HH1 EFH #highlight[HHA EFH EFH] EFH

HH2 EFH #highlight[HHB EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH EFH HHC] EFH

HS1 EFH #smallcaps[EFH hefh] EFH

HS2 EFH hefh EFH

HZ1 EFH
