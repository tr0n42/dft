## Art critic: ion cannon smoke, ejecta, beam light in smoke (2395a75)

**Verdict:** pass with changes. The fluid smoke is a good base and fits Benjamin's 9 Dec ruling. The beam's light in it twinkles and reads as blue confetti, and the smoke has internal seams and a grain that jumps at 60 m.

**Grade:** real physics, never built. Science decides what is there (how much smoke, whether there is lightning, the ejecta), and I defer on those. I lead on how it is drawn (blocks, palettes, light, motion) at every grade.

### Findings
1. [blocking] **The beam's light in the smoke twinkles.** In r12-w60 frames 12.00 to 12.30 (crop x 680-760, y 300-400), the brown mottle stays put but the blue specks rearrange every 0.1 s. Measured outside the beam column, only 33-38% of blue blocks are still blue one frame later (frames 10, 11, 12, 13 s). That breaks "nothing pops, nothing blinks" (art-style.md:68) and the 4 Dec ruling against shimmer. The cause is `roll = ((tex * 17.3).fract())` (plume.rs:820): multiplying by 17.3 turns tiny drifts in the carried texture into a full reshuffle. Fix: pick which blocks are lit with a per-block key that is stable over time and travels with the gas, and change the light only gradually.
2. [major] **Lit smoke is flat confetti, not lit smoke.** Every lit block is swapped for a flat `ION[3]` (89,140,217) or `ION[2]`, whatever the smoke's shade (w6 18 s, row 300: the same value eleven times; plume.rs:822-825). The comment says "its shade kept", but the code does not keep it. The lit area also does not scale with the beam. Blue spread measured at rows 250-370: about 150 m for the 6 m beam (25 times its width), about 140 m for 20 m (7 times), about 360 m for 60 m (6 times). At 6 m it is a blue spindle around a thin beam, which is the "two different widths" look he rejected on 9 Dec, now in speckle.
3. [major] **The light stops at a hard line partway up the plume.** In w6 18 s (x 560-680, y 60-160) and w20 14 s (x 620-720, y 145-215), the beam passes through thick smoke above a curved boundary with no light at all. Below that boundary the blue starts at full density. My guess is that the light dies in thick smoke within a cell or two (plume.rs:648, `reach` = 4w+20), so thick smoke beyond the clear channel never lights (medium confidence).
4. [major] **Seams, rims and hatching inside the smoke.** w20 14 s (crop x 670-730, y 160-210) shows a crisp arc between two textures with a 1-2 px lighter rim along it. The smoke above changes colour between neighbouring pixels 26-38% of the time, the smoke below 65-75%. w6 18 s has the same arc. By 21.5 s (r12-w20-end, x 640-740, y 200-300) the smoke has wood-grain streaks about 3-4 px apart. Likely causes: the texture coordinates (`tu`/`tv`, plume.rs:430-452) are carried with no mixing, so gas from different pours meets at a seam and stretched gas turns to streaks; and the slope term (plume.rs:799-800) lights every internal density front from above as an outline. A dome-shaped line drawn inside the cloud breaks "one body" (art-style.md:107).
5. [major] **At 60 m the smoke's blocks are twice the ground's.** In w60 18 s, colour changes fall only on every second pixel boundary (3-5% on one, 69-73% on the other), so the blocks are 4 m against the ground's 2 m. At 6 m and 20 m they are 2 m. The cause is plume.rs:671-673: it counts the whole plume grid clipped to the screen (about 920k cells), not the smoke (about 125k), against its own 700k limit instead of `look::block_m`. Because the clipping changes as the camera moves, panning or zooming could also flip the grain during the plume's life, against explosion-rules.md §2.13. That is not shown in these films.
6. [major] **One rounded column** (shared with cinematic). w20 22 s and w6 22 s are each a single upright sausage with a ragged edge. The 9 Dec taste entry says one simple rounded shape is a finding, and the debris-laden smoke should be broken masses going many ways. w60 at 18-22 s does show lobes.
7. [minor] **Two light systems in one plume.** The plume uses the shared `fx` light catch (plume.rs:828-839) and also its own beam light field (plume.rs:588-665). Around the bolts at 20.8 s you can see both: a pale grey haze from the shared light and blue speckle from the private one. Art-style.md §2 asks for one light engine, and `look::cloud` already shows the beam through `fx`.
8. [minor] **Ejecta trails are dotted 1 px lines** (w20 14 s, x 740-900, y 260-420): thin lines made of blocks. The glowing chunks themselves sit fine on the grid.

What works: the switch-off fades smoothly, with the blue count halving about every 0.1 s from 20.8 to 21.9 s. The bolts are drawn on the grid in ION steps.

### Challenge
Drop the swap-in-a-blue-block approach and give lit smoke a ladder of its own: DUST shades, then ION's blue-grey haze `ION[5]`, then `ION[4]`, then `ION[3]`. The light level picks the step, and each block's own texture moves it a step up or down. Lit smoke stays the same mottled, moving smoke, just bluer and brighter where the light is strong. It cannot twinkle, because nothing is chosen at random each frame, and it follows his 9 Dec ruling exactly ("the medium's own blocks changing"). Set how far the light reaches in multiples of the beam's width, not a fixed 20 m plus extra, and send the plume's shadowing into `fx` so the ground and the smoke agree.

### What I'd need to see
- A 0.1 s sequence with the camera panning or zooming during the 60 m beam, to check whether the grain jumps.
- A 6 m beam firing sequence, to judge the speckle's motion at the narrowest beam.
- A side-by-side film of `look::cloud` smoke lit by the beam, to compare against.

### Confidence
Medium-high. Findings 1, 2, 5 and 6 rest on pixel measurements, and their causes are confirmed in code. The causes behind findings 3 and 4 are my reading of the code, at medium confidence.

Crops and scripts: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ion6\
