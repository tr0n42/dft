"""The swarm bench (14 Dec 2026): the cutters flown one by one (the old model)
against the cutters as slots with flock flow (the new), in the game, on the
same scenes. Benjamin, 14 Dec: "run a stress test between the old model and
new model ... it needs to meet or beat the old model. The whole idea was to
simplify the cutters."

Each run grows a swarm with a scripted camera, then holds the camera on the
busiest flock at 1x at several zooms and reads the game's own log
(logs/game-*.jsonl) over each hold:

  cutters   cutters at work (flown one by one, plus slots; the old model
            also folds far sectors into counts: `far`)
  sim_ms    real ms of simulation per game second (mean, and the worst step)
  main_ms   the game's own work a frame (mean, 95th percentile, worst)
  draw_ms   the drones' part of that (mean, worst)
  fps_min   the lowest one-second frame rate
  missed    screen refreshes with no new frame
  eaten     share of the body eaten at the end (the dig's pace)
  mem       memory at the end (GiB)

  python tools/perf/swarmbench.py [scene-filter] [--runs n] [--tag name]
Appends to perf/swarmbench.csv and prints a table. One game at a time."""

import csv, glob, json, os, subprocess, statistics, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = os.path.join(ROOT, "game")
BASE = ["--corner", "--size", "1280x720", "--background", "--no-fog", "--no-autosave"]
HOLDS = [("whole body", "far:8"), ("4 m/px", "zoom4:8"), ("1.5 m/px", "zoom1.5:8"), ("0.3 m/px", "zoom0.3:8")]
# (name, game args, the camera's lead-in before the holds)
SCENES = [
    ("asteroid, own growth 6 min", [], "grow:36"),
    ("dev planet, own growth 10 min", ["--body", "dev-planet"], "grow:60"),
    ("dev planet, 50k asked", ["--body", "dev-planet", "--bench-drones", "50000"], "grow:40"),
    ("dev planet, 150k asked", ["--body", "dev-planet", "--bench-drones", "150000"], "grow:60"),
    # (An Earth-size body, a swarm that covers it asked for: nearly all of
    # it far sectors. Benjamin, 14 Dec: "test on an earth sized planet and
    # see how far we can take it".)
    ("earth, 240M asked", ["--body", "earth-test", "--bench-drones", "240000000"], "grow:150"),
]
MODELS = [("old", {"DFT_SLOT_CUTTERS": "0"}), ("slots", {"DFT_SLOT_CUTTERS": "1"})]
if os.environ.get("ONLY"):
    MODELS = [m for m in MODELS if m[0] == os.environ["ONLY"]]


def run(args, lead, env_more):
    # (DFT_EXE: another build of the game to measure, kept elsewhere; it
    # writes its log beside its own source.)
    exe = os.environ.get("DFT_EXE") or os.path.join(GAME, "target", "release", "dark-forest.exe")
    logs = os.path.join(os.path.abspath(os.path.join(os.path.dirname(exe), "..", "..", "..")), "logs")
    before = set(glob.glob(os.path.join(logs, "game-*.jsonl")))
    plan = lead + ",speed1:0.3," + ",".join(h[1] for h in HOLDS)
    env = dict(os.environ, DFT_NOVSYNC="1", **env_more)
    subprocess.run([exe] + BASE + ["--speed", "4", "--camera", plan] + args, cwd=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(exe)))), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=1500, env=env)
    new = sorted(set(glob.glob(os.path.join(logs, "game-*.jsonl"))) - before)
    return new[-1] if new else None


