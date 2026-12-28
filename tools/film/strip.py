"""Frames of an animated WebP/GIF side by side: python tools/film/strip.py <in> <out.png> [n] [cols] [w]"""
import sys
from PIL import Image, ImageSequence, ImageDraw
src, out = sys.argv[1], sys.argv[2]
n = int(sys.argv[3]) if len(sys.argv) > 3 else 8
cols = int(sys.argv[4]) if len(sys.argv) > 4 else 4
w = int(sys.argv[5]) if len(sys.argv) > 5 else 480
fr = [f.convert('RGB') for f in ImageSequence.Iterator(Image.open(src))]
pick = [fr[round(i * (len(fr) - 1) / max(1, n - 1))] for i in range(n)]
h = round(pick[0].height * w / pick[0].width)
rows = (n + cols - 1) // cols
sheet = Image.new('RGB', (cols * w, rows * h))
for i, f in enumerate(pick):
    f = f.resize((w, h), Image.NEAREST)
    ImageDraw.Draw(f).text((4, 2), str(round(i * (len(fr) - 1) / max(1, n - 1))), fill=(255, 255, 0))
    sheet.paste(f, ((i % cols) * w, (i // cols) * h))
sheet.save(out)
print(out, len(fr), 'frames')
