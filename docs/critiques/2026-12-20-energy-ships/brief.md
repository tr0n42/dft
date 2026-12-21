Subject: energy storage ships cruising above the swarm, five cell kinds as layered fluid, insect cosmetics (build)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science**
for the chemistry and the ground. **Spectacle** for the device" (docs/destructive-toybox.md:44).

What it is meant to do (Benjamin, 20 Dec 2026):
> I'm not sure about the colony concept. let's go back to energy storage ships but instead of being in the swarm they
> cruise above it. couriers come from and drop off at these ships. go ahead and implement a procedural system for
> growing these ships and a five part energy density system. Density works like this: each level is unlocked and the
> energy stored is 2x the previous one (multiplier also upgradeable). There are standard combustible cells, fission
> scells, fusion cells, antimatter cells, and singularity jet cells. make them look increasingly energetic up the
> density scale. the energy storage ships take cells and suspend the energy in a fluid (total sci-fi). we've already
> built fluids, but this fluid doesn't need to be exact to the cell on movement. it can just casually slosh back and
> forth as necessary to be pretty. density layers stack on one another logically like oil and water. Once you're done
> with energy storage ship funcitons and procgen, create a series of cosmetics we can apply to them. I'm thinking
> they're something like large mechanical bugs. do some web research to find example of beetles and other insects
> that we can base our builds off of.

And, the same day: "the general rule for power is that it's a delta and storage so we don't need to track every power
cell movement" (docs/art-direction/2026-12-20-energy-storage/choice.md).

Art direction: docs/art-direction/2026-12-20-energy-ships/ (brief.md, direction.md: the director's Replete Gaster, its
style choices 1-9, the five fluids and ten insect cosmetics; choice.md).

Code: git diff 8abfc0e..b3a49a4. Files: src/cells.rs (new: the store), src/units/accumulator.rs
(`energy_ships_work`, `store_view`, save and load), src/swarm.rs (`cell_level`, `cell_mult`, the store settled each
tick, `bot_buy` and `max_level`), src/economy.rs and data/economy.toml ([energy], the "cell density" and "density
multiplier" upgrades), game/src/eships.rs (new: the ships, their flight, slosh, fluids, couriers, kits),
game/src/drones.rs (its call), game/src/energy_art.rs (Accumulator cells flown to the nearest ship), game/src/camera.rs
(DFT_LOOK_SHIPS), game/src/bin/machineview.rs (--ships), data/tune.toml (`ship_kit`). Removed: game/src/colony.rs and
the old honeypot ship code in energy_art.rs.

Tests: src/cells.rs (2), game/src/eships.rs (2), tests/swarm.rs
`the_energy_ships_grow_and_denser_cells_hold_more` (output: at 1200 s, 8 ships, 10 -> 51 segments, reserve 254,588 of
255,000, all combustible; after fission is unlocked, at 1800 s reserve 460,247 of 467,980, held [242,020 combustible,
218,228 fission], layer shares [0.682, 0.307]).

Evidence, all in out/critic-tmp/2026-12-20-energy-ships/ (the machine viewer's pictures are on a black field: each
ship standing still, its head to the left, its fluid sloshing as after a turn `--t` seconds before; kits four a row
in this order: plain replete, hercules, goliath, stag / oil beetle, honeypot ant, tortoise, bombardier / trilobite,
ironclad, firefly; each ship a different seed, 6 segments growing to 9, its tanks holding all five kinds: shares 0.12
combustible, 0.14 fission, 0.12 fusion, 0.10 antimatter, 0.08 singularity, unless named):
- kits-0.2mpp.png, kits-0.5mpp.png, kits-2mpp.png, kits-6mpp.png, kits-20mpp.png: the eleven at those metres a pixel.
- kits-2segs-0.3mpp.png (2 segments), kits-9segs-0.5mpp.png (9).
- kits-combustible-half-0.5mpp.png (half full, all combustible), kits-empty-0.5mpp.png (empty).
- slosh-t0.5.png, slosh-t3.png, slosh-t6.png, slosh-t12.png: 0.3 m a pixel, 0.5, 3, 6, 12 s after a turn.
- game-close-0.5mpp-t120.jpg, game-close-0.5mpp-t136.jpg: the game (1280x720, 0.5 m a pixel), 120 and 136 s after
  landfall, dev planet, the camera on the first ship; the store full of combustible at 120 s (50k of 50k), 32k at
  136 s; both ships of the swarm's two in view; the grey speckled band is the mother swarm.
- game-wide-4mpp-t600.jpg: 600 s, 4 m a pixel; the planet's surface at the top, the mother swarm the band under it,
  a ship under that (the side away from the planet); the store at 30 of 50,000 E.
- game-layers-0.6mpp/: 30 frames a second apart from 120 s, 0.6 m a pixel, the layers drawn forced to 0.15, 0.12,
  0.12, 0.10, 0.08 (DFT_SHIP_LAYERS) so every kind shows in motion.
- The view is a cross-section: a slice through the planet. Not camera-up: the planet's centre is wherever the
  surface curves round.

Measured (DFT_DRAWPROF `shipprof`, ms a frame for the ships, 300 frames, this PC; DFT_SHIP_FAKE adds ships of 9
segments, all starting over the two-minute-old swarm, so all 48 are in view): 48 ships at 0.5 m a pixel median 11.47,
p99 15.65 (332,114 quads); at 2 m a pixel median 2.39, p99 4.35 (82,645 quads); at 6 m a pixel (before painting in
parallel) median 1.32, p99 1.87. The swarm's own two ships at 0.5 m a pixel: median 0.42, p99 0.57 (7,341 quads).

Scope: everything above is new: the store's rules, the ships' growth, look, flight, fluids and slosh, the couriers,
the ten cosmetics.
