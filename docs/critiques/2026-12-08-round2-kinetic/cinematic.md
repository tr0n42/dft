## Cinematic critic: kinetic strikes (long rod 25° at 15 km/s, ~54 Mt; slug 45° at 10 km/s, 100 kt)

**Verdict:** rework. The headline moment, the hit itself, falls between frames: no flash, no splash, nothing on screen. Moving the lever to 1 doesn't change the first 0.1 s, and the rod's payoff is off-frame.

**Grade:** Real. Science sets lever 0, so I lead on everything above 0, and on framing and rhythm wherever the physics leaves the choice open. Where I call for something real to appear at lever 0, its size is science's call.

### Findings
1. [blocking] **The first second is dead.** At 0.02 s and 0.1 s, under 0.2% of the pixels below row 300 change from the frame before it goes off. Mean frame brightness moves 99.7 to 102.5 (rod) and 99.6 to 100.0 (slug). Both levers show the same thing. The rod's only mark is a flat white 25 px square in the rock (kin-rod-shallow-frames/shot-000.02), and at 0.1 s nothing at all. The slug shows nothing until a faint sparkle at 0.8 s. The burrowing that Benjamin asked for runs at true speed (game/src/kinetic.rs:122-131: about 0.09 s for the rod, 0.014 s for the slug), even though the comment there says "seen slowed down". The rod is over 12 km/s, which promises "a glowing fireball" (docs/destructive-toybox.md:68, src/units/kinetic.rs:55-57), and none shows in the first 0.8 s. Impact flashes are real and measured: lunar impact monitoring gives a luminous efficiency of about 1e-3 (Suggs et al. 2014, *Icarus* 238:23-36). For the rod that is about 2e14 J of light, so the entry point should blind the screen at lever 0.
2. [major] **The slug's crater opens onto stars.** At 2 s the bowl is an empty hole drawn as the sky backdrop, a purple-to-black gradient with stars (crop of c2-1 slug shot-002.00, 380-620 x 260-420). Look rule 10 (docs/explosion-rules.md:302-305) says the crater stays full of gas and dust. As drawn, it reads as a hole into space.
3. [major] **The rod's fire reads as a wall, not a blast.** At 2 s and 5 s it is a yellow slab of overlapping translucent tiles with a flat, notched top. It has a hard vertical edge at x≈745 px (shot-005.00) and a straight stepped diagonal edge at 10 s (shot-010.00, top right). cine.rs:695-698 and 804-805 say this "flat-topped yellow slab" was fixed on 8 Dec, but it is still in the film. How to fix it is art's call; that it doesn't read as a blast is mine.
4. [major] **The rod goes off at the corner of the frame and leaves no crater in view.** At 0.8 s the channel runs off the bottom left. Rule 13's penetration (L·√(ρ_W/ρ_rock) ≈ 1,000 m) puts the stop point at about (45, 585) px, behind the UI panel. Tracing the ground's top before the strike and at 160 s: x=260 goes 306→288 px and x=460 goes 271→248 (higher), and only x=60 sinks (60 px, 90 m). The player is left with a range of rubble spires at the old height, unchanged from 60 to 160 s (tail sheet).
5. [major] **No kinetic part on the lever.** src/spectacle.rs:58-87 has none, and game/src/kinetic.rs never reads the lever. Slow motion triggers when the blast goes off (drones.rs:1136-1140), which comes after the bore is over. The movie end is the same show with a bigger cloud.
6. [minor] **The trail is gone by 5 s** (TRAIL_S 4.0, game/src/kinetic.rs:21). Real entry trails hang for minutes (Chelyabinsk: Popova et al. 2013, *Science* 342:1069). A trail that lingers and drifts is real, free and rewards watching again.
7. [minor] **The slug reads as two events.** At 5-20 s its cloud is two lobes with a gap over the crater, and its scar is W-shaped with a hump in the middle. Its identity after 0.8 s is a generic dusty crater: no ejecta curtain and no glowing melt lining.

**Lever parts.** Wire `flash` and `shake` to the impact. New parts, with what each does at 1:
- `impact_flash`: an entry flash and burst of block-stars, 2x the real light.
- `bore_slow`: game speed while the head bores, 0.05 at 1, so the rod's bore lasts about 2 s.
- `backjet`: a fire-palette plume jetting back up the entry channel, 3x real height.
- `curtain`: an inverted cone of thrown blocks sweeping outward, 2x the blocks with hero slabs.
- `melt_glow`: a crater lined with lava glow for about a minute, 3x.
- `trail_glow`: the trail stays hot 3x longer.

### Challenge
Give the rod two hits, not one. Hit 1 is at the entry: a flash, a jet blasted back up the shaft, and an ejecta curtain. Then a held beat, slowed, while a white lance bores down through the layers we can read. Hit 2 is the deep blast heaving the dome. No other kind in the toybox has a hit before its hit, so this is the rod's identity. It is also what Benjamin described ("buries itself... before melting and breaking up"). Today all of it is squeezed into 0.09 s that no frame catches.

### What I'd need to see
- The 0-0.5 s of both strikes at 60 fps, at levers 0 and 1.
- The rod filmed on a view that frames its whole channel and its crater.
- A 160 s tail of the slug.

### Confidence
Medium-high. Findings 1, 4 and 5 rest on pixel measurements and code. The rod's stop point is computed, not seen.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\kinetic.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\cine.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\spectacle.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs. Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-kinetic\.
