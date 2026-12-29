# The small start's base economy (29 Dec 2026)

Benjamin, 29 Dec 2026: "let's reassess the start of the game and establish a base economy. you
should be able to play through the first couple levels (all procgen) without any upgrades
whatsoever. Do a few runs across 100 or so bodies with only non-upgraded cutters going directly to
the swarm and let me know how much material you harvested, how much energy generated and
consumed, how many parts built, how many cutters built, and how long it took. Also alter these
beginning swarms to not engulf the entire body but to sit over the entry point and not grow much in
width. we'll star surrounding a body when haulers come into play."

## What was built

- **Cutters fly their own loads home** (`seed_swarm.cutters_home`, slot cutters): each trip starts
  in the mother swarm, cuts, and flies back up to it; the load is booked as a hauler's would be
  (`mother_unload`, shared with the express couriers). Worn-out cutters are recycled into the mother
  swarm.
- **No haulers before the hauler unlock** (`seed_swarm.haulers = false`): none built, none sent to
  a new flock, none paid for when a flock opens.
- **A narrow mother swarm** (`seed_swarm.mother_max_m`): it arrives 30 m long over the entry point
  (the highest ground) and grows to 40 m at most. Deliveries stop feeding its growth once it is that
  long.
- **The pebble rungs** (data/campaign.toml `[pebble]`, src/targets.rs `pebble`): rung 1 about 50 m
  across, rung 2 about 100 m, rung 3 about 150 m, each give or take 15%, the five kinds in turn,
  one core 1.5-3 m in radius (iron, nickel or copper by the kind's odds). Boulder and regolith
  floors are scaled down for bodies this small.
- **Their scenario** (data/scenarios/pebble.toml): 10 cutters and 5 t of seed material brought
  along, the swarm's own 30,000 E store; no cargo ship, no furnace, no energy storage ship, no
  research, no upgrades, every cutter lever at 1. The run ends when the core is harvested.
- **The study**: `cargo run --release --bin firstruns -- --levels 3 --per 34 --seeds 3` plays 306
  pebbles (102 a rung) in about a minute; one row a body in out/firstruns/runs.csv, the summary in
  out/firstruns/summary.txt.
- **In the game**: `small-start.bat` (`--pebble <rung>[:n]`). The camera frames a body smaller than
  its view whole, with its mother swarm; the game draws no stand-in cargo ship when the run has none;
  the swarm's band is sized to the body.

## Update, 29 Dec afternoon: floating rock collected

Benjamin: "the flock seems to be ignoring floating material even when cutters are idle." Three
causes, all fixed: rock adrift was handed only to flocks with a hauler's drop-off point (none on a
pebble); a flock with no ground left in reach stopped looking before it looked for rock adrift;
and anything over two loads was never taken (now carved a load at a time, `Bodies::grab_part`).
Rock drifting off faster than the cutters close on it is let go (on a comet pebble the first
cutters chased chunks flying away at 5 m/s and the swarm never grew). Rerun of the 306 pebbles:
every core still taken; median eaten 100 / 100 / 99.5% (was 93 / 93 / 92); delivered 4.7 / 18.8 /
42.1 kt (was 4.5 / 17.7 / 38.9); median time to the core 5:06 / 8:12 / 11:22 (was 5:06 / 8:00 /
10:58). The table below is the first run, before this.

## Results: 306 bodies, no upgrades (min / median / max)

