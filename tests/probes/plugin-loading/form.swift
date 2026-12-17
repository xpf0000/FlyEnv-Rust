import AppKit
import ApplicationServices

let args = CommandLine.arguments
guard args.count == 4, let pid = Int32(args[1]),
      let running = NSRunningApplication(processIdentifier: pid),
      running.bundleIdentifier == "com.flyenv.probe",
      ["name", "path", "description", "command", "window"].contains(args[2]) else { exit(2) }

if args[2] == "window" {
    let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String: Any]] ?? []
    guard let window = windows.first(where: {
        $0[kCGWindowOwnerPID as String] as? Int32 == pid && $0[kCGWindowLayer as String] as? Int == 0
    }), let number = window[kCGWindowNumber as String] as? Int else { exit(5) }
    print(number)
    exit(0)
}

func attr(_ node: AXUIElement, _ key: String) -> CFTypeRef? {
    var out: CFTypeRef?
    AXUIElementCopyAttributeValue(node, key as CFString, &out)
    return out
}
let app = AXUIElementCreateApplication(pid)
var nodes = attr(app, "AXWindows") as? [AXUIElement] ?? []
let dialog = ["name", "path"].contains(args[2]) ? "shortcuts-folder-dialog" : "shortcuts-command-dialog"
while let node = nodes.popLast() {
    if attr(node,"AXIdentifier") as? String == dialog {
        nodes = [node]
        break
    }
    nodes += attr(node, "AXChildren") as? [AXUIElement] ?? []
}
var inputs: [AXUIElement] = []
while let node = nodes.popLast() {
    nodes += attr(node, "AXChildren") as? [AXUIElement] ?? []
    if let role = attr(node, "AXRole") as? String, ["AXTextField", "AXTextArea"].contains(role) {
        if !inputs.contains(node) { inputs.append(node) }
    }
}
// AppKit text inputs expose no NSH testID. Traverse the two fields in reverse visual order.
guard inputs.count == 2 else { print("fields", inputs.map { attr($0,"AXRole") as? String ?? "" }); exit(3) }
let node = inputs[["name","description"].contains(args[2]) ? 1 : 0]
AXUIElementSetAttributeValue(node, "AXFocused" as CFString, kCFBooleanTrue)
let result = AXUIElementSetAttributeValue(node, "AXValue" as CFString, args[3] as CFString)
Thread.sleep(forTimeInterval: 0.12)
if attr(node, "AXValue") as? String == args[3] { exit(0) }
print("Input failed", args[2], result.rawValue)
exit(4)
