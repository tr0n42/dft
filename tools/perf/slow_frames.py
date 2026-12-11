"""What the slow frames spend their time on: runs the trace build (game/target-trace,
built with --features bevy/trace_chrome) on a stress scene and adds up, over the
frames whose game work took more than --over ms, the game's systems and named
spans (fx ..., etc.), per slow frame, with the longest single one.

  python tools/perf/slow_frames.py "fissure" [--over 16.7] [--secs 30] [--build]
"""
import collections, glob, json, os, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stress  # noqa: E402

ROOT = stress.ROOT
GAME = os.path.join(ROOT, "game")
argv = sys.argv[1:]


def opt(name, default):
    if name in argv:
        i = argv.index(name)
        v = argv[i + 1]
        del argv[i:i + 2]
        return v
    return default


over = float(opt("--over", "16.7"))
secs = float(opt("--secs", "0"))
build = "--build" in argv
if build:
    argv.remove("--build")
name = argv[0]
scene = [s for s in stress.SCENES if s[0] == name][0]
_, args, tune, (t0, t1) = scene
if build:
    subprocess.run(["cargo", "build", "--release", "--ignore-rust-version", "--features", "bevy/trace_chrome", "--target-dir", "target-trace"], cwd=GAME, check=True)
blast = stress.blast_at(args)
end = blast + (secs or t1)
for f in glob.glob(os.path.join(GAME, "trace-*.json")):
    os.remove(f)
env = dict(os.environ, DFT_SHOTS_REALTIME="1", DFT_FAST_LEADIN="1", DFT_TUNE=tune or "")
exe = os.path.join(GAME, "target-trace", "release", "dark-forest.exe")
subprocess.run([exe, "--corner", "--size", "1280x720", "--background", "--no-fog", "--no-autosave", "--shots", f"{end:.1f}"] + args,
               cwd=GAME, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=1500)
p = glob.glob(os.path.join(GAME, "trace-*.json"))[0]
stacks, names, ups, spans = {}, {}, [], []
for line in open(p, encoding="utf-8", errors="replace"):
    line = line.strip().rstrip(",")
    if not line.startswith("{"):
        continue
    try:
        e = json.loads(line)
    except Exception:
        continue
    ph, tid = e.get("ph"), e.get("tid")
    if ph == "M":
        names[tid] = e.get("args", {}).get("name", "")
    elif ph == "B":
        stacks.setdefault(tid, []).append((e.get("name", ""), e["ts"]))
    elif ph == "E":
        st = stacks.get(tid)
        if not st:
            continue
        n, a = st.pop()
        b = e["ts"]
        if names.get(tid, "") == "main" and n == "update: ":
            ups.append((a, b))
        elif n.startswith("system: name=\"dark") or n.startswith("fx ") or (names.get(tid, "") == "main" and n.startswith("schedule")):
            spans.append((a, b, n))
first = ups[0][0] if ups else 0
ups = [u for u in ups if (u[0] - first) / 1e6 > blast - 0.5]
slow = [u for u in ups if (u[1] - u[0]) / 1000 > over]
print(f"{name}: {len(ups)} frames after the blast, {len(slow)} with game work over {over} ms")
agg, mx = collections.Counter(), collections.Counter()
spans.sort()
for a, b in slow:
    for s0, s1, n in spans:
        if s0 >= a and s1 <= b:
            agg[n] += (s1 - s0) / 1000
            mx[n] = max(mx[n], (s1 - s0) / 1000)
for n, v in agg.most_common(14):
    if v / max(len(slow), 1) < 0.2:
        break
    short = n.replace('system: name="dark_forest::', "").rstrip('"').replace(": ", "")
    print(f"  {v / max(len(slow), 1):6.1f} ms a slow frame (longest {mx[n]:5.1f})  {short}")
