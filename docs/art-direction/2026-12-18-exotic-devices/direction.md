## Art director: the exotic devices (fusion, antimatter, black hole) as one family

**The obvious version:** a glowing orb in a ring cage for each device, with sparks and a tint: a pink donut, a violet ball in an oval, a black disc with an orange ring. Behind each sits a bubble of field. Most of the current work is this.
- **Fusion** is a tidy torus wearing a crown of arches. At 1.1 m a pixel it reads as a ring with fingers (t2 s1_*), not as a star.
- **Antimatter** is one violet blob inside a closed bone oval (t3 s1_3 frame 12). Habit 17, the reticle, has come back through the gimbal, and the binary doesn't separate into two stars.
- **The black hole** reads best. But a smoke-free disc about 65 m across with a dotted rim has formed round it (t4 s1_0 frames 0-6, x 160-250), and it reads as a lens glyph.

None of the three yet shows Benjamin's 18 Dec idea: power the swarm hasn't mastered, held by crude means, harming what's near it.

**Defaults spotted:**
- **Habit 17, the reticle:** the antimatter gimbal is a closed outline at game size and in the three-colour test.
- **Habit 8, the symmetric glyph:** the black hole's round void.
- **New 24, the void disc:** an effect that clears a round area with a sharp edge reads as a bubble. Instead, inflow comes in 2-3 unequal arms.
- **New 25, two suns:** something other than the energy matches or beats it. Fusion's iris window orb reaches L 255, as bright as the heart. On the antimatter seed a flat white stack plume (L 236, 60-90 m wide) outshines the stars (heart p95 L 116) and copies fission's far signature (answers-r2). Instead, the energy is the brightest thing on the unit, windows are one step under it, and plumes are near-grey smoke.
- **New 26, the waffle star and the handles,** both from my own mock. Granulation on a regular grid reads as a disco ball, and paired loops opposite each other read as Saturn's ring. Instead, cells are irregular and flares cluster on one side.

**Readability at game size** (tests.py and mock.py; out/critic-tmp/director-exotic/tests.png, mock_tests.png):
- **Today:**
  - Lit share of the heart crop (L > 150): fusion 4.5%, antimatter 0.8%, black hole 1.4%.
  - Shrunk to 4.4 m a pixel, fusion's brightest spot is the window, not the heart. Antimatter's heart is a single violet pixel. At 8.8 m a pixel the black hole is an orange speck.
  - Cut to three colours, all three hearts merge into the hull grey. The torus keeps only a broken outline.
- **My block mock:**
  - A 28 m star with a ragged limb becomes the brightest thing at 4.4 and 8.8 m a pixel, and stays a solid disc in three colours.
  - Two stars 23 m apart read as two separate points at 8.8 m a pixel; today they read as one blob.

