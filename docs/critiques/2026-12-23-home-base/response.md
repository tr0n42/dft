# Response: the home base and the loop (design stage, 23 Dec 2026)

Five reviews and the art director's direction came back on the proposal. What I did with each
finding. "Built" means it is in the work committed with this file.

## Accuracy (pass with changes)

1. **The sky moves 30,000 LY for a 0.3 LY trip.** Accepted. galaxy.rs `HOME`: in a campaign every
   body is placed at the playthrough's home; only the view's frame is the body's own.
2. **The same matter spent twice; one book.** Accepted, built (src/master.rs). The core goes to the
   vault (`cores`), kept whole and out of the pulse; its matter is taken out of the run's mix. The
   rest is held by material (`hold`) in the proportions gathered. The pulse burns its share of
   that. Forge spending moves mass from the hold into the city (`built_kg`), so it is not counted
   twice. tests/campaign.rs `the_book_closes_to_the_kilogram`: over two loops,
   brought home = held + built + sent + pulsed, to within 1 kg.
3. **The starter swarm brings matter from nowhere; its trip out is free.** Accepted, built. A
   launch takes the whole starter load (seed, cutters, the furnace ship's fuel:
   `master::starter_kg`) and its own outward pulse from the hold.
4. **The estimate leaves out the core term.** Accepted, built.
   - The estimate is a × work + c × core radius × time to cut a core cell, fitted to 15 headless
     runs of generated bodies of every kind (`targets --calibrate/--fit/--check`).
   - Typical miss 18%; four in five within 26%; worst 34%.
   - Each survey level's band was then set from those runs so it holds the real time about four
     times in five: ±42% at level 0, down to ±25% at level 5.
   - The opening-power term is not in it. It would need more runs than 15 to fit.
5. **The element lists would be the same plus noise; mark unsure ones by standard error.**
   Accepted.
   - The kinds now have different rocks, so their lists differ: Ti, Cr on stony shards; Ni, P, Co
     on metal-rich bodies; H, N, C on comets.
   - An element is marked "?" when its share, give or take one standard error, overlaps a
     neighbour's.
   - Samples are spread at random over the disc. Boulders are 2.4-5% of the radius, so neighbouring
     samples are rarely in the same boulder.
6. **Never show the pulse's energy in E.** Accepted: the trip says "ALL ENERGY" and the mass burnt,
   never a number of E.
7. **Julian year.** Accepted: 365.25 days a year for both the light-year and the stardate.
8. **Mass is per slice.** Accepted: no card shows a body's size next to its mass.
9. **Oort-cloud bodies should be icy.** Partly accepted.
   - Farther kinds lean icy: comet nuclei are found 0.25-0.6 LY out; rock fragments nearer in.
   - Rejected: a metal core in carbon-rich bodies stays. Every body needs a core, because harvesting
     it ends the run. Left for Benjamin if he wants it changed.

## Cinematic (rework)

1. **[blocking] The pulse happens off screen.** Partly accepted; disagreement left for Benjamin.
   - What is built: the trip home opens over the world block by block while the swarm's arc sheds
     the pulse's share of its blocks as flashing PLASMA that falls away (the art director's T3). So
     the pulse plays on screen, as the first beat of the trip.
   - Not built: a 4-6 s in-world sequence before Gone, with a spearhead, rubble flung off the body
     and a slow-motion hit. It needs sim work (rubble scatter) and its own film review. Deferred.
2. **The trip is a loading screen without the swarm.** Accepted, built.
   - The sky is the home panorama in relativistic aberration: it crowds toward the heading,
     brighter and bluer ahead, dark behind, deeper the higher the warp. No streaks.
   - The arc stays in frame as a dark silhouette.
3. **The stardate has no beat.** Accepted, built.
   - A split-flap board that runs fast and slows to the arrival date, at most 12 flaps a second.
   - Hours are shown, so short trips still spin.
   - Warp deepens the crowding.
   - No sound yet: the game has no audio.
4. **The homecoming isn't shown.** Partly accepted.
   - Built: the city comes in block by block as the sky goes.
   - Built: growth steps on a log scale. The band thickens and more works are added with log10 of
     the mass.
   - Deferred: the swarm streaming in and couriers building the haul into the city.
