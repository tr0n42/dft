import json, sys, glob, os
p = sys.argv[1] if len(sys.argv) > 1 and sys.argv[1].endswith('.jsonl') else max(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'logs', 'game-*.jsonl')), key=os.path.getmtime)
every = int(sys.argv[-1]) if len(sys.argv) > 1 and sys.argv[-1].isdigit() else 1
rows = []
for line in open(p, encoding='utf-8'):
    try: r = json.loads(line)
    except Exception: continue
    if r.get('kind') != 'sample': continue
    rows.append(r)
lowfps = []
for i, r in enumerate(rows):
    sim = r.get('sim', {}); fm = r['frame_ms']; mm = r['main_ms']; pm = r['parts_max_ms']; st = r.get('sim_thread', {})
    if r['t'] > 5: lowfps.append(r['fps'])
    if i % every == 0:
        print(f"t {r['t']:5.0f} fps {r['fps']:5.1f} frame p95 {fm['p95']:5.1f} max {fm['max']:6.1f} | main max {mm['max']:5.1f} drones {pm[4]:5.1f} tiles {pm[0]:4.1f}/{pm[2]:4.1f}/{pm[3]:4.1f} fx {pm[7]:4.1f} | sim {sim.get('cost_ms',0):6.0f} step {sim.get('step_max_ms',0):6.1f} pub {st.get('publish_ms_max',0):5.1f}")
if lowfps:
    lowfps.sort()
    print(f"after 5 s: lowest fps {lowfps[0]:.1f}, 5th lowest {lowfps[min(4,len(lowfps)-1)]:.1f}, median {lowfps[len(lowfps)//2]:.1f}; frames over 20 ms in the worst second: see max")
