import Cocoa
import CoreGraphics
import ApplicationServices
let pid = Int32(CommandLine.arguments[1])!
let app = AXUIElementCreateApplication(pid)
func attr(_ el: AXUIElement, _ key: String) -> AnyObject? {
    var result: CFTypeRef?
    AXUIElementCopyAttributeValue(el, key as CFString, &result)
    return result
}
func bounds(_ el: AXUIElement) -> [Int] {
    var p = CGPoint.zero, s = CGSize.zero
    if let xy = attr(el,"AXPosition"), CFGetTypeID(xy) == AXValueGetTypeID() {
        AXValueGetValue(unsafeBitCast(xy,to: AXValue.self),.cgPoint,&p)
    }
    if let size = attr(el,"AXSize"), CFGetTypeID(size) == AXValueGetTypeID() {
        AXValueGetValue(unsafeBitCast(size,to: AXValue.self),.cgSize,&s)
    }
    return [Int(p.x.rounded()),Int(p.y.rounded()),Int(s.width.rounded()),Int(s.height.rounded())]
}
guard let w = (attr(app,"AXWindows") as? [AXUIElement])?.first else {exit(2)}
let frame = bounds(w)
var widgets: [[String:Any]] = []
func inspect(_ el: AXUIElement) {
    let role = attr(el,"AXRole") as? String ?? ""
    var item: [String: Any] = ["role":role]
    for key in ["AXIdentifier","AXTitle","AXDescription","AXHelp","AXValue","AXURL"] {
        if let value = attr(el,key) as? String, !value.isEmpty { item[key]=value }
    }
    let raw = bounds(el)
    item["frame"] = [raw[0]-frame[0],raw[1]-frame[1],raw[2],raw[3]]
    var actions: CFArray?
    AXUIElementCopyActionNames(el,&actions)
    item["actions"] = actions as? [String] ?? []
    if let enabled = attr(el,"AXEnabled") as? Bool { item["enabled"]=enabled }
    widgets.append(item)
    for child in attr(el,"AXChildren") as? [AXUIElement] ?? [] { inspect(child) }
}
inspect(w)
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String:Any]] ?? []
guard let current = windows.first(where: {($0[kCGWindowOwnerPID as String] as? Int32)==pid && ($0[kCGWindowLayer as String] as? Int)==0}) else {exit(3)}
let report: [String:Any] = ["size":Array(frame.suffix(2)), "id":current[kCGWindowNumber as String]!, "widgets":widgets]
FileHandle.standardOutput.write(try! JSONSerialization.data(withJSONObject:report))
