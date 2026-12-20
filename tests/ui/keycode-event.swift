// Post only to the isolated test process selected by the launcher.
import AppKit
let pid = pid_t(CommandLine.arguments[1])!
let code = CGKeyCode(CommandLine.arguments[2])!
for down in [true, false] {
    let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)!
    event.flags = down && code == 60 ? .maskShift : []
    event.postToPid(pid)
    usleep(50000)
}
