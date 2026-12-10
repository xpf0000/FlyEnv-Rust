// swiftc scripts/measure-launch.swift -o /tmp/flyenv-launch
// /tmp/flyenv-launch <path to the PoC .app/Contents/MacOS/executable>
import Foundation
import AppKit
import CoreGraphics

guard CommandLine.arguments.count == 2 else { exit(2) }
let executable = URL(fileURLWithPath: CommandLine.arguments[1]).standardizedFileURL
guard executable.path.contains("FlyEnv Native PoC.app/Contents/MacOS/") else { exit(2) }
let temporary = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
try FileManager.default.createDirectory(at: temporary, withIntermediateDirectories: true)
defer { try? FileManager.default.removeItem(at: temporary) }
print("sample,window_ms")
for sample in 1...3 {
    let task = Process()
    task.executableURL = executable
    task.arguments = ["-ApplePersistenceIgnoreState", "YES"]
    task.environment = ProcessInfo.processInfo.environment.merging(["FLYENV_POC_HOME":temporary.path]) { _, b in b }
    task.standardOutput = FileHandle.nullDevice
    task.standardError = FileHandle.nullDevice
    let start = DispatchTime.now().uptimeNanoseconds
    try task.run()
    var visible = false
    while task.isRunning && DispatchTime.now().uptimeNanoseconds-start < 20_000_000_000 {
        let entries = CGWindowListCopyWindowInfo([.optionOnScreenOnly,.excludeDesktopElements], kCGNullWindowID) as? [[String:Any]] ?? []
        if entries.contains(where: { ($0["kCGWindowOwnerPID"] as? Int32) == task.processIdentifier && ($0["kCGWindowLayer"] as? Int) == 0 && (($0["kCGWindowBounds"] as? [String:Double])?["Width"] ?? 0) > 300 }) {
            visible = true
            break
        }
        Thread.sleep(forTimeInterval:0.01)
    }
    let elapsed = Double(DispatchTime.now().uptimeNanoseconds-start)/1e6
    if task.isRunning { task.terminate() }
    task.waitUntilExit()
    if !visible { FileHandle.standardError.write(Data("No visible app window\n".utf8)); exit(1) }
    print("\(sample),\(String(format:"%.1f",elapsed))")
}
