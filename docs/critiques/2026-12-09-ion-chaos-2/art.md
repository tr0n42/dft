## Art critic: ion cannon smoke, ejecta, lightning and beam light (55291c6)

**Verdict:** rework. The plume is now on the world's grain, but the light in it is drawn at a coarser grain, in off-palette colours, and blinks for one frame. The lightning and the shaft's afterglow are thin one-block lines. And the plume still reads as one rounded mass.

**Grade:** Real physics, never built. Science and spectacle decide what is there. Art leads on how all of it is drawn (blocks, palettes, painters, light, motion), so every finding below is mine to call.

### Findings
1. [blocking] **Light in the smoke uses the light map's 8 m cells, not the plume's 2 m blocks.** At 2.0 m/px, `fx.rs:527` gives g = ceil(sqrt(2562×1442/70000)) = 8 m, which is 4 px. `plume_field` samples the map per cell (`ion.rs:401`), and the air haze is laid on the same grid. So the lit smoke shows 4-px tiles over 1-px smoke, and the light covers the plume's texture instead of taking its shape.
   - `out/gif/ion-w6-end-frames/shot-019.60.png`: a disc about 130 px across appears with concentric stepped rings, centred around (680,330). It is gone at 19.70, a one-frame pop. Changed pixels between frames: 10,560 at 19.6 and 10,728 at 19.7, against about 1,300 in quiet frames. Almost no bolt is visible with it (15 near-white px, at the beam's face). This is a soft disc made of blocks, which the rules ban (docs/art-style.md §1).
   - Colours in it are (163,172,163), (165,177,172) and (176,186,178): grey-green, not ION blue. The cause is per-channel banding (`fx.rs:634`, `643`).
   - The same look appears in the w6 frame at 18 s (crop `out/critic-tmp/art-ionchaos2/w6_18_light.png`).
   - Fix: light the smoke at its own grain, keep the light's hue and step only its brightness, and give a bolt's light an envelope of at least 3 frames.
2. [major] **The beam lights almost none of its smoke at 6 and 20 m.** I profiled rows across the plume at 18 s, marking pixels where blue exceeds red by more than 10. At w6 (y 200, 300) and w20 (y 330, 400), the tint is only on the beam's own pixels. Only w60 shows a fringe, 2 to 3 cells wide. The reach is 3×bw (`ion.rs:545`), which is 18 m at w6, about two light cells. Benjamin's "flashlight through smoke" doesn't show at the common widths.
3. [major] **Still one rounded mass, with a membrane edge.**
   - w6 at 18 s: one connected body about 270×330 px with a single round hole. w60 at 22 s: one body about 500×400 px. The 3 to 5 jets (`ion.rs:248-261`) merge, because the summed density is cut at a single 0.3 threshold.
   - The inside is two flat tones: (107,97,87) on 774 px against (125,115,99) on 137 px in an 80×120 crop at 11.5 s. There are only two noise octaves (`ion.rs:357-358`), against up to six in `look::cloud` (look.rs:415-421).
   - A translucent band of even width, 3 to 4 px, rims every edge and hole (crop `hole.png`). That reads as a balloon's skin.
   - Taste, 9 Dec ("far more chaotic"; "weather balloon"): this is not broken, churning, many-directional masses.
4. [major] **A second cloud painter.** `plume_field` (`ion.rs:302-416`) copies `look::cloud`: its own noise, its own lighting from above, and its own copy of the light catch with 0.85/0.32 typed in (`ion.rs:404-405`) instead of `SMOKE_CATCH`/`SMOKE_CAP`. The rule is one painter per kind of thing (explosion-rules §2.7). Move the summed field into look.rs (`look::field`), sharing `cloud`'s cell colouring.
5. [major] **The lightning is drawn as thin lines.** `ion.rs:840-848` steps one block per grid cell, so the bolt is 1 px wide at 2 m/px, in pure white (`ION[0]`). The beam beside it is 3 px. The bolt also runs past the smoke into open sky (`w6_18_light.png`, upper right). Draw it as a chain of `look::puff` at least 2 blocks wide with ION dithering, and keep its ends where the smoke is thick.
6. [major] **The shaft's afterglow is two lines drawn to a fixed shape.** `ion.rs:757-771` puts `cell_block_over` at ±(w/2+0.5) from the beam's axis without reading the ground (crop `shaft22.png`: two 1-px yellow lines). This breaks §2.12 (effects take the ground's real shape). I'm extending the 9 Dec ruling that a mark is the ground itself lit: the glass cells should glow through the existing ground-glow path (`fx.rs:587`).
7. [minor] **White at the beam's face for the whole burn at 60 m.** Near-white px (all channels above 235) in the mouth region: 1,265 at 10 s and 1,093 at 18 s. White is for the hottest instant only. Use ION's second step between pulse peaks.
8. [minor] **10 kt check.** The 1, 20 and 40 s frames match before and after. At 5 s, the fireball's yellow heart is gone in `now` (crop `smoke5.png`). The catch is gated to cooled smoke (look.rs:466), so this may be run-to-run variation. I can't tell.

What works: the plume's blocks are 1 px (2 m), the ground's grain. The blobs are on the grid and in FIRE colours.

### Challenge
Light the smoke by its own density, not the light map. `plume_field` already holds the density grid. For each cell, sum the density from the beam's edge out to that cell (optical depth) and step the lit level down ION by exp(-depth). The light then sits at the smoke's own grain and follows its holes, and clumps cast shadows: shafts and gaps of blue, which is the flashlight look. Reach grows with the beam's width with no extra rule, and it can't make a disc or a second copy of the beam. Build it into fx as an occluded mode of the shared light pass, so there is still one engine.

### What I'd need to see
- The 10 kt 5 s frame from the same seed, before and after.
- A frame sequence of one bolt's whole life.
- w20 frames at 0.1 s steps.

### Confidence
High on findings 1, 4, 5 and 6 (pixel crops and code lines). Medium on finding 3's reading of "chaotic", and low on finding 8.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ionchaos2\.
