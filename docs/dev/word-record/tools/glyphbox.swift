import CoreGraphics
import CoreText
import Foundation

// Print the advance and the ink box of characters in a font file, in units
// of the em (multiply by the size in pt), without installing the font:
// char, advance, left side bearing (ink left), right side bearing (advance
// minus ink right), ink bottom and top, and `mid`: the outline's left edge
// halfway up the ink box (for E, F and H the left stem's edge, inside the
// serifs that make the lsb).
//
//   usage: swift glyphbox.swift <font.otf> <characters>
let args = CommandLine.arguments
let data = try! Data(contentsOf: URL(fileURLWithPath: args[1]))
let provider = CGDataProvider(data: data as CFData)!
let cgFont = CGFont(provider)!
let font = CTFontCreateWithGraphicsFont(cgFont, 1000, nil, nil)
for scalar in args[2].unicodeScalars {
    var units = Array(String(scalar).utf16)
    var glyphs = [CGGlyph](repeating: 0, count: units.count)
    let found = CTFontGetGlyphsForCharacters(font, &units, &glyphs, units.count)
    if !found || glyphs[0] == 0 {
        print(String(format: "U+%04X missing", scalar.value))
        continue
    }
    var advance = CGSize.zero
    var box = CGRect.zero
    CTFontGetAdvancesForGlyphs(font, .horizontal, &glyphs, &advance, 1)
    CTFontGetBoundingRectsForGlyphs(font, .horizontal, &glyphs, &box, 1)
    var mid = box.minX
    if let path = CTFontCreatePathForGlyph(font, glyphs[0], nil) {
        let y = (box.minY + box.maxY) / 2
        var x = box.minX
        while x < box.maxX && !path.contains(CGPoint(x: x, y: y)) {
            x += 0.5
        }
        mid = x
    }
    print(String(
        format: "U+%04X %@ advance %.4f lsb %.4f rsb %.4f bottom %.4f "
            + "top %.4f mid %.4f",
        scalar.value, String(scalar), advance.width / 1000,
        box.minX / 1000, (advance.width - box.maxX) / 1000,
        box.minY / 1000, box.maxY / 1000, mid / 1000
    ))
}
