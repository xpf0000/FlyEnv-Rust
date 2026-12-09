// Measure a running PoC release. Requires macOS Accessibility permission.
// swiftc scripts/measure-navigation.swift -o /tmp/flyenv-navigation
// /tmp/flyenv-navigation <PoC PID>
import AppKit
import ApplicationServices
import Foundation

guard [2, 3].contains(CommandLine.arguments.count),
      let pid = Int32(CommandLine.arguments[1]),
      let app = NSRunningApplication(processIdentifier: pid),
      app.bundleIdentifier == "com.flyenv.native.poc" else { exit(2) }

let root = AXUIElementCreateApplication(pid)
func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
    return value
}
func element(_ id: String, in node: AXUIElement) -> AXUIElement? {
    if attribute(node, "AXIdentifier") as? String == id { return node }
    if id == "nginx-config-editor",
       attribute(node, "AXRole") as? String == "AXTextArea",
       attribute(node, "AXDescription") as? String == "Configuration" { return node }
    for child in attribute(node, "AXChildren") as? [AXUIElement] ?? [] {
        if let found = element(id, in: child) { return found }
    }
    return nil
}
func navigate(_ tab: String, _ destination: String) -> Double {
    guard let control = element(tab, in: root) else { exit(3) }
    let start = DispatchTime.now().uptimeNanoseconds
    guard AXUIElementPerformAction(control, "AXPress" as CFString) == .success else { exit(4) }
    while element(destination, in: root) == nil {
        if DispatchTime.now().uptimeNanoseconds - start > 5_000_000_000 { exit(5) }
        Thread.sleep(forTimeInterval: 0.005)
    }
    return Double(DispatchTime.now().uptimeNanoseconds - start) / 1e6
}
if CommandLine.arguments.count == 3 {
    let id = CommandLine.arguments[2]
    guard ["tab-config", "tab-errorLog", "tab-service"].contains(id),
          let control = element(id, in: root),
          AXUIElementPerformAction(control, "AXPress" as CFString) == .success else { exit(3) }
    exit(0)
}
_ = navigate("tab-service", "service-refresh")
print("sample,editor_ms,service_ms")
for sample in 1...5 {
    let editor = navigate("tab-config", "nginx-config-editor")
    let service = navigate("tab-service", "service-refresh")
    print(String(format: "%d,%.1f,%.1f", sample, editor, service))
}
