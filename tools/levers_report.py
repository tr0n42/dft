"""Tables from the playthrough sweeps (out/levers/<name>/summary.txt, written by out/levers.sh).

    python tools/levers_report.py [out/levers] > docs/economy/levers-<date>.md

Each summary line holds one playthrough: its player, seed, whether and when it won, when it
reset the galaxy, its runs and capstones. Reported per sweep: the mean (and range) of the win
and reset hours, runs, and the capstones most chosen.
"""
import collections
import os
import re
import sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else "out/levers"

LINE = re.compile(r"^(?P<player>\S+)\s+seed (?P<seed>\d+)\s+(?:WON at\s+(?P<win>[\d.]+) h|not won)\s+runs (?P<runs>\d+)\s+wall\s+(?P<wall>[\d.]+) h\s+resets at (?P<reset>[\d.]+ h|-).*?capstones: (?P<caps>.*)$")


def read(path):
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            m = LINE.match(line.rstrip())
            if m:
                d = m.groupdict()
                out.append({
                    "player": d["player"],
                    "win": float(d["win"]) if d["win"] else None,
                    "reset": float(d["reset"].split()[0]) if d["reset"] != "-" else None,
                    "runs": int(d["runs"]),
                    "caps": [c.strip() for c in d["caps"].split(",") if c.strip() and c.strip() != "none"],
                })
    return out


def span(xs):
    xs = [x for x in xs if x is not None]
    if not xs:
        return "-"
    m = sum(xs) / len(xs)
    if len(xs) == 1 or max(xs) - min(xs) < 0.5:
        return f"{m:.0f}"
    return f"{m:.0f} ({min(xs):.0f}-{max(xs):.0f})"


def row(name, rs):
    won = sum(1 for r in rs if r["win"] is not None)
    caps = collections.Counter(c for r in rs for c in r["caps"])
    top = ", ".join(c for c, _ in caps.most_common(3))
    return f"| {name} | {span([r['win'] for r in rs])} | {won}/{len(rs)} | {span([r['reset'] for r in rs])} | {span([r['runs'] for r in rs])} | {top} |"


def main():
    if not os.path.isdir(ROOT):
        sys.exit(f"no {ROOT}")
    names = sorted(os.listdir(ROOT))
    head = "| | win (h) | won | reset (h) | runs | capstones chosen most |\n|---|---|---|---|---|---|"
    print("## Levers (the engaged player, 3 seeds each)\n")
    print(head)
    base = None
    for n in ["base"] + [n for n in names if n not in ("base", "profiles") and not n.startswith("special-")]:
        p = os.path.join(ROOT, n, "summary.txt")
        if os.path.exists(p):
            rs = read(p)
            if n == "base":
                base = rs
            print(row(n, rs))
    print("\n## Specialising (the engaged player's advisor with one branch first, 3 seeds each)\n")
    print(head)
    for n in [n for n in names if n.startswith("special-")]:
        p = os.path.join(ROOT, n, "summary.txt")
        if os.path.exists(p):
            print(row(n[len("special-"):], read(p)))
    p = os.path.join(ROOT, "profiles", "summary.txt")
    if os.path.exists(p):
        print("\n## Players (5 seeds each)\n")
        print(head)
        by = collections.OrderedDict()
        for r in read(p):
            by.setdefault(r["player"], []).append(r)
        for k, rs in by.items():
            print(row(k, rs))


main()
