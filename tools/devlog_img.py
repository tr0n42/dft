"""Copy screenshots into the dev log as compressed JPGs.

    python tools/devlog_img.py <src.png> <name> [x0,y0,x1,y1] [max_width]

Writes devlog/img/<name>.jpg (at most max_width wide, default 1600). The crop
box is in the source's pixels.
"""
import sys
from pathlib import Path
from PIL import Image

src, name = sys.argv[1], sys.argv[2]
box = None
mw = 1600
for a in sys.argv[3:]:
    if "," in a:
        box = tuple(int(v) for v in a.split(","))
    else:
        mw = int(a)
im = Image.open(src).convert("RGB")
if box:
    im = im.crop(box)
if im.width > mw:
    im = im.resize((mw, round(im.height * mw / im.width)), Image.LANCZOS)
out = Path(__file__).resolve().parent.parent / "devlog" / "img" / f"{name}.jpg"
out.parent.mkdir(parents=True, exist_ok=True)
im.save(out, "JPEG", quality=84, optimize=True, progressive=True)
print(f"{out.name} {im.width}x{im.height} {out.stat().st_size // 1024} KB")
