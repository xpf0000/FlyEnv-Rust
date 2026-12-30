// Run the AppKit copy check without discarding rich text, file URLs or images.
// Nothing from a previous pasteboard is written to disk or printed.
import AppKit

let board = NSPasteboard.general
let before = board.changeCount
let saved = (board.pasteboardItems ?? []).map { item in
    item.types.map { ($0, item.data(forType: $0)) }
}
guard saved.allSatisfy({ $0.allSatisfy { $0.1 != nil } }), board.changeCount == before else { exit(2) }
FileHandle.standardOutput.write(Data("ready\n".utf8))
_ = readLine()

let copied = board.changeCount
guard copied != before else { exit(3) }
guard board.string(forType: .string) == CommandLine.arguments[1] else { exit(4) }
let items = saved.map { values in
    let item = NSPasteboardItem()
    for (type, data) in values {
        guard item.setData(data!, forType: type) else { exit(5) }
    }
    return item
}
// The user may have copied something else during the test.
guard board.changeCount == copied else { exit(4) }
board.clearContents()
if !items.isEmpty && !board.writeObjects(items) { exit(6) }
