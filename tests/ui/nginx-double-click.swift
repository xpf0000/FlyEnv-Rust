// Send the pair only to the test's own 1200 x 800 NSH host.
import AppKit
let args = CommandLine.arguments
if args.count == 3 && args[1] == "path" {
    let dir = URL(fileURLWithPath: args[2]).resolvingSymlinksInPath()
    guard dir.lastPathComponent == "test-" + dir.deletingLastPathComponent().lastPathComponent,
          dir.deletingLastPathComponent().lastPathComponent.hasPrefix("nginx-notes-"),
          let finder = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").first else { exit(7) }
    let root = AXUIElementCreateApplication(finder.processIdentifier)
    func value(_ item: AXUIElement, _ key: String) -> CFTypeRef? {
        var output: CFTypeRef?
        AXUIElementCopyAttributeValue(item, key as CFString, &output)
        return output
    }
    for _ in 0..<50 {
        for window in value(root, kAXWindowsAttribute) as? [AXUIElement] ?? [] {
            let title = value(window, kAXTitleAttribute) as? String
            let url = (value(window, kAXDocumentAttribute) as? String).flatMap(URL.init(string:))
            if title == dir.lastPathComponent || url?.resolvingSymlinksInPath().path == dir.path {
                print("matched test-specific title:", title == dir.lastPathComponent, "document:", url?.resolvingSymlinksInPath().path == dir.path)
                print("Finder shows the verified temporary installation directory")
                if let close = value(window, kAXCloseButtonAttribute) {
                    AXUIElementPerformAction(close as! AXUIElement, kAXPressAction as CFString)
                }
                exit(0)
            }
        }
        usleep(100000)
    }
    exit(8)
}
guard args.count == 4, let pid = pid_t(args[1]), let x = Double(args[2]), let y = Double(args[3]),
      (0..<1200).contains(x), (0..<800).contains(y),
      let app = NSRunningApplication(processIdentifier: pid),
      app.executableURL?.lastPathComponent == "nsh-app-flyenv-native-macos-host",
      CGPreflightPostEventAccess() else { exit(2) }
let element = AXUIElementCreateApplication(pid)
AXUIElementSetAttributeValue(element, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
for _ in 0..<30 {
    if app.isActive { break }
    usleep(50000)
}
guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else { exit(6) }
let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, 0) as! [[String: Any]]
let frames = windows.filter { $0["kCGWindowOwnerPID"] as? Int32 == pid }
    .compactMap { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary) }
    .filter { $0.width >= 750 && $0.height >= 500 }
guard frames.count == 1, let frame = frames.first else { print(frames); exit(3) }
print("window", frame, "cell", x,y)
guard frame.width == 1200, frame.height >= 800 else { exit(5) }
let point = CGPoint(x: frame.minX + x, y: frame.maxY - 800 + y)
let old = CGEvent(source: nil)?.location
defer { if let old { CGWarpMouseCursorPosition(old) } }
for count in 1...2 {
    for kind in [CGEventType.leftMouseDown, .leftMouseUp] {
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid, !app.isTerminated, let event = CGEvent(mouseEventSource: nil, mouseType: kind,
              mouseCursorPosition: point, mouseButton: .left) else { exit(4) }
        event.setIntegerValueField(.mouseEventClickState, value: Int64(count))
        event.post(tap: .cghidEventTap)
        usleep(40000)
    }
}
