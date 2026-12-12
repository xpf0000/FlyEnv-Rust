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

func press(_ root: AXUIElement, _ id: String) -> Bool {
    guard let control = find(root, { attribute($0, "AXIdentifier") as? String == id }),
          attribute(control, "AXEnabled") as? Bool != false else { return false }
    return AXUIElementPerformAction(control, "AXPress" as CFString) == .success
}

func selected(_ root: AXUIElement, _ id: String) -> Bool {
    find(root) { attribute($0, "AXIdentifier") as? String == id && attribute($0, "AXSelected") as? Bool == true } != nil
}

let arguments = CommandLine.arguments
let entry = arguments.count == 6 ? arguments.last : nil
let savedSelection = entry == "--saved-nginx-selection"
let roundtrip = entry == "--roundtrip-nginx-tabs"
let openNginxService = savedSelection || roundtrip || entry == "--open-nginx-service"
guard arguments.count == 5 || openNginxService else { exit(2) }
let rowIDs = Set(arguments[3...4])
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
var nginxOpened: Double?
var serviceOpened: Double?
var versionsPressed = false
var rowProbes = 0
var matchingProbe = 0.0
var firstProbeStart = 0.0
var firstProbeDuration = 0.0
while child.isRunning && milliseconds() < 15000 {
    if window == nil && hasWindow(pid) { window = milliseconds() }
    if window != nil && openNginxService && serviceOpened == nil {
        if nginxOpened != nil {
            if roundtrip && !versionsPressed {
                if selected(ax, "tab-service") { versionsPressed = press(ax, "tab-versions") }
            } else if (!roundtrip || selected(ax, "tab-versions"))
                      && (savedSelection ? selected(ax, "tab-service") : press(ax, "tab-service")) {
                serviceOpened = milliseconds()
            }
        } else if press(ax, "nav-nginx") {
            nginxOpened = milliseconds()
        }
    }
    if window != nil && (!openNginxService || serviceOpened != nil) {
        let probeStart = milliseconds()
        rowProbes += 1
        let found = find(ax, { element in
            guard let id = attribute(element, "AXIdentifier") as? String else { return false }
            return rowIDs.contains(id)
        }) != nil
        let observed = milliseconds()
        if rowProbes == 1 {
            firstProbeStart = probeStart
            firstProbeDuration = observed - probeStart
        }
        if found {
            matchingProbe = observed - probeStart
            list = observed
            break
        }
    }
    Thread.sleep(forTimeInterval: 0.01)
}
var requestedQuit = !openNginxService && (NSRunningApplication(processIdentifier: pid)?.terminate() ?? false)
let end = Date().addingTimeInterval(5)
var pressed = false
while child.isRunning && Date() < end {
    if openNginxService && !requestedQuit {
        requestedQuit = press(ax, "sidebar-exit")
            || (NSRunningApplication(processIdentifier: pid)?.terminate() ?? false)
    }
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
let exitedNormally = child.terminationReason == .exit && child.terminationStatus == 0
guard let window = window, let list = list, requestedQuit, !forced, (!openNginxService || exitedNormally) else {
    fputs("window_ms \(String(describing: window)) list_ms \(String(describing: list)) "
          + "nav_nginx \(String(describing: nginxOpened)) tab_service \(String(describing: serviceOpened)) "
          + "app_quit \(requestedQuit) forced \(forced) exit_status \(child.terminationStatus)\n", stderr)
    exit(1)
}
if let nginxOpened, let serviceOpened {
    print(String(format: "%d,%.1f,%.1f,%.1f,%.1f,%d,%.1f,%.1f,%.1f", pid, window, list, nginxOpened, serviceOpened,
                 rowProbes, matchingProbe, firstProbeStart, firstProbeDuration))
} else {
    print(String(format: "%d,%.1f,%.1f", pid, window, list))
}
