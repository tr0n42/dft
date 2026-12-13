# Response: cutters and haulers as built, and every machine generated (13 Dec 2026)

Verdicts: art rework, cinematic rework, accuracy rework, performance pass
with changes. Benjamin then asked for the art critic to study "that grimy
Noita-style art ... the sapper and the sawrm-based stuff that we beuilt a
proceduralengine for": art-style-study.md (rework, with the style written
down as rules R1-R9). Changes in c43498a (cargo, legs) and the commit after
it (the machines). Films: out/units/asteroid-v2, out/units/devplanet-v2.

The two art reviews and the cinematic one agree on the main thing: the
cutter was a third of the ground's grain, and every machine was drawn as
turned quads off the pixel grid. The performance critic's challenge (one
quad per machine from an atlas) and the art critic's (bake on the grid at
16 angles) are taken together: designs are baked at 16 turns, drawn as
upright cells snapped to pixels.

## Art (review)
1. Soft edges off the grid, `rot_square` (blocking): **accepted**. New
   machines::Raster: a machine's blocks, in its own frame, are laid onto
   upright cells a ground cell in size (a pixel's worth of whole metres
   zoomed out), its middle snapped to whole pixels, single holes the turn
   leaves filled. Turns go in sixteenths of a circle, a step held until
   three quarters past it (`steady_angle`; haulers; a cutter's turn is its
   flight's heading, fixed for the leg). Every unit's pen (sapper,
   tunneler, heat sink, forester, abductor, spotter, crews) draws through
   it; `rot_square` is gone.
2. Cutters at a third of the grain (blocking): **accepted**. Generated
   cutters in 1 m blocks, 4-5 m long and 3-4 high, drawn whenever a metre is
   a pixel or more (was 6 px a cutter, 0.167 m a pixel). Zoomed out, a mark
   about its size (3.5 m), never under 2 px.
3. Two shapes in loose pieces (blocking): **accepted**. The ten shapes are
   gone; every design and every baked turn is checked one piece by a test
   (`every_cutter_is_one_piece_with_its_organs_at_every_turn`).
4. Lights not through `fx::emit` (major): **accepted**. A cutter's eye
   emits (reach 3 m, 0.3, the mockup's), up to 3,000 in view; a hauler's
   lamps (5 m, 0.55 × pulse) and its vents' flames (6 m, 0.8) emit, up to
   600 haulers. Machines are still not solid to the light pass (study
   finding 3): **open**.
5. Working cutters read as an outline (major): **accepted** in part. They
   are now 4 m machines in blocks at the face, not 3 px marks; zoomed out
   the mark is its size. The flat grey and the 0.55/0.6 inner layer of the
   marks are unchanged: **open**.
6. The hauler a box (major): **accepted**. Generated haulers (12 per body):
   the hold behind a carapace rim of staggered plates, spine processes,
   a head with 2-4 eyes and a stepped horn, a tail of 3-5 tapering segments
   with dark vertebrae, two vents with a sagging cable between, six
   tentacle sockets. Bone bands staggered arm to arm (no pale bar).
7. Hauler mark an outline; sub-pixel hulls (minor): **accepted**. The mark
   is one hull block its size with the lamp at its middle; cells never go
   under a pixel (whole metres a block zoomed out).
8. Tentacles pop (minor): **noted**. The sway is unchanged (whole blocks,
   0.7 rad/s).
9. Palettes copied (minor): **accepted** in part. look::Metal holds the
   machine palette (Dark, Sinew, Armour, Strut, Bone, Light) and
   look::VENT_FLAME; cutters and haulers use it. units.rs still has its
   copies: **open**.
Proposal: variation now comes in whole blocks; tech-level growth will
regenerate with more blocks, never scale. Silhouette test at real sizes and
palette tests: **open**.

## Art (style study)
1-2: as review 1-2. 3: as review 4 (machines solid to light: open). 4: as
review 7. 5: as review 6. 6: as review 3. 7: as review 9. 8 (the reference's
own lapses): **accepted**: the vent flame flickers on a slow sine, not at
random; it uses three steps of a fire palette.
Challenge (bake on the grid at 16 angles, hysteresis, pixel snap):
**accepted** as above. Cutters are baked per variant at 16 turns once per
body; haulers and units are laid on the raster each frame.
Too small for the organs at 3 × 3 (proposal): **accepted**: 4-5 × 3-4.

## Cinematic
1. Cutter at a third of its size (blocking): **accepted**, art 2.
2. Cutting has no beat (blocking): **accepted**. Each cut seen on screen
   (a drone's leg out ends at its cell) throws three chips in the face's own
   rock colour and one hot spark (`fx::spark`, on the lever's Sparks part).
   The cutter's cargo cell flying home shows that rock.
3. Hauler lost its thrust flame and lights (major): **accepted**. Flames
   under both vents while lifting, flying back or settling, 2-3 blocks,
   hottest at the vent, with light.
4. Streams thin lines (major): **open** (the ribbon is still at most 3 m off
   the line).
5. Haulers don't stir smoke (major): **open**.
6. The hand-over invisible (major): **open**. The cargo cell now shows;
   the feeding arms reaching for a cutter is not built.
7. Bucket under a crown (minor): **accepted**. Outer arms spread more at
   rest (+0.4 flare).
Identity actions and lever parts (`spectacle_cut_spray`, `_thrust`,
`_feed`, `_shove`): **deferred** to the next step with the hand-over; the
chips already ride the lever's Sparks part.
Challenge (generate the gait, keep the hull): **partly**. Both: hulls are
generated (Benjamin asked for every bot generated), and behaviour by the
seed is the next step.

## Accuracy
1. Cargo deleted when a machine dies (blocking): **accepted** (c43498a).
   `spill_cargo`: the cargo's share of each material falls back as whole
   cells, flung in clumps at the machine's speed; what isn't a whole cell
   stays on its way, in the books. Swarm tests (books balanced) pass. The
   scrap itself still comes to rest below the wreck (`bodies.wreck`):
   **open**.
2. Holds 50-80 times too small (major): **rejected**, with a change. The
   swarm holds matter compressed: storage ships at 150 t a cell
   (storage.rs `KG_PER_HOLD_CELL`, its lore: "about fifty times as dense as
   rock"). A hauler's hold is now exactly that many cells
   (`hauler_hold_cells`: 5,000 t → 34 cells), so one drawn cell holds what
   a storage ship's does. Uncompressed would mean 60 m haulers or 60 t
   holds; that is a game call for Benjamin, noted here.
3. Metals cut too easily (minor): **deferred** to the economy pass.
4. cargo_kg comment (minor): **open** (economy.toml).
5. Cargo colour from the whole swarm (minor): **accepted**. From the
   drone's own cut when it was seen, else the swarm's mix.
6. Rock burned for energy goes nowhere (minor): **deferred** to the economy
   pass.
7. Tooth metal (minor): **accepted**. Teeth are pale metal (Bone), not a
   named metal.

## Performance
1. Flow field walked every frame per drone (major): **accepted**
   (c43498a). Each leg's ways in and their lengths are kept (sharded, keyed
   by the field's id); only `along` is walked each frame.
2. No stress scene at close zoom (major): **open**.
3. `quads` can't show haulers (major): **open**.
4. Hauler drawing serial (major): **noted**. Still serial; the hull now
   goes through a hash map per hauler. Measured in the devplanet-v3 film
   (one run, 2x, about 8,000 drones): 60 fps every second, worst frame
   17.4 ms; the main thread's work 3-4 ms zoomed out and 8-13.5 ms at 0.2
   and 0.1 m a pixel, of which the drones' part up to 6.3 ms (before: 12.75
   ms main with 11.8k drones at 0.2, the critic's figure). The close-zoom
   stress scenes (2) are the next measurement.
5. Packet lump (minor): **open**.
6. The brief misdescribed the films (minor): **accepted**. They ran at 2x;
   corrected in brief-art-style.md.
Proposal: generation is seeded per variant, single-threaded, drawing only
(nothing reaches the simulation). Atlas challenge: taken as baked turns;
blocks are still quads, not one textured quad per machine: **open**.
