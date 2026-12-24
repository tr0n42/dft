# The home base and the game loop

Benjamin, 23 Dec 2026, word for word in docs/critiques/2026-12-23-home-base/proposal.md. In short:
after a run the swarm burns all its energy and a share of its mass in a pulse that throws it to
light speed. It comes home in 8 seconds of fast forward with the stardate counting, and joins the
master swarm, a growing machine megacity. Its works open the statistics, the materials, meta
upgrades (a placeholder), permanent upgrades (the lottery, a placeholder) and the choice of the next
target: three bodies, each with a thumbnail, distance, estimated time, uncommon elements and a grade.
Confirm, and a new starter swarm goes out.

Built 23 Dec, after the critics and the art director reviewed the proposal
(docs/critiques/2026-12-23-home-base/, docs/art-direction/2026-12-23-home-base/).

## The loop

`play.bat` (the game with `--campaign`):

1. **The first meal.** A new playthrough starts on tutorial 0, the 1 km asteroid.
2. **The exit.** Once the core is harvested, the exit runs (src/units/exit.rs): recall, breakdown,
   departure. When the swarm is gone, the run's report (`Sim::run_report`) goes into the book.
3. **The trip home.** The pulse sheds its share of the arc and the trip plays (game/src/travel.rs).
4. **The home base.** The city (game/src/home.rs) and its pages (game/src/homepages.rs).
5. **Launch.** At the Survey array, pick a body and SEND. The starter swarm's load and its outward
   pulse come out of the hold, and the trip out plays while the body is built.
6. **The next run.** The new body opens paused under the trip; its arrival plays when the trip
   ends.

Quitting at home opens at home next time. Quitting mid-run starts that body afresh; F9 loads a save
of it. `home-base.bat` (`--home`) opens the home base at once, with a sample book of three made-up
runs if there is no playthrough yet; the sample book is never saved.

## The book (src/master.rs, saves/master-swarm.toml)

One account per material, every movement with its cause:

- **A run comes home.**
  - The core goes into the vault whole: its value is the meta currency, and its matter is never
    pulsed.
  - The pulse burns `share x (ly / 0.1)^0.5` of the rest: 10% for a 0.1 LY trip, at most 40%, and
    x0.8 for each level of Pulse lens.
  - What is left is held by material, in the proportions the run gathered them.
- **A launch.** It takes the starter load (seed, cutters, the furnace ship's fuel) and its own
  outward pulse from the hold.
- **The Forge.** Buying an upgrade moves mass from the hold into the city (`built_kg`) and spends
  core value.
- **Checked by tests/campaign.rs:** held + built + sent + pulsed equals everything brought home, to
  the kilogram over two loops.
- **The stardate.** The first date is drawn from the playthrough's seed (years 2400-3600). Years
  are Julian (365.25 days). A trip takes `ly x 365.25 / warp^3` days; 0.1 LY at warp 1 is 36.5
  days. Time on the body is added too.
- **The galaxy.** Every body of a playthrough shares one place in it (galaxy.rs `HOME`), so the sky
  only turns, never jumps.

## The Forge's first upgrades (data/campaign.toml `[[upgrade]]`)

The meta tree is a project of its own. These five work now:

| Upgrade | Does | First level costs |
|---|---|---|
| Warp coils | +0.25 warp a level (speed warp^3 c) | 60 core value |
| Pulse lens | -20% mass to the pulse a level | 400 kt |
| Brood seed | +60 starting cutters, +150 t seed a level; fleet strength +0.12 | 600 kt, 20 core value |
| Deep survey | more samples, narrower time band, then the core named and its purity | 200 kt, 30 core value |
| Wide survey | +1 element read a level | 300 kt |

- Each further level costs more (growth x1.8-2.5).
- Upgrades that change the starter swarm reach the sim as the recorded economy change "meta"
  (`Master::economy_overlay`, applied in replay.rs), so replays build the same.
- The Forge's sealed places (sappers, the Accumulator, tunnelers, more paths, finer shares, bigger
  bodies) are placeholders.

## The offer (src/targets.rs)

- **The draw.** Three bodies, drawn from the playthrough's seed and the expedition's number, so
  they are the same every visit. The draw prefers different kinds.
- **Five kinds** (data/campaign.toml `[[kind]]`), each with its rocks, porosity, boulders, core
  odds and distance: rubble pile, stony shard, metal-rich, carbon-rich, comet nucleus.
