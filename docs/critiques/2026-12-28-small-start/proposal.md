# Proposal: a small start, and remote sites (RETURN TO SWARM)

Design stage, 28 Dec 2026. Nothing built yet.

## Benjamin's words (28 Dec 2026, in full)

> So I was thinking that starting with a 2 km asteroid is probably a little too much because
> there's not a whole lot to do at the beginning of the game and no real decisions to make. So I
> think we should develop a class of asteroids on the planet generation system to start out with
> something as little as a 50 meter wide asteroid with only cutters returning material back to the
> swarm and haulers get introduced as the first unit upgrade to make cutters a little more
> efficient. So I think we should start out with a 50 meter asteroid with a core, just one core,
> and begin the process of the meta upgrades as being the central focus of the game versus waiting
> for the full upgrade tree to happen on the end game runs. I think this would smooth out the
> starting experience more, while letting players exercise a little bit more agency without
> getting bored staring at something for 15 minutes that does nothing. Another feature I want to
> add is a return to swarm function in the meta tree that allows us to enable the idle game portion
> of this whole program. After a certain point, we should be allowed to return to the swarm and the
> one that's eating the current planet should be able to continue its journey, albeit a little
> more slowly, with a series of upgrades allowing higher efficiency for the secondary mining sites.
> My vision is for players to eventually be able to choose a larger body to start working on and
> gather materials and eventually receive passive income from planets as they're consumed while we
> are working on a more interesting planet or destroying all life or harvesting plant life with a
> purpose.

## Where things stand (facts)

- The first body today is `tutorial-0-1km` (data/bodies/tutorial-0-1km.toml): a rubble asteroid,
  radius 500 m, a 20 m iron core. Its economy is data/scenarios/tutorial-0.toml: 60 cutters, a
  furnace ship, cargo ships as storage, haulers, energy barges, and a run tree driven by weights
  alone (docs/design/tutorial-0.md). Every research plan takes the core in 18-21 minutes
  (`cargo run --release --bin tutorial -- --all`, 24 Dec); with even weights the run's upgrades
  land four at a time at 2:28, 5:20, 9:40 and 16:21.
- `tutorial-1-2km` and `tutorial-2-3km` exist as bodies. The campaign (data/campaign.toml)
  offers three bodies after the first, scaled to the starter swarm.
- After a run the swarm goes home (game/src/travel.rs), banks its haul in the master swarm's
  ledger (src/master.rs, saves/master-swarm.toml, one account per material), and the meta tree
  (data/meta-tree.toml, 213 nodes; docs/design/meta-tree.md) is bought with core samples and
  elements. EARLY LAUNCH (leave before the core, a lower share, no core) is one of the first meta
  unlocks; CORE SALVAGE brings part of a forfeited core home.
- The HULLS branch is linear: tiller > sapper > fracker > express > accumulator > tunneler >
  dowser > heat sink > tender > siphon > helios > forester > abductor > maw. Cutters and haulers
  are the starting units.
