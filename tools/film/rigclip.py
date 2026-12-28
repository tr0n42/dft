"""A rig's clip from a tape (tools/film/tape.sh), turned so the ground's up is
up on screen, cropped round the view's middle, as an animated WebP (and its
middle frame as a PNG).

    python tools/film/rigclip.py <tape dir> <out.webp> <from s> <to s>
        [--w 640] [--h 400] [--fps 12] [--speed 1] [--up px] [--angle rad]

The rig's direction round the body comes from the tape's err.txt (DFT_RIGDBG=1
lines "rig ... a <rad> ...", the first rig's median), or --angle. The view
follows the rig (--rig), so the screen's middle is the rig; --up px shifts the
crop up the screen after turning (to frame what is over it).
"""
import csv, math, os, re, statistics, sys
from PIL import Image

def main():
    a = sys.argv[1:]
    if len(a) < 4:
        print(__doc__); sys.exit(1)
    tape, out, t0, t1 = a[0], a[1], float(a[2]), float(a[3])
    opt = {k: v for k, v in zip(a[4::2], a[5::2])}
    W, H = int(opt.get('--w', 640)), int(opt.get('--h', 400))
    fps = float(opt.get('--fps', 12))
    up = int(opt.get('--up', 0))
    ang = opt.get('--angle')
    if ang is None:
        angs = []
        for line in open(os.path.join(tape, 'err.txt'), encoding='utf-8', errors='ignore'):
            m = re.match(r'rig \S+ \S+ t\S+ state (\d+) a (-?[\d.]+)', line)
            if m and m.group(1) != '0':
                angs.append(float(m.group(2)))
        if not angs:
            sys.exit('no rig angle in err.txt (run with DFT_RIGDBG=1, or give --angle)')
        ang = statistics.median(angs)
    ang = float(ang)
    # Up on screen is +y in the world; the ground's up there is at `ang`.
    turn = math.degrees(ang) - 90.0
    # (Near the top of the map (DFT_TOP_START=1) it is left as drawn: turning the frames puts the
    # world's square cells on a slant.)
    if abs(turn) < 20 and '--turn' not in opt:
        turn = 0.0
    rows = list(csv.DictReader(open(os.path.join(tape, 'index.csv'))))
    frames = []
    times = []
    for r in rows:
        t = float(r['rel_s'])
        if t0 <= t <= t1:
            times.append(t)
            name = r['file']
            frames.append(os.path.join(tape, name))
    if not frames:
        sys.exit('no frames in that stretch')
    dt = (times[-1] - times[0]) / max(1, len(times) - 1) if len(times) > 1 else 0.1
    speed = float(opt.get('--speed', 1))
    step = max(1, round((1.0 / fps) * speed / max(dt, 1e-6)))
    imgs = []
    for f in frames[::step]:
        im = Image.open(f).convert('RGB')
        cx, cy = im.width / 2, im.height / 2
        # PIL turns anticlockwise for positive angles; the world's anticlockwise is the screen's too.
        if turn:
            im = im.rotate(-turn, resample=Image.NEAREST, center=(cx, cy))
        box = (int(cx - W / 2), int(cy - H / 2 - up), int(cx + W / 2), int(cy + H / 2 - up))
        imgs.append(im.crop(box))
    dur = int(1000 * dt * step / speed)
    imgs[0].save(out, save_all=True, append_images=imgs[1:], duration=dur, loop=0, quality=80, method=4)
    imgs[len(imgs) // 2].save(os.path.splitext(out)[0] + '.png')
    print(f'{out}: {len(imgs)} frames, {os.path.getsize(out) // 1024} KB, turned {turn:.1f} deg')

main()
