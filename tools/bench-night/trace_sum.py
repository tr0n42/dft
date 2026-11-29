# Sum a Bevy chrome trace's spans by name, per window of time (s), for the
# main thread and the compute threads; print where a window spends more
# than a quiet one. Streams the file (it is gigabytes).
import json, sys, re, glob
p = sys.argv[1]
win = [(float(a), float(b)) for a, b in (w.split('-') for w in sys.argv[2:])]
names = {}
stacks = {}
tot = [dict() for _ in win]
frames = [0 for _ in win]
last_ts = 0.0
for line in open(p, encoding='utf-8', errors='replace'):
    line = line.strip().rstrip(',')
    if not line.startswith('{'):
        continue
    try:
        e = json.loads(line)
    except Exception:
        continue
    ph = e.get('ph')
    tid = e.get('tid')
    if ph == 'M':
        names[tid] = e.get('args', {}).get('name', '')
        continue
    ts = e.get('ts')
    if ts is None:
        continue
    last_ts = ts
    name = e.get('name', '')
    if ph == 'B':
        stacks.setdefault(tid, []).append((name, ts))
    elif ph == 'E':
        st = stacks.get(tid)
        if not st:
            continue
        n, t0 = st.pop()
        d = (ts - t0) / 1000.0
        s = t0 / 1e6
        for i, (a, b) in enumerate(win):
            if a <= s < b:
                key = re.sub(r'\{.*', '', n)[:110]
                tn = names.get(tid, str(tid))
                tn = 'main' if tn == 'main' else ('render' if 'ender' in tn else ('compute' if 'Compute' in tn else tn[:16]))
                k = (tn, key)
                tot[i][k] = tot[i].get(k, 0.0) + d
                if n == 'main app' or n.startswith('update') and tn == 'main':
                    frames[i] += 1
print('last ts', last_ts / 1e6, 's')
keys = set()
for t in tot:
    keys |= set(t)
rows = []
for k in keys:
    v = [tot[i].get(k, 0.0) / max(b - a, 1e-9) for i, (a, b) in enumerate(win)]
    rows.append((v[-1] - v[0], k, v))
rows.sort(reverse=True)
print('ms per second of real time, windows', win)
for dlt, k, v in rows[:45]:
    print(f"{' '.join(f'{x:8.1f}' for x in v)}  {k[0]:8} {k[1]}")
