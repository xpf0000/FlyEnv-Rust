import AppKit

guard CommandLine.arguments.count == 2,
  let finder = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder")
    .first
else { exit(1) }
let file = URL(fileURLWithPath: CommandLine.arguments[1]).resolvingSymlinksInPath()
let folder = file.deletingLastPathComponent()
guard file.path.hasPrefix("/tmp/flyenv-tomcat-"), FileManager.default.fileExists(atPath: file.path)
else { exit(2) }
let app = AXUIElementCreateApplication(finder.processIdentifier)
AXUIElementSetMessagingTimeout(app, 0.3)
func attr(_ node: AXUIElement, _ key: String) -> AnyObject? {
  var result: CFTypeRef?
  AXUIElementCopyAttributeValue(node, key as CFString, &result)
  return result
}
func url(_ node: AXUIElement, _ key: String) -> URL? {
  let v = attr(node, key)
  return ((v as? URL) ?? (v as? String).flatMap(URL.init(string:)))?.resolvingSymlinksInPath()
}
let deadline = Date().addingTimeInterval(8)
while Date() < deadline {
  for window in attr(app, "AXWindows") as? [AXUIElement] ?? [] {
    guard attr(window, "AXTitle") as? String == folder.lastPathComponent else { continue }
    var pending = [window]
    var seen = Set<AXUIElement>()
    while let node = pending.popLast(), seen.count < 100 {
      guard seen.insert(node).inserted else { continue }
      if (attr(node, "AXSelected") as? Bool) == true, url(node, "AXURL")?.path == file.path {
        print("Finder selected the exact temporary file", file.lastPathComponent)
        exit(0)
      }
      pending += (attr(node, "AXChildren") as? [AXUIElement] ?? [])
    }
  }
  Thread.sleep(forTimeInterval: 0.3)
}
exit(3)
