# Tutorial 0: the first meal

Benjamin, 22 Dec 2026:

> You play as a self-replicating swarm of robots, similar to the gray goo theory, only on the
> macro scale. Your objective is to consume all life in the galaxy ... you start small. Your
> first target is a 100m asteroid ... This asteroid is your first big meal. In this case, I
> don't think the asteroid is large enough for an accumulator ... Build a furnace module that
> will sit on top of a small fuel storage ship ... The end goal is to harvest the small core
> which will act as a meta currency. Cores need to be created and procedural, named after
> increasingly valuable materials. This one would be the least valuable - the iron core ...
> come up with a game winning suggestion that can get us through this tutorial in about 30
> minutes. You can adjust any lever you want but store it as a potential option ... your only
> viable choices in game are the weight you apply to upgrades. Your current upgrade trees would
> be the cutters, the haulers, the storage ships, and the energy barges.

Later: "assume that you have intrinsic basic part generation built into the swarm. when we're
producing more than a few at a time, we'll be using production facilities and such. we aren't
at that point yet."

## Since 24 Dec: cutters cut twice as fast and carry twice as much

Benjamin, 24 Dec: "I'm fine if the cutters have a twice as fast default and storage. we can
always adjust the overall difficulty of a planet later." `[economy.cutter_levers]` in
data/scenarios/tutorial-0.toml: cut_speed 2, cargo 2 (research and haulers unchanged). Times to
the core and departure, the tutorial rock (`tutorial --all`, 24 Dec):

| Plan | Core | Gone | Levels (cutters/haulers/cargo/energy) |
|---|---|---|---|
| The forge | 18:14 | 19:20 | 5/0/3/5 |
| Stoke, then feed (recommended) | 18:18 | 19:32 | 5/0/4/4 |
| Even weights (the default) | 18:26 | 19:51 | 4/4/4/4 |
| Cutters first | 18:58 | 20:14 | 6/3/3/3 |
| Energy first | 19:44 | 21:02 | 3/3/3/6 |
| The trio | 19:55 | 21:28 | 5/0/5/5 |
| Haulers first | 20:14 | 21:44 | 3/6/3/3 |
| Slow burn | 20:55 | 22:42 | 5/0/4/5 |
| No research | 26:37 | 28:12 | none |

