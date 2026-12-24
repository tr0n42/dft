# Brief: tutorial 0, how the swarm builds and how the run ends

## Grade

Fiction (the swarm's economy and machines; docs/destructive-toybox.md has no row for economy).
The look is held to the game's art style.

## The subject and its stage

Built and filmed. Tutorial 0 is a 1 km asteroid (`tutorial-0-1km`), won by harvesting its iron
core. The spec is docs/design/tutorial-0.md; its exit is described at docs/design/tutorial-0.md:106.

What it is meant to do, in Benjamin's words:

- The exit, 22 Dec 2026 (quoted at src/units/exit.rs:1): "Once the core is harvested, all cutters
  return to the swarm, adding their mass to the mass total. haulers do the same. Once all ships
  are deconstructed and their materials and energy are added to the swarm, the swarm files out a
  lot like it came in, with the circle dissipating into a small arc that flies out of orbit and to
  the main swarm ... we will store the materials collected and add it to our total swarm mass in
  the meta game. energy is just lost, presumed consumed in the travel back."
- 23 Dec 2026, after watching it: "there are waaaaaay too many haulers built and a ton of cargo
  ships falling out of the sky. run it by the critics and figure out a more pleasing way to
  finish that tutorial and get the swarm director to comply."
- 23 Dec 2026: "Perhaps you should set aside all the current director code and determine the most
  efficient way to mine this tutorial core. ... Try a series of tests with various economy costs
  for each unit and director orders to find the sweet spot between a ridiculous number of drones
  running out of work and things being too expensive to produce en masse".

## The code

- The tutorial's economy: data/scenarios/tutorial-0.toml (over data/economy.toml).
- The director: src/swarm.rs `try_build` (~4035-4200: cutters are built for `last_room`, the room
  the flocks report, less resting cutters; `last_room` at src/swarm.rs:3787); src/units/fleet.rs
  `fleet_work` (haulers are called for drop-off points and built when no hauler will be free soon;
  idle haulers recycled after `fleet.idle_recycle_s`, 180 s in the tutorial).
- Cargo ships: src/units/cargo.rs (a new one when the holds pass `storage.build_at` = 0.8 full;
  tutorial `ship_kg` 60,000 t, `max_ships` 40); drawn and flown by game/src/storage.rs (header
  comment lines 1-26: each picks a cruising speed, slows and turns short of the swarm's ends,
  leans as it turns, "sits inside the swarm").
- The exit: src/units/exit.rs (Recall, then Breaking down at `scrap_s` = 6 s a ship, then
  Departure). The game draws a ship being broken down at game/src/storage.rs ~900-935 and barges
  at game/src/eships.rs ~1937.
- The sweep tool: src/bin/tutsweep.rs (uncommitted; it plays the tutorial headless under economy
  changes and director limits). New director limits for it, off by default:
  `fleet.max_haulers`, `fleet.room_share`, `fleet.max_cutters` (src/economy.rs FleetSpec).

## The evidence

All in docs/critiques/2026-12-23-tutorial-finish/evidence/.

### The film

Tutorial 0 played by the game itself on the frame-locked tape, default options, the arrival on
(the game's normal start), the camera on the whole asteroid. Time zero is the start of the game.
The run's own clock (bottom left of each frame) reads a little behind the tape's time because of
the arrival. Frames are 1280 x 720; the asteroid is about 1 km across.

- whole.png: 12 frames from 1.4 s to 1915 s (tape time; the run ends at 1915 s).
- end.png: 12 frames, 1700 s to 1915 s: the last of the mining, the core coming out (the yellow
  burst at 1817 s), "IRON CORE TAKEN" with "RECALL", then "BREAKDOWN" with "SHIPS LEFT 33" at
  1837 s, 19 at 1857 s, 0 at 1876 s, then "DEPARTURE".
- finish6.png: full frames at 1760, 1800, 1820, 1830, 1845, 1860 s.
- zoom3.png: one area enlarged 2x at 1838, 1846, 1852 s: two cargo ships being broken down.
- ships8.png: 8 frames from 1600 s to 1670 s, 10 s apart (cargo ships in flight mid-run).
- f1606.png: a full frame at 1606 s.
- A GIF of 1795-1880 s at 8x real speed: out/tut0-review/finish.gif (not in git, 8.8 MB).

In the frames: the grey speckled ring is the swarm in orbit; the dark grey blob inside it is
what is left of the asteroid; the long grey hulls with red-orange panels are cargo ships; the
bright glow behind is the Milky Way backdrop.

### Headless numbers (the same tutorial without the game, src/bin/economy.rs and tutsweep.rs)

Today's tutorial, default options: core harvested at 37:18 of run time (no arrival), the run
over at 39:02, 1.85 Mt brought home. Over the run: 15,752 cutters built (at most 8,749 alive at
once), 231 haulers built (at most 239 alive counting those being built), 180 haulers recycled
for idling, cargo ships at most 26.

The sweep: 65 runs, each one set of changes (sweep.csv; the sets in r1.txt-r4.txt). Columns:
core_min (run minutes to the core), cutters_built, cutters_peak, cutters_mean, out_share,
wait_share, dry_share (the shares of cutter-seconds spent out cutting, waiting at a drop-off
point with a load for a hauler, and in flocks with nothing left to cut; the rest is resting or
flying down), haulers_built, haulers_peak, haulers_idle_share (share of hauler-seconds idle at
the swarm), haulers_recycled, cargo_peak, brownout_s, haul_mt, eaten. Each set was run once; two
runs of the same set differ by about 2 minutes to the core.

A few rows, quoted from sweep.csv:

| set | core min | cutters built / peak | out / wait | haulers built / peak | cargo |
|---|---|---|---|---|---|
| baseline | 37.3 | 15,752 / 8,749 | 50% / 8% | 231 / 239 | 26 |
| maxhaul-8 (`fleet.max_haulers = 8`) | 51.3 | 42,131 / 41,205 | 10% / 66% | 29 / 37 | 17 |
| maxcut-2000 | 50.7 | 9,239 / 2,000 | 81% / 3% | 107 / 115 | 21 |
| cut-energy-x16 | 57.0 | 7,142 / 2,677 | 83% / 2% | 140 / 148 | 18 |
| growth-1.0002 (each cutter alive raises the next one's energy cost 0.02%) | 37.2 | 13,326 / 5,739 | 62% / 5% | 188 / 196 | 26 |
| cap3x-docks1 (hauler holds 3x, one drop-off point a flock) | 36.6 | 15,570 / 9,644 | 50% / 8% | 56 / 64 | 26 |
| cargo-x4 (cargo ship holds 4x) | 35.1 | 14,450 / 9,148 | 54% / 6% | 223 / 231 | 7 |
| c5-s15-g2 (hauler 5x hold, 1.5x speed, one point, cargo 4x, growth 1.0002) | 41.1 | 11,064 / 6,795 | 61% / 4% | 47 / 55 | 7 |
| c5-s15-max4000 (as above, no growth, at most 4,000 cutters) | 38.8 | 12,629 / 4,000 | 68% / 1% | 53 / 61 | 7 |
| c5-s15 (hauler 5x hold, 1.5x speed, one point, cargo 4x) | 35.9 | 10,493 / 9,487 | 50% / 3% | 54 / 62 | 7 |

The asteroid's iron core is 10,271 t; the whole body about 1.85 Mt as brought home.

## The scope

Up for review: how many cutters, haulers and cargo ships the tutorial builds and why; how the
cargo ships fly and where they sit; how the run ends (recall, breaking down, departure); which
economy and director numbers the tutorial should use. Not up for review: the run tree page, the
blasts, the asteroid's look.
