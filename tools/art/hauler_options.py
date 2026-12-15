"""The hauler options side by side, drawn by the machine viewer
(game/target/release/machineview.exe) with each option's numbers:
out/hauler-options.png. Run by hauler-options.bat."""
import os, subprocess, sys
from PIL import Image, ImageDraw

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
EXE = os.path.join(ROOT, 'game', 'target', 'release', 'machineview.exe')
OPTS = [
    ('0', 'hauler.style=0', 'TODAY (13 Dec design)'),
    ('1', 'hauler.style=1', 'OPTION 1: today\'s shape, the storage ships\' light and dark'),
    ('2', 'hauler.style=2', 'OPTION 2: the side-on redesign'),
    ('3', 'hauler.style=2,hauler.scale=1.3', 'OPTION 3: the side-on redesign, organs 1.3x bigger'),
    ('4', 'hauler.style=3', 'OPTION 4 (the game\'s default now): face-on, from a block model (its turns: out/hauler-options/4/turns.png)'),
]
rows = []
for key, sets, label in OPTS:
    out = os.path.join(ROOT, 'out', 'hauler-options', key)
    subprocess.run([EXE, '--out', out, '--set', sets], check=True, stdout=subprocess.DEVNULL)
    sheet = Image.open(os.path.join(out, 'sheet.png')).convert('RGB')
    anim = Image.open(os.path.join(out, 'anim.png')).convert('RGB')
    close = sheet.crop((0, 578, 1600, 908))          # six designs at 0.1 m a pixel
    turns = anim.crop((0, 600, 1600, 750))           # turning, 0.25 m a pixel
    far = sheet.crop((0, 1238, 1600, 1428))          # all at 0.4 and 1.5 m a pixel
    block = Image.new('RGB', (1600, 330 + 150 + 190 + 24), (10, 11, 14))
    d = ImageDraw.Draw(block)
    d.text((8, 4), label + '   (top: 0.1 m a pixel; middle: turning, 0.25; bottom: 0.4 and 1.5)', fill=(255, 230, 90))
    block.paste(close, (0, 24)); block.paste(turns, (0, 24 + 330)); block.paste(far, (0, 24 + 480))
    rows.append(block)
W, H = 1600, sum(r.height for r in rows)
sheet = Image.new('RGB', (W, H), (10, 11, 14))
y = 0
for r in rows:
    sheet.paste(r, (0, y)); y += r.height
dest = os.path.join(ROOT, 'out', 'hauler-options.png')
sheet.save(dest)
print('wrote', dest)
