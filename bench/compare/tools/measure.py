#!/usr/bin/env python3
"""Timing metrics for bench/compare. Stdlib only. See ../README.md.

  measure.py launch --runs N [fw ...]   interleaved start-to-window times
  measure.py idle   --runs N [fw ...]   RSS/footprint at 5 s + 60 s, idle CPU over 30 s
Results are appended as JSON lines to results/<kind>.jsonl and a summary is printed.
"""
import argparse, ctypes, json, os, statistics, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
ART = os.path.join(ROOT, ".artifacts")
RES = os.path.join(ROOT, "results")
WINWATCH = os.path.join(HERE, "winwatch")

# framework -> command (relative to .artifacts)
CMDS = {
    "velt": ["velt/compare-velt"],
    "egui": ["egui/compare-egui"],
    "iced": ["iced/compare-iced"],
    "slint": ["slint/compare-slint"],
    "tauri": ["tauri/Compare.app/Contents/MacOS/compare-tauri"],
    "electron": ["electron/Compare.app/Contents/MacOS/Compare"],
    }
ORDER = ["velt", "egui", "iced", "slint", "tauri", "electron"]


def procs():
    out = subprocess.run(["ps", "-axo", "pid=,ppid=,rss=,time=,comm="], capture_output=True, text=True).stdout
    rows = {}
    for ln in out.splitlines():
        f = ln.split()
        if len(f) < 4: continue
        t = f[3]; m, s = t.split(":"); h = 0
        if ":" in s: pass
        secs = float(m) * 60 + float(s) if t.count(":") == 1 else sum(float(x) * k for x, k in zip(reversed(t.split(":")), (1, 60, 3600)))
        rows[int(f[0])] = (int(f[1]), int(f[2]), secs, " ".join(f[4:]))
    return rows

WEBKIT_BEFORE = set()
WEBKIT_SEEN = set()

def tree(root, rows):
    """root + descendants + processes whose responsible pid is root (WebKit XPC helpers)."""
    kids = {}
    for p, (pp, _, _, _) in rows.items(): kids.setdefault(pp, []).append(p)
    seen, stack = set(), [root]
    while stack:
        p = stack.pop()
        if p in seen or p not in rows: continue
        seen.add(p); stack.extend(kids.get(p, []))
    # WebKit XPC helpers (Tauri) are children of launchd, not of the app, and their "responsible pid"
    # is the outermost launching process here. Attribute them by "new since launch" (see README).
    for p, r in rows.items():
        if "com.apple.WebKit." in r[3] and p not in WEBKIT_BEFORE: WEBKIT_SEEN.add(p)
    seen |= {p for p in WEBKIT_SEEN if p in rows}
    return sorted(seen)

def sample(root):
    rows = procs(); pids = tree(root, rows)
    rss = sum(rows[p][1] for p in pids) / 1024.0
    cpu = sum(rows[p][2] for p in pids)
    return pids, rss, cpu

def footprint(pids):
    try:
        tmp = "/tmp/compare-footprint.json"
        subprocess.run(["footprint", "-j", tmp] + [str(p) for p in pids], capture_output=True, text=True, timeout=30)
        j = json.load(open(tmp))
        return sum(x.get("footprint", 0) for x in j.get("processes", [])) / 1048576.0
    except Exception:
        return None

def loadavg(): return [round(x, 2) for x in os.getloadavg()]

