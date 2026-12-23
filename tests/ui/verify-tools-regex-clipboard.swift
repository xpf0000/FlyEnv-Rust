import AppKit
let board = NSPasteboard.general
let change = board.changeCount
let items = (board.pasteboardItems ?? []).map { item in
    item.types.map { ($0, item.data(forType: $0)) }
}
guard items.allSatisfy({ $0.allSatisfy { $0.1 != nil } }) else {
    fatalError("Cannot preserve every existing pasteboard representation")
}
let child = Process()
child.executableURL = URL(fileURLWithPath: "/usr/bin/env")
child.arguments = Array(CommandLine.arguments.dropFirst())
try child.run()
child.waitUntilExit()
let observed = board.changeCount
guard observed != change else { print("System pasteboard unchanged"); exit(2) }
let text = board.string(forType: .string)
let match = ProcessInfo.processInfo.environment["FLYENV_EXPECTED_CLIPBOARD"].map { text == $0 }
    ?? (text?.contains("carriage") == true)
guard match else { print("System pasteboard changed to text outside the probe"); exit(3) }
if board.changeCount == observed {
    let restored = items.map { original in
        let item = NSPasteboardItem()
        for (type, data) in original { item.setData(data!, forType: type) }
        return item
    }
    board.clearContents()
    if !restored.isEmpty && !board.writeObjects(restored) { fatalError("Pasteboard restore failed") }
}
print("Verified text on the system pasteboard and restored previous representations")
exit(child.terminationStatus)
