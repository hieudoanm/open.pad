import AppKit

// Render an SF Symbol into raw RGBA bytes for embedding as a tray template icon.
// Usage: swift render_symbol.swift <symbol-name> <pointSize> <canvasPx> <out.rgba>
let args = CommandLine.arguments
let symbol = args[1]
let pointSize = Double(args[2])!
let canvas = Int(args[3])!

guard let base = NSImage(systemSymbolName: symbol, accessibilityDescription: nil) else {
    fatalError("unknown symbol \(symbol)")
}
let config = NSImage.SymbolConfiguration(pointSize: pointSize, weight: .medium)
guard let img = base.withSymbolConfiguration(config) else { fatalError("config failed") }

guard let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: canvas, pixelsHigh: canvas,
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: canvas * 4, bitsPerPixel: 32
) else { fatalError("bitmap failed") }

NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
let ctx = NSGraphicsContext.current!.cgContext
ctx.clear(CGRect(x: 0, y: 0, width: canvas, height: canvas))
// center the symbol's natural size in the canvas
let natural = img.size
let ox = (Double(canvas) - natural.width) / 2.0
let oy = (Double(canvas) - natural.height) / 2.0
img.draw(in: NSRect(x: ox, y: oy, width: natural.width, height: natural.height),
         from: .zero, operation: .sourceOver, fraction: 1.0)
NSGraphicsContext.restoreGraphicsState()

let len = rep.bytesPerRow * rep.pixelsHigh
let data = Data(bytes: rep.bitmapData!, count: len)
try data.write(to: URL(fileURLWithPath: args[4]))
print("wrote \(args[4]) \(len) bytes, natural size \(natural)")
