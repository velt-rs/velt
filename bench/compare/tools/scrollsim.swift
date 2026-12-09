// scrollsim <pid> <seconds>: wiggle-scrolls the main window of <pid> (descendants not needed: window owner
// is the app process) at 60 events/s by posting pixel scroll-wheel events at the window centre.
// Needs Accessibility permission for the controlling terminal; prints "posted=<n>" and "trusted=<bool>".
import Foundation
import CoreGraphics
import ApplicationServices

let a = CommandLine.arguments
guard a.count >= 3, let pid = Int(a[1]), let secs = Double(a[2]) else { exit(2) }
print("trusted=\(AXIsProcessTrusted())")
var center: CGPoint? = nil
if let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] {
    for w in list where (w[kCGWindowOwnerPID as String] as? Int) == pid && (w[kCGWindowLayer as String] as? Int) == 0 {
        if let b = w[kCGWindowBounds as String] as? [String: Any], let x = b["X"] as? Double, let y = b["Y"] as? Double,
           let ww = b["Width"] as? Double, let hh = b["Height"] as? Double, ww >= 800 {
            center = CGPoint(x: x + ww * 0.65, y: y + hh * 0.6); break
        }
    }
}
guard let c = center else { print("window=none"); exit(1) }
CGWarpMouseCursorPosition(c)
let end = Date().addingTimeInterval(secs)
var n = 0, dir: Int32 = -12
while Date() < end {
    if let e = CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: dir, wheel2: 0, wheel3: 0) {
        e.location = c
        e.postToPid(pid_t(pid))
        e.post(tap: .cghidEventTap)
        n += 1
    }
    if n % 120 == 0 { dir = -dir }   // reverse every 2 s so we stay inside the content
    usleep(16_000)
}
print("posted=\(n)")
