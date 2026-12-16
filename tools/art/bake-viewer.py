"""Bake the unit viewer into a static folder that opens as a claude.ai artifact
(no viewer program running): every unit's block models and animations saved
ahead of time for a fixed set of options, the animations as 8-wide WebP grids.

Start the viewer first:  DFT_PREVIEW_PORT=8799 game/target/release/machineview.exe --serve
Then:                    python tools/art/bake-viewer.py out/viewer-static
and publish the folder (index.html, units.json, b/*).
"""
import glob, json, os, sys, urllib.request
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
S = "http://127.0.0.1:8799"
out = sys.argv[1]
os.makedirs(out + "/b", exist_ok=True)
def get(p):
    return urllib.request.urlopen(S + p, timeout=600).read()
def save(name, data):
    open(f"{out}/b/{name}", "wb").write(data); return len(data)
total = 0
units = json.loads(get("/units"))
baked = []
for u in units:
    if u["id"] == "hauler":
        u["controls"] = [
            {"id":"design","label":"Design","kind":"designs"},
            {"id":"up","label":"Upgrades","kind":"select","options":[["0","none"],["2","all at tier 2"],["4","all at tier 4"]],"value":"0"}]
        u["views"] = ["model","anim"]
        for d in range(12):
            for up in (0,2,4):
                t = "&".join(f"t{i}={up}" for i in range(5))
                q = f"unit=hauler&seed=77001&design={d}&fill=0.5&{t}"
                total += save(f"hauler-{d}-{up}.json", get("/model?" + q))
                total += save(f"hauler-{d}-{up}.png", get(f"/anim.png?{q}&mpp=0.15&frames=32"))
    elif u["id"] == "accumulator":
        # (The game's body seed, its first design; the five devices.)
        u["controls"] = [c for c in u["controls"] if c["id"] == "tier"]
        u["views"] = ["model", "anim"]
        for t in range(5):
            q = f"unit=accumulator&seed=2898652880&design=0&tier={t}"
            total += save(f"accumulator-{t}.json", get("/model?" + q))
            total += save(f"accumulator-{t}.png", get(f"/anim.png?{q}&mpp=0.6&frames=32"))
    elif u["id"] == "ship":
        u["controls"] = [{"id":"seed","label":"Ship number","kind":"select","options":[[str(i),str(i+1)] for i in range(6)],"value":"0"}]
        for s in range(6):
            q = f"unit=ship&seed={s}"
            total += save(f"ship-{s}.json", get("/model?" + q))
            total += save(f"ship-{s}.png", get(f"/anim.png?{q}&mpp=0.25&frames=24"))
    print(u["id"], "done", round(total/1e6,1), "MB", flush=True)
    baked.append(u)
open(f"{out}/units.json","w").write(json.dumps(baked))

# The animation strips as 8-wide grids (a strip is too wide for WebP).
for f in glob.glob(f"{out}/b/*.png"):
    n = 24 if "ship" in f else 32
    im = Image.open(f).convert("RGBA"); W, H = im.size; fw = W // n
    g = Image.new("RGBA", (fw * 8, H * (n // 8)))
    for i in range(n):
        g.paste(im.crop((i * fw, 0, (i + 1) * fw, H)), ((i % 8) * fw, (i // 8) * H))
    g.save(f[:-4] + ".webp", "WEBP", lossless=True, method=4)
    os.remove(f)

# The page: the live viewer's, reading the saved files.
src, dst = os.path.join(ROOT, "tools/art/machine-previewer.html"), f"{out}/index.html"
h = open(src, encoding="utf-8").read()
def rep(a, b):
    global h
    assert h.count(a) == 1, a
    h = h.replace(a, b)
rep('<title>Unit viewer</title>', '<meta name="viewport" content="width=device-width, initial-scale=1">\n<title>Unit viewer</title>\n<meta name="claude:search" content="A viewer for the game\'s units: pick a unit from a dropdown, turn its block model with the mouse and watch its looping animation. Dark page with a lit 3D block model and a pixel-art animation beside it.">')
rep('<p>Pick a unit, set its controls, and turn its block model with the mouse (scroll to zoom). <b>Regenerate</b> rereads <code>data/machines.toml</code> and makes it again. Its animation plays beside it. Every unit the game has is in the list.</p>',
    '<p>Pick a unit and its options, then drag its block model to turn it (scroll to zoom). Its animation plays beside it. This copy was saved from the viewer ahead of time, so it has a fixed set of options; the live viewer (machine-viewer.bat) makes any seed and setting.</p>')
rep('<button id="regen" class="main">Regenerate</button>', '')
rep('<label>Zoom <select id="ampp">', '<label class="hidden">Zoom <select id="ampp">')
rep('units = await (await fetch("/units")).json();', 'units = await (await fetch("units.json")).json();')
rep('const saved = localStorage.getItem("unit");', 'let saved = null; try { saved = localStorage.getItem("unit"); } catch (e) {}')
rep('localStorage.setItem("unit", unit.id);', 'try { localStorage.setItem("unit", unit.id); } catch (e) {}')
rep('// Every control as a query parameter (the unit\'s own, by id).',
    '// The saved file for the controls as set.\nfunction file() { return "b/" + [unit.id, ...unit.controls.map(c => $("c_" + c.id).value)].join("-"); }\n// Every control as a query parameter (the unit\'s own, by id).')
rep('img.src = `/anim.png?${params()}&mpp=${$("ampp").value}&frames=${anim.frames}`;', 'img.src = file() + ".webp";')
rep('c.width = img.width / anim.frames;\n    c.height = img.height;', 'c.width = img.width / 8;\n    c.height = img.height / (anim.frames / 8);')
rep('gg.drawImage(anim.img, anim.i * c.width, 0,', 'gg.drawImage(anim.img, (anim.i % 8) * c.width, Math.floor(anim.i / 8) * c.height,')
rep('const m = await (await fetch(`/model?${params()}`)).json();', 'const m = await (await fetch(file() + ".json")).json();')
rep('$("status").textContent = "couldn\'t reach the viewer: is its black window still open?";', '$("status").textContent = "couldn\'t load that one";')
rep('$("regen").onclick = () => regenerate(true);\n', '')
h = h.replace("  .hidden { display: none; }", "  .hidden { display: none; }\n  #view { max-width: 100%; height: auto; touch-action: none; }", 1)
open(dst, "w", encoding="utf-8").write(h)
