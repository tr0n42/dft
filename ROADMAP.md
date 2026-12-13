# The Dark Forest Theory: roadmap

New session? Read HANDOFF.md first (how we work, how to set up a PC, what
was done last), then this file. Last updated 13 November 2026.

## The documents

Everything we have written down, and where it lives. The design docs live in
claude.ai (the DarkForestTheory project); `docs/design/` holds Markdown
snapshots (pulled 10 Nov, see its README). Edit the live doc, then re-export.

| Document | What it is for | Where |
| --- | --- | --- |
| HANDOFF.md | How we work with Benjamin, setting up a PC, the latest work in detail, the last session's report ("handoff digestion") | repo root |
| ROADMAP.md | This file: what's built, where we are, what's next | repo root |
| README.md | How the code and data are laid out; the tool `.bat` files | repo root |
| CLAUDE.md | Short standing instructions Claude Code loads every session | repo root |
| The Dark Forest Theory — Plan | The master plan: vision, architecture, milestones, geology passes, decision log | [live](https://claude.ai/artifact/4Wfryd7cBArfBR7cx6SkCr) · `docs/design/game-design-plan.md` |
| Swarm Production Design | Production in the swarm: parts, factories, the director's queue, energy, heat-sink bots and tunnelers, build phases, carry-over between runs | [live](https://claude.ai/artifact/3LKCygqRGZSwUVzDd1CktB) · `docs/design/swarm-production.md` |
| Element Abundance Master Table | All 75 elements against Earth's crust, specialties and their odds, rarity-priced parts, the meta-tree bias | [live](https://claude.ai/artifact/2yb9kfVeL86XptSLn7KX7Y) · `docs/design/element-abundance.md` |
| Life L1 — Procedural Flora Design | Plants: genomes, the growing-tip engine, niches by chemistry, defences | [live](https://claude.ai/artifact/Ss3ZUbdBKLF9Kk3dJbrS4o) · `docs/design/flora-design.md` |
| Swarm foundry mockup | The machines' look (factory, refiner, fabricator, couriers, storage ships; the Units and Replicators pages: every specialist) | [live](https://claude.ai/artifact/F1JNmmbvsJ247V5VZPhQvi) · `mockups/swarm-foundry.html` (open the file in a browser) |
| Sapper proving ground | The sapper blast's reference (rays, cracks, rubble, plume); the game's blast is ported from it | `mockups/sapper-proving-ground.html` |
| Planet Viewer | Pictures of every body | [live](https://claude.ai/artifact/DGDJXTtTUNXxRk2LrrJsFx) · built from `viewer/` |
| Glamour Pass Results | The 5 Nov report on the glamour dial, block textures and dig backdrop | [live](https://claude.ai/artifact/BMYPm1ASX6BQk9jh4TPaSo) |
| Performance history | Every "500k cutters with X" bench run: cost per unit, per machine and commit | `perf/history.csv` (`unitbench`) |
| Measured abundance | What each body holds, element by element | `data/reference/abundance*.csv` (`cargo run --release --bin abundance`) |
| Locked fingerprints | The generator's locked output per body | `data/reference/fingerprints.toml` |

Not yet written down as a doc (the decisions live in HANDOFF.md and below):
the Fauna L1 design (animals, panic, abductors), the unit roster's final
designs, and the economy pass's two tech trees.

## Where we are (13 Nov): reassessment

The plan of 10 Nov said "next: production, step 2". We went elsewhere for
three days. Most of that work still serves the plan:

| Work since 10 Nov | Where it fits | State |
| --- | --- | --- |
| Universal Drone Replicator and the specialists (sappers, tunnelers, heat-sink bots, foresters, abductors) | Swarm Production Design's ground units, built early for testing; the meta tree earns them later | built, waiting on a PC look |
| Hovering haulers, procedural legs, crab forester, spider abductor, the lighting engine | Unit beautification (later phases), done early from the mockup | built, waiting on a PC look |
| Sapper blast physics, charges, the fuser, uranium in rubble | The sapper's design; the fuser is a first refinery module (production) | built, waiting on a PC look |
| Explosion foundations: shared rules for caving, swelling and the look of every blast (docs/explosion-rules.md) | Benjamin, 30 Nov: one modular system for every kind of charge | built 30 Nov to 1 Dec, waiting on a PC look |
| Levels of detail for ground moving in bulk: on screen at any zoom it moves, in blocks about a pixel past 2 m a pixel; craters of any size (docs/explosion-rules.md, rule 6) | Benjamin, 1 Dec: any force on any amount of material, cell by cell only where it can be seen | built night of 1 Dec, waiting on a PC look (test-huge-blast.bat, up to 10 Gt) |
| Working ahead of a blast: a charge counting down has its crater, kicked-up ground and shock field worked out during the countdown, so every blast up to 10 Gt starts on time (docs/explosion-rules.md, rule 10); also narrower fissure cracks (no dark web), dome jets over the dome, huge blasts drawn and thrown at a pixel's detail | Benjamin, 1 Dec: we always know when a blast is coming, so compute ahead; then keep going on the physics until 9am | built 1 to 2 Dec, waiting on a PC look (test-huge-blast.bat) |
| Things when they happen, not in stages: a buried blast's rock broken and loosened up to the ground as its shock passes (10 Mt by 1 s, was 16 s), its cavity's rubble settling while the dome rises; a fissure charge's ground slumping as its cracks cave in (1.7 s, was 23 s), its rock loosened by 5.5 s (was 23); ground made ahead, cracks and column decided on all cores (docs/explosion-rules.md, rules 5 and 11) | Benjamin, 2 Dec: everything happens in stages instead of when it would physically occur; work on settling until 9am | built 2 Dec, waiting on a PC look (test-huge-blast.bat) |
| One explosion: air blasts tear up and throw the ground; a rolling wave of material for air blasts and base surges; a buried burst's crater filled until its dust clears; nothing pops (eased fades, dithered opacity); the shock a whole sphere meeting the ground; explosions in the world's own grain (docs/explosion-rules.md, physics rule 12, look rules 2, 7, 10, 11) | Benjamin, 3 Dec: explosions jarring against the world's detail; look at the explosion holistically | built 3 Dec, waiting on a PC look (test-huge-blast.bat) |
| Kinetic strikes from orbit: mass, speed, shape, material, angle, heading; rods go off underground, slugs at the surface; shallow ones throw downrange; called in with a lead, seen coming in (docs/explosion-rules.md, rule 13) | Benjamin, 3 Dec: spotter drones will call in kinetic artillery from space | built 3 Dec (spotters to come), waiting on a PC look |
| The destructive toybox: every weapon in tiers with its explosion, effects and levers; ion cannon, solar lance, plasma bolt, annihilation beam and seismic resonator listed as coming (docs/destructive-toybox.md) | Benjamin, 3 Dec | listed 3 Dec |
| Settling in blocks zoomed out: slopes slump a screen block over at once (built 2 Dec); a block-column store for the biggest bursts (10 Gt and up still run slow for a while after the dome bursts) | 2 Dec: the next step for any force on any amount of ground | partly built (HANDOFF, "Things when they happen") |
| Plant life cycle (L1e), plant sway | Life L1 | built; sway approved |
| The CPU fix (off screen approximated) | Keeps the game playable as units are added | done |
| The unit platform (`src/units/`), samecheck, the "500k cutters with X" bench | Benjamin's 13 Nov workflow: measure each unit's cost as it is designed | done; stage 1 baseline recorded |
| The Dev planet and placeholder animals | One body that exercises every drone; a first step toward Fauna L1 | done, waiting on a PC look |

Still skipped since 10 Nov: production steps 2-4 (machines placed along the
mother swarm, distance delays, swarm-built machines, their drawing, hauler
landing spots), energy as an economy, L1f plant panic, Fauna L1 proper, the
economy pass (tech trees), and a long list of things waiting on a PC look
(everything marked so below).

**Proposed order, for Benjamin to confirm:**
1. **A PC-look session:** test-sandbox.bat (every weapon, the smoke
   and every drone in one place); note what looks wrong.
2. **Unit design, one stage at a time** with the bench (agreed 13 Nov):
   cutters and haulers to what Benjamin wants (stage 1), then sappers,
   tunnelers, heat-sink bots, foresters and abductors. Each unit's work is
   added to the Dev planet; the unit bench (`unitbench`) after each.
3. **Production steps 2-4**, now with the whole roster to build: placement
   along the swarm, distance delays, swarm-built machines, drawing, hauler
   landing spots. Then energy.
4. **Life:** L1f plant panic, then Fauna L1 (real animals replacing the
   placeholders); then the economy pass and M7.

## Units: the roster and the "500k cutters with X" bench

Each unit's code is its own file in `src/units/` (cutter, hauler, sapper,
tunneler, heatsink, forester, abductor; shared code in `platform.rs`).
`cargo run --release --bin unitbench` runs 500,000 cutters with the units designed so far
(`perf/stage.txt`), times each unit's code and appends to
`perf/history.csv`; `samecheck` proves a refactor changed nothing. Details
in HANDOFF.md.

| Stage | Adds | State |
| --- | --- | --- |
| 1 | cutters + haulers | working; Benjamin's design pass is next. Baseline 189 s real for 20 game min |
| 2 | sappers | **v2 built 25-26 Nov, waiting on Benjamin's look**: made to order where cutters struggle, depth from yield, loosened column, blasts kill |
| 3 | tunnelers | **v2 built**: the opener (value targets through the fog, curved shafts, magma caps, crew, self-destruct) |
| 4 | heat-sink bots | **v2 built**: small pools cooled; frozen passages through magma under caps, with a crew |
| 5 | foresters, abductors | **v2 built**: UFO flight past the swarm's edge, retire when a new one is quicker, fire out of sight, spitting animals, laser gore; the mockup's look |

**Ground units v2 (25-26 Nov):** agreed class by class with Benjamin
(`docs/design/ground-units.md`), built and tested overnight; how it went,
problem by problem: `docs/ground-units-notes.md`; the v2 page with demos and
summaries per unit (link in HANDOFF.md). Testbeds: `data/bodies/test-sappers.toml`,
`test-tunnelers.toml`, the Dev planet (now with spitting herds);
the Watch panel in test-sandbox.bat, `unitlab`; tests in `tests/ground_units.rs`.

Loose bolts found so far (measured, not fixed) are listed in HANDOFF.md.

Heat-sink bots, tunnelers, sappers, foresters and abductors still need the
meta tree to earn them, and Benjamin's look and tuning. Premium units (magma
diver, seer, beam relay, deep hauler, core lance) come later through the
per-run tech tree.

**Sappers' uranium, settled 12 Nov (built, tests pass, waiting on a PC look:
test-fuser.bat):** the refinery's fuser (src/fuser.rs, `[fuser]` in
data/economy.toml) fuses two atoms into one heavier (atomic numbers add up,
kg in = kg out, 250 E a kg) to keep 16 kg of uranium in stock, making short
partners first from common atoms (Fe+Fe=Te, Ca+Ca=Zr, Te+Zr=U). With no
uranium to be had or fused, a sapper gets a conventional 5 kt charge cast
from the stockpile (`[[units.sapper.charge]]`: RDX 3,125 t, else aluminium
or magnesium + oxygen slurry 5,000 t). A nuclear blast leaves half its
unreacted uranium (~3.9 kg) in its rubble; cutters bring it back.

