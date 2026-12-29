// Finds where the elements of an app's window are, for glide.mjs.
//
// One JSON request per line on stdin, one answer per line on stdout:
//   {"id":1,"op":"scan","app":"Calculator"}   finds the elements of the app's window
//   {"id":2,"op":"table"}                     where the clickable ones are now, in points
// or {"no":"why"}.
import ApplicationServices
import Cocoa

setbuf(stdout, nil)
struct Item { let element: AXUIElement; let role: String; let labels: [String]; let identifier: String }
var items: [Item] = []
var window: AXUIElement?
var application: AXUIElement?
/// A scan runs while the agent thinks; a table is made while it waits.
let scanLimit = 2.0
let tableLimit = 0.25
var scanned: String? = "not scanned"
let names = ["AXRoleDescription", "AXTitle", "AXDescription", "AXIdentifier", "AXValue", "AXChildren"] as CFArray

func value(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
  var out: CFTypeRef?
  return AXUIElementCopyAttributeValue(element, name as CFString, &out) == .success ? out : nil
}
func frame(_ element: AXUIElement) -> CGRect? {
  guard let p = value(element, "AXPosition"), let s = value(element, "AXSize"),
    CFGetTypeID(p) == AXValueGetTypeID(), CFGetTypeID(s) == AXValueGetTypeID() else { return nil }
  var point = CGPoint.zero, size = CGSize.zero
  AXValueGetValue(p as! AXValue, .cgPoint, &point)
  AXValueGetValue(s as! AXValue, .cgSize, &size)
  return size.width > 0 && size.height > 0 ? CGRect(origin: point, size: size) : nil
}

func scan(_ app: String) -> String? {
  items = []; window = nil
  guard AXIsProcessTrusted() else { return "no accessibility permission" }
  let found = NSWorkspace.shared.runningApplications.first {
    $0.localizedName?.lowercased() == app.lowercased() || $0.bundleIdentifier?.lowercased() == app.lowercased() || $0.bundleURL?.path == app
  }
  guard let found else { return "app not found" }
  let root = AXUIElementCreateApplication(found.processIdentifier)
  AXUIElementSetMessagingTimeout(root, 0.5)
  application = root
  let windows = value(root, "AXWindows") as? [AXUIElement] ?? []
  var main: AXUIElement?
  if let v = value(root, "AXMainWindow"), CFGetTypeID(v) == AXUIElementGetTypeID() { main = (v as! AXUIElement) }
  guard let target = windows.count == 1 ? windows[0] : main else { return "window unclear" }
  window = target
  let until = Date().addingTimeInterval(scanLimit)
  var stack = [target]
  while let element = stack.popLast() {
    if Date() > until { return "window too large" }
    var out: CFArray?
    guard AXUIElementCopyMultipleAttributeValues(element, names, AXCopyMultipleAttributeOptions(), &out) == .success,
      let v = out as? [AnyObject], v.count == 6 else { continue }
    let labels = [v[1] as? String, v[2] as? String, v[4] as? String].compactMap { $0 }.filter { !$0.isEmpty }
    items.append(Item(element: element, role: (v[0] as? String ?? "").lowercased(), labels: labels, identifier: v[3] as? String ?? ""))
    if let children = v[5] as? [AXUIElement] { stack.append(contentsOf: children.reversed()) }
  }
  return nil
}

/// Whether a click at the point reaches the element: it, something in it, or what holds it.
func reaches(_ target: AXUIElement, _ point: CGPoint) -> Bool {
  var hit: AXUIElement?
  guard let application, AXUIElementCopyElementAtPosition(application, Float(point.x), Float(point.y), &hit) == .success, let hit else { return false }
  func climbs(_ from: AXUIElement, to: AXUIElement, _ steps: Int) -> Bool {
    var at: AXUIElement? = from
    for _ in 0...steps {
      guard let now = at else { return false }
      if CFEqual(now, to) { return true }
      guard let up = value(now, "AXParent"), CFGetTypeID(up) == AXUIElementGetTypeID() else { return false }
      at = (up as! AXUIElement)
    }
    return false
  }
  return climbs(hit, to: target, 6)
}

let clickable: Set<String> = ["button", "menu button", "pop up button", "radio button", "toggle button", "disclosure triangle", "checkbox", "link", "tab", "switch", "text field", "search text field", "text entry area", "cell", "row", "image"]

/// Every clickable element that can be seen, by what names it, with its centre now. One that a click would not reach has none. Elements are those of the last scan; where they are, and that a click lands on them, is asked anew.
func table() -> [String: Any] {
  let began = Date()
  guard let window, let bounds = frame(window) else { return ["no": "no window"] }
  var rows: [[Any]] = []
  for item in items where clickable.contains(item.role) {
    if Date().timeIntervalSince(began) > tableLimit { return ["no": "too many elements"] }
    var centre: [Any] = []
    if let at = frame(item.element) {
      let point = CGPoint(x: at.midX, y: at.midY)
      if bounds.insetBy(dx: 1, dy: 1).contains(point), reaches(item.element, point) { centre = [point.x - bounds.minX, point.y - bounds.minY] }
    }
    rows.append([item.role, item.labels, item.identifier] + centre)
  }
  return ["window": value(window, "AXTitle") as? String ?? "", "w": bounds.width, "h": bounds.height, "rows": rows, "ms": Int(Date().timeIntervalSince(began) * 1000)]
}

while let line = readLine() {
  guard let q = try? JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any] else { continue }
  var answer: [String: Any]
  if q["op"] as? String == "scan" {
    let began = Date()
    scanned = scan(q["app"] as? String ?? "")
    answer = ["no": scanned ?? "", "n": items.count, "ms": Int(Date().timeIntervalSince(began) * 1000)]
  } else {
    answer = scanned.map { ["no": $0] } ?? table()
  }
  answer["id"] = q["id"]
  if let data = try? JSONSerialization.data(withJSONObject: answer) { print(String(decoding: data, as: UTF8.self)) }
}
