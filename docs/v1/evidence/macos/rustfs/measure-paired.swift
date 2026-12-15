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
for file in args.dropFirst() {
    let url = URL(fileURLWithPath: file)
    let bitmap = try NSBitmapImageRep(data: Data(contentsOf: url))!
    let width = bitmap.pixelsWide / 2
    let x = width == 1200 ? 294 : 59
    let dark = width == 900
    let foreground: (Int, Int, Int) -> Bool = { r,g,b in
        dark ? r > 145 && g > 150 && b > 155 : r < 100 && g < 118 && b < 160
    }
    let green: (Int, Int, Int) -> Bool = { r,g,b in r < 70 && g > 165 && b < g - 55 }
    print(url.lastPathComponent, width)
    if url.lastPathComponent.contains("-service-") {
        measure(bitmap, "Globe glyph", (x + 100, 96, x + 150, 119), green)
        measure(bitmap, "Data Directory glyph group", (x + 141, 98, x + 248, 119), foreground)
    } else if url.lastPathComponent.contains("-config-common") {
        for (name, px, py) in [("Disabled input interior", x+160, 400), ("Disabled same-field body", x+160, 418),
                              ("Footer seam", x+35, 710), ("Clipped pane seam", x+25, 697)] {
           let degree = colorTuple(bitmap, px*2, py*2)
           print(name, px, py, degree)
        }
        let scan = stride(from: 645, to: 714, by: 1).map { ($0, colorTuple(bitmap, (x+25)*2, $0*2)) }
        print("Common near-footer left card line", scan.filter { $0.0 == 645 || $0.0 == 675 || $0.0 == 686 || $0.0 == 690 || $0.0 == 705 || $0.0 == 710 })
    }
}
