// Only send input to the isolated NSH host, and only drag on its full-screen panel.
import AppKit
let args = CommandLine.arguments
let pid = pid_t(args[1])!
let mode = args[2]
let display = CGDisplayBounds(CGMainDisplayID())
func windows() -> [[String:Any]] {
    let rows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, 0) as! [[String:Any]]
    return rows.filter { $0["kCGWindowOwnerPID"] as? Int32 == pid }
}
func panel() -> Bool {
    windows().contains { row in
        let frame = CGRect(dictionaryRepresentation: row["kCGWindowBounds"] as! CFDictionary)!
        return frame == display && (row["kCGWindowLayer"] as! Int) > 1
    }
}
func key(_ code:CGKeyCode, flags:CGEventFlags = []) {
    for down in [true,false] {
        let event = CGEvent(keyboardEventSource:nil, virtualKey:code,keyDown:down)!
        event.flags = flags
        if mode == "hotkey" {event.post(tap:.cghidEventTap)} else {event.postToPid(pid)}
        usleep(45000)
    }
}
func mouse(_ type:CGEventType, _ x:Int, _ y:Int) {
    guard panel() else {fatalError("Missing editor")}
    let e = CGEvent(mouseEventSource:nil,mouseType:type,mouseCursorPosition:CGPoint(x:x,y:y),mouseButton:.left)!
    e.post(tap:.cghidEventTap)
    usleep(110000)
}
func click(_ x:Int,_ y:Int) {
    mouse(.mouseMoved,x,y)
    mouse(.leftMouseDown,x,y)
    mouse(.leftMouseUp,x,y)
}
func drag(_ a:Int,_ b:Int,_ x:Int,_ y:Int) {
    mouse(.mouseMoved,a,b)
    mouse(.leftMouseDown,a,b)
    mouse(.leftMouseDragged,x,y)
    mouse(.leftMouseUp,x,y)
}
let board=NSPasteboard.general
switch mode {
case "backup":
    let items = (board.pasteboardItems ?? []).map { item in
        Dictionary(uniqueKeysWithValues:item.types.compactMap { t in item.data(forType:t).map { (t.rawValue,$0) } })
    }
    try PropertyListSerialization.data(fromPropertyList:items,format:.binary,options:0).write(to:URL(fileURLWithPath:args[3]))
case "restore":
    let items = try PropertyListSerialization.propertyList(from:Data(contentsOf:URL(fileURLWithPath:args[3])), format:nil) as! [[String:Data]]
    board.clearContents()
    board.writeObjects(items.map { dict in
        let item=NSPasteboardItem()
        for (k,v) in dict {item.setData(v,forType:.init(k))}
        return item
    })
case "enter": key(36)
case "escape": key(53)
case "hotkey","record": key(1,flags:[.maskControl,.maskShift,.maskAlternate])
case "check": precondition(board.data(forType:.png) == (try? Data(contentsOf:URL(fileURLWithPath:args[3]))) && board.data(forType:.png) != nil)
case "pixels":
    let png=try Data(contentsOf:URL(fileURLWithPath:args[3]))
    let rep=NSBitmapImageRep(data:png)!
    precondition(rep.pixelsWide==1080 && rep.pixelsHigh==680)
    // Check the actual 8-bit PNG samples. NSColor converts an untagged
    // PNG through Generic RGB, changing (103,194,58) to (119,201,74).
    precondition(rep.bitsPerSample==8 && rep.samplesPerPixel>=3)
    var pixel=[Int](repeating:0,count:rep.samplesPerPixel)
    for y in 120..<440 {
        for x in 160..<680 {
            rep.getPixel(&pixel, atX:x, y:y)
            guard pixel[0]==103 && pixel[1]==194 && pixel[2]==58 && (!rep.hasAlpha || pixel[3]==255) else {
                print("Unexpected mask sample",x,y,pixel)
                exit(3)
            }
        }
    }
case "absent": precondition(!panel())
case "clear": board.clearContents()
case "clipboard": precondition(board.data(forType:.png) != nil)
default:
    for _ in 0..<70 {
        if panel() {break}
        usleep(100000)
    }
    for row in windows(){print(row["kCGWindowBounds"]!,row["kCGWindowLayer"]!)}
    guard panel() else {exit(2)}
    if mode=="hide" {precondition(!windows().contains {($0["kCGWindowLayer"] as! Int)==0})}
    if mode=="cancel" || mode=="hide" {key(53);exit(0)}
    if mode=="window" {
        guard let main = windows().first(where: {($0["kCGWindowLayer"] as! Int)==0}) else {exit(4)}
        let r=CGRect(dictionaryRepresentation:main["kCGWindowBounds"] as! CFDictionary)!
        click(Int(r.midX),Int(r.midY))
        usleep(500000)
        click(Int(r.maxX)-18,Int(r.maxY)+26)
        exit(0)
    }
    drag(420,260,960,600)
    if mode=="mask" {
        click(716,626) // Fifth tool
        click(838,672) // Green
        drag(760,480,500,320)
        click(942,626)
        exit(0)
    }
    click(588,626)
    drag(480,300,620,430)
    click(mode=="saveAs" ? 862 : 942,626)
}