**Life, agreed 12 Nov:** finish plants first (L1e life cycle: built; L1f
panic next), then carry it to animals (Fauna L1, simple wildlife; research
on creature generation done: skeleton plus parts, mirrored masks for small
life, IK/verlet motion, boids for flocks and schools; small life as swarms
at 1 m scale). Panic rules: no planet-wide doom meter; each species reacts
only to the share of its own kind eradicated; most species don't react,
they just die off; stages: stress colours, mass bloom, exodus. Exodus only
for advanced species with complex organs, about one living world in three,
one spectacular launch. Defences (damaging drones) come later. Captured
animals give a value bonus over laser-cooked ones (the placeholder abductor
credits live catches at 2x), and each capture's seed is recorded for a
menagerie. Placeholder herds on the Dev planet (src/fauna.rs) stand in until
Fauna L1.

## M6, the native game (in progress)

- G1 window and planet: done.
- G2 live simulation, drones, speed keys, F1 dev panel: done.
- Optimization pass (O1 drones drawn cheaply, O3 work search, O4 detail
  only where you look): done. O2 (screen updates without waiting) deferred:
  the logs show it costs the simulation about 2%.
- G3 looks (textures, bevels, colour schemes, ghost backdrop, stars,
  atmosphere): done. The backdrop's parallax waits for a custom shader.