5. **"A picture" contradicts the cellular mother swarm.** Partly accepted.
   - The band overhead is the master swarm, with couriers plying between it and the works.
   - Each work shows what it does: the forge burns, with sparks when something can be bought; the
     hoard's strata are what came home; the archive grows a drum per run; the survey array has
     one bowl per level.
   - The city is still a block picture, not live drones. See Art 1.
6. **The outward trip repeats the return trip.** Partly accepted.
   - Built: the trip out flies the other way across the sky and ends on the target's body growing
     out of the knot, then the new world comes in under it.
   - Deferred: the launch from the city (the starter swarm pinching off the band).
7. **Cores as trophies.** Deferred. The vault records each core; drawing them in the hoard is later.
8. **Pulse upgrades as mastery** (ragged fire to pure ion). Deferred to when the pulse has its
   in-world sequence.

## Art (pass with changes)

1. **Drawn by the world's renderer, not an egui picture.** For Benjamin to decide; the director
   flags it too (H1).
   - Built: a block picture made on the CPU. It uses the parts.rs palettes, the energy_art steps,
     the home body's own cells for the rock (dft-sim render.rs) and the home sky.
   - Not built: the world renderer, a home body in the sim, machines.rs works, the fx light pass.
     That is a much bigger job, and the home base works without it today.
2. **The obvious skyline.** Accepted.
   - Works rise from the rock and hang from the band, stacked Kowloon-style, joined by filaments.
   - The five works are silhouettes, not labelled boxes: an egg, a bunker, a drum column, a
     trommel, bowls.
3. **Growth adds, never re-rolls.** Accepted. Places come from a fixed sequence seeded by the
   playthrough, and each run only adds to the count. Strata and drums are appended.
4. **The pulse has no drawing.** Partly built: see Cinematic 1. Its colour is PLASMA, not the
   furnace tier's palette. Revisit with the in-world sequence.
5. **The trip contradicts the game.** Accepted, built: the home panorama is used, no streaks, the
   swarm is in frame, and the route is a dotted thread of blocks.
6. **The thumbnail must be the game's own picture.** Accepted, built.
   - Slices from the body's own cells (render.rs).
   - Survey accuracy is shown as resolution: 8, 4, 2 then 1-block cells, some cells unknown and
     dark at low levels.
7. **One UI palette.** Deferred. The pages share INK/DIM/FAINT constants in homepages.rs; moving
   them to look.rs with the tree page's is a tidy-up for later.
8. **Hover is the building lit, not a box.** Accepted, built: the work's blocks step up, the rest
   dims, and one line shows at the bottom left. No outlines.
9. **Names invite bad shapes.** Accepted. The Wheel is a trommel (no casino), and the Forge is a
   converter egg whose mouth faces up, not a face.

## Game flow (ideas; hooks answered)

- **Hook 1, meta effects as a recorded economy overlay.** Accepted, built.
  - `Master::economy_overlay` produces "path+=value;..." and the game records it as the economy
    change "meta". replay.rs applies it, so replays build the same.
  - Brood seed uses it (+60 cutters, +150 t seed a level).
- **Hook 2, the haul by element.** Accepted, built. Each run's report holds its materials and
  elements; the book keeps them by material and element.
- **Hook 3, time and place as state.** Accepted, built: the stardate, the days, the light-years and
  the home position live in the book.
- **Hook 4, card count and ranges as data.** Accepted, built.
  - Count, size range, cap and strength are in data/campaign.toml.
  - Strength grows with Brood seed. Its 0.12 a level is not measured yet.
- **Hook 5, per-run statistics recorded in the sim.** Accepted, built: `Sim::run_report`.
- **Lever 3, distance costs.** Accepted: the pulse's share grows with the square root of the
  distance.
- **Lever 4, the starter swarm's size.** Accepted: Brood seed is in the first five upgrades.
- **Lever 1, energy pays the pulse first.** Rejected on accuracy grounds. A kilogram is worth
  2e10 E, so the swarm's energy would buy nothing.
- **Grade as a reward multiplier, more cards, rerolls, spores.** For Benjamin. They are in
  docs/design/upgrade-ideas.md.
