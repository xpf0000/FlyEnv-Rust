import AppKit
import ApplicationServices

func read(_ node: AXUIElement, _ key: String) -> CFTypeRef? {
    var result: CFTypeRef?
    AXUIElementCopyAttributeValue(node, key as CFString, &result)
    return result
}

func selected(_ node: AXUIElement, inherited: Bool = false, depth: Int = 0) -> Bool {
    guard depth < 16 else { return false }
    let active = inherited || read(node, "AXSelected") as? Bool == true
    if active && ["AXTitle","AXValue","AXDescription"].contains(where: { read(node, $0) as? String == ".zshrc" }) {
        return true
    }
    return (read(node, "AXChildren") as? [AXUIElement] ?? []).contains {
        selected($0, inherited: active, depth: depth + 1)
    }
}

guard AXIsProcessTrusted(), let app = NSRunningApplication.runningApplications(withBundleIdentifier:"com.apple.finder").first else { exit(2) }
let finder = AXUIElementCreateApplication(app.processIdentifier)
let folder = URL(fileURLWithPath: "/tmp/flyenv-system-env-proof").resolvingSymlinksInPath()
for _ in 0..<3 {
    for window in read(finder,"AXWindows") as? [AXUIElement] ?? [] {
        // Finder on macOS 15 can omit AXDocument. This test creates a fresh
        // directory with the fixed name before launching the app.
        guard read(window, "AXTitle") as? String == folder.lastPathComponent else { continue }
        if selected(window) {
            print("Finder selected .zshrc under the temporary HOME")
            exit(0)
        }
        print("Private folder open without selection")
    }
    Thread.sleep(forTimeInterval: 0.15)
}
exit(1)
