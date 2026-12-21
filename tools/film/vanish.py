"""Finds things that vanish while the view pans (cull faults): for a tape taken with
--view x,y,mpp --pan amp,period (tools/film/tape.sh, every frame kept), each frame is shifted
by the pan's known move and compared with the next; bright pixels of the earlier frame with
nothing bright within R px in the next are marks of something gone. Marks at the same place
frame after frame (the star layer drifting at its own rate) are dropped; what is left is a
moment something disappeared, with its size and where.

  python tools/film/vanish.py out/tape/<name> x,y,mpp amp,period [radial]
  (radial: the pan was DFT_PAN_RADIAL, up and down. VANISH_R=n: how far in px a thing may move
  from one kept frame to the next and still count as the same, 5 by default.)

Written 21 Dec 2026 to catch the Accumulator's couriers vanishing mid-screen (cull.rs).
Needs numpy, Pillow and scipy. The tape's frames must be PNG (KEEP_PNG=1).
"""
import sys, csv, os, math
import numpy as np
from PIL import Image
from scipy import ndimage
d = sys.argv[1]; vx, vy, mpp = map(float, sys.argv[2].split(',')); amp, period = map(float, sys.argv[3].split(','))
radial = len(sys.argv) > 4 and sys.argv[4] == 'radial'
R = int(os.environ.get('VANISH_R', '5'))  # (VANISH_R: how far a thing may move a frame, px)
r = math.hypot(vx, vy)
side = (vx / r, vy / r) if radial else (-vy / r, vx / r)
def view(t):
    s = amp * math.sin(2 * math.pi * t / period)
    return vx + side[0] * s, vy + side[1] * s
rows = list(csv.DictReader(open(os.path.join(d, 'index.csv'))))
prev = None
last_c = []
foot = np.ones((2 * R + 1, 2 * R + 1), bool)
for row in rows:
    p = os.path.join(d, row['file'])
    if not os.path.exists(p): continue
    img = np.asarray(Image.open(p).convert('L'), dtype=np.int16)
    t = float(row['game_s'])
    bright = img > 75
    if prev is not None:
        pb, pt = prev
        (ax, ay), (bx, by) = view(pt), view(t)
        dx = int(round(-(bx - ax) / mpp)); dy = int(round((by - ay) / mpp))
        H, W = img.shape
        sh = np.zeros_like(pb)
        ys0, ys1 = max(0, dy), min(H, H + dy); xs0, xs1 = max(0, dx), min(W, W + dx)
        sh[ys0:ys1, xs0:xs1] = pb[ys0 - dy:ys1 - dy, xs0 - dx:xs1 - dx]
        near = ndimage.binary_dilation(bright, structure=foot)
        lost = sh & ~near
        lost[550:, :360] = False; lost[:90, 980:] = False; lost[680:, :160] = False
        # keep only the margin-free inside (things leaving the window are fine)
        lost[:, :max(0, dx) + 2] = False; lost[:, W + min(0, dx) - 2:] = False
        lab, n = ndimage.label(ndimage.binary_dilation(lost, iterations=3))
        if not n: last_c = []
        if n:
            sizes = ndimage.sum(lost, lab, range(1, n + 1))
            objs = ndimage.find_objects(lab)
            big = [(int(s), o) for s, o in zip(sizes, objs) if s >= 6]
            cs = [((o[1].start + o[1].stop) / 2, (o[0].start + o[0].stop) / 2) for _, o in big]
            rad = math.hypot(dx, dy) + 4
            keep = [b for b, c in zip(big, cs) if not any(math.hypot(c[0] - q[0], c[1] - q[1]) < rad for q in last_c)]
            last_c = cs
            big = keep
            if big:
                tot = sum(s for s, _ in big)
                desc = ' '.join(f"{s}px@({o[1].start},{o[0].start})" for s, o in sorted(big, key=lambda z: -z[0])[:5])
                print(f"{row['file']} shift=({dx},{dy}) lost={tot} {desc}")
    prev = (bright, t)