- G4 fog of war: done.
- G5 camera director, zoom limit, manual override: done.
- Falling chunks (orphan push, soft rock crumbling and shattering, hard rock
  rolling, gouging and crushing, weak strips snapping): done, shelved for
  tuning.
- **G6 saves and autosave, plus a PC benchmark: built, waiting on a PC test.**
  F5 saves, F9 loads the newest, the F1 panel lists and loads saves, autosave
  every 5 minutes and on closing (last three kept), continue-game.bat. The
  benchmark suite saves and loads at every size. Kept only roughly: drones
  mid-trip come home empty, rock in the air is lost.

- **Universal Drone Replicator and the specialists: built, tests pass,
  waiting on a PC look (test-replicator.bat).** See HANDOFF.md. Extra
  factory bays (`[units]` in data/economy.toml) build sappers, tunnelers,
  heat-sink bots, foresters and abductors (abductors only where there are
  animals: the Dev planet), each only on bodies where its skill has work
  (`cargo run --release --bin unitcheck` prints every body) and only while
  there is work. Behaviours in src/units/*.rs (one file per unit, since
  13 Nov), drawing in game/src/units.rs, tests in tests/specialists.rs. New parts (nuclear
  charge, lattice core, tripod leg, cutting laser...) priced by
  tools/recipes.py; the charge takes uranium only. Sappers that are
  destroyed go off (chains). Drawn from the mockup's designs but not yet
  seen on screen.
- **Hovering haulers: built, waiting on a PC look.** They never land; six
  squid tentacles hang from the belly (game/src/drones.rs).
- **Production skeleton, step 1: built, waiting on a PC test
  (test-barren.bat).** The swarm arrives as a fleet: the factory releases
  1,000 cutters, the storage ship brings ~97 t of refined elements and 6,000
  E ([production] in data/economy.toml), and there are no haulers. The
  fabricator (src/production.rs, the work in swarm.rs) makes parts from
  refined elements only, one kind at a time (3 s to switch, 1 t/s), the
  next hauler's parts first when a hauler bay is free, then the next
  cutter's, finishing each run (every order waiting and parts for 100
  cutters and 2 haulers kept ahead) before switching. The factory has 4
  cutter bays (0.5 s a cutter: ready as soon as the parts are) and 2 hauler
  bays (5 s); haulers and cutters are ordered (the director's orders queue)
  and built there, paying energy when a bay starts. Benjamin: units must
  reach the many thousands, so building is quick and the fabricator's parts
  are the limit. On the tutorial body the first hauler is out by 1 minute;
  10 minutes in: 1,902 cutters and 49 haulers built (2,380 cutters alive).
  F1
  shows a "production" section. Saves from before still load. The game
  always plays the real economy now: free drones are only for benchmarks
  (`--bench-drones`).
- **Production phase 1, parts: built, waiting on a PC test (test-barren.bat).**
  The design's ten parts (neural core, behaviour chip, servo, power cell,
  frame strut, armour plate, cutting head, hold module, heat sink, lift
  vane) are in the [recipe] tables of data/economy.toml, written by
  tools/recipes.py. Each part is a mix of components (wiring, electronics,
  frame...) priced by rarity as before; units are built from parts (a
  cutter is still 100 kg, a hauler 2 t; the design's part masses were
  first guesses). The swarm keeps parts ahead for 20 cutters and a hauler,
  made at once from the stockpile, and makes any part short on the spot
  (fabricators come in phase 2). The stockpile window's Parts tab shows
  each part on hand, made, per cutter and hauler, and what it is made of
  now; matter counts "made into parts". Saves from before still load
  (parts stock empty). Heat sinks are in the catalogue but nothing uses
  them yet.
- **E1 stockpile and recipes: built, waiting on a PC test (test-barren.bat).**
  Every element delivered goes into the mother swarm's stockpile (recipes.rs).
  Cutters (100 kg) and haulers (2 t) are built from parts (frame, motors,
  wiring, electronics, battery, electrodes, cutting head, composites, bulk),
  each made of the best element on hand, with stand-ins that take more mass,
  ending in aluminium or silicon so plain rock always builds. The swarm
  arrives with 1,000 cutters, builds only as many as the flocks have work
  for, has no cap, and opens a new flock when every flock is full and the
  stockpile can pay for its hauler and a first crew. F1 shows the stockpile
  and what cutters are being made of. Next: upgrades that add to the starting
  swarm; recipes for scouts, refiners and tunnelers; rare elements buying
  better drones (tungsten heads cut faster, copper wiring saves energy).
- **Stockpile window, finder, storage drones: built, waiting on a PC test.**
  A periodic table of the stockpile (its own window, starts collapsed, the
  round's score in its title: all matter the swarm holds). Clicking an
  element glides the view (zoom kept) to the nearest ground made with it and
  outlines the largest body of that material in view (others marked).
  The mother swarm thickens with the stockpile, and big storage robots (one
  per 20 kt held, 30 m long) drift in it. Next: storage drones as real units
  with a recipe and a capacity the stockpile can't exceed.
- **Eyedropper: built, waiting on a PC test.** Rest the mouse on the ground
  for two seconds: a card with the material, its elements, its worth, and how
  it behaves (hardness and cutting time, density, melting and boiling,
  temperature now). Uncharted ground under the fog says so.

- **Couriers, falling storage, blasts: built, waiting on a PC test.** What
  the swarm spends from its stockpile is carried by couriers from the newest
  storage drone into the swarm; that drone's hold empties from the top, and
  empty, it drops out of the sky and blows a crater for its size (F9 drops
  one, as a cheat). Every explosion now digs: the ground in its crater is
  thrown out and up as loose matter. Explosions are drawn in blocks: a
  white-hot core, fire cooling to smoke, a dust ring on the shock, falling
  embers, the swarm's lights scattering. Next: refining matter into
  elements, and factories that build drones (couriers will feed them).
- **Production phase 0, the full element table: built, waiting on a PC
  test.** 75 elements (everything to radium but the lanthanides, plus
  thorium and uranium). 33 new minerals carry them (pegmatites by granite,
  platinum-group minerals with chromite, pods of zircon, uranium, helium and
  radon gas, celestine, baryte, borax, bromine salt and iodine caliche
  anywhere their host rock is); each common rock carries the two trace
  elements it is known for. The stockpile shows the whole table: a slash for an
  element not on this body, three dots for one only in traces, and a Raw /
  Refined split (the swarm refines 50 t/s for now; refiner ships later).
  Measured abundance per body: `cargo run --release --bin abundance`
  writes data/reference/abundance.csv; the master table lives in the
  "Element Abundance Master Table" doc. Not done yet: warm ground around
  uranium and thorium (comes with radioactivity).
- **Planet specialties, priced recipes: built, waiting on a PC test.** Rock
  keeps at most two trace elements; each body instead rolls 0 to 3
  specialties from its seed (data/specialties.toml: rich veins, a trace
  element all through a common rock, districts rich in some ores and poor in
  others) and sometimes a jackpot lode (megatons of gold, platinum, silver,
  uranium...). The stockpile window names them ("This body:", hover for the
  real deposit it riffs on). Gold is down near the other precious metals.
  Drone parts list their elements rarest first; every step toward common
  ones costs more (tools/recipes.py), ending in "anything solid".
  `cargo run --release --bin abundance -- --odds 200` writes how often each
  specialty rolls per body type.
- **Natural baseline, asteroid pit stops, meta-tree bias: built, waiting
  on a PC test.** Every ore forms in only a share of the places it could
  ([geology.scarcity], tuned by tools/tune_scarcity.py from
  `abundance -- --plain`) so the plain generator holds each element at
  roughly Earth's-crust levels; cores, meteoritic iron and gas pockets have
  natural compositions. Richness comes from specialties: asteroids and
  comets roll more, often hold a jackpot, and alone roll 22 element caches
  (big pods of one ore). Each body spec has a `bias` (element and specialty
  weights, jackpot odds, extra rolls) for the meta tree to steer.

## Later phases

- **Map icons.** Zoomed out, drones are now plain grey specks whatever
  they're doing. Give the zoomed-out view proper minimap icons instead:
  flocks, haulers in flight, the mother swarm, storage, hot spots.

- **Boulder testing.** A test bed for falling chunks: scripted scenes (an
  overhang cut free, a slab on a slope, a soft block dropped from height, a
  boulder rolling through a working flock, a chunk hanging by a one-cell
  strip) on bodies from the rubble asteroid to Earth size, run by script with
  the camera on them, logged (pieces, drones crushed, ground gouged, how far
  things went, time to rest, cost) so the chaos can be tuned by numbers.
- **Drone behaviour, rebuilt (in progress).** Cutters and haulers, no
  steering, reckless drones. Scouts, Refiners and Tunnelers are parked until
  the economy pass.
  - D1 cutters and haulers: done, waiting on a PC look. Cutters cut cell
    after cell into a hold (denser rock fills it sooner), burn part of their
    cargo for their own energy and are lost if they run dry, and unload into
    the hauler over their flock. Haulers fill visibly, lift straight up to
    the mother swarm when full (or after 10 minutes), unload and come back.
    More haulers are sent where cutters stand waiting; broken ones are
    replaced.
  - D2 the mother swarm and the flock AI: done, waiting on a PC look. The
    mother swarm arrives over one spot and grows into a single long cloud
    around the body from a share of what is delivered, on a circle 400 m
    above the body's highest ground; haulers unload at its nearest point.
    Flocks follow their work, split to cover new ground, merge when out of
    work or on top of each other, and send cutters to a
    neighbour on hard going. Spare and broken haulers blow up, scattering
    their scrap nearby; worn-out cutters just shut down and fall as scrap.
  - D3 the swirling cloud up close: done (drawing only). Cutters waiting
    at their flock circle the hauler in a loose cloud, weave in flight, and
    hover and dart about the cell they cut; a slow shared flow makes nearby
    drones drift together. Off when drones are too small to see apart.
  - D4 out-of-sight shortcuts and camera events: done, waiting on the PC
    benchmark. Out of sight, the search for big chunks of rock cut free
    gets a tenth of the effort and skips rock hanging by a thread (rock
    checks went from half the simulation's time to about a fifth). The
    swarm reports what happens (a hauler lifting off full, a new flock,
    flocks merging, explosions, breaches into caves, lava or seas, rich
    ore, drones lost) and the camera director goes to look; F1 shows why.
    New cutters drop from the mother swarm in 20 s at most.
    After the PC benchmark: falling rock out of sight lands at once instead
    of tumbling; scrap and worn-out cutters drop to the ground (and can be
    eaten again) instead of hanging in the air; flocks left without cutters
    end and their haulers retire; the mother swarm finds the true highest
    point; the camera only counts what happens where drones are at work, and
    cuts instead of sweeping across a long way; zooming in no longer blinks
    (a piece of the coarser tile shows until the finer one arrives); drones
    on screen keep moving through slow simulation steps; big releases of
    waiting drones are spread over a few seconds.
    After the second look: the half-second hitch was the big rock-check
    (every 10 game seconds, 70-100 ms); it now runs a little every step, as
    do the small rock check and the mother swarm's height sweep (a sixtieth
    of the way round each second). The log records the longest step each
    second. The backdrop crumbles where the ground above it is eaten (only
    tunnels and caves under standing ground keep their ghost); out-of-date
    coarse tiles are no longer used as stand-ins; tiles are a level sharper
    for the zoom. The pan shot is out of the benchmark plans.
  - The mother swarm comes down every minute to stay 400 m over the highest
    ground left; the mass it no longer needs (and its energy) goes back to
    the swarm's balance, for the upgrade tree to use.
- **Heat out of sight.** Heat on active bodies keeps every hot cell awake
  forever; out of sight it could step less often in bigger steps.
- **Physics batch (in progress).**
  - P1 drone heat and liquids: done, waiting on a PC look. Every drone has
    a heat capacity and a heat sink. Cutters drink lava and molten metal
    in sips that freeze inside them; the heat goes into the drone, and if
    it passes its melting point it melts (otherwise it wears while hot).
    Working beside lava or glowing rock heats it the same way (this
    replaced the flat chance of being wrecked by heat). A hot drone rests
    by its hauler to cool; short of melting point it carries on, reckless.
    Cold ground makes drones cut faster and wear quicker. Every liquid is
    eaten by mass, seas included.
  - P2 burning: done, waiting on a PC look. data/burning.toml says what
    burns: how hot it must get to catch, its flame, how fast it burns
    away. It needs air (open space on a body whose air holds oxygen: the
    living world and earth-test) or a touching oxidizer (liquid oxygen,
    oxygen ice, liquid air, air snow). Lava, glowing rock, burning
    neighbours and explosions light it; it creeps through what burns; a
    fire smothered by fallen soil goes out. Burned cells go off as smoke.
  - P3 freezing: checked, works as heat flows. Very cold ice freezes water
    against it; plenty of warmer water melts a little ice. Fixed on the
    way: near the surface (top 100 m) nothing holds melting points up, so
    surface ice on a warm world melts (before, it only melted 100 K past
    the ground's own heat).
- Life L1 (plants, living ground), then the economy pass, then M7, then
  Life L2 with civilizations. Design: the "Life L1 - Procedural Flora
  Design" doc. Benjamin's answers: seed pods are for show (pods that reach
  the mother swarm add their mass); defences are harsh and only count if
  they damage drones (caustic gas, vine whips, carnivorous traps);
  species don't matter to the player (all biomass and its elements);
  flora gets idle and attack animations unless rigid.
  - L1a-c done: plant materials and burning (data/life.toml), the
    chemistry survey and niches, species breeding by glamour, the
    growing-tip engine (ten body plans, space-colonisation crowns), and
    placement in 128 m chunks over the generator. Bodies opt in with
    `life` (none do yet, so the game is unchanged). Tool:
    run-floragen.bat (report, species gallery, scenes for any body,
    seed, size, glamour and life). Flora viewer: run-floraview.bat, a live
    window to browse one plant at a time from any world and seed (wheel or
    arrows), regrow the same species, play idle motion and attacks.
  - L1d done: flora is on in the game on every body whose chemistry
    allows it. Plants are joined edge to edge to their ground (cut a
    trunk and the tree falls as a loose body). Chunks only look where
    life can be: under the ground's skin, on sea floors, in caves found by
    a sparse probe (about 3 ms a surface chunk, from 20). Tiles coarser
    than 16 m a texel leave plants out. Sim cost off-screen +14%, memory
    about +50 MB on the living world.
  - L1e life cycle: built (12 Nov); plant sway near the camera: approved.
    Next: L1f doom reactions (panic), defences and attack animation. Later: bound the flora caches,
    a canopy tint for far-out tiles.
  - Economy pass, Benjamin's sketch: two tech trees.
    - The base tree is unlocked step by step on every planet: from a base,
      branching out hub-and-spoke. Each upgrade has a total mass
      requirement and unlocks when it is reached. Mass is shared equally
      among all available nodes; when they unlock, the next set opens.
    - Prestiging or finishing a planet saves a portion of the take for the
      next planet, so its first few levels unlock sooner.
    - The meta tree unlocks branches (spokes) of the base tree, and gives
      bonuses such as better material values.
    - Between runs: what's left in the swarm at launch or core collection
      goes into a grand total in space, by element. Meta upgrades cost
      cores and large amounts of specific elements. Picking the next
      planet sends a small share down as seed stock to fast-unlock part of
      the per-run tree; meta upgrades raise that share.
    - Planet selection will be steered by the meta tree through each body's
      `bias` (e.g. "these elements appear x% more often on body y");
      ranking bodies for selection is parked until Benjamin settles it.
- **Backdrop behind eaten ground (Benjamin's call whether to revisit).** The
  ghost of eaten ground is switched off (`GHOST` in game/src/tiles.rs): it
  didn't match the ground's sharpness, so eaten ground shows the starfield.
  Options when revisited: a ghost drawn at the same detail as the ground
  in front of it, a parallax backdrop with its own shader, or keep stars.
- **Unit beautification and graphics.** Once the units' behaviour is nailed
  down: a pass on how cutters, haulers, the mother swarm and any later units
  look, with flavour (shapes, animation, trails, damage, death and
  explosion effects). Separate from the interface design and from planet
  refinement.
- The game's own interface, designed from scratch (only the F1 dev panel
  uses a stock look).
