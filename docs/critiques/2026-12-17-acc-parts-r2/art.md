## Art critic: the Accumulator's parts engine, round 2

**Verdict:** rework. The furnace's whole device goes dark in a single frame. The parts are flat fills that sit on top of a grimy hull. At 4 m a pixel the goalpost comes back, this time drawn in light.

**Grade:** invented device. Spectacle leads on the device itself. I lead on how it is drawn: blocks, palettes, light and motion. docs/art-direction/style-choices.md has no entries yet. The direction for this subject is 2026-12-17-acc-variety (direction.md, choice.md, answers-r1.md).

### Findings
1. **[blocking] The device switches off in one frame.** In tier0, between 118.917 and 119.017, these all go dark between two frames: the firebox (40 × 17 m of FIRE), every sight glass, the stove window and the globe. The count of saturated pixels drops from 6256 to 3402, then to 730 by 119.4 (out/critic-tmp/art-acc-parts-r2/off.png). The cause is the `!c.running` path, which returns Dark at once (acc_parts.rs `med_at`, `parts_on`). This breaks "Nothing pops" (art-style §4, explosion-rules §2.11). It should drain over a few seconds instead: the glass top-down, the firebox stepping FIRE 2→5.
2. **[major] The parts are flat fills and don't belong on the hull.** A stove's body has 2 colours; the hull next to it has 51 (p00.png). `Metal::lit` has no per-block grain and no lit-top or shadowed-bottom shading. The token is one flat Strut-grey slab, and it hangs about 8 m outside the front lobe (tok.png, frame 99.817), where R2 allows 6. This goes against the grimy-pixel rulings (13 Dec, 15 Dec: "per-block grain, shadowed lower edges").
3. **[major] The far view draws a lit wire in the shape of a goalpost.** At 4 m a pixel, the header and both trunks join into one continuous 1 px "U" of light around the cell, on every device (z4.png). That is the goalpost R1 deleted, back as light, and it reads as a circuit trace (habit 25). The colour comes from `med_at(..., t=0)` (acc_parts.rs ~1575), which lands on the bead step: HALO 1, PLASMA 1, FIRE 1, or the tan fuel colour. Answer 4 asked for step 2-3. Because of this the black hole reads tan and yellow, not blue.
4. **[major] Fusion's beamline reads as a chain, not a beam.** It is drawn as hollow 1-block squares (habit 15) with pink only every 6-9 m (`sag` glass), and it closes a dark hole beneath it (fusionV.png, p20z.png). Answers-r1 asked for "a pink line 1.5 px thick with 5 pale knots". I'm extending the 9 Dec beam ruling here: ordered energy is one continuous body.
5. **[major] The horseshoe is a reticle.** The chassis mast runs through its centre, and the spire plugs its gap, so it reads as a closed ring on a pole (horse.png; g3.png top right). That is habit 17: no closed curve, no line through the centre. The crown globes on the mast (black hole, fission) have the same fault.
6. **[major] The stoves are too wide for mount B.** The code gives B stoves `n*12+(n-1)` = 25 or 38 m (acc_parts.rs:275), and all of it stands outside the rear lobe. Choice 2 caps B at 16 m. In designs 1-3 at 1 m a pixel, the stoves are the biggest, darkest rectangle on the machine, about 33 m wide.
7. **[major] Hard-coded colours.** `fuel_c: [0.5,0.39,0.27]` (energy_art.rs:1307) colours the skip's heap, the bin, the black hole's infall, its token and its far trunk. Choices 9 and 13 say "the ground's own colours". The bottle token's body is also hard-coded, `[0.18,0.14,0.26]` (acc_parts.rs ~1246). Both should come from the body's palette.
8. **[minor] Checkerboards and static.** The globes and the stove windows use a 1-block `(x+y)%2` checker. On fusion it is a black-and-white chessboard, and at 2 m a pixel it breaks into speckle (z2mpp_a/b.png). The bubble chamber's glass is a fixed random 55% PLASMA 5 speckle, which reads as TV static (I'm extending the 12 Dec ruling). Use patches several blocks across.
9. **[minor] Blinks.**
   - The peeps toggle FIRE 1/2 at 2 Hz.
   - The token's coal toggles at 3 Hz.
   - The pressurizer band toggles by column.
   - The firebox re-rolls per block: 5-7% of its glow pixels change every 0.1 s (tier0, 118.1-119.0).
   - The payoff flares are step functions (glow 0.4→0.75, iris 0.6→0.95, light ×1.6) that snap back at 1.2 s. That is fast in but not slow out. The films don't show a payoff.
10. **[minor] The ladder ignores the lamp-clash rule.** Its rungs are always lamp-coloured, its spark is FIRE 1 on every device, and the lamp is scaled (×0.15, ×0.35) instead of stepped.
11. **[minor] The black hole's six seeds look almost the same at 1 m a pixel** (row1m_4.png). The chevron window dominates. Its flank parts are outlines (the catcher's edges, 3-wide pylons) and barely register.

What works: each device has its own hue and rhythm, and the iris porthole and the firebox window are strong focal points.

### Challenge
Put the parts into the voxel model instead of the 2D `Raster` overlay. answers-r1 already said "the parts belong in the voxel model". Findings 2 and 7, and the token's flatness, all come from the overlay. In the model, the parts would take the hull's grain, light, shading and finish without extra work, and turn with the body up to 45° (15 Dec). An overlay can't do any of that, so the engine as built can't carry over to other units.

### What I'd need to see
- A tape at 0.25× across a payoff, and across the furnace's shutdown.
- The game at 2 and 4 m a pixel while walking, to check the checker aliasing.
- A sheet with the parts switched off, to measure how much of the V is open (R1's 60%).

### Confidence
Medium-high. It rests on pixel counts and crops of the sheets and frames, and on reading the code. The payoff motion is from the code only.

### Questions for the director
1. In the far view, should the header stay dark so that only the two trunks light, and at which step for each medium (for the black hole's out-line: ION 2 or FIRE 3)?
2. The beamline's rings: solid 5×5 bone with a dark centre on a continuous HALO 2 core, or something else that doesn't read as a chain?
3. The horseshoe: move it off the mast onto the rear shoulder, or drop the mast on antimatter seeds?
4. How should a device go dark when it stops: glass draining top-down over how many seconds, and the firebox cooling through which steps?
5. The furnace's stoves: two narrow stoves within 16 m, or does B get a wider cap for the furnace?

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-acc-parts-r2\ (off.png, tok.png, z4.png, fusionV.png, horse.png, row1m_0.png, row1m_4.png, z2mpp_a.png, z2mpp_b.png, p00z.png, p20z.png, g3.png). A read-only hole-count script of mine (holes.py) may still be running in the background; it writes nothing outside that folder.
