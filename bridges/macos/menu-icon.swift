// The input menu icon: ক cut out of a rounded square, black on clear, like
// macOS's own "A" for ABC. macOS tints it (TISIconIsTemplate).
// Usage: swift menu-icon.swift <kolom.svg> <out.tiff>
import AppKit

let args = CommandLine.arguments
let svg = try String(contentsOfFile: args[1], encoding: .utf8)
// Only the letter: the <path> of kolom.svg, white on a 128 × 128 canvas.
guard let path = svg.split(separator: "\n").first(where: { $0.contains("<path") }) else { fatalError("no <path> in \(args[1])") }
let letterSVG = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"128\" height=\"128\" viewBox=\"0 0 128 128\">\(path)</svg>"
guard let letter = NSImage(data: Data(letterSVG.utf8)) else { fatalError("macOS cannot read the letter as SVG") }

func draw(_ px: Int) -> NSBitmapImageRep {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8,
                               samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                               colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    rep.size = NSSize(width: 16, height: 16)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    NSColor.black.setFill()
    NSBezierPath(roundedRect: NSRect(x: 0.5, y: 0.5, width: 15, height: 15), xRadius: 3.5, yRadius: 3.5).fill()
    // kolom.svg's square is 8...120; the letter fills it, so 112 units → 15 pt, nudged down to sit centred.
    let s = 15.0 / 112.0
    letter.draw(in: NSRect(x: 0.5 - 8 * s, y: 0.5 - 8 * s - 0.6, width: 128 * s, height: 128 * s),
                from: .zero, operation: .destinationOut, fraction: 1)
    NSGraphicsContext.restoreGraphicsState()
    return rep
}

let image = NSImage(size: NSSize(width: 16, height: 16))
image.addRepresentation(draw(16))
image.addRepresentation(draw(32))
try image.tiffRepresentation(using: .lzw, factor: 0)!.write(to: URL(fileURLWithPath: args[2]))