- The design plan says "Offline progress: none in v1. Later it may run until the current body is
  consumed." (docs/design/game-design-plan.md:357). The game's sim is recorded and replayed
  (inputs, the clock's answers, state hashes); the master ledger is outside it.
- Standing rules: nothing comes from nowhere (every craft launches from and lands on a real
  machine); the swarm never hides; rising cost gates the run tree, no caps.

## Proposal

### 1. A ladder of first bodies, starting at 50 m

A new body class in the generator, **the pebble class**: rubble asteroids from 50 m to about
400 m across, each with one small core. Sizes are generated (seeded), not hand-made levels.

- **The first meal: a 50 m pebble** (radius 25 m, about 65,000 m³; at a rubble density of
  1.8-2.5 t/m³ about 120-165 kt), one core of a few metres. Surface gravity about 1e-5 m/s²,
  escape speed about 3 cm/s.
- **The starting swarm brings only cutters and the mother swarm.** No furnace ship, no cargo
  ship, no haulers, no energy barges. Cutters cut and fly their own loads up to the mother swarm.
  Energy comes from the mother swarm's own store (it holds 50k E today), which the run spends
  down. Target: the core in **3-5 minutes**.
- **The run's choices:** the run tree has only the cutters' branch at first (its levers: speed,
  cut speed, cargo, health, lifespan, reach, thrift, cost), driven by weights as today. One
  decision is real from the first second: what the cutters get better at.
- **After the run, the meta tree at once.** The first run pays enough for one meta unlock.
  **HAULERS are the first unit unlock**, at the head of the HULLS line (hauler > tiller >
  sapper > ...): cutters hand loads to haulers instead of flying home, and the hauler branch joins
  the run tree.
- **The next bodies grow with the swarm:** the star map offers pebbles a step bigger each time
  (50 m, then about 100, 150, 250, 400 m), then today's 1 km asteroid and beyond. Each early meta
  unlock opens one new thing to decide on: haulers, then cargo ships (storage), then the furnace
  ship (power), then the energy barges, then EARLY LAUNCH, then the hulls. A run lasts about as
  long as it takes to need the next unlock.
- **Pacing target:** a meta purchase every run for the first 6-8 runs; each run 3-8 minutes; the
  1 km asteroid (today's tutorial 0) reached around the first hour, with most of today's tutorial
  economy unlocked by then rather than given.
- The tutorial tool (`--all`, `--search`) gets the ladder, so each rung's timings are measured,
  not guessed.

### 2. RETURN TO SWARM: remote sites, the idle layer

A meta node, **RETURN TO SWARM**, unlocked after EARLY LAUNCH (stage 2).

- **What it does:** at any point after the run's first core is taken (or after a set share of
  the body is eaten, if there is no core), the player can send the run's command element home
  while **a remnant swarm stays** and keeps eating. The body becomes a **remote site**.
- **Nothing from nowhere:** the remnant is a real share of the run's machines (say a quarter of
  its cutters and haulers, at least one cargo ship). They are taken off the swarm that goes home.
  What a site earns comes home as real shipments: a cargo ship docking at the home base on a
  rhythm, drawn arriving.
- **How fast it eats (no simulation):** a site is not simulated. Its rate is closed-form: the
  run's own measured intake over its last minutes (kg/s by material, from the run's books),
  times the remnant's share, times **site efficiency** (starting at 25%). The site eats the body's
  remaining mass, by its composition (the body's layers and survey), until it is gone. Mass is
  conserved: what a site ships was in the body and is debited from it.
- **Upgrades (a meta branch, OUTPOSTS):**
  - SITE EFFICIENCY: 25% climbing to 100% of the measured rate, in steps.
  - MORE SITES: how many remote sites can run at once (1 at first).
  - REMNANT SHARE: a smaller share left behind for the same rate.
  - SITE CORE: a site that ends with the core still in the body takes it at the end (samples, not
    the whole core; never a Heart, as with CORE SALVAGE).
  - LONG HAUL: the shipments carry more per trip, so less is lost on the way (a transit loss of
    10% to start).
- **Time:** sites run on real time while the game is open, whatever the player is doing (another
  run, the home base, the star map). Whether they run while the game is closed (offline
  progress), and how far, is Benjamin's call; recommended: yes, capped (8 hours at first,
  raised by a meta node).
- **Where they show:** the home base lists each site (body, progress eaten, income by material,
  time left) and the star map marks them. A finished site leaves a debris field on the star map
  (the body eaten).
- **Why it pays:** big bodies that take hours become worth starting: work one down while it is
  interesting, then park it as a site and go after something new (a living world to strip, a
  forest to harvest). The idle income funds the meta tree between active runs.
- **Replay:** sites live in the master ledger, outside the recorded sim, so replays are not
  affected. A site's shipments are booked when they arrive at home.

## Open questions for Benjamin

1. Does the 50 m start replace today's tutorial 0, with the 1 km asteroid later on the ladder?
2. Haulers at the head of the HULLS line, or as their own first node before it?
3. RETURN TO SWARM: only after the core, or any time after a share of the body is eaten?
4. Offline progress: yes (capped), or only while the game is open?
5. Is 25% the right starting site efficiency?
