"""Builds the game's own font files from data/blockfont.txt (the glyphs drawn block by block):
game/assets/fonts/dft-block.ttf (each glyph its own width) and dft-block-mono.ttf (all one width,
for figures in columns), and the soft cut of each (dft-block-soft*.ttf: every outer corner
chamfered and diagonal steps bridged, so the same letters read smoothly at text sizes; Benjamin,
23 Dec: "it's way too blocky right now"). Every block becomes a square in the outline, one font unit grid of 100
a block, 7 blocks to the em: at 14 px a block is exactly 2 pixels, at 21 px 3.

    python tools/blockfont_ttf.py

(Needs fontTools: pip install fonttools.)"""
import os
import sys
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
U = 100          # font units a block
EM = 7 * U       # 7 blocks to the em (a capital's height)
ASCENT, DESCENT = 8 * U, 2 * U


def read():
    glyphs, cur = {}, None
    for line in open(os.path.join(ROOT, "data", "blockfont.txt"), encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("# ") or not line.strip():
            continue
        if line.startswith("= "):
            name = line[2:]
            cur = " " if name == "space" else name
            glyphs[cur] = []
        else:
            glyphs[cur].append(line)
    return glyphs


def outline(rows):
    pen = TTGlyphPen(None)
    h = len(rows)
    for r, row in enumerate(rows):
        y0 = (h - 1 - r) * U
        x = 0
        while x < len(row):
            if row[x] != "#":
                x += 1
                continue
            x1 = x
            while x1 < len(row) and row[x1] == "#":
                x1 += 1
            # (Clockwise: filled, in TrueType.)
            pen.moveTo((x * U, y0))
            pen.lineTo((x * U, y0 + U))
            pen.lineTo((x1 * U, y0 + U))
            pen.lineTo((x1 * U, y0))
            pen.closePath()
            x = x1
    return pen.glyph()


def outline_soft(rows):
    """Each block its own outline, its outer corners cut (where both neighbours on that corner are
    empty), and a bridge across every diagonal step (two blocks touching only at a corner)."""
    pen = TTGlyphPen(None)
    h = len(rows)
    w = max(len(r) for r in rows)
    on = lambda c, r: 0 <= r < h and 0 <= c < len(rows[r]) and rows[r][c] == "#"
    k = int(U * 0.38)
    for r in range(h):
        for c in range(w):
            if not on(c, r):
                continue
            x0, y0 = c * U, (h - 1 - r) * U
            x1, y1 = x0 + U, y0 + U
            # Corners clockwise from bottom left; cut where both neighbours there are empty.
            bl = not on(c - 1, r) and not on(c, r + 1)
            tl = not on(c - 1, r) and not on(c, r - 1)
            tr = not on(c + 1, r) and not on(c, r - 1)
            br = not on(c + 1, r) and not on(c, r + 1)
            pts = []
            pts += [(x0, y0 + k), (x0 + k, y0)][::-1] if False else []
            # (Clockwise in TrueType: bottom left, up the left side, along the top, down the right.)
            pts += [(x0 + k, y0), (x0, y0 + k)] if bl else [(x0, y0)]
            pts += [(x0, y1 - k), (x0 + k, y1)] if tl else [(x0, y1)]
            pts += [(x1 - k, y1), (x1, y1 - k)] if tr else [(x1, y1)]
            pts += [(x1, y0 + k), (x1 - k, y0)] if br else [(x1, y0)]
            pen.moveTo(pts[0])
            for p in pts[1:]:
                pen.lineTo(p)
            pen.closePath()
            # Bridges over diagonal steps: to the block down-right and down-left.
            for dc in (1, -1):
                if on(c + dc, r + 1) and not on(c + dc, r) and not on(c, r + 1):
                    if dc == 1:
                        q = [(x1 - k, y0), (x1, y0 + k), (x1 + k, y0), (x1, y0 - k)]
                    else:
                        q = [(x0 - k, y0), (x0, y0 + k), (x0 + k, y0), (x0, y0 - k)]
                    # (Clockwise.)
                    q = [q[0], q[1], q[2], q[3]]
                    pen.moveTo(q[0])
                    for p in q[1:]:
                        pen.lineTo(p)
                    pen.closePath()
    return pen.glyph()


def build(mono, soft=False):
    g = read()
    order = [".notdef"] + ["g%04x" % ord(c) for c in g]
    cmap = {ord(c): "g%04x" % ord(c) for c in g}
    glyf, metrics = {".notdef": TTGlyphPen(None).glyph()}, {".notdef": (6 * U, 0)}
    for c, rows in g.items():
        name = "g%04x" % ord(c)
        w = len(rows[0])
        adv = 6 * U if mono else (w + 1) * U
        shift = max(0, (5 - w) // 2) * U if mono else 0
        pen = TTGlyphPen(None)
        gl = outline_soft(rows) if soft else outline(rows)
        if shift:
            from fontTools.pens.transformPen import TransformPen
            p2 = TTGlyphPen(None)
            gl.draw(TransformPen(p2, (1, 0, 0, 1, shift, 0)), None)
            gl = p2.glyph()
        glyf[name] = gl
        metrics[name] = (adv, shift)
    fam = ("DFT Block Mono" if mono else "DFT Block") + (" Soft" if soft else "")
    fb = FontBuilder(EM, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glyf)
    fb.setupHorizontalMetrics(metrics)
    fb.setupHorizontalHeader(ascent=ASCENT, descent=-DESCENT)
    fb.setupNameTable({"familyName": fam, "styleName": "Regular"})
    fb.setupOS2(sTypoAscender=ASCENT, sTypoDescender=-DESCENT, usWinAscent=ASCENT, usWinDescent=DESCENT, sCapHeight=7 * U, sxHeight=5 * U)
    fb.setupPost()
    # (One outline a glyph, its blocks merged: separate contours showed seams inside the strokes
    # when antialiased; the art critic, 23 Dec. Needs skia-pathops: pip install skia-pathops.)
    from fontTools.ttLib.removeOverlaps import removeOverlaps
    removeOverlaps(fb.font)
    out = os.path.join(ROOT, "game", "assets", "fonts", ("dft-block-mono" if mono else "dft-block") + ("-soft" if soft else "") + ".ttf")
    fb.save(out)
    print(out, len(g), "glyphs")


if __name__ == "__main__":
    build(False)
    build(True)
    build(False, True)
    build(True, True)
