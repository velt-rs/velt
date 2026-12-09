// winwatch: launch a command, report the time until a >=800x500 on-screen window owned by the
// process tree (or by processes whose "responsible pid" is the root, e.g. WebKit XPC services)
// appears, using CGWindowListCopyWindowInfo polled every ~2 ms. Then wait until SIGTERM/stdin EOF.
// Output (stdout, line based): "pid=<root>", "window_ms=<t>" (or "window_ms=timeout").
import Foundation
import CoreGraphics
import Darwin

typealias RespFn = @convention(c) (pid_t) -> pid_t
let respFn: RespFn? = {
    guard let h = dlopen(nil, RTLD_NOW), let s = dlsym(h, "responsibility_get_pid_responsible_for_pid") else { return nil }
    return unsafeBitCast(s, to: RespFn.self)
}()

func allPids() -> [pid_t] {
    let n = proc_listallpids(nil, 0)
    var buf = [pid_t](repeating: 0, count: Int(n) + 64)
    let m = proc_listallpids(&buf, Int32(buf.count * MemoryLayout<pid_t>.size))
    return Array(buf.prefix(Int(m)))
}
func ppid(_ p: pid_t) -> pid_t {
    var info = proc_bsdinfo()
    let r = proc_pidinfo(p, PROC_PIDTBSDINFO, 0, &info, Int32(MemoryLayout<proc_bsdinfo>.size))
    return r > 0 ? pid_t(info.pbi_ppid) : 0
}
func belongs(_ p: pid_t, root: pid_t) -> Bool {
    var cur = p, depth = 0
    while cur > 1 && depth < 16 { if cur == root { return true }; cur = ppid(cur); depth += 1 }
    if let f = respFn, f(p) == root { return true }
    return false
}

let args = Array(CommandLine.arguments.dropFirst())
guard let sep = args.firstIndex(of: "--") else { fputs("usage: winwatch [--timeout s] -- cmd args\n", stderr); exit(2) }
var timeout = 20.0
if let i = args.firstIndex(of: "--timeout"), i + 1 < sep { timeout = Double(args[i + 1]) ?? 20 }
let cmd = Array(args[(sep + 1)...])

var attr: posix_spawnattr_t? = nil
posix_spawnattr_init(&attr)
posix_spawnattr_setflags(&attr, Int16(POSIX_SPAWN_SETPGROUP))
posix_spawnattr_setpgroup(&attr, 0)
var fa: posix_spawn_file_actions_t? = nil
posix_spawn_file_actions_init(&fa)
posix_spawn_file_actions_addopen(&fa, 1, "/dev/null", O_WRONLY, 0)   // child stdout -> null
posix_spawn_file_actions_addopen(&fa, 2, "/dev/null", O_WRONLY, 0)
var pid: pid_t = 0
let t0 = DispatchTime.now().uptimeNanoseconds
var cargs: [UnsafeMutablePointer<CChar>?] = cmd.map { strdup($0) } + [nil]
let rc = posix_spawn(&pid, cmd[0], &fa, &attr, &cargs, environ)
if rc != 0 { print("error=spawn \(rc)"); exit(1) }
print("pid=\(pid)"); fflush(stdout)

func killTree() {
    killpg(pid, SIGTERM); kill(pid, SIGTERM)
    usleep(300_000)
    // WebKit/XPC helpers normally die with the app; make sure.
    for p in allPids() where p != getpid() && belongs(p, root: pid) { kill(p, SIGKILL) }
    killpg(pid, SIGKILL); kill(pid, SIGKILL)
}
signal(SIGTERM, SIG_IGN); signal(SIGINT, SIG_IGN)
let sigsrc = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .main)
sigsrc.setEventHandler { killTree(); exit(0) }; sigsrc.resume()
let sigint = DispatchSource.makeSignalSource(signal: SIGINT, queue: .main)
sigint.setEventHandler { killTree(); exit(0) }; sigint.resume()

DispatchQueue.global().async {
    var found = false
    var ownerCache: [pid_t: Bool] = [:]
    while !found {
        let now = DispatchTime.now().uptimeNanoseconds
        if Double(now - t0) / 1e9 > timeout { print("window_ms=timeout"); fflush(stdout); break }
        if let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] {
            for w in list {
                guard let op = w[kCGWindowOwnerPID as String] as? Int, (w[kCGWindowLayer as String] as? Int) == 0,
                      let b = w[kCGWindowBounds as String] as? [String: Any],
                      let ww = b["Width"] as? Double, let hh = b["Height"] as? Double, ww >= 800, hh >= 500 else { continue }
                let p = pid_t(op)
                let ok = ownerCache[p] ?? belongs(p, root: pid)
                ownerCache[p] = ok
                if ok {
                    let ms = Double(DispatchTime.now().uptimeNanoseconds - t0) / 1e6
                    print(String(format: "window_ms=%.1f", ms)); fflush(stdout); found = true; break
                }
            }
        }
        if !found { usleep(2000) }
    }
    // stdin EOF => clean up
    while FileHandle.standardInput.availableData.count > 0 {}
    killTree(); exit(0)
}
// also exit if the root process dies on its own
DispatchQueue.global().async { var st: Int32 = 0; waitpid(pid, &st, 0); print("exited=1"); fflush(stdout) }
dispatchMain()
