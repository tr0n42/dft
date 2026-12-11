"""The stress bench (performance sub-milestone, 10 Dec 2026): massive change in
a short time, timed at real speed in the corner window. For each scene it
runs the game at 1x from 7 s before the blast (the lead-in fast,
DFT_FAST_LEADIN), reads the game's own log (logs/game-*.jsonl) over a window
of game time that opens half a second before the first blast (game 32 s), and
reports, the worst case first:

  fps_min     the lowest one-second frame rate (and the mean); the display
              holds this PC at 60 even with DFT_NOVSYNC, so headroom is read
              from the frame's own work below
  frame_max   the longest frame on the real clock (ms): a freeze
  main_p95    the worst second's 95th-percentile frame of the game's own work
  main_max    the longest single frame of the game's own work (ms)
  over        seconds with any frame of the game's own work over 16.7 ms
  draw_max    the longest single frame of the effects' drawing (P_DRONES)
  draw        the effects' drawing, mean a frame (ms)
  step_max    the simulation's longest step (ms)
  real_min    the lowest share of real time the simulation kept in any second
              (`achieved`; 1 every effect on time; under 1 slow motion nobody
              chose, unless `slow` asks for it)
  behind      game time lost against the real clock over the window (s)
  mem         the process's memory at the end (GiB)

(Until the critics' round on 10 Dec the window opened about 2 s after the
blast, missing its worst frame, and "behind" was 0 by construction.)

  python tools/perf/stress.py [scene-name-filter] [--tag name] [--runs n]
Appends to perf/stress2.csv (one row a run) and prints a table. DFT_EXE
picks another build; DFT_TUNE_EXTRA adds tuning to every scene's (e.g.
fluid_gpu=0). Scenes stay fixed so runs compare; add new ones at the
end."""

import glob, json, os, subprocess, statistics, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = os.path.join(ROOT, "game")
EARTH = ["--body", "dev-planet-earth-g", "--radius-km", "30"]
BASE = ["--corner", "--size", "1280x720", "--background", "--no-fog", "--no-autosave"]

# (name, args, extra DFT_TUNE, (t0, t1) window in game s after the first blast)
ION = "1,0,ion,20000,20,20,90"
SCENES = [
    ("idle", EARTH + ["--view", "-2300,30800,2.5"], "fluid_smoke=1", (-0.5, 20)),
    ("1kt", EARTH + ["--view", "-2300,30950,2.6", "--test-blast", "1,0,conv"], "fluid_smoke=1", (-0.5, 40)),
    ("10kt", EARTH + ["--view", "-2300,31600,5", "--test-blast", "10,0,conv"], "fluid_smoke=1", (-0.5, 40)),
    ("salvo 8x1kt", EARTH + ["--view", "-2300,31000,4", "--test-blast", "1,0,conv", "--salvo", "8,1600,0,0,0.4"], "fluid_smoke=1", (-0.5, 40)),
    ("salvo 6x10kt buried", EARTH + ["--view", "-2300,31000,4", "--test-blast", "10,25,conv", "--salvo", "6,1600,0,0,0.5"], "fluid_smoke=1", (-0.5, 40)),
    ("1Mt", EARTH + ["--view", "-2300,36000,20", "--test-blast", "1000,0"], "fluid_smoke=1", (-0.5, 40)),
    ("3 ion 5s apart", EARTH + ["--view", "-2300,30600,2.0", "--test-blast", ION, "--test-blast", ION, "--test-blast", ION], "fluid_smoke=0", (-0.5, 30)),
    ("fissure", ["--body", "dev-planet", "--view", "0,5130,0.6", "--test-blast", "10000,0,fissure"], "fluid_smoke=1", (-0.5, 30)),
    # (Added at the critics' round, 10 Dec: bigger, longer, the lever's movie end.)
    ("10Mt", EARTH + ["--view", "-2300,40000,40", "--test-blast", "10000,0"], "fluid_smoke=1", (-0.5, 40)),
    ("3x1Mt", EARTH + ["--view", "-2300,36000,20", "--test-blast", "1000,0", "--salvo", "3,4000,0,0,0.3"], "fluid_smoke=1", (-0.5, 40)),
    ("10x100kt in 1s", EARTH + ["--view", "-2300,33000,8", "--test-blast", "100,0,conv", "--salvo", "10,3000,0,0,0.1"], "fluid_smoke=1", (-0.5, 40)),
    ("ion 60s", EARTH + ["--view", "-2300,30600,2.0", "--test-blast", "1,0,ion,20000,20,60,90"], "fluid_smoke=0", (-0.5, 75)),
    ("salvo 8x1kt movie", EARTH + ["--view", "-2300,31000,4", "--test-blast", "1,0,conv", "--salvo", "8,1600,0,0,0.4"], "fluid_smoke=1,spectacle=1", (-0.5, 40)),
    # (A swarm as well, at the performance critic's asking: the drones grown
    # over a longer lead-in (about 400 a game second), so the blast goes off
    # at run_s + 2; how many there were is reported.)
    ("swarm 100k asked + 1Mt", EARTH + ["--run-s", "300", "--bench-drones", "100000", "--view", "-2300,36000,20", "--test-blast", "1000,0"], "fluid_smoke=1", (-0.5, 40)),
    ("10Mt close", ["--body", "dev-planet", "--radius-km", "20", "--view", "0,20100,2.0", "--test-blast", "10000,0"], "fluid_smoke=1", (-0.5, 30)),
    ("swarm 300k asked + 10Mt close", ["--body", "dev-planet", "--radius-km", "20", "--run-s", "900", "--bench-drones", "300000", "--view", "0,20100,2.0", "--test-blast", "10000,0"], "fluid_smoke=1", (-0.5, 40)),
    # (Added at the build critics' round, 11 Dec: the lever's movie end at
    # scale (cinematic critic), and a swarm with the fog of war on, its
    # chart drawn (performance critic). "asked": the swarm grows to that
    # many, the far field holding most; the drones flown one by one near the
    # view are the `drones` column. "3 ion": each beam 5 s and 400 m after
    # the last, as --test-blast does.)
    ("1Mt movie", EARTH + ["--view", "-2300,36000,20", "--test-blast", "1000,0"], "fluid_smoke=1,spectacle=1", (-0.5, 40)),
    ("10Mt close movie", ["--body", "dev-planet", "--radius-km", "20", "--view", "0,20100,2.0", "--test-blast", "10000,0"], "fluid_smoke=1,spectacle=1", (-0.5, 30)),
    ("3 ion movie", EARTH + ["--view", "-2300,30600,2.0", "--test-blast", ION, "--test-blast", ION, "--test-blast", ION], "fluid_smoke=0,spectacle=1", (-0.5, 30)),
    ("swarm 100k asked + 1Mt fog", EARTH + ["--fog", "--run-s", "300", "--bench-drones", "100000", "--view", "-2300,36000,20", "--test-blast", "1000,0"], "fluid_smoke=1", (-0.5, 40)),
    # (A moving camera, at the performance critic's asking (11 Dec): the
    # view swings 2 km each way along the ground every 8 s, so new ground,
    # smoke and tiles come into view all the time.)
    ("10Mt close pan", ["--body", "dev-planet", "--radius-km", "20", "--view", "0,20100,2.0", "--pan", "2000,8", "--test-blast", "10000,0"], "fluid_smoke=1", (-0.5, 30)),
]
BLAST_AT = 32.0