- **Size and core.** Radius 380-760 m. The core is 3.4-5% of the radius: iron mostly, nickel
  sometimes, copper rarely. Farther bodies lean richer.
- **The cap.** A body whose estimate is over 75 min (over the fleet's strength) is drawn again.
- **The estimate.** a x work + c x core radius x time to cut a core cell, fitted to 15 headless
  runs of generated bodies with even shares (`cargo run --release --bin targets -- --calibrate 15`,
  `--fit`, `--check`).
  - Typical miss 18%, four in five within 26%, worst 34%.
  - The band at each survey level holds the real time about four times in five: ±42% at level 0
    (it knows only the size and kind), down to ±25% at level 5.
  - The model's own floor is about 25%. A sharper estimate would need more terms (the opening's
    power) or a real forecast run.
- **The elements.** Sampled over the body (24 samples at level 0, 768 at level 5). The five
  commonest across the three are left off every card. An element is marked "?" when its share,
  give or take one standard error, overlaps a neighbour's.
- **The grade.** From the estimate's middle in minutes: F under 15, D 22, C 30, B 40, A 52, S 68,
  S+ 90, S++ beyond.
  To be replaced (Benjamin, 23 Dec): a difficulty relative to the swarm's current tech, shown as a
  thermostat-like scale, Moderate at the centre, notches out to Trivial (left) and Impossible (right) (docs/design/meta-tree.md, question 10).

## The screens

They are drawn to the art director's choices:

- **The trip.** The home sky in relativistic aberration (T1), the swarm's arc as a silhouette (T2),
  the pulse's share of the arc flashing and falling away (T3), a split-flap stardate (T4) and a
  dotted route (T5). It comes in over the world block by block, and goes out into the city or into
  the new body's world.
