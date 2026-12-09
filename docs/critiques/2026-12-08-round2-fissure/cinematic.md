## Cinematic critic: Fissure charge, 100 kt (build as it stands)

**Verdict:** rework. The build-up erases itself just before the bang. The detonation is too thin to land. The lever doesn't touch the fissure's own effects. The scar reads as a crumpled hilltop, not ground that dropped.

**Grade:** invented device. I lead on the device's show: the dart, the drillers, the explosive, and the slowed run of the detonation. The ground's heave and slump at lever 0 belong to science, so my ground proposals go on the lever, above 0.

### Findings
1. **[major] The wind-up goes dark and the cracks vanish before the bang.** At 2 s the bores show as a dark fan (c2-0 frame 2.00, x 520-740, y 225-390). From 2.5 s each bore stops being drawn as the explosive fills it (game/src/fissure.rs:247-268, the `else if`). After that the explosive is drawn only as light from emitters set inside solid rock. The light pass gives up to 3 m in from open space and nothing deeper (game/src/fx.rs:800-841). The cracks start 19.5 m down, and the screen-only dart hole isn't open in the world. So from 2.5 to 5 s the cracks fade from the dart outward and the speeding pulse (fissure.rs:220-225) can't be seen. Frame 5.00 shows plain ground at both levers. Fix: keep the vein drawn as blocks in an explosive palette. Have the light pass treat vein cells like molten rock (they start at depth 0, as lava does) **[the palette defers to art]**.
2. **[major] The detonation is a 1-pixel web.** Crack blocks are `f.wide.round().max(grid)`, which is 1 m (1 px) at 100 kt. The running front is 2 px and the shock walls 2 px (fissure.rs:396, 493, 513). The fan covers about 220 by 170 px of a 1280 by 720 screen. It has no flash, by design, and no slow motion: drones.rs:1121 skips any `fissure_m > 0`. Nothing in the film covers 5.0 to 7 s, so I can't measure it directly. From the code, the first second of the hit is a whisper.
3. **[major] The fissure's own effects aren't on the lever.** No spectacle call in game/src/fissure.rs, apart from the sparks that pass through `fx::spark`. The shake (fissure.rs:378), the flung fire (:463-486), the light and the dust use fixed numbers. Lever 0 and lever 1 differ only through the vent pools' charges and the shared sim parts. At lever 1, 10 s, the frame is dominated by a conventional smoke cap with fire, about 330 m across (c2-1 frame 10.00, top). That cap comes from a 0.5 kt pool charge over the right slope, off-centre from the dart at x≈630. So the movie end is "more conventional charge", against the row's "no fireball".
4. **[major] The scar reads as a crumpled hilltop, not a collapse.** At 20 s (c2-0), the saddle at x≈460 has become a green-capped peak about 28 m above where the ground was (y 245 to 217, at 1 m a pixel). Sky colour shows through a hollow under the second hill's crust (x 570-610, y 250-262). The broken beds hang in icicle-like streaks 1 m wide and 2-10 m long, which read as melting paint, not split rock. Nothing reads as "slumped into them" (destructive-toybox.md:61).
5. **[major] At lever 1 the ground breaks into spikes, outside the charge's reach.** A glowing spire about 75 m tall and 10 m wide stands at x≈1060 (c2-1 frame 10.00), with a sawtooth along the crest. It is about 430 m from the dart, and the fissures reach only 195 m. Likely cause: the pool charges' scour at 1.5. It reads as a glitch, not damage.
6. **[minor] Yield only makes it bigger.** It is always 13 main fissures over the same downward half circle (fissure.rs:236-240), on the same 5 s timeline, and the run takes 0.8 s at every yield (fissure.rs:290). Dart depth is a fixed share of the reach. Proposal: a fan-shape lever. A flat sheet undercuts a slab and drops it whole. A vertical curtain splits the hill in two.

**Lever proposals.** First, wire the existing parts:
- `shake`, `flung_fire`, `light` and `sparks` to their places in fissure.rs.
- `slow_motion` to the moment it detonates (5 s), not to when the dart is shot.

New parts:
- `fissure_vein`: the explosive's brightness and pulse. At 1 the vein is two blocks wide, and its last half second pulses to white.
- `fissure_geysers`: jets of fire and dust out of the ground over every crack within 0.3 of the reach of the surface, in order as the front passes. None at 0. At 1, jets up to 0.3 of the reach tall, like a row of demolition charges.
- `fissure_drop` (sim): see Challenge.
- `fissure_web`: crack width on screen. At 1, three times as wide while it burns, and burning 2.5 times as long.

### Challenge
Make the drop the money shot, on a demolition's rhythm: a ripple of charges, a beat of hang, then everything falls at once with a cough of dust. That is this weapon's fiction exactly. After the 0.8 s run, hold the heave at its top for 0.3-0.5 s while dust curtains rise from every crack line. Then drop the whole zone over the fan as a handful of 10-30 m slabs bounded by the main fissures. Each slab falls its own distance, so the beds end up offset in steps, with dust breathed out of every crack.

The scar is then a stepped trough with offset layers. It reads at any zoom, and nothing else in the toybox leaves one: every other kind leaves a bowl. `fissure_drop` (sim): at 0, what broken rock's bulking allows; at 1, three times as deep, with bigger slabs and the hang.

### What I'd need to see
- Frames at 3.5, 4.5, 4.9, 5.1, 5.3, 5.6, 6.0, 6.5 and 7.5 s, at both levers, at 1 m a pixel.
- The same at the game's usual zoom.
- A fissure tail sheet (30-160 s).
- 10 kt and 10 Mt for variety.
- The heights of the surface over the dart, from the recording, at 0, 6, 10 and 20 s.

### Confidence
Medium. Findings 1, 3 and 6 rest on code I read and the frames that bracket them. Findings 4 and 5 rest on measured frames. Finding 2 is inferred: the frames skip the detonation.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\fissure.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\fx.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\units\fissure.rs. Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-fissure\ (before-after.png, scar-L0-20.png, right-L1-010.00.png).
