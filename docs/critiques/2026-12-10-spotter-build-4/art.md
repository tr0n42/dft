## Art critic: the spotter drone (build 4)

**Verdict:** pass with changes. The hull, laser and grain are right, but the mark still goes into rock, the rings are paint rather than the ground highlighted, and the gaze and laser pop.

**Grade:** a made-up swarm drone, not in the grade table. Spectacle leads on what it is and does. I lead on how it is drawn (docs/destructive-toybox.md:47), so every finding below is mine to make except 7.

**What works:** 1 m hard blocks. It uses the shared `armour`/`bone`/`sinew`/`Pen` helpers, like the Sapper. The carapace, brow, pincers and tendrils are biomechanical with no bars. Its tendrils join edge to edge. The laser steps one axis at a time on the world's grid.

### Findings
1. [blocking] **The mark still goes into the rock under trees.** Rings film, -0.87 to +0.23 s: green blocks at x 941–955 reach y 520. The drawn surface there is at y≈489, so that is 31 px, 12 m down at 0.4 m/px, inside the grey layer (which starts at y≈512). See `out/critic-tmp/art-spot4/tree-hole.png`; before the mark, `tree-hole-before.png` is clean. The round-three guard (units.rs:1753–1757) only compares neighbours ±2 m away, and the hole under the trunk is wider than that. The light pass already handles this: it treats open space under the ground's top within 6 m either side as buried (fx.rs `TOP_SPAN_M`, and the narrow-space test at fx.rs:777).
2. [major] **The rings paint over the ground instead of highlighting it.** units.rs:1764 sets alpha to `[1.0, 1.0, 0.75, 0.5]*k`, so at the peak the top two blocks are opaque swarm colour. The most common ring pixel at -0.10 is flat (80,231,134), 217 of 1,737 green pixels. In `ringzoom.png` an 8×3-block patch has lost the ground's grain completely. Benjamin (9 Dec) asked for "an Alpha mask to highlight the ground", and his taste lesson says "the ground itself lit or tinted". Keep it at half opacity or less, or make it light (see the Challenge).
3. [major] **The laser is cut in clear sky.** Rings film: at 0.03 s it reaches the spot. At 0.07 s it ends at (532,207), about 108 m above the ground, where no smoke is drawn (`lend-000.07.png`). Until about 0.5 s it stays cut 8–10 m above the visible smoke top (`lend-000.17.png`), and no lit spot shows at its end. The cause is units.rs:2135: it stops where `plume::density > 0.4`, and that field runs ahead of the drawn smoke. Stop it only where the plume is visibly drawn, and let those smoke blocks take its light (ruling of 9 Dec).
4. [major] **The gaze and iris pop.** In the wide film the searchlight cone flips from the ground down-right (-2.4 s) to the sky up-right (-2.3 s) in one frame, because units.rs:1938–1944 has no easing. It flips again to the spot at -1.9 s (the lock branch at :1891). At laser-off (0.4 to 0.5 s) it snaps back on at full width (`narrow` goes 0 to 1 at :2081). At the lock the iris jumps 5 blocks across the socket (`lock.png`, -2.0 to -1.9 s). Ease the look point and `narrow` over 0.15–0.2 s.
5. [major] **The gaze cone has its own painter, and it draws over smoke.** units.rs:2089–2101 is a hand-rolled hash dither at alpha 0.09, which puts about 36% of the blocks at one quarter and leaves the rest empty. At 1 m/px that is a band of single-pixel speckle (`gaze-wide-30.png`), not one body (art-style §7). At 20.0 s in the linger film it is drawn on top of the plume that hides the drone itself: the drone sits under the smoke while its beam lies over it. That is a second shape of light laid on a medium. I am extending the 9 Dec ion-smoke ruling here: the smoke's own blocks should change.
6. [minor] **The brake puff has a hard-coded colour.** units.rs:1854 uses `[205,205,215]`, where ion.rs:187 uses `pal255(&STEAM, …)`. Use STEAM. The puff falls below the crop in every film, so I couldn't judge it.
7. [minor, defers to cinematic/accuracy] **The drone is engulfed during the linger.** From 20 to 24 s it sits inside the plume and its hull reads as a ghost (`linger-sheet.png`). Benjamin asked for it "far enough away so it doesn't get caught up".

### Challenge
Draw the whole mark as light through `fx::emit`: the rings, the growing spot, the lit area within reach, the glance patch and the impact flash. Drop the `skin` painter. The light pass already lights the ground's skin 3 m deep in stepped bands. It keeps the ground's own colours and grain, it doesn't fall into narrow holes, and it never reaches through rock. `skin`'s own comment says it copies "the light pass's skin" by hand, and finding 1 (holes) and finding 2 (opacity) both come from that copy. Moving to light would fix both and leave the game with one lighting engine, as art-style §2 requires. The same goes for the gaze: let the eye's emitter and the lit ground patch carry it, and drop the painted cone.

### What I'd need to see
- The rings film on flat, bare ground, to judge ring readability once the tree problem is gone.
- A frame at the brake (-3.9 s) with the area under the drone in view.
- The gaze crossing thick smoke before the lock.
- A non-green swarm colour (from the F8 wheel), especially red or orange near FIRE's hues, to check that the mark stays distinct from the blast.

### Confidence
Medium-high. Every finding rests on measured frames and on the code lines named. I can't confirm the exact cause of finding 3 (why the density field is ahead of the drawing); the symptom itself is plain.

Crops are in `C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-spot4\`.