def measure(log):
    rows = [json.loads(l) for l in open(log, encoding="utf-8")]
    shots = [(d["t"], d.get("shot")) for d in rows if d.get("kind") == "event" and d.get("what") == "camera"]
    samples = [d for d in rows if d.get("kind") == "sample"]
    end = next((d for d in rows if d.get("kind") == "end"), {})
    out = []
    # The holds are the last len(HOLDS) camera shots before "end".
    holds = [s for s in shots if s[1] in ("far", "zoom")][-len(HOLDS):]
    bounds = holds + [(shots[-1][0], "end")]
    for k, (name, _) in enumerate(HOLDS):
        t0, t1 = bounds[k][0] + 1.5, bounds[k + 1][0]
        win = [d for d in samples if t0 <= d["t"] <= t1 + 0.6]
        if len(win) < 2:
            out.append(None)
            continue
        sim = [d["sim"] for d in win]
        out.append({
            "hold": name,
            "cutters": int(statistics.mean(s["drones"] + s.get("slots", 0) for s in sim)),
            "far": int(statistics.mean(s.get("packet", 0) for s in sim)),
            "sim_ms": statistics.mean(s["cost_ms"] for s in sim),
            "step_max": max(s["step_max_ms"] for s in sim),
            "speed": statistics.mean(s["achieved"] for s in sim),
            "main": statistics.mean(d["main_ms"]["avg"] for d in win),
            "main_p95": max(d["main_ms"]["p95"] for d in win),
            "main_max": max(d["main_ms"]["max"] for d in win),
            "draw": statistics.mean(d["parts_ms"][4] for d in win),
            "draw_max": max(d["parts_max_ms"][4] for d in win),
            "fps_min": min(d["fps"] for d in win),
            "missed": sum(max(0, round(60.0 * d["real_s"] - d["frames"])) for d in win),
            "eaten": sim[-1]["eaten"],
            "game_s": sim[-1]["game_s"],
            "mem": win[-1]["process"]["mem_gib"],
        })
    # The lead-in at 10x: how much of the speed asked the simulation kept.
    lead = [d["sim"] for d in samples if d["t"] < holds[0][0] - 1 and d["sim"]["game_s"] > 20] if holds else []
    kept = statistics.mean(s["achieved"] for s in lead) if lead else 0.0
    lead_cost = statistics.mean(s["cost_ms"] for s in lead[len(lead) // 2:]) if lead else 0.0
    return out, kept, lead_cost, end.get("peak_mem_gib", 0.0)


def main():
    args = sys.argv[1:]
    runs = int(args[args.index("--runs") + 1]) if "--runs" in args else 1
    tag = args[args.index("--tag") + 1] if "--tag" in args else ""
    flt = next((a for a in args if not a.startswith("--") and (args.index(a) == 0 or args[args.index(a) - 1] not in ("--runs", "--tag"))), "")
    commit = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    path = os.path.join(ROOT, "perf", "swarmbench.csv")
    new = not os.path.exists(path)
    f = open(path, "a", newline="", encoding="utf-8")
    w = csv.writer(f)
    if new:
        w.writerow(["commit", "tag", "scene", "model", "run", "hold", "cutters", "far", "sim_ms", "step_max", "speed", "main", "main_p95", "main_max", "draw", "draw_max", "fps_min", "missed", "eaten", "game_s", "mem", "lead_speed_kept", "lead_sim_ms"])
    for name, sargs, lead in SCENES:
        if flt and flt not in name:
            continue
        print(f"\n== {name}")
        print(f"{'model':<6}{'hold':<12}{'cutters':>8}{'far':>8}{'sim ms/s':>9}{'step max':>9}{'main':>6}{'p95':>6}{'max':>6}{'draw':>6}{'max':>6}{'fps min':>8}{'missed':>7}{'eaten':>8}{'mem':>6}")
        for model, env in MODELS:
            for r in range(runs):
                log = run(sargs, lead, env)
                if not log:
                    print(f"{model}: no log")
                    continue
                holds, kept, lead_cost, _ = measure(log)
                for h in holds:
                    if not h:
                        continue
                    print(f"{model:<6}{h['hold']:<12}{h['cutters']:>8}{h['far']:>8}{h['sim_ms']:>9.1f}{h['step_max']:>9.1f}{h['main']:>6.1f}{h['main_p95']:>6.1f}{h['main_max']:>6.1f}{h['draw']:>6.2f}{h['draw_max']:>6.1f}{h['fps_min']:>8.1f}{h['missed']:>7}{h['eaten']:>8.4f}{h['mem']:>6.2f}")
                    w.writerow([commit, tag, name, model, r, h["hold"], h["cutters"], h["far"], round(h["sim_ms"], 2), round(h["step_max"], 2), round(h["speed"], 3), round(h["main"], 2), round(h["main_p95"], 2), round(h["main_max"], 2), round(h["draw"], 3), round(h["draw_max"], 2), round(h["fps_min"], 1), h["missed"], h["eaten"], h["game_s"], h["mem"], round(kept, 2), round(lead_cost, 1)])
                print(f"{model:<6}lead-in at 10x: kept {kept:.1f}x, simulation {lead_cost:.0f} ms a game second by its end; game time at the end {holds[-1]['game_s'] if holds and holds[-1] else 0:.0f} s")
                f.flush()
    f.close()


if __name__ == "__main__":
    main()
