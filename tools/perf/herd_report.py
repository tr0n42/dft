"""Summarise tools/perf/herd.sh's runs (out/perf-herd/<mode>-<mpp>.txt/.jsonl): the Accumulators'
build time a frame (all in view), how many in view, one Accumulator's build, its split, and the
main thread and frame times, samples after 60 s."""
import glob, json, os, re, statistics as S, sys
d = sys.argv[1] if len(sys.argv) > 1 else 'out/perf-herd'
for f in sorted(glob.glob(os.path.join(d, '*.txt'))):
    name = os.path.basename(f)[:-4]
    tot, nvis, one, legs, chas = [], [], [], [], []
    for l in open(f, errors='ignore'):
        m = re.match(r'accprof: ([\d.]+) ms for (\d+) in view', l)
        if m:
            tot.append(float(m.group(1))); nvis.append(int(m.group(2)))
        m = re.match(r'accone: ([\d.]+) ms', l)
        if m:
            one.append(float(m.group(1)))
        m = re.match(r'accsplit: legs ([\d.]+) tendons\+chassis ([\d.]+)', l)
        if m:
            legs.append(float(m.group(1))); chas.append(float(m.group(2)))
    main, fr = [], []
    j = f[:-4] + '.jsonl'
    if os.path.exists(j):
        for l in open(j):
            o = json.loads(l)
            if o.get('kind') == 'sample' and o['t'] > 60:
                main.append(o['main_ms']['avg']); fr.append(o['frame_ms']['p95'])
    k = lambda a: f'{S.median(a):.2f}' if a else '-'
    print(f'{name:12s} all-in-view {k(tot)} ms ({k(nvis)} in view); one {k(one)} (legs {k(legs)}, chassis {k(chas)}); main {k(main)} ms; frame p95 {k(fr)} ms')
