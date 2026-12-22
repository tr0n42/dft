"""Builds the game's own font files from data/blockfont.txt (the glyphs drawn block by block):
game/assets/fonts/dft-block.ttf (each glyph its own width) and dft-block-mono.ttf (all one width,
for figures in columns). Every block becomes a square in the outline, one font unit grid of 100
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


def build(mono):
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
        gl = outline(rows)
        if shift:
            from fontTools.pens.transformPen import TransformPen
            p2 = TTGlyphPen(None)
            gl.draw(TransformPen(p2, (1, 0, 0, 1, shift, 0)), None)
            gl = p2.glyph()
        glyf[name] = gl
        metrics[name] = (adv, shift)
    fam = "DFT Block Mono" if mono else "DFT Block"
    fb = FontBuilder(EM, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glyf)
    fb.setupHorizontalMetrics(metrics)
    fb.setupHorizontalHeader(ascent=ASCENT, descent=-DESCENT)
    fb.setupNameTable({"familyName": fam, "styleName": "Regular"})
    fb.setupOS2(sTypoAscender=ASCENT, sTypoDescender=-DESCENT, usWinAscent=ASCENT, usWinDescent=DESCENT, sCapHeight=7 * U, sxHeight=5 * U)
    fb.setupPost()
    out = os.path.join(ROOT, "game", "assets", "fonts", "dft-block-mono.ttf" if mono else "dft-block.ttf")
    fb.save(out)
    print(out, len(g), "glyphs")


if __name__ == "__main__":
    build(False)
    build(True)