def commit():
    try:
        return subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    except Exception:
        return "?"


def run(args, tune, last):
    exe = os.environ.get("DFT_EXE") or os.path.join(GAME, "target", "release", "dark-forest.exe")
    # (The game writes its log beside its own data: another tree's build,
    # in that tree's logs.)
    logs = os.path.normpath(os.path.join(os.path.dirname(exe), "..", "..", "..", "logs"))
    before = set(glob.glob(os.path.join(logs, "game-*.jsonl")))
    env = dict(os.environ, DFT_SHOTS_REALTIME="1", DFT_FAST_LEADIN="1", DFT_NOVSYNC="1", DFT_GPUTIME="1", DFT_TUNE=",".join(x for x in (tune, os.environ.get("DFT_TUNE_EXTRA", "")) if x))
    # ("--fog": this scene with the fog of war on.)
    base = [b for b in BASE if not ("--fog" in args and b == "--no-fog")]
    args = [x for x in args if x != "--fog"]
    subprocess.run([exe] + base + ["--shots", str(last)] + args, cwd=GAME, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=900, env=env)
    new = sorted(set(glob.glob(os.path.join(logs, "game-*.jsonl"))) - before)
    return new[-1] if new else None


def blast_at(args):
    # (A test blast goes off 2 game s after --run-s, 30 unless given.)
    if "--run-s" in args:
        return float(args[args.index("--run-s") + 1]) + 2.0
    return BLAST_AT