### Three directions
1. **Kept on a leash.** Each energy hangs naked. What holds it is a crowd of the swarm's small drones, which mill round it, push, strain and burn out, while the field shows as dark iron bristles standing toward it. Harm leaks out in bursts onto the cutters and ground nearby. References:
   - The Japanese honeybee's hot defensive ball (https://www.eurekalert.org/multimedia/538422; Nature 1995, https://www.nature.com/articles/377334a0): a crowd holds something deadly by bodies alone, at a cost to itself.
   - The SDO filament eruption of 31 Aug 2012 (https://svs.gsfc.nasa.gov/3999; still: https://commons.wikimedia.org/wiki/File:Magnificent_CME_Erupts_on_the_Sun_-_August_31.jpg): a flare is a twisted rope leaving a hairy limb, not a smooth arch.
   - Ferrofluid spikes (https://commons.wikimedia.org/wiki/File:Ferrofluid_Magnet_under_glass_edit.jpg; https://ucscphysicsdemo.sites.ucsc.edu/?p=3428): a field made visible as dark spikes, already blocky.
   - CERN bubble-chamber pair tracks (https://scienceinschool.web.cern.ch/?p=218663): pairs of particles curling away in opposite directions.
2. **Scorched earth.** The devices stay compact, and the drama is written on the world: each one leaves its own trail. Fusion's flash bleaches the ground except where legs and cutters stood, printing their shadows. Antimatter leaves pocks of glass. The black hole leaves a combed groove. References:
   - Anna Atkins's cyanotype photograms (https://en.wikipedia.org/wiki/Anna_Atkins): light prints what blocked it.
   - The Sumitomo Bank steps (https://en.wikipedia.org/wiki/Human_Shadow_Etched_in_Stone), for the principle only.
   - Trinitite (https://en.wikipedia.org/wiki/Trinitite).

   Strong on consequence, but the star Benjamin asked for stays small.
3. **The Eclipse** (the strange one). The swarm can't bear to look at what it holds. Each energy hides behind a bone occulting shield held up by drones, so we see only the corona, the beads of light and the flares round its rim. On the big event the shield slips and the naked thing shows for 0.5 s. The black hole is its own occulter, and its lensed ring is the corona. References:
   - Baily's beads and the diamond ring (https://en.wikipedia.org/wiki/Baily%27s_beads).
   - The SOHO LASCO coronagraph (https://en.wikipedia.org/wiki/Coronagraph).

   Unforgettable as a silhouette, but it hides the thing he wants to see, and a dark disc risks habit 8.

### Recommendation
**Direction 1, with Direction 2's trails.**
- It is his words built literally: "tiny drone using magnetic containment emitters to keep it in check", "didn't take the time to master these", "to the detriment of surroundings and cutters" (18 Dec).
- It gives the family one grammar that later units can reuse: naked energy, a keeper crowd, iron bristles, leaks, trails.
- It is cheap. Everything is blocks through `Raster`, tints of the ground's own cells (the spotter mark's method, 9 Dec) and a few dozen particles. The only new GPU work is optional (E26). I can't measure the cost; I'd expect it to stay under 0.3 ms on top of the 2.6 ms.

### Style choices
**The family. These hold for every unit that holds exotic energy.**
- **E1. Naked energy.** No vessel, ring, bubble or outline closes round the energy. The antimatter gimbal and the fusion torus go. Every hardware part touches the body (habit 18).
- **E2. Keepers.** Each keeper is 3×2 blocks of bone with a 1-block lamp in the swarm's colour, and about a third of them are pressed cutters (quarter-metre cells).
  - Counts: fusion 12, antimatter 10 (two teams of 5), black hole 6, the last kept 35-45 m out.
  - Each keeper has its own orbit (radius ±4 m, 0.2-0.5 rad/s, either direction, re-drawn every 5-10 s), at least 3 m from the others. They crowd toward the side that last flared.
  - Check: no ring, no even spacing, no mirror pairs (14 Dec). My mock failed this.
- **E3. Pushes.** A push is a 1-block ION line 2-4 blocks long, from the keeper to the energy, with a 1-block ION 1 contact on the rim. It shows only while that keeper pushes, and no more than 40% of keepers push at once.
- **E4. Iron bristles.** On the cradle's underside sit 9-15 bristles of Metal::Dark, 1 block wide and 2-6 long, about every 2-3 blocks; neighbours differ by at least 1 block. Each has a 1-block tip lit in the energy's step 3, so they don't vanish against space (habit 6), and they lean toward the energy.
  - Calm, they are 2-3 blocks long; under strain, 4-6. They change by at most 1 block every 0.2 s.
- **E5. Burnout.** The lamp steps FIRE 3, 4, 5 over 0.3 s. The keeper falls at the body's gravity, turning in 90° steps, with a 1-block SOOT wisp. It lands as a FIRE 5 speck that goes dark and stays 60 s. A replacement rope of 2-4 keepers leaves a hatch in the cradle within 2-4 s.
- **E6. One focus.** The energy carries the unit's top values. Windows and the parts engine stay at least one step under it. The devices' plumes are near-grey smoke, never flat white.
- **E7. The carrier is marked.** The faces that see the energy carry its damage: the cradle's underside and the lowest lobe band. Fusion leaves scorch (FIRE 5/SOOT patches, 3-6 blocks). Antimatter leaves bites 2-4 deep with PLASMA 4 lips. The black hole stretches teeth down (choice 37).
- **E8. Rhythm.** A steady hum, then small events at random (Poisson), then the rare big event on the stamp (choice 48). Nothing periodic to the eye.
- **E9. Far read at 8 m a pixel:**
  - fusion: a white-pink disc of 3-4 px, brightest on the unit;
  - antimatter: two points with a gap of at least 2 px, blinking twice;
  - black hole: a dark spot with an orange crescent and smoke arms bending in.

**Fusion: a star on a leash.**
- **E10. The star.** 28 m across, its centre where the heart is now, floating 6 m under the cradle's bristles.
  - The surface is HALO 0 and 1, broken into irregular granules 3-5 blocks across with connected HALO 2 lanes (habits 21 and 26). The granules re-form block by block over 6-10 s.
  - Only the outer 2 blocks drop a step; no bullseye (habit 19).
  - One or two spot groups of HALO 4 with a HALO 3 rim, 2-4 blocks, drift across it in 60-90 s.
  - The limb is a fringe of 1-block hairs, 1-3 long. Each lives 2-5 s and changes 1 block at a time.
- **E11. Small flares,** one every 3-6 s (Poisson), from a spot group.
  - A patch of 3-5 blocks goes HALO 0, and a loop 2 blocks thick rises 6-16 m (HALO 1 at the feet, HALO 3 at the top).
  - It rises in 0.8 s, holds 1-2 s and drains back in 1.5 s.
  - 2-3 keepers converge and push. Loops cluster on one side, never opposite one another.
- **E12. The lash,** every 60-120 s walking (150-240 s standing), on a stamp.
  - The warning, 1 s: a spot brightens, keepers rush to that side, and the bristles there stretch to 6.
  - The lash is a twisted rope of 2 strands, each 2 blocks, HALO 1 braided with HALO 3, one twist every 6 m. It reaches 40 m at spectacle 0 and 70 m at 1 (`spectacle_acc_flares`) within 0.4 s, with a HALO 0-1 head of 4-6 blocks.
  - Its outer part pinches off and fades over 2 s, and the root drains back.
  - Keepers in its path burn out (E5).
- **E13. What fusion does to cutters and ground. A new sim rule, for the accuracy critic.**
  - The lash destroys up to 3 cutters within 4 m of its line.
  - Where it touches ground, the top 1-2 cells scorch: FIRE 3, then 5, then SOOT, held 120 s. Vitrifying one cell is the accuracy critic's call.
  - Cutters within 20 m of the star age 3× (the lifespan lever), and their lamps redden.
- **E14. The photogram.** The lash's 0.15 s flash bleaches the ground's top cells one step within 80 m of the plumb line, except where the shadows of legs and cutters fall, cast from the star.
  - The bleach fades over 20 s. Only the legs (4 segments) and the cutters in range cast shadows, so the cost is small.
- **E15.** Walking, the star leaves a pale sunburnt track: one step of bleach on cells within 15 m, fading over 60 s.

**Antimatter: a pair that wants to touch.**
- **E16. The stars.** Two of them, 10 m and 14 m across, centres 23 m apart, orbiting every 6 s seen edge-on (the eclipse blink stays).
  - Bodies are PLASMA 1, rims PLASMA 2, with 10-30 PLASMA 0 sparks a second on the rims, each held 0.1-0.2 s.
  - Five keepers hold each star apart from the other: a tug-of-war.
  - The stream between them is a sparking bridge of PLASMA 0/2 blocks. It brightens as they drift within 18 m, then the keepers haul them back.
- **E17. Ram's-horn tracks,** 1-3 a second within 40 m.
  - From one point, two stepped spirals of 8-20 blocks curl in opposite directions (PLASMA 2, then 3, then 4 along the tail). They draw in over 0.15 s and fade in place over 1 s.
  - They replace the ring flashes.
- **E18. Strike and zap,** with the sim numbers unchanged.
  - The 0.8 s warning: the stars swing together, one team loses grip, and a 2-block mote tears off the smaller star and falls.
  - The hit throws 3-5 ram's-horn pairs.
  - The crater floor glints PLASMA 4 for 20 s and then stays as dark glass: the trail is a line of pocks.
  - A zapped cutter becomes one ram's-horn pair.
  - A chain zap (up to 2 more cutters within 8 m) is a sim change, for the accuracy critic.
- **E19. The scare,** every 150-300 s on a stamp, for 3 s, with no sim effect.
  - The stars drift within one radius of each other and the bridge flares.
  - The hull's conduit lamps step to FIRE 4, every keeper rushes in, and the bristles stand at 6.

**Black hole: the drain.**
- **E20. Keep the hole, disk and talons. Add bristles 2-4 long on the talons' inner faces,** pointing at the hole.
- **E21. A true sink.** Remove the void disc.
  - Smoke within 80 m flows in along 2-3 unequal spiral arms (widths differing by at least 30%), thins and ends on the disk's bright side.
- **E22. The ground's hedgehog.**
  - Loose top cells within 30 m stand up in spikes 1-3 blocks high, spaced 3-5 ±1 blocks, leaning toward the plumb line.
  - Their tips tear off into the existing speck streams.
  - It leaves a combed groove: the cells along the stroke one step darker, held 120 s.
- **E23. The horizon.** A swallowed cutter slows as it nears the hole and steps FIRE 4, then 5. It hangs as a red smear of 2-3 blocks on the disk's rim for 2-4 s, then fades.
- **E24. It grows.** The hole goes from 12 to at most 16 m and the disk from 34 to at most 44 m with the mass eaten this run, eased over 5 s per step. Keepers that stray inside 20 m are eaten too (cosmetic).
- **E25. Jets.** At a meal, one straight, continuous ION 0-1 jet 3 blocks wide goes up the core and out through the V for 1.5 s. A downward jet stops 20 m short of the ground; only its light lands there.
- **E26. Lensing,** cheap and safe: stars of the backdrop within 50 m of the hole are drawn pushed out to r + 196/r in whole blocks, with an Einstein arc of 1-block points. A full pass that resamples blocks is optional and for the art critic.

### Ideas for the cinematic critic
- **Wakes:**
  - Fusion: keepers launch first and gather, a 1-block spark is struck, and the star swells to size over 3 s while they back away like opening hands.
  - Antimatter: two motes drop from the maw's trap into waiting teams.
  - Black hole: the hole drinks its own landing dust cloud and grows to size as it does: its first meal.
- **The photogram:** after a lash, the shadows of legs and cutters fade off bleached ground. The player reads afterwards what was standing there.
- **The tug-of-war:** at antimatter the drama is distance. Watch the gap close, the bridge flare and the keepers strain.
- **The horizon smear:** a cutter's red stain lingering on the rim. Frame it at 0.5 m a pixel.
- **Burnout rain:** after a big event, 1-3 keepers tumbling, a replacement rope rising, the crowd re-forming. Cost made visible.

### Confidence
Medium.
- **High** on the diagnosis: measured on the t2-t4 films, tests.png and the light-share numbers.
- **Medium** on readability: block mocks (mock_tests.png, mock_fusion_zoom.png), not game code.
- **Low** on the numbers (rates, reach, ageing 3×), which are first guesses for films to settle.
- E13 and E18's chain zap are sim changes for the accuracy critic.
- Benjamin must approve E1-E9 before they go into style-choices.md.
- Reference pictures are in out/art-refs/exotic-devices/ (refs3.png).
