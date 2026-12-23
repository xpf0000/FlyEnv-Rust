// Only operate the AppKit host launched by the calling Python process.
import AppKit
import ApplicationServices

guard (CommandLine.arguments.count == 2 || (CommandLine.arguments.count == 3 && CommandLine.arguments[2] == "nginx")), let pid = Int32(CommandLine.arguments[1]),
      NSRunningApplication(processIdentifier: pid)?.executableURL?.lastPathComponent == "nsh-app-flyenv-native-macos-host",
      AXIsProcessTrusted() else { exit(2) }

func value(_ item: AXUIElement, _ name: String) -> CFTypeRef? {
    var result: CFTypeRef?
    AXUIElementCopyAttributeValue(item, name as CFString, &result)
    return result
}
func find(_ item: AXUIElement, _ match: (AXUIElement) -> Bool) -> AXUIElement? {
    if match(item) { return item }
    for child in value(item, "AXChildren") as? [AXUIElement] ?? [] {
        if let result = find(child, match) { return result }
    }
    return nil
}
let target = CommandLine.arguments.count == 3 ? "tray-service-nginx" : "tray-service-mongodb"
let app = AXUIElementCreateApplication(pid)
guard let bar = value(app, "AXExtrasMenuBar"), CFGetTypeID(bar) == AXUIElementGetTypeID(),
      let button = find(bar as! AXUIElement, { item in
          ["AXTitle","AXHelp","AXDescription","AXValue"].contains { value(item, $0) as? String == "FlyEnv" }
      }) else { exit(3) }
_ = AXUIElementPerformAction(button, "AXPress" as CFString)
for _ in 0..<80 {
    for window in value(app, "AXWindows") as? [AXUIElement] ?? [] {
        if let toggle = find(window, { value($0,"AXIdentifier") as? String == target }),
           value(toggle, "AXEnabled") as? Bool == true {
            if AXUIElementPerformAction(toggle, "AXPress" as CFString) == .success { exit(0) }
            exit(5)
        }
    }
    usleep(100000)
}
exit(4)
