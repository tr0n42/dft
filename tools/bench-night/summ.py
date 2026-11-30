# One line for a game run: frame rate and whether the simulation kept up.
# LOG=path picks the log (default the newest); args: label, seconds to skip.
import json, sys, glob, os
p = os.environ.get('LOG') or max(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'logs', 'game-*.jsonl')), key=os.path.getmtime)
label = sys.argv[1] if len(sys.argv) > 1 else ''
skip = float(sys.argv[2]) if len(sys.argv) > 2 else 8.0
rows = []
for line in open(p, encoding='utf-8'):
    try:
        r = json.loads(line)
    except Exception:
        continue
    if r.get('kind') == 'sample' and r['t'] > skip:
        rows.append(r)
if not rows:
    print(label, 'no samples')
    sys.exit()


def spd(r):
    v = str(r['sim'].get('speed', '1')).rstrip('x')
    try:
        return float(v)
    except Exception:
        return 1e9


fps = sorted(r['fps'] for r in rows)
fmax = max(r['frame_ms']['max'] for r in rows)
p95 = sorted(r['frame_ms']['p95'] for r in rows)[-1]
mainmax = max(r['main_ms']['max'] for r in rows)
slow = sum(1 for r in rows if r['sim'].get('achieved', 1) < 0.95 * min(spd(r), 1e6) and not r['sim'].get('paused'))
cost = max(r['sim'].get('cost_ms', 0) for r in rows)
step = max(r['sim'].get('step_max_ms', 0) for r in rows)
under55 = sum(1 for f in fps if f < 55)
print(f"{label:<30} fps lowest {fps[0]:5.1f} median {fps[len(fps)//2]:5.1f} | s under 55 fps {under55:3d} of {len(fps)} | worst frame {fmax:6.1f} ms (worst p95 {p95:5.1f}) main {mainmax:5.1f} | s behind real time {slow:3d} | worst cost {cost:6.0f} ms/game s, step {step:6.1f} ms")
