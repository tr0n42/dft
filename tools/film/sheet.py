# A contact sheet of logs/shot-*.png (from the game's --shots), each labelled
# with its game second after the blast: python sheet.py out.png [cols] [width]
import glob, os, sys
from PIL import Image, ImageDraw

here = os.path.dirname(os.path.abspath(__file__))
logs = os.path.join(here, '..', '..', 'logs')
out = sys.argv[1]
cols = int(sys.argv[2]) if len(sys.argv) > 2 else 4
w = int(sys.argv[3]) if len(sys.argv) > 3 else 640
# (By time, not by name: shots before the blast are named shot--01.50.)
files = sorted(glob.glob(os.path.join(logs, 'shot-*.png')), key=lambda f: float(os.path.basename(f)[5:-4]))
if not files:
    sys.exit('no shots')
ims = []
for f in files:
    im = Image.open(f).convert('RGB')
    h = int(im.height * w / im.width)
    im = im.resize((w, h))
    t = os.path.basename(f)[5:-4]
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 92, 18], fill=(0, 0, 0))
    d.text((4, 3), f't+{float(t):.2f}s', fill=(255, 255, 0))
    ims.append(im)
rows = (len(ims) + cols - 1) // cols
h = ims[0].height
sheet = Image.new('RGB', (cols * w, rows * h))
for i, im in enumerate(ims):
    sheet.paste(im, ((i % cols) * w, (i // cols) * h))
sheet.save(out)
print(out, len(ims), 'shots')
