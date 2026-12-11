"""Before and after, from the stress bench's rows (perf/stress2.csv): for each
scene, the first row tagged BEFORE and the last tagged AFTER, as an HTML
table for the dev log (or plain text with --text).
  python tools/perf/table.py baseline3 snapshot2 [--text]"""
import csv, os, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
before, after = sys.argv[1], sys.argv[2]
text = "--text" in sys.argv
rows = list(csv.DictReader(open(os.path.join(ROOT, "perf", "stress2.csv"), encoding="utf-8")))
scenes = []
for r in rows:
    if r["scene"] not in scenes:
        scenes.append(r["scene"])
b = {}
a = {}
for r in rows:
    if r["tag"] == before and r["scene"] not in b:
        b[r["scene"]] = r
    if r["tag"] == after:
        a[r["scene"]] = r

# (label, column, digits, better when higher)
cols = [
    ("lowest second, fps", "fps_min", 0, True),
    ("refreshes missed (a frame shown twice)", "missed", 0, False),
    ("worst whole frame (ms)", "frame_max", 0, False),
    ("whole frames over 20 ms", "f20", 0, False),
    ("whole frames over 33 ms", "f33", 0, False),
    ("game's own work, slowest 5% (ms)", "main_p95", 1, False),
    ("seconds with the game's own work over 16.7 ms", "over", 0, False),
    ("longest simulation step (ms)", "step_max", 0, False),
    ("game time lost (s)", "behind", 1, False),
    ("smoke behind its clock, most (s)", "plume_lag", 2, False),
]


def cell(r, c, d):
    # (Not counted before 11 Dec.)
    if r.get(c) in (None, ""):
        return "—"
    v = float(r[c])
    if c == "over":
        return f"{int(v)}/{int(float(r['secs']))}"
    return f"{v:.{d}f}"


out = []
if text:
    for s in scenes:
        if s in b and s in a:
            out.append(s + ": " + "; ".join(f"{lab} {cell(b[s], c, d)} -> {cell(a[s], c, d)}" for lab, c, d, _ in cols))
    print("\n".join(out))
    sys.exit()
out.append('<table class="perf">')
out.append("<tr><th>scene</th>" + "".join(f"<th>{lab}</th>" for lab, _, _, _ in cols) + "</tr>")
for s in scenes:
    if s not in b or s not in a:
        continue
    tds = []
    for lab, c, d, up in cols:
        if b[s].get(c) in (None, "") or a[s].get(c) in (None, ""):
            tds.append(f"<td>{cell(b[s], c, d)} → {cell(a[s], c, d)}</td>")
            continue
        x, y = float(b[s][c]), float(a[s][c])
        good = (y > x * 1.03) if up else (y < x * 0.97)
        bad = (y < x * 0.97) if up else (y > x * 1.03 and y - x > 0.5)
        cls = ' class="good"' if good else (' class="bad"' if bad else "")
        tds.append(f"<td{cls}>{cell(b[s], c, d)} → {cell(a[s], c, d)}</td>")
    out.append(f"<tr><td>{s}</td>" + "".join(tds) + "</tr>")
out.append("</table>")
print("\n".join(out))
