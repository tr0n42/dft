"""Reads a tape (game/src/tape.rs: frames on the game's own clock, with
index.csv) so a take can be gone through at any speed and in any step.

  python tools/film/tape.py info <dir>
      what was kept: each stretch's times, how many frames, their step.
  python tools/film/tape.py pack <dir>
      PNG frames to JPEG (quality 92), a fifth the size; the index follows.
  python tools/film/tape.py activity <dir> [x0,y0,x1,y1] [--from s] [--to s]
      how much the picture changes from each kept frame to the next, a
      game second (mean change of a pixel, 0-255, over the region), as a
      trace down the page, and the moments it jumps: where to look.
  python tools/film/tape.py sheet <dir> <out.png> <from> <to> [--n 16 | --step s]
          [--crop x0,y0,x1,y1] [--cols 4] [--w 640]
      a contact sheet of that stretch, each frame marked with its time.
  python tools/film/tape.py gif <dir> <out.gif> <from> <to> [--speed 1]
          [--fps 12] [--crop ...] [--w 480]
      that stretch as a GIF played at <speed> times real (0.1: slow motion).
  python tools/film/tape.py frame <dir> <t> [--crop ...] [--zoom 2] <out.png>
      the frame nearest t, cropped and enlarged with hard pixels.
  python tools/film/tape.py colour <dir> <r,g,b> [--tol 40] [x0,y0,x1,y1]
      the share of the region within tol of a colour, frame by frame: when
      something of that colour (an orange glow) comes and goes.
"""
import csv, os, sys
from PIL import Image, ImageChops, ImageDraw, ImageStat


def load(d):
    rows = []
    with open(os.path.join(d, 'index.csv'), encoding='utf-8') as f:
        for r in csv.DictReader(f):
            p = os.path.join(d, r['file'])
            if not os.path.exists(p):
                j = p[:-4] + '.jpg'
                if os.path.exists(j):
                    p = j
                else:
                    continue
            rows.append((float(r['rel_s']), p, float(r['frame_ms']), float(r['wait_ms']), float(r['speed'])))
    return rows


def opt(args, name, default=None, conv=str):
    if name in args:
        i = args.index(name)
        v = conv(args[i + 1])
        del args[i:i + 2]
        return v
    return default


def box(s):
    return tuple(int(v) for v in s.split(',')) if s else None


def between(rows, a, b):
    return [r for r in rows if a - 1e-6 <= r[0] <= b + 1e-6]


def nearest(rows, t):
    return min(rows, key=lambda r: abs(r[0] - t))


def info(d):
    rows = load(d)
    if not rows:
        print('no frames'); return
    print(f'{len(rows)} frames, {rows[0][0]:.3f} to {rows[-1][0]:.3f} s')
    segs = []
    for i, r in enumerate(rows):
        step = round(rows[i][0] - rows[i - 1][0], 3) if i else None
        if segs and (step == segs[-1][0] or len(segs[-1][1]) == 1) and r[4] == segs[-1][1][0][4]:
            if len(segs[-1][1]) == 1:
                segs[-1][0] = step
            segs[-1][1].append(r)
        else:
            segs.append([None, [r]])
    for step, seg in segs:
        ms = sum(r[2] for r in seg) / len(seg)
        wait = sum(r[3] for r in seg) / len(seg)
        print(f'  {seg[0][0]:9.3f} to {seg[-1][0]:9.3f} s: {len(seg):5d} frames, one every {step or 0:.4f} game s, at {seg[0][4]}x; a frame took {ms:.1f} ms here, {wait:.1f} of it waiting for the simulation')


def pack(d):
    n = 0
    for f in sorted(os.listdir(d)):
        if f.startswith('t') and f.endswith('.png'):
            p = os.path.join(d, f)
            try:
                Image.open(p).convert('RGB').save(p[:-4] + '.jpg', quality=92)
            except Exception as e:
                print('skipped', f, e); continue
            os.remove(p); n += 1
    print(n, 'frames packed')


