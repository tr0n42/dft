## Cinematic critic: settling of loose rubble, and pouring grains (design proposal)

**Verdict:** pass with changes. Bulk failure is the right fix for the worst thing in these films. But as written (a quarter of the excess moved each pass, within a budget) it will play as a heap sagging like wax, not as a landslide. It names no dust, no run-out past the angle of repose, and no lever parts.

**Grade:** Settling is shared by every kind, and the ground's behaviour is real (the fissure's ground too: "science leads on the ground"). Science therefore sets the final slopes and run-outs at spectacle 0. I lead on how the failures are staged in time, on what makes them readable, and on their lever parts. How they are drawn is art's call.

### Findings
1. **[blocking] Today's aftermath is a rubble scar standing still for two minutes, at impossible angles.** In tail-kin-rod-shallow-frames/shot-160.00.png (1.5 m a pixel; I cropped at 2x) the rubble "hook" has a left face of about 80° (it drops 380 crop px over 70) and an overhang about 56 m wide. It is the same at 30 s. Pixel difference between 30 s and 160 s: only 8% of the lower half changed, and 0.03% for the buried 10 kt. The left spires did slump, but by creep: their tops sank about 128 m over 130 s. The two left humps' flanks are still at 42° and 56°. Loose rubble that hangs, then oozes, is the least exciting possible payoff, so the proposal's aim is right.
2. **[major] Relaxation spread evenly over every pass is the wrong rhythm.** Moving at most 0.25 of the excess each pass decays smoothly: every steep column eases down together, which reads as melting. Real granular slopes fail in bursts. A slope holds up to its angle of maximum stability, then a slab lets go and runs until the slope is back at the angle of repose (the two-angle hysteresis, a few degrees for dry grains, more for angular rubble). That is still science at lever 0, and it gives beats: hold, crack, run, stop. Add a failure angle above the repose angle. Move a failed stretch in one go, not a quarter at a time.
3. **[major] The run-out is checked against Lube and Lajeunesse but can't reach their numbers.** Thermal erosion stops at the talus angle, so it can only build 33-35° cones. A tall collapse (the 360 m hook) really runs out well past its own height, as a tongue lower than repose. Moved cells need momentum: a mass that falls more than a few cells keeps going past its foot by Heim's ratio (H/L about 0.6 for small falls, lower for large volumes; Scheidegger 1973, Rock Mechanics 5:231). Otherwise the check in Part 1 will just fail.
4. **[major] With no dust, a slide can't be read at the game's zoom.** The rubble's texture is speckle at single-pixel scale (see the crops). Cells sliding a metre a frame at 1.5 m a pixel will look like the speckle shimmering, not a mass moving. Real rockfalls raise dust clouds well out of proportion to their size (the Yosemite rockfalls, for one). Each failure should raise `look::puff` along its face and a small `look::Wall` from its toe, sized by the mass and the height it fell.
5. **[major] A tick budget makes a slide's speed depend on the CPU.** At 40 s settling looks at about 66,000 cells a tick and moves about 1,000. If the budget throttles a 380 m trough, the slide crawls at the budget's pace: today's creep again. A front should move at about sqrt(gH). Under load, move coarser blocks, not fewer.
6. **[minor] One talus angle gives every kind the same scar.** Plus or minus a few degrees of noise still makes every kind's scar the same 34° apron. Give the angle by material: ash and soil about 30°, blocky rock 38-40°, scorched or fused rubble steeper. That way a nuclear scar and a kinetic one still differ.
7. **[minor] Part 2 must not pop (look rule 11).** A grain set back into the grid has to land in the same place and colour as its last drawn frame. Separately, the fissure's grain curtain is not shown slowing at all (fissure-100kt-frames/shot-040.00.png, about 140 m wide, still falling 35 s after the charge fires), so Part 2 won't touch it. That needs its own check.
8. **[minor] Part 3 misses the two rules this film breaks.** Motion has to read as one body at the viewing zoom, and the aftermath has to contain events, not only things fading out.

### Lever parts (new, by name)
- `slide_dust`: real 1.0 (dust from the mass and the drop); movie 3.0, with a rolling dust wall from every toe.
- `runout` (sim): real by Heim's ratio; movie 1.5x.
- `slide_cascade` (sim): at 0 a slope fails the moment it passes the failure angle. At 1 the failures trigger one another in a chain, each slide loading the slope below it, spread over 1 to 3 s so a crater wall unzips in stages. (There is no physics argument for this: it is staging.)
- `slide_boulders`: a few whole blocks bouncing ahead of each slide (uses the chunk system, like `big_pieces`); real 1.0, movie 3.0.
- `slide_rumble`: shake while a big slide runs; real 0.1, movie 1.5.

### Challenge
Don't diffuse: release whole wedges. Find each over-steep stretch, cut the classic Culmann failure plane through it (at (slope + φ)/2), and lift that wedge out as one body of pour grains (the existing `pour_lift_run` and `show_fall`) carrying downslope speed. Part 2 then sets the grains back in the grid where they stop. Each wedge is one event the eye can follow, run-out comes from the grains' momentum without extra code, the impact gives a place for dust and shake, and the number of events (not every column every tick) bounds the cost. Thermal relaxation can stay as a quiet last pass for steepness under about 5° over repose.

### What I'd need to see
- The same four tails after the change, with frames every 2 s from 20 to 40 s, to judge whether it reads as a slide or a melt.
- The slope angles along the rod's trough at 60 s.
- One 100 Mt buried crater wall unzipping.
- The fissure curtain's grain speeds at 40 s.

### Confidence
Medium-high on the faults, which rest on measured frames and the proposal's own mechanism. Medium on the alternative's cost.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-settling\rod030.png, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-settling\rod160.png (2x crops, 0.75 m a pixel).
