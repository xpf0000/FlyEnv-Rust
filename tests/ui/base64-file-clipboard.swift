// Preserve each representation. Never overwrite an unrelated clipboard change.
import AppKit
let board = NSPasteboard.general
let before = board.changeCount
let saved = (board.pasteboardItems ?? []).map { item in
    item.types.map { ($0, item.data(forType: $0)) }
}
guard saved.allSatisfy({ $0.allSatisfy { $0.1 != nil } }) else { exit(2) }
let child = Process()
child.executableURL = URL(fileURLWithPath: "/usr/bin/env")
child.arguments = ["python3", "tests/ui/verify-tools-base64-file.py", "/tmp", "panels", "1440"]
child.environment = ProcessInfo.processInfo.environment.merging(["FLYENV_BASE64_COPY": "1"]) { _, new in new }
try child.run()
child.waitUntilExit()
let after = board.changeCount
guard after != before else { print("No system write"); exit(3) }
guard let text = board.string(forType: .string),
      text == "data:application/octet-stream;base64,AP/+gA==" || (child.terminationStatus != 0 && text.isEmpty) else {
    print("Unexpected clipboard change")
    exit(4)
}
let items = saved.map { values in
    let item = NSPasteboardItem()
    for (type, data) in values { item.setData(data!, forType: type) }
    return item
}
guard board.changeCount == after else { exit(4) }
board.clearContents()
if !items.isEmpty && !board.writeObjects(items) { fatalError("Restore failed") }
print("Restored pasteboard")
exit(child.terminationStatus)
