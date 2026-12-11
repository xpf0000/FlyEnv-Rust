// Compile once with swiftc. Run a single FlyEnv bundle against a prepared, private root.
import AppKit
import ApplicationServices
import Foundation

func attribute(_ node: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(node, name as CFString, &value) == .success else {
        return nil
    }
    return value
}

func find(_ root: AXUIElement, _ match: (AXUIElement) -> Bool) -> AXUIElement? {
    var next = attribute(root, "AXWindows") as? [AXUIElement] ?? []
    var seen = Set<AXUIElement>()
    while let node = next.popLast() {
        guard seen.insert(node).inserted else { continue }
        if match(node) {
            return node
        }
        let children = attribute(node, "AXChildren") as? [AXUIElement] ?? []
        next.append(contentsOf: children.reversed())
    }
    return nil
}

func hasWindow(_ pid: Int32) -> Bool {
    let options: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
    let windows = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] ?? []
    return windows.contains {
        ($0["kCGWindowOwnerPID"] as? Int32) == pid && ($0["kCGWindowLayer"] as? Int) == 0
             && (($0["kCGWindowBounds"] as? [String: Double])?["Width"] ?? 0) > 300
    }
}

guard CommandLine.arguments.count == 5 else { exit(2) }
guard AXIsProcessTrusted() else { fputs("Accessibility unavailable\n", stderr); exit(3) }
let executable = URL(fileURLWithPath: CommandLine.arguments[1]).standardizedFileURL
guard executable.path.contains("FlyEnv Native PoC.app/Contents/MacOS/") else { exit(2) }
let child = Process()
child.executableURL = executable
child.arguments = ["-ApplePersistenceIgnoreState", "YES"]
child.standardOutput = FileHandle.nullDevice
child.standardError = FileHandle.nullDevice
let fixture = URL(fileURLWithPath: CommandLine.arguments[2]).deletingLastPathComponent()
child.environment = ProcessInfo.processInfo.environment.merging([
    "FLYENV_POC_HOME": CommandLine.arguments[2],
    "FLYENV_DATA_ROOT": fixture.appendingPathComponent("legacy").path,
    "HOME": fixture.path,
    "CFFIXED_USER_HOME": fixture.path
]) { _, rhs in rhs }
let start = DispatchTime.now().uptimeNanoseconds
func milliseconds() -> Double { Double(DispatchTime.now().uptimeNanoseconds - start) / 1e6 }
try child.run()
let pid = child.processIdentifier
let ax = AXUIElementCreateApplication(pid)
var window: Double?
var list: Double?
while child.isRunning && milliseconds() < 15000 {
    if window == nil && hasWindow(pid) { window = milliseconds() }
    if window != nil && find(ax, { element in
        guard let id = attribute(element, "AXIdentifier") as? String else { return false }
        return CommandLine.arguments[3...4].contains(id)
    }) != nil {
        list = milliseconds()
        break
    }
    Thread.sleep(forTimeInterval: 0.01)
}
let requestedQuit = NSRunningApplication(processIdentifier: pid)?.terminate() ?? false
let end = Date().addingTimeInterval(5)
var pressed = false
while child.isRunning && Date() < end {
    if !pressed, let button = find(ax, { element in
        attribute(element, "AXRole") as? String == "AXButton"
        && attribute(element, "AXTitle") as? String == "Confirm"
    }) {
        pressed = AXUIElementPerformAction(button, "AXPress" as CFString) == .success
    }
    Thread.sleep(forTimeInterval: 0.02)
}
let forced = child.isRunning
if forced { child.terminate() }
child.waitUntilExit()
guard let window = window, let list = list, requestedQuit, !forced else {
    fputs("window_ms \(String(describing: window)) list_ms \(String(describing: list)) app_quit \(requestedQuit) forced \(forced)\n", stderr)
    exit(1)
}
print(String(format: "%d,%.1f,%.1f", pid, window, list))
