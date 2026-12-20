// Target only the isolated AppKit host supplied by verify-file-info.py.
import AppKit
let args = CommandLine.arguments
let pid = pid_t(args[1])!
guard let app = NSRunningApplication(processIdentifier: pid),
      app.executableURL?.lastPathComponent == "nsh-app-flyenv-native-macos-host" else { exit(1) }
let element = AXUIElementCreateApplication(pid)
let status = AXUIElementSetAttributeValue(element, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
for _ in 0..<30 {
    if app.isActive { break }
    usleep(50000)
}
guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
    print("Unable to focus isolated host", status.rawValue)
    exit(2)
}
if args.count == 2 { exit(0) }
if args[2] == "open" || args[2] == "cancel" {
    let file = URL(fileURLWithPath: args[3]).resolvingSymlinksInPath()
    let parent = file.deletingLastPathComponent()
    guard parent.deletingLastPathComponent().path == URL(fileURLWithPath: "/tmp").resolvingSymlinksInPath().path,
          parent.lastPathComponent.hasPrefix("flyenv-base64-"),
          file.lastPathComponent == "FlyEnv-Input.bin", CGPreflightPostEventAccess() else { exit(4) }
    func key(_ code: CGKeyCode, _ flags: CGEventFlags = [], text: String? = nil) {
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else { exit(5) }
        for down in [true,false] {
            let event = CGEvent(keyboardEventSource:nil,virtualKey:code,keyDown:down)!
            event.flags = flags
            if let text, down {
                let units = Array(text.utf16)
                event.keyboardSetUnicodeString(stringLength:units.count,unicodeString:units)
            }
            event.post(tap:.cghidEventTap)
            usleep(60000)
        }
    }
    if args[2] == "cancel" { key(53); exit(0) }
    key(5,[.maskCommand,.maskShift])
    usleep(700000)
    key(0,.maskCommand)
    key(0,text:file.path)
    usleep(900000)
    key(36)
    usleep(900000)
    key(36)
    exit(0)
}
let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, 0) as! [[String: Any]]
let frames = windows.filter { $0["kCGWindowOwnerPID"] as? Int32 == pid }
    .compactMap { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary) }
    .filter { $0.width == 1200 && $0.height >= 800 }
guard frames.count == 1, let frame = frames.first else { print(frames); exit(3) }
func drag(_ kind: CGEventType, _ x: Int, _ y: Int) {
    let point = CGPoint(x:frame.minX + CGFloat(x),y:frame.maxY - 800 + CGFloat(y))
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
          CGPreflightPostEventAccess() else { exit(6) }
    let event = CGEvent(mouseEventSource:nil,mouseType:kind,mouseCursorPosition:point,mouseButton:.left)!
    event.post(tap:.cghidEventTap)
    usleep(50000)
}
let old = CGEvent(source:nil)?.location
drag(.mouseMoved,589,593)
drag(.leftMouseDown,589,593)
for x in stride(from:600,through:1100,by:25) { drag(.leftMouseDragged,x,x < 900 ? 593 : 615) }
drag(.leftMouseUp,1100,615)
if let old { CGWarpMouseCursorPosition(old) }
