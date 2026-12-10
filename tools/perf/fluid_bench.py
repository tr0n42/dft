"""Times the fluid smoke (plume.rs): runs the game on one scene several ways
and compares the game's own work per frame (main_ms) and its drawing part
(P_DRONES, which steps and paints the plumes), over a window of game time.
  python tools/perf/fluid_bench.py
Writes perf/fluid.csv and prints a table."""
import glob, json, os, subprocess, statistics, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = os.path.join(ROOT, "game")
BASE = ["--corner", "--size", "1280x720", "--background", "--no-fog", "--no-autosave",
        "--body", "dev-planet-earth-g", "--radius-km", "30", "--view", "-2300,30600,2.0", "--units", "sapper"]
SCENES = [
    ("nothing", [], 0, (8, 22)),
    ("ion 6 m", ["--test-blast", "1,0,ion,20000,6,20,90"], 0, (8, 22)),
    ("ion 20 m", ["--test-blast", "1,0,ion,20000,20,20,90"], 0, (8, 22)),
    ("ion 60 m", ["--test-blast", "1,0,ion,20000,60,20,90"], 0, (8, 22)),
    ("3 x ion 20 m", ["--test-blast", "1,0,ion,20000,20,20,90", "--test-blast", "1,0,ion,20000,20,20,90", "--test-blast", "1,0,ion,20000,20,20,90"], 0, (14, 26)),
    ("10 kt, painted smoke", ["--test-blast", "10,0"], 0, (3, 25)),
    ("10 kt, fluid smoke", ["--test-blast", "10,0"], 1, (3, 25)),
]

def set_fluid(v):
    p = os.path.join(ROOT, "data", "tune.toml")
    s = open(p, encoding="utf-8").read()
    i = s.index("[fluid_smoke]")
    j = s.index("value = ", i)
    k = s.index("\n", j)
    s = s[:j] + f"value = {float(v)}" + s[k:]
    open(p, "w", encoding="utf-8").write(s)

def run(args, last):
    before = set(glob.glob(os.path.join(ROOT, "logs", "game-*.jsonl")))
    exe = os.path.join(GAME, "target", "release", "dark-forest.exe")
    # (At 1x throughout: the shots otherwise run the game fast between far-apart
    # shots, and a fast game steps the fluid several times a frame. Until
    # 10 Dec the bench measured that, not play.)
    env = dict(os.environ, DFT_SHOTS_REALTIME="1")
    subprocess.run([exe] + BASE + ["--shots", str(last)] + args, cwd=GAME, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=600, env=env)
    new = sorted(set(glob.glob(os.path.join(ROOT, "logs", "game-*.jsonl"))) - before)
    return new[-1] if new else None

rows = []
try:
    for name, args, fluid, (t0, t1) in SCENES:
        set_fluid(fluid)
        log = run(args, t1 + 1)
        main, draw, draw_max, fps = [], [], [], []
        samples = [json.loads(l) for l in open(log, encoding="utf-8")]
        samples = [d for d in samples if d.get("kind") == "sample"]
        # (The run ends at shot time t1 + 1 after the blast: the window is
        # counted back from the last sample.)
        end = samples[-1]["sim"]["game_s"]
        for d in samples:
            g = d["sim"]["game_s"] - (end - (t1 + 1))
            if t0 <= g <= t1:
                main.append(d["main_ms"]["avg"]); draw.append(d["parts_ms"][4]); draw_max.append(d["parts_max_ms"][4]); fps.append(d["fps"])
        r = (name, statistics.mean(main), max(main), statistics.mean(draw), max(draw_max), min(fps))
        rows.append(r)
        print(f"{name:24s} main {r[1]:6.2f} ms (worst second {r[2]:6.2f})  drawing {r[3]:6.2f} ms (worst frame {r[4]:6.2f})  lowest fps {r[5]:5.1f}", flush=True)
finally:
    set_fluid(0)
os.makedirs(os.path.join(ROOT, "perf"), exist_ok=True)
with open(os.path.join(ROOT, "perf", "fluid.csv"), "w", encoding="utf-8") as f:
    f.write("scene,main_ms_avg,main_ms_worst_second,drawing_ms_avg,drawing_ms_worst_frame,fps_lowest\n")
    for r in rows:
        f.write(",".join([r[0]] + [f"{x:.3f}" for x in r[1:]]) + "\n")
