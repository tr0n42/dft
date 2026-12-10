## Art critic: conventional charge's rising cloud drawn as a fluid (trial, `fluid_smoke`)

**Verdict:** rework. The blocks, grain and palettes are right. But the density shading, which is why Benjamin chose the fluid, pins at SOOT's darkest step across most of the cloud. Dust shows as pale confetti, and the cloud fades out faster than it came in.

**Grade:** Real, so science says what is there (a ring-shaped cap, a stem, dust). I lead on how it is drawn at every grade. Where a finding touches what is there, I mark it.

What works: opaque blocks sit exactly on SOOT/DUST entries (the 1 kt cap at 22 s has 14 colours, all palette entries or sky blends). Blocks are 1 px at the ground's grain. The base follows the slope. Opacity is in quarters. Light comes through the shared field (plume.rs:1319-1328).

### Findings
1. [blocking] **Shading pinned at SOOT's darkest step, lit from below.**
   - 10 kt at 45 s (r4-10kt-frames/shot-045.00): the cap's core (box 570-610, 280-320; about 200 m square at 5 m a pixel) is 100% (69,56,51). Its two halves are 91% and 97% that colour.
   - 1 kt: the stem at 22 s is 82.5% that colour (box 625-665, 470-560). At 32-45 s the stem's base is a flat, hard-topped dark tent about 260x200 m (57-60% one colour). It reads as an object, not smoke.
   - The 10 kt underside (y 390-405) is (79,71,66)/(87,79,74), two steps lighter than the core, against "underside a step or two darker" (explosion-rules.md:263).
   - Cause: `over_cell` samples at a fixed 12/45/140 m (plume.rs:1053), and `shade_q = -shade*2.2` pushes tone 0.45 past the end of the palette, where `Palette::at` clamps it (plume.rs:1265-1271, look.rs:54). The texture terms (±0.35) can't pull it back. Bigger clouds go flatter.
   - This loses exactly what Benjamin chose the fluid for ("subtle changes in density", 9 Dec).
   - Fix: scale the shading with the cloud's own size, and limit it to +1/-2 steps so texture always moves the index.
2. [major] **Dust drawn as pale confetti.** plume.rs:1263 picks DUST or SOOT block by block. In 100 t at 22 s (box 590-630, 300-350), DUST (161,148,128) and (143,130,112) sit beside SOOT (74,64,59): 70-90 levels apart, not "a step either way" (art-style.md:22-25). The same pale figure shows in the 1 kt cap at 3-4 s. It is the brightest thing in the cloud, so it pulls the eye (§7, one focus). Fix: one joined ladder. SOOT's light end (97,92,89) already meets DUST's dark end (87,79,71), so the tint can move the index along it.
3. [major] **Fast out, ends as speckle.** I counted opaque palette pixels in each 1 kt frame:
   - The count builds from 1.5 s to about 28k px by 17 s.
   - It holds 27-28k until 41 s.
   - It falls to 0 by 53.5 s.

   That is about 16 s in and about 10 s out, against "fast in, slow out" (explosion-rules.md:261). From 50 to 52 s the cap is scattered single blocks (§7, one body). Cause: the fade multiplies a density that sits at or above KNOT_FULL 1.5 in the cores, and anything above 0.45 is fully opaque (plume.rs:1234, 1333). So nothing shows until the fade is far gone, and then the hole test (1242) clears it in seconds. Fix: fade a normalised density, so it thins visibly over at least 20 s.
4. [major] **The cloud updates at 20 Hz.** In r4-1kt-30fps-frames (18.0-19.3 s), the cap crop is pixel-identical to the frame before on 13 of 39 frames, while the ground changes every frame. The picture is rebuilt only when the fluid steps (plume.rs:33, 885-892); between steps it only shifts by whole blocks. art-style.md:62-66: "Anything that moves in steps reads as wrong."
5. [major] **A mirror-image cap with a seam.**
   - 10 kt at 32 and 45 s: two dark halves split by a lighter, straight vertical crease (box 625-645 mixes three steps; the halves are flat).
   - 1 kt at 22-32 s and 100 t at 14-32 s: twin lobes like a heart.

   I am extending the 9 Dec "weather balloon" ruling: one simple symmetric shape is a finding. `smoke_lean` only biases the rim knots (cine.rs:1107, 1173), and the two cores are always at ±core_x (cine.rs:1111). [The ring's two cores defer to science; the straight, even seam is how it is drawn, and that is art's call.]
6. [minor] **A lone puff.** 100 t at 22 s: a round ball about 25 px across hangs between the cap and the stem, so the cloud reads as three parts (art-style §4; 9 Dec, "blobs"). It is likely the stem's dust knots (cine.rs:1161-1163) rising alone.
7. [minor] **Off-palette colours in the hot knots.** 1 kt at 1.25 s: (129,43,23), (122,41,22), (136,45,24) are FIRE's (115,38,20) multiplied by `fz` (plume.rs:1282-1283), which still applies when q<0.85.
8. [minor] **A possible pop at the hand-off from the fireball.** At 1.0 s there are 2 opaque px; at 1.25 s there is a dark-red ball about 75 m across over the fireball. 4 fps can't settle whether it pops.

### Challenge
Light the cloud with a real pass from above, instead of three fixed-height samples. plume.rs:947-991 already carries the beam's light cell to cell through the fluid's density. Give it a sky source along the top of the grid. One pass would give:
- lit tops,
- shadowed undersides,
- lighter thin edges,
- dark, dense pockets inside,

all scaled to each cloud's own thickness, at any yield. The light becomes the density's own picture (Benjamin's 9 Dec "density-driven" ruling). It replaces findings 1's clamp and its fixed metres with one mechanism of the kind art-style.md §2 asks for.

### What I'd need to see
- A 60 fps capture of 18-20 s, to confirm finding 4 in play rather than at the 30 fps capture rate.
- 30 fps of 0.8-2 s, for finding 8.
- 10 kt at 45-60 s, to see how the big cloud fades.
- The ion plume at a matching zoom, to check the two share one look.

### Confidence
High on findings 1-3 and 7 (exact pixel counts, with code paths that explain them). Medium on finding 4 (the capture rate may exaggerate the cadence) and finding 5 (it reads that way to me as a shape).

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-conv-fluid-4\ (k45.png, h22.png, stem45.png, fadeout.png, seq.png, counts.txt).