Every plan with research lands within 2:41 of the others; the default even weights are within 12 s
of the best. With even weights the upgrades land four at a time (2:28, 5:20, 9:40, 16:21): four
moments in 18 minutes. Planet mutators, to move a body's difficulty instead of the base economy,
are in docs/design/upgrade-ideas.md (Benjamin's idea, for playtesting).

## Since 22 Dec (later): a 1 km asteroid

Benjamin: "let's set the first tutorial level to a 1km asteroid and recalculate from there."
`tutorial-0-1km` (seed 3007, radius 500 m, about 2 Mt) with a 20 m iron core (about 10 kt, worth
about 100). The economy scaled about a hundredfold: 60 cutters and 300 t of seed to start, a
furnace burning 210 kg/s (about 800 E/s), 200 t haulers drawing 0.4 E/s each, 60 kt cargo holds,
research drawing up to 280 E/s and 0.9 t/s, every upgrade 40 times dearer, iron softened for the
tutorial (hardness step 1.2: a load of iron 27 s, not 94). The sections below are the 100 m
version's, kept for the record.

What changed in the sim to make it work at that size:

- **The core anchors the body** (src/bodies.rs `anchored`): cut round, the 45 m core broke away
  whole and drifted out of its disc, counted harvested undug.
- **Haulers are saved for** (`hauler_owed`): with cheap cutters spending every joule as it came,
  a 600 E hauler was never paid for (3 haulers to 4,000 cutters); a call left unpaid stops cutters
  being built until it is (set fresh each fleet pass).
- The core's finale is peel-limited: only its surface can be cut, so it takes about its radius
  times the time to cut a cell, whatever the swarm's size. Hence the 20 m core and the softer iron.

Times to the core (headless; the tutorial rock, and the mean with a second rock, seed 3008):

| Plan | Tutorial rock | Mean of 2 |
|---|---|---|
| Cutters first | 32:12 | 45:12 |
| The forge | 32:29 | 42:11 |
| **Stoke, then feed** (recommended) | **32:34** | 38:49 |
| Slow burn | 32:35 | 41:12 |
| The trio | 33:51 | 37:33 |
| Even weights | 37:18 | 44:30 |
| Energy first | 39:00 | 46:11 |
| Haulers first | 39:53 | 48:44 |
| No research | 62:31 | one of two never finished |

Levers (recommended / even, the tutorial rock): hotter furnace 32:15 / 34:55; colder 35:10 /
37:53; bigger start 31:57 / 37:03; cheaper cutters 31:49 / 35:38; long-lived cutters 32:27 /
37:07; faster research 30:33 / 35:06; slower research 35:25 / 39:51; haulers free 32:14 / 35:39;
thirsty 32:26 / 35:18; free holds 32:07 / 35:04; iron at full hardness 44:32 / 51:58.

At this size energy binds only for the first 15 minutes; after that the room on the shrinking rock
and the core's peel set the pace, so the good plans bunch at 32-34 minutes and the research rate
is the strongest lever. The second rock is a slower body (its rubble and lodes): the tutorial's own
is the one to tune to.

## What was built

| Piece | Where | What it does |
|---|---|---|
| The body | data/bodies/tutorial-0-100m.toml | 100 m rubble pile (seed 3007), about 19 kt, no jackpot lodes |
| Cores | src/cores.rs, data/cores.toml | the ladder Iron, Nickel, Copper, Silver, Gold, Platinum; a body names a rung; its seed varies radius and purity; value = mass x rung value x purity |
| The win | src/units/prize.rs | the core is a disc of cells at the middle; harvested when none is left solid; `launch.at_core` ends the run there |
| Furnace ship | src/units/furnace.rs, game/src/furnace_ship.rs | burns the fuel bunker with no Accumulator; a squat tanker with a furnace on its back, its mouth lit by its draw, fuel couriers from the cargo ships |
| Cargo ships | src/units/cargo.rs | real storage: full holds make haulers wait; a new ship is built as they fill (hull mass and 400 E, saved up a little at a time) |
| Run tree | src/units/research.rs, game/src/runtree.rs | four branches of seven upgrades each, researched at once, the weights the only choice; the panel (bottom left) has a slider per branch |
| Scenario economy | data/scenarios/tutorial-0.toml | the tutorial's economy over economy.toml, stored lever options and weight plans |
| Runner | src/bin/tutorial.rs, tutorial-scenarios.bat | plays scenarios headless (about a second each); `--search` tries every weighting |

No factory bays and no replicator: the swarm makes its own parts a few at a time
(`production.bay = []`, `units.universal_replicator = false`).

### Fixed on the way (they would have bitten any small body)

- The rock physics took the whole 100 m body for one chunk cut free (it was under
  `slab_max_cells`) and slid it, crushing every cutter. Free chunks are now at most a 64th of
  the body (bodies over 640 m as before).
- The Accumulator, the arrival, fires and melt only ran with the Universal Drone Replicator on
  (src/units/platform.rs returned early). They run whatever now.
- Jackpot lodes sized for kilometre bodies made the 100 m body 98% gold: under 500 m none is
  wider than a tenth of the body.
- Energy barges are drawn smaller over a small body (game/src/eships.rs `set_body_radius`).

### The upgrade tree page and the exit (22 Dec, later)

- **The tree** is branches (drones and research kinds) with sub-branches, each a run of levels
  (`[[economy.research.branch]] line = [...]`); a sub-branch with `after = "Line:n"` appears once
  another reaches that level, so the web grows. A branch researches its cheapest open level first.
  A level costs nothing while it would do nothing (no cutter upgrades before cutters, no barge
  upgrades before a barge); its share goes to the rest. `research.paths` caps the branches.
- **The page** (game/src/treepage.rs; Tab, or the panel's button): a full black screen over the
  running game, a neuron web in 4 px blocks grown out of one node. Drone nodes are tanks filled
  to their share in tenths (`research.steps`, 10 for now; finer control later as an upgrade): left
  click a tenth more, from whichever other holds most; right click a tenth back, to whichever holds
  least; the centre evens them (four branches: 30/30/20/20). Upgrade nodes show their effect under
  their name; hover cards give cost and progress. Text in DFT Block, the game's own font. Springs, charges and damping; each level done
  jolts the web around the new node. Drag pans, the wheel zooms, Home centres.
- **The exit** (src/units/exit.rs): the core harvested, every cutter comes home into its hauler
  (as a worn-out one is), haulers come up and are broken down into the swarm, then the barges,
  cargo ships and furnace ship are taken apart block by block (6 s each, mass back), then the swarm
  draws in to a short arc and climbs out of orbit. What it holds is the haul; its energy is spent
  on the way home. The haul and the core go into saves/master-swarm.toml (src/master.rs), the
  master swarm's running total. With the recommended plan: core at 25:43, gone at 28:26 with
  17,653 t (headless).

## The economy (data/scenarios/tutorial-0.toml)

The swarm arrives with 12 t of seed material, 8 cutters, 2,000 E of its own, a furnace ship
carrying about 3,300 E of fuel, and builds its first cargo ship and a two-segment barge. The
furnace burns 1.3 kg/s at full draw (about 5 E/s). A cutter costs 50 E, a hauler 150 E and
draws 0.08 E/s while it lives, a new cargo ship 400 E. Research draws up to 4 E/s and 10 kg/s,
before building takes its share, shared out by weight.

Energy is the only scarce thing: material piles up (the haul goes home), so cargo ships matter
by what they cost to build, and the branches that win are the ones that make or save energy.

## The run tree

(As sub-branches since 22 Dec: cutters = Cutting power, Matter compression, Flight, Frugality,
Endurance; haulers = Thrusters, Hauling capacity, Lean drives, Clamps; cargo = Hatches,
Bulkheads, Lathes, Hulls, Fuel sorting; energy = Draught, Grate, Cells. The same upgrades and
costs; researched cheapest first, the times below are unchanged.)

| Branch | Its seven upgrades, by cost (300 kg / 200 E up to 3.3 t / 2,200 E) |
|---|---|
| Cutters | Serrated heads (cut +25%), Lift vanes (fly +25%), Deep holds (carry +40%), Tempered heads (cut +30%), Lean frames (cost -25%), Long life (+50%), Diamond heads (cut +40%) |
| Haulers | Thrusters, Hauling capacity, Lean drives (-40% power), Quick clamps, Hauling capacity II, Thrusters II, Lean drives II |
| Cargo | Wide hatches (unload +50%), Bulkheads (hold +50%), Parts lathes (cutters -15%), Lean hulls (ships -40%), Fuel sorting (furnace +15%), Bulkheads II, Wide hatches II |
| Energy | Forced draught (burn +40%), Hot grate (+20% a kg), Bigger cells, Second firebox (burn +40%), Quick budding, Hotter grate, Blast furnace (burn +50%) |

The hauler branch opens with Benjamin's own Thrusters and Hauling Capacity. The rest come from
the game-flow critic's ledger where they fit (docs/design/upgrade-ideas.md): Logistics' hold
doors (Wide hatches, Quick clamps), the Accumulator branch's Throat and Burn efficiency (Forced
draught, Hot grate), Lean tanks / Lean hulls, Faster budding.

## Scenarios: weight plans (the player's only choice)

Times to the core harvested: on the tutorial's own asteroid, and the mean over three versions
of it (seeds 3007-3009), from `tutorial-scenarios.bat`.

| Plan | Weights (cutters / haulers / cargo / energy) | Tutorial | Mean of 3 |
|---|---|---|---|
| **Stoke, then feed** (recommended) | 3/0/1/3, from minute 8: 3/0/3/1 | **25:43** | **29:59** |
| Slow burn | 1/0/1/3, from minute 10: 3/0/1/1 | 27:01 | 33:21 |
| The trio | 1/0/1/1 | 27:39 | 32:51 |
| The forge | 3/0/1/3 | 29:45 | 34:56 |
| Even weights (the default) | 1/1/1/1 | 32:29 | 38:31 |
| Energy first | 1/1/1/4 | 34:21 | 38:33 |
| Cutters first | 4/1/1/1 | 36:21 | 46:18 |
| Haulers first | 1/4/1/1 | 37:25 | 43:08 |
| No research | 0/0/0/0 | 44:02 | 55:53 |

The search (`tutorial --search --seeds 3`) tried every weighting with each branch at 0, 1 or
3, then two-phase plans built from the best: every top plan leaves haulers at 0, runs energy
high early and moves weight from energy to cargo and cutters at 6-10 minutes.

**The paradigm: stoke the furnace, then feed it cutters.** Early, every joule of extra burn
compounds (more cutters, more research); later the furnace is good enough and what the swarm
lacks is cheaper cutters and holds that cost less energy. Haulers are left alone because a
flock's drop-off point always holds a hauler: the fleet's size follows the flocks, not the
load, so a better hauler saves almost nothing (Lean drives repays its cost only after about 33
minutes).

## Scenarios: economy levers (stored options, alternatives to the numbers above)

| Option | What it changes | Recommended plan | Even weights |
|---|---|---|---|
| (as set) | | 25:43 (29:59) | 32:29 (38:31) |
| lever-hot-furnace | furnace 1.8 kg/s | 24:22 (26:25) | 26:59 (30:13) |
| lever-cold-furnace | furnace 1.0 kg/s | 35:48 (43:58) | 40:13 (53:06) |
| lever-big-seed | 30 t seed, 16 cutters | 25:42 (31:55) | 32:35 (37:51) |
| lever-cheap-cutters | cutters 35 E | 25:53 (29:14) | 29:32 (33:41) |
| lever-long-life | cutters live 30 min | 25:39 (27:35) | 29:23 (36:11) |
| lever-fast-research | research 6 E/s, 15 kg/s | 30:24 (35:10) | 31:19 (36:37) |
| lever-slow-research | research 2.5 E/s | 31:28 (38:12) | 36:26 (43:05) |
| lever-free-haulers | haulers draw nothing | 24:58 (28:18) | 29:19 (34:39) |
| lever-thirsty-haulers | haulers 0.2 E/s | 35:58 (48:30) | 40:40 (52:34) |
| lever-free-holds | cargo ships cost no energy | 24:56 (25:40) | 27:35 (30:36) |

What they say:

- The furnace is the master lever: 1.0 to 1.8 kg/s moves the recommended plan from 36 to 24
  minutes. It is where a meta upgrade ("a better furnace at the start") would bite hardest.
- Research at 4 E/s is near the best: faster starves the cutters, slower starves the tree.
- A bigger start barely matters: the furnace, not the seed, sets the pace.
- Haulers' power is a sharp lever both ways; at 0.2 E/s each the swarm slows badly and the
  hauler branch still doesn't pay (the fleet's size, not its draw per hauler, is the problem).

## Open questions for Benjamin

- **The hauler branch is a trap here.** If it should matter in the tutorial, the fleet has to
  be sized by load rather than by flocks (fewer drop-off points, haulers shared), or a hauler
  upgrade must do something the swarm otherwise lacks.
- **The tutorial asteroid is the fast one of the three.** Its 25:43 with the best plan is under
  30; the default weights take 32:29. To make the best plan take 30 on it, use
  lever-cold-furnace's direction at about 1.15 kg/s.
- **Core value.** The iron core (1.6 kt) is worth about 16 at 0.01 a tonne. The rungs' values
  are placeholders until the meta tree exists.
