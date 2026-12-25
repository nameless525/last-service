// Finder supplies the draggable icons and labels. Render the rest at 1x and 2x.
import AppKit

let title = NSImage(contentsOfFile: "assets/art/title.png")!
let window = NSSize(width: 760, height: 460)
let paper = NSColor(srgbRed: 0.976, green: 0.962, blue: 0.929, alpha: 1)
let ink = NSColor(srgbRed: 0.104, green: 0.123, blue: 0.153, alpha: 1)
let red = NSColor(srgbRed: 0.756, green: 0.040, blue: 0.122, alpha: 1)
let signal = NSColor(srgbRed: 1, green: 0.119, blue: 0.205, alpha: 1)

func text(_ str: String, _ face: String, _ size: CGFloat, _ color: NSColor,
          _ tracking: CGFloat = 0) -> NSAttributedString {
    NSAttributedString(string: str, attributes: [
        .font: NSFont(name: face, size: size)!,
        .foregroundColor: color,
        .kern: tracking
    ])
}

func drawBackground() {
    let bounds = NSRect(origin: .zero, size: window)
    paper.setFill()
    bounds.fill()
    let header = NSRect(x: 0, y: 236, width: window.width, height: 224)
    NSGraphicsContext.saveGraphicsState()
    header.clip()
    title.draw(in: NSRect(x: 0, y: 32, width: 760, height: 428))
    NSGradient(colors: [NSColor.black.withAlphaComponent(0.78), .clear])!
        .draw(in: NSRect(x: 0, y: 236, width: 480, height: 224), angle: 0)
    // Match the condensed Baskerville lettering on the title screen.
    let transform = NSAffineTransform()
    transform.scaleX(by: 0.71, yBy: 1)
    transform.concat()
    text("LAST", "Baskerville", 70, paper, 4).draw(at: NSPoint(x: 65, y: 348))
    text("SERVICE", "Baskerville", 70, paper, 4).draw(at: NSPoint(x: 65, y: 292))
    NSGraphicsContext.restoreGraphicsState()
    signal.setFill()
    NSRect(x: 49, y: 274, width: 48, height: 1).fill()
    text("終 電", "HiraginoSans-W6", 13, signal, 1).draw(at: NSPoint(x: 108, y: 267))
    NSRect(x: 153, y: 274, width: 107, height: 1).fill()

    // Route indicator between the two Finder icon centers.
    let route = NSBezierPath()
    route.move(to: NSPoint(x: 305, y: 155))
    route.line(to: NSPoint(x: 459, y: 155))
    route.move(to: NSPoint(x: 445, y: 169))
    route.line(to: NSPoint(x: 459, y: 155))
    route.line(to: NSPoint(x: 445, y: 141))
    route.lineWidth = 3
    route.lineCapStyle = .round
    route.lineJoinStyle = .round
    red.setStroke()
    route.stroke()
    let station = NSBezierPath(ovalIn: NSRect(x: 298, y: 148, width: 14, height: 14))
    station.lineWidth = 3
    paper.setFill()
    station.fill()
    station.stroke()
    red.setFill()
    NSBezierPath(ovalIn: NSRect(x: 302, y: 152, width: 6, height: 6)).fill()

    let instruction = NSMutableAttributedString()
    for (part, face) in [("Drag ", "Medium"), ("Last Service", "DemiBold"),
                         (" to ", "Medium"), ("Applications", "DemiBold")] {
        instruction.append(text(part, "AvenirNext-" + face, 18, ink))
    }
    instruction.draw(at: NSPoint(x: (window.width - instruction.size().width) / 2, y: 28))
}

for scale in [1, 2] {
    let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil,
        pixelsWide: Int(window.width) * scale, pixelsHigh: Int(window.height) * scale,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    bitmap.size = window
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
    NSGraphicsContext.current!.imageInterpolation = .high
    drawBackground()
    NSGraphicsContext.restoreGraphicsState()
    let suffix = scale == 1 ? "" : "@2x"
    let file = URL(fileURLWithPath: "target/macpack/background\(suffix).png")
    try bitmap.representation(using: .png, properties: [:])!.write(to: file)
}
