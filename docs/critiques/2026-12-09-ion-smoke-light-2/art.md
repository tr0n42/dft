## Art critic: ion cannon plume, mouth ejecta, beam light through smoke (build)

**Verdict:** rework. Benjamin's main ask for this round is a flashlight through smoke that does not look like a fatter beam. It does not show at 3 m or 6 m, it is a one-block fringe at 20 m, and at 60 m it is blue confetti. The plume is also a patchwork of different block grains.

**Grade:** Real physics, never built. So science says what is there (vapour, a thermal, glass), and spectacle leads where the physics leaves it open. I am in charge of how all of it is drawn: blocks, palettes, painters, light and motion.

### Findings
1. [blocking] **The lit smoke is missing or reads as a fatter beam.** I counted blue pixels (b > r+50, b > g+15) per row in the full-size frames at 18 s, comparing rows above the plume (beam alone, y=20 and 60) with rows inside it (y=200 to 420):
   - 3 m: 6 to 7 px above, 6 to 8 px inside. No lit smoke at all.
   - 6 m: 6 to 8 above, 5 to 11 inside. None.
   - 20 m: 22 px wide above, 27 to 36 px wide inside, so a fringe of about one smoke block a side. That is a fatter beam.
   - 60 m: lit blocks spread over 80 to 120 px, but as scattered single blocks (crops w60-18-plume.png and w60-10-mouth.png).

   Cause: in game/src/look.rs:457-462 the light falls off over 2.5×`sh.w` with `w = width_m*k_beam` (game/src/ion.rs:185). For a 3 to 6 m beam that is under one smoke block (6 to 8 m), so only the blocks the beam already covers get lit. Make the falloff at least 3 to 4 smoke blocks (`m`) whatever the width, and scale the strength, not the reach, with the beam's width.
2. [major] **The light dither jumps hue, not value.** At look.rs:463 each block rolls ±0.5 of a level, so in the falloff zone neighbouring blocks flip between grey-brown smoke and steel-blue `ION[3]`. A dither a step either way is meant to stay within one palette; here it crosses palettes, so the lit zone reads as glitter rather than lit volume (art-style.md §7, "One body"). Blend toward ION a value step at a time from the block's own smoke colour.
3. [major] **The light is a second lighting engine.** The smoke is recoloured inside `look::cloud` (look.rs:455-475) and never goes through `fx::emit` (art-style.md:31). Meanwhile the real light pass washes the ground white:
   - 81 to 183 pure-white (≥250) pixels at the mouth in every 20 m and 60 m frame (4, 10 and 18 s).
   - At 60 m, 10 s, white runs x 586-701, about 230 m of slope.

   The two do not agree: white ground sits next to grey smoke a block away. The washed-out ground also breaks "pure white only for the hottest instant" (it lasts 20 s) and "One focus". The cause is stacked emits at ion.rs:99, 103, 324, 331 and 336.
4. [major] **The plume is a mosaic of grains.** Each thermal picks its own block size (`blocks` 16k or 9k, a separate `grain_r`, ion.rs:224-225), so overlapping thermals draw on misaligned grids:
   - Horizontal runs of one colour inside the plume come out as 1, 2, 3 and 4 px together (6 m, 30 s: 3 px ×7982, 2 px ×3228, 4 px ×1395).
   - Half-blocks show where lobes overlap (w6-30-lobe6x.png).
   - The smoke blocks are 3 to 4 px (6 to 8 m) against ground drawn 1 px (2 m) a cell.
   - At 4 s the surge puff (1 px blocks) sits beside thermals with 3 to 4 px blocks (w20-04-mouth.png, w60-04-steam.png).

   Use one grain per beam's plume, set once by the whole plume's reach, so every thermal shares one grid (explosion-rules.md §2 rules 2 and 13).
5. [major] **The plume and the ground surge are two different materials.** The thermals use `FIRE` cooling to its smoke greys (ion.rs:215), while the surge beside them is pale beige `DUST`-like (w60-04-steam.png). The file's own header says "fire cooling to dust". As drawn, the event reads as parts. Hand the thermals over to `DUST` once they have cooled.
6. [minor] **Mouth ejecta is noise, not mass.** Benjamin's "lots of material blasting out" shows as faint 1 px pink and grey specks (w3-10-specks.png). Their colours are hard-coded at ion.rs:97-98 and 102 (`[255,210,140]`, `[255,200,120]`) and the steam at ion.rs:107 (`[235,238,242]`); none of them is a palette entry. Take them from `FIRE` and `STEAM`, and draw the ejecta as `look::puff` clumps.
7. [minor] **The shading from above is applied after the beam light** (look.rs:479-482). The underside of a beam-lit block is darkened a step, so the beam's light gets dimmed by the sky's shadow. Skip that shading where the block is lit by the beam.
8. [minor] **At 30 s there is nothing left at the mouth.** The plume has lifted 30 to 60 px off the ground, and a lone runner puff floats beside it as a separate piece (w6-30.png). That works against "Consequence". Leave a low smoke and steam skirt at the mouth that fades over 10 to 20 s.

### Challenge
Light the smoke through the one light pass. Let `look::cloud` read the `fx` light map at each block and step the block up its own palette, with an ION tint, by that block's light level, weighted by the smoke's thickness as now. The ion cannon then only places `fx::emit` points along its beam above the ground (today the loop at ion.rs:327 covers only the shaft below ground). This brings four gains:
- the reach comes from the emitter radius, so it can be set to a few blocks at any beam width (fixes finding 1);
- the steps are value steps in the light pass's own bands, not hue confetti (finding 2);
- the ground and the smoke are lit by one source, so they agree (finding 3);
- every weapon's smoke is lit by its own fireball for free, which is the "one engine" rule paying off.

### What I'd need to see
- A 10 fps strip, 8 to 14 s, at 6 m and 60 m, to judge pops and how thermals are born, and whether the lit dither shimmers from frame to frame.
- A frame at 6 m after fixing finding 1.
- A light-map debug view (fx hidden flags), to settle whether the light at w3 reaches more than the 3 m skin below the mouth. Rows 482-494 of w3 at 10 s show tinted blocks up to about 20 px below the surface, but I could not tell open crater from rock.

### Confidence
High on findings 1, 3 and 4: they are measured in pixels and traced to lines of code. Medium on findings 5 and 8, which are judgements of how the plume reads. I could not judge motion from four frames 6 to 12 s apart.

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ionlit2\
