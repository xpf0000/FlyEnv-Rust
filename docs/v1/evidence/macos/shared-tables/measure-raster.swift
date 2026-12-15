import AppKit
import Foundation

func colorTuple(_ bitmap: NSBitmapImageRep, _ x: Int, _ y: Int) -> (Int, Int, Int) {
    guard let c = bitmap.colorAt(x: x, y: y)?.usingColorSpace(.deviceRGB) else { return (0, 0, 0) }
    return (Int((c.redComponent * 255).rounded()), Int((c.greenComponent * 255).rounded()), Int((c.blueComponent * 255).rounded()))
}

func measure(_ bitmap: NSBitmapImageRep, _ name: String, _ bounds: (Int, Int, Int, Int),
             _ match: (Int, Int, Int) -> Bool) {
    var xCoordinates: [Int] = []
    var yCoordinates: [Int] = []
    for y in (bounds.1 * 2)..<(bounds.3 * 2) {
        for x in (bounds.0 * 2)..<(bounds.2 * 2) {
            let (red, green, blue) = colorTuple(bitmap, x, y)
            if match(red, green, blue) {
                xCoordinates.append(x)
                yCoordinates.append(y)
            }
        }
    }
    if let minX = xCoordinates.min(), let minY = yCoordinates.min(), let maxX = xCoordinates.max(),
       let maxY = yCoordinates.max() {
        print(name, [minX, minY, maxX, maxY].map { Double($0) / 2 })
    } else { print(name, "empty") }
}

let args = CommandLine.arguments
guard args.count > 1 else { exit(2) }
for file in args.dropFirst() {
    let url = URL(fileURLWithPath: file)
    let bitmap = try NSBitmapImageRep(data: Data(contentsOf: url))!
    let width = bitmap.pixelsWide / 2
    let base = width == 960 ? 295 : 60
    let dark = url.lastPathComponent.contains("-zh") || url.lastPathComponent.hasPrefix("zh")
    let heading: (Int, Int, Int) -> Bool = { r, g, b in
        dark ? (r > 125 && g > 130 && b > 135) : (r >= 75 && r < 174 && g >= r && b > g)
    }
    let navy: (Int, Int, Int) -> Bool = { r, g, b in
        dark ? (r > 140 && g > 145 && b > 150) : (r > 4 && r < 80 && g > r && b > g)
    }
    let blue: (Int, Int, Int) -> Bool = { r, g, b in
        b > 185 && r < 80 && b - r > 100 && b - g > 35
    }
    print(url.lastPathComponent, bitmap.pixelsWide, bitmap.pixelsHigh)
    if url.lastPathComponent.contains("static") {
        measure(bitmap, "Static blue", (base + 4, 93, base + 75, 125), blue)
        measure(bitmap, "Homepage globe", (base + 78, 94, base + 111, 125), navy)
        measure(bitmap, "Refresh", (width - 68, 94, width - 28, 125), navy)
        measure(bitmap, "Library pixels", (base + 30, 153, base + 116, 180), heading)
        measure(bitmap, "Version pixels", (width - 465, 153, width - 380, 180), heading)
        measure(bitmap, "Installed pixels", (width - 273, 153, width - 170, 180), heading)
        measure(bitmap, "Action pixels", (width - 132, 153, width - 35, 180), heading)
        measure(bitmap, "First action glyphs", (width - 130, 214, width - 36, 245), blue)
        for x in [base + 5, width - 25] {
            var last = ""
            var changes: [(Double,String)] = []
            for y in 129*2..<258*2 {
                let (r, g, b) = colorTuple(bitmap, x * 2, y)
                let value = "\(r)/\(g)/\(b)"
                if value != last { changes.append((Double(y) / 2, value)) }
                last = value
            }
            print("Rows at x=\(x)", changes)
        }
    } else {
        let fixedX = width - 232
        measure(bitmap, "Version pixels", (base + 30, 148, base + 111, 178), heading)
        measure(bitmap, "Service pixels", (fixedX, 147, fixedX + 82, 177), heading)
        measure(bitmap, "Action pixels", (width - 120, 147, width - 35, 177), heading)
        measure(bitmap, "Service triangle", (fixedX, 200, fixedX + 83, 230), navy)
        measure(bitmap, "Action dots", (width - 90, 200, width - 61, 230), navy)
        let colors = (fixedX - 16...fixedX + 5).map { ($0, colorTuple(bitmap, $0 * 2, 180 * 2)) }
        print("Right pane shadow before Service, y180", colors)
    }
}
