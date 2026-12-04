# Blinking: pixels that change and change back within two frames, over a
# run of pictures 1/60 s apart (logs/shot-*.png).
#   python blink.py <out.png> [label]
# Prints how many blink per frame, and writes a map: the last picture
# dimmed, blinking pixels in magenta (brighter = more often).
import glob, os, sys
from PIL import Image, ImageChops

out = sys.argv[1]
label = sys.argv[2] if len(sys.argv) > 2 else ''
here = os.path.dirname(os.path.abspath(__file__))
fs = sorted(glob.glob(os.path.join(here, '..', '..', 'logs', 'shot-*.png')))
ims = [Image.open(f).convert('RGB') for f in fs]
if len(ims) < 3:
    print('too few pictures', len(ims))
    sys.exit()
T = 24  # a change this big in any channel counts


def diff(a, b):
    # 255 where any channel differs by more than T.
    d = ImageChops.difference(a, b)
    r, g, bb = d.split()
    m = ImageChops.lighter(ImageChops.lighter(r, g), bb)
    return m.point(lambda v: 255 if v > T else 0)


def same(a, b):
    return ImageChops.invert(diff(a, b))


def count_px(m):
    return m.histogram()[255]


acc = Image.new('L', ims[0].size, 0)
per = []
mask = Image.new('L', ims[0].size, 255)
mask.paste(0, (1000, 0, ims[0].size[0], 60))
mask.paste(0, (0, 620, 360, ims[0].size[1]))
for i in range(1, len(ims) - 1):
    a, b, c = ims[i - 1], ims[i], ims[i + 1]
    ch = diff(b, a)
    bl = ImageChops.multiply(ch, same(c, a))
    if i + 2 < len(ims):
        d = ims[i + 2]
        bl2 = ImageChops.multiply(ImageChops.multiply(ch, diff(c, a)), ImageChops.multiply(same(d, a), same(c, b)))
        bl = ImageChops.lighter(bl, bl2)
    bl = ImageChops.multiply(bl, mask)
    per.append(count_px(bl))
    acc = ImageChops.add(acc, bl.point(lambda v: 50 if v else 0))
per_s = sorted(per)
print(label, 'frames', len(ims), 'blinking px per frame: median', per_s[len(per_s) // 2], 'max', max(per), 'total', sum(per))
base = ims[-1].point(lambda v: int(v * 0.35))
r, g, bb = base.split()
r = ImageChops.lighter(r, acc)
bb = ImageChops.lighter(bb, acc)
Image.merge('RGB', (r, g, bb)).save(out)
