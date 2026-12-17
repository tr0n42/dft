"""Frames (PNG) to an animated GIF: gif.py <out.gif> <fps> <crop x0,y0,x1,y1 or ''> <width> <frames... or a folder of them>.
Keeps the blocks hard (nearest-neighbour scaling, one shared palette, no dithering)."""
import sys
from PIL import Image

out, fps, crop, width = sys.argv[1], float(sys.argv[2]), sys.argv[3], int(sys.argv[4])
import os
# (By time, not by name: frames before the blast are named shot--01.50.)
args = sys.argv[5:]
# (A folder: its shot-*.png, for more frames than a command line holds.)
if len(args) == 1 and os.path.isdir(args[0]):
    import glob
    args = glob.glob(os.path.join(args[0], "shot-*.png"))
paths = sorted(args, key=lambda f: float(os.path.basename(f)[5:-4]))
if not paths:
    sys.exit("no frames")
frames = []
for p in paths:
    im = Image.open(p).convert("RGB")
    if crop:
        im = im.crop(tuple(int(v) for v in crop.split(",")))
    if im.width != width:
        im = im.resize((width, round(im.height * width / im.width)), Image.NEAREST)
    frames.append(im)
# One palette for all the frames, from a strip of them, so colours don't
# shimmer from frame to frame.
strip = Image.new("RGB", (frames[0].width, frames[0].height * min(len(frames), 8)))
for k, f in enumerate(frames[:: max(1, len(frames) // 8)][:8]):
    strip.paste(f, (0, k * f.height))
pal = strip.quantize(colors=255, method=Image.MEDIANCUT)
qs = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in frames]
qs[0].save(out, save_all=True, append_images=qs[1:], duration=int(1000 / fps), loop=0, optimize=True)
import os
print(f"{out}: {len(qs)} frames, {os.path.getsize(out) // 1024} KB")
