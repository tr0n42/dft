"""The stress bench (performance sub-milestone, 10 Dec 2026): massive change in
a short time, timed at real speed in the corner window. For each scene it
runs the game at 1x, reads the game's own log (logs/game-*.jsonl) over a
window of game time after the first blast, and reports:

  fps        frames a second: the mean, and the lowest one-second sample
             (held at the screen's 60 even with DFT_NOVSYNC on this PC, so
             headroom is read from `main` against the 16.7 ms a frame)
  frame_p95  95th percentile frame time (ms), worst second's
  frame_max  the longest single frame (ms): hitches
  main       the game's own CPU work a frame (ms), mean and worst second
  draw       of it, the drawing of the world's effects (P_DRONES), mean
  step_max   the simulation's longest step (ms): a hitch there delays
             what happens next (effects out of order)
  lag        how far the simulation fell behind the clock (game s): 0 is
             every effect on time
  mem        the process's memory at the end (GiB)

  python tools/perf/stress.py [scene-name-filter] [--tag name]
Writes perf/stress.csv (appends one row per scene, tagged with the commit
and --tag) and prints a table. DFT_EXE picks another build.
Scenes are meant to stay fixed so runs compare; add new ones at the end."""
import glob, json, os, subprocess, statistics, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = os.path.join(ROOT, "game")
EARTH = ["--body", "dev-planet-earth-g", "--radius-km", "30"]
BASE = ["--corner", "--size", "1280x720", "--background", "--no-fog", "--no-autosave"]

# (name, args, fluid_smoke, (t0, t1) window in game s after the first blast)
SCENES = [
    ("idle", EARTH + ["--view", "-2300,30800,2.5"], 1, (2, 20)),
    ("1kt", EARTH + ["--view", "-2300,30950,2.6", "--test-blast", "1,0,conv"], 1, (0, 40)),
    ("10kt", EARTH + ["--view", "-2300,31600,5", "--test-blast", "10,0,conv"], 1, (0, 40)),
    ("salvo 8x1kt", EARTH + ["--view", "-2300,31000,4", "--test-blast", "1,0,conv", "--salvo", "8,1600,0,0,0.4"], 1, (0, 40)),
    ("salvo 6x10kt buried", EARTH + ["--view", "-2300,31000,4", "--test-blast", "10,25,conv", "--salvo", "6,1600,0,0,0.5"], 1, (0, 40)),
    ("1Mt", EARTH + ["--view", "-2300,36000,20", "--test-blast", "1000,0"], 1, (0, 40)),
    ("3 ion", EARTH + ["--view", "-2300,30600,2.0", "--test-blast", "1,0,ion,20000,20,20,90", "--test-blast", "1,0,ion,20000,20,20,90", "--test-blast", "1,0,ion,20000,20,20,90"], 0, (0, 30)),
    ("fissure", ["--body", "dev-planet", "--view", "0,5130,0.6", "--test-blast", "10000,0,fissure"], 1, (4, 30)),
]


def commit():
    try:
        return subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    except Exception:
        return "?"


def run(args, fluid, last):
    before = set(glob.glob(os.path.join(ROOT, "logs", "game-*.jsonl")))
    exe = os.environ.get("DFT_EXE") or os.path.join(GAME, "target", "release", "dark-forest.exe")
    env = dict(os.environ, DFT_SHOTS_REALTIME="1", DFT_NOVSYNC="1", DFT_TUNE=f"fluid_smoke={fluid}")
    subprocess.run([exe] + BASE + ["--shots", str(last)] + args, cwd=GAME, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=900, env=env)
    new = sorted(set(glob.glob(os.path.join(ROOT, "logs", "game-*.jsonl"))) - before)
    return new[-1] if new else None


def measure(log, t0, t1):
    rows = [json.loads(l) for l in open(log, encoding="utf-8")]
    samples = [d for d in rows if d.get("kind") == "sample"]
    if not samples:
        return None
    # (The run ends at shot time t1 + 1 after the first blast: the window
    # counted back from the last sample's game time.)
    end = samples[-1]["sim"]["game_s"]
    win = [d for d in samples if t0 <= d["sim"]["game_s"] - (end - (t1 + 1)) <= t1]
    if not win:
        return None
    fps = [d["fps"] for d in win]
    lag = max(0.0, max(d["sim"]["game_s"] for d in win) - min(d["sim"]["game_s"] for d in win))
    # (How much less game time passed than real time over the window: the
    # simulation falling behind its clock at 1x.)
    real = max(d["real_s"] for d in win) - min(d["real_s"] for d in win)
    behind = max(0.0, real - lag)
    return {
        "fps": statistics.mean(fps),
        "fps_min": min(fps),
        "frame_p95": max(d["frame_ms"]["p95"] for d in win),
        "frame_max": max(d["frame_ms"]["max"] for d in win),
        "main": statistics.mean(d["main_ms"]["avg"] for d in win),
        "main_max": max(d["main_ms"]["avg"] for d in win),
        "draw": statistics.mean(d["parts_ms"][4] for d in win),
        "step_max": max(d["sim"].get("step_max_ms", 0.0) for d in win),
        "behind": behind,
        "mem": samples[-1].get("process", {}).get("mem_gib", 0.0),
    }


def main():
    filt = None
    tag = ""
    a = sys.argv[1:]
    while a:
        x = a.pop(0)
        if x == "--tag":
            tag = a.pop(0)
        else:
            filt = x
    c = commit()
    out = os.path.join(ROOT, "perf", "stress.csv")
    new_file = not os.path.exists(out)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "a", encoding="utf-8") as f:
        if new_file:
            f.write("when,commit,tag,scene,fps,fps_min,frame_p95_ms,frame_max_ms,main_ms,main_max_ms,draw_ms,step_max_ms,behind_s,mem_gib\n")
        for name, args, fluid, (t0, t1) in SCENES:
            if filt and filt not in name:
                continue
            log = run(args, fluid, t1 + 1)
            r = measure(log, t0, t1) if log else None
            if r is None:
                print(f"{name:22s} no samples", flush=True)
                continue
            print(f"{name:22s} fps {r['fps']:5.1f} (low {r['fps_min']:5.1f})  frame p95 {r['frame_p95']:6.1f} max {r['frame_max']:6.1f} ms  main {r['main']:5.1f} (worst {r['main_max']:5.1f})  draw {r['draw']:5.1f}  step max {r['step_max']:6.1f}  behind {r['behind']:4.1f} s  mem {r['mem']:.2f}", flush=True)
            f.write(",".join([time.strftime("%Y-%m-%d %H:%M"), c, tag, name] + [f"{r[k]:.3f}" for k in ["fps", "fps_min", "frame_p95", "frame_max", "main", "main_max", "draw", "step_max", "behind", "mem"]]) + "\n")
            f.flush()


if __name__ == "__main__":
    main()