def small(p, crop, w=320):
    im = Image.open(p).convert('RGB')
    if crop:
        im = im.crop(crop)
    return im.resize((w, max(1, im.height * w // im.width)))


def activity(d, args):
    a = opt(args, '--from', None, float); b = opt(args, '--to', None, float)
    crop = box(args[0]) if args else None
    rows = load(d)
    rows = between(rows, a if a is not None else rows[0][0], b if b is not None else rows[-1][0])
    prev = None; out = []
    for t, p, *_ in rows:
        im = small(p, crop)
        if prev is not None:
            diff = sum(ImageStat.Stat(ImageChops.difference(im, prev[1])).mean) / 3.0
            dt = max(t - prev[0], 1e-6)
            out.append((t, diff, diff / dt))
        prev = (t, im)
    if not out:
        return
    # (Against the median rate round each moment: a jump is what stands
    # well over what was going on just before.)
    rates = [o[2] for o in out]
    top = max(rates)
    print(f'{"t (s)":>10} {"change":>8} {"a second":>9}')
    last_flag = -1e9
    for i, (t, diff, rate) in enumerate(out):
        w = sorted(rates[max(0, i - 12):i] or [rate])
        base = w[len(w) // 2]
        jump = rate > 3.0 * base + 0.02 * top and diff > 0.15
        every = max(1, len(out) // 120)
        if jump or i % every == 0:
            bar = '#' * int(50 * rate / top) if top > 0 else ''
            flag = ''
            if jump and t - last_flag > 0.5:
                flag = '  <-- jump'; last_flag = t
            print(f'{t:10.3f} {diff:8.3f} {rate:9.2f} {bar}{flag}')


def label(im, text):
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 8 + 7 * len(text), 14), fill=(0, 0, 0))
    d.text((4, 1), text, fill=(255, 255, 0))
    return im


def pick(rows, a, b, n=None, step=None):
    sel = between(rows, a, b)
    if step:
        out = []; t = a
        while t <= b + 1e-9:
            r = nearest(sel, t)
            if not out or out[-1] is not r:
                out.append(r)
            t += step
        return out
    n = n or 16
    if len(sel) <= n:
        return sel
    return [sel[round(i * (len(sel) - 1) / (n - 1))] for i in range(n)]


def sheet(d, args):
    n = opt(args, '--n', None, int); step = opt(args, '--step', None, float)
    crop = box(opt(args, '--crop')); cols = opt(args, '--cols', 4, int); w = opt(args, '--w', 640, int)
    out, a, b = args[0], float(args[1]), float(args[2])
    sel = pick(load(d), a, b, n, step)
    ims = []
    for t, p, *_ in sel:
        im = Image.open(p).convert('RGB')
        if crop:
            im = im.crop(crop)
        im = im.resize((w, im.height * w // im.width), Image.NEAREST if im.width < w else Image.BILINEAR)
        ims.append(label(im, f'{t:.3f} s'))
    if not ims:
        print('no frames there'); return
    rows_n = (len(ims) + cols - 1) // cols
    W = Image.new('RGB', (cols * w, rows_n * ims[0].height))
    for i, im in enumerate(ims):
        W.paste(im, ((i % cols) * w, (i // cols) * ims[0].height))
    W.save(out)
    print(out, W.size, f'{len(ims)} frames, {sel[0][0]:.3f} to {sel[-1][0]:.3f} s')


def gif(d, args):
    speed = opt(args, '--speed', 1.0, float); fps = opt(args, '--fps', 12.0, float)
    crop = box(opt(args, '--crop')); w = opt(args, '--w', 480, int)
    out, a, b = args[0], float(args[1]), float(args[2])
    sel = pick(load(d), a, b, step=speed / fps)
    ims = []
    for t, p, *_ in sel:
        im = Image.open(p).convert('RGB')
        if crop:
            im = im.crop(crop)
        im = im.resize((w, im.height * w // im.width))
        ims.append(label(im, f'{t:.2f} s').convert('P', palette=Image.ADAPTIVE, colors=128))
    if not ims:
        print('no frames there'); return
    ims[0].save(out, save_all=True, append_images=ims[1:], duration=int(1000 / fps), loop=0)
    print(out, f'{len(ims)} frames at {speed}x, {os.path.getsize(out) / 1e6:.1f} MB')


def frame(d, args):
    crop = box(opt(args, '--crop')); zoom = opt(args, '--zoom', 1, int)
    t, out = float(args[0]), args[1]
    r = nearest(load(d), t)
    im = Image.open(r[1]).convert('RGB')
    if crop:
        im = im.crop(crop)
    if zoom > 1:
        im = im.resize((im.width * zoom, im.height * zoom), Image.NEAREST)
    im.save(out)
    print(out, im.size, f'the frame at {r[0]:.3f} s')


def colour(d, args):
    tol = opt(args, '--tol', 40, int)
    rgb = tuple(int(v) for v in args[0].split(','))
    crop = box(args[1]) if len(args) > 1 else None
    rows = load(d)
    every = max(1, len(rows) // 150)
    print(f'{"t (s)":>10} {"share":>8}')
    for i, (t, p, *_) in enumerate(rows):
        if i % every:
            continue
        im = small(p, crop, 240)
        px = im.getdata()
        n = sum(1 for (r, g, b) in px if abs(r - rgb[0]) <= tol and abs(g - rgb[1]) <= tol and abs(b - rgb[2]) <= tol)
        share = n / len(px)
        print(f'{t:10.3f} {100 * share:7.2f}% {"#" * int(200 * share)}')


if __name__ == '__main__':
    if len(sys.argv) < 3:
        print(__doc__); sys.exit(1)
    cmd, d, rest = sys.argv[1], sys.argv[2], sys.argv[3:]
    {'info': lambda: info(d), 'pack': lambda: pack(d), 'activity': lambda: activity(d, rest), 'sheet': lambda: sheet(d, rest),
     'gif': lambda: gif(d, rest), 'frame': lambda: frame(d, rest), 'colour': lambda: colour(d, rest)}[cmd]()