def start(fw):
    WEBKIT_BEFORE.clear(); WEBKIT_SEEN.clear()
    WEBKIT_BEFORE.update(p for p, r in procs().items() if "com.apple.WebKit." in r[3])
    cmd = [os.path.join(ART, CMDS[fw][0])]
    if not os.path.exists(cmd[0]): return None, None
    p = subprocess.Popen([WINWATCH, "--timeout", "20", "--"] + cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
    pid = int(p.stdout.readline().split("=")[1])
    wl = p.stdout.readline().strip()
    ms = float(wl.split("=")[1]) if wl.startswith("window_ms=") and "timeout" not in wl else None
    return p, (pid, ms)

def stop(p):
    try: p.stdin.close()
    except Exception: pass
    try: p.wait(timeout=10)
    except Exception: p.kill()

def jl(kind, rec):
    os.makedirs(RES, exist_ok=True)
    with open(os.path.join(RES, kind + ".jsonl"), "a") as f: f.write(json.dumps(rec) + "\n")

def cmd_launch(fws, runs, warmup):
    meta = dict(ts=time.strftime("%Y-%m-%dT%H:%M:%S"))
    for i in range(-warmup, runs):          # negative index = discarded warm-up round
        for fw in fws:
            load = loadavg()
            p, r = start(fw)
            if p is None: print("missing", fw); continue
            stop(p); time.sleep(1.0)
            jl("launch", dict(meta, fw=fw, run=i, warmup=(i < 0), window_ms=r[1], load1=load[0], load5=load[1]))
            print(f"{fw:9s} run {i:2d}  {r[1]} ms  load1={load[0]}", flush=True)

def cmd_idle(fws, runs):
    meta = dict(ts=time.strftime("%Y-%m-%dT%H:%M:%S"))
    for i in range(runs):
        for fw in fws:
            load = loadavg()
            p, r = start(fw)
            if p is None: print("missing", fw); continue
            pid, ms = r; t0 = time.time()
            if ms is None: print(fw, "no window"); stop(p); continue
            def at(sec):
                d = t0 + sec - time.time()
                if d > 0: time.sleep(d)
            at(ms / 1000 + 5)                      # 5 s idle after the window appeared
            pids5, rss5, cpu_a = sample(pid); fp5 = footprint(pids5)
            ta = time.time()
            at(ms / 1000 + 35)                     # 30 s CPU window
            _, _, cpu_b = sample(pid); tb = time.time()
            idle_cpu = (cpu_b - cpu_a) / (tb - ta) * 100
            at(ms / 1000 + 60)
            pids60, rss60, _ = sample(pid); fp60 = footprint(pids60)
            load_end = loadavg()
            rec = dict(meta, fw=fw, run=i, window_ms=ms, nproc5=len(pids5), rss5_mb=round(rss5, 1), rss60_mb=round(rss60, 1),
                       fp5_mb=None if fp5 is None else round(fp5, 1), fp60_mb=None if fp60 is None else round(fp60, 1),
                       idle_cpu_pct=round(idle_cpu, 3), load1_start=load[0], load1_end=load_end[0])
            stop(p); jl("idle", rec); print(json.dumps(rec), flush=True); time.sleep(1.0)

def cmd_scroll(fws, runs):
    """Optional: CPU while scrolling. Needs Accessibility permission for the terminal (scrollsim posts events)."""
    sim = os.path.join(HERE, "scrollsim")
    for i in range(runs):
        for fw in fws:
            p, r = start(fw)
            if p is None: continue
            pid, ms = r; time.sleep(3)
            _, _, c0 = sample(pid); t0 = time.time()
            o = subprocess.run([sim, str(pid), "10"], capture_output=True, text=True).stdout
            _, _, c1 = sample(pid); t1 = time.time()
            stop(p)
            if "trusted=true" not in o:
                print("scroll: skipped (Accessibility permission missing for this terminal)"); return
            rec = dict(ts=time.strftime("%Y-%m-%dT%H:%M:%S"), fw=fw, run=i, scroll_cpu_pct=round((c1 - c0) / (t1 - t0) * 100, 1), load1=loadavg()[0])
            jl("scroll", rec); print(json.dumps(rec), flush=True)

def summarize():
    def load(kind):
        fn = os.path.join(RES, kind + ".jsonl")
        return [json.loads(l) for l in open(fn)] if os.path.exists(fn) else []
    def med(xs): xs = [x for x in xs if x is not None]; return statistics.median(xs) if xs else None
    def q(xs, a):
        xs = sorted(x for x in xs if x is not None)
        if not xs: return None
        return xs[min(len(xs) - 1, int(round(a * (len(xs) - 1))))]
    out = {}
    for r in load("launch"):
        if not r.get("warmup"): out.setdefault(r["fw"], {}).setdefault("launch", []).append(r)
    for r in load("idle"): out.setdefault(r["fw"], {}).setdefault("idle", []).append(r)
    return out, med, q

def cmd_summary():
    out, med, q = summarize()
    print("| Framework | start n | start median ms | min | p90 | median load1 | procs | RSS 5s MB | RSS 60s MB | footprint 60s MB | idle CPU % |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for fw in ORDER:
        if fw not in out: continue
        L = out[fw].get("launch", []); I = out[fw].get("idle", [])
        w = [r["window_ms"] for r in L]
        f = lambda v, d=0: "-" if v is None else f"{v:.{d}f}"
        print(f"| {fw} | {len(w)} | {f(med(w))} | {f(min([x for x in w if x] or [None]) if w else None)} | {f(q(w, .9))} | {f(med([r['load1'] for r in L]), 1)} | "
              f"{f(med([r['nproc5'] for r in I]))} | {f(med([r['rss5_mb'] for r in I]))} | {f(med([r['rss60_mb'] for r in I]))} | {f(med([r['fp60_mb'] for r in I]))} | {f(med([r['idle_cpu_pct'] for r in I]), 2)} |")

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("kind", choices=["launch", "idle", "scroll", "summary"])
    ap.add_argument("--runs", type=int, default=20)
    ap.add_argument("--warmup", type=int, default=1)
    ap.add_argument("fw", nargs="*")
    a = ap.parse_intermixed_args()
    fws = [f for f in (a.fw or ORDER) if os.path.exists(os.path.join(ART, CMDS[f][0]))]
    if a.kind == "launch": cmd_launch(fws, a.runs, a.warmup)
    elif a.kind == "idle": cmd_idle(fws, a.runs)
    elif a.kind == "scroll": cmd_scroll(fws, a.runs)
    else: cmd_summary()
