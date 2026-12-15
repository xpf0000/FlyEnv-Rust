import Foundation
import Vision

guard CommandLine.arguments.count == 2 else {
    FileHandle.standardError.write(Data("Usage: decode-http-serve-qr SCREENSHOT.png\n".utf8))
    exit(64)
}

let request = VNDetectBarcodesRequest()
request.symbologies = [.qr]
let screenshot = URL(fileURLWithPath: CommandLine.arguments[1])
try VNImageRequestHandler(url: screenshot, options: [:]).perform([request])
for detection in request.results ?? [] {
    if let url = detection.payloadStringValue {
        print(url)
    }
}