- **The home base** (redrawn 23 Dec after Benjamin: "The home base needs to be a swarm itself";
  docs/art-direction/2026-12-23-home-base/choice.md). game/src/homeworld.rs draws it in the world
  with the game's own machine painters, over everything, the home sky behind:
  - one grain (the director's S1, round 2): the scene is 640 x 360 cells of 2 m, each a whole
    number of pixels (3 at 1080p); machines at one run block a cell;
  - the master swarm: the run's drone painter (swarmview `Painter`), 11,000-17,000 drones at twice
    their run size on fast ropes and milling, one long mass (1,224 m wide) that swells round each
    complex's column and pinches to about half between, every complex deep inside it (Benjamin, 23
    Dec: "these structures need to exist within the main swarm"). At rest each complex lies under
    a veil of the swarm's dark body, about 55% cover in slow clumps (`home_veil`). Squads of 40 fly
    as ropes from complex to complex, each leg starting where the last ended. The swarm runs from
    the pointer: a hollow of 120 m that keeps area (r' = sqrt(r² + R²): no rim), ragged at its
    edge, easing in over 0.25 s and out over 0.7 s, with a wake closing over 1.6 s; a hovered
    complex opens whole. Body, veil and drones all part ("when we mouse towards a feature within
    the swarm, the swarm reveals it fully");
  - the Hoard: a stockyard of storage barges (storage.rs's designer, holds packed with what came
    home) in bays at 0.85 of their run size, more as the hoard grows, three shuttling into the
    swarm;
  - the Stellar Forge: a star in a cage, its stage by the Forge upgrades bought, drawn by the
    fusion star's rules (granules and lanes re-forming over 6-10 s, a step-down rim, a spot group,
    a bulge; FIRE, then PLASMA, then ION), the brightest thing in the scene, energy-ship beetles (eships.rs) siphoning plasma, a barge-hulled foundry
    sending new drones into the swarm;
  - the Gateway: a drydock holding the next starter vessel with a small swarm milling round it, an
    observatory on its gantry;
  - the Archive: spires with arcs jumping between them, the statistics scrolling above as tickers;
  - the Evolutionary Accelerator: vats with fluid and a drone inside each, a ring with a pulse
    running round it, globes with arcs inside;
  - hovering a complex lights it, dims the rest and parts the swarm round it; the homecoming
    streams the returning drones into the mass from the right.
  - home.rs is the overlay on it (hover, clicks, status, the tickers). Cost: 5.8-6.2 ms a frame
    at 1920x1080 before round 2; 8.9-9.3 ms after it (the body and veil drawn every frame).
- **Text.** The soft cut of DFT Block (corners cut, diagonals bridged: tools/blockfont_ttf.py,
  game/assets/fonts/dft-block-soft*.ttf) for every panel and screen; panel text 14 points at 1080
  high, scaled with the window (12 to 22).
- **The pages.**
  - Gateway (game/src/starmap.rs, 23 Dec: "make it a crude 3d galaxy map with planet selection a
    la the Spore new game selection screen"): it opens on the home galaxy from above, 60,000
    stars sampled from the same model the sky is painted from (galaxy.rs `Galaxy::at`, weighted
    to young light so the arms show), the master swarm marked, and zooms in over 3 s to the local
    sector: 900 stars within 130 LY, rings at 25, 50 and 100 LY in the galactic plane, home, and
    the three targets as diffraction-spike stars on stems to the plane at their real distance
    (direction from their seed; spikes as long as the grade, none for F and D, 7 blocks for S++)
    against a dim, cold field, so warm and spiked always means a destination; two nearer star
    fields (4,000 and 1,200 LY) keep the zoom from going black; labels land last and keep off every
    star. Drag turns it, the wheel zooms (0.45-2.5x), it drifts round by itself.
    The zoom replays every time the Gateway opens. The galaxy's own features show where they are
    (galaxy.rs `Galaxy::features`, the same list the sky draws from: 700 nebulae along the arms,
    40 giant complexes, 300 open and 150 globular clusters, 3 dwarf galaxies).
    Hovering a target opens its one window: name, grade, kind, the body itself turning (Benjamin, 23
    Dec: "generate the actual planet then zoom out to make the thumbnail ... create a surface map of
    the same planet? then turn it into a sphere and rotate it?"): a 256 x 128 surface map made by
    the generator (`Planet::surface_material`: the body's skin read anywhere on the plane, the
    commonest of five samples a texel, its depth wandering so bedrock shows in places; every body's
    fingerprint unchanged), wrapped on a tilted sphere inside the outline of its slice, lit in
    four steps, unsurveyed ground in grey hatched patches by survey level, distance and trip time, size, core, time
    to core, the elements with bars. A scan column sweeps the sphere every 6 s; a route of ION beads runs
    from home to the target hovered or picked. A click picks it; SEND sends the starter swarm. Offers reach
    100 LY now (data/campaign.toml kinds' `ly`); later missions can widen the sector.
  - Archive: the statistics and the meals.
  - Hoard (23 Dec: "much like the periodic table and codex ..."; then "one page as a periodic table
    and then have another tab for a material catalog"), three tabs:
    - ELEMENTS: the periodic table, each element lit by the mass gathered (stepped fire palette by
      log mass, a key, a count, a card on hover with name, mass and share);
    - MATERIALS: a card for every kind of matter in the game (532), after the run's own materials
      page (stockpile.rs): a grained swatch, how much is held, worth and hardness; blanks ("???")
      for those not yet found; a hover card with state, gathered and held, composition, density,
      worth, hardness, melting point; scrolled by the wheel;
    - BROUGHT HOME: the machines and parts (exit.rs `home_units`, `RunReport.units/parts`,
      `Master.units/parts`).
  - Forge: the upgrades and the sealed places.
  - Wheel: "not yet".

## The statistics the Archive keeps

`Master::stats`:

- **The long way:** stardate, first meal, years passed, light-years, jumps, expeditions, time
  feeding.
- **Mass:** eaten, held, built into the city, sent out, burnt by pulses, biggest haul.
- **Cores:** taken, value held and spent, fastest and slowest, best grade beaten, count by kind.
- **Swarm:** cutters built, most at once, crushed, burned, starved, worn out; haulers built; most
  cargo ships; most barges.
- **Run trees:** upgrades by branch, research spent.
- **Power:** energy made, fuel burnt, energy lost to the dark, brownouts.
- **Matter:** materials and elements found, the commonest, the rarest element, bodies eaten, the
  last.

## Testing hooks

- `DFT_BOOK=path`: another book, the player's left alone.
- `DFT_HOME_PAGE=survey|archive|hoard|forge|wheel`: open a page.
- `DFT_TRIP=home|out`: start a trip at once.
- `DFT_AUTOPLAY=1`: at home, send for the first body after 3 s.
- `DFT_TRIPDBG=1`: frame costs.
- `DFT_HOME_MOUSE=x,y`: the pointer at these shares of the window (the swarm parts there, and a
  complex under it opens), for filming.
- `DFT_MAP_AT=s`: hold the Gateway's zoom at s seconds in; `DFT_MAP_PICK=i`: pick target i.
- `DFT_HOARD_TAB=0|1|2`: open the Hoard at a tab.
