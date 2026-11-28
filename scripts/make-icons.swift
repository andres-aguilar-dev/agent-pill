// Draws the app icon and the menu bar icon from code (no source artwork):
//  src-tauri/icons/app-icon.png (1024x1024, macOS rounded square), the base for `tauri icon`
//  src-tauri/icons/tray.png (44x44 template image: black + alpha, macOS tints it)
//  assets/logo.png (256x256, for the README)
// Usage: swift scripts/make-icons.swift (or `pnpm icons:mac`, which also runs `tauri icon`)
import AppKit

func render(_ size: Int, _ draw: (CGContext) -> Void) -> NSBitmapImageRep {
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0
    )!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    draw(NSGraphicsContext.current!.cgContext)
    NSGraphicsContext.restoreGraphicsState()
    return rep
}

func save(_ rep: NSBitmapImageRep, _ path: String) {
    try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
    print("✓ \(path)")
}

func color(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(
        red: CGFloat((hex >> 16) & 0xff) / 255, green: CGFloat((hex >> 8) & 0xff) / 255,
        blue: CGFloat(hex & 0xff) / 255, alpha: alpha)
}

/// A status ring: dark track, colored arc from 12 o'clock clockwise (`fraction` of the circle).
func ring(_ ctx: CGContext, center: CGPoint, radius: CGFloat, width: CGFloat, hex: UInt32, fraction: CGFloat) {
    ctx.setLineWidth(width)
    ctx.setLineCap(.round)
    ctx.setStrokeColor(color(0x2a2f3a))
    ctx.addEllipse(in: CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2))
    ctx.strokePath()
    ctx.setStrokeColor(color(hex))
    let start = CGFloat.pi / 2
    ctx.addArc(center: center, radius: radius, startAngle: start, endAngle: start - fraction * 2 * .pi, clockwise: true)
    ctx.strokePath()
}

// App icon: a dark tile with the pill and three rings (working, done, waiting)
let appIcon = render(1024) { ctx in
    let tile = CGRect(x: 100, y: 100, width: 824, height: 824)
    let tilePath = CGPath(roundedRect: tile, cornerWidth: 185, cornerHeight: 185, transform: nil)
    ctx.saveGState()
    ctx.addPath(tilePath)
    ctx.clip()
    let gradient = CGGradient(
        colorsSpace: CGColorSpaceCreateDeviceRGB(), colors: [color(0x1f2a44), color(0x0a0c11)] as CFArray,
        locations: [0, 1])!
    ctx.drawLinearGradient(gradient, start: CGPoint(x: 0, y: 924), end: CGPoint(x: 0, y: 100), options: [])
    ctx.restoreGState()
    ctx.addPath(tilePath)
    ctx.setStrokeColor(color(0xffffff, 0.08))
    ctx.setLineWidth(6)
    ctx.strokePath()

    let pill = CGRect(x: 512 - 140, y: 512 - 330, width: 280, height: 660)
    let pillPath = CGPath(roundedRect: pill, cornerWidth: 140, cornerHeight: 140, transform: nil)
    ctx.addPath(pillPath)
    ctx.setFillColor(color(0x10131a))
    ctx.fillPath()
    ctx.addPath(pillPath)
    ctx.setStrokeColor(color(0xffffff, 0.14))
    ctx.setLineWidth(6)
    ctx.strokePath()

    ring(ctx, center: CGPoint(x: 512, y: 512 + 205), radius: 78, width: 30, hex: 0x1e9bff, fraction: 0.68)
    ring(ctx, center: CGPoint(x: 512, y: 512), radius: 78, width: 30, hex: 0x22d36b, fraction: 1)
    ring(ctx, center: CGPoint(x: 512, y: 512 - 205), radius: 78, width: 30, hex: 0xffb020, fraction: 1)
}
save(appIcon, "src-tauri/icons/app-icon.png")

// Menu bar icon: the pill outline with two rings, as a template image
let tray = render(44) { ctx in
    ctx.setStrokeColor(color(0x000000))
    ctx.setLineWidth(3)
    let pill = CGRect(x: 12, y: 2.5, width: 20, height: 39)
    ctx.addPath(CGPath(roundedRect: pill, cornerWidth: 10, cornerHeight: 10, transform: nil))
    ctx.strokePath()
    ctx.setLineWidth(2.8)
    for y in [31.5, 12.5] as [CGFloat] {
        ctx.addEllipse(in: CGRect(x: 22 - 5.5, y: y - 5.5, width: 11, height: 11))
    }
    ctx.strokePath()
}
save(tray, "src-tauri/icons/tray.png")

let logo = render(256) { ctx in
    ctx.interpolationQuality = .high
    ctx.draw(appIcon.cgImage!, in: CGRect(x: 0, y: 0, width: 256, height: 256))
}
save(logo, "assets/logo.png")
