"""The close-up blast bench: one 50 kt sapper on the Rubble asteroid, watched
from close in for 45 s at 1x, as the game plays (not taped: the frame's own
times are what is measured). The scene of the code review of 14 Dec 2026:
the frame's worst case is a blast seen close, where the ground repaints,
the smoke runs and the simulation publishes most.

  python tools/perf/blastbench.py --tag <name> [--mpp 0.3] [--kt 50] [--runs 1] [--exe path]

Prints the numbers and adds a row a run to perf/blastbench.csv. Numbers are
over the seconds from the blast to the end, from the game's own log.
"""
import argparse, csv, glob, json, os, statistics, subprocess, sys, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
GAME = os.path.join(ROOT, 'game')
PARTS = ["tile changes", "tile requests", "tile results", "tile placing", "drones", "dev panel", "fog", "lights and effects", "plant sway", "lava", "swarm view", "live ground"]


def run_once(exe, mpp, env_extra, kt='50'):
    # (The game writes its log beside its own source: another build of it,
    # kept elsewhere to measure against, writes there.)
    logs = os.path.join(os.path.abspath(os.path.join(os.path.dirname(exe), '..', '..', '..')), 'logs')
    before = set(glob.glob(os.path.join(logs, 'game-*.jsonl')))
    env = dict(os.environ, DFT_SAPPER_AT='62', DFT_SHOTS_REALTIME='1', **env_extra)
    args = [exe, '--corner', '--size', '1280x720', '--background', '--no-autosave', '--view', f'-420,-2500,{mpp}', '--test-sapper', kt, '--shots', '45']
    try:
        subprocess.run(args, cwd=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(exe)))), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=600, env=env)
    except subprocess.TimeoutExpired:
        return None
    new = sorted(set(glob.glob(os.path.join(logs, 'game-*.jsonl'))) - before, key=os.path.getmtime)
    return new[-1] if new else None


def read(log):
    rows = [json.loads(l) for l in open(log, encoding='utf-8') if l.strip()]
    names = next((r.get('parts') for r in rows if r.get('kind') == 'start' and r.get('parts')), PARTS)
    s = [r for r in rows if r.get('kind') == 'sample']
    # From the first second with a blast counted to the end, at 1x.
    i0 = next((i for i, r in enumerate(s) if (r['sim'].get('explosions') or 0) > 0), None)
    if i0 is None:
        return None
    w = [r for r in s[i0:] if r['sim'].get('speed') == '1x']
    if len(w) < 5:
        return None
    part = lambda name, key: [r[key][names.index(name)] for r in w if name in names]
    frames = sum(r['frames'] for r in w)
    out = {
        'seconds': len(w),
        'fps_avg': round(frames / max(sum(r.get('real_s', 1.0) for r in w), 1e-9), 1),
        'fps_min': round(min(r['fps'] for r in w), 1),
        'frame_p95_ms': round(statistics.mean(r['frame_ms']['p95'] for r in w), 1),
        'frame_max_ms': round(max(r['frame_ms']['max'] for r in w), 1),
        'main_avg_ms': round(statistics.mean(r['main_ms']['avg'] for r in w), 2),
        'main_max_ms': round(max(r['main_ms']['max'] for r in w), 1),
        'over_20ms': sum((r.get('frames_over') or {}).get('ms20', 0) for r in w),
        'over_33ms': sum((r.get('frames_over') or {}).get('ms33', 0) for r in w),
        'live_ground_avg': round(statistics.mean(part('live ground', 'parts_ms')), 2),
        'live_ground_max': round(max(part('live ground', 'parts_max_ms')), 1),
        'drones_avg': round(statistics.mean(part('drones', 'parts_ms')), 2),
        'drones_max': round(max(part('drones', 'parts_max_ms')), 1),
        'lights_avg': round(statistics.mean(part('lights and effects', 'parts_ms')), 2),
        'lights_max': round(max(part('lights and effects', 'parts_max_ms')), 1),
        'fog_avg': round(statistics.mean(part('fog', 'parts_ms')), 2),
        'render_avg_ms': round(statistics.mean((r.get('render_ms') or {}).get('avg', 0.0) for r in w), 2),
        'sim_cost_ms_per_game_s': round(statistics.mean(r['sim'].get('cost_ms', 0.0) for r in w), 1),
        'sim_step_max_ms': round(max(r['sim'].get('step_max_ms', 0.0) for r in w), 1),
        'publish_avg_ms': round(statistics.mean((r.get('sim_thread') or {}).get('publish_ms_avg', 0.0) for r in w), 2),
        'publish_max_ms': round(max((r.get('sim_thread') or {}).get('publish_ms_max', 0.0) for r in w), 1),
        'tiles_wait_ms_per_s': round(statistics.mean((r.get('tiles') or {}).get('wait_ms', 0.0) for r in w), 1),
        'live_backlog_max': max(r.get('live_backlog', 0) for r in w),
        'mem_gib': round(max((r.get('process') or {}).get('mem_gib', 0.0) for r in w), 2),
    }
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--tag', required=True)
    ap.add_argument('--mpp', default='0.3')
    ap.add_argument('--kt', default='50', help='the sapper\'s yield (kt)')
    ap.add_argument('--runs', type=int, default=1)
    ap.add_argument('--exe', default=os.path.join(GAME, 'target', 'release', 'dark-forest.exe'))
    ap.add_argument('--env', action='append', default=[], help='NAME=value, repeatable')
    a = ap.parse_args()
    env_extra = dict(e.split('=', 1) for e in a.env)
    path = os.path.join(ROOT, 'perf', 'blastbench.csv')
    for k in range(a.runs):
        log = run_once(a.exe, a.mpp, env_extra, a.kt)
        r = read(log) if log else None
        if not r:
            print(f'run {k + 1}: no result (log {log})')
            continue
        r = {'tag': a.tag if a.kt == '50' else f'{a.tag}@{a.kt}kt', 'when': time.strftime('%Y-%m-%d %H:%M'), 'mpp': a.mpp, 'log': os.path.basename(log), **r}
        new = not os.path.exists(path)
        with open(path, 'a', newline='', encoding='utf-8') as f:
            wtr = csv.DictWriter(f, fieldnames=list(r.keys()))
            if new:
                wtr.writeheader()
            wtr.writerow(r)
        print(f"run {k + 1} ({r['seconds']} s): fps avg {r['fps_avg']} min {r['fps_min']}; frame p95 {r['frame_p95_ms']} max {r['frame_max_ms']} ms; main avg {r['main_avg_ms']} max {r['main_max_ms']}; over 20 ms {r['over_20ms']}, over 33 ms {r['over_33ms']}")
        print(f"   parts avg (max): live ground {r['live_ground_avg']} ({r['live_ground_max']}), drones {r['drones_avg']} ({r['drones_max']}), lights {r['lights_avg']} ({r['lights_max']}), fog {r['fog_avg']}; render {r['render_avg_ms']}")
        print(f"   sim: {r['sim_cost_ms_per_game_s']} ms a game s, longest step {r['sim_step_max_ms']}; publish {r['publish_avg_ms']} (max {r['publish_max_ms']}); tile painters waited {r['tiles_wait_ms_per_s']} ms a s; live backlog max {r['live_backlog_max']}; memory {r['mem_gib']} GiB")


if __name__ == '__main__':
    main()
