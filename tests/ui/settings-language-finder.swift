// Observe only General's disposable language folder, even if AX windows have no document URL.
import AppKit
import ApplicationServices

let args = CommandLine.arguments
guard (3...4).contains(args.count), let pid = pid_t(args[1]),
      let host = NSRunningApplication(processIdentifier: pid),
      host.executableURL?.lastPathComponent == "nsh-app-flyenv-native-macos-host" else { exit(2) }
let folder = URL(fileURLWithPath: args[2], isDirectory: true).resolvingSymlinksInPath()
let fixture = folder.deletingLastPathComponent()
let marker = "FlyEnv-Finder-Witness-" + fixture.lastPathComponent
let temporary = URL(fileURLWithPath: "/tmp", isDirectory: true).resolvingSymlinksInPath()
guard folder.lastPathComponent == "lang",
      fixture.deletingLastPathComponent().path == temporary.path,
      fixture.lastPathComponent.range(of: "^flyenv-settings-language-[a-z0-9_]+$", options: .regularExpression) != nil,
      FileManager.default.fileExists(atPath: folder.appendingPathComponent(marker).path),
      !NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").isEmpty else { exit(3) }

let finder = NSAppleEventDescriptor(bundleIdentifier: "com.apple.finder")
guard AEDeterminePermissionToAutomateTarget(finder.aeDesc, AEEventClass(typeWildCard), AEEventID(typeWildCard), false) == noErr
else { fputs("Finder automation unavailable. No permission requested.\n", stderr); exit(4) }

func query(_ source: String) -> NSAppleEventDescriptor {
    var error: NSDictionary?
    let result = NSAppleScript(source: source)?.executeAndReturnError(&error)
    guard let result, error == nil else {
        fputs("Could not inspect the private Finder folder.\n", stderr)
        exit(5)
    }
    return result
}

if args.count == 3 {
    let windows = query("tell application \"Finder\" to get id of every Finder window")
    let ids = (0..<windows.numberOfItems).compactMap { windows.atIndex($0 + 1)?.int32Value }
    guard ids.count == windows.numberOfItems, ids.allSatisfy({ $0 > 0 }) else { exit(6) }
    print(ids.map(String.init).joined(separator: ","))
    exit(0)
}
let fields = args[3].split(separator: ",")
let previous = fields.compactMap { Int32($0) }
guard previous.count == fields.count else { exit(6) }
let deadline = Date().addingTimeInterval(10)
// Foundation shortens /private/tmp to /tmp on some systems. Finder can
// expose either spelling of this one verified directory.
let allowed = "{\"file:///tmp/\(fixture.lastPathComponent)/lang/\", \"file:///private/tmp/\(fixture.lastPathComponent)/lang/\"}"
while Date() < deadline && !host.isTerminated {
    let window = query("""
    tell application "Finder"
      set allWindows to every Finder window
      repeat with w in allWindows
        try
          set locationURL to URL of (target of w)
          if locationURL is in \(allowed) then return (id of w) as integer
        end try
      end repeat
      return 0
    end tell
    """).int32Value
    if window > 0 && FileManager.default.fileExists(atPath: folder.appendingPathComponent(marker).path) {
        print("Matched the private language directory and its marker.")
        fflush(stdout)
        if !previous.contains(window) {
            let closed = query("""
            with timeout of 4 seconds
              tell application "Finder"
                set w to Finder window id \(window)
                if (URL of (target of w)) is in \(allowed) then
                  close w
                  return 1
                end if
                return 0
              end tell
            end timeout
            """)
            guard closed.int32Value == 1 else { exit(8) }
            print("Closed the new language window.")
        }
        exit(0)
    }
    Thread.sleep(forTimeInterval: 0.15)
}
fputs("Private language folder was not observed in Finder.\n", stderr)
exit(7)
