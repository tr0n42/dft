---
name: no-clip-art
description: Benjamin hates smooth vector lines and alpha overlays ("ugly clip art"); effects must use the game's blocks, particle fx and lighting engine
metadata:
  type: feedback
---

Don't draw effects as smooth anti-aliased strokes, neon lines or soft alpha blobs pasted over the ground. Benjamin calls that "that ugly clip art we've been trying so hard to get rid of" (28 Nov, about the fissure charge's first version).

**Why:** it clashes with the game's hard-edged pixel-block look, and it reads as plastic next to the other blasts.

**How to apply:**
- Draw in hard-edged blocks on the world grid (`paint::cell_block`, or the `block` closure in drones.rs) using the shared heat palette.
- Use the shared effects: `fx::spark`; smoke and dust go through the smoke module (`fx::dust`/`fx::smoke` pour into it since 12 Dec).
- Make anything that glows do so through the lighting engine with `fx::emit`. Use small per-cell lights for thin seams; `fx::glow` blurs over about 14 m and makes thin lines vanish.

See [[sci-fi-blast-types]].

Exception, smoke (12 Dec): the smoke module's clouds keep hard-edged world blocks, but their opacity and shade blend smoothly (sixteenths, palette interpolated); stepped quarters and six shades read as "striation ... very artificial" and dither per block as "static". See [[smoke-look]].

Exception, cutters (13 Dec): the only machine drawn finer than the ground's 1 m grain: about a metre of quarter-metre cells, still hard-edged on the pixel grid ("the only unit type we violate the art rule for given how many we need to have and how small I meant for them to be"). Every other machine stays in 1 m blocks.
