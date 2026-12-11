import AppKit
import ApplicationServices
import Foundation

guard CommandLine.arguments.count == 5,
      let pid = Int32(CommandLine.arguments[1]),
      let application = NSRunningApplication(processIdentifier: pid),
      application.bundleIdentifier == CommandLine.arguments[2] else { exit(2) }
guard AXIsProcessTrusted() else {
    fputs("macOS Accessibility permission is required for packaged window verification.\n", stderr)
    exit(3)
}

let action = CommandLine.arguments[3]
let identifier = CommandLine.arguments[4]
let app = AXUIElementCreateApplication(pid)
AXUIElementSetMessagingTimeout(app, 0.7)

func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
    return value
}

func findControl() -> AXUIElement? {
    var pending = attribute(app, "AXWindows") as? [AXUIElement] ?? []
    var visited = Set<AXUIElement>()
    while let node = pending.popLast() {
        guard visited.insert(node).inserted else { continue }
        if attribute(node, "AXIdentifier") as? String == identifier { return node }
        if action == "press-title", attribute(node, "AXRole") as? String == "AXButton",
           attribute(node, "AXTitle") as? String == identifier { return node }
        pending.append(contentsOf: ((attribute(node, "AXChildren") as? [AXUIElement]) ?? []).reversed())
    }
    return nil
}

let deadline = Date().addingTimeInterval(14)
while Date() < deadline && !application.isTerminated {
    if let node = findControl() {
        if action == "wait" { exit(0) }
        if action == "selected", attribute(node, "AXSelected") as? Bool == true { exit(0) }
        if ["press", "press-title"].contains(action), attribute(node, "AXEnabled") as? Bool != false {
            let result = AXUIElementPerformAction(node, "AXPress" as CFString)
            if result == .success { exit(0) }
            fputs("AXPress returned \(result.rawValue) for \(identifier)\n", stderr)
            exit(4)
        }
    }
    Thread.sleep(forTimeInterval: 0.10)
}
fputs("Packaged window control unavailable for \(action): \(identifier)\n", stderr)
exit(5)