def measure(log, t0, t1, at=BLAST_AT):
    rows = [json.loads(l) for l in open(log, encoding="utf-8")]
    samples = [d for d in rows if d.get("kind") == "sample"]
    win = [d for d in samples if at + t0 <= d["sim"]["game_s"] <= at + t1]
    if len(win) < 2:
        return None
    fps = [d["fps"] for d in win]
    # Game time against the running real clock (`t`), over the window.
    real_span = win[-1]["t"] - win[0]["t"]
    game_span = win[-1]["sim"]["game_s"] - win[0]["sim"]["game_s"]
    slow = min(d.get("slow", 1.0) for d in win)
    return {
        "fps_min": min(fps),
        "fps": statistics.mean(fps),
        "frame_max": max(d["frame_ms"]["max"] for d in win),
        "main_p95": max(d["main_ms"]["p95"] for d in win),
        "main_max": max(d["main_ms"]["max"] for d in win),
        # (The game's own work over budget: not whole frames.)
        "over": sum(1 for d in win if d["main_ms"]["max"] > 16.7),
        # Whole frames (the game's work, the drawing thread and the card):
        # seconds with any over 20 ms, and frames over 20 and over 33 ms.
        "fsecs20": sum(1 for d in win if d["frame_ms"]["max"] > 20.0),
        "f20": sum(d.get("frames_over", {}).get("ms20", 0) for d in win),
        "f33": sum(d.get("frames_over", {}).get("ms33", 0) for d in win),
        "frame_p95": max(d["frame_ms"]["p95"] for d in win),
        # Refreshes of the screen (60 a second here) with no new frame: a
        # frame shown twice. (A long gap between frames made up by a short
        # one misses none: the frames come unevenly, not fewer.)
        "missed": sum(max(0, round(60.0 * d["real_s"] - d["frames"])) for d in win),
        # How far behind the game's clock the fluids got (s), and how often
        # one gave up time (started again from now).
        "plume_lag": max(d.get("fluid_lag_s", {}).get("plume", 0.0) for d in win),
        "dust_lag": max(d.get("fluid_lag_s", {}).get("dust", 0.0) for d in win),
        "fluid_resets": sum(d.get("fluid_lag_s", {}).get("plume_resets", 0) + d.get("fluid_lag_s", {}).get("dust_resets", 0) for d in win),
        # Frames that came off a whole number of the screen's refreshes by
        # over a quarter refresh (moved by that time before pace.rs, the
        # picture jumped or lagged; paced, the clock moves in refreshes).
        "uneven": sum(d.get("paced", {}).get("uneven", 0) for d in win),
        # The moving ground (live.rs): its longest frame (ms) and the most
        # squares in view it left waiting.
        "live_max": max((d["parts_max_ms"][11] if len(d["parts_max_ms"]) > 11 else 0.0) for d in win),
        "live_backlog": max(d.get("live_backlog", 0) for d in win),
        "live_age": max(d.get("live_backlog_age_s", 0.0) for d in win),
        "secs": len(win),
        "draw_max": max(d["parts_max_ms"][4] for d in win),
        "draw": statistics.mean(d["parts_ms"][4] for d in win),
        "step_max": max(d["sim"].get("step_max_ms", 0.0) for d in win),
        "real_min": min(d["sim"].get("achieved", 1.0) for d in win[1:]),
        "behind": max(0.0, real_span - game_span),
        "slow": slow,
        "mem": samples[-1].get("process", {}).get("mem_gib", 0.0),
        "drones": float(win[0]["sim"].get("drones", 0)),
    }


COLS = ["fps_min", "fps", "frame_max", "main_p95", "main_max", "over", "secs", "draw_max", "draw", "step_max", "real_min", "behind", "slow", "mem", "drones", "fsecs20", "f20", "f33", "frame_p95", "missed", "plume_lag", "dust_lag", "fluid_resets", "uneven", "live_max", "live_backlog", "live_age"]


def main():
    filts = []
    tag = ""
    runs = 1
    a = sys.argv[1:]
    while a:
        x = a.pop(0)
        if x == "--tag":
            tag = a.pop(0)
        elif x == "--runs":
            runs = int(a.pop(0))
        else:
            filts.append(x)
    c = commit()
    names = [sc[0] for sc in SCENES]
    # (Each name exactly if it is a scene's, else every scene with it in its name.)
    want = lambda n: not filts or any(n == x if x in names else x in n for x in filts)
    out = os.path.join(ROOT, "perf", "stress2.csv")
    new_file = not os.path.exists(out)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "a", encoding="utf-8") as f:
        if new_file:
            f.write("when,commit,tag,scene," + ",".join(COLS) + "\n")
        for name, args, tune, (t0, t1) in SCENES:
            if not want(name):
                continue
            for _ in range(runs):
                log = run(args, tune, BLAST_AT + t1 + 1 - 32.0)
                r = measure(log, t0, t1, blast_at(args)) if log else None
                if r is None:
                    print(f"{name:22s} no samples", flush=True)
                    continue
                print(f"{name:22s} fps low {r['fps_min']:5.1f} mean {r['fps']:5.1f} | frame max {r['frame_max']:6.1f} | main p95 {r['main_p95']:5.1f} max {r['main_max']:6.1f} over {r['over']:2d}/{r['secs']:2d} | whole frames p95 {r['frame_p95']:5.1f}, secs with one over 20 ms {r['fsecs20']:2d}, over 20 ms {r['f20']:4d}, over 33 ms {r['f33']:3d}, refreshes missed {r['missed']:3d} | fluids behind: plume {r['plume_lag']:.2f} s, dust {r['dust_lag']:.2f} s, gave up time {r['fluid_resets']:d} | draw max {r['draw_max']:5.1f} mean {r['draw']:5.1f} | step max {r['step_max']:6.1f} | real min {r['real_min']:.2f} behind {r['behind']:4.1f} s slow {r['slow']:.2f} | mem {r['mem']:.2f} | drones {r['drones']:.0f}", flush=True)
                f.write(",".join([time.strftime("%Y-%m-%d %H:%M"), c, tag, name] + [f"{r[k]:.3f}" for k in COLS]) + "\n")
                f.flush()


if __name__ == "__main__":
    main()
