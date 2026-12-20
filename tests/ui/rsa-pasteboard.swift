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
child.arguments = ["python3", "-B", "tests/ui/verify-rsa.py", "--case", "copy"]
try child.run()
child.waitUntilExit()
let after = board.changeCount
guard after != before else { print("No system write"); exit(3) }
guard let text = board.string(forType: .string),
      board.pasteboardItems?.count == 1,
      board.pasteboardItems?.first?.types.allSatisfy({ $0 == .string || $0.rawValue == "NSStringPboardType" }) == true,
      text.isEmpty || text.hasPrefix("-----BEGIN PUBLIC KEY-----") || text.hasPrefix("-----BEGIN RSA PRIVATE KEY-----") else {
    print("Unexpected clipboard change")
    exit(4)
}
let items = saved.map { values in
    let item = NSPasteboardItem()
    for (type, data) in values { item.setData(data!, forType: type) }
    return item
}
guard board.changeCount == after else { exit(5) }
board.clearContents()
if !items.isEmpty && !board.writeObjects(items) { fatalError("Restore failed") }
print("Restored pasteboard")
exit(child.terminationStatus)
