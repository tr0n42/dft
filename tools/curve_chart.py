"""The climb, one line a player: the largest body eaten so far in the galaxy against wall hours
(out/levers/profiles/<player>-<seed>.csv, from bin playthrough).

    python tools/curve_chart.py [out/levers/profiles] [seed] [out.png]

A static image for the dev log: dark surface, the categorical slots in their fixed order (the
dataviz skill's validated default), 2 px lines, each line named at its end, a ring where the
galaxy was reset.
"""
import csv
import math
import os
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

ROOT = sys.argv[1] if len(sys.argv) > 1 else "out/levers/profiles"
SEED = sys.argv[2] if len(sys.argv) > 2 else "1"
OUT = sys.argv[3] if len(sys.argv) > 3 else "out/curve.png"

PLAYERS = ["cruise", "optimizer", "engaged", "gambler", "hands-off", "casual"]
# The validated categorical slots, dark steps, in order (slot 1 first).
SLOTS = ["#338ced", "#e76624", "#00a888", "#d28e05", "#e24d8b", "#0aac23"]
SURFACE = "#191919"
INK = "#e6e1d6"
DIM = "#8c877d"
GRID = "#2c2c2c"
# Class floors (kg of a 1 m slice at the class's smallest radius and middling density).
CLASSES = [("asteroid", 1.2e8), ("planetoid", 5.5e10), ("moon", 3.5e13), ("planet", 1.5e16), ("super-earth", 2.3e18), ("giant rock", 8.5e18)]

fig, ax = plt.subplots(figsize=(12, 6.4), dpi=110)
fig.patch.set_facecolor(SURFACE)
ax.set_facecolor(SURFACE)
ends = []
for player, col in zip(PLAYERS, SLOTS):
    path = os.path.join(ROOT, f"{player}-{SEED}.csv")
    if not os.path.exists(path):
        continue
    xs, ys, resets = [], [], []
    best, galaxy = 0.0, 0
    with open(path, encoding="utf-8") as f:
        for r in csv.DictReader(f):
            g = int(r["galaxy"])
            if g != galaxy:
                resets.append((xs[-1], ys[-1]))
                best, galaxy = 0.0, g
            if r["core_s"]:
                best = max(best, float(r["mass_kg"]))
            if best > 0:
                xs.append(float(r["wall_h"]))
                ys.append(math.log10(best))
    ax.plot(xs, ys, color=col, linewidth=2.0, solid_capstyle="round")
    for x, y in resets:
        ax.scatter([x], [y], s=70, facecolors=SURFACE, edgecolors=col, linewidths=2.0, zorder=3)
    ends.append([xs[-1], ys[-1], player, col])
# Names at the line ends, nudged apart where they'd collide.
ends.sort(key=lambda e: e[0])
# (Ends close in time share a column of labels, one under the next, each with a short leader.)
k = 0
for i, (x, y, name, col) in enumerate(ends):
    k = k + 1 if i > 0 and x - ends[i - 1][0] < 20 else 0
    ax.annotate(f"{name}  {x:.0f} h", (x, y), xytext=(10, -8 - 17 * k), textcoords="offset points", color=INK, fontsize=10, va="center",
                arrowprops=dict(arrowstyle="-", color=col, linewidth=1.0, shrinkA=0, shrinkB=3))
    ax.scatter([x], [y], s=36, color=col, zorder=4, edgecolors=SURFACE, linewidths=2.0)
for name, kg in CLASSES:
    y = math.log10(kg)
    ax.axhline(y, color=GRID, linewidth=1.0, zorder=0)
    ax.text(150 if kg > 1e17 else 118, y + 0.12, name, color=DIM, fontsize=9, ha="left", bbox=dict(facecolor=SURFACE, edgecolor="none", pad=1.0))
ax.set_xlabel("wall hours (game running, speed-ups used)", color=DIM)
ax.set_ylabel("largest body eaten in the galaxy (kg, log10)", color=DIM)
ax.tick_params(colors=DIM)
for s in ax.spines.values():
    s.set_color(GRID)
ax.set_title("The climb to a rock world 5x Earth's width, six players (fast model, seed %s); rings: the galaxy reset" % SEED, color=INK, fontsize=11, loc="left")
ax.set_xlim(0, max(e[0] for e in ends) * 1.18)
fig.tight_layout()
fig.savefig(OUT, facecolor=SURFACE)
print(OUT)
