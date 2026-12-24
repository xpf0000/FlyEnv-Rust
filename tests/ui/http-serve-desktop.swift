import AppKit

func attr(_ node: AXUIElement, _ key: String) -> CFTypeRef? {
    var result: CFTypeRef?
    AXUIElementCopyAttributeValue(node, key as CFString, &result)
    return result
}

func windows(_ id: String) -> [AXUIElement] {
    guard let app = NSRunningApplication.runningApplications(withBundleIdentifier: id).first else { return [] }
    return attr(AXUIElementCreateApplication(app.processIdentifier), "AXWindows") as? [AXUIElement] ?? []
}

func selected(_ root: AXUIElement, file: URL) -> AXUIElement? {
    var queue = [root]
    var seen = Set<AXUIElement>()
    while let node = queue.popLast(), seen.count < 300 {
        guard seen.insert(node).inserted else { continue }
        if attr(node, "AXSelected") as? Bool == true,
           let item = attr(node, "AXURL") as? URL,
           item.resolvingSymlinksInPath().path == file.path { return node }
        queue += attr(node, "AXChildren") as? [AXUIElement] ?? []
    }
    return nil
}

func owner(_ point: CGPoint) -> pid_t? {
    var element: AXUIElement?
    var pid: pid_t = 0
    guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(), Float(point.x), Float(point.y), &element) == .success,
          let element, AXUIElementGetPid(element, &pid) == .success else { return nil }
    return pid
}

func drag(_ item: AXUIElement, to pid: pid_t) {
    var origin = CGPoint.zero
    var size = CGSize.zero
    guard let finder = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").first,
          CGPreflightPostEventAccess(),
          AXValueGetValue(attr(item, "AXPosition") as! AXValue, .cgPoint, &origin),
          AXValueGetValue(attr(item, "AXSize") as! AXValue, .cgSize, &size) else { exit(4) }
    finder.activate(options: [.activateIgnoringOtherApps])
    let activationDeadline = Date().addingTimeInterval(3)
    while !finder.isActive && Date() < activationDeadline { usleep(50000) }
    let start = CGPoint(x: origin.x + size.width / 2, y: origin.y + size.height / 2)
    let list = CGWindowListCopyWindowInfo(.optionOnScreenOnly, 0) as! [[String: Any]]
    let frames = list.filter { $0["kCGWindowOwnerPID"] as? pid_t == pid }
        .compactMap { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary) }
        .filter { $0.width == 1200 && $0.height >= 800 }
    guard frames.count == 1, let frame = frames.first, finder.isActive, owner(start) == finder.processIdentifier else {
        print("No safe drag source", frames, start, "owner", owner(start) ?? 0, "finder", finder.processIdentifier, "active", finder.isActive)
        exit(5)
    }
    let candidates = [120, 350, 600].flatMap { y in
        [90, 300, 520, 740].map { x in CGPoint(x: frame.maxX - CGFloat(x), y: frame.maxY - CGFloat(y)) }
    }
    guard let end = candidates.first(where: { owner($0) == pid }) else {
        print("No visible host drop zone", frame, candidates.map { owner($0) ?? 0 })
        exit(5)
    }
    func mouse(_ type: CGEventType, _ point: CGPoint) {
        let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)!
        event.setIntegerValueField(.mouseEventClickState, value: 1)
        event.post(tap: .cghidEventTap)
        usleep(20000)
    }
    let previous = CGEvent(source: nil)?.location
    mouse(.mouseMoved, start)
    mouse(.leftMouseDown, start)
    for i in 1...30 {
        let t = CGFloat(i) / 30
        mouse(.leftMouseDragged, CGPoint(x: start.x + (end.x - start.x) * t, y: start.y + (end.y - start.y) * t))
    }
    usleep(350000)
    mouse(.leftMouseUp, end)
    if let previous { CGWarpMouseCursorPosition(previous) }
    print("Finder drag", start, end)
}

let args = CommandLine.arguments
guard args.count == 4, let pid = pid_t(args[1]),
      let host = NSRunningApplication(processIdentifier: pid),
      host.executableURL?.lastPathComponent == "nsh-app-flyenv-native-macos-host",
      AXIsProcessTrusted() else { exit(2) }
let action = args[2]
let file = URL(fileURLWithPath: args[3]).resolvingSymlinksInPath()
let base = file.deletingLastPathComponent()
guard [base.path, base.deletingLastPathComponent().path].contains(where: { $0.hasPrefix("/tmp/flyenv-qr-") }),
      FileManager.default.fileExists(atPath: file.path) else { exit(3) }
let deadline = Date().addingTimeInterval(20)
if action == "focus" {
    let app = AXUIElementCreateApplication(pid)
    AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
    while Date() < deadline {
        if host.isActive { exit(0) }
        usleep(100000)
    }
    exit(9)
}
while Date() < deadline {
    if action == "browser" {
        if windows("com.google.Chrome").contains(where: {
            (attr($0, "AXTitle") as? String)?.contains(file.lastPathComponent) == true
        }) {
            print("Chrome opened the exact random site title")
            exit(0)
        }
    } else {
        let finderWindows = windows("com.apple.finder")
        if action == "absent" {
            if !finderWindows.contains(where: { attr($0, "AXTitle") as? String == file.lastPathComponent }) { exit(0) }
            usleep(200000)
            continue
        }
        for w in finderWindows {
            guard let title = attr(w, "AXTitle") as? String else { continue }
            if action == "path" {
                guard title == file.lastPathComponent else { continue }
            } else {
                guard [file.lastPathComponent, base.lastPathComponent].contains(title),
                      let item = selected(w, file: file) else { continue }
                if action == "drag" { drag(item, to: pid) }
            }
            if let close = attr(w, "AXCloseButton") {
                AXUIElementPerformAction(close as! AXUIElement, "AXPress" as CFString)
            }
            print("Finder confirmed private", action)
            exit(0)
        }
    }
    usleep(200000)
}
print("No private witness for", action)
exit(6)
