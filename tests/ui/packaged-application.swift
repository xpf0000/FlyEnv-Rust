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

func findElement(in candidates: [AXUIElement], matching: (AXUIElement) -> Bool) -> AXUIElement? {
    var pending = candidates
    var visited = Set<AXUIElement>()
    while let node = pending.popLast() {
        guard visited.insert(node).inserted else { continue }
        if matching(node) { return node }
        pending.append(contentsOf: ((attribute(node, "AXChildren") as? [AXUIElement]) ?? []).reversed())
        pending.append(contentsOf: (attribute(node, "AXSheets") as? [AXUIElement]) ?? [])
    }
    return nil
}

func findControl() -> AXUIElement? {
    let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
    return findElement(in: windows) { node in
        if attribute(node, "AXIdentifier") as? String == identifier { return true }
        return action == "press-title"
            && attribute(node, "AXRole") as? String == "AXButton"
            && attribute(node, "AXTitle") as? String == identifier
    }
}

func folderPanelCancel() -> AXUIElement? {
    let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
    guard let panel = findElement(in: windows, matching: { node in
        let role = attribute(node, "AXRole") as? String
        let subrole = attribute(node, "AXSubrole") as? String
        guard role == "AXSheet" || subrole == "AXDialog" || subrole == "AXSystemDialog" else { return false }
        return findElement(in: [node]) {
            attribute($0, "AXRole") as? String == "AXButton"
                && ["Open", "Choose", "Select"].contains(attribute($0, "AXTitle") as? String ?? "")
        } != nil
    }) else { return nil }
    return findElement(in: [panel]) {
        attribute($0, "AXRole") as? String == "AXButton"
            && attribute($0, "AXTitle") as? String == "Cancel"
    }
}

let deadline = Date().addingTimeInterval(14)
while Date() < deadline && !application.isTerminated {
    if action == "cancel-folder-panel", let cancel = folderPanelCancel() {
        guard AXUIElementPerformAction(cancel, "AXPress" as CFString) == .success else { exit(4) }
        print("Cancelled a native AppKit folder sheet")
        exit(0)
    }
    if let node = findControl() {
        if action == "wait" { exit(0) }
        if action == "selected", attribute(node, "AXSelected") as? Bool == true { exit(0) }
        if action == "enabled", attribute(node, "AXEnabled") as? Bool == true { exit(0) }
        if action == "disabled", attribute(node, "AXEnabled") as? Bool == false { exit(0) }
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