| | Rung 1 (about 50 m) | Rung 2 (about 100 m) | Rung 3 (about 150 m) |
|---|---|---|---|
| Diameter | 42 / 50 / 56 m | 86 / 100 / 114 m | 128 / 148 / 172 m |
| Body mass (the game's 1 m slice) | 1.0 / 4.9 / 8.6 kt | 4.6 / 19.6 / 34.5 kt | 9.7 / 44.3 / 73.8 kt |
| Core taken | all 102 | all 102 | all 102 |
| Time to the core | 1:50 / 5:06 / 6:49 | 3:04 / 8:00 / 11:27 | 3:41 / 10:58 / 15:55 |
| Time to launch | 2:07 / 5:21 / 7:04 | 3:22 / 8:21 / 11:44 | 4:04 / 11:20 / 16:25 |
| Eaten by then | 47 / 93 / 100% | 56 / 93 / 100% | 49 / 92 / 100% |
| Harvested (cut from the body) | 0.9 / 4.7 / 7.1 kt | 3.7 / 18.3 / 29.8 kt | 7.9 / 40.2 / 59.8 kt |
| Delivered to the mother swarm | 0.9 / 4.5 / 7.1 kt | 3.6 / 17.7 / 29.7 kt | 7.4 / 38.9 / 58.2 kt |
| Burnt by cutters for flight | 42 / 163 / 271 t | 191 / 704 / 1,286 t | 383 / 1,671 / 2,654 t |
| Energy at the start (the store) | 30,000 E | 30,000 E | 30,000 E |
| Energy made (cutters burning cargo) | 503 / 1,950 / 3,246 E | 2,297 / 8,451 / 15,436 E | 4,600 / 20,055 / 31,843 E |
| ...all of it spent at once on their flight | same | same | same |
| Energy spent building cutters | 7,850 / 11,850 / 28,600 E | 18,150 / 24,300 / 29,950 E | 27,450 / 29,950 / 29,950 E |
| Energy left at departure (lost) | 1,400 / 18,250 / 22,150 E | 50 / 6,000 / 11,850 E | 50 / 50 / 2,550 E |
| Brownout | none | none | none |
| Parts made | 2,430 / 3,630 / 8,655 (16 / 24 / 58 t) | 5,520 / 7,365 / 9,060 (37 / 49 / 60 t) | 8,310 / 9,060 / 9,060 (55 / 60 / 60 t) |
| Cutters built | 167 / 247 / 582 | 373 / 496 / 611 | 559 / 612 / 617 |
| ...paid for | 157 / 237 / 572 | 363 / 486 / 599 | 549 / 599 / 599 |
| ...brought along / free (one a minute) | 10 / 0 | 10 / 0-2 | 10 / 0-8 |
| Cutters lost (all crushed) | 0 / 0 / 48 | 0 / 0 / 240 | 0 / 0 / 382 |
| Haulers built | 0 | 0 | 0 |
| Mother swarm | 40 m, 12-22% of the way round | 40 m, 9-21% | 40 m, 8-23% |

By kind (median time to the core, rung 1 / 2 / 3): carbon-rich 5:06 / 6:42 / 9:32; comet 2:38 /
3:46 / 5:19 (the core reached with only about 75% eaten); metal-rich 5:24 / 9:06 / 12:43; rubble
5:17 / 8:19 / 11:33; stony 5:22 / 8:58 / 12:23.

## What the numbers say

- **Every pebble is finishable with no upgrades**, the 150 m rung included (16 minutes at worst).
- **Energy is the only scarce thing.** Nothing on these bodies makes energy (no Accumulator, no
  furnace; Benjamin, 15 Dec: "the swarm only consumes energy"). The cutters burning their cargo for
  flight is a wash, made and spent at once. So the 30,000 E store is spent on cutters at 50 E each:
  at most 600 paid cutters. Rung 1 uses 40% of it, rung 2 81%, rung 3 all of it (the median rung-3
  run ends with 50 E). A rung 4 on these rules would run on the free cutter a minute once the store
  is gone: power, or a bigger store, is the natural next unlock after haulers.
- **Material is plentiful.** A rung-1 run brings home about 4.5 kt and spends 24 t of it on parts
  (half a percent); the rest goes home. Pebble prices for the first meta unlocks can be set from
  these hauls (about 4.5 kt, 18 kt and 39 kt).
- **Flight costs about 3.5% of what is cut** on every rung (the cutters' upkeep, burnt from their
  loads).
- **Comet pebbles crush cutters**: their loose ice and dust collapse onto the faces (up to 382 of 612
  on one body). The ground physics is doing this, not the small start. Comets are also the fastest
  rung by rung (light ices).
- **Parts**: a cutter is 15 parts, 100 kg; parts are made from the seed material first, then from
  what comes home.

## Found, not fixed

- **The mother swarm at pebble scale reads as a loose grey cloud** over the entry point, not a solid
  swarm: its band and members were drawn for kilometre bodies. Its look on a pebble is a question
  for the art director (the small-start review already asked about "a swarm bigger than its meal").
- **Test windows only**: an off-screen test window starts small, so its fit-to-body zoom is too wide
  (0.43 m a pixel instead of 0.08). Not seen in a normal window.
- **Loose fragments drift off** once the pebble is mostly eaten (seen in the film at 3:41). Whether
  they are collected or lost is not yet checked.
