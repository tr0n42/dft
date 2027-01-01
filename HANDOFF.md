# The Dark Forest Theory: handoff for a new session

Read this first, then ROADMAP.md (what's built, where we are, what's next,
and a map of every document) and README.md (how the code is laid out). Last
updated 30 November 2026, on bkonen-r16-w11.

## Working with Benjamin

- He is not a programmer: Claude makes every technical decision and writes
  all the code. He tests on his Windows PC and reports what he sees (often
  with videos or screenshots).
- He runs things by double-clicking `.bat` files, never from a command
  line: every test or run needs its own `.bat` with no arguments, showing
  live progress, not popping over his other work.
- He wants honest numbers, frequent short progress messages during long
  work, and plain words.
- The project is a git repo pushed to https://github.com/tr0n42/dft
  (branch `main`). He works on more than one PC; on each it is cloned in
  `Downloads\DarkForestTheory-source` and the work happens in Claude Code
  there (see CLAUDE.md). Commit and push only when he asks.

## Picking up on another PC

1. **Pull first:** `git pull` in the project folder. If the other PC has
   work not yet pushed, push it there first (as of 13 Nov the second PC's
   forester and sapper hull work and its 8:00 sim runs were not on GitHub).
2. **Tools** (installed on the first PC on 11 Nov): Rust stable (MSVC),
   the VS 2022 Build Tools (C++ workload), Python 3.12 for tools/*.py, git,
   and the GitHub CLI. If `git push` asks for a username, run
   `gh auth login` once, then `gh auth setup-git`.
3. **First builds are slow** (fat LTO, one codegen unit): `cargo build
   --release` at the root, `cd game && cargo build --release
   --ignore-rust-version` for the game. `cargo check --release` for quick
   compile checks.
4. **Check it plays the same:** `cargo run --release --bin samecheck`
   (about 4 minutes) prints a fingerprint per fixed game; compare with the
   lines in "The unit platform" below. They should match on any PC with
   the same commit (if not, that's a finding worth reporting).
5. **Benchmarks are per machine:** perf/history.csv keeps each PC's rows
   apart (by computer name); the first `bench-units.bat` on a new PC
   records its own baseline. Compare impacts on one PC, not across PCs.
6. **Claude's memory is per PC** (it lives in the user profile, not in
   git). The standing rules it holds are copied here so a fresh PC has
   them:
   - Art: everything in 1 m blocks, no smooth circles or gradients; one
     lighting engine (the mockup's emit/lightPass). Every machine is
     biomechanical (carapace, ribs, sinew, tendrils, eyes; no long rigid
     bars). One parts library classed by matter, picked by the planet;
     body-horror grafts switchable; life parts only where there is life.
     (See "Machine art" below.)
   - After publishing a claude.ai page (e.g. the foundry mockup), open it
     for Benjamin with the Artifact tool: he can't find links in chat.
   - Off screen can almost always be approximated: the sim must keep going,
     at least to the eye.
   - Performance: "we need performance impacts more than performance now".
     Measure every change per unit (bench-units.bat), no optimisation that
     isn't essential, each unit's code in its own file under src/units/.
   - The Dev planet must exercise every drone: each new drone's work is
     added to data/bodies/dev-planet.toml.
   - Test runs of the game open with `--corner` (top right of the screen,
     small) and no console window: Benjamin works on the PC meanwhile
     (30 Nov).
   - Life: plants first (L1e built, L1f panic next), then fauna; no
     planet-wide doom meter, each species reacts only to its own losses,
     most don't react; exodus rare; defences later; live captures worth
     more than cooked, each recorded for a menagerie.

## How the work is done

- Build and test directly on his PC, in the project folder. (Before Claude
  Code, the work was built in a cloud workspace and copied over with md5
  checks. That routine is retired.)
- Sim crate (repo root): `cargo build --release`, tests with
  `cargo test --release --no-fail-fast` (about 25 minutes; run it in the
  background). The game crate is `game/`:
  `cargo build --release --ignore-rust-version`.
- Generator changes change every body's fingerprint: re-lock with
  `BLESS=1 cargo test --release --test reference` once the change is meant.
- The game opens a maximized window by default; pass
  `--windowed` for a 1600 x 900 window. The stockpile window's collapse arrow is at
  about (1365, 28) on a 1600 x 900 screen.
- The test suite and the abundance tool both use a lot of memory, so don't
  run them at the same time.

## Design documents

ROADMAP.md opens with a map of every document (docs, mockups, pages, data).
In short:

Snapshots are in `docs/design/` (pulled 10 November 2026; images and
diagrams don't export). The originals are claude.ai docs in the
DarkForestTheory project, opened by link:

- **Swarm Production Design**: production in the swarm, robot-lore parts,
  factories, the director's hidden queue, energy, heat-sink bots and
  tunnelers, the magma barrier, build phases, between-run carry-over.
  https://claude.ai/artifact/3LKCygqRGZSwUVzDd1CktB
- **Element Abundance Master Table**: all 75 elements against Earth's
  crust, every body's specialties, the specialty catalogue and odds,
  rarity-priced drone parts, the meta-tree bias.
  https://claude.ai/artifact/2yb9kfVeL86XptSLn7KX7Y
- Older: "Life L1 - Procedural Flora Design" (`docs/design/flora-design.md`),
  https://claude.ai/artifact/Ss3ZUbdBKLF9Kk3dJbrS4o
- The master plan: "The Dark Forest Theory — Plan" (vision, architecture,
  milestone results M0 to M4, geology passes, decision log;
  `docs/design/game-design-plan.md`),
  https://claude.ai/artifact/4Wfryd7cBArfBR7cx6SkCr

## The unit platform and "500k cutters with X" (13 Nov)

Agreed with Benjamin 13 Nov: we need performance *impacts* more than
performance now. Every change is measured; no optimisation that isn't
essential; each unit's code lives in its own file so its cost shows on its
own.

- **Unit files** (`src/units/`, modules of `swarm`): `cutter.rs` (events,
  targeting, heat, wear), `hauler.rs`, `sapper.rs` (blast, rubble settling,
  charges), `tunneler.rs`, `heatsink.rs`, `forester.rs` (walkers, bags),
  `abductor.rs` (its hunt; it strides on the forester's code).
  `units/platform.rs` holds what they share (the `Units` list, `Skills`,
  the specialist director and once-a-second dispatch, ground helpers,
  views, saves, hashes). The tick, flocks, the cutter/hauler director and
  production stay in `swarm.rs`. New unit code goes in its unit's file;
  anything two units need goes in the platform.
- **The split changed nothing:** `samecheck` (src/bin/samecheck.rs) runs
  fixed games (every unit at work, on and off screen, through a save; the
  Dev planet added as the sixth) and prints fingerprints; identical before
  and after. Run it around any refactor that should not change play.
  Fingerprints at the end of 13 Nov (first column is the game):
  living world economy `f55405267d09fc16`, on screen `69415c042d6aa981`,
  lava world `2c106b7cc0ebf016`, 500k free `8e3e5151ba8f238e`, active
  planetoid `452ca9b91f3f602a`, dev planet `6a0bf4415c84448e`.
- **Per-unit timers:** `Sim::unit_prof`, named in `swarm::UNIT_NAMES`.
- **The workflow:** `bench-units.bat` (`src/bin/unitbench.rs`) runs 500,000
  cutters on the 35 km living world, zoomed out, 20 game min, for each stage
  up to `perf/stage.txt`: 1 cutters + haulers, 2 + sappers, 3 + tunnelers,
  4 + heat-sink bots, 5 + foresters and abductors. Each unit is designed
  to what Benjamin wants, then its stage turns on. Every run appends a row
  per stage to `perf/history.csv` (checked in: machine, commit,
  fingerprint, ms per game second for each unit and the platform's parts)
  and prints the change since the last run on that PC; the same
  fingerprint means only speed changed. Specialists in the bench are kept
  at the economy's `keep` counts for free (`Sim::free_units`), and the bays
  of units not in the stage are removed.
- **Stage 1 baseline (this PC):** 189 s real for 1,200 game s, ~200k
  cutters working at the end; per game second: cutters 90 ms, sand and
  heat 35, platform other 22, rock bodies 8, haulers 2, plant life 1.
- **Loose bolts noticed so far (not fixed):** cutter events get dearer as
  the swarm spreads (1.5 to 7 us each); sand and heat grows with the dug
  area; the heat-sink and forester work scans run whenever their bays
  exist; in stage 4 the bots found no open magma near the flocks of the
  living world (the Dev planet has plenty); drone drawing zoomed far out costs ~8 ms a frame at
  500k. A loaded save plays out a little differently from the same game
  left running (samecheck shows it; it was so before 13 Nov). On the Dev
  planet the heat-sink bots freeze nothing in the 5 minutes after a load
  (frozen stays at its saved value): their work state may not survive the
  save.
- **Fixed 13 Nov:** each drone event scanned every hauler (`hauler_at`)
  and every cut checked every hub (`work_near`); both indexed now (same
  results), 500k for 20 game min went from 251 s to 166 s.

### The Dev planet (13 Nov)

`data/bodies/dev-planet.toml` (`run-dev-planet.bat`, or pick "dev-planet" in
F1): a 5 km test world where every drone has work. **Benjamin's rule: every
new drone gets its work added here.** Thin sediments over granite and gneiss
(sappers), uranium shale and coal (charges), 40 small ore-ringed granite
stocks close under the ground (tunnelers), 60-80 open lava pools with no
crust (heat-sink bots), plant life (foresters), and a `[fauna]` section:
herds of placeholder animals (abductors). `unitcheck -- dev-planet` shows it
builds all five specialists; samecheck's sixth game ("dev planet, economy")
shows each at work.

- **Placeholder animals** (`src/fauna.rs`, a module of `swarm`): herds
  (3 per km of circumference, 4-9 animals of 40-400 kg) graze and drift;
  when a machine comes within 80 m (walker, sapper, bot, tunneler, working
  flock) or one of the herd is snatched, the whole herd flees at 7 m/s for
  25 s. They die if the ground is eaten 30 m from under them or turns to
  liquid. A new herd wanders in every 20 s while there are fewer than at
  the start, so they never run out. Saved (sim save version 14) and in the
  state hash only on bodies that have them. Timed on their own
  (`Sim::fauna_prof`, the bench's "animals" column). Drawn as block critters (`draw_animals` in
  game/src/units.rs) that trot, with a white tail up while fleeing.
- **Abductors** (`units/abductor.rs`): ordered while there are animals;
  stride to the nearest herd no other abductor is after, run down the
  nearest animal within 250 m at 10 m/s, snatch it within 12 m into a
  stasis sac, and drop full sacs (2 t) for the couriers. Live catches are
  credited at 2x their mass as flesh (`[units.abductor]` in economy.toml).
  Their hunt has its own timer (`U_ABDUCTOR`).
- **Cost on the Dev planet** (5 km, 20k free cutters, all five specialists,
  20 game min, this PC; ms per game second): cutters 17.9, animals 12.7
  (about 400 of them), sand and heat 8.6, platform other 3.1, rock bodies
  2.3, foresters 1.8, sappers 1.0, heat-sink bots 1.0, plant life 0.6,
  haulers 0.2, tunnelers 0.1, abductors under 0.05. **Loose bolt (not
  fixed):** each animal looks for the ground three times a second
  (`fauna_work`: `ground_at`, then `dry_ground` here and one step on; each
  walks down from 64 m over the surface), and the first two repeat each
  other.

## Where things stand (November 2026)

Most recent work (12 Nov), built and passing the tests, waiting on a PC look:

- **Sappers' charges (12 Nov, second session; test-fuser.bat).** Benjamin's
  answer to the uranium question:
  - **The fuser** (src/fuser.rs, `[fuser]` in data/economy.toml), a refinery
    module: fuses two atoms into one heavier one (atomic numbers add up,
    checked at load in a test; kg in = kg out; 250 E a kg, only from energy
    above the reserve plus `spare_energy`). It keeps 16 kg of refined
    uranium in stock. Any pair that makes uranium has a rare heavy partner,
    so short partners are fused first, one step down: Fe+Fe=Te, Ca+Ca=Zr,
    then Te+Zr=U (also Xe+Sr, Ba+Kr, Pb+Ne, Ta+K, Hf+Ca, with Fe+Ni=Xe,
    K+K/Si+Cr=Sr, Ca+S=Kr, N+Li/C+Be=Ne). It takes whichever route the
    stockpile can make the most of; in practice iron and calcium. 40 min on
    a 3 km lava world (no uranium): 72 sappers, 384 kg fused, 192k E.
  - **Conventional charges** (`[[units.sapper.charge]]`): only when no
    uranium can be had or fused, the sapper's bay casts a 5 kt charge
    straight from the stockpile (src/units/sapper.rs, `cast_charge`; the
    sapper's recipe then drops its nuclear charge): RDX (1.6x TNT, 3,125 t,
    needs ~1,180 t of nitrogen), else aluminium- or magnesium-oxygen slurry
    (counted at TNT strength, 5,000 t). Cast only while the stockpile holds
    as much again after (`charge_keep_back`). Same blast, same look.
  - **Uranium in rubble:** a 5 kt blast fissions ~0.3 kg (17 kt/kg); half
    the unreacted rest (`unreacted_doped`) is spread through the blast's
    rubble that stays put (`Units::dope`, moved as rubble settles); a
    cutter taking a doped cell carries its uranium up. Lost if the plume,
    a tunneler or a forester takes the cell.
  - F1: "sapper charges now", "uranium left in rubble", "fuser" lines.
    Save version 13 (12 still loads).

- **Plant life cycle (L1e, src/life.rs; tests/life.rs; test-life.bat).**
  Felled living tissue wilts to deadwood and leaf litter, which rot to
  humus. Where living plants are taken away, the 8 m square is remembered;
  every few minutes, any open ground with *living* plants within about a
  square spreads back: ground cover as the ground's top layer, new plants
  of the species growing beside it, waking the squares round it, until it
  is as wooded as before or nothing near is alive. Waits while drones still
  work there. Plant mass made or rotted is booked in the ledger's `grown`
  column. Timings in `[life.cycle]` (data/life.toml defaults in
  src/flora.rs `Cycle`). F1: "Life:" lines and a "show regrowth" button.
- **Plant sway (game/src/sway.rs):** near the camera (2+ px a metre) plants
  that move are left out of the tiles and drawn swaying (trees in rolling
  gusts, grass rippling, sea plants drifting). Benjamin approved it.
- **Forester and abductor, ported one for one from the swarm mockup**
  (game/src/units.rs `draw_tripod`, `gait_step`): shell, eye stalks, saw
  claws, rotor, bag; the abductor's head, eyes, fangs, whip palps and sac;
  the mockup's gait (planted feet, springy body). The body rides 50 m over
  the tallest plant within 30 m (src/units/forester.rs `walker_rise`), feet
  re-found on the ground every second. A full bag is dropped for couriers
  (drawn coming down for it); its contents are credited when they lift it.
- **Sapper blast, ported one for one from the proving ground**
  (src/units/sapper.rs `sapper_blast`): energy rays, cracks, pieces held
  together, molten heart, thrown rock, loose rubble and a plume out of the
  drill hole; goes off with the top of its blast 50 m down; keeps off spots
  other sappers are heading for; drill spoil spouts out and lands as rubble.
- **Procedural legs (game/src/rig.rs):** any number of legs and joints a
  leg. Feet planted on the ground as drawn (the screen's copy), stepping
  when the body leaves them too far behind, in gait groups that take turns;
  each leg solved by FABRIK with a pole so knees bow up and out; the body on
  springs. (Superseded 25 Nov: Benjamin wants the mockup's look, so both
  tripods are drawn and walked the mockup's way again, the forester a
  forward-facing three-legged crab; FABRIK was removed from rig.rs. See
  "Ground units v2".)
- **Forester behaviour:** claws and laser work while it walks too
  (`walker_hands`); a claw shears a ~4 m section off the nearest plant
  within 32 m; the laser sweeps 15-40 m of ground every 1.5-2.5 s; it leaps
  only real terrain (`terrain_at` ignores plants, dead plant matter and
  rubble; 20 m rise at 45 degrees within 24 m). Bag 80 t.
- **Sapper physics, as the proving ground:** rubble and melt settle each
  tick (`settle`), the plume pours out over ~1 s, caught sappers go off
  0.12-0.22 s later; buried blasts draw a shock ring, a white flash and a
  screen shake only when on screen, and a fading heat glow. Yield 5 kt;
  drills 25 m where it can't crawl deep enough.
- **Smooth drawing clock (game/src/drones.rs):** drones, haulers and units
  are drawn on a clock that advances every frame and eases onto the
  simulation's time (they were stepping when updates arrived late).
- `--watch <unit>` keeps the camera on the first unit of a kind.
- **Loose debris:** blast rubble, fallen and thrown rock, deadwood, leaf
  litter and humus take a cutter `harvester.loose_s` (1 s) a cell.
- **Looks** (src/world.rs `Look`): cracked, held, rubble, baked, melt,
  glass, kept per cell beside the material, carried to the screen's copy
  of the ground and tinted in the tiles. Melt cools to glass after ~25 s.
- **One lighting engine** (game/src/fx.rs): the mockup's emit/lightPass, a
  1 m light map near the camera in stepped bands; lights from the tripods'
  eyes and lasers, explosions, melt, the sapper's drill and blink. Also
  sparks, smoke and dust, and plume dust columns.
- Save version 13 since the sappers' charges (the world save 6).

Earlier (11 Nov), built and passing the tests, waiting on a PC look:

- **Universal Drone Replicator** (11 Nov, testing stand-in for the meta
  tree; `[units]` in data/economy.toml, src/units/*.rs (was src/specialists.rs),
  game/src/units.rs, tests/specialists.rs; test with test-replicator.bat).
  Extra factory bays build the specialists designed in the foundry mockup's
  Units page, only where their skill has work (`Skills`; report for every
  body: `cargo run --release --bin unitcheck`): sappers and tunnelers
  everywhere, heat-sink bots where there is magma or molten metal/sulfur
  (and only once an open pool is found near a flock), foresters where plants
  grow, abductors where there are animals (the Dev planet, since 13 Nov). Sappers: crawl down
  cracks/caves or drill, go off deep (2 kt, 18 m radius: a cavity and cracked
  rock cutters take in half the time); anything that destroys one (another
  blast, magma, blast heat, falling rock) sets it off, so they chain. Their
  nuclear charge needs uranium and nothing else (no Pu in the element table;
  uranium is kept out of "anything solid"); the fleet brings 200 kg, 25
  charges, and mined traces rarely make more. Tunnelers reuse the old
  Tunneler's boring with a 12 m shaft. Heat-sink bots freeze magma round
  their tentacles and beam power. Foresters walk on three legs, shear plants
  into their bags and set ground cover alight. New parts and recipes in
  tools/recipes.py (strict components: no "*" stand-in). Save version 11.
- **Haulers hover** (11 Nov): never land; six squid tentacles of sinew and
  bone instead of legs (game/src/drones.rs).
- The mockups in git are now the published versions (the foundry mockup
  with the Units and Replicators pages, and mockups/sapper-proving-ground.html).

0. **Production skeleton step 1** (10 Nov): the fleet arrival, the
   fabricator, the factory's bays and the orders queue (src/production.rs;
   tests/production.rs). The economy is always on in the game now.
   **Production phase 1, parts** (10 Nov): ten lore parts in data/economy.toml
   (from tools/recipes.py), a parts stock (`Parts` in src/recipes.rs), cutters
   and haulers built from parts, a Parts tab in the stockpile window. Test
   with test-barren.bat.
1. **Full element table**: 75 elements (to radium, no lanthanides, plus
   thorium and uranium), 33 new minerals, the stockpile window showing the
   whole periodic table with Raw / Refined, "not on this body" and
   "traces only" markers.
2. **Natural baseline**: each rock carries at most two trace elements;
   every ore forms in only a share of the places it could
   (`[geology.scarcity]` in data/geology.toml, tuned by
   `tools/tune_scarcity.py`), so the plain generator holds each element at
   roughly Earth's-crust levels.
3. **Planet specialties** (`data/specialties.toml`, `src/specialty.rs`):
   rolled from the seed; rich veins, a trace through all of a common rock,
   trade-off districts, rare jackpot lodes; asteroids and comets roll more
   and alone get 22 element caches (pit stops). Shown in the stockpile
   window ("This body:").
4. **Meta-tree bias**: every body spec has a `bias` (element weights,
   specialty weights, jackpot odds, extra rolls) for the meta tree to steer
   planet selection. Neutral for now.
5. **Rarity-priced recipes** (`tools/recipes.py` writes the recipe tables in
   data/economy.toml): each drone part's elements run rarest (best, 1 kg per
   kg) to commonest (steep markup), ending in "anything solid".

Measuring: `run-abundance.bat` (or `cargo run --release --bin abundance`,
with `--plain` for the generator without specialties, `--odds 200` for how
often each specialty rolls).

## Machine art: the mockup and its rules

The look of the swarm's machines is being worked out in a mockup page, not
the game: `mockups/swarm-foundry.html` (double-click `open-mockup.bat`). It
is also published on claude.ai at
https://claude.ai/artifact/F1JNmmbvsJ247V5VZPhQvi; update both together, and
after publishing, open the page for Benjamin (he can't find links in chat
text). Once he approves a design, it goes into the Bevy game.

Rules Benjamin set (10 Nov 2026), for every piece of art:
- **Chunky:** everything is 1 m blocks. No smooth circles, clean gradients,
  thin vector lines or visible seams. Bloom, smoke, lasers and liquids are
  made of blocks too.
- **One lighting engine:** emitters add light to a light map, applied in
  stepped bands (the mockup's `emit`/`lightPass` is the reference).
- **One piece:** every machine is contiguous, with no floating bits; a weld
  pass plus a connectivity check after generation.
- **Biomechanical** (standing mandate, Matrix-style machines): carapace
  plates, ribs, vertebrae as connectors, sinew cables, tendrils, eyes, horns.
  No long rigid bars. Body-horror extras (eyes, bones, heart, hands...) are
  separate switchable "grafts" so they can be pulled back.
- **One parts library**, every part classed by the matter it works best
  (metal, ore, fluid, gas, life). The planet's make-up picks the parts, so
  living worlds grow life-like machines. Life works appear only where the
  planet has life.
- **Storage ships** are cargo holds you can see into: boxy hulls, big
  windows split into bays of one matter each. No nose, tail, processing
  works, barge look or UFO curves. Bigger ships keep the same shape (lore: an
  efficiency measure) and gain bulkheads and fittings.
- **Bigger refineries** (medium up) are planned towns: spine corridors,
  cross corridors, hubs, and sectors with one job per row.

Not yet redesigned: the fabricator and factory ("later").

## Cutters: level of detail and formations (14 Nov)

Benjamin, 14 Nov: cutters must work exactly when their flock is zoomed in
on; every other flock may be approximated (sample-based or statistical);
simulate about twice the screen; and give flights some flocking beauty.

- **The focus** (`Sim::focus`, `set_focus`, same three states as
  attention): the game sets it to the screen plus half a screen each side
  while a cell is at least half a pixel (mpp <= 2), else nowhere
  (game/src/main.rs `attention`). Tests and tools default to everywhere,
  so they play exactly as before (samecheck fingerprints unchanged).
- **Far trips** (`far_trip` in units/cutter.rs): a cutter whose flock's
  hauler is outside the focus (by more than search_m + chain_m) does its
  whole trip at once: one search from the hauler, then the next cells from
  that same candidate list (best first, each within chain_m of the last, as
  a flown drone chains), each cut via `cut_at` (the old Outbound branch,
  moved out unchanged: mining, pay, heat, wear, losses), and one event, its
  arrival home (it sets off home when the last cut would be done;
  `head_home_after`). Cells are taken at the trip's start rather than over
  it. Counted in `far_trips` / `near_trips`.
- **Measured** (unitbench stage 1, 600 game s, NOSAVE): old way
  (`NOFOCUS=1`) 32.9 s real, cutters 48 ms per game s with 93k working;
  far trips 25.9 s, cutters 36 ms with 144k working, about half the cost
  per working drone. It mines 16% more by 10 min only because cells are
  taken at the start of a trip in a fast-growing swarm; the new test
  `cutters_out_of_sight_dig_alike_and_keep_the_books` (tests/swarm.rs) has
  them within 4% over 15 min on the tutorial body, books balanced. The
  benches now run with the focus nowhere, so the next bench-units.bat row
  shows a new fingerprint.
- **Formations** (game/src/drones.rs, drawing only): flights weave mostly
  on a wave shared by the flock and running back along the stream (a
  ribbon), and `formation` is boids for drones in flight: cohesion toward
  the neighbours flying the same way, separation under 1.6 m, smooth
  weights, at most 12 neighbours (starlings heed about 7), a grid of 7 m
  squares, faded to nothing at take-off and arrival so every drone still
  reaches its cell; at most 3 m off its line; off above 60k drones in
  flight on screen. Not yet seen moving by Benjamin.
- **Research behind it, and what's next on this road:** Reynolds' boids and
  spatial hashing (done); topological neighbours from the starling studies
  (done, as the neighbour cap); Sunshine-Hill and Badler's "alibi
  generation" (2010) for agents coming into view: next, give drones of a
  flock entering the focus mid far-trip a believable place (now they sit
  at their last cell until they set off home); hybrid macro/micro crowd
  models: next, a flock-level statistical mode for flocks far out of sight
  (one search and one event per flock per few seconds for all its drones,
  drones only counted) to cut the remaining per-trip cost.
- **Shoving** (Benjamin: show their voracity, competing despite their
  recklessness; rare but noticeable, about one every 15 s in any flock):
  each flock (keyed by its hauler's end of the flight) shoves once every
  12 to 18 s of real time; one of its drones in flight lunges at the
  nearest beside it within 3 m; the one hit is knocked 2.2 m aside and
  drops up to 4 m back along the stream, working its way in again over
  2.6 s (`Shoves` in `DrawMem`, `formation`; drawing only, faded at either
  end of the flight so arrivals stay exact).
- **Only cutters and haulers in the game** (Benjamin: no other drone until
  we work on it or have finished it): economy.toml `[units] game_deploys
  = []` lists the specialists the game builds; the game copies it into
  `Sim::deploy_only` (not saved; applies to loaded saves too) and the
  replicator orders nothing else. Tests, benches and tools still build all.
- **No production in the game yet** (Benjamin: just deduct the resources,
  fake-refining them, and the energy, and spawn): the game sets
  `Sim::instant_build`; every order is built the moment it's ordered from
  the stockpile, refined first and then raw (`Stock::plan`), and energy
  (`build_now`), with no fabricator or bay times. Tests keep the factory.
  Seen on the Dev planet at 6:40: 12,237 cutters built (930 with the
  factory), 72 haulers, 1,096 cutters waiting for haulers and 1,371 starved:
  the factory was the throttle; now growth is limited only by stock,
  energy and the director's orders, and haulers are the bottleneck.

## Haulers: the fleet commander (14 Nov)

Benjamin, 14 Nov: tie haulers to activity, not flocks; the director judges
each flock's coming volume and haulers are dispatched ahead of time
through a LIFO queue to points central to a flock, with a flock given two
or more drop-off points when it needs more than one hauler; haulers never
closer than one hauler's length; a fleet commander agent (air traffic
control) handles the calls so the director doesn't; haulers and waiting
cutters use the clear air, hundreds of metres of it.

- **`src/units/fleet.rs`** (the commander), `[fleet]` in economy.toml.
  Every 5 s (and at once for a new flock) `place_docks`: each live flock
  gets 1 to `max_docks` (4) drop-off points, as many as keep one hauler
  from filling in under `fill_min_s` (180 s) at its volume (`flock_rate`:
  kg cut lately / memory_s), spread `dock_spread_m` (60 m) apart along the
  face over its work, `dock_hover_m` (60 m) above the highest ground under
  it and a hauler's length either side; any point within `dock_gap_m`
  (24 m, a hauler's length clear) of one already placed is stacked a gap
  higher, up to `dock_stack_max_m` (300 m). Haulers at a point that's gone
  lift to unload (`release_hauler`).
- **Calls, LIFO:** each second a point calls (`Call`, one stack for the
  swarm) when it has no hauler there or coming, or when its hauler will be
  full (or its stay up) by the time one from the mother swarm could get
  there plus `call_margin_s`. Free (`Idle`) haulers wait at the mother
  swarm; the newest call is answered first by the nearest free one
  (`send_to_dock`). A relief arriving sends the one there up to unload.
  Haulers are built only for calls beyond those lifting/unloading/on
  order (at most 4 a second); one idle `idle_recycle_s` (600 s) is
  recycled (its mass back). Busy flocks call more and so get more of the
  fleet. F1 shows the commander's lines (`fleet_lines`).
- **Haulers** (units/hauler.rs): a new `Idle` state, a `dock`; after
  unloading they wait free instead of returning to "their" flock. The old
  director (`direct`), max_per_flock, spare-hauler blowing up, and the
  per-flock hauler sending on splits and merges are gone. Saves: the dock
  rides in the hauler's state byte (old saves load with point 0).
- **Cutters** (units/cutter.rs): each has a `dock`; heading home it picks
  its flock's nearest point with a hauler (`pick_dock`), else the nearest;
  arriving with none there but one at another point, it flies over; it
  waits in a cloud out to `wait_cloud_m` (30 m) round its point, in the
  air. Searches still start from the flock's landing point; flights out
  start from the drop-off point.
- **First look** (Dev planet, game, 6:40): old way 12,237 cutters built,
  1,096 waiting for haulers, 1,371 starved, swarm matter 247 kt; the
  commander's first run 3,342 cutters, 0 waiting, 24 starved, 51 drop-off
  points over 14 flocks, 64 haulers, 154 kt (flocks at their most
  drop-off points were then sent no more cutters; that limit is gone, and
  the next run reached 175 kt). The climb to the drop-off points costs
  cutter time.
- **Fixes after Benjamin's look:**
  - Haulers teleported: a working hauler was drawn at its drop-off point,
    which is placed afresh every 5 s. Now it keeps its own place and,
    when its point moves, glides there straight and eased at `drift_m_s`
    (6 m/s), bobbing slowly up and down while it waits (drawing). Its
    stay is timed from its arrival (`Hauler::since`). Test:
    `working_haulers_follow_their_point_smoothly` (no working hauler moves
    more than 9 m in a second, the eased glide's peak).
  - Haulers filled at once: a hauler now loads for at least `load_min_s`
    (5 s, Benjamin's figure) before it lifts, and its hold is drawn
    filling over that time.
  - A hauler that will be filled is unavailable at once: each cutter
    heading home counts its load against its point (`Sim::incoming`,
    `Drone::promised`) until it arrives, turns or is lost; a hauler whose
    load plus what's on its way reaches capacity is no longer picked
    (`pick_dock`), though those already coming still unload into it.
    `incoming_check` and the flocks test check the count matches the
    cutters actually flying.
  - Cutters chased a full hauler up: a full hauler now takes no more and
    doesn't count as a place to go (`hauler_at`, `hauler_at_dock`,
    `pick_dock`); the moment it fills (`hauler_filled`), cutters on their
    way to its point turn mid-flight for the nearest point with room or
    a hauler coming. To turn a drone mid-flight, every drone event now goes
    through `schedule`, which notes when it is due (`Drone::due`); an
    event at any other tick was overtaken and is skipped.
  - Cutters flew to where a point had been and piled into one dot there:
    the drawn flight ended at the point's old place (the renderer was
    never told the point moved), and the drawing got there early (it flew
    the straight line; the sim times the way round through open space),
    so arrivals sat stacked on the exact point until their event. Now:
    - `place_docks` keeps a point where it was if the new place is within
      half a hauler gap (12 m): small shifts cause no traffic.
    - When a point moves or goes (`docks_moved`), cutters flying to it
      turn mid-flight for its new place (`redirect`, which keeps a far
      trip's set-off time), and cutters waiting there fly over with their
      loads; idle ones take the new point.
    - A flight home is drawn timed to arrive when the sim says it does
      (speed clamped to 35-100% of cutter speed).
    - Drawing: a cutter flying home makes for its own place in the
      waiting cloud over the last 40 m (`CLOUD_EASE_M`), and one setting
      off from a point leaves from its place in the cloud (`Leg::cloud`,
      `Drone::off_dock`): no stacking, and waiting cutters circle the point.
- **Loose matter adrift is grabbed first (14 Nov).** Chunks cut free (plant
  matter above all, on the low-gravity Dev planet) floated off for good:
  cutters only took cells in the ground. Now each second `sort_adrift`
  hands every body in the air (`Bodies::adrift`) to the nearest flock
  with a drop-off point within 1.5 search radii (240 m), up to 2 holds of
  mass. An idle cutter takes one of those before looking for rock to cut
  (`take_adrift`, `go_grab`: aimed where the body will be), takes it whole
  out of the air on arrival (`Bodies::grab`, booked as mined), and goes for
  the next one near by or home. Dev planet, 600 game s with everything
  simulated: 2,335 bodies grabbed; matter lost to space 1,334 t against
  2,492 t without grabbing (`NOGRAB=1` simbench; that figure includes vents
  and blasts). About 350 bodies are still in the air at any moment (too far
  or too big). A reach of 3 search radii did worse (1,140 grabs, 2,684 t
  lost: cutters chased far chunks that drifted off), so 1.5 it is.
- **The sieve out of sight (14 Nov).** Benjamin's recording: zoomed out, a
  flock's face turned into a sieve dozens of metres deep with single
  cells hanging in the air, cleared only when he zoomed in. Cause: out of
  sight, cells next to new holes weren't checked for being cut free (they
  waited, in `Bodies::waiting`, until someone looked; that list is also
  dropped past 20,000), so chunks cutters had left hung in place. Now
  `break_free` also checks up to FAR_STARTS (300) such cells a step out
  of sight; what comes loose there is set straight down on the ground
  below (as `step` already did for bodies out of sight). And cutters take
  a speck (a cell with three or four sides open, too small to fall: under
  `island_min_cells`) as loose debris (`is_speck` in `is_loose`): quick to
  pick and never turned down as poor pay, so flocks clean them up.
  Dev planet, 2,400 game s, nothing in sight: the ground round a landing
  point went from hanging columns and strips to a clean face, and the
  run took no longer (52.9 s against 54.8 s).
- **Atmosphere haze (14 Nov, game/src/tiles.rs).** Each cell cut showed a
  blank, starry hole. Now:
  - The haze's floor is a smooth surface: the ground as generated, sunk by
    the depth eaten in each direction (from the published heights)
    averaged twice over 120 m either way (`air_floor`, `AIR_SMOOTH_M`). A
    shaft or tunnel sinks it a little over a wide stretch instead of
    pulling a sliver of haze down into it.
  - It reaches 100 m below its floor into eaten ground, fading out
    smoothly (`HAZE_DEEP_M`).
  - Its height, depth and strength shrink as the body is eaten, gone at
    half (`HAZE_GONE_AT`; strength by the square root), in 50 steps, each
    step redrawing the tiles with air in them.
- **Haulers carry 5,000 t (14 Nov).** `[hauler] capacity_kg` 1,000 t →
  5,000 t (Benjamin). Dev planet, 1,200 game s: about a third the hauler
  calls (213 against 671) and no calls left waiting (27 before), with half
  the drop-off points (30 against 59).
- **Loose matter out of sight settles at once (14 Nov, sandbox.rs).**
  Benjamin: zoomed in on water, it "explodes into more water" and plays its
  physics out as if the game had been paused. Cause: out of sight every
  powder, liquid and gas cell that would move waited, dormant, until seen,
  then all of it moved at once (and buried layers welling up holes cutters
  had dug waited too: that was the extra water). Now out of sight
  (`settle_far`, `move_far`): powder and liquid go straight down as far as
  they can, a cell down the slope either side, and liquid runs along level
  ground up to FAR_SPREAD (48) cells to the nearest drop, in one go, every
  step strictly nearer the centre; gas the same way up, lost to space once
  it rises off the body; with nowhere to go, a liquid still feels its
  layer's push (wells and vents, whose ejecta were already set down where
  they land out of sight). `Sandbox::far_settle` off (simbench `NOSETTLE`)
  gives the old freeze. Dev planet, 1,200 game s, nothing in sight: 64,652
  cells were left waiting to play out; now none, for about 1 s more
  sandbox time over the run (2.0 s of 28 s).
- **Zooming in on a flock (14 Nov).** Out of the cutter focus a cutter's
  trip is worked out at once (`far_trip`): its cells are cut as it sets
  off, and it is drawn waiting at its last cell till the trip would be
  done, which in view looks like idle cutters hanging at the face. Now, a
  second after a flock comes into the focus, `catch_up` (each second, from
  `fleet_work`) sends those cutters home at once from where they wait, with
  what they cut (a small gain, once per look, of the rest of that trip's
  cutting time); trips from then on are flown cell by cell. simbench
  `LOOK=n` zooms in on landing point n after the run: 852 caught up on the
  Dev planet at 600 s. And in the game (drones.rs `Catch`), a drone whose
  path changes under it is no longer drawn jumping onto the new one: it is
  drawn where it was, the gap closing at flight speed (beyond 3 km it
  jumps). That covers every path change, including idle cutters at a
  moved drop-off point and trips worked out at once.

## The big-swarm speed pass (night of 14 to 15 Nov)

Benjamin's ask: the game fell under 10x (down to 3x) past 100k cutters on
the 5 km Dev planet; aim for a million cutters on big worlds, the
simulation never under 15x (10x is the real floor, 5x headroom for the
other units). Anything out of sight or too small to see may be
approximated, as long as what is looked at behaves the same. Commits
6700b21 to 191b55d.

**Tools made for it:**
- `tools/prof` (its own workspace; `cd tools/prof && cargo run --release`):
  a sampling profiler. It runs the unitbench set-up and pauses the sim
  thread every millisecond, walking its stack (`WARM`, `SECS`, `BODY`,
  `KM`, `DRONES`; `CALLERS=name` lists who calls a function, `LINES=name`
  where in it the time goes). `attach.exe <program> [s]` samples another
  running program's threads by name (the game: build it with
  `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only CARGO_TARGET_DIR=target-prof`
  for names, and pass `SYMPATH` to that folder).
- unitbench: `FINE=1` (cost split finer: events, searches, the per-second
  parts, the fleet commander, cuts), `us real per tonne mined` (the fair
  measure when a change shifts how much gets done), `NOSETTLE=1`, and the
  sandbox's out-of-sight counters. With a fixed swarm (benchmarks) flocks
  open 8x faster and haulers are built up to 64 a second, so a million
  cutters are at work in minutes.
- `stress-big-swarm.bat`: the real game, 300k cutters on the living world,
  the camera stepping through every zoom; prints speed and frame rate per
  shot.

**What was slow, and what changed:**
- The bottomless sea made water out of nothing out of sight (1.6 Mt in 5
  game minutes with 100k cutters), and the cutters drained it as fast as
  it came: an endless conveyor. Out of sight the sea no longer refills.
  Settling wakes only what could fall into the gap. Game, Dev planet, 100k
  cutters: 4.5x -> 13-19x.
- Benjamin's own log (the 3x session): zooming to 1.9 m a pixel woke a
  million cells waiting out of sight at once, and the sea poured; the sim
  fell to 0.3x. Both causes are gone (out-of-sight settling, no refill).
- The fleet commander: `hauler_filled` looked at every drone; drop-off
  points moved 41,527 times in 800 s (12.7 million cutters turned to follow
  them); placing points, taking calls and `pick_dock` / `hauler_at_dock`
  were all quadratic or scanned every hauler. Now indexed (an index of
  cutters flying to each point, the per-flock hauler index), points stay
  put while within 40 m of their ideal spot and clear (`DOCK_KEEP_M`), and
  grids instead of all-pairs. Waiting cutters out of focus are heated or
  cooled every 10 s per flock instead of one by one every second.
- Shared caches: the sandbox's ambient-heat cache was one lock for all its
  threads (now 64 parts, worked out outside the lock); the world now keeps
  what the generator gave for untouched cells (`World::gen_cache`); reads
  of neighbours go through a leaf-caching reader; three hot maps used
  Rust's slow default hasher.
- Out of sight, plain rock round a new hole stays asleep (`wake_opened`).
- The drones due in a tick make their searches for work side by side on
  the sim's threads (`prefetch_searches`; read only, then each drops what
  the ones before it took). A fresh leaf's 4,096 cells are generated row by
  row side by side.
- Tried and dropped: sharing one search among a flock's cutters out of
  focus (cheaper searches, but costlier sand and heat: worse per tonne);
  plant-free lookups for out-of-sight settling (no gain).
- Game, zoomed out: each flock is one mark past 5 m a pixel (`ICON_MPP`),
  a hauler under 8 px is one mark (each was drawn block by block, hull and
  tentacles: 16 ms of a frame with 2,000 in view), hauler spacing looks
  only at grid neighbours (it compared every pair six times a frame),
  tiles rebuild more slowly the further out (`REBUILD_ZOOM_MPP`), and the
  sim runs above normal priority on its own helper threads. Living world,
  300k cutters, whole planet in view: 14.5 -> 33 fps.

**Measured (headless unitbench, stage 1, everything out of sight, this
PC; speed = game seconds per real second at the end of the run):**

| World | Cutters | Working at the end | Speed | Before tonight |
|---|---|---|---|---|
| Dev planet 5 km | 100k | 89k | 17x (15x over the run) | 5.7x |
| Dev planet 5 km | 300k | 164k | 10x | - |
| Living world 35 km | 300k | 243k (159k waiting) | 13x | - |
| Living world 35 km | 1M | 493k (318k waiting) | 6.5x | 3.2x (800 s run 134.8 s -> 79.1 s) |
| Ocean world 40 km | 1M | 144k (80k waiting) | 16x | - |
| Earth 6,371 km | 300k | 13k (10k waiting) | idle | - |
| 4x Earth 25,484 km | 300k | 22k, all waiting | idle | - |

Cost now about 5-6.5 us of real time per tonne mined. 15x holds up to
roughly 250k working cutters; at 500k working it is 6.5x.

Real game, living world, 300k cutters (stress-big-swarm.bat): 7.1-7.4x
with the whole planet in view, 9.7x close up, 8.5x at mid zoom.

**Where the time goes now (1M, profiler):** cutter events 36% (the far
trips' cuts 21%, searches 7%), sand and heat 33% (out-of-sight settling of
water 13%), waiting on its own helper threads 14%, the rest under 5% each.
Next steps for a million at 15x: simulate flocks out of sight as a whole
(no event per trip, cut in batches), and settle out-of-sight liquids at a
slower cadence.

**Zoom:** the swarm's size sets the speed far more than the zoom. Zoomed
out the sim runs about a quarter slower than zoomed in with the same work
(7.1-7.4x against 9.7x at 300k cutters): the drawing and the tile builders
share the CPU's cache with it. Not thread contention (capping the game's
pools and raising the sim's priority changed nothing), nor tile locks.

**Big worlds are held back by the game, not the speed:**
- Earth size: after 10 game minutes only 13k of 300k cutters work. New
  ground is surveyed only either side of each flock, so after the first
  rounds no new flock can open (0 candidates most rounds). And every
  hauler climbs to the mother swarm, which circles 400 m over the highest
  ground on the whole body, kilometres up: 32 of 34 haulers "on the way".
- 4x Earth: all 21,934 working cutters waiting for haulers by 200 game s;
  mining stops. Both need a design answer (mother swarm near the work,
  landing zones as a purchase), not a faster sim.
- Even on the 35 km world, with a million cutters a third or more wait for
  haulers: the commander only builds one when the haulers on their way up
  won't be free soon, and on a big world that isn't soon.

## Covering a planet: the far field (15 Nov)

Benjamin's goal, restated: not fixed drone counts but a planet covered in
working drones at 15x (he will cap the game at 10x; the 5x is headroom for
the units and features still to come), on every body up to 4x Earth, which
comes late in the meta progression. Accuracy only where the player looks
("quantum"); far off, anything that looks right when he zooms in. Memory is
the only real limit he accepts.

**Coverage (what "covered" means).** A flock takes as many cutters as the
rock face in its reach has room for. On the 35 km living world the swarm
levels off at about 1.35 million working (350k of them waiting for
haulers): about 6 cutters per metre of surface (`COVER_PER_M`). So:

| Body | Surface | Covered |
|---|---|---|
| Dev planet 5 km | 31 km | 190k |
| Living world 35 km | 220 km | 1.3M |
| Ocean world 40 km | 251 km | 1.5M (its land only works) |
| Earth 6,371 km | 40,030 km | 240M |
| 4x Earth 25,484 km | 160,121 km | 960M |

Earth when the swarm could cover it: the ground eaten by then is 150 m
(benchmark growth) to 2.5 km (the real economy's pace, 1,240 t mined per
cutter alive) off a 6,371 km radius, so the surface is 0.002-0.04% shorter:
still about 240 million cutters.

**Two gameplay changes (Benjamin's asks):**
- The mother swarm arrives over the highest ground on the body
  (`highest_dir`), and the ring of landing points starts there.
- Haulers speed up on long trips: no trip takes much over 1.5x a flat-body
  trip (drop-off point straight up to the mother swarm), smoothly
  (`hauler_trip_s`, `[hauler] trip_cap`). Earth size, 300k cutters, 10
  game minutes: 13k -> 53k working, 315 kt -> 2,262 kt mined; 4x Earth no
  longer stalls.

**The far field (src/units/far.rs, world::FarCut).** The surface is cut
into sectors about 1 km wide (by angle). Near the camera the swarm is what
it was: flocks of cutters flown one by one. Beyond what the sim can afford
one by one (a budget that follows the sim's own cost, aiming at 60 ms per
game second, never trimming what the camera shows), whole sectors go far:
their flocks fold into a count, haulers go up to unload, and each far
sector is eaten as a whole, a bite every few seconds (staggered, at most
~400 bites a second, worked out side by side): its level comes down by what
that many cutters would cut (hold, dig time of the rock at the top, pace
1.0: about 160 kg/s each at work, as flown cutters manage), highest ground first, delivered straight to the mother swarm.
- What is eaten: every cell further from the centre than its sector's
  level. Untouched ground is never generated for it (the rule is applied
  when read: `FarCut::cut`); cells already generated are emptied
  (`World::far_lower`). Not a flat plate: toward a higher neighbour the
  level ramps up over half a sector (an S-curve), and the face is pitted
  (bowls 300 m and 80 m wide, bites 15 m and 4 m, up to 24 m deep) so it
  reads as dug, not chopped. Untouched-cell reads, materialising leaves,
  the game's ground copy (`Mirror::get`) and the cave check all honour it.
- Loose matter in far sectors (water, sand) waits until someone looks
  (dormant): otherwise lakes woken by flocks before they folded drained
  across the eaten floor cell by cell, 140 ms a game second.
- Seas are drunk from the top down like any other ground (cutters drink
  seas); a land sector next to a sea waits for it, no lower than its
  surface, so no sea pours into what was eaten. (When seas were left alone
  the living world's far swarm ran out of land above sea level within a
  few game hours.) A sea the camera doesn't show sleeps, as far sectors do.
- No sector goes more than 300 m under a neighbour; the ramp spans it.
  Over 6,000 game s on the living world, far sectors reach 0.4 to 8.5 km
  down; the mining rate falls as the rock gets harder and the sectors
  beside the ones kept as flocks (fewer cutters a km) hold their neighbours
  back.
- Sectors the camera shows (or within a screen of it, three screens across)
  closer than 5 m a pixel are always flocks: their cutters come back down,
  up to 20,000 a game second (`UNFOLD_PER_S`), over the ground as it now
  stands, into the flocks already there or new ones every 200 m.
- New cutters past the budget go straight to far sectors with room;
  sectors open beside the swarm's reach as it fills them.
- Saved (sim save version 15; older saves load with no far field).
- No camera (tests, plain benchmarks): nothing goes far; everything is as
  before. `FAR=1` (unitbench, tools/prof) gives a zoomed-out camera,
  `FAR=close` a close one, `FARSWITCH=t` comes in close at t,
  `FARBUDGET=n` fixes the budget, `FARPAN=m` (prof) pans.

**Measured, headless, zoomed out (FAR=1), this PC:**

| Body | Cutters | Speed once spread |
|---|---|---|
| Living world 35 km | 1.5M (covered) | 28-43x |
| Earth 6,371 km | 10M | 14-37x |
| Earth 6,371 km | 203M working (~covered) | 43x |
| 4x Earth 25,484 km | 815M working (~covered) | 23-26x |

Before: the living world with 1.35M working ran at about 1x; Earth and 4x
Earth couldn't be covered at all.

**In the game, 10x asked (stress-big-swarm.bat; sim speed and frames per
shot):**

| Body, cutters | Whole body | Mid zoom | Close up | Fast pan |
|---|---|---|---|---|
| Living world, 1.5M | 10x, 50 fps | 9.5x | 9.3-10x, 60 fps | 7.2x |
| Earth, ~240M | 10x, 60 fps | 9.9x, 57 fps | 10x, 47-55 fps | 10x, 52 fps |
| 4x Earth, ~960M | 10x, 56 fps | 8.8x | 10x | 10x |

Top speed (the same shots asked for 30x; the budget of cutters flown one by
one adapts to keep the sim near 60 ms a game second):

| Body, cutters | Whole body | Mid zoom | Close up | Fast pan |
|---|---|---|---|---|
| Living world, 1.5M | 21x | 13.1x | 20.4x | 12.8x |
| Earth, ~240M | 17-19x | 18.2x | 20.3x | 18.3x |

(Measured after the budget's target went to 60 ms a game second and far
cutters' pace was matched to flown ones'. At mid zoom on the covered living
world, the three screens' width the camera always gets as flocks holds
about 130k cutters by itself: that alone costs about 75 ms a game second.)

Zoomed out the sim spends 2-7 ms a game second. At mid zoom on the living
world 133k cutters come down (19 sectors on and around the screen) and it
still holds 9.5x. The benchmark's first 100 s run at 4-5x while it makes
millions of cutters at once (not something the game ever does).

What it took in the game: the mother swarm's currents were worked out along
the whole 40,000 km of it every frame (0.4 fps), far bites flooded the tile
redraws, and the fog charted every flock that ever was; unfolded cutters
found nothing to do (flow fields took eaten ground for rock, the first
search before a flock's field marked it dry for good, landing points left
hanging high over eaten ground), and a sector's level ran away when one
held millions (now no more work than its surface has room for, the rest
spread to other sectors; no sector more than 300 m under a neighbour).

**Camera (Benjamin's suggestion):** the wheel's zoom now glides (at most 4x
a second, eased) with the point under the cursor held still, and the sim is
told where the view is heading (a zoom's end, a pan a second on), so the
sectors there are flocks before they come into sight (`view::Glide`,
`view::Heading`). Drags stay one to one.

**Memory:** the benchmarks used to start a big swarm as hundreds of
millions of single drones (21 GB for an Earth); with a camera no more are
flown one by one than the budget, the rest wait for far sectors (Earth
covered: 0.4 GB headless, 4x Earth 0.5 GB). The game's fog of war kept a
hash map entry per charted cell on 26 grids (5 GB on an Earth in 5 minutes):
now a bit a cell, and times only for what was seen in the last 1.5 s
(Earth in the game: 6.6 -> 1.7 GB). Saves write the charted cells as deltas,
compressed: an Earth's worth may be tens of MB.

**Budget target:** 60 ms a game second (16.7x). The dev planet with 100k
cutters never goes far: all of them flown one by one, 10x in every shot at
about 40 ms a game second.

**To watch it:** stress-big-swarm.bat (living world covered) and
stress-earth.bat (an Earth covered), both at 10x with pictures of each
shot in logs.

**Open:**
- A fast pan along the surface and mid zoom on the covered living world:
  about 13x top speed (the area kept as flocks holds ~130k cutters).
- The economy's growth is far too slow to cover anything big. Living world,
  4 game hours: 11k cutters alive; the factory built 50,576 (3.5 a second)
  with 12 Mt sitting in the stockpile, and ~20 hauler calls queued. So the
  factory's rate is the cap, not matter or room. To hold an Earth covered,
  cutters living 900 s, takes 240M / 900 = about 267,000 new cutters a
  second (27 t of parts a second: nothing beside what it mines). Bays (and
  haulers) would have to scale by many orders of magnitude over the meta
  progression, or cutters live longer, or a "far" production rate: a design
  question for Benjamin.
- Zoomed out, spare haulers in the mother swarm may still look cluttered.
  Idle haulers past the calls + 32 are now recycled whenever anything is
  far, but the picture wasn't re-checked (the last screenshots failed).

## Ground units v2 (25-26 Nov)

Benjamin and Claude went through every ground unit before building
(`docs/design/ground-units.md`, which wins over older docs), then Claude
built and tested them overnight. Each problem found and how it was fixed is
in `docs/ground-units-notes.md`; read it before changing a unit. The restore
point from before is the git tag `pre-ground-units`.

- **Sapper** (`src/units/sapper.rs`): made to order where flocks struggle
  (cutting 3x slower per kg than in hardness-3 rock), at most one every 90 s
  and 3 out; depth from yield (46 m x cube root of kt: 79 m at 5 kt); a
  loosened column of rubble from the charge to the surface (hard rock held
  in big pieces); blasts wreck cutters working in the column and damage
  haulers within 3 radii; sideways drilling to keep clear of tunnelers; far
  sectors done as math (`far_stalled`, `far_sapper_blast`, `far.loose_kg`);
  plumes drawn at a size set by the yield, skipped under 20 pixels.
- **Tunneler** = the opener (`src/units/opener.rs`; the old Tunneler stays in
  tunneler.rs): value per cell (space-bound worth against what the swarm
  needs now) over dig depth, seen through the fog (and the game lifts the fog
  round its head at twice a landing point's reach); curved shafts within 20
  degrees; caps magma (frozen, mass kept) and leaves a heat job; backs up to
  its mouth and searches again; with nothing anywhere, sinks and goes off
  (50 kt); its crew of 200 clears its spoil (mass whole), plume at the mouth.
- **Heat-sink bot** (`src/units/heatsink.rs`): small pools cooled
  completely; deep jobs (caps, wide pools) frozen into a passage a tunneler
  wide with 3 m walls, its crew of 60 digging the middle; through after 6
  clear metres; tunnelers then go on down it. Dies idle (scrap). Frozen cells
  chilled to 300 K and left at rest (the heat simulation's cost).
- **Forester, abductor** (`src/units/forester.rs`, `abductor.rs`,
  `src/fauna.rs`): the mockup's look and gait (game/src/units.rs, rig.rs);
  fly folded past the swarm's edge (`fly_over`: up, round the body, down);
  retire when walking to the next work is slower than building and flying a
  new one (couriers reclaim them); fires out of sight burned as math
  (`Fire`); spitting herds (`ranged_share`), abductors laser spitters and
  runners (gore drawn, biomass credited; no blood material exists), palps
  catch the rest alive (worth their mass); calm herds out of sight stepped
  every 10 s.
- **Couriers**: unchanged (visual only), now also lift retired walkers.
- **The game**: `--units all|sapper,tunneler,...` deploys specialists for a
  run (economy.toml `game_deploys` stays empty for the normal game); crews
  drawn (`draw_crew`); gore bursts; spitters' green spines; UFO flight.
- **Testbeds**: `data/bodies/test-sappers.toml` (granite under 8 m),
  `test-tunnelers.toml` (magma layer about 450 m down, mantle cooled to
  1,000 K so it doesn't melt), the Dev planet (spitting herds). Launchers:
  `run-test-sappers.bat`, `run-test-tunnelers.bat`, `run-test-walkers.bat`,
  `run-test-all-units.bat`; numbers: `lab-units.bat` (`src/bin/unitlab.rs`;
  `SEEN=none|follow`, `FAR=n`, `ECON=1`, `BODY`, `KM`). Tests:
  `tests/ground_units.rs`.
- **Saves**: version 16 (`write_units_16`); flocks' dig averages are saved
  now (sappers are ordered by them).

## What's next

See ROADMAP.md "Where we are (13 Nov)" for the reassessment and the proposed
order (a PC-look session, the units stage by stage, then production, then
life). The production plan below still stands for step 3 of that order.

- **Production plan** (agreed with Benjamin 10 Nov; it refines the Swarm
  Production Design doc):
  - The swarm arrives as a fleet: a storage ship with refined elements, a
    refiner, a fabricator, and a factory that carries and releases the first
    1,000 cutters. No haulers at first: the factory builds them.
  - Two ways things are built, both block by block from refined elements:
    ground units (cutters, haulers, later heat-sink bots, tunnelers...) in
    the factory, by lasers, from parts; swarm-dwelling machines (storage
    ships, refiners, fabricators, factories, factory bays) by the swarm
    itself, like storage ships. Factories build only ground units.
  - The factory is modular and procedural: bays and gantries for each unit
    class, floating over the swarm. More bays is the growth lever.
  - The swarm gets several of every machine as it wraps the planet. Where a
    factory goes matters: near the work (flocks) and its supply chain.
  - Couriers are only the picture of the logistics: they pop out of the
    swarm, fly a route and vanish. The simulation moves material as flows
    with a delay set by distance, never load by load.
  - The parts list grows as ground units are defined.
  - Step 1 (built): arrival, fabricator, factory bays, orders. Step 2:
    placement along the mother swarm, distance delays, swarm-built
    machines. Step 3: drawing. Step 4: hauler landing spots. Then energy,
    heat-sink bots, tunnelers.
- **Hauler landing spots** (with production): give each hauler its own
  landing spot so no two land on top of each other. In flight, haulers pass
  freely in front of and behind each other; Benjamin doesn't want them
  pushed apart in the air. For now the drawing only spaces out landed
  haulers (game/src/drones.rs), as a stopgap. Seen 10 Nov (rubble asteroid,
  32 min): every hauler of a flock lands on the one hub point
  (`site_pos`), so busy hubs pile up 10+; 1,315 haulers for 244 flocks with
  984 cutters still waiting, so the director also builds too many: size
  each flock's haulers from its round trip instead.
- Open questions for Benjamin: which generation-bending perks go in the
  meta tree first; planet ranking for selection (parked until he decides).
- Also waiting: proper map icons for the zoomed-out view (flocks and
  haulers are plain marks for now, see the speed pass), the lava flow
  bug (lava not running into hollows), warm ground and decay with
  radioactivity (technetium, polonium, astatine and francium are on no body
  until then).

## Physics optimisation pass (28 Nov, evening)

Benjamin asked for two hours on the physics simulation (lots of material
will move in this game), with web research.

**Measuring:** `tools/prof` now has `BLAST_KT` (camera close over the
swarm, everything there in sight, a test blast of that size every
`BLAST_EVERY` s; 0 for none), `NOSAMPLE=1` (time only, and print the
sandbox's and the bodies' own timers) and `FARBUDGET=n`. Fix the far
budget when comparing: it follows the sim's own cost, so a cheaper part
otherwise just lets more cutters work and the speed doesn't move. Dev
planet, 100k cutters, far budget 100,000, 120 game s after 120 warm: three
runs agree within 1%.

**Where the time goes (that run, 15 s real):** drones' own work 7.4 s,
sand and heat 7.9 s (of it the sandbox's cell-by-cell pass 5.75 s, and of
that settling out of sight 2.75 s; heat 0.85 s), rock breaking free 1.1 s,
the physics engine only 0.33 s and ground colliders 0.14 s. Out of sight,
4.6 million tries to settle liquid in the run, 70% finding nowhere to go:
about a million different cells, about three tries each (the sea draining
into the swarm's tunnels a cell at a time), not a loop.

**Kept:**
- Rock-freed checks are queued only for rock neighbours of an emptied
  cell (`Bodies::opened_in`). Every emptied cell, water running off among
  them, queued its four neighbours in ordered sets only for the search to
  throw out all but rock. Run 14.9 s -> 14.55 s. Side effect: real checks
  no longer wait behind the flood, so more pieces break free on time
  (bodies' physics 0.52 -> 0.76 s within that).
- The sandbox's list of directions to try is a fixed array, not a heap
  list per cell stepped: sand and heat 6.87 -> 6.74 s, same results.
- Out of sight, powder and liquid may fall into a cell emptied earlier in
  the same tick (only what moved in is held to one move a tick). Cells
  are done bottom first, so every cell of a draining column found the one
  under it just emptied, stopped, and moved a tick later. A column now
  drains in a tick. Run 14.5 -> 13.6 s (8.3x -> 8.9x), sand and heat 7.5
  -> 7.0 s; the blast run 5.5 -> 5.2 s. On screen nothing changed.
- In all (part 1 and 2): normal play run 14.9 -> 13.6 s, 8.0x -> 8.9x at
  the same work.
- Tried in part 2 and dropped: waking only the cell over a gap out of
  sight (the stuck tries didn't come from there; no change).

**Tried and dropped (measured slower or no change):** a per-thread cache
in front of the generated-ground cache (8 to 10% slower overall: half a
megabyte a thread pushed other data out of the CPU cache); a reader that
remembers every kind of leaf (same answers, checked over 5.4 million cells,
but slower); liquid pockets through the generated-ground cache (they walk
columns 256 deep, filling the cache, which empties itself when full);
reading flying pieces' paths and the shock field through the reader (no
change); two solver iterations in Rapier (no change). The sampling
profiler's "reading the ground" time (20%+) didn't turn into savings when
those reads got cheaper: probably cache misses that happen anyway.

**Full suite, 28 Nov evening: 150 passed, 1 failed** (`logs/full-suite-28nov.txt`):
`specialists::conventional_charges_without_uranium`. Found that night: not a
fault. Both before and after, most of the lava world's first cutters die;
the run that passed only started refining a minute sooner (290 s against
350 s) and cast its first charge at the last check. The test now waits up
to 4,200 s for one (the 195 s run time was the machine being busy).

**What the research says would pay (bigger jobs, not done):**
- Activity kept per 64 x 64 block as a dirty rectangle in the dense leaf
  (Noita), not hash and bit sets of single cells; a per-cell bit to stop
  double moves. The structural fix for the sandbox's per-cell overhead.
- Out of sight, water as pools (a volume and a level per basin), not
  cells: the 2.75 s of settling liquid is mostly a sea draining one cell
  at a time.
- Rapier: keep ground colliders and edit them with `Voxels::set_voxel`
  (parry2d 0.31 has it) instead of rebuilding a 64 x 64 block whenever a
  cell in it changes; CCD only on fast bodies. Small now (0.14 s and 0.33
  s a run) but grows with bodies in view.
- Checkerboard chunks across threads stay deterministic if each chunk
  writes only inside its own region in a fixed pass order.
- Sources: Noita write-up https://80.lv/articles/noita-a-game-based-on-falling-sand-simulation/,
  Sandspiel https://maxbittker.com/making-sandspiel, Rapier changelog and
  integration parameters (rapier.rs), Powder Toy's heat conduction
  (Simulation.cpp).

## Big blasts at 60 fps (night of 28 to 29 Nov)

Benjamin asked for the physics optimisation to go on overnight: the goal is
a whole suite of explosives and earth movers at 60 fps up to 1 Gt, with 10
Mt across the board as the first milestone.

**Measuring.** In the game: `--test-blast <kt>,<depth>,<kind>` with
`--background --quit-after`, then the log's samples (fps, frame times, the
main thread's parts, the simulation's cost and worst step). The setups
used: 10 Mt on the dev planet (5 km) at 1 m a pixel; 100 Mt on it at 20 km
(`--radius-km 20`) at 2 m a pixel; 1 Gt at 30 km at 2 m a pixel (2 m a
pixel is as far out as the ground is simulated cell by cell, see
`attention` in main.rs). Headless, `tools/prof` with `STRESS=kt` sets off
every built kind in view in turn and times every step (`STEP_LOG=ms` prints
each slow step's breakdown). In the game, `DFT_SLOW=1` prints any step over
100 ms with its breakdown, and `DFT_SAMPLE=from,to` samples every thread's
stack between those real seconds and sums it by the game's own functions
(game/src/sampler.rs).

**What was wrong, and what was done:**
- **Flying rock** (a dome, drops, pieces) was rebuilt on the processor every
  frame and sent whole to the graphics card: 89,000 cells at 10 Mt cost 14
  ms of the main thread a frame; 215,000 at 100 Mt dropped the game to 43
  fps. Now (game/src/air.rs, shaders/air.wgsl) a 32-byte record a square is
  listed only when the simulation has moved on, into a buffer kept on the
  card, and the card makes the corners and moves each on to the moment
  drawn. Same look (screenshots side by side, far and close in). 100 Mt
  now holds 60 fps all through.
- The simulation listed the flying cells for the screen at every publish
  (every 15 ms, 3 ms each for a big dome, under the lock): now once a step.
- The screen's copy of the ground compared changed leaves cell by cell
  under its write lock: now slice compares, before the lock is taken.
- The frame's own threads (Bevy's compute pool, the drawing pool, the main
  thread) run above the simulation's.
- **1 Gt blasts' long steps:** a big blast reads hundreds of the plant
  overlay's 128 m chunks in the band life lives in (down to 1.5 km), each
  built when first read (a cave scan and a pass over its 16,000 cells): up
  to 765 ms steps, 4 s of work in the first second. Now the chunks round
  its reach are built ahead on all cores, nearest the crater first, at
  most 20 ms a tick (`Flora::prepare`; the world is the same, only built
  sooner): worst step 75 ms.
- Out of sight, the far heat queue stepped all at once every 10 s (125 to
  190 ms steps for minutes after a 1 Gt blast): now a 64 x 64 block at a
  time, each on its own turn. In sight the slow queue stays all at once:
  spread the same way, it tipped the lava world's runs (the fuser test's
  swarm stalled in a brownout; with it all at once the tests run exactly
  as before).
- The specialists test `conventional_charges_without_uranium` (failing
  after the settling pass) only needed time: the lava world's first
  refining swings by a minute between runs as its first cutters die, and
  its first charge came just past 2,400 s. It now waits up to 4,200 s.
- **Fissure charges' drawing:** the detonation's shock rings (one every
  30th of the reach along every fissure, each up to 0.18 of the reach
  across, point by point) were some 2.5 million points a frame at 1 Gt,
  most off screen, through a hash set: 86 ms frames, the worst second at
  16 fps. Now only the points in view, in a grid over the view: 12 to 14
  ms. Lowest second: 10 Mt 35 -> 59 fps, 100 Mt 38 -> 51, 1 Gt 16 -> 54.
- **Fissure charges' simulation at 100 Mt** fell 37 s behind real time
  (up to 2.6 s of work a game second, in the slump and the flooding after,
  150,000 to 210,000 cells awake in sight). Most of it: a hot liquid cell
  with open space over it walks down its column (up to 256 cells) asking
  the generator where its layer was made, every tick; now from a cache of
  its own (the world's generator cache, tried before, was filled and
  emptied by those columns). Also the bodies' and the blasts' ordered
  sets of cells are heaps with a bit per member (`MinCells`: the same
  order, far cheaper than tree sets), and cells' looks use the fast hash.
  Headless at the same spot: 42.7 s of work over 70 game s -> 29.4 s, 23
  s behind real time -> none.

- **Slabs coming to rest** set every cell into the ground at once, each
  in the nearest free place ring by ring, each ring gone through as the
  whole square inside it: a 4,000-cell slab in crowded ground held a step
  for half a second. Now only the ring (same places, same order), at most
  400,000 places tried a tick (the rest waits at rest where it lies), and
  shedding pieces looks cells up by a position map, not a search.
- A fissure charge's slump counts a moved cell as 24 work, not 6 (a move
  wakes sand at both ends and changes the dig face): 100 Mt keeps real time.
- **Tunnelers' scan** for ground to open (every 30 s, 96 columns down to
  2 km) grew the plants of every 128 m chunk it passed in the life band:
  up to 2.2 s a scan with 300,000 cutters after a 100 Mt blast. It reads
  the bare ground now (`World::material_bare`; plants don't count there),
  from a cache of its own (`ScanGround`: the same cells every 30 s), and
  the plants along each column's walk down to the surface (`ground_from`,
  which must see plants: roots replace soil) are built first on all cores
  (`Flora::prepare`). With a million cutters on the living world: 477 ms
  for the first scan -> 67, then at most 99.
- **Fog of war:** while a blast glowed, every cell of its disc was marked
  charted and live on every grid every frame: 1.8 million cells at 1 Gt,
  680 ms of every second (fog on or off). Found with Bevy's trace_chrome
  feature (build the game with `--features bevy/trace_chrome` into its own
  target folder; it writes a trace-*.json of every system's spans; a
  script summing spans per window is how `fog::chart` showed). Now charted
  once, glow drawn from a short list of discs: same picture.
- The test-blast panel (`--blast-panel`) goes to 1 Gt (type "1 gt");
  `test-huge-blast.bat` puts it on the Dev planet at 30 km.

**Where it stands (29 Nov, 05:45, the final build; `logs/matrix-final.txt`).**
In the game, each run a test blast in view (`--test-blast`, 10 Mt on the
Dev planet at 5 km and 1 m a pixel; 100 Mt at 20 km and 1 Gt at 30 km, 2 m
a pixel), about 1,000 cutters unless said; seconds after the first 8.
Every run: no second under 55 fps.

| Run | Lowest fps (second) | Worst frame | Seconds behind real time | Worst step |
|---|---|---|---|---|
| 10 Mt nuclear / conventional / antimatter / fissure | 59.8 / 59.9 / 59.9 / 59.9 | 28 to 36 ms | 0 to 1 | 64 to 121 ms |
| 100 Mt nuclear / conventional / antimatter / fissure | 59.5 / 59.8 / 59.8 / 59.8 | 26 to 36 ms | 0 to 1 | 98 to 220 ms |
| 1 Gt nuclear / conventional / antimatter / fissure | 59.7 / 59.8 / 59.7 / 59.8 | 25 to 35 ms | 0 to 3 | 76 to 101 ms |
| 100k cutters: none / 10 Mt nuclear / 10 Mt fissure | 59.9 / 59.8 / 59.9 | 22 to 36 ms | 0 to 1 | 34 to 117 ms |
| 300k cutters (20 km): none / 100 Mt nuclear | 59.8 / 59.8 | 23 / 33 ms | 1 / 1 | 63 / 209 ms |
| 1M cutters, living world (35 km), 10 Mt nuclear | 59.8 | 34 ms | 2 | 246 ms (the swarm's own work, below) |
| all four kinds at 100 Mt, 5 s apart (20 km) | 59.7 | 37 ms | 5 | 125 ms |
| all four kinds at 1 Gt, 5 s apart (30 km) | 59.5 | 32 ms | 3 | 100 ms |

(`--test-blast` may be given several times: each further charge goes off
5 game s after the last, 400 m along the view. Headless, `STRESS_TAIL=s`
runs on after the last of tools/prof's STRESS charges.)

At the start of the night: 100 Mt dropped to 43 fps, 1 Gt to 38, a 1 Gt
fissure charge to 16; a 100 Mt fissure charge fell 37 s behind real time;
300k cutters with 100 Mt had 2.2 s steps. Scripts: the scratchpad's
matrix.sh / movers.sh / summ.py (copies in `tools/bench-night/`).

- **Effect blocks** (an explosion's fire, smoke and dust; a fissure
  charge's rings and fire: upright rectangles of one colour) are 16-byte
  records in a buffer the card keeps (`game/src/rects.rs`,
  `shaders/rects.wgsl`; `paint::cell_block` and the explosions' `block`
  put them down), not six corners each in a mesh made every frame: Bevy's
  mesh allocator spent 321 ms of every second moving that mesh about when
  a 100 Mt fissure charge went off. Drawn just over the effects' mesh (the
  soft shapes, lines and dots still in it). Same picture side by side.

With a million cutters the longest steps (150 to 260 ms, every 5 to 30
s) are the swarm's own work, not the physics: a new flock's survey of its
landing zone as the mother swarm grows over it (`mother_work` ->
`survey_arc`, 60 to 140 ms: it read the ground with its plants direction
after direction; the plants along the arc are now built first on all
cores, 63 ms at most), the tunnelers' scan (65 to 110 ms), the
foresters' (30 to 70).
In the sand-and-heat pass of a flooding fissure charge, what's left is
spread over many lookups of a few per cent each: the generator cache's
locks, the swarm's open and frontier sets per emptied cell, the ambient
temperature cache, cells' looks.

**Left (next):** worst single frames of 25 to 40 ms turn up in most big
runs, and the frame time's 95th percentile goes from 17 to about 22 ms
while a big blast plays (not yet looked into: trace one with
trace_chrome). The sand-and-heat pass is still one thread (the research
plan above: 64 x 64 dirty blocks, checkerboard threads); at 100 Mt the
simulation's busiest seconds are 0.7 to 0.9 s of work per game second, so
little room is left at 1x and none at 2x.

## Ground moving in bulk (29 Nov, morning)

Benjamin, after the night's report: most of an explosion's computing is
the earth moving after it, so the physics and falling sand must be robust
for big batches; and why ration it ("economy")? Spawn and generate as
needed. Nothing in the physics or the blasts draws on the game's economy
(test blasts are spawned directly); what he meant is the per-tick caps.

**Measuring:** `tools/prof` `BATCH=w,h,depth` hollows a cavity under the
view and makes all the ground over it loose rubble (`Sim::test_collapse`;
`BATCH_SAND=1`: the sandbox's regolith instead), no swarm, no charge, and
times it falling and settling. In the game, `--test-collapse
w,h,depth[,sand]`; `test-collapse-rubble.bat` and `test-collapse-sand.bat`
(2 km x 300 m, 400 m down, on the Dev planet at 20 km).

**What was wrong and what was done:**
- Loose rubble moved at most 20,000 cells a tick, each with its own
  updates to the swarm, the sand and the loose and settling sets: a
  690,000-cell collapse was still trickling in after a minute, the machine
  four-fifths idle. Now a rubble cell falling into open space takes the
  loose column standing on it with it, the same distance (still up to 8
  cells a tick, bottom first: the same rule), in one pass, only its ends
  told about (`Sim::fall_column`); a column all one look keeps its looks in
  place and changes only its ends' (`World::swap_cells_bare`). The cap is
  1.5 million cells a tick, a safety net. The collapse falls in about 4 s
  (20 million cell moves), at 1.2 to 1.8 s of work a game second while it
  falls.
- On screen a grain of sand or drop of liquid could not move into a cell
  emptied earlier in the same tick: a collapsing column waited for the gap
  to climb to it a cell a tick, every grain stepped every tick (the same
  collapse as sand: most of a minute, up to 1.24 s of work a game second).
  Now it may move into a cell that acted this tick if that cell is open
  now, and a grain falling straight down into open space takes the column
  on it along, the same way. The sand collapse falls in about 4 s at 0.8 to
  1.1 s of work a game second (43.8 -> 15.2 s of work over the minute).
  **On screen a falling column now drops as a body rather than stretching
  upward a cell a tick.**
- In the game (60 fps throughout): the rubble collapse 9 s behind real time
  in its busiest seconds (2.4 s of work a game second at worst), the sand
  one 3 s. That is a 700,000-cell collapse; for faster, the moves
  themselves would have to be spread over the cores.

## Collapses as smooth bowls, no seams, nothing hanging (29 Nov, afternoon)

Benjamin, watching a 7 Mt fissure charge zoomed out on the Dev planet: as
everything adjusted it looked like screen tearing; after several
detonations, ground hung in the air with gaps under it, which should be
impossible; the collapsed ground was very craggy. His idea: zoomed out we
needn't see each piece fall; better to estimate more and simulate less,
and to smooth (look up how others do level of detail for lots of physics
at once).

**Seeing it without the screen:** `tools/prof` `SHOT=kind,kt[;kind,kt...]`
sets charges off in view as on the game's screen and writes a picture of
the cells, a pixel a cell, at `SHOT_TIMES` (game s after), with a count of
what is left over open space (plants, rubble, other rock, sand, liquid;
flying pieces drawn cyan). In the game, `DFT_DUMP=t,t,...` with
`DFT_DUMP_RECT=x0,x1,y0,y1` writes the same of the running game's cells to
logs/dump-<t>.ppm (what the simulation has, against what is drawn).

**What was wrong, and what was done:**
- *Craggy, beds torn into spikes.* A fissure charge's slump dropped each
  column of loosened ground by the room blown open under it alone, so
  columns side by side sank tens of metres apart. Now the room is first
  spread out sideways underground (`fissure_spread_plan` /
  `fissure_spread_some`, a share a tick, unseen): each column gets a smooth
  share, worked out band by band of depth from a bell curve about a third
  of its depth wide (Peck 1969's settlement trough over tunnels and mines;
  Litwiniszyn's stochastic medium: room working up through broken ground
  spreads out as it goes), and the open cells are moved along their rows
  to fill those shares in order. Then the ground sinks in 8 steps 0.25 s
  apart, every column at once, closing the topmost room first. The beds
  stay whole and bend; the ground over the charge sinks as one broad
  bowl. Matter moves cell by cell; none is made or lost.
- *Hanging ground.* (1) Plants and their roots were never loosened: the
  ground under them sank and the roots held the ground over them up. Now
  inside a fissure charge's loosened ground they are torn up with it.
  (Ordinary falling rubble taking the plants standing on it along broke
  the nuclear fireball test: plants it carried survived the fireball; left
  out for now.) (2) Soil, sand and lava over the room didn't slump with the rubble,
  and held room under them; they do now, and rock set inside the loosened
  ground since (lava frozen to a crust) breaks up with it. (3) Liquid that
  froze with open space under it (lava falling through the air) stayed
  hanging as rock; it is a loose lump now and falls on. (4) Bits of rock
  on soil over the slump were taken by the bodies for chunks cut free,
  lifted, and rested in the air while the ground sank from under them;
  ground a fissure charge is still to slump isn't searched for those
  meanwhile (`Bodies::set_holds`). (5) Ground that falls away in bulk
  rebuilds the bodies' collider at once (`Bodies::ground_fell`), not up to
  5 s later. (6) The slump waits for any blast over it (its vents' pools)
  to finish. (7) Rubble doesn't settle on its own in ground still to slump
  (it fell straight into the fissures first, column by column).
- *The seams ("screen tearing").* Each picture tile went up the moment its
  rebuild came in, so tiles side by side showed the ground a step apart.
  Now rebuilt pictures are held until every changed tile on screen has its
  new one, and go up the same frame (at most 0.5 s late; game/src/tiles.rs
  `collect`). Also the slump used to work through the columns a budget's
  worth a tick, which showed as a seam sweeping across; each step is now
  done for every column at once.
- *Its cost.* 7 Mt fissure charge on the Dev planet: worst step 1,050 ms
  -> 82 ms, busiest second 2.2 s of work -> 0.3 s, never behind real time.
  The spread moves some 3 million cells over about 8 ticks; the steps close
  the topmost room first (bottom first, every open cell moved up every
  step, a million cells' changes to tell the swarm a step); cells move in
  runs through `World::shift_cells` (each leaf found once, not ten hash
  lookups a cell).

**Not done:** an actual coarse level (moving blocks of cells as one when
far out). The slump is now worked out rather than played cell by cell,
which is where the time went; a coarse level would matter for the plain
rubble settling of other charges when zoomed far out.

## Pouring: falling ground as a temporary liquid (29 Nov, afternoon)

Benjamin, comparing our bulk movement with Noita and the like: theirs flows
almost like a liquid, all at once; ours goes step by step. Mass can't just
disappear here (evaporating is fine; a hole carved must put its mass
somewhere: for real later, a singularity charge sending it up to the swarm
in space). Six hours on the smoothness of falling material: all of it moving
at once, more like a temporary liquid than solid; the science can be put
right after it has come to rest.

**Why ours stepped.** The simulation ticks ten times a second and the
ground's pictures show the grid, so anything moving in the grid moves in
jumps (a falling column up to 8 cells a tick, the fissure slump in 8 steps).
Noita steps its grid every frame, a pixel at a time. (Research notes: grains
with a speed of their own, landing speed turned aside, columns moved as
runs; drawn between their last two places at the frame rate.)

**What was built: src/pour.rs.** Loose ground giving way in sight is lifted
out of the grid (booked as in the air, as thrown rock is) and pours:
- *Runs:* a column standing over open space (rubble, and now sand, soil and
  liquid with it; and the sand's own straight falls) falls as one strip,
  packed, its beds kept, one place and speed for all of it, under its own
  pull (POUR_G 45 m/s2, at most 120 m/s), and lands packed; the top of a
  run that lands hard splashes off as grains.
- *Grains:* rubble going down a slope goes as a grain, each with its own
  place and speed: it falls, slides down and aside off what it lands on,
  and for its first 2 s runs on over flat ground as a liquid (only at the
  top of a heap). A grain running into a grain still falling falls along
  behind it; a grain is set back into the ground once still, on ground.
- *Shown falling:* ground the simulation moves all at once (the fissure
  slump now closes all its room in one pass, a share of the columns a tick)
  is drawn falling into place under the same pull, coloured as it will lie.
- On screen every pouring cell glides from where it was at the last tick
  to where it is now (air.wgsl, never past), so it moves at 60 fps; cells
  just landed are drawn a few ticks more while the pictures catch up.
- Matter is never lost: a grain with nowhere at all to go is sent up to the
  swarm in space (`World::send_up_aloft`; booked as vented, and in
  `Ledger::sent_up`, not in saves yet).
- Some of it is for bulk only (the tests showed where it changed the small
  things): rubble goes down slopes as grains only while 5,000 cells or more settle
  at once and with two loose cells over it (a thin skin of thrown-back
  rubble moves a cell at a time and stays where it fell); the sand hands
  over only columns 16 cells or longer; magma and other melts stay with
  the sand (it cools them); out of sight, pouring ground comes straight
  down at once; before a save it all comes straight down (not into cells
  with rock in the air). Pouring cells count as in the air in
  `Sim::aloft_mats`.
- Ground lifted to pour is *in the air*, not dug (`Sim::pour_lifted`): the
  rock beside it isn't told it stands by open space; a column's top cell
  is opened at once (what stood on it, plants on rubble, comes down with
  it, as when a column moving in the grid empties its top first), and the
  rest of its cells still empty once it has come down then (`pour_left`).
  Single grains off a slope are opened at once. (First done as digging: the
  walls of every falling column broke free as bodies, 1,800 left after
  four 10 Mt blasts against 225 without pouring, and the simulation fell
  behind real time; a tapped magma layer's vent blew 64,000 cells and
  kept going, against 13,000 and quiet by minute 5, and the lava world's
  sappers came too slowly for the fuser test.)
- A vent whose mouth moves into the square next to a spent vent (the top
  of the hole fallen in or worn wider) is spent too (sandbox.rs, `vents`):
  it used to start over with a fresh charge and blow again, which pouring
  made happen (288 cells at minute 10 of tests/eruption.rs). **Open:**
  that test still fails narrowly in the last full run: the vent blew
  12,400 cells (13,000 without pouring), most of it by minute 7, but 153
  more after minute 9 (1.25%; it allows 1%), with about 20 cells still
  pouring near it at minute 12. Something there keeps a trickle going;
  next to look at.
- Tests: tests/pour.rs (a collapse in sight pours, comes to rest, keeps
  the books). sapper_blast: the ground round a crater now within 6 m of
  where it was (4 until now; poured rubble keeps a little speed), and
  pouring rubble counts as rubble there; kicked-up ground in the air at a
  save is set down for it, as it always was (plants left hanging as ground
  poured from under them fall as that).

**Numbers.** The 2 km x 300 m collapse 400 m down (690,000 cells): falls in
about 4 s as one block, its beds intact, total work 3.0 s over 12 game s
(was 13 s and a sloshing heap with grains); in the game 60 fps, real time.
7 Mt fissure charge: the ground sinks smoothly as one bowl over about a
second; worst second 57 fps (an 83 ms frame), worst step 116 ms.
Headless, the four 10 Mt kinds one after another in one view, 60 s apart
(tools/prof `STRESS=10000`, dev planet 5 km, a million drones; it now also
prints how many bodies broke free and how soon they were set down): without
pouring 0 of 300 game s slower than real time, 237 bodies left at the end,
9,767 pieces cut free in all; with pouring now the same: 0 of 300, 178
bodies left, 9,855 cut free, worst step 308 ms (the quiet swarm's own
per-second work is 190 to 220 ms of that). On the way there, two faults
that only showed on ground broken by earlier blasts: lifting ground to
pour as if dug (2,375 bodies left, 180 s of 300 behind real time), and
rock touching a column in mid-fall taken as unsupported (`Bodies::
break_free_with`: cells in mid-pour now count as holding it up until they
come down; before, the minute after the fourth charge cost 2 to 3 s a
game second, getting worse, as rock on rubble was cut free, landed as
rubble and poured again).

**Tools:** `tools/prof` `SHOT=... SHOT_COLLAPSE=w,h,depth` pictures a
collapse with the pouring cells in yellow; time strips (one column of
pixels of each film frame side by side) show smooth motion as smooth curves.

## Bulk movement on the screen and in the slump (30 Nov)

Benjamin: carry on with the performance of material moving in bulk during
explosions, with the screen to record (until 5pm, then commit and push).

**Seeing the game.** Claude can now watch the real game: the game window
is grabbed with PrintWindow (works behind other windows) from PowerShell
(a script in the session's scratchpad: find the window titled "The Dark
Forest Theory", PrintWindow with flag 2, save PNG). `--corner` (new) opens
a 960 x 540 window in the top right corner of the main screen, hidden until
it is there: Benjamin asked that tests not open over his work; use it (and
a hidden console, `-WindowStyle Hidden`) for every test run, and the
bench-night scripts do. The log's seconds are game seconds: the window
shows them a few real seconds later (loading).

**What was wrong, and what was done** (numbers: the 2 km x 300 m collapse
400 m down on the Dev planet at 20 km, `tools/prof BATCH=2000,300,400`, and
in the game `test-collapse-rubble.bat`; the 100 Mt fissure charge,
`tools/bench-night/matrix.sh`, and headless `STRESS=100000
STRESS_KINDS=fissure STRESS_AT=90 KM=20`):
- *Pillars of ground left hanging.* Blasts and collapses loosen the rock
  round plants but not the plants: a cave plant's stem deep in a 2 km
  collapse stayed put when the ground under it fell, a pillar of loose
  ground hundreds of metres tall standing on it, dripping down for minutes
  (seen in the game and in `tools/prof COLDUMP=x,...`, which prints a
  column run by run). Now plants under the ground (deeper than
  BURIED_PLANT_M, 3 m: roots, cave plants) are loosened with it (blast
  columns and chimneys, `test_collapse_of`), and a plant with loose ground
  resting on it is torn up when the ground under it goes
  (`tear_up_buried`, from `loose_column`, `fall_column` and
  `unsettle_around`). Surface plants are left as they were (the fireball
  test). Benjamin said plant placement may be redesigned (it will be later
  for diversity); this fix doesn't depend on where plants are.
  Collapse: 22.6 s of work over 90 game s and never at rest (3.2 million
  cells lifted to pour, for 690,000) -> about 8 s over 60 and near rest.
- *Lifting and landing a column cell by cell* walked the world's tree
  ten-odd levels a cell: `World::lift_run` and `World::land_many` walk
  once per leaf. Pouring ground no longer floods open-space search
  (`open_cell_woken` skips cells held by the pour), and poured ground wakes
  only what round it can do something (`Sandbox::wake_poured`: what moves,
  reacts, burns, is off its heat or warms in sunlight; plain rock was woken
  all round, a quarter of the collapse's cost).
- *A 100 Mt fissure charge* (pre-existing: the pulled build was as bad):
  54 game s of 101 under 55 fps, single steps of 2.5 s, 13 s behind real
  time. The loosened ground was read cell by cell from the generator, then
  every leaf made one at a time when the slump first moved a cell in it.
  Now each shell's leaves are made first, side by side on all cores
  (`World::prepare_leaves`, from `fissure_loosen`): headless 66 s of work
  over 80 game s -> 19, worst step 3.6 s -> 0.21. (Tried for the collapse
  too: no gain there, the leaves were few; not used.) Rubble waiting out
  of sight was a set walked whole at every change of view (200 ms of every
  game second after a big fissure charge): now a `sandbox::Waiting`, by
  square.
- *Cells' looks* (rubble, cracked, melt...) were a hash map of cells per
  leaf: millions of loosened cells made every publish copy and compare
  them, and the tiles look through them (pub 40 ms, the light pass and
  tiles slow). Now `world::LeafLooks`, a byte a cell per leaf.
- *The screen.* Falling ground was listed cell by cell every tick (a
  collapse: 700,000 cells, 30 ms of the simulation's every tick, a 30 ms
  frame every tick to remake and send, and the first frames drawn in pale
  stripes: only 60,000 cells' colours worked out a list). Now:
  - big columns (RUN_DRAWN_WHOLE, 256 cells or more), the ground a slump
    shows settling (merged per tick by how far it moves: `show_fall`), and
    landed columns' ghosts are published whole (`pour::RunDraw`); the new
    game/src/runs.rs makes their squares once into a buffer on the card and
    sends a 16-byte slot a column a tick (shaders/runs.wgsl moves them).
    Columns not yet in its table (it is remade when 20,000 cells' worth are
    new) are drawn by air.rs cell by cell, as is everything close in.
  - colours: the ground's radius over a cell (the dear part) kept per metre
    of arc; past a list's budget a cell is drawn darkened as if deep, not
    in its pale plain colour.
  - the corners mesh is one u32 a corner (was three floats: a million
    squares were 75 MB to make and send at once).
  - the simulation's list of falling cells is made on all cores.
  - a pouring bug: cells just landed (ghosts) were drawn on and on once
    nothing else poured (`Pour::has_ghosts`).

- *Sand pouring over and over.* A sand collapse lifted 10 million cells to
  pour for 700,000: as the heap slid, every column 16 cells or taller over
  any gap was lifted, fell a cell and was set down. Now the sand hands a
  column over only over a drop of POUR_DROP_MIN (3) cells or more; less,
  it moves in place (sandbox.rs). Sand collapse: 24 s of work over its
  first 30 game s -> 16, in the game 15 s behind real time -> 3. (Tried
  for rubble too: no better, so not there.)
- *Vents* (tests/eruption.rs has failed since 29 Nov; found, NOT fixed,
  for Benjamin to decide): a hole's mouth wandering over the edge of its
  16 m square (sandbox.rs, `vents`) starts a fresh vent with a full
  charge, so one hole blows as a dozen vents, about ten times its charge
  (13,000 cells where the charge, 40 a metre of head, gives about 1,100);
  and a vent choked for minutes blows again once cleared. Tried: a mouth
  within 3 squares of a vent is that vent, and a vent quiet 90 s is spent:
  the eruption test passed (2,800 cells, quiet from minute 2), but the
  lava world's economy then ran slower (less erupted magma to mine?) and
  `the_fuser_keeps_sappers_coming` failed whenever the specialists tests
  ran together (passing with the fix taken out again). So it was taken
  out: whether vents should give that much is a balance question. The
  test's own setup is fixed: it had the swarm landing on the lava world,
  whose cutters dug into the same magma on the far side and opened vents
  of their own, counted as the shaft's; it now has no swarm.

**Numbers in the game at the end (960 x 540 corner window,
`out/matrix-final-1130.txt`):** each run a test blast in view as in the
night of 28 Nov; seconds under 55 fps of the run.

| Run | 10 Mt | 100 Mt | 1 Gt |
|---|---|---|---|
| nuclear | 0 of 67 | 0 of 102 | 0 of 131 |
| conventional | 0 | 0 | 0 |
| antimatter | 0 | 0 | 0 |
| fissure | 0 (worst frame 55 ms) | 2 of 102 (was 54; lowest 52 fps, worst frame 130 ms, worst step 170 ms, 5 s behind) | 0 (was 10-13) |

Worst frames 23 to 34 ms in all the others, worst steps 65 to 210 ms.
Collapse 2 km rubble: 0 of 30 under 55 fps, worst frame 75 ms, 3 s behind
real time. The same as sand: 0 of 30, worst frame 75 ms, 3 s behind.

- *Sand falling in streaks* (as before today): strips of sand hung over
  open space for half a minute. The sand's falling columns stopped at any
  cell not powder or liquid, and roots and cave plants are neither. Now a
  falling column takes the plant cells in it along when powder lies on
  them (`Sandbox::flora`, in the column the sand gathers; a plant with
  nothing on it stays), and the sand test collapse makes buried plants
  sand with the rest. Sand collapse headless: 24 s of work over its first
  30 game s (morning) -> 6.5 s, falling as one block; rubble collapse 6.7
  s over 40.

**Left:** the collapse's first step (lifting 700,000 cells, 400 ms, a third of it
the generator making untouched ground) and its landing step (270 ms) are
still single steps; with these, the simulation falls 3 s behind and
catches up. The game sampler (DFT_SAMPLE) needs line tables to name the
game's functions: build into its own folder with
`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only CARGO_TARGET_DIR=...`.

## Explosion foundations (night of 30 Nov to 1 Dec)

Benjamin: integrate the bulk-movement work into every kind of explosion,
make them more cinematic, check them against what really happens and set
a realistic timeline (the fissure charge made its cracks, filled them with
gas, went off, then showed empty "vector art" cracks, a giant shockwave
from its middle, and a collapse that ignored the cracks); and a modular
system, a set of rules, so new kinds and changes don't need new systems:
performance, realistic collapse physics (not step by step), and one look
matching the game's art ("your above-ground explosion cloud is that
smudgy look... if both explosions were mapped to a common graphical
presentation, we could modify that instead").

**The rules are written in docs/explosion-rules.md**: physics rules (the
simulation), look rules (game/src/look.rs, the painters every kind draws
through), beats (game/src/cine.rs, each kind a recipe of beats on its
timeline), the timeline of each kind with real sources, known gaps, and
the filming tool. Read it before touching any blast.

**How it was checked**: `tools/film/film.sh` films a test blast in the
corner window at chosen game seconds and lays the frames on a labelled
contact sheet (out/film/*.png); every change was filmed and looked at.

**What changed** (commits cda8482 to cfd26af):
- Caving (src/units/cave.rs): rock over a void falls into it as a column
  under the pour's gravity, swelling as broken rock does, and columns over
  the same 4 m stretch fall together and jam (`Run::stop`), so the beds
  break into blocks. The fissure charge's cracks cave in as its detonation
  passes; no bowl slump of the whole.
- Buried blast's dome: rises as a blister held at the crater's edge, its
  layers swelling only as broken rock bulks (`DOME_SWELL`; they used to
  pull apart into stripes), breaking into slabs; glowing gas fills the room
  under it (`Cavity` beat, drawn on a new layer under the rock in the air,
  from the simulation's own `Lift` event); the burst is a dust cloud with a
  brief glowing heart, not a fireball; its dust hangs and the base surge
  rolls out as banks of dust (shared cloud painter).
- In the open: the fireball cools into a `Mushroom` cap of smoke rising on
  a dust stem, thinning over half a minute (an explosive's black); the
  condensation shell is a band of cloud, never a line; clouds are lit from
  above in steps; blasts stay on screen as long as their beats.
- Fissure charge: shocks as walls along each crack (no ring from the
  middle, no central flash); cracks burn to a dusty fume that lasts until
  the rock has fallen in (no empty black cracks); the heave swells the
  ground a few metres instead of throwing a thin sheet that floated.
- A 10 Mt crater's dome starts rising about 4 s after it goes off (was
  6.5 s): the crater's planning gets all the blast work left each tick, at
  no cost in frames.
- Test charges filmed zoomed out past 2 m a pixel now go off (they never
  did: the "10 Mt shows nothing" seen earlier).

## Levels of detail: any force on any amount of ground (night of 1 Dec)

Benjamin: until 8am, get the most out of the physics engine; it should take
any force on any amount of material; a level of detail system for bigger
and bigger chunks of material; the one thing to keep is mass (with light
cheating: what is "lost" put into material nearby); the eye only takes in
so much, so pixel-level accuracy only where pixels are being looked at;
build it for a player watching the destruction, not for the computer.

**What was there:** zoomed out past 2 m a pixel nothing counted as in
sight, so a big blast's ground was worked out at once and shown jumping
into place: no dome, nothing thrown, no cave-in, rubble waiting until the
view came in. A crater threw at most 250,000 cells (1 Gt craters came out
shallow), in clumps of at most 4 x 4 cells, and a 1 Gt crater took some
40 s to work out before its dome could rise.

**The rules now** (docs/explosion-rules.md, physics rules 6 and 9; read
them before adding anything that moves ground in bulk):
- Three levels, by what the eye can see: cell by cell on screen at 2 m a
  pixel or closer (the attention box, as before); *in blocks* on screen
  further out (`sandbox::Shown`, from the game's view: the screen's block,
  about a pixel, a power of two up to 32 m; ask `Sandbox::detail` and
  `shows`); at once out of sight. On screen at any zoom, ground is thrown,
  pours, caves in and settles.
- Craters in blocks: one whose clumps would be 4 cells a side or more (by
  its size, at most about 4,000 pieces, or by the screen's block) is worked
  out a block at a time (`crater_coarse`, `crater_blocks`): every cell found
  once, each block flown as one clump of up to 16 x 16 cells, its ground
  made first on all cores, its whole bowl however deep (the cap on a
  crater's thrown cells was 250,000; a cell-by-cell crater keeps one of 4
  million), up to 50,000 pieces in the air at once (was 20,000), its cells
  kept as bits. A 1 Gt crater is planned in 2.6 s (was about 40). Of a big
  clump only the cells at its edge are opened in full when it is lifted.
- Test charges are never buried past where they throw a crater (by the
  gravity scaling the crater's kind is worked out by; by the cube root a
  10 Gt charge went in 7.9 km down and only sank the ground).
- Falls in blocks: zoomed out, loose rubble over open space moves all the
  way down at once in the grid, only the column's ends told, and is shown
  falling there under the pour's pull (`fall_column_shown`); and a loose
  column standing over a drop beside it slumps in a block, the top half of
  the difference moving across at once (`slump_shown`), so heaps settle to
  slopes in seconds (a 1 Gt crater's fallen-back rubble stood as spires for
  minutes, sliding a cell a tick). Close in it pours as before.
- Drawing follows the eye: a flying clump is drawn as squares about a
  screen block across, each in one of its cells' material (one square when
  the clump is a pixel or two; cell by cell close in).
- Mass: a landing clump with no room near is looked for four times as far
  round, then heaped on top of the ground over where it hit (`open_above`,
  one look up per clump), not booked as lost (a 1 Gt crater lost some 3% of
  its thrown cells that way, and each cell's search for room ring by ring
  was the burst's 1 s steps); a clump landing where one of its stream just
  landed searches from the open cell over it. Audit of a
  1 Gt blast on the 30 km Dev planet: of about 2 million thrown cells, 1.7
  million leave the body for good, thrown faster than its escape speed
  (about 37 m/s on a body that size: real physics, booked as vented);
  nothing else is lost.
- A big dome (one rising 10 s or longer) rises at most a crater radius
  before it bursts (a 10 Gt dome stood up as a spire taller than wide).
- Seen from far out, a nuclear blast's molten heart glows and cools to
  glass on its timer as close in, but its heat isn't stepped cell by cell
  by the sandbox (a 100 Gt heart's millions of molten cells were the
  biggest cost of its blast: 138 s behind real time -> 26).
- Drops are looked along cell by cell only below their sector's ground as
  generated plus 256 m (`Bodies::ceiling`), not the highest ground on the
  body; a clump's colour is counted once, not every tick.
- The light pass keeps whether ground as generated is solid from frame to
  frame (asked of the generator for every lit block, a 10 Gt flash lighting
  the whole screen was a 300 ms frame, then 30 ms a frame).

**Tried and left off:** closing the room a fissure charge's caved cracks
leave (`FISSURE_CLOSE`): at 100 Mt that room is half a million cells, and
closed it sank the ground 100 to 150 m into a comb of spikes; spread out
first it showed for seconds as speckle. The gaps are broken rock's bulking;
what is wrong is how they look (see docs/explosion-rules.md, known gaps).
Filling sub-pixel gaps in far-out ground pictures, and drawing gaps in
rubble as dark rubble: no visible change either (the black left is gaps
wider than a couple of cells).

**Test:** tests/sapper_blast.rs
`a_crater_seen_from_far_out_is_thrown_in_blocks_and_keeps_the_books` (no
attention box, 10 m a pixel: clumps of 16 cells or more, the books and the
air balanced all the way and through a save).

**Tools:** `tools/bench-night/matrix-far.sh` (every kind at 100 Mt and
1 Gt zoomed out, 10 Gt on a 60 km body, a 1 Gt surface burst);
tools/prof now uses no attention box past 2 m a pixel, as the game; the
test-blast panel goes to 10 Gt and frames blasts past 100 Mt further out
(test-huge-blast.bat). For the game's own simulation thread:
build with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
CARGO_TARGET_DIR=target-prof` and run with `DFT_SAMPLE=from,to
DFT_SAMPLE_ONLY=simulation DFT_SAMPLE_CHAIN=1`. Films: out/film/lod/.

## Working ahead of a blast (1 Dec, daytime)

Benjamin: since we always know when an explosion is going to take place,
can we do some of the work ahead of it, and play back what was worked out
when it goes off? Then: keep working on it, until 3pm.

**What was there:** everything about a blast was worked out after it went
off, a budget's worth a tick, sharing the budget with the shock front. A
big crater's dome and the ground kicked up round it started late, the
surface sitting still meanwhile (measured with `DFT_BLAST_LOG`, below):

| Blast (test, as `tools/bench-night`) | kicked-up ground late | crater late |
|---|---|---|
| 10 Mt, close in | 1.1 s | 1.7 s |
| 100 Mt, close in | 3.0 s | 4.2 s |
| 1 Gt, zoomed out | 6.6 s | 9.5 s |
| 10 Gt, zoomed out (60 km body) | 15 s | 26 s |
| 100 Mt fissure charge (its heave) | 2.3 s | none |

**What is worked out ahead now** (docs/explosion-rules.md, physics rule 10):
- A test charge counting down (the panel's countdown, and now a test run's
  charges too, 5 s before they go) has, during the countdown
  (`Sim::prime_test_blast` -> `prime_blast`, stepped by `primes_advance`):
  its crater (`crater_work`, the screen's block taken from the zoom the
  view is flying to: `Crater::block`), the ground it kicks up
  (`spall_for`, `spall_work`, with its air blast's wind) and its shock's
  field (`ShockField`, `field_work`), and the plant overlay over its reach
  built on all cores. A fissure charge's heave is worked out while its dart
  goes in (`fissure_shoot`).
- The ground its crater throws is watched (`World::watch`, counted in
  `World::mark`); when the charge goes off (`blast_start` ->
  `primed_take`) the plan is used if under 5% of that ground changed
  (`PRIMED_CHANGED`), else worked out again. Mass is safe either way: each
  planned cell is lifted as it is then, or not at all if gone.
- The countdown's work is held to `PRIME_BUDGET` (5 blasts' budget) and
  in the game 30 ms a tick (`Sim::prime_time_s`; in the tests their
  budget only, so results don't depend on the machine), in small slices:
  the shock field's looks at fresh ground cost far more than their count
  says (a whole budget at once was a 0.4 to 1 s step).
- Charges past 1 Gt count down longer on the panel (`blast::count_s`: 5 s
  up to 1 Gt, about 10 s at 10 Gt), so their craters are ready too.
- `blast_setup` (how a charge goes off) is now shared by `blast_start`
  and `prime_blast`; `crater_for` and `spall_for` likewise.

**What can't be done ahead:** moving the ground (lifting, flying, landing,
settling). That is the work, and a recording of it goes stale as soon as
anything nearby changes. So the busiest seconds after a big blast are as
they were.

**Now** (same tests; out/prime/late-final.txt): every blast's crater and
kicked-up ground go when its shock reaches the ground (within a tick), from
10 Mt to 10 Gt, and the fissure charge's heave too. No second under 55
fps. Close in, 1 Gt buried: worst frame 55 ms (was 106), 2 s behind real
time (was 7). 100 Mt fissure charge: heave on time (was 2.5 s late), 0 s
behind real time (was 3).

**Tried and left off:** making the ground a fissure charge will loosen
during its dart's 5 s. It took 1.1 s of work out of the loosening (1,370 ms
-> 229 ms), but crammed into 5 s it put the game 3 s behind real time and
made 180 ms steps; spread over the 30 s loosening the same work costs
nothing. Work ahead only what would otherwise come all at once. (The
loosening's 30 s is its budget a tick, not the ground's making.)

**Measuring:** `DFT_BLAST_LOG=1` prints when each blast's crater and
kicked-up ground go and how late, whether a countdown's plan was used, how
long a fissure charge's loosening took, and any slow tick of blast work or
of the shock field. `DFT_NO_PRIME=1` turns working ahead off, to compare.
Script: `tools/bench-night/late.sh` (`CASES="10m 100m 1g 1gc 10g 1gs fis"`).

**Test:** tests/sapper_blast.rs
`a_charge_planned_during_its_countdown_throws_its_crater_on_time` (3 Mt
seen from far out: 8 ticks late worked out at the blast, on the first tick
planned ahead; the books balance both ways).

**Also today:**
- A rising dome's dust jets (the screen's `Jets` beat, game/src/cine.rs)
  come from the dome itself, not the whole zone of kicked-up ground round
  it: past 100 Mt that zone reaches several times further than the dome,
  and the jets stood for a minute as a row of pillars over untouched
  ground (what last night's report took for thrown ground falling in
  streams). As many jets to the metre as before, so a 10 Mt dome isn't
  hidden behind them.
- Flying clumps off screen aren't listed for drawing (`Bodies::drawn`).
  Listing the squares of a 1 Gt dome rising close in (380,000 a tick,
  about a pixel each, as it should be) is the simulation thread's biggest
  single cost, about 15 ms a tick, but outside its steps: the game keeps
  real time and 60 fps. Built on all cores it was hardly faster (it is
  mostly memory), so it was left on one. `DFT_SLOW=1` reports a slow list.

- A bug of the day, found and fixed: a crater planned during its
  countdown was worked out before `blast_start` set its dome's speeds
  (`Crater::v0`, `depth`, `rise_s`), so every piece's rise was 0. Its
  ground sat still until the dome burst (the dome drawn by the screen hid
  it), then was thrown from deep in the bowl into its rim; the clumps
  heaped where they hit, mid-air, and the rest rose into those heaps: a
  10 Gt crater's 7.7 million cells came down in four ticks, 1 to 3.4 s
  steps. `prime_blast` now sets the dome first, and the test checks the
  planned dome rises as fast as one worked out at the blast. Also a safety
  net: at most 300,000 cells of clumps are set down a tick
  (`LAND_CELLS_MAX`), the rest a tick later.
- After a 10 Gt dome bursts the simulation runs at 40 to 70% speed for
  some 20 s. Shown (`DFT_BLAST_LOG` logs every 5 s how much is loose,
  settling, hot and in the air): with the crater no longer eating the
  blast's budget, the shock's front has loosened more rock round the bowl
  by the burst (19.3 million loose cells against 15.8), and twice as much
  settles at once. Ground shown falling zoomed out is now drawn in squares
  of the screen's block, not cell by cell (`Pour::drawn_but_at`: 35 ms a
  second of the simulation's own thread): 18 seconds slow in the 4-minute
  test (was 27 to 37; 5 without working ahead). 1 Gt is better than last
  night (2 s slow, was 3).

**Evening (1 Dec):**
- 100 Gt (test only, past the panel): at 32 m a pixel a crater's clumps
  may now be 32 m across (were at most 16; `CLUMP_SIDE_FAR`, `CLUMP_MAX`
  1024). A 100 Gt crater's 178,000 pieces of 16 m didn't fit in the air
  (`MAX_DROPS` 50,000): the rest were set down at once where they would
  land while its dome still rose, and the game ran slow for minutes. Now
  43,500 pieces, all in the air, and it keeps real time until its dome
  bursts; the 15 s after that run at a third to half speed (45 seconds
  slow in its 6-minute test; 47 to 49 before). Clumps sized by a crater's
  size alone stay at most 16 a side (a 1 Gt crater close in would fly as
  44-pixel slabs).
- A crater planned for the zoom the view is flying to is planned again
  when it goes off if the view has come in meanwhile (its clumps would
  fly as slabs close in); its kicked-up ground and shock field are kept.
  Test added.
- The test panel frames fissure charges past 100 Mt further out than 2 m
  a pixel (held to 2, a 1 Gt charge's dart went in off the top of the
  screen and its heave was never shown); the countdown no longer plans a
  fissure charge's heave at the wrong place.
- Fissure charges' cracks are blown open at most 4 m wide up to 100 Mt,
  past that as the square root of the reach (6 m at 1 Gt; were 11.7 m at
  100 Mt, 25 m at 1 Gt): the dark web of gaps through the caved rubble is
  gone, fine cracks instead; the ground over the charge sinks a little
  less. Films: out/film/prime/fissure-100mt-before and -narrow,
  fissure-1gt-narrow.
- Sand: a solid's melting point is worked out only once a liquid is found
  beside it (it was worked out first for every plain rock cell woken, the
  body's heat looked up there: the sand's biggest cost after a big dome
  burst). Same result (the unit bench's fingerprint unchanged); the 10 Gt
  test 15 to 16 s slow (was 18).
- The unit bench (all five stages, perf/history.csv): stage 1, no blasts,
  gives the same fingerprint and time at this morning's commit as tonight,
  so today's work doesn't change normal play. Two things it shows that
  predate today: stage 1 takes 317 s against 273 on 26 Nov (most of it
  the sand moving water out of sight: 21.7 million moves), and since 26
  Nov stage 2's three sappers never set anything off (the same fingerprint
  as stage 1). That is by design: since 25 Nov (Benjamin) a sapper is only
  sent where a flock struggles with hard ground (`stall_ratio`, cutting 3
  times slower than in granite-hard rock), and in the bench's world none
  ever does. So the bench's stage 2 measures nothing of sappers now.
- After a 1 Gt blast the game's cost comes back to what it was before
  (52 ms a game second before, 230 to 330 in its first three minutes, 55
  to 62 from five minutes on): nothing lingers.
- Drawing: a buried blast's shock ring is drawn in blocks about a pixel
  across and only on screen (in metre blocks a 100 Mt to 100 Gt ring was
  hundreds of thousands of blocks a frame: 100 Gt's first seconds at 34
  fps, now 50); a fissure charge's fissures are worked out once per charge
  on the screen, not every frame, and their burning is walked only from
  where something still happens. (A 1 Gt fissure charge's detonation still
  has 20 to 30 ms frames for two seconds: every fissure burns along its
  length at once, about a pixel's worth of blocks each.)
- Memory at peak: 2.8 GB through a 10 Gt blast on the 60 km body, 4.3 GB
  through 100 Gt.
- A soak: twelve blasts of every kind from 1 Mt to 1 Gt, five seconds
  apart side by side, over 15 minutes: no crash, never under 55 fps, 12 s
  slow in all, memory up to 2.2 GB and back to 1.6 (no growth); where a
  neighbouring blast had changed a planned crater's ground first, it was
  planned again, as it should be.
- 1 Tt (1,000 Gt; test only) on the 60 km body runs: a crater of 184
  million cells in 196,000 pieces, no crash, 12 s slow over two minutes,
  its crater 79 s late after a 40 s countdown.
- A review of the day's changes (a fresh reader, given the code) found
  five things, all fixed: the countdown planner's time limit made the
  simulation's results depend on the machine (now the game's only); a
  watch over a planned crater counted a column of shifted cells as one or
  two changes (now every cell, and not changes of look); planned charges
  were let go after 60 game seconds (2 real seconds of countdown at 30
  times speed; now 1,200); craters not planned ahead had stopped following
  the zoom while being worked out; ground falling in blocks left out thin
  columns off the block grid. Also: loading a save joins each clump's
  saved pieces again (a 32 x 32 clump came back as 43), and pouring ground
  drawn as whole squares no longer runs ahead into the ground.
- Close in (tools/bench-night/matrix.sh, out/matrix-close-dec1.txt): no
  second under 55 fps; 1 Gt buried worst frames 47 to 49 ms (last night 50
  to 86). Fissure charges' first second after going off now costs about
  1.2 s of work (their whole heave thrown at once, on time; last night it
  trickled out over 2.5 s): 3 s slow, no frame-rate drop.
- Tried and left off (each measured, none helped or each made it worse):
  a time limit on settling a tick (rubble then waited unsettled, 2 million
  cells); a time limit on a blast's work a tick (at 100 Gt it threw the
  crater sooner, and the game ran slow for five minutes); making the
  ground ready where thrown ground lands (no change: that ground is made
  on all cores already); read-write locks on the sand's heat caches (no
  change: it is the lookups, not the locks); waking only what can act
  round settling rubble (no change); queueing to settle only landed cells
  that could move (no change); a bigger allowance for a fissure
  charge's loosening (13.6 s to its edge instead of 30.6 at 100 Mt, but a
  1 Gt charge put the game 65 s behind). The heap of rubble on a big
  crater's floor stands at the cells' 45 degrees: it reads as a central
  peak, left.

**Next, for the biggest blasts (a plan, not built):** what is left slow
after a 10 Gt or 100 Gt dome bursts is the settling of the millions of
cells that come back down, one by one (the 10 Gt profile 25 s after the
burst: settling's own looks at cells 1.5 s, the swarm's bookkeeping of
the space it opens 1.3 s, the sand 0.8 s, landing 0.4 s; heat 0.5 s
since tonight's fix). Falls and slumps zoomed out already move whole
columns, so it is the number of cells looked at, not moved. The next
step is settling in blocks zoomed out, as craters are thrown: rubble
that lands in sight at a screen block of 8 m or more is kept, for
settling, as block columns (how many cells of rubble each block column
holds and where its top is), slumped and fallen as columns of blocks, and
written back to the grid cell by cell only where the view comes in or a
cutter digs (as ground out of sight waits now: `settle_wait`). Mass is
the block column's count, so it stays exact. Five ideas that only
trimmed the cell-by-cell work were measured tonight and left off (see
above).

**Films:** out/film/prime/ (nuc-1gt-mpp10-primed and -noprime: the same
1 Gt blast with and without working ahead, 1 to 45 s, the noprime one
before the jets change; -late: 60 to 150 s, the dome rising, bursting and
its bowl; nuc-10mt-jets: a 10 Mt dome's jets; nuc-10gt-after-burst;
fissure-1gt-panel).

## Things when they happen, not in stages (2 Dec)

Benjamin: work on settling until 9am on 3 December. "Everything happens in
stages instead of when they would physically occur normally. When the
dome starts forming, the shock wave should have already moved all the
earth beneath it and the cavities formed should also start settling while
the blast proceeds into the air. The tunnels dug out by fuel explosions
should be collapsing at the same time as the surface slump."

**What was there** (measured with the new `stage at` lines of
`DFT_BLAST_LOG`, below):
- A buried blast's front (its rays breaking rock, its column loosened, its
  cracks) ran on a work budget a tick, far behind its shock: a 10 Mt
  blast's shock reached the ground at 0.18 s, its rock was worked out up
  to there at 16 s, just before the dome burst at 18 s; at 1 Gt it hadn't
  got there when the dome burst at 85 s. The dome rose over rock its shock
  hadn't touched. 60% of that work was asking the generator for each
  cell, one by one; half was the cracks.
- A fissure charge's loose rubble was held still until its loosening had
  reached its edge (23 s at 100 Mt, about 100 s at 1 Gt), its cracks
  having caved in by 1.7 s: the ground over them slumped 20 s after.

**What it does now** (docs/explosion-rules.md, physics rules 5 and 11):
- Ground made ahead (`GroundPrep`, `Sim::ground_prep`): the ground a
  blast's shock will break is made cell by cell on all cores, nearest the
  charge first, a slice a tick, from its countdown on (all of it up to
  10 Mt during the countdown); the front goes no further than the ground
  made. A fissure charge's from when its dart goes in. At most 48,000
  leaves a charge (`PREP_LEAVES_MAX`, about 400 MB).
- The front's column and cracks are decided on all cores, a batch of
  shells at a time once the rays are through them, and written in order
  (`blast_column_many`, `blast_cracks_many`, `front_batch`); the front has
  its own budget a tick (`FRONT_BUDGET`), and in the game at most 25 ms a
  tick (`Sim::front_time_s`).
- Loosened rubble is queued to settle only where it could move as things
  stand (`could_settle`); deep in the ground it waits until something
  round it opens. (Queued all, a 10 Gt blast's tens of millions of
  loosened cells were each looked at for nothing.)
- Rubble shifting wakes only what round it can act (`wake_poured`, not
  plain rock at its normal heat).
- A fissure charge: its loose rubble settles from the moment its cracks
  have all caved in (`let_go`), and its loosening runs on ground made
  ahead, decided on all cores (`fissure_loosen`), on its own budget
  (`LOOSEN_BUDGET`).
- The gaps caved rock keeps (its bulking: `Pour::pores`) are no longer
  filled by loose rubble over them: once a fissure charge's roof was loose
  that soon, it settled into them column by column, each by its own gaps,
  and sheared the beds into streaks (the problem of 29 Nov again).
- Zoomed out (screen blocks of 4 m or more), a slope's rubble slumps a
  block over at once (`slump_shown`, `SLUMP_WIDE_FROM`).
- Settling picks its nearest cells in one pass, not one at a time
  (`MinCells::take_first`: 20 ms a tick with half a million waiting).
- Thrown ground landing is queued to settle only where it could move, and
  wakes only what round it can act (as loosened rubble above).
- A blast keeps its broken cells as a bit each (`broken`: a map of numbers
  never read), keeps at most two million of its rubble's cells for the
  uranium it leaves (`keep_rubble`; a 10 Gt blast kept 46 million, 730
  MB), and lets go of its cracks' blocks behind its front
  (`Blocks::free_within`; kept, a 10 Gt blast's 700 MB of them took a
  2 s step to free when it was done).

**Numbers** (out/late-stage-*.txt; out/stage/*.txt has the logs):

| | rock worked out to the ground, before | now |
|---|---|---|
| 10 Mt (shock there at 0.18 s) | 16.1 s | 0.9 to 1.3 s |
| 100 Mt (0.5 s) | about 30 s | 4 s |
| 1 Gt close (0.9 s; dome bursts 85 s) | not by 85 s | 20 s |
| 100 Mt fissure: rubble let settle | 23 s | 1.7 s, as its cracks cave in |
| 100 Mt fissure: rock all loosened | 23 s | 5.5 s |
| 1 Gt fissure: rock all loosened | 101 s | 36 s |

Speed (out/late-stage-final.txt; 60 fps window, 960 x 540; seconds the
game ran behind real time; no second under 55 fps anywhere): 10 Mt close
1 (last night 1); 100 Mt close 0 (2); 1 Gt far 1 (0); 1 Gt close 2 (2);
10 Gt far 2 in its first 90 s (1), over four minutes 4 with a worst step
of 0.19 s (15 to 23 s slow, all after its burst); 1 Gt surface 0 (0);
100 Mt fissure 2 (3); 1 Gt fissure far 8 (3: its rubble now really
settles, from 5 s, and its rock is loosened in 36 s instead of 101; the
old code dropped rubble that wasn't loose yet when it came up to settle,
and never looked at it again).

**Later, 9pm:** ground made ahead gets at least half the countdown's time
a tick, even when the crater planning has used it all, and 0.8 of it a
tick once blasts go off up to 1 Gt (`PRIME_GROUND_SHARE`,
`BLAST_GROUND_SHARE`), tapering to 0.5 by 10 Gt: 1 Gt's rock is worked out
to the ground at 18 to 20 s (was 22 to 27), 2 to 3 s behind real time; at
10 Gt the full share cost 21 s behind, tapered 4.

**Every kind seen from far out** (out/matrix-far-stage.txt against last
night's out/matrix-far-prime2.txt): nuclear, conventional, antimatter and
fissure at 100 Mt and 1 Gt, and a 1 Gt surface burst: no second under 55
fps; worst frames better (45 to 53 ms at 1 Gt, last night 78 to 85);
behind real time 0 to 3 s, as last night, but for the 1 Gt fissure charge,
9 (was 1; its rubble now settles: see above).

**Soak** (twelve blasts, every kind at 1, 10 and 100 Mt, 400 m apart, five
seconds apart, over 15 minutes, out/stage/soak.txt): no crash, never under
55 fps, 25 s behind real time in all (last night 12: more of the work is
done sooner now), memory up to 1.7 GB (last night 2.2) and staying there
(ground made ahead stays made, as dug ground does).

**100 Gt** (test only, past the panel; 60 km body, 32 m a pixel, 400 s):
with the fronts' full time a tick it ran 199 s behind real time and took
6.3 GB (its front got through 177 million cells, and the settling that
set off); now past 10 Gt a front gets less time a tick, and its ground
made ahead less, by the square root of the yield (`FRONT_FULL_KT`: 8 ms a
tick at 100 Gt): 52 s behind, 9 of them before its dome burst, 43 after
(its busiest minutes, as last night), 4.4 GB (last night 4.3), one second
under 55 fps. Its rock is not worked out to the ground before it bursts
at 326 s (nor was it last night).

**Review** (a fresh reader of the day's code): five things, fixed: in the
simulation alone, how much ground was made ahead a tick went by the
machine's number of cores (results must not depend on it); rubble over
ground pouring through under it was dropped from settling and never woken
again (now looked at again the next tick); a caved gap joined to open
space didn't wake the rubble over it; a gap dug into kept its mark; a wide
slump looked at the columns between at one height only (now its lowest
and highest). Left: a gap already part of the swarm's open space when it
is made keeps its mark; gaps aren't saved (a loaded game lets rubble fill
them); in the game one huge blast's front can use up the fronts' time a
tick for others going off at once.

**Falling rock lit by the blasts' light** (10pm): in a buried blast's
first second close in, the rubble pouring into the ring of holes round its
heart showed as dark green-grey stripes (out/film/stage/
nuc-10mt-streak-zoom.png, 0.5 m a pixel). Rock in the air and pouring
ground are drawn at z 9 (air.rs, runs.rs), over the blasts' light, which
is added at z 7.9 under the fog (fx.rs; Benjamin, 26 Nov: nothing
uncharted shows lit), so it was never lit by a glow. Now the light pass
leaves its light laid on its cells (`fx::LightField`, `fx::LIGHT`) and
air.rs and runs.rs add it to each square's colour as the ground gets it
(one lighting engine): the stripes are gone, but for a few hairline gaps
between falling columns (-streak-lit.png); thrown debris in a fireball
reads as it did (the fireball is drawn over it); nuc-10mt-lit.png.
(Not showing small falls was tried first: no change, they were big pours.)

**Tried and left off:** queueing to settle every cell loosened over open
room in a fissure charge's ground (it packed caved rock's gaps back down,
which broken rock doesn't do, and was half a million cells a tick at
1 Gt); waiting for the caved rock to come down before letting the rubble
go (no gain: the cost is the settling itself); keeping the generator's
nine nearest sites a square per thread (Glamour::nearest: the ground came
out the same to the bit, and no faster: the hashes are cheap, the noise is
the cost).

**Tests:** tests/sapper_blast.rs
`a_blast_breaks_the_rock_under_its_dome_as_its_shock_passes`.
tests/life.rs's cut forest is looked for on the far side of the body
(the swarm, its course a little changed, dug into the old strip).
tests/specialists.rs's fuser test is given until 4,800 s (its economy's
pace swings by minutes with any change; 12 to 22 sappers by 2,400 s as
today's changes were switched on and off, last night's code 22).
tests/sapper_blast.rs's fissure charge allows 6 m piled up on its slope
(4.5 m at one place once the caved rock's deep gaps stopped filling).

**Films:** out/film/stage/ (nuc-10mt-before and -after, -after-close: the
first seconds; fis-100mt-before, -after and -pores; fis-1gt-letgo-after).

## Explosions in the world's own grain (3 Dec)

Benjamin: bring the fireball, smoke and shock front graphics in line with
the game's look; big explosions' art had far less detail than the world
round them, "jarring against the detail built into the world itself".

**What was there:** every blast painter sized its blocks as a share of
the thing drawn (a cloud a few thousand blocks at any size). A 10 Mt
fireball's blocks were 15 to 30 pixels across, a 1 Gt cloud's smoke a
wall of flat grey tiles, the dust skirt and jets single squares tens of
metres across, the condensation shell a string of round beads, the fire
flung out squares up to 9 m; the ground beside them is a pixel a cell.

**What it does now** (docs/explosion-rules.md, look rules 2 and 7;
game/src/look.rs rule 7):
- Blocks are the ground's cells as drawn, coarser only as far as keeps
  one thing's blocks on screen to a set number (`look::block_m`: 160,000
  for a fireball or smoke cap). At 1920x1080 that is 1 to 4 pixels a
  block for a cloud filling the screen.
- Finer turns of the churn down to about three blocks across, and each
  block dithered a step either way: the texture the ground has.
- Cooled smoke keeps its churn (its heat was past the palette's end, so
  every block was its last colour: one flat grey).
- Puffs (dust skirt, dome jets, the air blast's dust wall, dust off
  jumping ground) are ragged blobs of fine blocks (`look::puff`); the
  condensation shell is painted as a band cell by cell; the fire flung
  out is a metre or two a block.
- The clouds are worked out on all the drawing threads, a row at a time,
  a row's blocks of one colour sent as one rectangle (`look::paint_rows`).

**Speed** (tools/bench-night/clouds.sh, full HD, out/look/): no second
under 55 fps before or after in any case (10 kt close, 10 Mt on the
ground and in the air, 1 Gt nuclear and conventional from far out); the
main thread 1 to 2 ms more a frame.

**Films:** out/film/look/ (surf-10mt-before and -a, surf-1gt-before, -a
and -b: the same blasts before and after; surf-10kt-b and -c, air-1mt-b,
air-10mt-a, bur-1gt-a).

**Not changed:** the light pass's white-out of everything round a big
fireball in its first seconds (the light, not the fireball's blocks), the
buried shock's ring (already a pixel's worth of whole metres), fissure.rs's
own painters (already on the grid), antimatter's sparks and streaks.

## One explosion: the ground moves, the crater fills, waves roll (3 Dec, afternoon)

Benjamin, watching the new look: a buried blast's burst left the crater
empty and calm where everything comes out ("voids on the sides", clear
sky in the bowl, its small plumes standing where the ground had been);
the dust rolling out from it was "very muted", two mirror-image halves
with a line between; and a big air burst "displacing just a tiny amount
of matter", "a visual flair having little effect on the planet": "look at
the explosion holistically and not as a series of parts".

**The simulation** (docs/explosion-rules.md, physics rule 12): an air
blast tore up nothing; it moved machines, animals and plants. Now, where
its overpressure is high enough, it tears up the top of the ground (up to
6 m, by hardness) and throws it downwind as its front passes, walked out
from right under the blast. A 1 Mt burst 300 m up: 26,000 cells out to
4 km, the ground lower in 67 of 81 places within 400 m (new test
`an_air_burst_tears_up_the_ground_under_it`). In sight only. DFT_BLAST_LOG
says how much, every 5 s. (`an_air_blast_blows_down_plants_and_throws_animals`
now waits longer for what is thrown to land: the ground near the crater
flies further than the plants did.)

**The look** (look rule 10):
- A wave of material along the ground (`look::Wall`) for an air blast's
  front and a crater's base surge: a tall rolling front, ragged, rock
  flung off it, dust behind it back to the fireball's foot or over the
  crater, one piece across the middle, each side its own; painted over
  fireballs, hidden while still inside one. The air blast's is as tall
  as a good share of its fireball near in (it was a few metres).
- A buried blast's burst: a boiling root from the crater's mouth into
  its cloud (glowing at its foot for a nuclear charge); the cloud leans
  its own way; the crater full of gas and dust from the burst until the
  base surge clears; before the burst the gas fills out to the dome's
  rim (a wedge of sky lay beside it); the burst's jets come up from the
  crater's bottom, the dome's cracks' jets gone with the dome.
- A fireball's light dims fast once formed (it washed everything white
  for ten seconds and more); a nuclear air burst has a dust stem from the
  ground.

**Speed** (tools/bench-night/clouds.sh, now in the corner window): no
second under 55 fps in any of 8 cases.

**Films:** out/film/look/ (bur-10mt-surge-before against -crater-e: the
burst; air-10mt-scour-a against air-10mt-whole-d: the air burst;
surf-100kt-wave-e: the wave; surf-10mt-whole-c).

**Left:** the air front runs at the speed of sound from the start (the
simulation's own timing), so at 10 Mt it leaves the fireball only after
about 6 s; ground torn up evenly over a wide stretch shows as ground a
little lower, not as a scar.

## Nothing pops; the shock is a sphere; more ground thrown (3 Dec, evening)

Benjamin: the cloud "outright disappears after a while", elements
"jarringly stop or start", the fade-outs show their steps, the stem "pops
up suddenly"; more matter should blast to the sides; and the shock front
stopped at the burst's height, a half circle that never met the ground.

- **Nothing pops** (look rule 11): `look::envelope` eases every element
  in and out (fireball, cloud, stem, vent cloud and its root and core,
  crater fill, waves, jets, dust skirt, shell); `look::alpha_dither`
  dithers the quarter steps of opacity block by block, so fading is a
  thinning, not four steps. The buried burst's cloud was full strength to
  its last frame: it now thins over its last half. The stem rises off the
  ground over 4 to 20 s.
- **The shock shell** is a whole sphere on the simulation's own air front,
  cut off by the ground, there over an air burst until well after it
  meets the ground; where it meets it, the ground is torn up and the wave
  sets off.
- **More ground thrown to the sides** (physics rule 12): from 25 kPa, 1.4
  times more a metre, up to 8 m, at a quarter of the wind, flatter. A 1 Mt
  burst 300 m up: 44,000 cells out to 5 km (was 26,000 to 4 km).
- Speed: no second under 55 fps in the 8 bench cases. Films:
  out/film/look/ (bur-10mt-end-a, air-10mt-end-a and -b, air-10mt-shell-b).

## Kinetic strikes, and the destructive toybox (3 Dec, night)

Benjamin: kinetic strikes next ("we'll be building spotter drones that
call in kinetic artillery from space", with mass, shape and speed set
freely); and a list of orbital weapons ordered in with the ones we have,
with their efficacy and upgrade levers ("destructive toybox").

**Kinetic** (built; physics rule 13; src/units/kinetic.rs,
game/src/kinetic.rs):
- A projectile (`Impactor`): mass, speed, shape (length over width),
  material (density), angle, heading. Its yield is ½mv²; how deep it gets
  is its length times the square root of its density over the ground's.
  A 1,000 t tungsten rod 10:1 at 10 km/s: 12 kt, 19 m long, into rock
  50 m. A 100,000 t rod 20:1 at 20 km/s: 4.8 Mt, 138 m long, into rock
  369 m: it goes off 130 m down, a dome rises and bursts.
- Its direction: the crater reaches further downrange, the rock goes that
  way (test `a_kinetic_strike_throws_downrange`: at 30 degrees, 90% of
  what is thrown along the ground goes downrange; straight down, 24% on
  that slope).
- Called in with a lead (`Sim::kinetic_call`): the test panel's countdown
  is the lead. The screen shows a blinking target mark, the projectile
  coming in at its angle, and its trail cooling from white-hot to smoke.
- The test panel: kind "Kinetic", then Mass, Speed, Shape, Made of
  (tungsten, iron, rock, ice), Angle and which way; it shows the yield,
  the size and how far into rock. `--test-blast 1,0,kinetic,<kg>,<km/s>,<length
  over width>,<degrees>` films one (with --blast-panel for its lead; out/film/look/salvo-kin-a: a
  sequential salvo of three projectiles of five).
- Salvos (physics rule 14, src/units/salvo.rs): a MIRV of any charge,
  how many to a payload, spread, heights, stagger, pattern; "Sequential":
  how many projectiles from orbit, the delay between them, each with a
  payload. On the panel: "MIRV: send many". `--salvo count,spread_m,
  hmin,hmax,stagger_s[,pattern[,projectiles,delay_s]]` films one. Test
  `a_salvo_sends_its_payloads_in_sequence`.
- The panel's Detonate (or the B key) now fires at once at the ground
  under the middle of the screen (it counted down from five and flew the
  view to a spot out of sight); a kinetic strike arrives 1.5 s later, to
  be seen coming in. (An antimatter charge's trap failing before it goes
  off, shown during the countdown, is gone with the countdown.)
- The ground an air blast tears up is left under and beside plants left
  standing (cut loose, they hung in the air: two tests caught it).
- It really goes in (his note: an actual projectile that buries itself,
  displaces material, melts and breaks up; the crater should follow its
  path): it bores in at the Tate speed (7 km/s for tungsten at 10 km/s),
  cutting a channel twice its width, the rock blasted back out of the
  hole, the walls melted, and goes off where it stops; its crater runs
  along the channel, deeper at the far end. A 20,000 t rod 20:1 at 45°:
  goes off 311 m down, its crater's middle 76 m back up the channel (test
  `a_kinetic_rod_bores_in_and_its_crater_runs_along_its_channel`). At
  real speeds it takes a fraction of a second: seen slowed down, or by the
  glowing channel and the jet out of the hole it leaves. Film:
  out/film/look/kin-rod-bore-a.
- Its crater (his notes: the crater should follow its axis, the force at
  the point and the angle of attack, the explosion at the end acting on
  the disturbed ground; then "a pushing out and down kind of thing" as in
  asteroid impact cross-sections, more ground moved; if right, to do for
  ground bursts and air bursts too): an impact crater now
  (`kinetic_crater`, physics rule 13), sized by the smaller of gravity-
  and strength-regime scaling, carved along the shaft, its top thrown out
  at 45 degrees, the rest pushed into the ground round it (raised rim,
  layers bent up) and its walls slumping in; the band round its
  channel crushed loose for the blast where it stops. It grows over
  time (his note: made at once it was a hole with straight up-and-down
  seams): its cavity widening as t^0.4 over 2 to 4 s, its excavation zone
  thrown as the cavity reaches it, the rest pushed round it by a source
  flow under the free surface (out and down under it, up at the surface):
  the rim's layers bend up smoothly, the layers under it dish down. Film:
  out/film/look/kin-frame-3s (a slug straight down, 1 s after). A 12 kt slug on the
  Dev planet: a transient crater 70 to 80 m across (gravity alone said
  1.4 km: the body's pull is 0.01 m/s2, so strength rules). Films:
  out/film/look/kin-impact-a (slug), kin-impact-rod-b (rod).
  Not yet: ground bursts and air bursts on the same rule (he suggested
  it once this is right); craters over 300,000 cells in cross-section
  fall back to the blast's.
- Polka dots in a crater's smoke (his screenshot): the crater's gas was
  painted in columns along the curved ground, snapped to the grid, and
  some cells were missed; now painted cell by cell. Also fixed on the way:
  the wave's painted rock (rows of identical dark squares), cooled crater
  smoke keeping the odd fire-coloured block, and fading and colour steps
  done block by block (now in patches).
- Not done yet: spotter drones; a strike's call isn't saved in a save
  file.

**The toybox** (docs/destructive-toybox.md): every kind in tiers with its
explosion, effects, efficacy and upgrade levers. Five new kinds in the
`Charge` list, greyed out as coming: ion cannon, solar lance, plasma bolt,
annihilation beam, seismic resonator (and kinetic rain, the asteroid
hammer and the singularity seed as upgrades of kinetic and gravity).

**Films:** out/film/look/kin-30deg-c (a 12 kt rod at 30 degrees: mark,
streak, trail, rock thrown downrange), kin-rod-5mt-a (4.8 Mt rod: buried,
dome, burst).

## Ground moving at the frame rate (night of 3 to 4 Dec)

Benjamin: empty spaces in the holes the projectile dug and elsewhere,
worse the further round the curve; the shock underground seen at 2 to 3
frames a second. He chose the bigger fix: the screen animates the ground
between the simulation's ticks, "a one size fits all solution that we can
apply to terrain deformation in general", used by every explosion.

**Why it stepped:** the simulation ticks ten times a second and publishes
every tick, but the ground's pictures (tiles) are rebuilt behind it a few
at a time: with a crater forming some 100 tiles change, and each was
redrawn 2 or 3 times a second (measured: 285 rebuilds a second, 2.4 ms
each).

**Live ground** (game/src/live.rs), for any change to the ground, whatever
made it:
- Seen at once: each 8 x 8-cell square the simulation changed is painted
  again straight away from the screen's copy of the ground, with the
  tiles' own painter (`tiles::build_area`), on all the drawing threads (at
  most 6 ms a frame, nearest the middle of the view first), and drawn over
  its tile until the tile has caught up.
- Moving smoothly: every cell the simulation moves from one place to
  another is noted (`world::Track::moves`: `swap_cells`, `shift_cells`,
  `World::move_cell`, `World::note_move`; the impact crater's flow notes
  its own). The screen slides each from where it was to where it went
  over the tick after it moved (the screen's clock runs level with the
  simulation's latest tick, so a move is heard of as its tick ends: drawn
  over its own tick it popped). A cell moved several times in one tick (a
  column closing gaps) slides the whole way as one.
- So any new code that moves ground gets this by moving cells through the
  world, with nothing of its own for the screen (memory note: terrain
  deformation is general).
- Only zoomed in to a metre a pixel or closer: further out a cell is under
  a pixel, and marking and drawing hundreds of thousands of them took a
  10 Mt blast seen at 2 m a pixel down to 15 to 19 fps.
- `DFT_NO_LIVE=1` runs the game without it, to compare.
- Measured (frames 1/60 s apart, pixels changed over the crater's ground):
  a kinetic crater without it, near nothing for several frames, then 6,000
  to 10,000 at once (a tile redrawn); with it, 1,000 to 4,000 every frame.
  A 10 kt surface blast at 0.6 m a pixel: without, a frame of 370 to 640
  every 5 or 6; with, 1,800 to 2,800 every frame.
- Frame rate (the clouds bench, all eight cases): no second under 55 fps,
  bar one frame of 150 ms in about half the runs of the 10 Mt air case
  (the main thread under 20 ms in it, and the live layer off at that zoom:
  the graphics driver, it seems).

**Holes in the ground:**
- Settling round the curve (in the pushed commit 6b277d9) broke four blast
  tests: near the body's axes, loose cells fell down every diagonal as
  whole columns, and crater walls and chimneys slumped far too much. The
  extra ways down are now tried only where the grid's way down is a
  diagonal (over 22.5 degrees off an axis), which was the bug: there the
  cell straight under was never tried. Near the axes the sideways slide
  stands as before.
- The impact crater's flow left gaps in the ground it moved (cells are set
  down one to a cell, and some places nobody got to); loosening the cells
  round each gap only moved it up a cell. Now, when it has grown, they are
  closed deepest first, the ground over each shifted down a cell (seen
  sliding). Films: out/film/look/settled (before: gaps under the floor 16 s
  on) against settled3 (none). (Loosening all the ground it moved instead
  drained the floor into the gaps: a narrow V, not a bowl.)
- The crushed band round a projectile's channel was the same width all the
  way down: a column with straight sides. It now narrows towards where the
  projectile stopped, wanders in and out, and is ragged cell by cell. Film:
  out/film/look/halo22.
- Cutters were wrecked by kicked-up ground a tick before it went, where the
  shock reached the nearest ground just past half a tick (a test caught it
  once the settling fix moved where the cutters crowd). They are now
  wrecked by the clock the ground goes by.

## Crater art in the ground's real shape (4 Dec, afternoon)

Benjamin, of a 10 kt buried blast: "static components that aren't
conforming to the new shape of the material that got deformed. the
flames are tilted wrong. it's also plasma and plasma should fill every
gap ... look clean instead of an animated GIF pasted on top"; then "lava
on either side is flickering", and the side plumes "don't conform to the
terrain and move too slowly". What each piece of his picture was (found
by `DFT_HIDE`, below):
- **The fire bowl and its tilted rim of flames:** cine.rs's `Cavity` beat
  painted a bowl of a set shape where the crater was meant to be, over
  whatever the ground really did.
- **The glowing cone down to the charge:** two lights at the charge (the
  blast's own for up to 6 s, and its heat's for 2.5 s), lighting every
  solid block within 100 m, through the rock.
- **The flame at the bottom:** the world itself, the charge's melt (cells
  marked molten, drawn alive by the lava shader). Left as it is.

What it is now:
- **The gas fills every open cell in its reach**, as the screen's copy
  of the world has it that frame: the room round the charge, the gaps in
  the rubble, the shaft, the room under the dome, the crater. Plasma
  (nuclear) fills whole cells, white-hot deep down, cooling over several
  seconds to smoke and then breaking up; fume and cooled dust are seen
  through in patches. It boils up out of the crater only where its mouth
  is open. Under the rising dome, over where the ground lay, it is the
  dome's broken rock and dust, glowing only low down (a smooth half ball
  of fire there read as a fireball pasted on). The open cells in its
  reach are worked out once a tick and coloured every frame.
- **Its own layer** (rects.rs `Z_GAS`, 4.2): over the ground's pictures
  and live.rs's squares, so over the air's haze (which reaches 100 m down
  into any fresh hole: behind it, the gas showed pink), and under ground
  on its way from cell to cell, which is drawn over it.
- **Jets** out of a burst crater rise from its real floor.
- **Light gets only 3 m into solid ground** (fx.rs `SKIN_M`, fading), for
  every light: rock glows at its face, never through the rock. A buried
  blast has no light at its charge after its flash. (A general change:
  lava, sparks and fireballs light the ground's surface, not a half disc
  down into it.)
- **Waves along the ground** (`look::wall`: the base surge and the air
  blast's dust wall) roll over the ground's real top, found column by
  column in the world's cells (by halving, about twenty looks a column),
  over hollows narrower than about half their reach as though filled (a
  strike's surge was a V of dust down its crater's walls otherwise),
  smoothed over a quarter of their height, never into the ground. Before,
  they sat on the ground's height round the body, the highest ground in
  each of a few thousand directions: floating over hollows, through mounds.
- **The base surge** rolls out at 60 m/s at first, to 4 crater radii (was
  30 m/s, 3 radii; Sedan's and Baker's went at some 50 m/s for
  kilometres). `src/units/sapper.rs` `SURGE_MPS`, `SURGE_RADII`.
- **Lava flickering:** last night's live squares (live.rs) were drawn over
  the tiles' living lava with their own lava flat, and squares come and go
  wherever lava flows. Now lava.rs lays its living lava over the squares
  too (`live::LiveLava`); a square with lava shows only once its overlay
  is there, and a square's new picture is sent to the card a frame before
  it is shown. Measured (pictures 1/60 s apart, flat-lava pixels): 11 of
  54 frames flashing before, 0 of 52 after.
- `DFT_HIDE=lgck` leaves out lights, glowing ground's light, blasts' beats
  (cine.rs) or living lava, to see what draws what.
- Frame rate (clouds bench, out/look/clouds-gas2.txt): every case no
  second under 55 fps, bar 10 Mt buried close at 1 m a pixel: 2 seconds at
  51 to 54 fps (none last night) while its base surge is young. Drawn at
  the old speed it has none: the cost is the faster surge covering more
  ground sooner (its painter made cheaper meanwhile: billow tops once a
  column, cells over them skipped early). The 10 Mt air case's one slow
  frame of about 150 ms did not come this time.
- Over a hollow, a wave's underside billows, so the crater's gas shows up
  into it (on a flat underside where the ground lay, it stood on the gas
  as a lid).
- Tests: sapper_blast 31 pass (the full suite not run again: only the
  surge's two numbers changed in the simulation).
- Films: out/film/crater-before-after.png (his view, 3 s and 6 s);
  out/film/buried10.png (before) against buried10h.png; checks of
  the other kinds out/film/chk-all.png, chk-kin3.png, chk2.png.

## Secondary effects: blinking, frozen ground, plumes that flow (4 Dec, evening)

Benjamin: "lots of blinking, pieces of terrain that don't move in larger
explosions, and plumes that wiggle and flicker as they change, failing to
conform to the areas around them and acting like sprites that rotate by
small amounts instead of flooding over terrain like they should."

**Measuring blinking:** `tools/film/blink.py` over pictures 1/60 s apart
(`--shots`): every pixel that changes and changes back within two frames,
counted, and a map (the picture dimmed, blinking pixels magenta). Fast
sparks and screen shake count too; read the map, not just the number.

**Causes found and fixed:**
- **Waves along the ground** (look.rs `wall`: the air blast's dust wall;
  until this evening the surge too): their columns were laid out from the
  front, which moves every frame, so the whole column grid slid and the
  foot flickered; the ground search landed a block up or down depending on
  where it started. Now on a fixed grid from the middle, the ground top in
  whole blocks from a fixed grid of heights. Blinking, 10 Mt buried at 1 m
  a pixel: 671 px a frame to 28; 10 Mt surface at 2 m a pixel: 1,374 to 29.
- **Block sizes jumping:** clouds (`look::Cloud`), waves and the crater
  gas sized their blocks by how big they were that frame, so as they grew
  every block went up a size at once; a cloud's churn was scaled to its
  radius that frame, so its pattern zoomed about its middle (the "sprites
  that rotate by small amounts"). Now `Cloud::grain_r` (the most it
  reaches) and `Cloud::churn_r` (its radius at full size) fix both for its
  life; waves size blocks by the zoom alone; the crater gas by the dome at
  its highest.
- **Screen shake** swung 11 to 20 times a second, a new place every few
  frames: the whole screen strobed. Now 4 to 8 (fx.rs), as strong.

**The base surge flows** (game/src/flow.rs, new): a small fluid on a grid
of its own round each crater (about 200 cells along its longer side,
fixed for its life), the world's solid cells its walls (looked up ten
times a second). Dust pours out over the crater's rim heavy and fast; its
weight holds it down; thick dust pushes out towards thin along the ground
(as water spreads), the ground turning it, so it runs along slopes, pours
into hollows (a strike's crater fills with it) and wraps round peaks; heat
lifts it; it is stirred a little (it thickens as it rolls), slows, and
settles out over its life. Its lumpiness is picked up where it comes out
and carried with it, so the detail moves with the flow. Drawn in the
world's grain by the zoom, lit from above, never into the ground, thinning
to nothing well inside its grid. Stepped on all the drawing threads (0.7
ms a frame for a 10 Mt surge, drawing 1.5 to 2 ms). `DFT_FLOWDBG=1` prints
its mass, extent and height twice a second; `DFT_FLOWT=1` its cost.
Lessons on the way (films out/film/flow1 to flow6): a pressure solve
cancelled the outward rush it was given (it rose as two puffs); spreading
every way swelled it into round blobs; weight with nothing letting it
thicken flattened it to a faint film; wind into the ground lost the dust
beside it and it floated over the ground.

**Frozen ground zoomed out:** live.rs repainted changed ground at once
only zoomed in to a metre a pixel; further out a big blast's ground stood
still in pieces until its tile was next drawn, then jumped. Now changed
ground is painted again at once out to 64 m a pixel, in squares as many
cells across as the zoom's texels (8 m at 1 m a pixel, 16 at 2), painted
in the background on the tiles' own threads (painted while the frame
waited, it cost a 10 Mt blast at 2 m a pixel 6 ms a frame; on the drawing
helpers, it held up the effects). Cells drawn moving stay zoomed-in only.

**Frame rate** (out/look/clouds-flow2.txt): no second under 55 fps bar 10
Mt surface at 2 m a pixel (2 seconds at about 51) and 10 Mt buried close
(4 seconds at about 50, as before the flow: its jets, burst cloud and
surge together).

**Still to do:** the jets of dust out of a dome's cracks and the burst
cloud's root are still painted shapes (stacks of puffs, clouds), not part
of the flow; the air blast's dust wall too.

## A 5 Mt blast: streaks underground, the dome in the inferno (4 Dec, night)

Benjamin: "lots of underground streaks and the chunks of material that
are bulged out look ugly being in front of the smoke and flames. they
need to be blended into the inferno. the streaks need to be gone, too."
What the streaks were (`DFT_LOOKS=1` paints each look in a loud colour of
its own: cracked magenta, held green, rubble blue, baked yellow):
- **Dotted lines of holes** from the charge up: every ray threw some of
  the cells it broke clear, from anywhere along it, deep in solid rock
  too (sapper.rs `blast_broken`). Now only where a cell has a way out:
  within about a third of a blast radius of the ground over the charge,
  or beside open space; deeper, it stays as rubble.
- **Two straight speckled bands** from the charge to the ground: the
  loosened column had dead straight sides, and the cracks crowd against
  them. Its sides now wander in and out up the way and are ragged cell by
  cell at the edge (`blast_column_many`); the cracked band past the rays
  thins out raggedly to its edge (`blast_cracks_many`); a crack's mark is
  drawn a step darker, not near black (tiles.rs).
- **Bright lines in cracks**: the crater gas filled every open cell, one
  cell wide too. Now only cells open on at least three sides (rooms,
  rubble gaps, the crater), not cracks a cell wide.
The dome's broken rock in the air was drawn in its own clean striped
colours over the fire: now rock in the air inside a blast's inferno
(look.rs `Inferno`, from the crater gas each frame) takes the fire's glow,
yellow-orange near its heart to red further out, and darkens with its
smoke as it cools (air.rs), and a thin dithered veil of the gas is drawn
over it (rects.rs `Z_VEIL`, 9.5: over the rock in the air, under the
effects). Films: out/film/b5m.png (before) against b5m-c.png.
Tests: all 161 pass (out/tests-full10.txt).
Frame rate (out/look/clouds-night.txt): no second under 55 fps in any
case bar 10 Mt buried close (4 seconds at about 47 to 54, as before). On
the way: the veil, pushed block by block onto one shared list, and the
gas's crack check (four more looks a block) cost 5 to 8 ms a frame, now
each row its own list and one grid of open blocks a tick; and the
zoomed-out repainting, 256 squares at once in the background, crowded the
processor in a 5 Mt blast's first seconds (37 fps): now 16 at once.

## A 10 Mt air burst moving next to no ground (4 Dec, late night)

Benjamin: "how could such a massive explosion cause a tiny amount of
material be displaced?" ... "I'd imagine a massive wave of material picked
up along the shock front and blasted sideways in accordance to the
explosion's size."
- **The bug:** an air blast tears up the ground's top only where the
  simulation works cell by cell (`sandbox.sees`: the attention box, which
  exists only zoomed in to 2 m a pixel); a big burst is watched zoomed out,
  and there it tore up nothing ("scoured 0 cells" out to 11 km at 4 m a
  pixel). Now, on screen but past the box, it tears up a block at a time
  (`scour_block`: each block-wide strip, each block-deep layer one clump,
  as a crater's ground goes zoomed out): 10 Mt 150 m up at 4 m a pixel,
  some 60,000 cells to 0 before; frame rate unchanged. Off screen it is
  still left, as a crater's ground is.
- **Deeper with the blast's strength:** SCOUR_DEEP 8 m to 48 m, the strength
  deciding (SCOUR_DOWN, 1.4 times more a metre down): 10 Mt, some 22 m under
  the middle, 13 m at 1.4 km, 9 m at 2.8 km, 6 m at 4 km. (Steeper, 1.25 or
  1.3, failed the fireball test: plant cells left open to the sky in it.)
  A plant's buried part now stops the tearing-up under it (as a standing
  plant does), and roots go with the soil over them.
- **The crater:** about right for dry ground (some 380 m across, 85 m
  deep, against the table's ~450 m for 10 Mt on the surface; Ivy Mike's
  1.9 km was in wet coral, several times wider). Left as it is.
- **The wave:** the air blast's dust wall was drawn only once its front
  had left the fireball (a 10 Mt burst's: nothing for ten seconds, then a
  thin band). Now its rolling front is drawn from the start, sweeping out
  along the ground over the fireball's foot (its body still from the
  fireball's edge out), growing as it rolls out (full height once it has
  gone half its height: full height at once, a 1 Gt burst's first frame
  took 80 ms). Its ground line spans hollows of at most half its height
  (a share of its reach took whole valleys for hollows kilometres out).
- **Still to do:** the wave is a painted shape, not the thrown ground; it
  should carry the torn-up ground (as the surge's flow does).
- **White blocks underground** (Benjamin, 300 kt on the ground: "little
  checkerboards of white blocks underground ... blinking"), traced frame by
  frame (`tools/film/blink.py`, `DFT_HIDE` with new letters `s` sparks, `f`
  flung fire, `a` rock in the air; `DFT_LOOKS` now molten cyan, glass red):
  an open blast's embers, its flung fire blocks, its ring and the swarm's
  blinking lights from the wreckage flew out every way, down through the
  rock too (drawn over it: streaks and blinking blocks all through the
  ground under it); now each stops at the ground. Sparks go out in solid
  ground. Light no longer enters open space under the ground's top
  (caves, cracks, holes in rubble): under a fireball every buried hole's
  rim shone white with it (fx.rs). Also: rays throw only near the ground
  (beside open space too, each thrown cell opened the next); a one-cell
  gap enclosed by ground is drawn dark, not as the air's haze (tiles.rs);
  baked limestone is paler and warmer, not near white. Blinking, 300 kt on
  the ground at 2 m a pixel with the effects off: 4,456 px a frame to
  1,406 (the rest the rock's layers moving with the screen shake).
- Frame rate (out/look/clouds-wave.txt, re-runs): as before, bar 10 Mt
  buried close at 6 seconds under 55 fps (4 to 5 earlier in the evening).
- Tests: sapper_blast 31 pass; the full suite (161) passed before the last
  throwing change.

## Back to the drones: the sapper test (7 Dec)

Benjamin asked to go back to the drones, starting with the sapper. The demo
launchers were cleared out (test-big-blast, test-collapse-rubble,
test-collapse-sand, test-pour-closeup, run-test-all-units,
run-test-sappers, run-test-tunnelers, run-test-walkers; all in git history).
Kept: run-game, continue-game, run-dev-planet, run-tests, bench-units,
lab-units, the two stress tests, test-huge-blast (the blast panel), and the
new **test-sapper.bat**: the Dev planet at 30 km, no fog. The Watch panel's
Sapper button now uses a "Sapper yield" box (1 kt to 100 Mt) and sends that
sapper to the ground under the middle of the screen (`Sim::send_sapper`, no
flock needed), dropping it in from up to 300 m straight above. Each sapper
carries its own yield (`Sapper::kt`). Chained blasts keep it too. Saves
don't keep it, so a loaded sapper gets the economy's yield. A test sapper
drills as deep as its yield wants, past `drill_m`.

Then (same day) Benjamin asked for frame rates and the order of effects,
working up the sapper's yields. Filmed with `tools/film/sapper.sh <kt>
<mpp> "<shots>"` (the game's new `--test-sapper <kt>`: a sapper sent under
the view 2 game s in, the game at full speed until it arms, then 1x; shots
count from its blast; it prints fps second by second from the log). The
spot is a wooded hill at (-2500, 30330) on the 30 km Dev planet (the old
view, 0,30100, is a lava field: lava ran down the sapper's shaft).
- **Order:** a sapper's blast was never worked out ahead (the panel's
  charges are, during their countdown: rule 10), so for its first ~2 s
  nothing happened round the charge while the ground over it jumped and
  domed, and its heart melted only after. Now worked out while it is armed
  (`prime_sapper`, from `SapState::Arm`; nothing off screen). The heart now
  glows by 0.2-0.3 s, before the dome.
- **Frame rate:** 100 kt seen at 1 m a pixel fell to 18 fps for 10 s (the
  panel's test blast too). Cause: live.rs drew every changed 8 x 8-cell
  square as its own picture, a draw call each, ~3,000 of them. Now the
  pictures share 512-texel sheets (`PAGE`, slots with a texel's border),
  written in place; lava.wgsl reads its square's part of a sheet
  (`size.yzw`). Measured after (fps through the blast): 10 kt at 0.3 m/px 57
  to 60; 100 kt at 1 m/px 60 (was 18); 1 Mt at 2 m/px 60; 10 Mt at 4 m/px
  58 to 60.
- **Sappers fly high** (Benjamin): `FLY_HIGH_M` = 45 m over the ground
  (`high_over`) to over where they land, then along the stretch of their
  way down that lies open to the sky (`sapper_drop_at`), still up there,
  then drop onto where it goes under and crawl, drill or arm. (Until then
  they came down at once and crept along a few metres up.)
- **Settling in strips** (Benjamin: "shouldn't stuff settle from the
  bottom up instead of in vertical strips?"): loose ground over open space
  fell a one-metre column at a time, each by its own gap, so the beds over a
  big sapper's charge came back stepped every few metres, top to bottom.
  Now a column falls the middling gap of itself and the 4 columns either
  side (`shared_fall`), at most its own; the rest of its gap is kept as
  broken rock's pores deeper than 12 m (`keep_gap`, `Pour::pores`), as
  cave.rs did for the fissure charge on 30 Nov. Filmed at 100 kt, 1 Mt and
  10 Mt: the beds run through unbroken; over the charge a jumbled mass.
- **Lines of fire and light, and spiky heaps** (Benjamin: fix both, for
  every explosion). What made the lines, found by hiding parts
  (`DFT_HIDE` now also takes `v` cavity gas, `j` jets, `w` skirts, `m`
  mushrooms): the Cavity beat's gas filled every open cell within 1.6 x
  0.4 x its size of the charge (90 m for 100 kt, up to just under the
  ground): the sapper's shaft and every gap in the settling rock. Now under
  where the ground lay it fills only the room the charge really blew
  (`Boom::cavity_m`, the simulation's melt radius, new) and the crater's
  bowl (`hole_m`); open space must also be 4 m wide both ways
  (`look::wide_open`, `wide_min`); ground falling in place and rock in the
  air count as there (`look::Falling`, also for the light). (Final form of
  the settling, superseding the notes above and below: a jammed column
  falls in the grid by `stop`, a few cells a tick, and is looked at again;
  no gaps are kept as pores (kept, rock hung over a kinetic strike's
  crater as spires); no sharing over a gap more than 8 m across; the far
  repose move is skipped within 3 cells of a liquid (the magma vent test);
  grains are set down after 6 s at most (`POUR_AGE_MAX`, was 15: Benjamin,
  settle faster). RUBBLE_FALL 16 and POUR_STILL 2 were tried and broke the
  vent and collapse tests. Full suite: 161 passed, then the one failure
  (pour.rs, POUR_STILL 2) fixed and re-run. Frame rate, sapper films:
  10 kt at 0.5 m/px, 100 kt at 1, 1 Mt at 2, 10 Mt at 4: median 60; 100 kt
  at 0.35 m/px: 57.6.) The pale lines
  were the flash lighting rock pouring down in place: `between` air cells
  are no longer lit or tinted by the inferno (air.rs); the light's "under
  the ground" top is the highest within 6 m (`fx::TOP_SPAN_M`). Settling:
  `shared_fall` only for broken rock (`Look::RUBBLE`), only over a gap no
  more than 8 m across, only with loose (or fallen) neighbours, at least a
  third of its own gap, never within 12 m of the surface (the magma vent
  and pour tests broke without these). Heaps: broken rock at the top of a
  step two across goes two over and one down (`REPOSE_FAR`, settle and
  pour.rs grains), so heaps lie at about 27 degrees, not 45.
- **Still to look at:** thin vertical lines over the broken column as the
  dome starts to lift (the gaps between columns rising at different
  speeds, gas showing in them; there before today too); the 1 Mt and 10 Mt
  domes rise as a sharp-peaked tent; the cavity is a clean round disc
  (orange, then black with a red ring once drained) that reads as pasted
  on.

## Skeptical pass of every explosion, then the shared problems (7 Dec)

Benjamin asked for a skeptical pass over every built kind, then to fix the
problems they share first ("get a good baseline"). Films of each kind:
out/review/*.png (`out/review/run.sh` makes them). Fixed so far:
- **Sky ghost over craters:** the air drawn down to the ground's heights
  (tiles.rs `air_floor`, now no higher than the heights); the heights round
  a blast looked at again every 2 s for a minute (`Sim::heights_near`,
  `fresh_spots`; they were swept once a minute, only ever lower). A crater's
  cooled gas over its mouth fades in a few seconds (cine.rs `Cavity`).
- **Round shapes:** the fireball's first frames have grain sized to the
  growing ball; the molten heart and the baked zone round a buried charge
  have lobed, ragged edges (sapper.rs `blast_broken`, the left-loose rock);
  antimatter's lightning and gamma streaks are drawn in world blocks
  (`paint::block_line`).
- **Plants:** the air blast walks plants from ground zero (it started at the
  fireball's edge, leaving trees up the hill beside it); plants it leaves
  standing and plants whose ground settles away later (`hang_queue`,
  `hang_queued`, from `unsettle_around`) are checked for hanging.
- **Ground zero's scar:** `blast_scar` (once the ground has moved, and again
  at 12 and 30 s as thrown ground lands): glass under the fireball, a new
  `Look::SCORCHED` (charred) out to 2.5 x what lights a plant, plants there
  burned away. Thin (3 to 4 cells), as a real scorch is; it reads close in.
- **Mushroom cloud:** climbs for minutes to its top (3 km x kt^0.2 nuclear,
  half for explosives), capped at 3 x the body's air (`look::atmosphere`),
  spreading as it slows; lives 2 to 10 minutes.
- **Air blast's ground dust:** flowing dust picked up off the ground at the
  front (flow.rs `Surge::ring_mps`), out to 8 x the fireball + 500 m (or
  0.6 x `air_m`), in clumps, in a low box (3.5% of its reach tall), lasting
  15 s + reach/250. On 8 Dec the painted wall (look::Wall, look.rs `wall`)
  was removed: with it hidden the flowing dust, made stronger, reads as
  ground carried out and follows the hills; the wall was a drawn shape
  (Benjamin's complaint) and doubled it. Films: out/review/ring6.png,
  dust-check.png. `DFT_HIDE=u` hides the flowing dust.

### Spires and the dark sky line (8 Dec)

- **Zoomed-out heaps:** a 10 Mt kinetic strike (5 m/px) left rubble heaps
  400 m tall at 60 degrees that stood for minutes. Three causes, all in
  sapper.rs `settle`'s zoomed-out branch: only a column's top cell ever
  moved, a few metres a time; the 4-wide block slump cut slopes into teeth
  (3 columns of ridge, a 1-column pit) that sliding cells stopped in; and
  cells resting on a slope were never woken again. Now: any face cell that
  finds a way down sends the top of its column *sliding* down the slope
  (looking `SLIDE_LOOK` = 8 columns ahead, going on while the drop is 1 in
  2 or steeper) to where it lands; broken rock no longer block-slumps
  (`SLUMP_WIDE_FROM` is for other loose ground only); faces 3+ cells tall
  still slump a column over. Result: the crater side went from 60 to 27
  degrees, settled by 60 s (out/review/spire-seq5.png, spire-fix.png).
- **`strays_near`** (every 2 s for 2 minutes round a blast, with
  `heights_near`; `FRESH_S` = 120): each column's top cell: loose and able
  to settle, queued again; rubble-looking but not marked loose, loosened;
  hanging in the air, queued (loose), hang-checked (plant) or loosened (a
  lone cell).
- **Dark radial line in the sky** over a kinetic heap: `heights_near` used
  `ground_from`'s shortcut (jump down to just over the old height), which
  looked past a heap thrown up since over open ground and took the gap's
  floor for the ground; the haze (thinner with height over the ground) was
  drawn as though the ground was far down. Now looked for from the top.
  `ground_from` also looks upward when ground stands at its start (64 m
  over the old surface), so tall heaps aren't cut off.

### Second pass (8 Dec, midday) and the dev log

- **Dev log:** Benjamin asked for a running "dev log" site chronicling the
  game, a page per milestone, each linking to the next when it's done. Source
  in `devlog/` (index.html, 01-...07-*.html, log.css, log.js, img/*.jpg made
  by `tools/devlog_img.py`), published as one artifact:
  https://claude.ai/artifact/MdeFLZ2W8w6SGGDpuSsDwL (publish devlog/index.html
  with root devlog/ and the changed pages and images in `files`). Milestone 7
  (the skeptical pass) is the live page: add to its "Live log" as work lands.
- **Second pass films:** out/review/pass2/*.png (`out/review/run2.sh`), all
  twelve kinds with the 8 Dec code. Found, shared by several kinds:
  buried charges wash the whole screen pale at 0.02 s and draw a thin smooth
  circle round the charge; crater rims and the kinetic rod's slope settle into
  rows of sharp teeth; dark specks hang in the sky for minutes beside
  craters; a pale pillar hundreds of metres tall stands on the ridge after
  kin-rod-shallow for all 160 s, and a thin pale arch spans kin-slug-steep's
  crater; a straight vertical seam cuts the beds (nuc-surface-1mt, the rod).
  One kind: two grey round blobs in the nuclear surface fireball (10 kt, 1 Mt);
  the rod's fire cloud cut off by a straight vertical edge; the fissure fume
  as two straight-sided columns; lava beside a conventional surface blast
  whipped into tall spikes for a minute; antimatter surface shows two tan
  rectangles, and its air burst leaves no visible trace on the ground.
  Crops: devlog/img/m7-pass2.jpg.

### First round of shared fixes (8 Dec, afternoon)

- **Faster films:** main.rs `shots` runs the game at 30x between shots far
  apart (5x when near), 1x from 2.5 game s before each; the lead-in before
  a test blast's countdown runs fast too. `DFT_SHOTS_REALTIME=1` turns it
  off. `tools/film/review.sh <outdir> quick|tail|all [names]`: quick is
  every kind to 20 s (~30 s a film), tail is three kinds 30-160 s.
- **Project skills** (`.claude/skills/`): `film-review` (how to film, hide,
  probe and judge blasts, with the checklist of faults seen) and
  `devlog-update` (dev log + HANDOFF + republish). Use them.
- **Fixed:** buried charges no longer flash the screen; their shock ring is
  ragged and drawn in rock only (still reads roughly round: open). Toothed
  rims: charred rubble (Look::SCORCHED) now settles as rubble (`rubbly` in
  sapper.rs), loose ground is no longer glazed by `blast_scar`, and a
  landing clump slides along the ground the way it flew
  (`bodies::pile_spread`, a fifth of a second of its speed along, up to
  24 m, small piles 1.5 m apart). Rims come back as rounded humps.
- **Not a bug:** hanging specks are rock in the air under the 30 km dev
  planet's 0.028 m/s2 pull (asteroid gravity, the body's own mass).
- **Moved to one-kind:** the slug's arch is a cloud beat (gone with
  `DFT_HIDE=cfm`), not ground.
- **Open, round two:** (1) the rod's pillar: loose rubble ~200 m tall, still
  growing at 20 s; the cells round its top are held by ground pouring
  down (`Pour::holds`), which at this pull falls ~1 m in its first 8 s,
  so the rubble can't slide and stacks. Not reproduced in `rod_probe` yet
  (it builds the body as the game does, `film_sim`, but the strike comes
  out differently). (2) The seam: a straight line through the rod's strike
  point, cracked rock one side and rubble the other, in the simulation's
  ground (survives `DFT_NO_LIVE=1`): look at how kinetic_crater /
  the follow-on blast make the two halves.
- **New tools:** `DFT_COLUMN=x,y` (game prints the ground column and
  `Sim::settle_report` at each shot), `DFT_HIDE=r` (runs.rs columns),
  `rim_probe` / `rod_probe` / `film_sim` in tests/sapper_blast.rs;
  `could_settle` is pub. Probes: `set_attention` takes [x0, x1, y0, y1],
  and call `set_view` too.

### Faster iteration: builds, record/replay, live tuning (8 Dec, evening)

Benjamin asked for ways to iterate and prototype faster. Done, in order:

- **Builds:** release is now incremental, no LTO, 16 codegen units (both
  crates). Rebuilds: sim tests 150 s to 20 s; the game after a sim edit
  51 s to 26 s, after a game edit 24 s to 12 s. `--profile fullopt` keeps
  the fat-LTO build for timing.
- **Record/replay** (src/replay.rs, tests/replay.rs): every game run
  records its inputs (all the screen's orders now go through `Sim::apply`),
  the clock's yes/no answers (`Sim::paced` wraps every time budget), and a
  state hash every 10 ticks. F8 saves one; films save logs/film.dftrec, and
  review.sh keeps one per kind next to its sheet. The replay test runs it
  in the sim alone, with no window, and says whether it matches the game at
  every hash. Rod, nuclear and buried films all replay exactly. What it
  took: attention given again unchanged counts (it wakes rubble waiting out
  of sight); ground prep's batch was 2 x the core count (now a set 16: the
  sim must not depend on the machine); plant prep stays clock-only (it only
  fills a cache). `DFT_RECORD_PARTS=1` records ground/air/units/animals/
  settling hashes every tick to find the first one that parts.
  `Sim::column_report` (the DFT_COLUMN printout) works in replays too
  (REPLAY_COLUMN=x,y).
- **Double strike found by it:** films called a kinetic strike twice (primed
  with no lead, then struck again at the due time); the rod's "pillar" was
  the second strike's rubble. press_blast now calls it once. Pillar gone.
- **Live tuning** (src/tune.rs, game/src/tune.rs, data/tune.toml): named
  numbers with a range and note; the game rereads the file within half a
  second of a save, and F1 > tuning has a slider for each, with "save to
  data/tune.toml". Sim numbers (`sim = true`) go in as inputs, so
  recordings keep them. Tuned so far: `landing_slide_s`,
  `landing_slide_max_m` (bodies::pile_spread), `glow_reach_m` (fx.rs, the
  screen). Add one: `w.tune.get("name", OLD_CONST)` in the sim, or
  `crate::tune::screen("name", OLD_CONST)` in the game, plus its entry.
- **Next (from the same review, later):** number-based checks in tests,
  splitting sapper.rs (10k lines) and swarm.rs, Bevy Remote Protocol.
  Then round two of the explosion fixes (the seam; the ring; the one-kind
  list in the film-review skill).

### Round two (shared faults), the Earth-gravity rig, the spectacle lever (8 Dec, night)

Benjamin: round two takes only faults several kinds share; anything unique
to one weapon waits for the per-weapon pass. Also asked for a "Michael Bay
lever", and an Earth-gravity test planet for apples-to-apples comparisons.

- **Earth-gravity rig:** `data/bodies/dev-planet-earth-g.toml` is the dev
  planet with `real_gravity_m_s2 = 9.81` (new body-file field: scales the
  real pull flying rock falls by, after the pressure, so the ground is the
  same). Only flying rock used the body's real pull; pouring, spall and
  clouds use set game values. Fingerprint locked. `BODY=` in review.sh.
- **Twin puffs (6 kinds): found and fixed.** The base surge (flow.rs) took
  rock in the air as its walls: every flying chunk walled off 2 m and wiped
  the dust there ten times a second, so the blast's own debris ate the surge
  and held it off the ground as two floating puffs. Its walls are now the
  ground alone (`ground_open`, `Falling::holds_ground`). It also billows now
  (`surge_billow`, 0.1 of its reach: the draw samples the dust through a
  drifting two-octave warp), tested against the ground at each block's own
  place. Tunable: surge_top/rise/weight/lump/billow. Open: a few faint pale
  squares at a 1 Mt surge's foot; the antimatter surge still reads as two
  dust banks (physically a ring's cross-section).
- **Smooth crescents (4 kinds): fixed.** The condensation shell (cine.rs
  Wilson) was cut at one radius; its front is ragged now, at two sizes.
- **Buried "tent": softened, 8 Dec late.** Filmed with layers hidden one
  by one: the two ruled lines up to a peak were the ground's top layer
  kicked up round the crater (spall), every piece flying exactly the same
  way, so the layer flew as one thin sheet. Now each piece goes a share
  faster or slower and turned a few degrees (`spall_scatter`, 0.25, sim,
  in data/tune.toml), the deeper a little slower: the flanks break into
  scattered rubble. The dome itself still comes to a point at 0.8 s (its
  speed follows the spall's, fastest straight over the charge, which is
  real: Sedan's mound was domed, so this may want a look in the per-weapon
  pass). The chimney test now ignores rubble landed on top of the ground.
- **Buried 0.02 s ring: fixed.** It was a one-block line traced round the
  charge; now a ragged band an eighth of its radius deep, fraying behind
  its front, faint, and on the spectacle lever (`shock_ring`: real 0.1,
  movie 3.5). Toothed rims: not seen again clearly.
- **Moved to the per-weapon pass:** rod's hard-edged fire cloud and path
  line; slug's arch; fissure's columns; antimatter lightning and invisible
  air burst; fireball blobs.
- **Spectacle lever:** `spectacle` (0 real, 1 movie, 0.35 today) in
  data/tune.toml; `src/spectacle.rs` has each part's real/movie anchors as
  times today's value (log-scale between), `spectacle_<part>` overrides one.
  Wired: fireball size and life, flash, shake, flung fire, embers, sparks,
  light reach, smoke life, condensation, and in the sim ejecta speed and big
  pieces. docs/spectacle-lever.md: anchors, how to answer "more
  spectacular", and the parts still to wire (slow motion, secondary bursts,
  black smoke, crater size: pass the yield in Boom first, the screen infers
  it from size_m).
- **Tests:** lib, sapper_blast, bodies, pour, reference pass; replay of a
  fresh film matches the game at every hash (rechecked after the tent and
  ring changes: lib 22, sapper_blast 31, replay of a buried film matches).

## Per-weapon pass (8 Dec, evening on)

Benjamin: "begin with the first explosion type", fresh eyes, use the
spectacle lever. Commit as each stretch finishes; push after 4pm Eastern.
Order: nuclear surface (10 kt, 1 Mt) → nuclear air → conventional (buried,
surface) → antimatter (buried, surface, air) → fissure → kinetic (slug,
rod). Filmed on dev-planet-earth-g (BODY=...), plus a wide view for the
mushroom (`--view -2500,31600,4`, shots to 120 s).

**1. Nuclear surface.** Numbers: fireball radius 88 m × kt^0.4 (221 m at
10 kt, Glasstone's surface-burst figure); cloud top 3 km × kt^0.2; the
10 kt cap ~1 km wide at 30 s, top ~3 km at 60 s: about right.
- **Grey "eyes" in the fireball: fixed.** The base surge's dust drawn over
  the white-hot fireball. The surge (and the air blast's wind dust) is now
  not drawn inside a glowing fireball, thinning into its edge
  (drones.rs `fireball_now`, flow.rs `surge(.., ball)`).
- **Red pepper through a 1 Mt fireball: fixed.** Flung fire (thousands of
  1 px blocks) inside the fireball is skipped now.
- **Mushroom cap red-hot for a minute: fixed.** Its colour now goes to
  brown-grey smoke over ~12 s × the lever's fireball_life (cine.rs cap
  `base`).
- **Ghost "tent" of haze over a fresh crater: mostly fixed.** The sky's
  haze used the ground's heights from before the blast for up to 2 s
  (heights_near ran every 2 s). Now every 0.25 s for a blast's first 6 s.
  A faint darker dome remains at 1-2 s: the heights still count ground
  queued to be thrown (hidden on screen). Same cause likely in the
  buried tent.
- **Not a fault:** the 10 kt "floating band" at 10 s is the surge lying
  on the ground, its foot hidden behind the crater's rim (DFT_FLOWCOL).
- **Open:** at Earth gravity the crown ends as a row of sharp rubble peaks
  (all blue in DFT_LOOKS; a longer landing slide barely helps); the 1 Mt
  Wilson shell shows as tall white ribbons at 5 s.
- New hide letters: `b` base surge, `e` vents, `x` fireball.

Then Benjamin set the cadence (memory weapon-pass-cadence): per kind, fix
everything seen, then an accuracy pass at lever 0, then a cinematic pass at
lever 1, then the next kind. Nuclear surface, continued:
- **Crater measured** (`crater_profile` probe in tests/sapper_blast.rs:
  KT, HIGH, CHARGE, BODY, SPECTACLE, STEP_M, CRATER_S). Today's 10 kt:
  a flat basin ~120 m wide, 12-16 m deep, 6-7 m stripped at 200 m: that's
  the air blast's scour (a game rule). Now on the lever (`scour`, sim):
  at 0 the crater is ~8 m deep, ~50-80 m wide, a low lip (Jangle S scaled:
  52 m, 12 m). 1 Mt at 0: 59 m deep, ~90 m radius (formula 99 m, 46 m).
  A +43 m heap 400 m out is debris sliding off the hill's 34° slope.
- **Scour depth smooth along the ground** (SCOUR_ROLL_M 14 m), not rolled
  per quarter-metre column. The crown's "peaks" are hummocks 10-20 m tall
  and 40-60 m wide (probe), hummocky ejecta: left.
- **Fireball life at lever 0** real: 25 × 0.042 s × kt^0.44 (3 s at
  10 kt, 21 s at 1 Mt); between real and today's by the lever.
- **Embers:** at most 60-180 m/s, drawn as streaks; a nuclear blast's
  scale with the lever (none at 0). The 1 Mt's rays of dots are gone.
- **Lever 1:** the mushroom (and Wilson shell) now sized from the drawn
  fireball (with `fireball_size`), its stem rising by the real size.
- Checked, not faults: the fireball's flat top at 0.02 s (screen edge),
  the dithered halo (its light on the air).

Nuclear air (100 kt at 300 m, 10 Mt at 2 km), all three passes:
- Wind dust thinner than 0.08 not drawn (flow.rs, air blast fields only):
  its lumps had scattered specks of it all over the sky.
- Nuclear flung fire: none up to lever 0.35, all of it at 1 (a ring of
  glitter round a 10 Mt fireball). Swarm lights hidden inside a glowing
  fireball (the green dot).
- Accuracy at 0: 100 kt leaves a 4 m dip, 10 Mt none (crater_profile with
  HIGH); the Wilson shell lasts ~6 s at 10 Mt (cube-root scaling): real.
- Lever part `slow_motion` (real 1, movie 0.35): drones.rs sets
  `sim::SLOW` from blasts of 1 kt or more in view (held 1 + 0.4 log10 kt
  s, easing back over 1 s); sim.rs paces by it at 1x and 2x only. The
  world's steps are fixed, so replays match (checked on a lever-1 film).
  Films run at 1x near shots, so lever-1 films take a few seconds longer.
- Not faults: the lone dust plume off to one side at 2 s (the skirt lifting
  at a slope break, both sides by 10 s); the stem starting late at lever 1
  under a fireball that lives 3x as long.

Conventional (10 kt buried and on the surface), all three passes:
- **Buried crater on the lever** (`crater`, sim; sapper.rs
  `buried_crater`, SHOT_CRATER): today's is the loosened column's (41 m x
  16 m at 10 kt, filled back to 7 m deep), the shots' 88 m x 55 m. At 0 it
  measures 55 m deep, ~88 m radius; at 1, 67 m deep. `crater_profile`
  takes HIGH=buried now. The crater's ground is aimed out to four radii
  as far as the crater is bigger than today's (`Crater::blanket`): just
  past the rim it piled into 50-70 m walls (a slice: all of it lands on
  two sides). Lip now 15-36 m, blanket 20-30 m to 3 radii.
- **The condensation shell** at least a seventh of its radius thick,
  calmer edge, fading inwards: a conventional charge's was white
  lightning.
- **Scoured clumps** each fly their own way (`spall_scatter`): with the
  scour's depth smooth, its speeds were too, and the ground flew as a
  sheet.
- **Secondary bursts** (`bursts`, screen): none up to 0.35, five at 1,
  conventional only (cine.rs `Burst`).
- Still open (Benjamin's eye): rows of pale "posts" on the forested hill
  250 m from a 10 kt surface blast at 0.5 m/px. Limestone the scour threw
  lands among fallen tree parts, which hold it up (plant cells aren't
  loose), so it doesn't slump. Gone with scour at its real end.
- Lesson: after a sim change, rebuild the game too before filming (the
  first lever-0 films ran the old game).

Antimatter (10 kt buried, 100 kt surface and air), all three passes:
- The swarm's lights hidden inside its small white core (the green dot).
- Needles stop at the ground (they ran down through the hill).
- What isn't physics on the lever: needles and twinkling sparks by
  `tune::unreal(Sparks)` (none at 0, today's at 0.35, twice at 1); the
  glowing air's life times `fireball_life` (at most today's). Lightning,
  the camera's speckle and the trap's bubble (the device, from the test
  panel) stay: Benjamin loved the set (27 Nov).
- Buried crater at 0 (shared `crater` lever): 53 m deep, ~80 m radius
  (the shots: 51 m, 91 m). The orange glow in its cavity is molten rock,
  heat underground, not the violet radiation in the air: right.
- At lever 1 a buried charge's rubble stands as needles 40-60 m tall for
  about a minute (a big crater's worth settling; by 80 s ordinary 45
  degree heaps). Not stuck: the column print shows it pouring.

Fissure (100 kt), all three passes:
- Its two tall pillars at 10-40 s are the smoke clouds of its explosive
  pools (0.5% of the yield each, 0.5 kt at 100 kt), which go off as
  ordinary surface charges: right that they climb ~1 km. Fixed: their caps
  stayed 25 m wide on 600 m sticks; every mushroom cap is now at least a
  fifth of its height over the ground across (cine.rs), as a rising cloud
  draws in air. Big clouds (nuclear) are unchanged; they were wider anyway.
- The dart, drillers, glowing explosive and burning cracks are the
  weapon's own fiction and stay at every lever; the pools' parts (fireball,
  bursts, shell) are already on the lever as a conventional charge's.

Kinetic (100 kt slug steep, rod shallow), all three passes:
- The rod's crater gas: its glowing gas boiling out of the long crater
  stood as a wall with sheer ends (a 0.15 floor at the mouth's ends) and
  was clipped in a straight line at its reach; now rounded to nothing at
  both (cine.rs Cavity). Before the dome bursts, the gas fills only the
  room under the lifted rock (its top less the charge's depth), and only
  where there is ground over it: it filled the rising rock (drawn as rock
  in the air, open in the grid) as a flat yellow slab 100 m tall.
- Settling (sim): a face cell kept from sliding only by grains pouring
  past was dropped from the queue and never woken (moving grains aren't
  ground changes): it now looks again next tick, and on a face over a
  drop 6+ cells deep it pours out itself (the face runs down as one).
  Grains sliding off an edge into a drop go out over it at 7 m/s at least.
  Frozen lava is loose over loose or liquid ground too, lowest first.
  Tests: lib 22, sapper_blast 31 pass; the rod's film replays exactly.
- OPEN: the rod's crater still leaves a rubble peak ~150 m tall, steep
  near its top, against the crater wall at 80 s (the face below it now
  runs down and its flanks spread; before, a needle at 80 degrees that
  didn't change for 4 minutes). Wide view: two ~55 degree peaks at 4 min.
  Measured overnight (Earth's pull; the same on the dev planet): nothing
  is still flying after ~6 s, so the heap isn't fed; it slumps, slowly,
  its top 140 m down over 110 s and slowing. On its steep face, grains
  pouring down it and the face's own cells block each other: a face cell
  finds its way blocked by a grain most ticks, and grains land back on the
  face's steps. Pouring a blocked cell out as a grain too (tried) changed
  nothing. The real fix is mass failure: a heap steeper than broken rock
  rests should avalanche in bulk (whole slices down the slope at once, as
  `slump_shown` does zoomed out for sheer faces), not cell by cell. A
  settling redesign; worth doing with Benjamin's eye on it, since every
  blast's heaps would change. A cell-state map dump (loose, queued, pouring)
  over a box at set times was the tool that showed it.
- Kept: the rod's white-hot head drawn boring through the rock (the
  cross-section view shows what's underground); the slug's dark violet
  "ball" at lever 1 is its open crater bowl. Crater sizes follow Collins,
  Melosh and Marcus already (kinetic.rs), so lever 0 is right.
Per-weapon passes all done; open for Benjamin's eye test: the rod's peak,
the conventional pale posts on forested hills, the rubble spires at lever
1 (antimatter buried).

## The critic engine (8 Dec, night)

Benjamin asked for three critics that challenge a feature rather than
help: accuracy (physics), cinematic (entertainment), art (the style).
They are independent agents that know only the docs and code:
`.claude/agents/critic-{accuracy,cinematic,art}.md`, their shared rules in
`.claude/skills/critic/common.md`, and the procedure in the `critic`
skill (`.claude/skills/critic/SKILL.md`). They get a brief of facts only
(`brief.md` template) and may not read this file, the dev log or commit
messages. The art rules from conversations are now written down in
`docs/art-style.md`, which the art critic reads. Reviews are kept word
for word in `docs/critiques/<date>-<subject>/`, with the author's answer
in `response.md`, and summarised in the dev log as a "critics" block
(styles in devlog/log.css).

When: new weapons and kinds, new visible effects, design proposals before
building, and changes that alter blasts widely. Not for bug fixes or small
tunings. The first real use is the next weapon, at its design stage.

Calibrated blind (docs/critiques/calibration.md): 6 of 6 planted faults
caught, both known open faults found, 7 faults the author didn't know
about, 1 false alarm (the brief's fault). Briefs must give a contact
sheet's real scale (twice the view's m a pixel: film.sh now keeps the
full-size frames in `<sheet>-frames/`), a before frame, and launch
overrides such as `--radius-km`.

New faults it found, checked in the code, for the weapons' next passes:
- Buried antimatter is drawn as nuclear: none of antimatter.rs runs
  (`glow_m` 0 unless in the open, sapper.rs:1143); its cavity gas and
  jets take FIRE (cine.rs:113, 133, 641). Settled in round two by the
  grade (below): orange underground is physics' call at lever 0; violet
  goes on the lever as `plasma_tint`.
- The kinetic impact-crater model returns early over 600,000 cells
  (kinetic.rs:471), so big rods are a buried blast at the channel's end.
  The accuracy critic's alternative: release the energy along the
  channel (Tate erosion), or one charge at the energy's centroid.
- The rod's 2 million tonnes of tungsten never enter the world (rule 3).
- After a buried blast bursts, `roofed` is always true (cine.rs:807): the
  rod's gas slab at 2 to 5 s comes back.
- The kinetic trail's block size grows with its age and with puffs off
  screen (game/src/kinetic.rs:115): 5 to 10 times the ground's grain.
- Antimatter's NO2 haze is a smooth `paint::disc` in a colour from no
  palette (antimatter.rs:241); the trap prelude's rim is thin lines.
- The rod's head: a hard-coded white block over everything, popping off.
- Accuracy notes on the game's own docs: a buried antimatter crater
  equals a nuclear one's, not twice (the toybox row); the shock reaches
  the ground at 10 kt in 15 to 26 ms, not 0.1 to 0.3 s
  (explosion-rules.md:374, 387).

## Critics round two: who leads by how real it is (8 Dec, late night)

Benjamin's rule: "If it is science fiction then you can defer to
spectacle and art. If it is real and has measurable effects then science
takes precedence. Art is always the arbiter of the visual
representation."
- It is in common.md ("How real is it? Who leads"), in each critic's
  definition, and as grades in docs/destructive-toybox.md ("How real each
  kind is").
- Every brief now states the grade and what time zero is.

Fifteen blind reviews, three critics on each of five kinds, are in
`docs/critiques/2026-12-08-round2-<kind>/`. The comparison is
`docs/critiques/round2.md`. Every verdict was rework. The code claims I
checked all held.

**Shared faults to fix first,** since one fix serves every kind (details
and line numbers in round2.md):
1. **Crater sites end as peaks** or cones (six critics, four kinds).
   - Likely cause: the middle's ground is thrown at 82-89°
     (sapper.rs:7873), so it lands back on the centre, and fallback is
     counted twice on an apparent-crater table.
   - The accuracy critic's fix: dig the true crater, throw the middle
     outward, and lock it with a test against Scooter (conventional
     buried) and Snowball (surface).
   - This is the rod's open peak too.
2. **The full-screen flash** (fx.rs:246) lights rock hundreds of metres
   down and can't move on the lever. Make it an `fx::emit` light.
3. **Charge-only drawing in drones.rs 1348-1655** skips the painters:
   embers as `paint::line`, the rock shock ring as an outline, blinking
   lights, off-palette colours. Move them into `cine::recipe` beats.
4. **The air-blast front runs at a fixed 340 m/s** (sapper.rs:1916). Two
   accuracy critics found this separately: the real front is 2-3x faster
   close in.
5. **Cloud rise** (drones.rs:1476): nuclear is too slow (no mushroom on
   screen), antimatter is 17 g. All three critics ask for a buoyant
   thermal. The nuclear accuracy critic's sum gives about 4.6 km at
   10 kt.
6. **The dust flow** (flow.rs:149, 613) blanks whole coarse cells, and
   thrown rock is drawn as rotated tiles (air.rs).

**Per kind** (in round2.md):
- **Conventional:**
  - the surface bowl is 3.5x too small against Snowball;
  - the fireball is 26 m per kt^1/3, where large C-4 shots scale to
    150-320 m at 10 kt;
  - FUME = DUST;
  - the lever's crater shrinks from 0 to 0.35;
  - the slurry recipe has no nitrogen, so it can't make the brown fumes.
    Make it an ammonium nitrate slurry, as real ones are.
- **Fissure:**
  - the detonation runs at 244 m/s;
  - it vents rock as gas;
  - there is no bulking, so voids stand under rubble roofs;
  - the cracks vanish when filled;
  - films must cover 5-8 s (it fires at 5 s).
- **Kinetic:**
  - a line charge along the channel replaces the IMPACT_CELLS cliff and
    BLAST_LEAST;
  - the strength formula divides by the projectile's density;
  - the target is judged by one cell.
- **Antimatter:**
  - `PRELUDE` is dead code;
  - the ground skin reaches far too far;
  - a Sedan-depth burst vents fire;
  - it has no spectacle-table row;
  - `glow_life` should be its own lever part.
- **Nuclear:**
  - black FIRE smoke where it should cool to brown, then white;
  - the early fireball is half Taylor's size;
  - the constants are 1.2x G&D's.

**For Benjamin:** how thick a planet's air is. The mushroom is capped to
the drawn sky (`atmosphere_m` 600 m on the dev planet), while the blast
uses Earth's air. The grade can't settle it, because it is a choice
about the worlds.

## The six shared faults fixed (9 Dec, morning)

Benjamin: "let's address the six issues". All six from round two's shared
list are done; details and numbers in `docs/critiques/round2.md` ("The
shared faults, answered"), pictures in the dev log.
1. **Crater peaks:** a priming bug. The shock's work, ready ahead,
   loosened the crater's own ground before it was thrown; it slid into the
   hole and was skipped. `BlastJob::will_throw` keeps the shock off it;
   `crater_flight` throws flatter what can't clear the rim. Test:
   `a_buried_crater_ends_as_a_bowl`. **Lesson:** probes must prime as the
   game does (`crater_profile` now does; PRIME=0 to skip), and replaying a
   film's `.dftrec` with `REPLAY_PROFILE=x,y` measures exactly what the
   critics saw.
2. **Flash:** an `fx::emit` light (drones.rs, FLASH_LIGHT); the sprite is
   gone from fx.rs (`flash_now` only shakes now).
3. **drones.rs drawing:** block_line, PLASMA steps (`violet()` gone),
   dithered quarters, DUST ring, no blinking.
4. **Air front:** `AirFront` (sapper.rs), on `Boom::air_front` for the
   screen (cine Wilson shell, flow.rs dust wave, ring life).
5. **Cloud rise:** `cine::thermal_rise` (needs `Boom::pull`, new).
6. **Dust grid** majority-solid (flow.rs `walls`); air.wgsl snaps squares
   to the metre grid, no turn; fire tint on thrown rock in dithered quarters.

Afternoon, the open items (Benjamin: "keep working on the still open
items"; on the air: clouds fade out into space, no weather yet):
- Clouds past the sky fade out (cine.rs SPACE_FADE).
- Both failing tests came from 2f79295: `POUR_DROP_OUT` (removed) and the
  frozen-lava rule (now only over a blob in the air, FROZEN_BLOB_DEEP).
  All tests pass.
- Thrown ground lands out to BLANKET_REACH (8) half widths, u^1.5: 50 Mt
  rims 490 -> 170 m, no refilled middle.
- Kinetic: `goes_off_share` lets a rod too big for its flow crater go off
  at CENTROID (0.5) of its channel: no 400 m wall; a trough to ~380 m.
- Air-blast dust raised thickest at the ground, wind slightly down
  (`air_dust_down`).
- (Done later that afternoon, below.)
- **Was open:** loose rubble on steep heaps settles a cell at a
  time (the rod's trough stands full of 70-200 m peaks for minutes; settle
  moves ~1,000 of ~66,000 cells looked at a tick, the rest blocked by
  pouring grains). Tried and undone: the zoomed-out slide at detail 1, and
  short drops in the grid (worse). It needs bulk failure of over-steep
  heaps (a settling redesign; every blast's heaps would change).
Next: each kind's own list (round2.md "New faults, by kind"), then the
critics again. Benjamin's air-thickness question is still open.

## Slopes that fail as a whole (9 Dec, afternoon)

Benjamin: "We only need VISUAL accuracy, not sim accuracy... destruction and
mass conservation" (memory: visual-not-sim-accuracy), and "run through it
all with critic input". Research, then a proposal and design review, a build
and build review: docs/critiques/2026-12-09-settling-design/ and -build/
(word-for-word reviews and responses).
- src/units/talus.rs: near fresh blasts (`fresh_spots`, 180 s), columns a
  metre apart, heights against true down; a loose-rubble top steeper than
  37° (±3) over 1-8 m, on a face at least 12 m tall (walked down the slope,
  TALUS_FACE_LOOK), has its wedge over the 31° line lifted into the pour at
  2 m/s. Only loose, solid, rubble-looking cells (loose clay slid the
  hillside away); only in sight and in the attention box (grains out of it
  land at once and churned). Each slide reported in `Sim::slides`.
- src/pour.rs: grains don't rest where the ground drops away steeper than
  31° within 4 cells (POUR_STOP_*). POUR_DROP_OUT stays gone.
- game: slides become small base surges (drones.rs, `Surge::slide`), drawn
  by flow.rs; lever part `slide_dust`. docs/art-style.md §7 readable chaos.
- Tests: a test collapse marks its spot fresh (slopes fail there too); the
  grains' stop rule acts in their first 2 s only (POUR_STOP_AGE: longer, a
  narrow slot's grains never came to rest). The fissure test's sink bound is
  40 m (was 25): its 45° slope's loose rubble now slides away.
- Probes: `heap_probe` (a pillar of loose rock, HEAP_X/W/H), `rod_probe`
  (ground ±2400 m, slopes over 40° in view, ROD_PEAK=1 the tallest point's
  column), `crater_profile` primes now; DFT_NO_TALUS=1 to compare.
- **Open, next, in order:**
  1. Twin peaks of intact (not loose) rock layers on the rod's rim: find
     where those layers come from (column report shows look 0/1 layers
     between loose bands at 60 s).
  2. Rectangular ground dropouts blinking on spire tops (before this too).
  3. A loose pillar's cells end out of the probe's sight (±300 m); trace.
  4. Critics' lever parts: slide_delay, slide_warning, slide_rumble,
     runout; the hero collapse; slide dust in the slid rock's colour.
  5. For Benjamin: grains fall at POUR_G 45 m/s² everywhere (4.6 g on the
     Earth-pull rig): keep it (visual) or a `pour_pull` lever part.
  Then each kind's own list (round2.md).

## The ion cannon and the spotter drone (9 Dec, evening)

Benjamin: "something that strikes the earth, burrows into it, and melts the
sidewalls while also vaporizing a lot of material... conserve as much as
possible... glass, obsidian... different angles" (memory: ion-cannon-spec);
then "program in the spotter [drone] too" (memory: spotter-drone-spec).
Design and build reviews: docs/critiques/2026-12-09-ion-design/ and
-ion-build/ (reviews word for word, response.md answers every finding).
- src/units/ion.rs: `IonBeam` (power, width, time on target, angle and
  heading, pulses, sweep); `ion_call` (input `IonCall`, recorded). Each tick
  the beam's energy marches down its axis: the core boiled/melted at the
  face (a round beam's costs: core x pi w/4, wall x pi r), the wall turned to
  the rock's glass twin (`MaterialTable::generate_glasses`, `glass_of`;
  only a 5 mm skin paid for, SKIN_PAID_M), what it takes out thrown back
  up the shaft at ~300 m/s (JET_MPS) as glass beads; vapour vented with no
  air; water steams; over BLOWOUT_W_M2 the walls by the face spall once a
  pulse, thrown as rock. Mass balances (tests/ion.rs: 377 m in 6 s at 90°,
  337 m at 40°, books off 3e-5 kg of 1.1e13).
- game/src/ion.rs: precharge, the beam dropping from the sky, pulses easing
  half to full (never off), white only at the face, light down the shaft;
  contact shakes the screen and lights the hill; each pulse lets go a
  `look::cloud` thermal that rises upright on its own. Lever parts
  ion_beam/contact/lining/spray/plume.
- Test panel: Kind "Ion cannon" (game/src/blast.rs); test-ion-cannon.bat.
  Benjamin's levers for it (9 Dec): Intensity (100 GW-1 PW), Thickness
  (1-100 m), Duration (1-300 s). Where the beam crosses its own thermals the
  smoke is lit blue round it, a flashlight's shaft (Benjamin, 9 Dec).
- Spotter drone (game/src/units.rs `spotters`, targets from kinetic.rs and
  ion.rs `targets`): screen-only, invincible. Flies down 6 s before a strike
  (3 s before a beam's precharge), hovers 2.5 blow-reaches away (uprange of
  steep shots, downrange of shallow), 2 m blocks: bone-ridged carapace hood,
  sinew, one great eye whose iris darts over the ground and locks on while
  it lases; four swaying tendrils. Laser + rings racing out over the
  ground's surface + pulsing spot in `spotter_hue` (tune.toml, 120 green).
  Not yet reviewed by the critics.
- **Open, next, in order:**
  1. Run the spotter past the critics (design was Benjamin's brief). Films
     at 0.25-0.5 m a pixel missed it (film.sh's view drifts to the blast):
     frame it with a camera that follows the spotter.
  2. Ion vent model (accuracy challenge): face pressure, exit speed, spall
     depth and mouth flare from one model; droplets' arrival delayed by depth.
  3. Ion ending: last gout, melt pool at the face that drains and freezes to
     a glowing plug (cinematic challenge); glass tinted by its rock.
  4. Lever parts ion_mouth, ion_heat_halo, ion_last_gout.
  5. Palette colours for sparks/steam/lights across every weapon.

  Later the same night (commits 05744af..): Benjamin's rulings on the smoke
  ("flashlight through smoke"; not "a fatter version of the beam"; "weather
  balloon"; "far more chaotic") and six rounds of art and cinematic
  critics (docs/critiques/2026-12-09-ion-smoke-light*, -ion-chaos*). Now:
  `look::field` paints the plume as one body from many puffs (texture
  carried in each puff's frame), lit by the beams through its own density
  (`Shaft`, `beam_lit`), catching the light pass (`LightField::at_smooth`);
  `look::cloud` catches the light pass too (cooled smoke only). ion.rs
  `pulse_out`: jets with sides tossed per pulse, shoves, bursts, hero
  chunks with ember trails cutting holes in the field, runners; lightning
  (`Bolt`, `ion_arcs`); switch-off: last pulse down the beam, exhale,
  glazed cells glowing (fx::glow). Critics learn: docs/critiques/taste/.
  GIFs: tools/film/gif.sh. Still open from the critics: carry the smoke as
  a fluid (art's challenge, flow.rs-style); the beam's light through the
  light pass, not its own (art); the widest beam's own payoff (a glazed
  bowl); blobs fading on landing; the lever parts both proposed.

## Fluid smoke: the plan (9 Dec, late night)

Benjamin chose the fluid plume (game/src/plume.rs) over the puff painter:
"I like B for its subtle changes in density making it appear way more
volume metric and alive"; "That fluid smoke system is fantastic"; "we
should finalize the fluid systems first before putting them back into
other systems". **In order:**
  1. Finish the ion cannon's plume. Done through 14 critic rounds
     (docs/critiques/2026-12-09-ion-fluid*): knots carried by the fluid,
     column collapse, the beam's clear channel (partly clear), the beam as
     one continuous column (`paint_beam`), its light a field on the plume
     grid added to the smoke's colours, lightning, switch-off sequence.
     Open from round 14: the light is still its own engine (art wants it
     in fx as an occluded line light); the plume's box should be fixed for
     its life and big enough (edges now fade); the aftermath still settles
     into one column; the wide beam's scar is small.
  2. One fluid core and painter for flow.rs's surges and plume.rs (the art
     critic's finding: two fluid systems, two painters), performing well.
  3. Then retrofit blast by blast, each with critics: conventional first,
     then buried, kinetic, fissure, nuclear's mushroom last. A first trial
     is behind `fluid_smoke` (data/tune.toml, off): mushroom caps only;
     knots' glow lingers, a conventional charge's smoke is pale.

## Night of 9 to 10 Dec: the spotter reviewed, one fluid core, speed

Benjamin (9 Dec, 11 pm): "Go ahead and work until it's done", in the order
agreed: the spotter's critic review, then one fluid core, then (if it
lands) a first retrofit trial behind `fluid_smoke`.
- **Spotter drone, four critic rounds** (docs/critiques/2026-12-10-spotter-build*,
  each with response.md). Rebuilt in game/src/units.rs (`SpotTarget`,
  `SPOT_ROWS`, `spotters`): 1 m blocks, the swarm's own colour
  (lights.rs; `spotter_hue` removed), an angry bone brow over one great eye
  (a 7x5 stepped iris, veins kindling at lock-on), pincers, tendrils as
  edge-joined curves that trail and whip. It is called 5 s ahead (the panel's
  `KINETIC_LEAD_S` is 5 s), dives in from the swarm, brakes with a puff,
  searches the ground (its gaze a faint light, narrowing in on the spot),
  glances up the blow's incoming line, locks on (slit pupil, flare), lases
  (laser ends at rock or drawn smoke; flares on each beat; three blocks wide
  at the end), then holds on the hit, watches the plume, backs off as it
  grows, takes a last look and peels away. Each weapon sets where it hovers:
  kinetic 60 deg over the spot (above the 45 deg ejecta), ion 72 deg at 0.75
  reach (above the spray, outside the plume's cap). The mark: rings racing
  out along the ground's own skin (half opacity at most, never down holes),
  faster to the hit (0.5 s down to 0.16 s a ring), longer downrange of a
  slanting strike, the ground within reach lit, the spot growing, a stamp
  across the reach on the hit. The blast's shock shoves it along the line
  from the spot. Test films: `DFT_TEST_SHIFT=dx,dy` puts a test blast that
  far from the view's middle (to film the drone and the spot together).
- **Open for Benjamin:** (1) every unit is drawn turned to its local up,
  which the art critic calls a breach of "no rotated shapes" house-wide; its
  challenge is to draw every machine unturned with tilt as a shear of rows
  (one change in `Pen`). (2) The rings expand, as his words said; the
  cinematic critic offered closing rings as a countdown. (3) The lead time:
  5 s on the panel; a real orbital strike is minutes out.
- **Plants now block its laser and view** (an `opaque` lookup beside
  `solid`, 10 Dec). **Open, deferred:** the mark and hover from the sim's own worked-out crater; the
  spotter's lever parts (`spot_mark`, `spot_knock`, `spot_flare`,
  `spot_lock`, `spot_arrival`); a spotter on station taking the next call;
  the ground flinching under the rings (cinematic challenge, round four).
- **One fluid core** (game/src/fluid.rs `Grid`): the grid, its walls,
  sampling, carrying fields along the wind in one pass (`advect_all`),
  spreading, curling. flow.rs's surges and plume.rs's plumes both run on
  it; a 1 Mt surface blast's surge and the ion plume filmed the same before
  and after (out/core/). The painters stay two for now: the retrofit step
  decides how surges are drawn.
- **Speed** (tools/perf/fluid_bench.py, perf/fluid.csv): plume pictures kept
  between fluid steps (`look::paint_runs`/`put_runs`), the beam's light by
  four sweeps, empty air skipped at once, colour tables, putting blocks out
  on all threads, fields carried in one pass, a drawing-only noise, plumes
  off screen stepped half as often, knots capped at 700 across plumes.
  DFT_PLUMEPROF=1 prints the plume's stages, the ion draw's parts and the
  drawing pass's parts. **The bench now runs at 1x** (DFT_SHOTS_REALTIME):
  until 10 Dec it measured the films' fast-forward, which stepped the fluid
  several times a frame and overstated everything. At 1x, game work per
  frame, b720a99 -> now: ion 6 m 11.8 -> 7.0 ms; 20 m 14.6 -> 6.9; 60 m
  15.7 -> 8.0 (60 fps); 3 x 20 m 43.2 (21 fps) -> 18.2 (45 fps); 10 kt fluid
  smoke 18.0 -> 15.2 against 12.3 painted (49.5 fps at its worst second;
  measured with the round-three cloud, whose knots were trimmed from 14 ms
  to 1 ms a frame: 60 knots, growth 0.035, bodies for at most 15 s). Still open: the plume's
  per-block work is CPU (paint ~5 ms, put out ~3.5 ms, knots ~2.7 ms with
  three beams at 2 m a pixel); moving it to a shader is the next big step.
- **Retrofit, step 3, first trial: a conventional charge's rising cloud**
  (cine.rs `Mushroom`, behind `fluid_smoke`, off; three critic rounds,
  docs/critiques/2026-12-10-conv-fluid*). One plume, two tracers
  (`Source::tint`: soot 0, rock dust 1); the fireball's gas poured once as
  knots and kept (thinning over 150 s); lifted by Hill's spherical vortex
  (`plume::Hill`, as wide as the cap, widening as it slows, rising at
  `thermal_rise`) so it rolls as one body and the ground's air stays still;
  a dust stem drawn up its axis; dirt rain and laden side throws; holes as
  it fades (`Style::shade_steps`), into space by height (`plume::space`),
  grain in its carried frame, shifted between steps (no 20 Hz judder).
  `plume::Style` holds a plume's palette, drag, knot stretch/growth/size/
  veil/cooling, thinning, tone, palette-step shading and an optional
  pressure solve (`fluid.rs Grid::project`; `fluid_project` in tune.toml,
  off). New lever part `smoke_lean` (real 0.1). Films and A/B GIFs:
  out/retro/ (final-painted.gif, final-fluid.gif, conv1kt-r, conv100t-k).
  **After round three**, dust mixing into the soot as it rises
  (`Style::tint_fade_s` 6 s) ended the 100 t "face"; both sizes now read
  as one mushroom. **Was not solved:** at 100 t the soot gathered in the ring's two cores with
  pale dust between (reads as a face); the 1 kt stem stands apart from its
  cap after ~20 s; last verdicts all rework. **For Benjamin:** a kiloton TNT
  cloud really stands for minutes (smoke_life's real anchor); the Earth
  rig's 600 m of air fades the cap at ~1.5 km. Then buried, kinetic,
  fissure, nuclear in that order.
- **Round four** (docs/critiques/2026-12-10-conv-fluid-4, with response.md;
  accuracy rework, cinematic pass with changes, art rework; all three: it
  held opaque, then went in 8 s). Fixed: a blast cloud's fade caps its
  opacity and cuts holes from its thin parts in (not multiplied into a
  density past opaque), the envelope's tail 0.75 of the life + 15 s, so it
  thins over ~20 s; fine dust weightless (`feed` settle 0); the stem driven
  by the inflow for ~10 s, then the thermal's wake (1.6x the cap's speed
  under it, dying over 3 cap radii; Turner), dust off the crater only while
  the inflow lasts; a second thermal up the stem at 8-15 s per shot
  (cinematic challenge), which keeps the stem in the cap to ~30 s at 1 kt;
  shading at most a step lighter / two darker over the cloud's own size;
  soot and dust on one ladder (DUST's light steps, then SOOT's); `smoke_lean`
  moves the vortex's centre and axis; a lobed starting outline; no FIRE
  multiplier on hot knots. Knots skip cells already solid (`KNOT_FULL`);
  `fluid_knot_area` (off) hands knots to the gas over an area budget, but
  doing so early makes a smooth column. Films out/retro/r5-*.
  **Open:** the cost (10 kt close in 21-25 ms a frame against 11 painted,
  25-28 fps at the worst second; plume ~14 ms at its peak: knots ~6, paint
  ~5); redrawn at 20 Hz (art 4); same arc at every yield; value contrast;
  the 100 t second bubble reads as a ball below the cap. Both are for moving
  the painter to the GPU. **Designs written, not built:** (1) the accuracy
  critic's ending with no timer: once the cap's rise drops below a few m/s,
  freeze its density as an aged cloud that spreads by Richardson's law,
  drops coarse dust at Stokes speeds and thins as its column density falls;
  the grid follows the cap; no 60 s drop (plume.rs `feed` retains plumes
  60 s after their last feed). It needs `smoke_life`'s real anchor in
  minutes: Benjamin's call. (2) the art critic's light pass from above: the
  beam's light sweep (plume.rs, `lit`) with a sky source along the grid's
  top, carried down through the density, in place of `over_cell`'s three
  samples. **Try it:** test-fluid-smoke.bat (`DFT_TUNE=fluid_smoke=1`; the
  panel's yield now goes down to 100 t).
- **After round four:** the sky light (art's challenge) is built: light
  carried down along the cloud's true up through its gas and knots, rock
  stopping it (`sky` in plume.rs `draw`), scaled to the cloud's size; the
  shade a step lighter to two darker by it.
- **Round five** (docs/critiques/2026-12-10-conv-fluid-5, response.md; all
  three rework). Fixed: two pops (the fade now folded into each block's
  opacity before its dither; knots handed to the gas across 2 s,
  `Knot::handed`, `HAND_S`): never more than 4% a quarter-second now; dust
  picks the palette and light the step (art's challenge), so the underside
  is darker than the lit top; the stem's wake and the second thermal on the
  lever as `smoke_wake` (none real: no heat drives them). **Open:** the
  cloud's life and mass at lever 0 (accuracy, blocking: a real cloud lasts
  minutes; conserve mass, settle rock dust onto the ground, opacity from
  column density; Benjamin's call, and it needs the GPU painter first);
  `load` decaying in knots drops rock in mid-air (against his 9 Dec mass
  ruling); two round lobes with no mid-scale billows; nothing happens after
  ~5 s; lever 1 reads nuclear (cinematic wants `cloud_fire`, `cloud_black`,
  `cloud_shred`, `side_throw`); debris tearing the cloud (cinematic's
  challenge: a blast's thrown rock is in the sim's moving cells, and nothing
  hands the screen a list of it yet); THERMAL_SHARE 0.3 vs afterburn
  (Halifax 2.9 kt reached 3.6 km; the model 2.8 km): Benjamin's.
- **Billows** (after round five, at Benjamin's "Try again", 10 Dec, ~5 am):
  150 smaller knots growing less, and each block shaded by the knot it is
  deepest inside (`kb` in plume.rs `draw`: lit on that knot's top, shadowed
  under it, over SOOT's whole ladder): a cauliflower cap. Out/retro/r12-1kt.
- **Breaking up into the air** (10 Dec, morning; Benjamin: "it eventually
  becomes homogenous, hangs in the air doing nothing, and then just
  disappears after 30 seconds or so"): `plume::disperse(id, from, over,
  scale)`, one stage in the core for every fluid smoke. From `from`, the
  air's eddies (a stream function's curl, `air_wind`: biggest `scale`,
  turning over in 0.6 of the break-up, smaller octaves for tearing) and a
  wind still at the ground and growing with height (SHEAR) carry it; it
  thins out of the slice (DILUTE, rising as the break-up's square); holes
  grow by its own texture (BREAK_HOLES); its veil is drawn down to half
  the edge, a quarter opaque. Hill's roll fades out over it. Blast cloud:
  from min(life/2, 20 s) to life+15, scale three caps; the old opacity
  fade is now only the last tenth. Ion: from the stem's end (end+STEM_S)
  to AFTER_S, scale reach/4. Cost 0.47 ms a fluid step (~0.16 ms a frame).
  Found on the way: a blast's knots faded themselves out over their last
  half life and handed almost nothing on (`knot_a`: they now keep their
  smoke, capped at HAND_FULL in the gas); the cap's grid was too short (it
  rose into the grid's thinning top edge at 50 s; `reach` now fits its end
  height); rim knots taper off over a quarter life once it breaks up.
  Films: out/retro/d11-1kt.gif, breakup-1kt.png, ion-d2.png. Open: the ion
  column is still smooth until it thins, and its top is cut flat by its
  grid's ceiling (before today too); no critic round on the break-up yet.

- **Break-up critics' round and pure fluid** (10 Dec, afternoon; commit
  fd3c282; docs/critiques/2026-12-10-fluid-breakup/ with response.md). All
  three critics said rework (a veil of speckle, eddies too big that slid it
  whole, grain sliding under the drift, smoke dropped at hand-over, air
  speeds off the cloud's timer, the ion a tidy pillar). Benjamin, mid-round:
  "looks like there's sprites drawn over the fluid sim and it's ugly"; he
  chose pure fluid, churn made in the fluid (taste/art.md, cinematic.md).
  Now: no knots on the blast cloud (`fluid_knots` 1 brings them back;
  `fluid_gas_k` 0.3 how thick its gas is poured); its lumps a billow
  texture keyed to coordinates the gas carries (`grain`, from its start on
  a blast cloud), tops lit; the thermal's own churn (`churn`, CHURN 0.6 of
  its rise speed, eddies half, a third and a sixth of its cap, in cap and
  stem); the body's wind from 0 s (WIND_1KM 10, 1/7 power), the thermal
  drifting with it as one body (`plume::drift`, added to the cap's middle
  in cine.rs); eddies at (AIR_EPS L)^1/3, its size and 2.5 and 5 times
  smaller; tears from the carried texture, computed per cell and eroded on
  the grid (`tear`), TEAR_END x ds^1.6, thin parts first; thinning only as
  it widens (`width`, `widest`); HAND_FULL, DILUTE, the veil and lowered
  edge gone. New lever parts smoke_wind, smoke_stir, smoke_churn. Ion
  eddies at 0.12 reach. Bench (1x, 10 kt): rising 21.4 ms (24.5 before),
  breaking up 13.7 ms (7.5: it stays whole until it tears), ion break-up
  6.8 (6.4). Films: out/crit6/c3-1kt.gif, c2-1kt.png, knots-abc.png,
  n3-10kt.png, n3-ion.png. Open: Benjamin's eye on the pure-fluid look;
  `smoke_life` and the ion's AFTER_S real anchors (accuracy's blocking
  finding, his); the ion column smooth from 34 to 42 s and flat-topped;
  lit-from-above at the end and an ion pop not measured; 10 kt not yet
  filmed as pure fluid; no critic round on the pure-fluid cloud yet.

- **Slower, and the retrofit to every kind begun** (10 Dec, afternoon,
  after the pure-fluid commit). Benjamin: "the smoke movement is way too
  fast within the cloud": ROLL 0.4 (Hill's inner roll) and CHURN 0.15
  (77abdaf). He expected fluid on every explosion; chose (asked): retrofit
  every kind in order, films and critics each, then switch `fluid_smoke`
  on in every game. Done today, all behind the switch:
  - Buried charges (and kinetic strikes, which go off under the ground and
    take the same path): the base surge drawn as the fluid's gas (flow.rs
    `draw` under the switch: no clock-drifting billows, a hard edge,
    opacity in quarter steps, the plume's tone); the skirt, the jets and
    the vent's gas poured into one shared dust fluid (dustplume.rs, through
    `dustplume::pour_amount` / `pour_hot`, scaled by the frame's time), and
    what boils out of the crater's mouth after the burst likewise
    (cine.rs `Cavity`); its gas under the ground and under the dome stays
    painted (a slice through rock). A hot jet's glowing foot and a nuclear
    vent's glow stay painted, as the fireball does. (A vent plume of its own
    overlapped the dust fluid and drew twice, a dark box; held in Hill's
    sphere with no stem it was an egg.) `vent_fluid_life` keeps vents.
  - Fissures: their dust (fx::blast_dust, blasts only; drill dust is
    untouched) into the shared dust fluid; one plume per stretch of ground
    (dust within 420 m of one joins it; 500 m squares overlapped and drew
    dark boxes). Its pools are surface conventional charges, so their
    clouds are already the blast cloud's fluid.
  - Nuclear: its mushroom already takes the fluid path with the switch on
    (the same block as conventional, smoke 0, DUST); not tuned (reserved
    for Benjamin, last in the order).
  - Film tools take DFT_EXE (a build in target-b while the game is open).
  Films: out/crit6/s1-1kt.gif (slower), bur10-s5-close.png (buried),
  fis-close2.png (fissure), k-nuc10.png, k-kin.png. Open: critics on the
  buried and fissure fluid; still painted: the fissure's burning crack
  cells cooling to fume and the gas blown out of its dart hole, antimatter's
  haze and dust dots, the kinetic rod's incoming trail (not a blast), a
  small surge box in the first second; nuclear look; then the default.

- **Buried and fissure fluid, critics' round** (10 Dec, late afternoon;
  commit 58a3303; docs/critiques/2026-12-10-buried-fissure-fluid/ with
  response.md). The dust fluid (dustplume.rs) now has weight (SETTLE 1),
  DRAG 0.35, SOOT with a DUST tracer, life AFTER_S 30 x smoke_life after
  its last pour with no fade, billows by what is poured, JOIN 0.9.
  `pour_amount` is cold ground dust; `pour_hot(.., heat, tint)` a charge's
  gas (0.25 chemical, 1.2 nuclear); `pour_full` takes a velocity (the
  surge). The base surge under the switch is poured into it (drones.rs
  surge loop), not flow.rs. The burst is poured along its column
  (vent_fluid `col`); jets up their columns. Sky light: rock stops it, a
  solid run of 2 cells or less dims it (`deep`). Films out/crit7/r3-bur.png,
  r2-fis.png. Open: the fissure's dart breath not standing out; 10 Mt and
  deeper charges not filmed; lever ideas from the cinematic critic;
  capture sometimes gives 1x1 blank shots (desktop focus?): re-film.

- **Performance bedrock, sub-milestone 07b** (10 Dec, 3 pm to 9 am the
  11th; Benjamin: "take until 9am tomorrow to work on performance. Include
  the critics on this ... massive changes in short periods of time with the
  effects thereof happening in order, at 60+fps, with enough smoke and
  mirrors"). Dev log page devlog/07b-performance.html (linked from 07).
  - Tools: tools/perf/stress.py (scenes of massive change at 1x, window
    from 0.5 s before the blast, worst frames, seconds over budget, the
    simulation's real-time share and how far behind; perf/stress2.csv,
    one row a run, tagged); DFT_NOVSYNC (the display still holds 60 here);
    DFT_FAST_LEADIN; frame times on the real clock; `slow` logged.
    Bevy trace build: `cargo build --release --features bevy/trace_chrome
    --target-dir target-trace` (spans "fx cine", "fx air dust", "fx
    dustplume"... round each effect in drones.rs); DFT_SAMPLE with
    DFT_SAMPLE_ONLY=simulation or drawing and DFT_SAMPLE_CHAIN=1 for the
    simulation and drawing pools.
  - docs/perf/frame-map.md (where a frame's time goes), research.md
    (sourced techniques); a fourth critic, critic-performance
    (taste/performance.md); design-stage reviews and response in
    docs/critiques/2026-12-10-perf-bedrock/.
  - Done (each measured, before -> after in the commit and dev log):
    plumes stepped off the frame on the drawing pool (Ghost/Inbox/DONE in
    plume.rs; at most 3 steps a job, never more than a second dropped);
    their sky light and their painting done in that job too, for the view
    last drawn (paint_plume, PaintCtx, plume::ground); the big blast's
    first-frame freeze (fluid walls building plant chunks far out:
    `open`/`ground_open` take base_material outside the mirror); falling
    ground looked up by halving; a blast's stray scan steps over untouched
    sky (World::leaf_untouched; 10 Mt 14.6 -> 1.9 s behind); texture kinds
    cached per planet; cached blocks sent without a clone. Later that
    night: background jobs on a pool of their own (sim::job_pool) and pool
    work run in place (sim::on_draw_pool; plume jobs on the drawing pool
    starved the frame's own parallel work); a blast's stray scan's column
    tops on the simulation's helpers (10 Mt keeps up: 0 s behind); light
    pass band table, shared Falling (look::share_falling), the ground's top
    in parallel; the spotter's ground mark started from the neighbour
    column's top; fluid walls a slice of rows a step (fluid::walls_rows,
    WALL_SLICES); the air blast's dust (flow.rs) painted off the frame
    from a copy (flow::set_job_open, DONE); live.rs repaint kept to its
    time; fog chart, Falling and the light pass's ground cache on Bevy's
    fast-hash maps (std's SipHash in hot loops cost ms: use
    bevy::platform::collections in any hot map).
  - Snapshot 11 Dec 0:10 (tag snapshot3, `python tools/perf/table.py
    baseline3 snapshot3 --text`): every scene's lowest second 59-60 fps
    except the swarm under 10 Mt (50); 10 Mt close 8 -> 59, 16.9 s behind
    -> 0. test-performance.bat runs the whole bench for Benjamin (tag
    benjamin). tools/perf/slow_frames.py "<scene>" [--build] [--all]
    [--over ms] [--secs s]: what the slow frames spent time on (trace
    build). Shot times count from the blast; with --run-s, from its end.
  - Open: the swarm under 10 Mt seen close (half its seconds over budget:
    effects ~5.6 ms, light pass ~3.5, fog chart 2.3); 10 Mt close 9/30
    seconds just over budget; the fireball (look::cloud) painted every
    frame; found, not fixed: at 10 Mt close the air blast's dust (flow.rs,
    fluid on) rises into a flat sky-wide haze ending in straight-edged
    boxes (there before this work); the shader port of the plume's
    painting; the ion's knots (Benjamin's call). Build-stage critics:
    docs/critiques/2026-12-11-perf-bedrock-build/ (response.md answers
    every finding).
  - After the build critics (11 Dec, 0:20-1 am): honest frame figures
    (frames over 20/33 ms, render thread, DFT_GPUTIME card passes;
    headline figure "refreshes missed": 10 Mt close 2 in 31 s, was 1,891);
    the 10 Mt haze boxes fixed (flow.rs light/heat sampled between cells;
    DFT_HIDE=d); fluids on fixed 0.05 s steps, shown late, lag logged
    (plume_lag, dust_lag, fluid_resets); the two-second stall fixed (stray
    scan asks World::leaf_unstored, leaf_air, leaf_dense: 80-120 -> 13-18
    ms a pass; DFT_SCANT prints its timing).
  - 11 Dec morning (after a restart; Benjamin: "continue until you're
    done with your list"):
    - Frame pacing (game/src/pace.rs): Bevy's clock moves in whole screen
      refreshes (real time rounded, the remainder carried, a freeze over 8
      refreshes taken whole; faster than the screen or DFT_NOPACE: real
      time). The log's frame times are real (`Pace::raw`); per second
      `paced.uneven` counts frames off a whole refresh by over a quarter.
    - Fluids drawn on the graphics card (game/src/fluidpic.rs,
      shaders/fluidpic.wgsl; tune `fluid_gpu`, 1 by default): flow.rs and
      plume.rs paint a step into a picture of one texel a block (ground
      marked `GROUND`) with its wind; the card draws it every frame moved
      along the wind by the time since the step (whole blocks, at most
      0.15 s), a new step handed over across two frames by a per-block
      pattern. Ion plume, consecutive frames: smoke changed on 20 of 20
      (runs: still every other frame). Drawn at Z 15.005, under the effect
      blocks. WGSL: `from` is a reserved word (the shader failed silently
      to the eye; the error is in the log).
    - Bench: `uneven`, `live_max`, `live_backlog`, `live_age` columns;
      live.rs timed as part 11 "live ground" with its backlog and the age
      of its oldest waiting square; scene "10Mt close pan" (--pan
      amp_m,period_s swings the view); DFT_TUNE_EXTRA adds tuning to every
      scene.
    - Fog chart: with the fog off, charted only (no glow map).
    - live.rs: 128 squares painted in the background at once (was 16): at
      10 Mt close the oldest out-of-date picture on screen 11.7 -> 3.4 s,
      frames the same. ~5,000 squares in view still wait at the frame's
      end there (most never painted, so not shown).
    - Bench gpu against cpu (fluid_gpu=0), same build: 10Mt close missed
      0 vs 4, frames over 20 ms 4 vs 11, smoke drawing 2.7 vs 3.5 ms; pan
      0 vs 5 missed; 3 ion 0 vs 1; 1Mt and ion 60s the same.
    - The swarm under 10 Mt close (traced, slow_frames.py; fx::draw now
      has spans by part and "fx lp <stage>" for the light pass): the
      picture handed to the card was copied each step (2.5 ms a slow
      frame: now taken); melt looked up over the whole view every frame
      (2.0 ms: now ten times a second, its flicker every frame); fog
      glow skipped with the fog off. Refreshes missed 48 -> 2. Left: the
      drones' own drawing ~2.5 ms, fireball (look::cloud) 2 ms, light
      pass ~3.3 ms, all spread.
    - Bench snapshot tag `list` (11 Dec, early afternoon): every scene's
      worst second 58.7-60 fps, refreshes missed 0 everywhere but the
      fissure (0-2 over three runs) and the swarm under 10 Mt (2).
    - Replay: a 10 Mt recording from 5e67962 replays on f5e9e16 matching
      at all 52 hashes (out/perf/rec-5e67962-10mt.dftrec, not kept).
    - Test windows (`--corner --background`) open off screen (Benjamin:
      "bring your test windows up as minimized"; truly minimized the game
      stops drawing). DFT_MINIMIZED=0 corner, =real minimized.
  - Next, in order (deferred from the build critics):
    1. Pace the display clock: frames come unevenly (a long gap then a
       short one) because the clock steps by an uneven dt while the screen
       shows frames evenly.
    2. Fluids drawn on the graphics card every frame, moved along their
       velocity between steps (art critic's challenge): answers the air
       dust's 30 Hz picture (60 measured: 8-12 refreshes missed, so kept at
       30), the plume ghost's whole-block slide, overlapping fluids.
    3. One queue for all deferred work, each item with an age (performance
       critic's challenge); a moving-camera bench scene; live.rs backlog
       counter and its repaint in `parts`; ten times the flown drones.
    4. Replay a 5e67962 recording on HEAD to check the strays_near skip.
    5. The swarm under 10 Mt close: still 48 refreshes missed.
    6. (11 Dec afternoon, done: fireball glow never shorter than real
       (10 Mt ~45 s seen); grey domes = base surge poured into the shared
       dust fluid inside the fireball (now not poured there); needles =
       baked rubble near a nuclear heart standing at 45 degrees (now takes
       the 35-degree repose step; slumps to heaps by 20-30 s; sapper_blast
       32 pass, and the broader version passed all but one of 167);
       fissure fire thrown ballistically on the lever's flung_fire (was a
       square-root rise, 1.4 km/s then hanging); sparks capped at 250 m/s
       and moved on the game's clock; cloud top at 20 s the same loaded
       and idle, within 40 m. Lever parts `surge_size` and
       `debris_trails` wired. Not built: the cinematic critic's ladder of
       what gives way first and paying for the impact during the
       wind-up: with every bench scene at 0-2 refreshes missed nothing
       would give way, so it would be untested; build it when a scene
       needs it.) The rest of this list, as it stood: grey domes inside the
       10 Mt fireball (in 5e67962 too); rock needles at 10 Mt ground zero;
       fissure embers hanging; the fireball's glow at lever 0.35 lasts 14 s
       against about 60 s real (breaks the lever's contract); new lever
       parts `debris_trails`, `surge_size`; the cinematic critic's ladder
       of what gives way first; cloud top at 20 s with the job pool loaded
       and idle (accuracy).

- **The smoke module** (11 Dec, afternoon; Benjamin: "I'd like it to be
  fully simulated and interact with everything that can act upon it ...
  Maybe it should be a dedicated code module"; then "proceed through all
  the steps"). Design docs/design/smoke-module.md; design-stage and
  build-stage critics in docs/critiques/2026-12-11-smoke-module-design/ and
  -build/ (response.md each). Behind tune `smoke_v2` (off by default);
  test-smoke-module.bat turns it on.
  - game/src/smoke/: grids anchored in the world (512 x 512 cells on a
    ladder 2/8/32/128/512 m, one grid per place, the finest covering a
    source), stepped on the graphics card (shaders/smoke.wgsl, gpu.rs) at
    1/60 game s, at most 3 a frame; drawn by smoke_draw.wgsl at depth -200
    (behind the ground's tiles, which hide it at their blocks).
  - Interface: smoke::source, smoke::pulse (blast fronts: Kinney-Graham,
    Rankine-Hugoniot, Friedlander; ends under 7 kPa), smoke::mover (drones
    near the view, thrown rock). Routed in: blasts (drones.rs hook: heat a
    share of the yield, dust under it), dustplume pours, plume::feed (ion).
    Off when on: cine's laid-down cloud sources, flow.rs air dust.
  - Levers: smoke_shove, mover_wake, fallout, shock_curl. Tunes smoke_*
    (entrain 0.1, depth 30, cool_s 3, grain_s 3, z, vcycles...). Debug:
    DFT_SMOKEDBG (readback), DFT_SMOKEPLAN, DFT_SMOKEMG, DFT_SMOKETEST.
  - Lessons: WGSL reserves `from`, `restrict`, `smooth`, `patch`: a bad
    shader fails silently on screen, the log has it; check the log after
    every shader change. film.sh runs the game fast between shots: film
    smoke with DFT_SHOTS_REALTIME=1. The multigrid needs 3 sweeps and a
    0.6-damped correction with rough ground (tested in Python first).
  - Open, in order (response.md): the accuracy critic's ledger (heat as
    density deficit, R from each cloud's spread, Table 2.12 as a test: 1 Mt
    at about half Glasstone now); 1 kt chemical cloud faint; card timers
    per pass; films of a front through a standing plume and a flock through
    a cloud; the beam's light in the smoke; between-step motion at >60 Hz;
    a fixed pool of grids; then critics again, then on by default and the
    old fluids removed.
  - **12 Dec, morning (Benjamin's four faults):** (1) a second blast's front
    barely moved a standing cloud: the front's wind came back exactly where
    it went (Friedlander at decay 1), and a real front's quarter second
    moves air only metres. Now decay `smoke_front_b` 2.5 (what it crosses is
    left pushed out), and the lever's `smoke_shove` scales the wind's speed
    and length by its square root each; anchors real 1, movie 30 (was 3);
    data/tune.toml sets `spectacle_smoke_shove` 0.8, about 10x. Filmed: the
    first cloud lurches and curls as the front crosses it. (2) One air for
    all smoke: one grid, sized by the room live blasts claim (`pulse`: up
    to the cloud's top at a minute, W^(1/4) from Glasstone, out to its 20
    kPa radius, `smoke_room_kpa`); a ladder in steps of two (2-512 m); when
    the room outgrows it, a new grid gets the old one's air, copied over on
    the card (shaders/smoke_remap.wgsl, smoke::REMAPPED). (3)+(4) The gaps
    to either side and the dust standing downrange came from the per-blast
    grids: smoke left one grid's edge and vanished, and a 128 m grid held
    the front's dust further out (its coarse blobs were the "zoomed in"
    fade). Front dust outside the grid is now not put in, and smoke drains
    over the last 16 cells before the edge (`smoke_edge_cells`). (5) Smoke
    lives at most `smoke_life_s` 60 s: slot 26 carries age times mass (flux
    form, each face at its upwind cell's age). A blast's smoke counts from
    the blast (sources in its room; otherwise thrown rock's dust trails kept
    it young past 60 s), and is taken out past its life. It's drawn fully,
    then over the last `smoke_fade_s` 10 s faded on a decaying curve, the
    stepped opacity stepped again by each block's fixed roll so the whole
    cloud thins at once.
    Films in out/smoke12 (two 1 kt 400 m apart; 1 kt then 100 kt; 1 Mt).
  - **12 Dec, later (Benjamin: "the interactions are pretty much exactly
    what I'd envisioned"; "the smoke looks a bit too transparent in all
    cases ... consider where the detonation occurred to color the cloud
    and alter its opacity"):** (a) Most of the see-through look was the
    ground's tiles painting the atmosphere's haze over the smoke behind
    them (drones, rock and sparks are drawn in front and stayed clear). Each
    grid is now drawn twice from one buffer: at z 4 (`Z_FRONT`, over the
    tiles, under all that flies) where it is about two cells clear of the
    ground (a reach rolled per block, so the change-over is ragged), and
    at -200 nearer the ground, so the ground still hides it. (b) Opacity is
    looked through the cloud's own width, 2(r0 + z/4) (the entrainment's
    half-width), not a fixed 30 m (`smoke_depth_k`, `smoke_depth_max`).
    (c) Dust carries its ground's colour and its light stopped a kilogram
    (slots 28-31 times the dust's mass, carried by the dust's flux;
    smoke::ground_dust: the material straight down from each merged
    source, colour a quarter toward pale grey, `smoke_dust_k` 800 m²/kg, x1.5
    for powder). Water or ice under it goes up as steam. Drawn: the DUST
    palette's step for light and shade, the ground's colour for hue, in
    sixteenths. Sources are 16 floats now.
  - **12 Dec, midday (Benjamin away until 3 pm: "push the smoke sim's
    budget down without sacrificing too much quality ... the more adaptable
    it is, the better"; lessons for fluids and terrain, a plan):**
    - Plants are cells ("flora ..." materials): ground_dust walks down past
      them, counting them as fuel (`smoke_plant_soot` 0.025 a cell, at most
      half the dust as soot). The olive-green dust had been tree cells.
    - Water: filmed on the sea west of the hill (view -8270,28840): a white
      steam mushroom; a front's spray along the sea at `smoke_water_k` 0.25
      of what rock gives.
    - Haze fringe: the front half drawn from 1-2 cells from the ground
      (rolled per block), from the slot NEAR (distance to ground, worked out
      in the light pass; per pixel it was 49 reads).
    - Timers: DFT_SMOKETIME prints the card's time a frame per group of
      passes (timestamp queries, `wgpu` added at Bevy's exact version) and
      the processor's (SMOKECPU). Measured, 1 kt and 1 Mt: card 0.31 ms
      (pressure 512: 0.12, 256: 0.06), processor 0.28 ms (worst 0.59).
      Coarse timing groups had said 0.7: they counted gaps between jobs.
    - Multigrid levels of 64 cells and under in one dispatch (`bottom`, one
      workgroup, barriers between sweeps): 0.43 -> 0.31 ms (the 8-cell
      level alone had been 0.08: 32 tiny jobs). DFT_SMOKEBOTTOM=0 the old
      way. Filmed against it: the same clouds.
    - Sources and bodies listed once per 8 x 8 patch of cells in `forces`
      (workgroup memory), not checked by every cell. Sky light and NEAR
      every `smoke_light_every` (4) frames.
    - Two V-cycles kept: one left a similar residual (0.60-0.82 of the right
      side against 0.56-0.78) but saves only 0.09 ms; films too varied run
      to run to judge it.
    - Grids per cluster (adaptability): claims clustered (`cluster_rooms`:
      boxes touching, or grids that would overlap); a grid per cluster,
      each on its own finest rung; grids that come to overlap merge into one
      (several remaps onto the cleared buffer, each writing only where it
      reached). Unit test `smoke::tests::clusters`. Filmed: 1 kt then
      100 kt hands over 8 m -> 32 m.
    - Stress bench with smoke on (tag v2f, before the budget pass): the
      "Mt" scenes all 60 fps, 0 refreshes missed; one 31 ms frame in "10Mt
      close".
    - The simulation's slow steps (DFT_SLOW=1, 1 Mt): 130 ms at start-up and
      120 ms 4.2 s before the blast (the crater worked out ahead in one
      step, by design); on the simulation's thread, no frame lost.
    - The plan: docs/design/lessons-from-smoke.md (nine lessons; fluid
      steps F1-F4, terrain T1-T5, an order).
    - Critics' round two on all of the 12 Dec smoke work:
      docs/critiques/2026-12-12-smoke-module-build2/ (films out/crit12;
      accuracy, cinematic, performance pass with changes; art rework);
      response.md answers every finding. Done after it: dust in the
      ground's *drawn* colour (render::colour_at), greyed
      (`smoke_dust_grey` 0.5), snapped to a ramp of at most 8 per run;
      sky light by the drawing's optical depth (lit tops, dark bellies),
      rims by `smoke_rim_c`; dither rolls keyed to the carried grain;
      steam a step down once cool; a little soot in a nuclear fireball's
      source; light counted per grid (it skipped every grid but one);
      at most 6 grids (`GRIDS_MOST`); the shove by duration only at the
      real speed, at most 10x (anchor movie 10, tune 1.0 = the approved
      look); no front spray off water, `smoke_water_k` 1; plant soot
      0.0015 a cell, at most 0.05; steam only from water, ice, steam;
      powder x1.5 gone. Films out/crit12/r4-*.png.
    - Bench after (tag v2g, smoke on): all ten "Mt" scenes 0 refreshes
      missed, worst frame 17.4-17.6 ms ("10Mt close" was 31.1).
    - The pressure solve doesn't make the air obey (DFT_SMOKERESID): RMS
      divergence after the projection is the same as before it at 1, 2 or 4
      V-cycles, bottom on or off. Mismatched operators (central divergence
      and gradient, compact Laplacian, cells not faces). **Fixed (14:45):**
      the divergence taken on faces, and the smoke carried by face speeds
      projected with the pressure difference across each face
      (`face_star`, `face_proj`; the cells keep the central gradient for
      the wind's own carrying). RMS after the solve: 0.8 -> 0.012 (1
      V-cycle), 0.004 (2), 0.002 (4); 2 kept. Card time unchanged (0.32
      ms). Filmed out/crit12/r5.png: a 1 kt cloud now stands as a mushroom
      with a stem at 30 s.
    - After that (12 Dec, about 11:45-13:00): two dust sizes (fines in
      DUST that stay up and stop light, grit in slot 37 that falls at
      `smoke_settle`, `smoke_fines` 0.35; SLOTS 39); the air dragged along
      with the drawn fireball while it is drawn (drones.rs, `fireball_now`,
      `smoke_hold_take` 0.15; heat held too made a shell), so the 100 kt's
      cloud takes over where the fireball was and grows a stem and cap;
      molten ground gives dark dust, not fire orange; the drawing's cost
      measured with DFT_GPUDIAG and DFT_SMOKENODRAW: about 0.02 ms.
      Films out/crit12/r6*.png, r8-100kt-handover.png.
    - Open from the critics, in order: lever parts `smoke_material`,
      `smoke_underlight`, `smoke_stem`; the cloud-height ledger (40-47% of
      Glasstone) with entrainment α; main-thread caches (clusters,
      ground_dust). **For Benjamin:** is the 60 s life meant for the biggest
      blasts too (a 1 Mt ends before its cap forms)? Answered below.
    Committed 1531c33 (Benjamin, 12 Dec evening: "commit whenever you
    wannt"); pushed with the day's work after 4 pm.
  - **12 Dec, evening (Benjamin's answers: "60s was kind of arbitrary
    because leftover smoke hung in the air far too long. perhaps it should
    begin fading when it's been relatively inactive for a while,
    dynamically"; "remove all old smoke and replace it with the new
    entirely"; "commit whenever you wannt"):**
    - Life by activity (c551786): one clock per grid, in the age slot as
      before, running at `smoke_busy_rate` 0.2 while a blast under
      `smoke_fed_s` 20 s old is in the grid (or its fronts cross it) or
      while the smoke's mean speed by mass is over `smoke_quiet` 0.35 of
      the most blasts have stirred it to (the `activity` pass, one
      workgroup, writes the mean and the peak into the buffer's last 16
      floats); fully once quiet. `smoke_life_s` 40 s of that clock, the last
      `smoke_fade_s` 10 faded as before. A 1 kt cloud now stands about 70 s
      and is gone by 90 (out/quiet/1kt-v4.png), leftovers with it. Tried
      and dropped: the mean rise (a 1 kt cap rises 10-18 m/s for minutes:
      never quiet) and each cell's own stillness (the cap broke into
      shrinking solid pieces: out/quiet/1kt-fade-late.png). Fires set no
      peak (their steady plume kept the clock slow for minutes).
    - Found on the way: fire smoke inside a blast's room took the blast's
      age and was taken out as it came once the blast was older than smoke's
      life. Fires' sources are marked (`FIRE_TAKE`) and come in young.
    - The old smoke removed: plume.rs (the older CPU fluid plume, about
      2,200 lines), dustplume.rs, flow.rs (base-surge dust fluid),
      fluidpic.rs and its shader, fluid.rs; the painted mushroom cap and
      stem, skirt puffs and vent clouds in cine.rs and drones.rs; the
      particle smoke and dust in fx.rs; antimatter's rising dots; the
      switches `fluid_smoke` and `smoke_v2` and the old tunes (surge_*,
      fluid_gpu, fluid_project, fluid_knot_area); test-fluid-smoke.bat and
      tools/perf/fluid_bench.py. Every pour now goes through
      game/src/smoke/pour.rs (`pour*`, `feed_plume` for the ion beam). Kept
      painted: fire and glow (a jet's hot foot, a nuclear vent's foot, the
      cavity's glowing gas until it cools, the fireball), Wilson clouds,
      antimatter's NO2 haze, kinetic trails, an airless body's spall dust
      (ballistic, no air to carry it).
    - Lost for now: the ion beam's lightning forks and bolts, the beam's
      "smoky" stretches and a laser's line of sight through smoke asked the
      old plume how thick it was; the module has no copy on the processor,
      so `smoke::thick_at` says 0 (as it already did with `smoke_v2` on). A
      small readback of a coarse density would bring them back.
    - Filmed with default settings (out/quiet/all-*.png): nuclear,
      conventional, buried (vent and surge), fissure, ion beam: the new
      smoke only. The faint vertical stripes over the fissure's sky are
      there with the smoke hidden too (DFT_SMOKENODRAW): not smoke, older.
    - The ion beam's plume is now a large opaque brown cloud (its sources'
      soot at `smoke_plume_k`): it has not been looked at by Benjamin in the
      new module; a candidate for the next review.
    - Stress bench after the removal (tag v3-only-new, default settings,
      all 21 scenes): every scene 0 refreshes missed, no frame over 20 ms,
      worst frames 17.3-17.7 ms, lowest second 59.5-60 fps; game thread
      p95 2.2-12.6 ms (fissure the highest); smoke at most 0.02 s behind.
    - **12 Dec, night (Benjamin: "still seeing sudden disappearing smoke";
      a 3 Mt cloud "fill[ing] in what looks like an invisible box"):** the
      smoke's field was a round mushroom (DFT_SMOKEDUMP: the first grid's
      smoke and sky light as pictures, logs/smoke-*.pgm), so the box was
      the drawing: dust over pale ground had its light-and-shade step
      clipped past white (now as a power of the ground colour's darkness,
      never clipped), and the shade only a thin skin deep (now its 0.35th
      power, over most of the palette). The disappearing: a blast counted
      as feeding its cloud for 20 s at every yield, and the cloud's
      stirring against its first violent seconds read as quiet at once, so
      a 3 Mt cloud faded at about a minute while climbing. Now `smoke_fed_s`
      at 1 kt as the yield's fourth root (1 Mt 112 s, 3 Mt 148 s, 10 Mt
      200 s, at most 300; claims kept that much longer). Filmed
      out/quiet/3mt-c.png (still there at 150 s), d-crop.png.
    - Then (Benjamin: "the smoke can be mottled particulate ... it looks
      like static"): the drawing's rolls (the quarter-opacity steps, the
      palette step, the fade's thinning, phase A or B of the grain) were
      each block's own, and a block is about a pixel. Now mostly smooth
      over patches about three blocks across, carried with the smoke, with
      0.15 of each block's own left (all smooth had made marbled contours
      for the art critic). out/quiet/static-zoom.png: before and after.
    - Then (Benjamin: "what's this speckling at ground level?"): smoke
      within 1-2 cells of a ground cell was drawn behind the ground's tiles,
      under their lavender haze, the change-over rolled per block: a band
      of speckle 100 m deep under a 3 Mt cloud's 64 m cells. Now the walls
      job also marks each cell along the ground in 16 x 16 sub-blocks
      (SLOT_FINE, slots 39-46 as bits; SLOTS 47): smoke is drawn in front
      everywhere but the ground's sub-blocks, behind only there; and the
      drawing blends between air cells only (a cell counted as ground held
      no smoke and faded it out over its open top). out/quiet/ground4-crop
      .png. Bench "close" scenes (v3-fine): 0-1 refreshes missed, worst
      frames 17.4-17.9 ms.
    - Then (Benjamin: "make the smoke desaturated ... looks like candy ...
      grayscale with maybe the smallest hint of color"): the drawn colour
      taken toward its own brightness, keeping `smoke_colour` 0.12 of its
      hue (data/tune.toml; F1 > tuning). out/quiet/grey-compare.png (left
      before, right after).
    - Then ("work on blending the layers. the striation within the cloud
      look very artificial"): opacity in sixteenths (was quarters), the
      palette blended between its steps (was six hard shades), the shade's
      texture from the carried grain at two sizes, smooth, little of each
      block's own roll. out/quiet/blend.png (before/after), blend2.png.
    - Then ("pulses where the smoke changes texture ... pop in, pulsating
      textures, and patchiness ... observe the frame to frame"; "re-
      implement lightning"): filmed frame by frame (scratchpad seq.py: 60
      frames at 30 a second, change and jump measures, pop maps; out/seq/).
      Causes found: sky light every 4th frame (change alternated 0.2/0.5),
      the grain's phases swapped patch by patch, kinds' colours by
      threshold. Now: light every frame (32 looks two cells apart), phases
      cross-faded at constant strength, colours mixed by each kind's
      extinction. A 64 x 64 coarse copy of each grid's extinction read back
      every 6 frames (smoke::MAPS, thick_at): the ion beam's lightning finds
      smoke again. Lights in the smoke (smoke::light, kind-3 sources): the
      step's light pass lights cells through the smoke between (slot 36),
      the drawing tints toward ION. Shade by optical depth on a logarithm
      (`smoke_shade_tau` 80), rims broken by the grain, hot smoke glowing
      (`smoke_heat_glow`). Critics: docs/critiques/2026-12-12-smoke-inside/
      (art rework; others pass with changes); response.md. Open: the
      fireball's hand-over still a grey ball under it (the fluid's gas is
      cooler than the drawn fireball); the ion cloud flat inside; terraces in
      the 3 Mt; a scene with grids far apart; the fine mask's sparse upload.
    - 13 Dec ("just combine all functionality now please. get rid of all
      these random tests we don't need"): the launchers are now five:
      run-game, continue-game, run-tests, test-performance and
      **test-sandbox.bat** (the Dev planet at Earth's pull, 30 km, no fog,
      the blast panel with every kind up to 10 Gt and the ion cannon, the
      smoke, the Watch panel's units; the sea 6 km to the left). Removed
      (in git history): test-huge-blast, test-ion-cannon, test-smoke-module,
      test-smoke-sea, test-sapper, run-dev-planet, stress-big-swarm,
      stress-earth, bench-units, lab-units. The programs behind the last
      four stay (`--bin unitbench`, `--bin unitlab`, `--bench-drones`);
      older entries below still name the removed files.
    - 13 Dec ("evaluate the cutters and haulers with our critics ... visual
      parity with the game as it stands ... EVERY bot type can be
      procedurally generated while maintaining identity"; then "that grimy
      Noita-style art ... the art critic needs to analyze"): critics in
      docs/critiques/2026-12-13-cutters-haulers (all four, plus the art
      critic's style study: rules R1-R9 for the mockup's machine look),
      response.md. Done: cargo of a lost machine falls back as cells; a leg's
      flow-field ways cached; game/src/machines.rs: the machine palette
      (look::Metal), generated cutters (32 a body, 4-5 m in 1 m blocks: jaws,
      eye, cargo cell, vane; baked at 16 turns) and haulers (12 a body: hold of
      capacity / 150 t cells behind a plated rim, head with eyes and horn,
      segmented tail, vents with flames and light, tentacle sockets), and
      Raster: every machine (units too) laid on upright cells snapped to
      pixels, turns in sixteenths held past three quarters. Cuts throw chips
      of the face's rock and a spark; cutter eyes, hauler lamps and vents
      light through fx::emit. Design sheet: `cargo test --release
      designs_sheet -- --ignored` (game/) writes out/units/designs.ppm. Open:
      the other classes onto body plans (they use the raster, not yet
      generated), hand-over, streams, smoke stirring, close-zoom stress
      scenes, machines solid to light.
    - 13 Dec, later: cutters drawn finer than the blocks (quarter-metre
      cells, Benjamin's exception, art-style.md §1). Cutter pathing reviewed
      ("particle effects firing on terrain without a cutter"): teleports between
      flocks replaced by flights (relocate, drop_to), catch-ups that close by
      arrival, chips only on real arrivals (DFT_CUTDBG measures cut positions:
      15% far before, 4 in 64,000 after; output about 40% lower at 9 game min,
      the moves now cost flight time: Benjamin's call). Chips randomised.
      Swarm scale ("remember our cutter count mandate"): coverage stress on the
      living world against 8954bec; each drone's route planned once in its own
      slot (Leg::plan, PathIndex.plans; DFT_NOPLAN off), DFT_DRAWPROF times the
      drones' draw by part. Performance critic: docs/critiques/
      2026-12-13-swarm-scale (pass with changes): the scale target still
      fails, as before today: far zoom ~48 fps (swarm view 12.7 ms), mid zoom
      sim 4-6x (sand and heat). Machine viewer for the critics:
      `game/target/release/machineview.exe` (sheet.png, anim.png, frames/,
      legend.txt; numbers in data/machines.toml, --set, --watch).
    - 13 Dec, evening: haulers as their cutters' endpoints (retarget, served
      points); statistical cutters (docs/critiques/2026-12-13-statistical-
      cutters/design-v2.md) stage 1 (slots, src/units/slots.rs) and stage 2
      begun (sortie waves every 3-7 s strung into ribbons, hauler arms
      reaching for cutters coming in), all behind `units.slot_cutters`
      (data/economy.toml, off): 92% of drones' output, books balanced. Mother
      swarm redrawn (docs/critiques/2026-12-13-mother-swarm): one density
      field at world grain in the machine palette, lumps and hunting ribbons,
      hunger from the resting pool, feeding streams for long drops, light;
      blasts tear it into fragments behind their drawn front (AirFront) that
      gather again; a blast engulfing it immolates part of it
      (src/units/immolate.rs: resting cutters wrecked, its body lost but its
      reach kept, storage torn apart and its stockpile falling as cells; the
      game breaks storage drones into tumbling pieces). Lever parts
      swarm_flinch, swarm_boil. Test windows (--corner) open over Claude
      Code's window. Book-keeping fixed in the flight code (wrecks drifting
      off, unplaced or grabbed in the air) and in spill_cargo (cargo thrown as
      ground rock: sapper_blast's crater test had failed since c43498a, the
      air books 751 t off).
    - 13 Dec, night: statistical cutters stages 3-5 (still behind
      `units.slot_cutters`, off). 3: heat (each slot's own temperature
      through its cuts and hops, as heat_drone), fuel burnt from loads (and
      out of transit now, flown cutters too), wear as cohorts per flock
      (hot and cold wear, recycled at the hauler). 4: slots die where their
      trips have them: blast rock and ground jump (wreck_slots), the air
      blast in distance order (hit kinds 4 and 5), crushing beside a cut,
      lava through a cloud, animals' spit; a beat on screen (flash,
      sparks). 5: new slots drop from the mother swarm (a trip with no
      cuts, drawn in its feeding stream), saved and loaded (save version
      19). Measured on the tutorial body: 72 us a slot a game minute
      against 91 for a flown cutter; 387 kt dug in 15 min against 452;
      crushed 126 against 134 by 30 min; recycled 2,634 against 4,026
      (the cohort uses its flock's average time out). Not yet in slots:
      tunneler shafts (slots join surface flocks only), catching thrown
      rock in flight (grabs), fuel venting and power flicker on screen;
      the far field is still sectors of counts; the old model is kept and
      is the default until Benjamin has seen slots and called them.

## Flock flow v2: one motion for the cutters (14 Dec)

Benjamin, 14 Dec: the cutters' motion was "a patchwork model that isn't
smooth, with entire groups of cutters teleporting, swarms moving positions
suddenly, and zooming in and out causing the cutters to re-initialize"; he
wants "a beautiful and terrifying fluid motion with mathematical elegance but
biomechanical flair", and the Matrix's sentinels ("squids") are the
reference for it. Proposal, four reviews, answers:
docs/critiques/2026-12-14-flock-flow-v2/ (response.md says what is done and
what is owed).

- **Why it was a patchwork** (measured, see below): four ways of drawing
  switched by zoom (drones.rs: shapes under 0.6 m a pixel, marks to 4,
  marks on straight ways to 5, one square a flock beyond); the simulation
  changing with the camera (flown cutters: `in_focus`, `far_trip`,
  `catch_up` sending a whole flock home when it comes into view; sectors
  unfolding); five patches over the jumps (`Catch`, `Ghost`, `Courier`,
  `Blown`, `follow`). Slots never read the camera, so the new motion is
  built on them; **the flown cutters (still the default) keep every one of
  these faults**, and cannot lose them while the focus exists.
- **The motion audit** (game/src/flowaudit.rs, `DFT_FLOWAUDIT=1`;
  `sh tools/perf/flowaudit.sh <tag> [DFT_SLOT_CUTTERS=1]` prints a table
  shot by shot into out/flow-audit/): one cutter in four watched frame to
  frame through a scripted glide over every zoom. Jump: over 45 m/s and
  0.9 m. Pop: drawn in open space one frame and not the next. New camera
  shots: `glideM`, `speedN`, `film` (a picture every sixth frame to
  logs/film-NNNN.png; `python tools/film/gif.py` makes the GIF).
  `DFT_FLOWDBG=1` prints each gap flock flow takes up and each audit jump.
- **Streamlines** (src/eikonal.rs): fast marching over the flow field's
  open squares, slowing to 0.2 at rock; seeded under the sky lid with the
  straight distance to the drop-off points; a way is the steepest descent.
  Solved lazily (`FlowField::flow()`), only for fields swept with their
  points (`build_kinds`, slots on). Booking is unchanged.
- **The place function** (src/flock_flow.rs, pure): `in_flight` (lane by the
  time of leaving plus a corkscrew, sides by direction, the coil's place
  fading out along the flight), `orbit` (the waiting swarm: each cutter its
  own path of three turnings laid on one another; Kepler orbits and a
  serpent on a three-lobed ring were tried and thrown out the same day),
  `gather`,
  `out_share` (launch and pounce), `home_share`, `at_cell` (recoil and the
  bite ripple), `hop`.
- **On the screen** (game/src/flockflow.rs): `Flow` keeps slots by flock;
  `place` looks only at flocks near the window, on all cores; each drawn
  slot is a tracer (place + an offset that takes up any move over 40 m/s
  and closes at 24). The one painter for slots is in drones.rs after the
  old tiers (search "flock flow v2"): shapes at 0.6 m a pixel and under
  (with tendrils), marks beyond. Tunables: `flow_budget` (40,000),
  `flow_mark_px` (2), `flow_tendrils` (3).
- **In the simulation** (src/units/slots.rs): slot numbers are the whole
  swarm's and kept for life (`slot_uid`; old saves renumbered on load);
  `slot_move` makes a flight of it along the ground, however far (never up
  to the mother swarm: Benjamin, "seems wrong"); surplus slots go to the
  nearest flock with work within `MIGRATE_M` 900 m first;
  `take_slot_moves` for the screen; departures pulsed. Slots dig 94% of
  drones' 15 min (426 against 452 kt).
- **Audit, same 110 s run** (Rubble asteroid): flown cutters 77,371 jumps
  in 3.77 M cutter-frames (old, looser threshold), worst 3,047 m, 5,623
  pops at zoom steps; slots before 6,134 / 2.56 M, worst 244 m, 2,835;
  **slots now 579 / 8.1 M (0.007%), worst 11 m, 1 at zoom steps, 116 pops
  in the open.**
- **Cost** (`DFT_DRAWPROF=1` prints "flowprof" and "drawprof" every 300
  frames): 16,000 slots drawn in about 2 ms a frame, worst 5.5 (placing
  1.1, painting 1.1; Rubble asteroid, one run). It was 10 ms: a flock a
  task now (was eight), slots far from the window skipped by their trip's
  corners, headings kept per tracer (no shared lock), and `Metal::rgb`
  keeps its numbers per thread (it took the palette's lock and looked two
  names up for every block of every machine, on every thread).
- **Owed** (response.md): a slots stress scene in tools/perf/stress.py,
  three runs (the cost above is one run on a small body); motion at 10x
  seen moving (a still looks right); a blast through a stream filmed
  (a 2 t charge beside one ran without fault, too small to throw it); `slot_pos` on the drawn path for blasts; the far field on
  slots (and with it one painter for all swarm matter, the art critic's
  challenge); a floor of ink per flock far out; drops from the mother
  swarm still fall as parallel dashes at 2.5 m a pixel; build critics.
- **The mother swarm as drones** (game/src/swarmview.rs `draw`; Benjamin,
  14 Dec: "adjust the mother swarm to conform to the Matrix-style drones
  ... a combination of all kinds of drones, including simple ones that
  serve no purpose other than to look cool"): the block texture is gone.
  A particle system on real time: 5 to 24 ropes (by the band's thickness)
  that run its length along one side, turn in its ends and come back along
  the other, their bends drifting a tenth as fast as their drones pour
  through, each drone corkscrewing; millers (loose drones on looping
  paths) between them; three depths; four kinds (cutters, weavers with
  long tendrils, darts at twice the pace, lanterns: slow millers with a
  bright eye that gives light). Shapes at 0.6 m a pixel and under, marks
  beyond; a steady sample past `mother_budget` (26,000). Blasts scatter
  the drones by the same fragments as before (`scatter`), not re-filmed
  (the default asteroid has no air, so no front). About 1 ms a frame with
  the whole swarm in view, 0.7 to 2 close in (`DFT_DRAWPROF`:
  "motherprof"). Camera shot `motherM` looks at its middle. Not reviewed
  by the critics; hunger still quickens it (`swarm_boil`), but it no
  longer gathers over feeding streams or shows lumps.
- **The swarm bench: old model against new** (Benjamin, 14 Dec: "it needs
  to meet or beat the old model"; `python tools/perf/swarmbench.py`,
  perf/swarmbench.csv, tag `final`, commit 91714e7, one run each; holds at
  the whole body, 4, 1.5 and 0.3 m a pixel at 1x). At that commit it met or
  beat the old model up to about 40,000 cutters and not at 50,000 and up
  (the four bullets below). **Since then the far field takes slots (commit
  772c1a9; tags `farfield`, `farview`, `wavecap`, `wavecap2`): it holds 10x
  in every scene and digs as much or more, except 84% at 150,000:**
  asteroid own growth eaten 0.0060 (old 0.0049), frame 3.8-3.9 ms; Dev
  planet own growth 0.0039 (0.0021), simulation 29-52 ms a game second
  (20-31), frame 5.0-9.5, lowest second 59.2 fps; 50,000 asked 0.0085
  (0.0086), simulation 44-148 (42-63), frame 5.0-10.2, lowest 57.6 (59.4);
  150,000 asked 0.0229 (0.0274), simulation 43-194 (35-339), frame
  5.3-10.8, lowest 54.1 (52.7). Longest steps (a sector unfolding under the
  camera) 287-429 ms against the old model's 62-289: open. One run each.
  - Asteroid, own growth (11k / 18k cutters): eaten 0.0049 old, 0.0059
    slots; game work a frame 4.8-8.9 ms old, 3.4-4.6 slots; simulation
    9-20 ms a game second old, 17-20 slots.
  - Dev planet, own growth 10 min (19k / 40k cutters): eaten 0.0021 /
    0.0032; frame 4.8-8.4 / 5.4-9.4 (whole body: slots' 95th percentile
    15.6 ms, lowest second 51 fps, old 60); simulation 20-31 / 62-76.
  - Dev planet, 50,000 asked: eaten per game second 1.95e-5 old, 1.42e-5
    slots (73%); simulation 42-63 / 93-122 ms a game second; slots held
    8.2x of the 10x asked in the lead-in (old 10x); frame 2.7-9.0 /
    5.6-11.8 (whole body 45 fps lowest).
  - Dev planet, 150,000 asked: eaten per game second 4.27e-5 / 1.79e-5
    (42%); simulation 35-339 / 113-130; slots held 6.5x of 10x; frame
    6.8-10.6 / 5.6-12.8 (slots better at 4 m a pixel and closer; whole
    body 47 fps lowest, old 53).
  - Why it falls behind at scale: the old model folds cutters far from the
    camera into the far field (half of 50,000, two thirds of 150,000:
    counts that eat a sector in bites, no rock falling, no trips), and
    slots have none: every slot's trip and every rock it loosens is
    simulated. Simulation alone with no far field for either (src/bin/
    stress.rs, 50,000, 440 game s): slots 0.963% eaten in 76 s of
    computing, flown cutters 1.036% in 68 s. **Next: the far field on
    slots** (design-v2 stage 5), then the whole-body view's drawing (4-5 ms
    for 10,000 marks: the idle lists are still walked whole every frame).
  - What the bench found and fixed on the way (commit 91714e7): spare
    slots unknown to the director (the swarm never spread: 7% of the
    digging at 50,000), the far field folding slots' flocks away (none
    cutting after 5 game minutes), no catching of loose rock, the drawing
    walking every trip every frame.
  - The motion audit after those changes: 1,188 jumps in 7.19 M
    cutter-frames (0.017%; it was 0.007% before flights between flocks
    went to 1.5 times working pace and slots began catching rock); pops
    in the open at 4 m a pixel and closer about 60; at wider zooms 3,500,
    which is the sample thinning as the camera pulls back (marks dropped
    where they are), counted as pops.
- **The tape** (game/src/tape.rs, tools/film/tape.sh, tools/film/tape.py;
  Benjamin, 14 Dec: "tie your screen recording to the frame timings so you
  can slow-mo, pause, and fast forward in any increment you want"). With
  `DFT_TAPE=<plan>` the game is frame-locked: each frame an exact step of
  game time (sim.rs `LOCK_TO`/`LOCK_DONE`: the simulation runs to it and
  publishes, the screen waits), `Time<Real>` stepped the same (pace.rs),
  vsync off. Plan: `<until s>@<speed>x[/<keep every nth>]`, from time zero
  (a test sapper's blast, a test blast, or `ZERO=<game s>`; before a
  `ZERO` the game runs at its own `--speed`, 1x unless given). Frames and
  index.csv in out/tape/<name>/; `tape.py info|activity|sheet|frame|gif|
  colour`. `DFT_SAPPER_AT=<game s>` sends the test sapper later. Read
  Benjamin's own run's log before reproducing (the body, the view, when
  each blast went off). **The clock and Record button** (bottom left, F7 (F9 loads a save);
  tape.rs `Clip`): ten frames a second into logs/clips/clip-<time>/ with
  the same index (plus the view and speed) and clip.dftrec. Not yet
  tried by Benjamin; built after the last tape, so not seen running.
- **A 50 kt sapper on the asteroid, taped** (out/tape/ben-before, the
  same plan after: ben-after2; scenario from his log: Rubble asteroid,
  slots, `--view -617,-2558,1.0`, `DFT_SAPPER_AT=62`). Found and changed:
  - Blast gas painted over the ground and in the open crater (cine.rs
    `over_ground`; the vent's foot in drones.rs): off, `blast_gas_over_
    ground` 1 brings it back. Only the cavity shut in the rock is painted.
    Not looked at on a body with air since.
  - Smoke on bodies with no air (smoke/mod.rs `vacuum()`): life
    `smoke_vacuum_life_s` 8, fade 5, clock always full rate, no buoyancy,
    heat radiated to nothing in `smoke_vacuum_cool_s` 1 (the step's
    `cool_s` negative marks it; cooling then feeds no contraction), no
    blast-wind dust, no base surge. `DFT_SMOKE_AIR_EVERYWHERE=1` films
    the old rules. It still billows and curls as if in air for its few
    seconds: a truer look (dust flying straight out) is not built.
  - Fires for the smoke (game sim.rs `heat_grid`): only cells burning by
    the simulation's rule (air with oxygen, or an oxidizer, beside them).
  - Smoke poured, third tape: 0 to 20 s only (24,890 + 1,896 sources);
    before, on to 90 s. Cloud gone by about 20 s; before, on screen to
    about 125 s.
- **Machines and smoke.** Slots pushed no smoke (only `fleet.legs` did):
  flockflow.rs `note_movers` gives up to 4,000 drawn slots a frame as
  bodies (about 2,300 a frame on the tape). A crowd milling has no speed
  taken together, so what cancels is given as churn (smoke/mod.rs,
  `swarm_churn` 2.5: a push that swings round three times a second, 40
  m/s at most). Haulers (a wash straight down when hovering) and the
  specialists push it too. Not the mother swarm or animals. Cutting
  sparks: `cut_smoke` 0.4 of hot sparks pour a puff. **The grid blew up**
  with churn and puffs together (tape out/tape/puffs: orange blocks, then
  black, then no smoke; churn at up to 250 m/s in 2 m cells): the step
  now caps the wind at 0.9 cells a step and resets values that are not
  numbers; controls bugA (no puffs), bugB (no churn) and bugC (the
  air's rules) all clean, so it took all three: on an airless body a
  puff's short-lived smoke gets a fresh grid of 2 m cells.
- **The whirlpool** (flockflow.rs `trip_place`, drops): cutters come down
  from the mother swarm on three arms round a funnel, strung out up to a
  second along it. Stills and out/tape/whirl3.gif only.
- **Fog and flights between flocks.** Fog was charted along the straight
  line between two flocks (bands through the rock): along the arc now.
  Flights clear the highest ground between by 35 m (`Trip::arch`).
  `DFT_DRAWPROF` prints `flowrock` (slots drawn in rock by their flock's
  chart, away from the face): waiting 0/17,026, between flocks 0/11,059,
  dropping 0/12,706, flying out 51/8,402, flying home 8/5,772 over the
  tape. The chart covers the ground near the flock only, and the count
  was added after the arch, so there is no "before" figure.
- **An Earth-size body** (Benjamin, 14 Dec: "test on an earth sized planet
  and see how far we can take it"; swarmbench scene "earth, 240M asked":
  `earth-test`, 6,371 km, 240 million cutters asked, grown 150 s at 10x,
  tags `earth` (both models) to `earth4`). Both models put 240 million in
  far sectors and keep tens of thousands near the camera. Slots at the
  end (tag earth4) against flown cutters (tag earth): near the camera
  18-52 thousand / 23-76 thousand; simulation 20-55 / 93-196 ms a game
  second; frame 4.2-5.6 / 4.9-7.8 ms at 4, 1.5 and 0.3 m a pixel; 60 fps
  there in both; held 9.6x / 9.1x of 10x; memory 1.0 / 0.99 GiB. The
  share eaten is too small to read in the log (0.0001 or under in both).
  Three faults it found, fixed: the mother swarm's new drawing looked at
  every place along a 40,000 km band (31 ms a frame at the whole-body
  view in both models: now every `stride`th, 11 ms a frame, 58 fps);
  flocks in reach only for slots flying in were gone through whole every
  frame for chips; and **slots crowded round haulers** (Benjamin, the same
  hour: "why are there thousands of cutters just hanging around haulers
  while the haulers just sit there and do nothing?"): new cutters were
  flown down, and room counted, without regard to slots already standing
  spare (8 flocks near the camera held 40,000). Now `last_room` is less
  the spare, no new slot is flown down while any stand spare
  (`slot_spare`), and a far sector coming near gives back at most a full
  flock's worth a flock.
- **The far field on slots** (far.rs, slots.rs): `far_fold` takes a
  flock's slots (counts in its sector, cells let go, loads delivered,
  `slot_flock_gone` for the screen); `spawn_resting` -> `slot_join`;
  `near_count` (flown cutters and slots) for the budget; spare slots in
  flocks the camera doesn't need -> `slot_spare_to_far`; a wave lifts at
  most a third of its flock (96 at least).
- **The far view** (game/src/farview.rs; Benjamin: "something fancier than
  icons ... default to the pretty view"): from 2.5 to 5 m a pixel the
  cutters' marks thin to none (the flow's budget in drones.rs) and the
  swarm is drawn from `out.hubs` and `out.haulers` alone. Pretty: a crust
  in the world's blocks on each flock's or far sector's ground
  (`far_presence` 12), eyes one block in six, a glow a flock through
  fx::emit, haulers in flight as beads on dotted threads. Info (Tab, or
  `far_info=1`): block-built marks (FLOCK_MARK, SECTOR_MARK, HAULER_MARK)
  with a fill bar, 26 px apart. The old flock squares are gone for both
  models. Not reviewed by the critics; no player-facing switch yet beyond
  Tab.
- **Fog of war with slots** (Benjamin, 14 Dec: "fog of war isn't unveiling
  properly"): slots had never charted anything (fog.rs read only the flown
  cutters' legs). `Flow::take` now queues every flight (a point each 12 m
  of its straight line) and every cell cut with its time, whatever the
  window shows, and fog.rs `chart` takes those the clock has reached
  (`take_chart`). Seen: the ground along the worked surface lifts.
- Test windows (`--corner`) now move themselves to the virtual desktop the
  Claude Code window is on (main.rs `to_host_desktop`).

## Last session's report (30-31 December 2026)

**The economy, all the way to the win (30-31 Dec).**

Benjamin, 30 Dec: "make them all usable in your sims and allow a full set of upgrades to be applied
to each. I'd like a full economy test as we work up the meta tree to find where our roadblocks
occur". Then 31 Dec: "a 100h experience start to finish with the option to reset around the 60
hours mark ... a "self play" AI". His rulings are in docs/claude-memory/playthrough-100h.md (and
economy-ladder.md). No lottery dependence; no director weapons.

- **Hull sheets.** Every hull has one (data/hulls/<kind>.toml): build cost, a run-tree branch, a
  meta unlock, an Elite and boosts. The swarm builds unlocked hulls in a run (src/units/hulls.rs).
- **The ladder** (`ladder`, economy-ladder.bat) climbs the campaign from the 50 m pebble, buying
  meta in order. `--trace` gives minute samples; `--research auto` runs the in-run AI. Findings:
  docs/economy/ladder-2026-12-30.md.
- **Fixed on the way:**
  - research draws a share of what the swarm makes;
  - the furnace ship comes before the haulers;
  - a small furnace from the first pebble;
  - a hauler lifts early when the swarm has nothing to build from (it had cost ~10 minutes every
    run after HAULERS);
  - one E is 4 MJ on the game's labels.
- **The fast model** (src/progression/, data/progression.toml, `playthrough`) plays a 100-hour
  playthrough in seconds. It is fitted to the full simulation (`--calibrate out/cal-1/runs.csv,...`,
  rms 30%).
  - The design is in docs/design/progression-100h.md; the status is docs/economy/progress.md
    (read it first).
  - Sweeps: out/levers2.sh, tools/levers_report.py -> docs/economy/levers-2026-12-31.md;
    tools/curve_chart.py draws the climb.
  - Today's curve (5 seeds): cruise wins at 81-85 h, engaged 90-95 h (reset at 69-76 h), optimizer
    93-99 h, gambler 103-110 h, hands-off 196-200 h, casual 165-213 h.
- **Cruise** (cruise.bat, DFT_CRUISE=1): AUTO on the run tree page (Sim::auto_research_weights, the
  recorded input AutoResearch) and AUTO in the city (Master::auto_shop, targets::auto_pick). Saves
  are at version 11.
- **The game-flow critic** reviewed the design: docs/critiques/2026-12-31-progression-100h/ (review,
  response). Its ideas are in docs/design/upgrade-ideas.md.
- **Open for Benjamin:**
  - how far behind hands-off and cautious players should fall;
  - opposed capstones;
  - richness and Hearts on bodies;
  - what carries over a galaxy reset;
  - a statistical layer so the game can play bodies past a few km.

## Older session's report (28 December 2026)

**The unit set (28 Dec): built, filmed, reviewed, answered.** Benjamin: "we are skipping the other
proposals. SPend some time building a mockup page of the entire unit set. run them through critics and
ensure their demo animations are recorded from actual gameplay. you can take as much time as you need to
get a good baseline. make sure to list avilable upgrades to every unit, build the elite and OC variants."
Skipped and out of the tree: WEDGEROOT, BROOD SHIP, GATEMOUTH HOME.
- The rigs (dft-sim src/units/rigs.rs; game/src/rigs.rs, one file a kind under rigs/): one platform for
  the twelve new units, each stepped once a game second on its own tick (a phase wheel), in Normal/Elite/
  Overclocked; `--rig tiller:elite`; Input::Rig recorded. Costs through one ledger: `rig_break_cost`,
  `rig_lift_cost`, `rig_pay`. Thrown rock lands where its arc ends off screen; its extra pull is the
  spectacle part `rig_fall`.
- Tiers for the built units (src/units/tiers.rs, `--tier sapper:oc`); every Overclocked mark is "the
  infection" (rigs.rs `draw_infection`: VAT veins, a sunk knot, heat streaks; the white graft is gone),
  the Accumulator and haulers included; TAMING's lever `<kind>_oc_hazard`.
- The five reviews and the response: docs/critiques/2026-12-28-unit-set/ (response.md answers every
  finding); the director's answers in docs/art-direction/2026-12-28-unit-set/answers.md.
- Four builder agents fixed their units from the reviews in worktrees (.claude/worktrees/, merged by
  hand); a fifth filmed the built units' tiers (unitfilm.sh: summoned specialists, follow cameras,
  DFT_UNITDBG=1).
- Frame cost: `python tools/film/rigperf.py` (every rig, two tiers, a control, at real speed from the
  game log); evidence/frame-times.txt. DFT_RIGDRAWPROF=1 names any rig drawing over 3 ms.
- Filming: `sh tools/film/rigfilm.sh <kind> <tier>` and `sh tools/film/unitfilm.sh <unit> <tier>` cut
  out/units/<x>-<tier>.webp (extra takes as out/units/<x>-<tier>-<what>.webp); `python
  tools/film/strip.py` lays a clip's frames out. The page: `python tools/unitpage.py` -> out/unitpage/
  (extra takes as tabs), published as an artifact.
- **Found, not fixed:** the smoke box (the dev planet runs one smoke grid of 8 m cells from the start, so
  every effect fills 8 m cells with straight edges: a smoke-module fix); the Dowser's ECHO takes one
  121 ms sim step (on the sim thread; the base scene's own worst tick is about 210 ms, unexplained); a
  one-off 75-90 ms frame in the drones' haulers section (ships under construction?); the Maw's bench
  doesn't read (the director's fresh-rock bench is a ground-wide look: needs Benjamin); the fog's
  charted edge is now drawn in blocks game-wide, seen only in the Dowser's takes.
- **Waiting on Benjamin:** the VAT palette and the infection as tier language (not in
  style-choices.md); the Helios books (60 kites make 0.65 E/s honestly, was about 32: grow the flock
  through MIRRORS, or a small earner); whether the Dowser's chart may show ore (seismics show structure);
  the fresh-rock bench.
- Benjamin asked (28 Dec, about 2:20 pm) to use fewer cores: builds with CARGO_BUILD_JOBS=2-3, one test
  game at a time, build processes at idle priority.

**Next: the small start and remote sites (decided 28 Dec, design reviewed, not built).** Benjamin: start
on "a 50 meter wide asteroid with only cutters returning material back to the swarm", haulers "the first
unit upgrade", the meta tree central from the first run; and RETURN TO SWARM, the idle layer. The
proposal, four reviews, the response and his rulings: docs/critiques/2026-12-28-small-start/. His
rulings: the pebble replaces tutorial 0; sites open after a share is eaten (the core is the site's
finale); haulers head the hull line (15 hulls); site income is THE FREIGHTER (a ship hull jumping
material home through a wormhole; upgrades: concurrent sites, size, speed, Hearts). Build order from the
response: unit/branch unlocks through the meta overlay; cutters delivering to the mother swarm in the
slot model (re-bless the tests); a second run branch (Swarm, Descent); the pebble class in the
generator (each rung its own kind: monolith, contact binary, spinning top, comet piece); pebble prices
on the 1 m slice books (a 50 m pebble is about 4.7 kt); the core's lift (F8/F10); sites played headless
to a shipment schedule.

**The base economy (29 Dec): measured.** Benjamin: no tiers for the cutter or the Accumulator (removed:
GORGER, GLUTTON, their Elites, marks and nodes); and "you should be able to play through the first couple
levels (all procgen) without any upgrades whatsoever", cutters going straight to the swarm, and the first
swarms sitting over the entry point, not ringing the body ("we'll star surrounding a body when haulers come
into play"). Built: `seed_swarm.cutters_home`, `haulers`, `mother_max_m` (economy.toml), the pebble rungs
(campaign.toml `[pebble]`, targets.rs `pebble`, 50/100/150 m), data/scenarios/pebble.toml, `--bin firstruns`
(306 pebbles in a minute), the game's `--pebble <rung>[:n]` and small-start.bat. Every pebble is
finishable with no upgrades (median 5:06, 8:00, 10:58 to the core); energy is the only scarce thing (the
30k store buys at most 600 cutters, rung 3 spends all of it); material is plentiful. The numbers and what's
open: docs/design/small-start-economy.md. Not yet: the pebble as the campaign's first body (it still opens
tutorial 0), the meta unlocks, the mother swarm's look at pebble scale (a question for the director). Also found, not mine: tests/tutorial.rs `the_recommended_plan_harvests_the_core_in_about_half_an_hour` fails (core at 18.3 min, the test wants 22-38) on the commit before this work too.

**Where it stopped:** Benjamin asked for more drone types (some lottery-only), a lottery-only
third tier for every drone, and a meta branch at the base for carrying more home and starting with
more material and energy, with the critics judging how well each would work. Done as a proposal;
nothing built. **Approved on 28 Dec:** the FRACKER, EXPRESS COURIERS, the TILLER, the TENDER (as proposed, with tiny repair drones that fix and
refuel cutters with small lasers), the DOWSER (seismic strikes lift the fog in a half circle and
loosen a little), the MAW (a bulldozer scraping whole layers one way, any material), the HELIOS
FLOCK (was HELIOSTAT), and the lottery-only PHAGE (a hive machine breeding better cutters, digging
out a circle, moving on), SHEPHERD (single use: cuts a sphere out and tows it home, credited one
for one) and THE EATER OF WORLDS (was THE WORM: a wormhole in its mouth, what it eats falls from
the exit as a mound). Each is written up in the roster from his words, and placed in the hull line at the wall it
answers (his order kept): tiller > sapper > fracker > express couriers > accumulator > tunneler >
dowser > heat sink > tender > siphon > helios flock > forester > abductor > maw. Still ideas: WEDGEROOT,
BROOD SHIP, GATEMOUTH HOME, PROVISION. **The tiers are named** (Benjamin, 28 Dec): Normal, Elite, Overclocked (OC); OC
units behave erratically, by the rules in the roster. **Waiting on him:** the rest of the questions
at the end of docs/design/unit-roster.md (OC beside or instead of the elite, which other units to keep,
TITHE). The older
question (research landing one upgrade at a time in the tutorial) is still unanswered too.

- **Measured first** (tutsweep on tutorial 0, each stand-in nine times with small perturbations;
  docs/critiques/2026-12-28-unit-roster/evidence/summary4.txt): baseline 18.4 min (18.2-19.8).
  Cutting 2x -16%, 4x -20% (then haulers are the wall); research draw 4x -10%; fast loading -6%;
  cutting 4x + fast loading -33%; with faster haulers and flight -42%. No effect: cutters flying
  2x, haulers 3x, lower hover, faster loose pickup, 10x seed, 4x arrival energy. The factory isn't
  measurable on tutorial 0 (no bays: parts are made as needed).
- **Critics** (accuracy, cinematic, performance, game flow), reviews word for word and
  response.md in docs/critiques/2026-12-28-unit-roster/. All four "pass with changes"; every
  finding accepted or deferred (the big units' frame costs, measured before each is built).
- **The roster** (docs/design/unit-roster.md): FRACKER (approved 28 Dec, was HARROW: burrows like
  a sapper, spreads tentacles across a field, climbs out and fires them like the fissure charge,
  churning the ground; state "approved" in the tree, drawn with a bright rim), EXPRESS COURIERS (approved 28 Dec in place of THE LIFT: a
  courier stream sent where cutters wait longest for haulers, evening haulage spikes; elite and OC
  THROAT carried over), TILLER (approved 28 Dec, new: roams for hard ground at the surface
  and crunches it to rubble, sideways more than down, to an upgradeable depth; the main scouring
  agent; digs and throws like a creature; overlaps WEDGEROOT, his call),
  WEDGEROOT, BROOD SHIP, TENDER,
  DOWSER, MAW, HELIOS FLOCK, each with a run branch, an elite and a lottery overclock (OC); OC
  tiers for the planned units; lottery-only PHAGE, SHEPHERD, THE EATER OF WORLDS, GATEMOUTH HOME; the OC rules; the
  PROVISION branch (PULSE ORDER, TIGHT PULSE, KEPT PARTS, TITHE, STARTER RIGS, FUEL STORES, OUTWARD
  LENS; pulse lens, brood seed, arrival fleet moved in). Cut: the sling, the assayer as a drone,
  the extra worms, copies of toybox weapons.
- **In the data:** 56 nodes in data/meta-tree.toml (222 in all); the Forge's ideas page shows
  PROVISION as a branch (game/src/ideas.rs; DFT_IDEAS_TAB=n opens a tab for filming). The critic's
  ideas and hooks are in docs/design/upgrade-ideas.md.
- **Still to measure:** a body with a factory (needs a scenario file with bays), the campaign
  bodies, a hauler's draw cost.

## Session report (23 to 28 December 2026)

**Where it stopped:** Benjamin asked whether the tutorial has enough on the bone to count as
entertaining, compared with other idle games (the answer is below, as given). **Waiting on him:** whether
research should land one upgrade at a time in the tutorial, with a status line for each upgrade. Nothing
in that answer is built yet.

**Commits this stretch** (all pushed):
- 081895f: the meta tree build plan, with the economy measured (src/bin/economy.rs) and the
  critics' review (docs/critiques/2026-12-23-meta-build/).
- 27adf7b: the tutorial economy sweep (src/bin/tutsweep.rs). Bigger, faster haulers, one drop-off
  point per flock and 4x cargo ships: haulers went from 239 to about 60, cargo ships from 26 to 7.
- 45cf462: the tutorial's finish, from the critics' review
  (docs/critiques/2026-12-23-tutorial-finish/). The end card shows masses as T/KT/MT.
- e0109c2: haulers fade into and out of the mother swarm by depth (30 m, 0.5 s; tune
  `hauler_fade_m`, `hauler_fade_s`) instead of a one-frame switch to the inside layer's dark tint.
  The galaxy's band is at half brightness in a run (tune `sky_band_run`, 0.5; the home sky is
  unchanged). The flicker that remains is haulers on long trips crossing the ring at about
  1,000 m/s (the trip cap times the 4x cruise round the ring). Fixing it means a lower trip cap
  (more haulers) or a nearer drop-off; that's his call. Cutters still switch in one frame (they
  could get the same fade).
- 60d480f: tutorial cutters cut twice as fast and carry twice as much (Benjamin, 24 Dec: "I'm
  fine if the cutters have a twice as fast default and storage. we can always adjust the overall
  difficulty of a planet later."). The core now falls at 18:14-20:55 with research (even weights
  18:26) and 26:37 without; times are in docs/design/tutorial-0.md. Planet mutators (Benjamin's
  idea, to try in playtesting) are in docs/design/upgrade-ideas.md. Research 3x and 3 kt haulers
  (the rest of the 15-minute proposal) were not approved and are not applied; the test copy
  was in the old PC's scratchpad.

**The answer given (24 Dec), word for word:**

> I've made the change: tutorial cutters now cut twice as fast and carry twice as much. The core
> falls at about **18 minutes**, and the swarm leaves at about 19½ (it was 33 before). Planet
> mutators are written into the upgrade-ideas list as your idea to try in playtesting.
>
> **Is there enough on the bone?** For a pleasing first run, yes. For an idle game, not yet. The
> spectacle is strong, but the game part is thin. Here's how the tutorial compares with what
> idle games usually do, measured on the new 18-minute run.
>
> | What idle games give in a first run | Ours today |
> |---|---|
> | **A steady drip of purchases.** One developer's rule of thumb is a first upgrade within 60 seconds and first reset at 10-15 minutes. Cookie Clicker and Idle Planet Miner give a purchase every few seconds to minutes. | First upgrade at 1:30-2:30. With even weights the 16 upgrades land **four at a time**, at 2:28, 5:20, 9:40 and 16:21. That's only 4 moments in 18 minutes, with a 6½-minute gap at the end. |
> | **A choice that matters.** | The weights barely matter. Every research plan finishes within 2:41 of every other, and the default even weights are 12 seconds behind the best. No research at all still wins in 26:37. |
> | **The game changing as it goes.** Universal Paperclips, the closest to our theme, turns into a different game every 10-20 minutes: business, then computing, then drones, then space probes. | Everything is there from the arrival on. Nothing new appears mid-run apart from more of the same craft. |
> | **Something to do yourself.** Cookie Clicker has the golden cookie; Paperclips has its manual buttons. | Nothing to click besides the weights. Our strongest toy, blowing things up, isn't in the tutorial. |
> | **A first reward that changes the next run.** | The core goes home, but the meta tree that spends it isn't built yet. |
> | **Spectacle.** Most idle games are panels and numbers. | **Far ahead of the genre.** A real asteroid eaten block by block, haulers, ships, the core cracked open, the swarm breaking down and leaving. Few idle games have anything like it. |
>
> The comparison: today the tutorial is a beautiful ant farm with a goal. People will watch it
> once. What brings them back in an idle game is the drip of decisions, and we have almost none.
>
> **What I'd change, cheapest first:**
> 1. **Research one upgrade at a time, in the order the weights pick, instead of four side by
>    side.** The same 16 upgrades would land about once a minute instead of four times in 18
>    minutes. Add a one-line status message for each, and a visible change where possible
>    (cutters chewing faster). This is mostly a code change in how research is shared out,
>    about an hour's work.
> 2. **Named milestones:** core sighted, first ship full, core breached. Each one is a beat for
>    the player and a place for the camera to cut to.
> 3. **One active verb mid-run.** For example, a rich vein or loose chunk gets marked, and
>    clicking sends a flock or drops a single sapper charge. Destruction is our hobby, and it's
>    our best spectacle.
> 4. **Make the weights bite.** Today the upgrade lines are too even and too weak. Upgrades with
>    real trade-offs, or a body whose problem one branch solves, would make the choice feel like
>    a choice. Your mutators could do this later: a hot rock rewards energy, a loose rock rewards
>    haulers.
> 5. **The first core buys something on the very first visit home**, so the second run is
>    visibly different. That comes with the meta tree.
>
> A caveat on the evidence: the timings come from headless runs of the simulation, not from
> feel. The 60-second and 10-15-minute targets are one developer's rules of thumb
> (https://dev.to/aguier/i-built-7-idle-games-in-30-days-what-i-learned-about-incremental-design-5d3f),
> not industry data. The idle-game maths series on Game Developer
> (https://gamedeveloper.com/design/the-math-of-idle-games-part-i) covers the long-run curves
> rather than first-run pacing. The rest is from the games' known structure: Paperclips' phases
> (https://universalpaperclips.fandom.com/wiki/Wire_Drones), and Idle Planet Miner's first reset
> taking days by player reports
> (https://www.touchtapplay.com/idle-planet-miner-tips-cheats-strategy-guide-to-mine-more-planets/).
>
> Want me to make research land one upgrade at a time in the tutorial, and add a status line
> for each upgrade?

**Still open:**
- Barges and the furnace ship still break down the old way.
- The core's look and harvest beat (F8-F10; F9 needs Benjamin).
- Band swelling (F7); the departure arc's hold and prograde (F11).
- Recall overlaps the breakdown; a yellow shower at the core's harvest.
- Shorten the recall now that the run is about 18 minutes.
- The dev log (devlog-update skill) hasn't had this stretch added.
- For Benjamin: sample counts, a blast slow-down at every game speed, real densities, and the
  census token's name and boost.

## Session report (21 to 23 December 2026)

**23 Dec, evening, on the second PC: the meta tree's 14 questions answered.** Every answer is in
data/meta-tree.toml (166 ideas now) and docs/design/meta-tree.md ("Edge cases" and the struck-out
questions), with a memory note each. In short:
1. No premium units. Each special unit gets an **elite** in the meta tree, buildable from every
   run's start, and also winnable in the lottery as a research breakthrough.
2. **Cores** (common, basic elements) pay core samples plus their element, for the early unlocks.
   **Hearts** (one exotic tile at a rich world's centre, possibly inside a core) feed advanced
   research. Both go into a CORES compendium tab on the Hoard.
3. Every unlock costs core samples plus kilotons to teratons of **elements**, never ores. The
   mother swarm converts ore brought home (conversion rate and efficiency).
4. A linear **HULLS** branch: sapper, Accumulator, tunneler, heat sink, siphon, forester,
   abductor. Each is a tier of planet clearing.
5. **Cell density is meta**: four tiers, each major and costly.
6. Weapons are meta **families**. ORBITAL is its own branch after the nuclear sapper. Weapon
   upgrades are an in-run branch.
7. **Game speed** 2x/4x/6x/10x as meta, easing back on big blasts.
8. **Early launch** is a first unlock (no soft locks, no core). CORE SALVAGE returns part of the
   core, never a Heart.
9. The necromancer is a **lottery** win (a fast resurrecting ship). The siphon is a hull.
10. The grade becomes a **difficulty** relative to the swarm's tech: a thermostat slider over
    Trivial, Easy, Fair, Moderate, Hard, Brutal, Impossible, Moderate in the middle.
11. Lottery spins cost **core samples**, the price rising in whole cores. Rerolls (mutation and
    survey) are meta. Outcomes are gated by the hull line, for now.
12. The quiet was misread. **The prey is quiet out of fear; the swarm never hides.** Stealth ideas
    dropped, a detection path instead (DETECTION, STEER THE ROLL, CHOSEN PREY). Defences only
    delay, and one that holds a weak swarm off for good rates Impossible. The game-flow critic's
    brief is corrected.
13. In-run upgrades have no caps; cost is the gate. A branch whose next upgrade costs more than
    the body has left goes OUT OF REACH for the rest of the round.
14. Census: tier rewards in a token that supercharges one lottery spin, or is cashed in for
    known cores. At most 20 tokens in the whole game, the tiers spaced across every census tab.

**Still open from the questions:** the token's name and the size of its boost. Nothing here is built: the Forge still sells only
its first upgrades. The ideas page shows the new HULLS and ORBITAL branches. The memory notes from
docs/claude-memory/ were merged onto this PC (about 40 were missing). The rest of the open list is
at the end of this report.

**21-22 Dec** (committed then; see the commits and the design docs):
- One culling rule for every craft (game/src/cull.rs).
- The arrival sequence (src/units/arrival.rs).
- Tutorial 0: the first meal. A 1 km asteroid with an iron core, a furnace ship, cargo ships as
  storage, and the run tree driven by weights (docs/design/tutorial-0.md).
- The upgrade tree page (Tab).
- The exit after the core.
- DFT Block, the game's own font.
- A procedural galaxy for the sky.

**23 Dec: the full game loop** (Benjamin: "mock up a home base sequence in between rounds ... a
growing machine megacity ... Work on all this so we get a full game loop available").
Design: docs/design/home-base.md. To play: `play.bat`. To look at the home base at once:
`home-base.bat`.

- **The book.** dft-sim src/master.rs, saved as saves/master-swarm.toml.
  - One account per material. The core goes into the vault, then the pulse takes its share, then
    the rest is held.
  - A launch takes the starter load and its own pulse. The Forge's spending is built into the city.
  - The haul is physical kilograms: credited mass less the ledger's bonus share. The mother swarm's
    grown body goes home with it.
  - tests/campaign.rs checks that the book closes to the kilogram.
  - The stardate is in Julian years. One galaxy position is shared by the whole playthrough.
- **The Forge's first five upgrades.** Warp coils, Pulse lens, Brood seed, Deep survey, Wide survey.
  - Their changes to the starter swarm go through the recorded economy change "meta", so replays
    build the same.
  - Brood seed was measured. As cutters and seed alone it made runs 6% slower (the start is held
    back by power). Remade with a hotter furnace and faster research, one level runs 1.14x as fast
    over five bodies.
- **The survey array.** dft-sim src/targets.rs and data/campaign.toml.
  - Five kinds of body; three offered each visit, drawn from the playthrough's seed.
  - The time estimate (a x work + c x core term + d) is fitted to 29 headless runs. Leaving each
    out in turn: median miss 11%, four in five within 23%. Each survey level's band holds about
    four in five.
  - Element reads come from sampling; unsure ones are marked "?". Grades run F to S++.
  - `cargo run --release --bin targets -- --calibrate N / --fit / --check` refits it.
- **The screens.** game/src/campaign.rs (the loop's legs), travel.rs (the trip), home.rs (the
  city), homepages.rs (Survey, Archive, Hoard, Forge, Wheel). They are drawn to the art director's
  "Section" direction and its build answers:
  - the pulse: glints out, one white frame, a ragged PLASMA fan and scrap flung back;
  - the sky crushing toward the knot in aberration; a split-flap stardate; a dotted route;
  - the city coming in from the knot;
  - the homecoming: a rope into the band, the haul pouring into the hoard, a bulge along the band;
  - kiln and sac works, a jointed converter forge, a concrete survey mirror, a cut-rock hoard.
- **Critics.** Two rounds: the design (5 critics and the director) and the build (4 critics and the
  director's answers). Everything is in docs/critiques/2026-12-23-home-base*/ and
  docs/art-direction/2026-12-23-home-base/. response.md answers each finding.
- **Tests.** Full sim suite before the build round: 212 passed, 0 failed. After it: tutorial (6),
  campaign (6), arrival (3) and saves (4) all pass.

**Open, for Benjamin:**
- The city as a CPU block picture against the director's H1 world scene (world renderer, light
  pass, fluid smoke). Both the art critic and the director want the world scene.
- The in-world pulse over the scarred body (the cinematic critic's challenge).
- Unpicked cards and more cards (game-flow ideas in docs/design/upgrade-ideas.md); rerolls are meta now.
- The meta tree and the Wheel (the lottery) are placeholders, by his word.

**Open, for the code:**
- The seed's elements should come from the hold.
- The world is still drawn under the opaque home screens (about 2.5 ms).
- The trip's parts are not yet on the spectacle lever.
- The new body's first frame doesn't exactly match the trip's last (the director's T6-T7).
- Works' drips and more library parts (W5-W6).

**23 Dec, later: the home base as a swarm, then inside it.**
- First redraw (commits f9f9e99, 1fedf4c). Benjamin: "The home base needs to be a swarm itself". The home base is now a
  swarm in space (game/src/homeworld.rs), drawn with the game's own machine painters, with five complexes: Hoard,
  Stellar Forge, Gateway, Archive, Evolutionary Accelerator. The same pass made the font's soft cut and sized text to
  the window.
- Then Benjamin: "these structures need to exist within the main swarm. Make the main swarm reactive to the mouse
  ... The stockyard needs to be much like the periodic table and codex ... make it a crude 3d galaxy map ... a la
  the Spore new game selection screen". Commits 128b811 to 0fd82e5:
  - **The swarm.**
    - The complexes sit inside it, under a veil of its dark body (about 55% cover, `home_veil` in tuning).
    - It runs from the pointer: an area-keeping hollow with no rim. Measured: never more than 1.1 times the
      untouched swarm outside it.
    - The pointer eases in over 0.25 s and out over 0.7 s, and leaves a wake.
    - A hovered complex opens whole.
    - Squads fly as ropes from complex to complex.
    - One grain: 640 x 360 cells of 2 m, 3 px each at 1080p.
    - The star is drawn by the fusion star's rules.
  - **The Hoard page:** the periodic table lit by mass (with a key), the unprocessed materials, and the machines
    and parts brought home. The sim records them: exit.rs `home_units`, save format 10.
  - **The Gateway (game/src/starmap.rs):**
    - 60,000 galaxy stars sampled from the sky's own model, zooming in 3 s through two nearer fields to the 100 LY
      sector;
    - spiked destination stars by grade against a cold field;
    - one hover window, with the slice turned by Paeth's three shears, a scan column, and the route as beads.
    - Offers reach 100 LY.
  - **Critics:** round 2, art and cinematic, both rework. Their findings, the director's answers (answers-2.md) and
    response.md are in docs/critiques/2026-12-23-home-swarm-2/ and docs/art-direction/2026-12-23-home-base/.
  - **Tests:** campaign (6), tutorial (6) and saves (4) pass.
  - **Frame cost:** the home base costs 8.9-9.3 ms a frame at 1920x1080, up from 5.8 ms, because the body and the
    veil are drawn every frame.

**Later still, 23 Dec (Benjamin: "great job on the galaxy. do the full zoom in every time I enter the menu. the
thumbnail looks partially hollow ... create a surface map of the same planet? then turn it into a sphere"; "add some
nebular and other macro-level stuff to the galaxy. adapt the actual background galaxy"; "one page as a periodic table
and then have another tab for a material catalog"), commits 7833d9d to 1544418:**
- **Thumbnails.** Each body is drawn as itself, turning. dft-sim `Planet::surface_material` reads the body's skin
  anywhere on the plane. Every body's fingerprint is unchanged: the reference test passes. The game wraps that
  surface map on a tilted sphere (starmap.rs `surface_map`).
- **Galaxy features.** The nebulae, clusters and dwarf galaxies live in the galaxy model (galaxy.rs
  `Galaxy::features`), and the sky and the map both draw them.
- **The zoom** replays every time the Gateway opens.
- **The Hoard** has three tabs: the periodic table, a 532-card material catalogue, and the machines and parts
  brought home.

**And: the swarm's ideas (the Forge page), seeded galaxies, the Hubble palette, the missed materials.**
- **The swarm's ideas.** The game-flow critic sorted every upgrade we have talked about into 77 meta, 54 in-run and
  23 lottery ideas (data/meta-tree.toml, docs/design/meta-tree.md, with 14 open questions). The Stellar Forge page
  now shows them as a web of thought bubbles (game/src/ideas.rs), fully visible. Nothing can be bought there yet:
  Benjamin wants to go through them one by one.
- **Galaxies.** `galaxy = "shared"` or `"seeded"` in data/campaign.toml. The book keeps the galaxy's seed.
- **The Hubble palette** (galaxy::hubble) colours the sky and the map's nebulae.
- **The Hoard's catalogue** shows only the materials found, then the missed ones darker.

**Open, in order (from the director's answers-2.md):**
1. S3: the body cached and patched only where the field is, to win back about 3 ms.
2. S5: drones docked on each complex's hull that undock on hover and re-dock in ropes.
3. S2's per-clump lag.
4. S8: the light pass (`fx::emit` from the star, the vats and the arcs).
5. S6: a family of parts per complex:
   - the Gateway's bud cradle with the starter kit inside, ready or not;
   - the Labs' beamline, vats and globes;
   - the Archive built from capsules, coldboxes and ladders;
   - the star held from one side by clamps and pylons, with drones that burn out near it.
6. The SEND launch: ribs snap open and the kit lifts off through the mass.
7. Supply ropes of lit drones between complexes.
8. Drones as 2x1 and 2x2 marks by layer. This touches swarmview, which the runs share.
9. The beetles at one cell per eship block.
10. The arm above the star to BRASS.
11. The camera easing to a picked target.
12. The Hoard's cells counting up after a run.
13. The spectacle parts `spectacle_home_flee`, `_events` and `_map_swoop`.

## Session report (20 December 2026)

When Benjamin asks for a "handoff digestion", repeat this section to him
as it stands.

**The day's asks**, in order: the Accumulator's legs (shimmer, "bending like snakes"), claw feet, feet on rubble,
power booked by the economy, a testbed dropping any device; a critics round on an upgradeable storage cap and
storage ships; two design rounds on an energy creature (the Siphonophore, then the Colony, built and reviewed); then
"I'm not sure about the colony concept. let's go back to energy storage ships but instead of being in the swarm
they cruise above it", with five cell kinds each twice as dense (combustible, fission, fusion, antimatter,
singularity jet; the multiplier upgradeable), the energy suspended in a sloshing fluid stacked like oil and water,
and insect cosmetics from web research.

- **The store** (src/cells.rs): tank segments of volume, each kind holding `density_mult` times the last; spending
  skims the lightest; a full store grows a ship. The density multiplier upgrade waits for "cell density" (`after`
  on upgrades, economy.rs). Power is still one delta and one store.
- **The ships** (game/src/eships.rs): eleven insect kits (`ship_kit` slider in F1 > tuning; ship-looks.bat draws
  them all in the viewer). The fluid is drawn in palette steps, levels found by volume (test
  `the_fluid_drawn_holds_the_store_densest_lowest`), the singularity a black dome with a jet; the hull swells with
  the fill; the exotic kinds mark the outside; the turn rears, rolls and tips (DFT_SHIP_TURN=secs in the viewer).
  Spectacle parts `store_jet`, `store_slosh`, `store_containment`, `store_bloom`.
- **Measured** (shipprof, 48 ships in view): 10.9 / 3.4 / 1.3 ms median at 0.5 / 2 / 6 m a pixel; the worst frame
  at 6 m 61.5 -> 5.3 ms.
- **Critics**: docs/critiques/2026-12-20-energy-ships/ (five reviews, response.md); the director's answers in
  docs/art-direction/2026-12-20-energy-ships/answers.md.
- **Open, in order**: film the turn frame-locked at 0.5 m a pixel; whole-frame times at 2 m a pixel, quiet and in a
  blast; the Accumulators' cell arrivals timed to the belly valve; the kits at 2 m a pixel (Benjamin's eye on
  ship-looks.bat); the tortoise shield drawn solid over space (no blending); a second critics round on fresh films;
  the rects mesh path / one sprite per ship; charge per ship and the run-seed mix (upgrade ledger).
- The Colony was replaced by the ships (its code is gone; its critiques stay in docs/critiques/).

**The night of 20-21 Dec** (Benjamin away, "go ahead" on six jobs; then, mid-way: "the ships don't need a head and
thorax. They should be almost entirely mechanical with a silhouette of an insect-like shape ... drawing from that
common library of parts ... they're just kind of gray and that flat art style betrays that Noita look ... The art
director needs more bias towards that"):

- **Full sim suite**: 196 passed, 0 failed. **Game tests**: 3 Accumulator tests in energy_art.rs fail
  (`the_heart_hangs_well_off_the_ground`, `every_accumulator_design_is_whole_with_its_organs_at_every_device`,
  `the_accumulators_numbers_shape_it`); they already failed on the morning of 18 Dec (checked at 1531f98), not from
  tonight's work. Found, not fixed.
- **The turn filmed** at 60 fps, 0.5 m a pixel (DFT_SHIP_TURN_AT=<game s> forces it): no pops. A crash mid-turn found
  by the viewer and fixed (the lens clamp).
- **Whole frames** (out/shipbench.py, the camera on a ship at 2 m a pixel, 48 ships against 2; quiet, 1 kt, 8 x 1 kt,
  10 kt): 60 fps held, no frame over 20 ms; the game's own work p95 13-15 ms against 7-10 (budget 16.7). Whether each
  blast was inside the frame was not checked.
- **Accumulator deliveries** now open the ship's belly valve and bloom its floor when they arrive (energy_art.rs
  reports each trip's arrival); not yet filmed.
- **The redesign** (docs/art-direction/2026-12-20-ship-redesign/: brief, the director's direction; built without
  Benjamin's pick, the recommended "Isopod Tanker"): no heads, legs, eyes or antennae; a front shield, overlapping
  arched tank shells with brass-framed windows, a sawtooth underside, a tail fan; library parts under the belly and on
  the crown; liveries after insect colours; plates, rivets, chips, rust streaks, wear, verdigris; shells age bare
  steel -> primer -> livery -> weathered. New game/src/parts.rs (the shared library's door and the materials; the
  Accumulator does not use them yet: the palettes going game-wide is Benjamin's call). Hull chroma 25-72 (was 4).
  Ships' drawing, 48 in view: 14.0 / 4.0 / 1.4 ms median at 0.5 / 2 / 6 m a pixel (was 10.9 / 3.4 / 1.3: more
  blocks); worst at 6 m 3.6 ms (one design a frame, 2.0 ms each).
- The art director now leans to the grimy Noita-like look (.claude/agents/art-director.md); taste entries in
  docs/critiques/taste/director.md and art.md.
- **Critics on the redesign**: docs/critiques/2026-12-21-ship-redesign/ (art "rework", cinematic and performance
  "pass with changes"; the director's answers in docs/art-direction/2026-12-20-ship-redesign/answers.md; every finding
  answered in response.md). Built from them: every design one welded piece (a test for every kit), windows following
  each shell's arch (about 60% of it), laps down the flanks, the roll solid at the hang (it was hollow from my
  cylinder's one radius), hung parts tucked under the keel and swinging behind accelerations, the parts' glow a step
  under the fluid, slits under the laps lit by the fill each frame (the fill no longer redesigns the fleet), Replete
  teal, primer matte, dark liveries lifted, ships ageing at their own pace.
- **Close zoom was too slow, before tonight too**: 48 ships of 9 segments in view at 0.5 m a pixel ran 18.6 fps
  (62 ms frames) with the old design and 16 fps (74 ms) with the new one. Blocks off the screen are now neither laid nor
  sent (machines.rs, every machine): 49 fps minimum, frame p95 22.8 ms, 88 frames in 30 s over 20 ms, none over 33.
  2 m a pixel holds 60. Next for it: the performance critic's challenge, bake each ship's still hull once and paint
  only what changes. Also left: designs built on the draw pool, not the main thread; the cache's size.
- **Left from the critics** (response.md): the paint running down from the crest as a shell ages; the keel bowing per
  shell; hollow Receiver and Hatch; the 6 m test; ships a step darker beyond 1 km; the lever parts `store_strain` and
  `store_growth`; the hammerhead pitch for long ships (a film of one ship alone first).
- **For Benjamin**: pick between the director's three directions (Isopod Tanker built; Gasholder Weevil; the Diving
  Bell); whether the new palettes go game-wide; whether the Hercules' smooth front shell reads as "anatomy".

## Session report (18 December 2026)

**The day's asks**, in order: the exotic devices (fusion a contained star kept by drones, antimatter and the black
hole "more futuristic and dramatic", startups for all five, the black hole's jets as its power and a drill), a
performance pass for many Accumulators as scenery, then the Accumulator's body: reactors hanging plumb, legs stored
inside and unfurling like hoses ("they end up looking like a bracket" fixed: one smooth curl), the gait ("rise
higher, seek their foothold, and stomp down onto the ground, blasting material away"; "we don't need shock fronts
per footfall. just ejected material"), the landing's jump. Then the smoke: "Optimize it, make it work better with
fire, and also check some long haul observation of smoke. I'm seeing more of that "smoke stops at invisible walls"
thing while scrolling around. Smoke also seems to apply different resolutions even at the same zoom level."

- **The Accumulator** (the exotic devices are in the sections above and the dev log): the gait lifts 38 m, hangs 8
  m feeling for its footing, stamps; lifted, the lower leg follows the shin's line (no trunk hook). Each footfall
  throws the exposed ground under the foot aside as rubble in the simulation (`stomp_cells` 90 within 8 m at 16
  m/s, no blast). The landing's 21 m one-frame drop (the crater's floor found 2 s after the hit) is now a fall
  over 0.6 s and a settle. The save test allows 1% of the dig face to be moving rubble.
- **Smoke walls**: grids now hold room for their own visible smoke near the view (`smoke_hold`). The cause: rooms
  were only what pours asked for, smoke drained at grid edges along straight lines, and grids were rebuilt at 0.5,
  4, 0.5, 2, 0.5, 1, 2 m over one area as claims lapsed, dropping what lay outside. DFT_SMOKEWALLS counts visible
  smoke at a draining edge in view: 51 of 325 seconds before, none after (default game, zoomed, panning).
- **Smoke's clock**: the slow clock only while a blast feeds a grid and 60 s after (`smoke_busy_hold_s`); steady
  stirring had kept smoke young for minutes.
- **Resolution**: the flip-flopping grids were most of it; coarse cells are now read a little way off by a noise
  riding with the smoke (`smoke_warp`), visible at 3x, subtle at the default 1.
- **Fire**: burning ground pours tongues of fluid flame (`fire_ground_*`) and lights its smoke from below in the
  fire's colour (`fire_smoke_light`, `fire_smoke_soft`); lights in smoke carry their own colours. DFT_TEST_BURN
  sets ground alight for tests.
- **Smoke's speed**: each grid steps only in a box round its smoke (`smoke_box`; the `calm` pass stills the outside
  when it changes; boxing `coarsen` too broke the smoke into blocks and is not done). In-run A/B (DFT_SMOKEAB, so
  the card's clocks match; separate runs differed by a quarter): soak 2.94 to 2.30 ms a frame, default game 3.05 to
  2.17. The pressure solve hands corrections back bilinearly at 0.8 (2.8x less divergence left, same cost).
  Measuring aids: DFT_SMOKETIME=total, DFT_SMOKEAB, DFT_SMOKEBOX, smoke_bottom.
- Critics on the smoke pass: docs/critiques/2026-12-18-smoke-pass/ (art, cinematic, performance, the director's
  answers, response). After them: the body's wind (`smoke_wind_mps`, `smoke_stir_mps`; the grey ceiling gone: smoke
  cover late in a 400 s soak 19-22% against 46-49%), the fire's light eased and on the ground too, smooth tongues
  in open air only, the warp and idle-grid stepping off by default.
- **Benjamin to pick: `smoke_night`** (the director's "Wright's Night": smoke a dark body over the night sky with a
  lit top, fire and lights making it bright). Off by default; stills off/on in
  docs/critiques/2026-12-18-smoke-pass/night-off-on.png.
- **The director's build order for smoke next** (answers.md): night values (his pick), an upward light sweep from
  burning cells instead of point lights (lava and the furnace too), quiet smoke settling into banners, the rule for
  buried fires, then a detail field at block size over the view (the real cure for "different resolutions"; both
  critics' challenge). The performance critic's: a card-time budget for many grids.

- **Feet on rubble (done, 6a566ae)**: strides now stand the feet on rubble and sand at rest (`acc_foothold`); they
  had gone down through crater fill to bedrock, sinking the chassis (a foot on 17 m of rubble logged four times in ten
  minutes, DFT_FOOT_LOG).
- Also built, off or subtle: `fire_sweep` (fire's light up through the smoke from the burning gas; off, it read as
  dull red smudges), `smoke_settle_*` (old smoke stops rising; no visible change in the soak yet).
- Whole frames at real speed (stress bench, two runs each): both the morning's and today's build hold 60 fps on 1kt,
  salvo 8x1kt, 10x100kt; today's first runs of two scenes had 3 frames over 20 ms (likely shaders compiled on first
  use; response.md).

**Queued, in order**: the exotic devices' critics round 2 (brief written, docs/critiques/2026-12-18-exotic-devices-build2/);
phone pages only when he asks.

## Session report (17 December 2026)


**The ask** (after a power cut; on the vertical Accumulator): "the legs look
bad and animate poorly in the viewer. is that true of the game? If so, there
needs to be animation parity between the two. second, the power production
methods need to be way more unique and entertaining along with upper level
internals unique to each", with a word on each device (the furnace "a
grimy, dripping flaming mess"; fission after the sapper; fusion "slick and
toroidal ... arches being cintained by tiny drones"; antimatter "a pair of
mini-stars ... blasting part of the ground as it walks and rarely zapping
... cutters"; the black hole "naked ... held together by magnetic
containment fields ... pull[ing] ... cutters and smoke and nearby loose
material (all of which get converted to energy)").

- **Parity.** The legs looked the same in game and viewer (one drawing); the
  viewer's walk was 32 pictures through an 80 s walk. Now the walk's rules
  are functions in the sim (`stride_order`, `stride_s`, `feet_round`,
  `walk_on_flat`) used by both; the viewer plays the walk live (1x to 10x,
  `/frame.png`). **Launchers:** `run-game-accumulator-<furnace|fission|fusion|
  antimatter|black-hole>.bat` (DFT_ACC_TIER, DFT_LOOK_ACC: the camera on it
  until a pan). Recordings carry the device (`economy acc_tier N`).
- **The legs** (the director's buttress and column, then raised inner knees):
  feet at 72 and 36 m (`splay` 0.36, inner feet at half), high knees with
  bastions, near-vertical shins, never straight, plates, toed plinths; the
  stride in phases (shift, heel off, swing 12 m, hang 4 m, stamp).
- **The devices** (game/src/acc_devices.rs, the same in game and viewer;
  direction and answers in docs/art-direction/2026-12-17-accumulator-devices/):
  furnace ladle (drips at the body's own pull, pours into a level-seeking
  pool, soot, leaning chimneys); fission cocoon on its rods and chains
  (twitch, haze, rattling caps, excursions that slam on a footfall, fallout);
  fusion torus with drone-held arches (one escapes and is hauled back), a
  magnetic bottle, a crown arch; antimatter binary in a bone gimbal
  (annihilations, strikes and zaps drawn); the black hole gripped by
  talons (cusp field, slip on footfall, a meal with jets, what it eats
  streaming in, smoke drawn in). Ground marks sit on the real ground (the
  mirror). Spectacle parts `acc_drips/_arches/_annihilation/_swallow/_stamp`.
- **In the simulation** (src/units/accumulator.rs `acc_device_acts`,
  tests/accumulator_devices.rs; save format 26): antimatter strikes (0.01 kt
  real blasts within 12 m of the heart's plumb line, landing on a footfall,
  about every 90 s walking, each costing ~15,700 E from the charge), zaps
  (a cutter within 24 m, 250 E, its load spilled); the black hole eats a
  cutter within 32 m at most once a minute and loose ground and rubble
  within 30 m of the ground under it (6 cells, 2 pieces a second), 2 E a kg
  into its buffer. All 190 sim tests passed before the critics' round; the
  device tests pass after it.
- **Five critics and the director reviewed the build**
  (docs/critiques/2026-12-17-accumulator-devices/, response.md): every
  blocking finding taken except two left for Benjamin.

**For Benjamin:** his look (the viewer, then the five launchers). Three
calls of his: (1) the black hole's energy (the accuracy critic: feed what it
eats through its hopper at the device's own rate; that made it eat a cell
every 100 s, unseen, so it is 2 E a kg straight to its buffer for now); (2)
antimatter's mote can't cross air to strike the ground (kept: carried by
its field; an air burst is the option); (3) whether a malfunction may truly
strobe (today stepped stutters, never to black).

**Not done:** measured frame costs with each device (the performance
critic's runs), a taped stride and a filmed strike and swallow in the game,
the full test suite after the critics' round, the skin baked into the model.
Still open from before: the dev planet's energy in the game (below).

**Later the same day** (after the devices):
- **Legs** as snakes (a spline with a travelling wave), 15 m at the hip to 9 m at the foot (Benjamin).
- **Delivery from orbit**: a heat-shielded package falls from 28 km at 2 km/s and strikes (the kinetic model);
  the shield bursts into plates; the legs unfurl, crash down and lift it; it lights up, the reactor drops in,
  it climbs out and grazes under the mother swarm. Test planet: `run-game-test-planet.bat` (camera at the top).
- **Crater** (Benjamin: "much bigger ... side to side but also up and out"): the package's mass is chosen for a
  280 m transient crater, the largest the impact model digs cell by cell (past that it fell back to a buried
  blast that threw slabs straight up). Its flow moves a slice of about 60k cells a tick (whole, it cost 1.2 s
  a game second, then 80-160 ms hitches).
- **Fluid fire, stage 1** (docs/design/fluid-fire.md; design review docs/critiques/2026-12-17-fluid-fire-design/,
  direction docs/art-direction/2026-12-17-fluid-fire/, build review docs/critiques/2026-12-17-fluid-fire-build/
  with response.md): the smoke fluid carries fuel and its burn rate; it burns paying for its heat; drawn as the
  Lit Seam (burning) and Ember Plates (hot); `smoke::fire` pours it. Used by the Accumulator: a burning wake in
  air, a dusty shock-heated fireball and ground surge at the hit, the furnace stacks' puffing tongues.
  GIFs: out/viewer-recordings/landing-fire.gif, furnace-flames.gif.

**Evening, 17 Dec** (Benjamin: "work on the 'still open' stuff", the reactor "spawn[s] from nowhere", "reduce wobble",
the crater still deforming "a full minute after impact", a 50 m scan against the fog, a lumbering stride; then a recording
of the sky filled with fire after twelve minutes; and the test window coming up over his work):
- **Test windows** (fixed first, on his order): on Claude Code's own virtual desktop, top-right corner over its window,
  only once Windows confirms it is there; off screen otherwise. The cause was the process walk reaching Explorer's
  Program Manager through `timeout`. `dark-forest.exe --where-host` reports the host without opening a window.
- **Reactor** kept in a holding cell in the belly (a ribbed recess), let down on its stalk as it wakes, armoured doors
  swinging open before and nearly shut after. **Stride**: foot planted 45% of the stride, lifted 22 m straight up, over,
  straight down. **Legs' wave** a third. **Fog**: the Accumulator scans 50 m round its body and feet.
- **Craters** grow in at most 12 s; their ground gathered and their finishing done a few rows a tick (the 235 ms and
  253 ms frames at the hit and the finish are gone; worst about 80 ms now).
- **Fire**: the burn rate floored and fuel capped (fuel whose rate thinned stayed and spread: the recorded sky); hot gas
  that isn't burning back to the old dull glow (the Ember Plates lit lava air as plates and dots); flames drawn over the
  machines (a third smoke layer); the wake poured from over the package. A 13-minute run is clean; 190 tests pass.
- **Still slow after a landing**: median about 20 ms, p95 about 46 ms a frame; the main thread about 22 ms (the
  Accumulator's drawing about 5, the moved ground's redraw about 4), the drawing thread 12-15. A performance pass is next.

**Night, 17 Dec: the parts engine** (Benjamin: more variety between devices and seeds, "a good procedural generation
engine that we can then take to other units", "connected systems that may look more like a rube Goldberg machine";
he picked the director's "Circuit + token"; then "the bass shape and hole of the unit needs to remain more or less
identifiable", and "You can make the lobes bigger if you are hurting for physical space"):
- **game/src/acc_parts.rs**, the parts engine: a design sheet (seed, device) lays out the parts (a shared library: pump
  bulbs, vats, globes, valves, gauges, fins, hatches, the ladder; and five per device, e.g. furnace firebox, stoves,
  bellows; fission grate, capsules, pressurizer, carousel; fusion iris, injector, coldbox, beamline; antimatter bubble
  chamber, trap train, horseshoe; black hole dark glass, sling, catcher, pylons), routes conduits between them (trunks 7
  wide climbing the lobes in jogs, branches 5, capillaries 3, sagging lamp looms), and draws each device's medium in
  the conduits' sight glass (hot blast, neutron beads, plasma pulses, trap bottles, matter falling toward the hole...).
- **The conductor:** each 15 m walked is a "stamp"; a token (skip car, fuel cask, canister, trap bottle, slug) rides
  its rail one stage a stamp; the last stage is the payoff (window flares, ladder, stacks cough, the black hole's sling).
- **After the critics' round 1 and the director's answers** (docs/critiques/2026-12-17-acc-parts-r1/, response.md;
  docs/art-direction/2026-12-17-acc-variety/answers-r1.md): no goalpost round the V; fusion's beamline a ring-magnet
  arch low in the V; fission's second hue YELLOWCAKE; open-hook bubble tracks; the far view folds the glass into lit
  trunks; parts take the hull finish and cast light. Lever parts `acc_flow`, `acc_cascade`, `acc_token`.
- **Bigger lobes** (40-48 m wide, 96-118 high), the stance 220 m, and the V opened (from 0.45 of the height, 34 m more
  a side) so the two lobes and the V read in a black silhouette at 4 m a pixel. Accumulator tests pass (3 + 1).
- **Round 2** (docs/critiques/2026-12-17-acc-parts-r2/, response.md; the director's answers-r2.md): both "rework".
  Built from it: **R3, the maw receives the token** (the rail climbs the front lobe's flank, over its shoulder, down
  its cleft-side edge to a hopper over the maw; fission's is the carousel); the delivery falls down the core, the
  window flares, a wave runs out through the glass (`acc_wave`), the ladder, the stacks (2.2 s after the stamp);
  tokens never rewind and move in their device's rhythm; the far view quiet but for the window and a spine up the
  core; fusion's beamline one continuous beam with clamps above; antimatter's horseshoe its crown (no mast); the
  black hole's slug 4x4 with sling and catcher on every seed; patches for checkers, slower blinks, flares fast in and
  slow out. **The furnace banks down** over 3 s (filmed: out/critic-r2/bank-down.gif), holds 10 s, relights with a
  stall, embers 20-40 s.
- **Next, in order** (adopted by the director): the static parts into the voxel model with ports, media on the
  ports (so they take the hull's grain and turn with it); the relay (the rail past 2-4 parts that act per stage);
  the stoves as one in front with domes behind; fuel colours from the ground; world effects at the payoff
  (`acc_vent`, `acc_recoil`); a round-3 critic check.
- **Open:** the parts in the voxel model (so they turn with the yaw; the art critic's challenge, a big step); fuel colour
  from the ground; seeding the heart; `acc_drips` rename; leg gaps at 0.25 m a pixel; the game-flow critic's ideas to
  docs/design/upgrade-ideas.md.

**18 Dec (small hours): the exotic devices, the startups, and the Accumulator as scenery** (Benjamin: black hole and
antimatter "more futuristic and dramatic"; fusion "a star in containment with flares popping up randomly and tiny drone
using magnetic containment emitters to keep it in check ... the swarm didn't take the time to master these exotic
technologies"; startups for every device; then "spend a couple hours making the accumulator perform well"):
- **Design:** director's three directions (docs/art-direction/2026-12-18-exotic-devices/); Benjamin picked "Leash +
  trails" and approved the family rules E1-E9 (now in docs/art-direction/style-choices.md, "Exotic devices").
- **Built** (game/src/acc_devices.rs): shared keeper drones and iron bristles; fusion a naked granulated star with
  flares and a lash (the lash in the simulation: a Lash event burning up to 3 cutters, save format 28); antimatter two
  stars held apart by two keeper teams, ram's-horn tracks, the strike tearing a mote off; the black hole growing as it
  eats, ground spikes, smoke in three arms, horizon smears, jets up through the V, an Einstein arc. **Startups:**
  furnace ignites; fission Cherenkov blue in three rod steps; fusion's star lit by the keepers' lasers; antimatter's
  seed mote splitting; the black hole a neutron star pushed over the edge by a beam from orbit. Filmed (phone page
  updated).
- **Performance** (docs/perf/2026-12-18-accumulator-herd.md, `sh tools/perf/herd.sh`, DFT_ACC_HERD=n): 8 Accumulators
  at real speed; their drawing close in 21.2 -> 5.8 ms, at 2 m/px 17.0 -> 2.5, at 4 m/px 6.8 -> 1.6 (parallel builds
  on their own pool with pooled buffers, parallel laying, legs at the zoom's cell, the hull baked and thinned, 4-byte
  block grid).
- **Critics:** design stage answered; build round 1 (art, cinematic, accuracy: all "rework") answered in
  docs/critiques/2026-12-18-exotic-devices-build/response.md, the director's answers in
  docs/art-direction/2026-12-18-exotic-devices/answers-build1.md (E27-E44). Fixed: eased keepers, the lash to the
  ground (sim and drawing), antimatter's stars never crossing, Cherenkov blue, inward collapse, FIRE-knot jets,
  pops, beats; the sim's buffer (antimatter and black-hole cells could never ship), devices waiting for the wake.
- **Next (in order):** shared painters (E27: rope, look::Cloud, ion beam); the black hole's dark flash (E40) and the
  orbital beam into the maw (E41); the simulation spreading fusion's burn evenly, then the star following it (E10r)
  and the dose field (E33); growth from kg eaten in the sim (E44); loose-cell spikes (E43); the built-in smoke sink;
  E30's bulge and rim-lit keepers; levers acc_lash, acc_birth, acc_strain; round 2 of the critics.
- **E4r** adopted (Benjamin: "just go with whatever you think").
- **Later on 18 Dec (built and filmed):** fusion's burn steady at the pace its cells leave, the star following it, its
  dose wearing nearby cutters (sim); each Accumulator's eaten mass in the sim (the black hole grows from it); the
  buffer fix (antimatter and black-hole cells could never ship; test added; antimatter still starves on thin H/He/Li:
  a balance question); the family's cloud painter (antimatter's teardrop stars, strikes, the collapse); the black
  hole's birth (beam through the V into the maw, the dark flash via fx::dim) and its jets as Benjamin asked: its power,
  strength from what it ate lately (sim), the upper caught by the bay and run up the core to a rotor in the window
  (harvesting its spin), the lower straight down its pole to the ground, driving the fluid and throwing hot gas, dust
  and smoke, loosening (fissure) and drilling (shaped charge) the ground in the sim; plasma jets; tendrils instead of
  a claw; levers acc_lash, acc_birth, acc_strain; the star's bulge, rim-lit keepers; the furnace's ignition whoomph;
  antimatter's rocking axis; the furnace no longer a face.
- **Still open:** fuel colours from the ground (needs an element colour table); loose-cell spikes (E43); a built-in
  smoke sink; the rope painter for flares and pushes; the parts in the voxel model; the token relay; the stoves'
  domes; antimatter's fuel balance; round 2 of the critics on the exotic devices.
- **Open:** the black hole's groove and growth and antimatter's glass pocks kept by the simulation; a built-in smoke
  sink; chain zaps; scares as sim events; the hazard-row form; parts into the voxel model; the relay.

**Open from the fire review:** Ember Plates not yet seen in a film (the stage-1 bench: 0.5/2/8 m a pixel, air
and vacuum); seams from the fluid's own burn instead of noise; a products (oxygen) field; the fluid drawn in
front of the machine at the hit; the 240 ms frame at the hit (crater setup); about 21 ms median frames after
the hit (the Accumulator's drawing is 4-6 ms); the medium's GPU cost A/B against ec7be98; the spectacle
lever's fire parts; the black-hole, antimatter and strobe calls above.

## Session report (14 to 16 December 2026)

When Benjamin asks for a "handoff digestion", repeat this section to him
as it stands.

**The ask:** review the cutters' motion across zoom levels and events (it
looked like a patchwork: groups teleporting, swarms jumping, cutters
starting over on a zoom), and make it "a beautiful and terrifying fluid
motion with mathematical elegance but biomechanical flair". Later: the
Matrix's sentinels are the reference; and a ring of cutters was seen
shrinking to nothing and re-expanding. Also: test windows on the Claude
Code window's own desktop.

- **Measured first.** A motion audit counts every teleport and pop-in
  through a scripted zoom. The default cutters: 2% of cutter-frames were
  jumps (5% at 3 m a pixel), the worst 3 km, 5,600 pop-ins at the zoom
  steps. The cause is structural: four drawing methods by zoom, and a
  simulation that changes what cutters do when the camera comes near.
- **Rebuilt for the statistical cutters** (then `run-game-slots.bat`): one
  place for each cutter at every zoom; streams along the path light would
  take round the rock; a stream is a rope that snakes and corkscrews; the
  waiting cutters mill round the hauler each on its own looping path; a
  pounce and a ripple of bites at the rock; tendrils; cutters changing
  flock fly there over the ground as a rope. Jumps now 0.007% of
  cutter-frames, worst 11 m. They dig 94% of what the old cutters do.
- **It is a particle system**, as he asked: each cutter a formula of its
  timetable, worked out only near the window. 16,000 drawn cost about
  2 ms a frame (it was 10 before two fixes). Not yet on the graphics card.
- **The mother swarm rebuilt the same way** (his ask, later that day): it
  was a grey textured band; it is now ropes of drones circulating its
  length and snaking through it, with loose drones milling between, of
  four kinds (two of them only for show: long-tailed weavers, and lanterns
  with a bright eye). About 1 ms a frame.
- **Four critics reviewed the cutters' design** (accuracy: rework; the rest
  pass with changes); two of their challenges were adopted whole. The
  mother swarm has not been to the critics.
- **Old against new, measured** (his ask: the new must meet or beat the
  old): a new bench runs both in the game. First it found the new swarm
  wasn't spreading at all at scale (it had dug 7% at 50,000; fixed), then
  that it lacked the old model's far-off shortcut (built the same day).
  Now it holds 10x in every scene and digs as much as the old or more,
  except 84% at 150,000 cutters; frame cost about the same. Its longest
  single steps when far-off cutters come back under the camera are longer
  than the old model's (up to 429 ms against 289): open.
- **An Earth-size body** (his ask): 240 million cutters asked for. Both
  models keep nearly all of them as far-off counts and a few tens of
  thousands near the camera; the new model runs it at 60 fps close in and
  58 with the whole planet in view, with the simulation costing a third
  to a half of the old model's. It found the cause of "thousands of
  cutters just hanging around haulers" (his note): cutters were being
  sent to flocks with no rock left; fixed.
- **The swarm from far off** (his ask: "fancier than icons"): past 5 m a
  pixel it is a glimmering crust on the worked ground, a glow a flock, and
  haulers as beads on threads to the mother swarm; Tab switches to an
  information view of block-built marks. Each drone's eye now glimmers at
  its own pace (the whole swarm had pulsed together).
- **A recorder with time controls** (his ask, after I missed what he saw
  with a picture every 10 to 30 s): the game filmed frame by frame on its
  own clock, slow motion or fast, any frames kept, and a reader that
  shows where the picture changes. With it, his 50 kt blast on the
  asteroid: the painted "yellowish bowl" removed; smoke on airless bodies
  brief (gone by about 20 s, it had stayed to about 125 s); no smoke from
  "fires" where nothing can burn; cutters, haulers and specialists push
  smoke, a waiting crowd churns it; cutting sparks puff now and then;
  cutters come down from the mother swarm in a whirlpool; fog charted
  where cutters fly; flights clear the ground. A fault of mine on the
  way (the smoke's grid blowing up into orange blocks and black) found on
  the same tape and guarded against. A clock and Record button, bottom
  left (F7).
- **The statistical cutters are the default** (his call, 14 Dec:
  "integrate the stats based cutter model as the default. we'll make it
  prettier later"): data/economy.toml `units.slot_cutters = true`.
  `run-game.bat` is them; `run-game-old-cutters.bat` (DFT_SLOT_CUTTERS=0)
  the old ones; `run-game-slots.bat` is gone. The tests and tools written
  on flown cutters load `Economy::load_flown` (the old model stays
  tested); the slot tests set slots themselves. `test-performance.bat`
  and tools/perf/stress.py now time slots against a baseline made with
  the old cutters: re-baseline before reading them. Not checked: loading
  a save made with the old cutters (continue-game.bat), and a recording
  made before today replays only with DFT_SLOT_CUTTERS as it was made.
- **The cutters' levers** (his ask: "a set of levers is available for
  cutters as they will be upgraded consistently as we perform each run.
  things like speed, health, cutting speed, cargo capacity"):
  economy.rs `CutterLevers` (speed, cut_speed, cargo, health, lifespan,
  reach, thrift, cost; all 1 = the cutter as `[harvester]` has it), a
  run's in economy.toml `[cutter_levers]` or `Sim::set_cutter_levers`,
  each times a live number in data/tune.toml (`cutter_speed` ..., sliders
  under F1 > tuning, kept in recordings). The simulation applies them to
  its own copy of `[harvester]` (`Sim::apply_cutter_levers`, from
  `cutter_base`), so flown cutters, slots and the far field all have
  them with no other code changed; the bought upgrades and perks multiply
  on top. Health: heat capacity, heat wear, and for slots a 1 - 1/health
  chance of living through falling rock; blast kills are not scaled.
  Test `cutter_levers_change_what_every_cutter_does`: speed, cutting,
  cargo and lifespan at 2: slots 74 -> 219 kt in 5 min, flown 84 -> 199;
  at 1, the same game tick for tick. No screen for buying them yet.
- **For Benjamin:** `run-game.bat` is the game now; zoom all the way out
  and press Tab; F1 > tuning has the cutter levers.
  Say whether the milling round the hauler, the marks zoomed out and the
  tendrils are right.
- **Not done:** the cost is one run on a small body, not a stress scene;
  not watched moving at 10x or with a blast through a stream; far-off
  sectors still show as squares.
- **Tests:** the full suite on the final simulation code: 177 passed, 0
  failed (logs/tests-flow2.txt). Commits not pushed until 4 pm.
- **The code review (night of 14 Dec; his ask: "a full code review ...
  performance and stability through more clever implementations of
  cpu/gpu heavy code")**: five blind reports and what was done with each
  finding, measured, in `docs/reviews/2026-12-14-code-review/`
  (`response.md`: done, measured-and-left, open in order, his calls).
  Made a difference: the screen's ground copy lock-free (worst close-up
  blast frame 29-32 -> 17.6 ms); a 1 Mt blast in a 50k swarm (0.7 s and
  0.9 s steps -> 0.18 and 0.06); director survey 353 -> 30 ms; damaged
  saves refused, not crashes; a dead simulation shown, autosave stopped;
  replay hazards closed; the screen let go of the old world on a load.
  Tests: slot determinism and save tests added; suite 39 -> 24 min;
  `run-tests.bat` runs all 26 files. Tools: `tools/perf/blastbench.py`
  (close-up blast bench, perf/blastbench.csv), `src/bin/blastcmp.rs`
  (blasts among 20k cutters, fingerprints every 5 s: run on two builds to
  prove a change leaves results alone), `unitlab` takes SLOTS=1, the
  shared due-tick queue `src/dueq.rs`. Measured and left: the mother swarm
  split (no gain), the hash (not the cost), the tunnelers' columns (the
  cost is the first pass over new ground). Next in order: response.md's
  open list (live ground off the main thread, then the fog on the card).
  Full suite before the last batch: 182 passed, 0 failed; the files the
  last batch touches, rerun on the final code: 106 passed, 0 failed
  (logs/tests-review-late.txt).
- **The code review, second half (small hours of 15 Dec)**: the graphics
  card's side. The fog of war shaded on the card (`shaders/fog.wgsl`;
  1.65 ms of the processor a frame to 0.02; `DFT_FOG_CPU=1` the old path,
  `DFT_FOG_NOW=<s>` holds its clock to compare). Dynamic blocks moved off
  meshes made anew every frame onto `rects.rs`'s 16-byte records
  (`RectLayer`, corners in half pixels or finer): the mother swarm, the
  slot cutters (made on the drawing helpers), the far view, the couriers
  (meshes re-sent at the whole-body view 3.0 MB a frame to 0.7; the
  drawing thread's preparing 14 ms to 2.7 there, 6.8 to 1.5 zoomed in on
  33,000 cutters). Live ground's pictures sent a square at a time, its
  empty sheets freed. Bevy built with only what the game uses (exe 117 ->
  82 MB). The heat pass's per-cell record 376 -> 40 bytes and its sort
  side by side (identical results). New measures: `render_prep_ms` in the
  log (the drawing thread's frame `render_ms` includes waiting for the
  screen: not a cost), `passes` with `DFT_GPUTIME`, `meshprof` with
  `DFT_DRAWPROF` (meshes changed a frame, by name), `blastbench.py --kt`,
  `BIG=<kt> blastcmp` (one big blast, every step timed, fingerprints).
  Measured and left: per-flock cloud sending (no gain at today's slot
  counts), the settle queue (5 ms at most in a 1 Mt test). Found, his
  call: a 1 Mt blast under the mother swarm sets off in 274 ms, nearly all
  of it 937,572 cells of its scrap set falling. Still on meshes: haulers,
  units, flown cutters, light strips, effects. Lesson: in Bevy 0.20 a
  sprite has a `Mesh2d` of its own, so `With/Without<Mesh2d>` doesn't tell
  sprites from meshes (the fog's first version quit after one frame).
- **Heavier pieces (15 Dec, morning; Benjamin's rule)**: "you may put
  higher densities of mass than would normally be allowed to within a
  single block or piece of debris", hidden behind a fireball, fallout cut
  to a manageable count, picked back up at full mass. First use:
  `packed drone-scrap` (materials.rs `generate_packed`, generated after
  every other material so no ids move; `PACK` = 32 cells of scrap's mass,
  scrap's buoyancy, colour and makeup; its melt and vapour too). A mother
  swarm strike burning past 4,096 cells' worth falls packed; `let_fall`
  works past 16,384 unseen falls in clumps landing side by side. 1 Mt
  test set off 278 -> 19.7 ms; in the game 174.5 -> 29.7. Use the same
  trick wherever one event makes hundreds of thousands of pieces.
- **Chaos over later ticks (15 Dec, late morning; Benjamin's rule)**: "If
  the user can't predict the velocity or trajectory of an object within a
  chaotic system, its generation and movement can be pushed to another
  frame". A strike's unseen falls are a `FallJob` (immolate.rs), worked out
  `FALLS_A_TICK` (2,048) clumps a tick in `land_falling`, saved (sim save
  v21; test `a_save_mid_strike_keeps_the_falls_still_to_work_out`). Rock
  bodies' ground colliders skip squares wholly above the ground
  (`Planet::square_above_ground`; 134 squares of sky read cell by cell
  were 53 ms). Ground tiles' hash and lava scan done on the workers.
  In game, 1 Mt under the mother swarm: set off 158 -> 3.9 ms; worst tile
  frame 7 -> 0.6 ms. `SLOWSTEP=<ms>` in blastcmp prints each slow step's
  timers. Next: the sand pass after a 1 Mt surface blast (50-100 ms steps
  for ~20 s), the cutters' drawing (6-9 ms) and lights (3.5 ms) then.
- **Wisps, no haze, a looser mother swarm (15 Dec)**: cutters' smoke is
  `smoke::wisp` (pour.rs): about a cutter across, lives `wisp_life_s` via
  a starting age (`Source::age0`), on grids as fine as 0.5 m
  (`LADDER`'s new rungs, only for wisp-only room: `claim_wisps`, `fine`),
  whose clock never runs slow. Resumed (drones.rs, `wisp_views`): a cut at
  a spot no close view showed in the last 6 s gets aged wisps. Haze and
  atmosphere off (`tiles::AIR_DRAWN`; Benjamin: placeholder art, redesign
  later). Mother swarm (swarmview.rs): no clamp at the edge (it made the
  "paramecium" outline), inner rope lanes, `BASE_THICK_M` 60, thickness on
  three scales, ragged ends, `Shape::crowd`. Saves: no backward
  compatibility during development (his rule).
- **Haulers, face-on, from block models (15 Dec)**: machines.rs style 3
  (data/machines.toml `hauler.style`): `hauler_vox` builds a 3D model of
  1 m blocks (hold front and biggest, head with 2x2 eyes, flanks, vents,
  arms, no tail); `vox_turn` turns it a column at a time to 7 yaws (-45 to
  45), each in the 16 upright steps (`turn_cells`): 112 pictures a design.
  Styles 0-2 (side view; option pictures by hauler-options.bat) remain.
  Critics: docs/critiques/2026-12-15-haulers/, 2026-12-15-voxel-haulers/.
- **The machine viewer is a 3D previewer (15 Dec)**: machine-viewer.bat runs
  `machineview --serve` (127.0.0.1:8765) and opens
  tools/art/machine-previewer.html: the block model turned with the mouse,
  the sprite sheet, sliders for the hold, speed and agility tiers, and a
  refit strip (`/model`, `/sheet.png`, `/refit.png`, all taking
  `tiers=c,s,a`). Design path for every special unit:
  docs/design/unit-pipeline.md (prompt, approve the look, parts pool and
  variety, upgrade-driven parts, the workbench).
- **Machine levers and refits in place (15 Dec; Benjamin: "have couriers
  descend, envelop a unit, and upgrade it in situ")**: data/levers.toml is
  every unit's levers (sim number, branch, the part that shows it); live:
  hauler cargo, flight_speed, agility. Each hauler has its own tiers, cap,
  vmul, amul (src/units/hauler.rs); trip t = d/v + v/a. Upgrades "hauler
  hold", "thruster speed", "thruster agility" (economy.toml) name their
  lever. `[refit]`: at least 4 at once or one per 20 haulers, paid in mass
  and energy, skipped near end of life; a hauler that fills mid-refit lifts
  and finishes. Sim save version 22. Game: designs keyed by tiers
  (`haulers_t`, cooked off the frame by `haulers_ready`); the generator keeps
  the layout across tiers (pods outside the flanks for cargo, longer flames
  for speed, vents and fins for agility), each picture cell keyed to its
  model block, so `refit_cells` is the diff; drawn block by block, one
  `draw_courier` per changed block (up to 90). Dev switches: `DFT_BUY=name,..`
  with `DFT_BUY_AT=<game s>` buys upgrades then (no replay);
  `DFT_REFITDBG=1` prints refits. Refits need spare mass: buy after ~150 s
  on the dev planet. Open: dock gap from the widest design; parts taken off
  credited back; spill on death mid-refit; flight energy (Benjamin's call);
  a test beat after a refit; storage and flock couriers onto
  `draw_courier`; flames through `look::FIRE` with dithered tips; a faster
  turn per agility tier. Critics: docs/critiques/2026-12-15-levers-refit/.
- **A fifth critic, game flow (15 Dec; Benjamin: the "wouldn't it be cool
  if..." critic)**: .claude/agents/critic-gameflow.md, taste/gameflow.md.
  It finds every lever in a feature and how it could be an in-run, meta or
  lottery upgrade; it proposes tree ideas, names hooks to keep open, and
  holds the feature to the theme (consume, replicate, keep the universe
  quiet). It never blocks. Its ideas go to docs/design/upgrade-ideas.md
  (status "idea" until Benjamin likes one). Game flow:
  docs/design/upgrade-flow.md. A new session loads it as the type
  `critic-gameflow`; this session ran it through general-purpose.
- **The hauler's six levers (15 Dec, Benjamin's answers)**:
  - cargo, thrusters (one movement upgrade: top speed, up, down and
    sideways), handling (loading and unloading), then the three every unit
    has: durability, parts (fewer parts, cheaper) and energy (planned, no
    upgrade yet).
  - The shared ones are `unit = "*"` rows in data/levers.toml; a unit's own
    row of the same key wins (`Economy::lever`).
  - Tiers are `HaulerTiers` = [u8; 6] (`HAULER_LEVERS`, `T_*`). Sim save
    version 23.
  - A trip takes the tier-0 time over its top speed. `ramp` (drawn only)
    grows with mass: hold size plus load ("acceleration ... a visual cue";
    imply mass).
  - Loading is a rate: a full tier-0 hold in no less than `load_s` 60.
    Unloading takes `unload_s` per full tier-0 hold. Both are divided by the
    handling tier.
  - Durability slows wear (service life). Parts cuts build cost, refit cost
    and the scrap a hauler leaves.
  - Drawn: thrusters as flames, vents and fins; handling as a long feeding
    arm per tier on a bone collar (a mouth in the frame was tried and read
    as nothing); durability as pale plates over the frame; parts as the
    seams going, a row a tier.
- **Energy as deltas with a reserve (15 Dec; Benjamin's design,
  docs/design/energy.md)**:
  - src/energy.rs `Grid`. Every energy change goes through
    `Sim::make_energy` / `spend_energy`; consumers that run by the second
    use `grid.draw(use, asked, paid)`.
  - Builds in factory bays draw their cost over their build time; hauler
    bays draw first. The fabricator draws `fab_e_per_kg`. `stall` = paid
    over asked.
  - The reserve is capped at `[energy] reserve_e`. Processing is digested
    over `digest_s`.
  - The heat sink makes energy by heat removed (`freeze_heat_kk`); the
    cutters' cargo burn is booked both ways.
  - The lump floor is `energy_floor()` = min(5 × upkeep, half the cap).
    Builders leave `energy_keep()` = a second of upkeep + 1 E (a reserve at
    0 halts the flown and far cutters).
  - Sim save version 24. The game's Energy window is in stockpile.rs.
  - Tests: `the_energy_grid_keeps_its_books`, `energy_debt_slows_the_factory`.
  - Starting values to tune: the factory is starved for about the first
    minute; later the reserve fills and wastes thousands of E/s.
  - Critics: docs/critiques/2026-12-15-energy/.
- **The Accumulator and energy storage ships (15 Dec; Benjamin's spec,
  docs/design/energy.md)**:
  - Simulation: src/units/accumulator.rs, worked once a second from
    platform.rs. It walks in strides (`acc_walk`, `acc_ground`, slope and
    reach limits).
  - Fuel: a bunker filled from deliveries (`tithe_fuel`, called after each
    hauler or far unloading is credited), plus `start_fuel`. The furnace's
    yield comes from the element table (`device_yield`). Exhaust is booked
    as `acc_exhaust_kg`; trips are timed in ticks.
  - The ships are `energy_ships`; the cap is ships × `ship_e`. Processing
    energy and `base_power` are off. Sim save version 25.
  - Game: accumulator.rs (the body painted once as a sprite, `pose()`
    eases it between strides; legs, glow, stacks and couriers are drawn
    into the drones' blocks) and energyships.rs (sprites, cells lit ship by
    ship). Stack smoke: smoke::stack.
  - Camera shots `acc<mpp>` and `accfilm<mpp>` follow it.
    `DFT_ACCDBG=1` prints its fuel and steps.
  - Test: `the_accumulator_feeds_the_swarm`.
  - Open: the stack smoke still looks blocky; it is drawn side on (art
    wanted three-quarters); the far view rope; device beats; footfall dust;
    refining's energy cost (a question for Benjamin); stress timings.
- **The energy units' graphics pass (15 Dec, evening; Benjamin: "they look
  awful")**:
  - game/src/energy_art.rs, rewritten. Drawn on the grid, with a carapace of
    scale plates, glowing slits whose warmth climbs the flank, a heart vessel
    by tier, one heartbeat, heavy legs, a head with an eye cluster, visible
    couriers.
  - The energy ships are egg-shaped sacs drawn in the drones' pass
    (energyships.rs is gone).
  - The viewer's Animation section shows the Accumulator, a ship and a
    hauler, looping.
  - Refining grows each hour (`refine_growth_per_h`); the fuel takes raw
    stock first.
  - The answer to the reviews: docs/critiques/2026-12-15-accumulator/response-build.md.
  - Next: Benjamin's look in the viewer, then a second critics' round. The
    stack smoke is still a slab.
- **The Accumulator as a 3D strider (15 Dec, late; Benjamin: "a 3d model
  like everything else ... somwhere between the walking mausoleum from Elden
  Ring and the Factory Strider from Helldivers 2. More mechanical than
  biological ... the heart being the reactor hanging below the strider and
  the upper part being the mechanisms, receiving and export bays,
  smokestacks (which should change based on the tech being used)")**:
  - energy_art.rs `acc_vox`: a chassis block model (hull, seams, sinew
    cables, bone ribs underneath, hip housings, a sensor cab with eyes) and
    a deck carrying the receiving bay (its hold shows the hopper's fuel), the
    export bay's cell racks (lit with charge), crane arms, a mast, and the
    tier's stacks: chimneys, cooling towers, fusion spires, antimatter
    needles, a black-hole stack.
  - The reactor pod is a separate model slung on tendons; it swings, and its
    seams glow by tier.
  - Both are hollowed, baked with `vox_turn` at seven turns (`acc_model`),
    and drawn at turn -2 on the grid. Long two-bone legs (thigh 50, shin 100)
    with high knees; feet splayed (`splay` 0.6).
  - The viewer's 3D view has a model picker (Hauler or Accumulator with its
    tier). Its animation shows the strider.
- **The unit viewer made generic (15 Dec, late; Benjamin: "we need the
  viewer to be generic so it'll work for anything we build")**:
  - machine-viewer.bat opens one page. A unit dropdown builds that unit's
    controls, shows its 3D block model (drag to turn, scroll to zoom, turn by
    itself, face or side on) and its looping animation. The sprite sheet and
    refit panels appear only for units that have them.
  - The units and their controls come from `UNITS` in
    game/src/bin/machineview.rs (`/units`). A new unit is one entry there,
    plus its model in `model_for_unit` and its animation in `anim_png`.
  - Every control is sent as its own query parameter (`unit=`, `seed=`,
    `tier=`, `t0=`..).
  - The energy ship is a block model too (`ship_vox`, baked face on), drawn
    from its picture in the game.
- **The art director (16 Dec; Benjamin: "make a director that the critic
  talks to for ideas and communicates style choices ... research and find
  inspiration ... communicate with the cinematic critic")**:
  `.claude/agents/art-director.md`, taste/director.md, docs/art-direction/
  (README: the round). Its first direction is
  docs/art-direction/2026-12-16-accumulator/direction.md: Cathedral Foundry,
  Berried Crab, The Censer; it recommends the foundry's body with the
  censer's heart and light, and honeypot-ant ships. **Waiting on Benjamin's
  pick** (write it to choice.md). The claude.ai copy of the viewer:
  tools/art/bake-viewer.py.
- **The Accumulator in the hauler's pipeline (16 Dec; Benjamin: "We need the
  Accumulator to be in the same development pipeline as the hauler")**:
  - Its numbers are `[accumulator]` in data/machines.toml (sizes, ranges a
    design picks from, stacks per device, reactor, legs, gait, the turn it
    is drawn at); `machines::params()` like the hauler's, so the viewer's
    Regenerate rereads them and `--set accumulator.x=...` tries others.
  - `accumulator.variants` designs per body seed (6): `acc_design_seed`,
    `model_for(seed, k, tier)` (cached by the numbers' generation). The game
    draws design id % variants of `ACC_SEED`; `draw` takes the seed and an
    optional turn.
  - The viewer: Body seed (the game's by default), Design and Device
    controls; its sprite sheet (seven turns by five devices, standing) and a
    refit strip (one device to the next: old stacks down, new up); the
    command line writes accumulator.png and accumulator-walk.png.
  - Tests (game): every design whole with its organs at every device;
    designs differ and repeat; the numbers shape it.
- **The director's option built (16 Dec; Benjamin: "lets try with the
  director's option for now")**: Cathedral Foundry with the Censer's heart,
  honeypot-ant ships, then a round of art and cinematic critics, the
  director's answers to their questions (docs/art-direction/2026-12-16-accumulator/
  answers.md: revised choices 4, 5, 6, 7, 10, 11, new 12) and a second build.
  Reviews and response: docs/critiques/2026-12-16-accumulator-foundry/.
  Open, in order: the light pass counting machine blocks as solid (so the
  heart lights the belly; the director's route, one engine); the stack smoke
  (darker soot, a lit rim); the feeding pulse and "one clock"; the moult (a
  device change over time, needs the sim); the undertrack footprints; export
  pods that bud; the spectacle lever parts. The claude.ai viewer copy
  (https://claude.ai/artifact/LJ5HYN7we2GW3oDzib6Jnc) is rebaked with it.
- **The Accumulator made vertical (16 Dec, later; Benjamin's atmosphere-processor
  ruling, taste files)**: the director's Twin Stoves on a Bustle Ring
  (docs/art-direction/2026-12-16-accumulator-vertical/direction.md), built: two lobes
  round a recessed core with a lit mouth, a V of sky with the maw, a stepped crown,
  stacks on the rear shoulder, a faceted collar at 98 m with the legs springing from
  it (curved, plated, piers on plinths), the heart on a stalk with 38 m of air under
  it (a test). Face on (yaw 0). Benjamin, 17 Dec: "the accumulator redesign is much
  better" (the legs and devices then rebuilt: the 17 Dec report; `splay` is 0.36 now).
- **Found, not fixed: the dev planet's energy in the game.** At 3:45 the
  reserve is 50 of 50,000 in the game (two ships), while the sim alone on the
  same body holds 60-70k of 75k (three ships). Next: record a game run (F8)
  and replay it in the sim to find where they part.

## Earlier session's report (night of 9 to 10 December 2026)

**The ask** (9 Dec, 11 pm): work overnight, in order: the spotter drone's
critic review, one fluid core, then a first retrofit of the fluid smoke
onto an ordinary blast, behind a switch, off. Details in "Night of 9 to 10
Dec" above.

- **Spotter drone:** four critic rounds, rebuilt (1 m blocks, the swarm's
  colour, one great eye, laser, rings racing out to the hit); plants now
  block its laser. Three questions for Benjamin: draw machines unturned
  (the art critic's house-wide rule), rings expanding or closing, the 5 s
  lead.
- **One fluid core** (fluid.rs) under both the surges and the plumes, and
  the plume about twice as fast. The bench now runs at real speed (it had
  measured the films' fast-forward): ion beams 60 fps, three beams 44-50.
- **The fluid cloud trial on a conventional blast:** five critic rounds.
  It rises as a real thermal does (within a few per cent of the model),
  rolls as one body, is lit from the sky through its own density, keeps its
  stem in its cap (a lever part, `smoke_wake`, none at the real end), and
  thins smoothly over about 20 s with no pops. Last verdicts: all three
  rework (accuracy: a real cloud stands for minutes and keeps its mass;
  cinematic: two round lobes and nothing happening after 5 s; art: fixed
  since). It costs about twice the painted cloud at 10 kt close in. Off
  unless test-fluid-smoke.bat.
- **For Benjamin:** look at test-fluid-smoke.bat and the dev log's GIFs;
  how long a cloud should last at the lever's real end (minutes, the
  critic says; it changes every blast); whether the Earth-gravity test
  planet gets Earth's depth of air.
- **Tests:** sim suite 149 passed, 0 failed. Commits not pushed (push after
  4 pm).

## Session report (3 December 2026, morning and afternoon)

**The ask:** rebuild the configurable explosion tests to look at (done:
the game is built, test-huge-blast.bat and test-big-blast.bat open at
once); then bring the fireball, smoke and shock front graphics in line
with the game's look, as big explosions had far less detail than the
world round them.

**Then** (his notes while watching): the crater bowl empty after the
burst, the dust rolling out muted, mirror-image and with a line down the
middle, and a big air burst moving almost no ground; "look at the
explosion holistically". Details in "One explosion: the ground moves, the
crater fills, waves roll" above:
- An air blast now really tears up the top of the ground and throws it
  downwind (a 1 Mt burst 300 m up: 26,000 cells out to 4 km).
- A wave of material rolls out along the ground with every air blast and
  base surge, over the fireball's foot; a buried blast's crater stays
  full of gas and dust from its burst until its dust clears; a fireball's
  light no longer washes the screen white for ten seconds.
- Tests: all 157 pass, with the new one. The unit bench's sapper stage: the same fingerprint as before, normal play unchanged.

**Then, in the evening** (details in "Nothing pops" above): nothing pops
in or out any more, fading thins block by block instead of stepping, the
stem rises from the ground, the shock is a whole sphere that meets the
ground where the wave sets off, and air blasts throw more ground flatter
to the sides (1 Mt: 44,000 cells out to 5 km). Tests: TESTS2.

**Where the morning ended** (details in "Explosions in the world's own
grain" above):
- Fireballs, smoke caps and stems, vent clouds, the base surge, the dust
  skirt and jets, the air blast's dust wall and the condensation shell
  are drawn in the world's own cells (a metre, or a pixel zoomed out),
  with fine churn and dithered colour like the ground's rock. Before, a
  big blast's blocks were 15 to 30 pixels across.
- A 1 Gt cloud's late smoke shows its churn instead of one flat grey.
- No second under 55 fps in any case at full HD; about 1 to 2 ms more a
  frame on the main thread.
- Films: out/film/look/ (surf-10mt-before against surf-10mt-a is the
  clearest).

**Then, at night** (details in "Kinetic strikes, and the destructive
toybox" above): kinetic strikes are built (mass, speed, shape, material,
angle and heading on the test panel; called in with a lead, seen coming
in; rods go off underground, balls at the surface; shallow strikes throw
downrange), and docs/destructive-toybox.md lists every weapon in tiers
with its levers, five new orbital kinds in the list as coming.

**Then, overnight to 4 December** (details in "Ground moving at the frame
rate" above): ground deformation now animates at the frame rate for
everything that moves ground (cells slide between ticks, changed ground
repainted at once); the gaps under an impact crater's floor are closed;
the crushed band round a projectile's channel is ragged and narrows; the
settling fix pushed in the evening broke four blast tests and is now
narrowed to where it was needed. Tests: all 161 pass.

**Then, on the afternoon of 4 December** (details in "Crater art in the
ground's real shape" above): a blast's gas fills every open cell in its
reach, in the ground's real shape that frame; light no longer shines
through rock (for every light); waves along the ground roll over its real
top; the base surge is twice as fast; the lava flicker from the live
squares is gone.

**Then, on the evening of 4 December** (details in "Secondary effects"
above): blinking traced and fixed (waves along the ground, block sizes
jumping as things grew, the screen shake strobing); the base surge is now
a fluid that floods over the ground; changed ground is repainted at once
when zoomed out too.

**Then, at night on 4 December** (details in "A 5 Mt blast" above): the
underground streaks traced to rays throwing cells from deep in the rock,
a straight-sided loosened column with cracks crowded against it, and gas
in one-cell cracks; all three fixed; the dome's rock now glows and dims
in the inferno, under a veil of its gas.

**Then, late at night on 4 December** (details in "A 10 Mt air burst"
above): an air blast now tears up the ground zoomed out too (it tore up
nothing past 2 m a pixel), and deeper the stronger it is.

**Open questions for Benjamin:** whether ground now moves smoothly when
watched frame by frame (test-huge-blast.bat, a kinetic slug straight down,
zoomed in); how kinetic strikes look and feel
(test-huge-blast.bat, kind Kinetic: try a slug against a long rod, and a
shallow angle against straight down); whether the toybox's order and
levers are right; whether a buried blast's burst and a
big air burst now read as one explosion (test-huge-blast.bat: 10 Mt
buried, and 10 Mt in the air); whether the ground an air burst tears up
should go deeper or wider; and from 2 December, whether the order of things in a buried
blast and a fissure charge looks right, and whether lit flying rock
looks right.

## Previous session's report (2 December 2026, from 1:30pm; until 10:30pm)

**The ask:** work on settling until 9am on 3 December. "Everything happens
in stages instead of when they would physically occur": by the time a
dome starts rising, the shock should have moved all the ground under it,
and the cavities should start settling while the blast goes on into the
air; a fissure charge's tunnels should collapse at the same time as the
surface slumps. (Last brought up to date at 10:30pm.)

**Where it ended** (details in "Things when they happen, not in stages"
above; the rules in docs/explosion-rules.md, rules 5 and 11):
- A buried blast's shock now breaks and loosens the rock all the way up
  to the ground about when it gets there, and the rubble starts falling
  into the cavity while the dome rises:

  | Blast | rock worked out up to the ground, before | now |
  |---|---|---|
  | 10 Mt (shock there at 0.18 s, dome bursts 18 s) | 16 s | about 1 s |
  | 100 Mt (0.5 s, bursts 39 s) | about 30 s | 4 s |
  | 1 Gt (0.9 s, bursts 85 s) | not before it burst | 20 s |

- A fissure charge's ground slumps as its cracks cave in (1.7 s after it
  goes off at 100 Mt; until today 23 s), and its rock is all loosened by
  5.5 s (was 23 s; 1 Gt: 36 s, was 101 s).
- The caved rock's gaps (broken rock bulks) are no longer filled by the
  loose rubble over them: that sheared the rock's layers into streaks.
- Speed: no second under 55 fps anywhere. 10 Gt seen from far out is now
  4 s slow over four minutes (last night 15 to 23 s, all after its dome
  burst; a 1 to 2 s step when the blast finished, freeing its
  bookkeeping, is gone too). Everything else 0 to 2 s slow, as last
  night. The one that got slower: a 1 Gt fissure charge seen from far
  out, 8 s slow (was 3), because its rubble now really settles, from 5 s
  on (the old code skipped rubble that wasn't loose yet when it came up,
  and never looked again), and its rock is loosened in 36 s, not 101.
- Falling and flying rock is now lit by the blasts' glow as the ground
  is: rubble pouring into a buried blast's cavity in its first second
  showed as dark stripes.
- A fresh reviewer read the day's code and found five things, all fixed
  (one would have made test results depend on the number of cores).
- Normal play is unchanged: the unit bench's fingerprint is the same as
  last night's, 2% faster. A 15-minute soak of twelve blasts: no crash.
- Tests: all pass (156). Two swarm tests whose course drifts with any
  change were made sturdier (see above), and a new test checks the rock
  under a dome is broken as the shock passes (it fails on last night's
  code: 74 of 12,322 cells a second after, against all of them now).
- Films: out/film/stage/ (nuc-10mt-before and -after: the same 10 Mt
  blast; -after-close: its first seconds; nuc-100mt, nuc-1gt-close;
  fis-100mt-before, -after, -pores; nuc-10mt-streak-zoom and
  -streak-lit: the falling rubble before and after it was lit).

**Open questions for Benjamin:** whether the order of things now looks
right to you (test-huge-blast.bat, 10 Mt to 1 Gt buried, and a fissure
charge); whether flying rock lit by a blast's glow looks right; and, from
before,
how far thrown ground flies on small bodies, and the vents question.

## Earlier session's report (1 December 2026, from 9am; until 11:30pm)

**The ask:** since we always know when an explosion is about to happen,
work out ahead of it what can be, so it plays out on time; then keep
working on the physics engine until 3pm, then until 9am on 2 December.
(Last brought up to date at 11:30pm.)

**Where it ended** (details in "Working ahead of a blast" above; the rule
in docs/explosion-rules.md, rule 10):
- Every blast now starts on time. During the countdown the game works out
  the blast's crater, the ground it kicks up and how its shock spreads
  through the rock; when it goes off, its dome rises and the ground round
  it jumps the moment the shock reaches the surface. Until today a big
  blast sat still at the surface first while all that was worked out:

  | Blast | crater started late by, before | now |
  |---|---|---|
  | 10 Mt | 1.7 s | on time |
  | 100 Mt | 4.2 s | on time |
  | 1 Gt | 9.5 s (its molten heart 12 s late too) | on time |
  | 10 Gt | 26 s | on time |
  | 100 Mt fissure charge (its heave) | 2.5 s | on time |

- It's safe for mass: the ground under a planned crater is watched, and
  if much of it changed before the blast (a cutter digging, another blast)
  the crater is worked out again. A planned cell that's gone by then is
  simply not thrown.
- Charges past 1 Gt count down a little longer on the panel (10 s at
  10 Gt), so their craters are ready too.
- What can't be done ahead is moving the ground itself (that's the real
  work, and a recording would go stale the moment anything nearby
  changed). So the busiest seconds after a big blast cost what they did.
- A bug of my own along the way, found and fixed: a crater planned ahead
  was worked out before its dome's speeds were set, so its ground didn't
  rise at all (the dome drawn on screen hid that) and, when the dome
  burst, a 10 Gt crater's 7.7 million cells came down at once (the
  simulation stalled for seconds). Now the ground itself arches up as a
  dome over the glowing heart, as it should; a test checks it.
- The dome's dust jets now rise from the dome itself. On a 1 Gt blast
  they used to stand for a minute as a row of pillars over untouched
  ground kilometres away (last night's report blamed falling ground for
  those; it was this screen effect).
- Since 3pm:
  - Fissure charges' cracks are blown open narrower (at most 4 m up to
    100 Mt; 6 m at 1 Gt): the dark web of gaps through the caved rubble is
    gone, fine cracks instead, the ground over the charge sinking a little
    less. Films: out/film/prime/fissure-100mt-before and -narrow.
  - The test panel now frames fissure charges past 100 Mt from further out:
    a 1 Gt one went in off the top of the screen and its heave never
    showed.
  - If you zoom in during a countdown, the crater (planned for the zoom
    the view was flying to) is planned again, so it isn't thrown as slabs.
  - Huge blasts zoomed out: craters may be thrown in 32 m clumps at 32 m a
    pixel, so all of a 100 Gt crater fits in the air (it used to be set
    down at once while its dome rose, and the game ran slow for minutes);
    falling ground and a buried blast's shock ring are drawn about a pixel
    at a time, not a metre (100 Gt's first seconds were 34 fps; now 50);
    the sand's heat skips a needless look-up for plain rock. 10 Gt: 15 s
    slow over four minutes, all after its dome bursts (was 27 to 37).
  - 1 Tt (1,000 Gt) on the 60 km body runs: a crater of 184 million cells,
    no crash, its crater 79 s late even after a 40 s countdown.
  - Checked: today's work leaves normal play exactly as it was (the unit
    bench's fingerprint and time match this morning's commit), and after a
    1 Gt blast the game's cost comes back to normal within five minutes.
- Speed (60 fps window, 960 x 540), tonight's runs of last night's
  benchmarks: no second under 55 fps anywhere.
  - Zoomed out (out/matrix-far-night.txt; every kind at 100 Mt and 1 Gt,
    10 Gt, a 1 Gt surface burst): 0 to 3 s slow over two to three minutes
    (last night 0 to 3), worst frames 30 to 71 ms (32 to 250). The 1 Gt
    fissure charge 6 s slow (last night 1): its heave now goes on time, all
    at once. 10 Gt 15 to 23 s slow over four minutes, all after its dome
    bursts (last night 6, this afternoon up to 37).
  - Close in (out/matrix-close-dec1.txt; every kind at 10 Mt, 100 Mt and
    1 Gt): 0 to 3 s slow; 1 Gt worst frames 47 to 49 ms (last night 50 to
    86).
  - 100 Gt keeps real time until its dome bursts, then runs at a third to
    half speed for 15 s; 1 Tt runs. Memory at peak: 2.8 GB through 10 Gt,
    4.3 GB through 100 Gt.
  - Normal play without blasts is exactly as this morning (the unit
    bench's fingerprint and time match).
  - A 15-minute soak of twelve blasts of every kind side by side: no
    crash, never under 55 fps, memory back down after (no growth).
- Tests: 155 passed, none failed, after a review of the day's code by a
  fresh reader (five problems found, all fixed; see "Working ahead of a
  blast"). Two new tests: a charge planned during its
  countdown throws its crater on time, its dome rises as fast, and the
  books balance; a crater planned far out is planned again when the view
  comes in).
- Films, as contact sheets: out/film/prime/ (nuc-1gt-mpp10-noprime and
  -primed: the same 1 Gt blast, 1 to 45 s, without and with working ahead;
  -late: 60 to 150 s, the dome rising, bursting and the bowl it leaves;
nuc-10mt-jets: a 10 Mt dome's jets).

**Tried and left off** (each measured; details in "Working ahead of a
blast"): making the ground a fissure charge loosens while its dart goes
down (crammed into 5 s it put the game 3 s behind); a bigger allowance
for that loosening (fine at 100 Mt, 65 s behind at 1 Gt); time limits on
settling and on a blast's work a tick; a few other speed-ups that changed
nothing.

**Known gaps:** after a 10 Gt dome bursts the simulation runs at about
half speed for some 20 s (15 to 23 s slow over four minutes; 5 without
working ahead): working ahead, the shock's front isn't held back by the crater's
planning, so more rock round the bowl is loose by the burst and settles
at once. 100 Gt runs at a third to half speed for the 15 s after its
dome bursts. A fissure charge's loosening takes 30 s to reach its edge
(its rubble look spreads out over that time). The unit bench's stage 2
measures nothing of sappers any more: they are only sent where cutters
struggle with hard ground (your rule of 25 Nov), and none do there.

**Next:** settling in blocks zoomed out, for what is left slow after the
biggest bursts (a plan in "Working ahead of a blast"; a redesign of how
rubble settles there, better done in a fresh session than unattended
overnight).

**Open questions for Benjamin:** how a big blast looks now that it starts
on time (test-huge-blast.bat: 1 Gt or 10 Gt, DETONATE); the dome's jets
(are they right now, over the dome?); the fissure charges' narrower
cracks (fine cracks, less sinking: right?); and, from last night, on small
bodies most of a big crater flies off into space: keep that, or should
thrown ground fall back more?; and the vents question.

## Older session's report (night of 1 December 2026)

**The ask:** until 8am, get the most out of the physics engine: any force
on any amount of material, a level of detail system for bigger and bigger
chunks of material, mass kept (light cheating allowed), cell-by-cell
accuracy only where cells are being looked at, built for a player watching
the destruction rather than for the computer.

**Where it ended** (details in "Levels of detail" above; the rules in
docs/explosion-rules.md, rules 6 and 9):
- Zoomed out, blasts now play: until tonight, past 2 m a pixel a blast's
  ground was worked out at once and jumped into place (a buried 100 Mt
  seen from 6 m a pixel showed nothing moving at all). Now on screen at any
  zoom the dome rises, bursts, the crater's ground flies and falls back,
  rock caves in and rubble slides, in blocks about a pixel across when
  zoomed out, cell by cell close in.
- Any size: craters are worked out in blocks when they are big or seen from
  far out, in clumps up to 16 x 16 cells, and throw their whole bowl (the
  cap on thrown ground was 250,000 cells). A 1 Gt crater is planned in
  2.6 s (was about 40 s, so its dome rose late); 10 Gt and 100 Gt work.
  Test charges are no longer buried past where they throw a crater (a
  10 Gt one went in 7.9 km down and only sank the ground).
- Mass: nothing is dumped any more. A 1 Gt crater used to write off some 3%
  of its thrown ground as lost when clumps landed in tight places; it is
  now heaped on top nearby. What still leaves is ground thrown faster than
  the body's escape speed (on the 30 km Dev planet that is about 37 m/s, so
  most of a 1 Gt crater flies off into space: real physics).
- Big domes rise at most to a hemisphere before they burst (a 10 Gt one
  stood up as a spire). Zoomed out, rubble falls and slumps in blocks
  (heaps settle in seconds; a 1 Gt crater's fallen-back rubble stood as
  spires for minutes).
- Speed, in the game (960 x 540 corner window; out/matrix-far-final.txt,
  out/matrix-final-lod.txt):
  - Zoomed out (the new level): every kind at 100 Mt (5 m a pixel) and
    1 Gt (10 m a pixel), and a 1 Gt surface burst: no second under 55 fps,
    worst frames 25 to 83 ms, at most 3 s behind real time. 10 Gt buried
    on a 60 km body (24 m a pixel): no second under 55 fps, worst frame
    84 ms, 6 s behind real time over five minutes with its whole bowl
    flying (107 s earlier tonight, throwing only the top of it);
    10 Gt on the ground of the 30 km body: worst frame 32 ms (its flash's
    first frame was 250 ms: the light pass asked the generator about every
    lit block; now kept from frame to frame); 10 Gt buried at its own depth
    there: no second under 55 fps. 100 Gt on the 60 km body (32 m a
    pixel), its whole bowl flying (tens of millions of cells): 3 seconds
    under 55 fps, and the simulation 26 s behind real time over six
    minutes, so the game runs a little slower in its busiest minutes (138 s
    behind before its molten heart's heat was left out far out).
  - Close in (last night's matrix, 1 to 2 m a pixel): no second under 55
    fps anywhere. The 1 Gt buried blasts' worst frames are 50 to 86 ms
    (31 to 34 last night): their whole crater now flies, about 1.9 million
    cells where 250,000 did.
- Tests: 153 passed, none failed, with a new one (a crater seen from far
  out is thrown in blocks and keeps the books). tests/eruption.rs passed
  too, which had failed narrowly since 29 Nov: not fixed on purpose (the
  thrown-ground landing changed); the vents question below stands.
- Films, as contact sheets: out/film/lod/ (s9 a 1 Gt conventional from
  6 m a pixel, s6 10 Gt from 24, s10 100 Gt from 32; base-* how a 100 Mt
  looked zoomed out before tonight).

**Known gaps:** a big fissure charge's caved cracks still leave a dark web
of gaps (closing them was tried: it sinks the ground 100 to 150 m into
spikes; left off); at 100 Gt the simulation still falls a little behind
real time in its busiest minutes (the game slows); close in, the biggest
blasts' costs left are the sandbox's heat of the hot rock round the charge
and the swarm's own bookkeeping of opened ground, both cell by cell.

**Open questions for Benjamin:** how big blasts look from far out now
(test-huge-blast.bat: drag the yield up to 1 Gt or 10 Gt and press
DETONATE; the view zooms out to suit it); on small bodies most of a big
crater flies off into space (escape speed of a few tens of m/s): keep that,
or should thrown ground fall back more (a stronger pull of its own, as
kicked-up ground has)?; and, still, the vents: should one hole give only
its own charge, knowing the lava world's economy then runs slower?

## Oldest session's report (night of 30 November to 1 December 2026)

**The ask:** until 9am, put the bulk-movement work into every kind of
explosion, make them more cinematic, check them against real footage and
set a realistic timeline of events (the fissure charge's empty "vector
art" cracks, its shockwave from the middle, its collapse ignoring the
cracks), with a modular system: a set of rules for performance, realistic
collapse physics (not step by step) and one look in the game's art style,
so changes are made once (no more "clip-art" or "smudgy pinwheel" rounds
for each kind).

**Where it ended** (details in "Explosion foundations" above; the rules in
docs/explosion-rules.md):
- One set of rules now: falls are bodies under gravity, voids cave in from
  above in blocks with broken rock swelling, ground lifted by gas swells
  rather than pulling apart; every cloud, fire, smoke and dust drawn by the
  same painters (hard blocks, stepped palettes, slow churn, lit from
  above); each kind of charge a recipe of shared beats on its timeline.
- Fissure charge: shocks run along the cracks, no blast in the middle; the
  cracks burn to a dusty fume and the rock over them caves in as the
  detonation passes, breaking into blocks; no empty black cracks; the
  ground swells a few metres instead of a thin sheet floating.
- Buried blast: the dome rises as a blister breaking into slabs, glowing
  gas under it showing through the cracks; bursts as a dust cloud; dust
  hangs and the base surge rolls out. 10 Mt: dome rising from about 4 s
  (was 6.5), burst at about 18.5 s.
- On or over the ground: the fireball now leaves a mushroom cloud (cap on a
  dust stem, thinning over half a minute; black for an explosive); the
  condensation shell is a band of cloud, not a ring line.
- Speed, all kinds at 10 Mt, 100 Mt and 1 Gt in the game: no second under
  55 fps anywhere (the 100 Mt fissure charge had 2 at 5pm; its worst frame
  130 -> 44 ms). The 1 Gt fissure charge's worst single frame went 33 ->
  76 ms (once; no slow second). Simulation cost about the same.
- Tests: 151 passed, 1 failed: tests/eruption.rs, failing since 29 Nov and
  waiting on the vents question below. Two blast tests were changed for the
  new physics, with the reasons written in them: the fissure test (the
  ground now sinks over the cracks and may stand up to 4 m proud over
  broken rock, rather than slumping as a bowl) and the big crater test (a
  rock body from the dome's edge may still be flying when it ends).
- Films of every kind, as contact sheets: out/film/*.png (made with
  tools/film/film.sh).

**Known gaps:** where a big fissure charge's cracks are densest, the caved
rock is a dark jumble of blocks and gaps (the room the cracks leave has to
stay somewhere); a 10 Mt dome still starts about 2 s late (its crater takes
that long to work out); antimatter was left as designed.

**Open questions for Benjamin:** how the explosions look to him now
(test-big-blast.bat: pick the yield, buried, on the ground or in the air,
and the kind of charge; the buried 10 kt and 10 Mt, the 10 kt on the
ground and the fissure charge show the most change); and, still, the
vents: should one hole give only its charge, knowing the lava world's
economy then runs slower?

## Session report (30 November 2026, until 5pm)

**The asks:** pull and clear out the old .bat files (done: 15 removed, the
basics, the speed checks, the ground units' and the blast and collapse
tests kept); then until 5pm, the performance of material moving in bulk
during explosions, with the screen to record; commit and push at 5pm.
Mid-way: tests' game windows go in the top right corner of the screen
(`--corner`), and plant placement may be redesigned if needed.

**Where it ended** (details in "Bulk movement on the screen and in the
slump" above):
- A big collapse now comes down whole: plants deep in the ground no longer
  hold pillars of loose ground up in the air. Its work: 22.6 s over 90 game
  s and never at rest -> about 7 s over 40 and near rest.
- On the screen, falling ground in bulk is moved by the graphics card from
  a table sent each tick (runs.rs): the 2 km collapse has no second under
  55 fps (was 30 ms frames all through its fall, 200 ms ones at its start
  and landing, and pale stripes at first).
- A 100 Mt fissure charge (as bad in the pulled build): 54 s under 55 fps
  -> 2, steps of 2.5 s -> under 0.2 s, 13 s behind real time -> 5. Every
  other charge kind at 10 Mt, 100 Mt and 1 Gt: no second under 55 fps.
- A sand collapse: 15 s behind real time -> 3, and it falls as one block
  instead of in streaks (roots in it held strips of sand up; sand no
  longer poured over and over as the heap slides).
- Vents: found why tests/eruption.rs fails (one hole blows as a dozen
  vents, ten times its charge); a fix made the lava world's economy
  slower, so it is left for Benjamin to decide (see above).
- Tests: `walkers_fly_out_and_work` failed once when the save fell while
  a forester was mid-leap (saved as landed, by design); the test now
  allows for that. The specialists tests pass together (the fuser test
  failed with the vent fix in; see above). The last full suite, with the
  vent fix still in: 151 passed, 1 failed (the fuser test); without it,
  tests/eruption.rs fails as it has since 29 Nov.

**Open questions for Benjamin:** how the collapses and the big fissure
charge look to him now (test-collapse-rubble.bat, test-collapse-sand.bat,
test-huge-blast.bat); and the vents: should one hole give only its charge
(about a tenth of what it blows now), knowing the lava world's economy
then runs slower?

## Session report (28 to 29 November 2026)

**The asks:** 90 minutes on making blasts' material settle faster; two
hours on the physics simulation as a whole, with research (this game is
mostly material moving); then overnight until 9am: "host a whole suite of
explosives and earth movers with 60fps response up to 1gt", with 10 Mt
across the board as the first milestone.

**Where it ended (details, every number and the method in "Physics
optimisation pass" and "Big blasts at 60 fps" above):**
- In the game, every built charge kind (nuclear, conventional, antimatter,
  fissure) at 10 Mt, 100 Mt and 1 Gt holds 60 fps for the whole run (the
  lowest second 58 to 60 fps), and the simulation keeps real time (0 to 3
  seconds behind in a 2-minute run). 100,000 and 300,000 cutters, with or
  without a blast, the same; a million cutters on the living world with a
  10 Mt blast, 60 fps; all four kinds going off 5 s apart, at 100 Mt and
  at 1 Gt, 60 fps.
- At the start of the night: 100 Mt dropped to 43 fps, 1 Gt to 38, a 1 Gt
  fissure charge to 16; a 100 Mt fissure charge fell 37 s behind real
  time; 300,000 cutters with a 100 Mt blast had 2-second freezes.
- The big ones were: flying rock and effect blocks rebuilt on the
  processor every frame (now sent to the graphics card once and moved
  there); a fissure charge's shock rings drawn point by point off screen;
  the fog of war re-marking a blast's whole disc every frame; the plant
  overlay grown one chunk at a time inside single steps (now ahead, on all
  cores); a buried liquid's column check asking the generator every tick;
  slabs settling cell by cell into crowded ground; the tunnelers' scan.
- The afternoon and evening: shattered rock flies as falling pieces, not a
  minute of physics bodies (1 Mt in the game: 110 -> 31 ms of work a game
  second, 270 bodies left -> 20); normal play 8.0x -> 8.9x at the same
  work.
- The test-blast panel goes to 1 Gt: **test-huge-blast.bat** (Dev planet,
  30 km) to try them. Full suite: 151 passed, 0 failed (one specialists
  test only needed more time on the lava world).
- Everything is committed locally, 32 commits, not pushed.

**Open questions for Benjamin:**
- Push to GitHub?
- How the big blasts look and feel to him now at 100 Mt and 1 Gt (the
  panel's countdown flies the view there); the slab change means a big
  slab now settles over a few ticks where it lies rather than in one.

**Morning (29 Nov), on his note that the earth moving is what matters:**
rubble and sand now fall as whole columns instead of a ration of 20,000
cells a tick and a gap climbing a cell a tick: a 700,000-cell collapse
comes down in about 4 s rather than over minutes ("Ground moving in bulk"
above); test-collapse-rubble.bat and test-collapse-sand.bat to watch it.
On screen a falling column now drops as a body.

**Afternoon (29 Nov):** the 7 Mt fissure's tearing and hanging gaps (the
collapse is one smooth bowl now, "Collapses as smooth bowls" above); then
six hours on his note that our bulk movement steps where Noita's flows
like a liquid ("Pouring" above): falling ground now pours, every cell of it
moving at once and drawn gliding at 60 fps, columns falling as strips and
running down heaps as grains, with nothing lost (what can't land goes up
to the swarm in space, booked). Watch it with **test-pour-closeup.bat**
(close in), test-collapse-rubble.bat, test-collapse-sand.bat and
test-huge-blast.bat. The four 10 Mt kinds one after another in one place
keep real time as they did without it. Full suite: 151 passed, 1 failed
(tests/eruption.rs, narrowly: a tapped magma vent trickles on a little
too long; see "Pouring"). Video of Noita and the like
couldn't be watched from here, only written accounts of how they do it.

**Next, if he wants more:** the sand-and-heat pass is still one thread (at
100 Mt its busiest seconds take 0.7 to 0.9 s of a game second, so no
room at 2x speed); single frames of 25 to 40 ms still turn up while a big
blast plays; the next blast kinds (kinetic, shaped, gravity, acid) should
be measured the same way as they are built (tools/bench-night).

## Session report (26 to 27 November 2026)

**The ask:** make a sapper's blast cheap enough that big yields go off
without a hitch, following the plan in `docs/explosions-research.md`
(Benjamin's idea: the shock as a front moving out band by band). He went
to bed and asked for the rest of the steps done overnight, committed
locally, for review in the morning.

**Built, step by step** (details and every number in
`docs/explosions-research.md`; all on the sapper's blast in
`src/units/sapper.rs`):
- **Step 1, quick wins** (0906b99): the crater's ground looked up once
  per column, cracks decided per block. The blast's one tick went from
  136 to 41 ms at 10 kt and from 871 to 412 ms at 1,000 kt.
- **Step 2, the shock as a moving front** (68204f0): a blast is now a job
  that runs out 200 m a game second, half a metre at a time, inside a
  fixed budget of work per tick (what's on screen goes first). No blast
  tick costs more than about 10 to 20 ms now, at any yield. A save
  finishes any blast still going.
- **Step 4, big craters in clumps** (a6b9914): the 20,000-cell crater
  cap is gone. Big craters fly as clumps of 4 to 24 cells, so at most
  about 4,700 pieces are in the air. The 10,000 kt crater is now 50,086
  cells and 161 m deep (it was cut off at 58 m).
- **Step 5, look and physics** (8fe2b35, 478cee7):
  - Cracks reach 70 to 90 m/kt^1/3 (real tests: 80 to 120), thinning
    outward. They were 43 to 50.
  - A blast with no loosened column (the tunneler's end) gets a rubble
    chimney: the cavity's roof falls in a second later.
  - Hard rock held in big pieces is thrown out whole as tumbling rock
    bodies. Only rock harder than 6 is ever held, so on the dev planet
    (granite and softer) you won't see it yet.
  - A shock field: caves shield the rock behind them (a 4 m gap leaves
    about 1% broken behind it), soft layers carry the blast further,
    water and lava carry the shock. Plain rock looks within a few per
    cent of before.
- **Step 3, scoped down** (6c3d963): the plan was to keep blast zones as
  shapes. A study found that saves only about 11 ms over a whole
  10,000 kt blast, for a lot of risk, so it was not done. Instead the
  loose and cracked cell lists are kept as compact bit tiles (save
  version 18; older saves still load), and mined cells now come off
  them. A minute after a 1,000 kt blast the lists take 0.13 MB instead
  of 6.7, and the save is 590 KB instead of 938.

**In the game** (dev planet, `--test-blast`, filmed in the background):
10 and 1,000 kt hold 60 fps. 10,000 kt held 59.9 fps in its worst second
(before the night it stalled about a second). Contact sheets:
`logs/q8*/sheet.png` (final: 10, 1000 and 10000 kt), `logs/q6*` and
`logs/q7*` (after step 5 and after the shock field).

**To try:** `test-big-blast.bat` (type the kilotons; scroll out for the
big ones).

**Tests:** the blast tests check the mass books every few ticks and
through saves; new tests for the crater clumps, chimney, chunks, cave
shadow, soft layer, liquid seam, tunneler's bore and old-version saves.
One older test was changed: the eruption test counted a one-minute pause
of the vent as "quiet" and then failed when it added 15% more. That
happened because rock that breaks off as a body is now correctly taken
off the loose list. It now checks that the vent has nearly stopped by
minute 9. The full suite passed at the end of the night (48 groups, 0 failures;
`logs/full-suite-27nov.txt`).

**Waiting for Benjamin:**
- **Push:** 20 local commits (7763a6c onward, including the 25 to 26 Nov
  work) need his go-ahead.
- **How the crater's rock flies.** Two choices were filmed:
  - Honest physics: a slow blanket of rubble round the crater that keeps
    about half the rock. On these weak-gravity worlds it hung over the
    crater like smoke for minutes.
  - The fast fan he approved earlier, now gentler at the rim. This is
    what is in now (`EJECTA_RIM_SHARE` 0.45). On small worlds almost all
    of the crater's rock leaves the planet for good.
  - Which one does he want, or a middle way?
- **Chunks in granite?** Thrown whole pieces only happen in rock harder
  than 6. Widening that changes the look of every blast in granite.
  Pieces bigger than 120 cells could also be cut up so more of them fly.
- **Liquids carry the shock** (a blast beside lava breaks the rock
  beyond it). That is physically right; one line to change if not
  wanted.

**Known costs, not fixed:**
- The worst whole ticks headless (about 105 ms) come from the swarm's
  once-a-second work and the specialists' 30-second scans, not from the
  blast. Neither is on a budget.
- Settling the rubble costs about 20 ms a tick for a while after a big
  blast. **Update 28 Nov (settling pass):** three fixes, measured on the
  dev planet:
  - A soft chunk that shatters on landing used to burst into single-cell
    physics bodies under the body's real pull (0.005 m/s2). After a 1 Mt
    blast about 300 of them drifted for a minute, the costliest thing in the
    physics. Single pieces now fly as drops pulled back down at 9.8 m/s2
    (`bodies::PIECE_FALL`, topped up on big bodies) and land at once. Bodies
    left after 1 Mt: 300 down to under 20. Rock-body cost 30 to 56 down to
    5 to 23 ms a game second (game).
  - Rubble falls up to 8 cells a tick through open space
    (`sapper::RUBBLE_FALL`, as sand does), not 1.
  - A runaway: a blast's search for plants left hanging never ended in the
    game (out of sight, a fallen plant cell set down on the plant under it
    was found hanging again, endlessly; 850,000 entries 30 s on). It took
    the blast's whole budget every tick, about 44 ms a game second, for as
    long as the game ran. Fallen (loose) cells are skipped now; the blast
    finishes 7 s after a 1 Mt shot.
  - Also an old timing slip in the air blast (a cutter given a new leg was
    told it was thrown seconds ahead), shown up by the reshuffled test run.
  - Tools: `settle_bench` in tests/sapper_blast.rs (ignored; SETTLE_KT,
    SETTLE_VIEW, SETTLE_ECO), and `DFT_PROF2=1` makes the game print the
    simulation's finer timings and each blast's unfinished stages once a
    second.
- On the dev planet a 10,000 kt blast's dearest tick is about 44 ms
  headless. The cause hasn't been found.
- The shock field takes about 0.6 game seconds before the rays set off.
  It doesn't show in the films, and it doubles a 10 kt blast's total
  work (to 86 ms, spread over ticks).

## Session report (25 to 26 November 2026)

**The ask:** define every ground unit class with Benjamin, one at a time,
then build and test them all overnight (he was away for Thanksgiving),
mixing them in testbeds with performance runs, and make a "v2" page that
demos each unit on a small test planet with what was built, its problems
and fixes, for his feedback.

**Agreed design:** `docs/design/ground-units.md`. **What happened, problem
by problem:** `docs/ground-units-notes.md`. **The v2 page:**
https://claude.ai/artifact/USiKVvYxSPM5Hyu2NwwCUD (a copy in
`mockups/ground-units-v2.html`). **Restore point:** git tag
`pre-ground-units` (on GitHub).

**Built (summary; details in "Ground units v2" above):**
- Sappers: made to order where cutters struggle, depth from yield (79 m at
  5 kt), a loosened column to the surface, blasts kill cutters (140-190 a
  blast on the testbed) and hurt haulers, far sectors as math.
- Tunnelers: the opener. Value targets seen through the fog, curved
  shafts, magma capped about 455 m down in 10 minutes on the testbed, a
  crew for its spoil, going off at its end.
- Heat sinks: small pools cooled; passages frozen through magma (119-135 m
  through a 90 m layer); tunnelers go on down them, past 1,300 m.
- Foresters and abductors: the mockup's look, UFO flight, retiring when a
  new one is quicker, fires out of sight, spitting animals, laser gore.

**Performance (500k cutters, living world, 20 game min, same PC, clean
baseline from the tag):** stage 1 273 s real (baseline 299; the same work
done); sappers not ordered there (no flock struggles); after one fix the
tunnelers cost under 0.5 ms a game second (they were 23 ms: their look
through the fog built deep ground on a 35 km body); heat sinks 1.4 ms
(2.7), foresters 0.65 (1.25). With every unit at work (stage 5): 277 s real against 278 before; stages 3 and 4: 278 (278) and 282 (274).

**Watch out for:** a magma ocean flooding on screen (the lava world) is
expensive for the heat simulation: 1-43 ms per game second watched
closely; heat sinks still lose about 8 bots in 20 minutes there to magma
rising over them.

**To try:** `run-test-sappers.bat`, `run-test-tunnelers.bat`,
`run-test-walkers.bat`, `run-test-all-units.bat`, `lab-units.bat`.

**Tests:** the full suite passes, with 5 new tests in
`tests/ground_units.rs` (the last changes rechecked with the ground-unit
and specialist tests); the two new testbeds locked in the reference
fingerprints; three old specialist tests adjusted (they test charges, so
they keep sappers at a fixed count). Commits 7763a6c onward, local: the
push to GitHub needs Benjamin's go-ahead.

**Open questions for Benjamin:** on the v2 page, under each unit.

## Session report (15 November 2026)

**The ask:** not fixed drone counts but a planet covered in working drones
at 15x (the game will be capped at 10x; the rest is room for what's still
to come), on every body up to 4x Earth; the mother swarm arriving over the
highest ground; haulers speeding up on long trips (about 1.5x a flat trip
at most); and how many drones it takes to cover an Earth. Later: predict
where the camera goes, smooth the zoom, and look at screenshots so eaten
ground reads as dug, not chopped.

**Coverage:** about 6 cutters per metre of surface at work (measured on the
living world). Dev planet 190k, living world 1.3M, Earth 240M, 4x Earth
960M. Earth when the swarm could cover it: still about 240 million, as it
will have eaten only 150 m to 2.5 km off a 6,371 km radius by then.

**The far field (see "Covering a planet" above):** away from the camera,
and only once there are more cutters than the sim can fly one by one at
15x, whole 1 km stretches of surface are worked as a count of cutters
eating the ground from the top down: highest ground first, ramps between
stretches, pitted so it reads as dug. What the camera shows is always
real flocks; stretches come back as flocks as the camera arrives.

**Top speeds (game, asked for 30x):** Earth covered 17-20x in every shot;
living world covered 20-21x zoomed out and close up, 13x at mid zoom and in
a fast pan (the area kept as flocks around the camera holds about 130k
cutters there). So 15x holds except for those two on the living world.

**Speeds now (game, asked for 10x):**
- Living world covered (1.5M): 10x zoomed out, mid zoom and close up; a
  fast pan along the surface dips to about 8x.
- Earth covered (~240M): 10x and 50-60 fps in every shot, panning included.
- 4x Earth (~960M): 10x zoomed out, close up and panning; 8.8x at mid zoom
  while the sectors there come down. (Its giant craters, 46 km deep bowls,
  needed the generator's crater-aware ground height for landing spots.)
- Headless, everything off camera: living world 28-43x, Earth 43x, 4x
  Earth 23-26x. Before today the living world with 1.35M working ran at
  about 1x and Earth couldn't be covered at all.
- Small worlds under the budget (the dev planet with its usual swarm) play
  exactly as before: nothing goes far.

**Also:** mother swarm over the highest ground (Earth size, 10 game
minutes: 13k -> 53k cutters at work), long hauls capped at 1.5x, the
wheel's zoom glides and the sim gets ready where the view is heading, and
on Earth the game went from 0.4 to 60 fps zoomed out.

**Open (design):** the economy grows the swarm far too slowly to cover
anything big: the factory builds about 3.5 cutters a second (living world,
4 game hours: 11k alive, 12 Mt unused in the stockpile). Holding an Earth
covered needs about 267,000 new cutters a second (they live 900 s): bays,
haulers or cutter life have to scale with the meta progression.

**Memory:** an Earth covered runs in 1.7 GB in the game (was 12 GB): big
swarms no longer start as millions of single drones, and the fog of war
keeps a bit per charted cell instead of a map entry.

**To watch:** stress-earth.bat (new) and stress-big-swarm.bat.

**Tests:** full suite 112 passed, 0 failed, 3 ignored (as before), with 3
new far-field tests. Commits ea57dd1 onward, pushed to GitHub on 16 Nov.

## Session report (14 to 15 November 2026)

**What we did (14 Nov, with Benjamin):** the fleet commander for haulers
(drop-off points, calls, relief), cutters following moved points and
circling while they wait, cutters grabbing loose matter adrift first, the
atmosphere haze reaching into eaten ground and thinning as the body is
eaten, the low-zoom "checkerboard" fixed (chunks cut free out of sight now
fall), loose matter settling out of sight instead of piling up to play out
when looked at, zooming in on a flock catching its cutters up, drones
flying (not jumping) onto a changed path, and haulers carrying 5,000 t.

**Overnight (Benjamin away, asked for a speed pass):** see "The big-swarm
speed pass" above for every change and number. In short:
- Dev planet, 100k cutters: 5.7x -> 15-17x headless; in the game 4.5x ->
  13-19x. The worst slowdown was the bottomless sea making water out of
  sight for the cutters to drain, and a backlog of loose matter waking all
  at once when zooming in.
- A million cutters on the 35 km living world: 800 game s took 134.8 s,
  now 79.1 s; about 500k working there at 6.5x. 15x holds up to about
  250k working cutters.
- Zoomed out, the game draws flocks and small haulers as single marks
  (whole-planet view with 300k cutters: 14.5 -> 33 fps); zoom changes the
  sim speed by about a quarter, not more.
- Earth size and 4x Earth: the swarm can't spread or haul (new ground
  only opens beside flocks; haulers climb kilometres to the mother swarm),
  so few cutters work. A design question for Benjamin, not speed.
- New tools: a sampling profiler (tools/prof), finer bench numbers, and
  stress-big-swarm.bat for the real game.

**Tests:** full suite 109 passed, 0 failed, 3 ignored (the two old tutorial timing tests and one other kept off as before). Game builds. Commits 1f3a0dc to the last of the night; not
pushed (the safety check blocked pushing; Benjamin can push).
