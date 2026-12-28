"""Measure what each rig costs a frame, at real speed (the performance critic, 28 Dec).

    python tools/film/rigperf.py [--secs 70] [--out file] [case ...]

A case is `control` (no rig) or `<kind>:<tier>` (tiller:normal, maw:oc...). Each case runs the game
on its own, off screen (--corner), at 1x, on the dev planet with the swarm landed at the top
(DFT_TOP_START=1), the rig coming down at game 20 s over the busiest flock and the view on it at
0.3 m a pixel, every rig step timed (DFT_RIGDBG=1). The game's log has a sample every real second
(every frame counted, not one in six, and its wait for the sim inside it); the table is taken from
game 30 s on, when the rig is at work:

  frame max / p95   the worst frame and the worst second's 95th percentile (ms)
  min fps           the slowest second's frames
  main max          the main thread's worst frame (ms)
  part max          the screen's dearest part in any one frame (ms) and which
  sim step max      the sim's dearest tick (ms)
  lag               how far game time fell behind real time over the span (s)
  rig step max/avg  the rig's own step, once a game second (ms)
"""
import glob, json, os, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = os.path.join(ROOT, "game")
EXE = os.path.join(GAME, "target", "release", "dark-forest.exe")
LOGS = os.path.join(ROOT, "logs")


def run(case, secs):
    env = dict(os.environ, DFT_TOP_START="1", DFT_RIGDBG="1")
    args = [EXE, "--corner", "--size", "1280x720", "--background", "--no-autosave",
            "--quit-after", str(secs), "--body", "dev-planet", "--radius-km", "30", "--no-fog",
            "--view", "0,30000,0.3"]
    if case != "control":
        args += ["--rig", case, "--rig-at", "20"]
    before = set(glob.glob(os.path.join(LOGS, "game-*.jsonl")))
    t0 = time.time()
    p = subprocess.run(args, cwd=GAME, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                       timeout=secs + 120)
    new = sorted(set(glob.glob(os.path.join(LOGS, "game-*.jsonl"))) - before)
    if not new:
        return None
    samples = []
    head = {}
    for line in open(new[-1], encoding="utf-8", errors="replace"):
        try:
            j = json.loads(line)
        except ValueError:
            continue
        if j.get("kind") == "sample":
            samples.append(j)
        elif "names" in j:
            head = j
    steps = []
    for line in p.stderr.decode("utf-8", "replace").splitlines():
        if line.startswith("rig ") and " step_ms " in line:
            w = line.split()
            try:
                steps.append(float(w[w.index("step_ms") + 1]))
            except (ValueError, IndexError):
                pass
    names = head.get("names", {}).get("parts", [])
    span = [s for s in samples if s.get("sim", {}).get("game_s", 0) >= 30]
    if not span:
        return {"case": case, "error": "no samples past game 30 s", "real": time.time() - t0}
    fmax = max(s["frame_ms"]["max"] for s in span)
    p95 = max(s["frame_ms"]["p95"] for s in span)
    fps = min(s["frames"] for s in span[:-1] or span)
    mmax = max(s["main_ms"]["max"] for s in span)
    pm, pn = 0.0, "-"
    for s in span:
        for i, v in enumerate(s.get("parts_max_ms", [])):
            if v > pm:
                pm, pn = v, names[i] if i < len(names) else str(i)
    smax = max(s["sim"].get("step_max_ms", 0) for s in span)
    g = span[-1]["sim"]["game_s"] - span[0]["sim"]["game_s"]
    r = sum(s["real_s"] for s in span[1:])
    return {"case": case, "secs": len(span), "fmax": fmax, "p95": p95, "fps": fps, "mmax": mmax,
            "pmax": pm, "pname": pn, "smax": smax, "lag": r - g,
            "rmax": max(steps) if steps else 0.0,
            "ravg": sum(steps) / len(steps) if steps else 0.0, "rn": len(steps)}


def main():
    a = sys.argv[1:]
    secs, out = 70, None
    if "--secs" in a:
        i = a.index("--secs"); secs = int(a[i + 1]); del a[i:i + 2]
    if "--out" in a:
        i = a.index("--out"); out = a[i + 1]; del a[i:i + 2]
    kinds = ["tiller", "fracker", "express", "dowser", "tender", "siphon", "helios", "maw",
             "necromancer", "phage", "shepherd", "eater"]
    cases = a or ["control"] + [f"{k}:{t}" for k in kinds for t in ("normal", "oc")]
    head = ("case                frame max  p95   min fps  main max  part max (which)        "
            "sim step max  lag s  rig step max/avg (n)")
    lines = [head]
    print(head, flush=True)
    for c in cases:
        r = run(c, secs)
        if r is None:
            l = f"{c:<20}no log"
        elif "error" in r:
            l = f"{c:<20}{r['error']}"
        else:
            l = (f"{c:<20}{r['fmax']:8.1f}  {r['p95']:5.1f}  {r['fps']:5d}    {r['mmax']:6.1f}    "
                 f"{r['pmax']:6.1f} ({r['pname'][:14]:<14})  {r['smax']:8.1f}    {r['lag']:5.1f}  "
                 f"{r['rmax']:6.2f} / {r['ravg']:5.2f} ({r['rn']})")
        print(l, flush=True)
        lines.append(l)
        if out:
            open(out, "w", encoding="utf-8").write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
