# The 100-hour playthrough: progress

Benjamin's brief (31 Dec 2026) and rulings: the claude-memory note `playthrough-100h.md`.
The plan: a 100-hour bare-rock playthrough, tuned by simulation, with plug-in AI players.
This file is the status: what's done, what's running, what's next. Read it first after a break.

## Done
- 31 Dec: rulings recorded; yesterday's commits pushed.
- 31 Dec: a small furnace from the first pebble (6 kg/s). Pebbles 2-6 now research 1-2 levels
  each (they researched 0 before). STORAGE SHIP 1.5 kt.
- 31 Dec: the ladder logs energy by source and use, and `--trace` writes minute-by-minute samples
  (out/<dir>/trace.csv) for fitting the fast model.

- 31 Dec: a hauler lifts early when the swarm has nothing to build from (hauler.hungry_kg): after
  HAULERS every run had lost about 10 minutes at its start (seed-3 run 9: core 19:28, was 27:24).
- 31 Dec: the fast model (src/progression/, data/progression.toml, bin playthrough). A 100-hour
  playthrough in about a second; fitted to the full simulation's ladder (rms ~35-45%).
  Five players (hands-off, casual, engaged, optimizer, cruise) built from AI modules.

## Running
- Calibration playthroughs with the hauler fix, seeds 1-3 (out/cal-1..3), a few hours each.

## The curve so far (stage prices x2, 3 seeds each)
- With the reset at 60 h: optimizer 105-124 h, cruise 113-127, engaged 127-142, hands-off ~195,
  casual not won in 300 h.
- Never resetting: engaged 153-162 h, optimizer 73-122, cruise 128-135.

## Lessons from tuning (31 Dec)
- Bodies are 2D slices: a body's mass goes with r^2. A 64,000 km world is 2.2e19 kg.
- Once growth is exponential (THE HERD), a body's size barely matters, and every gain in growth
  rate multiplies the frontier enormously. The late game must be bound by reach (how far into a
  body the swarm works), where the needed capability grows with the radius, a smooth power law.
- So the late meta tree's effects are budgeted: about x135 in mining x depth x density from stage
  3 to stage 8, with the run tree, capstones, lottery and galaxy bonus making up the rest.
- New nodes are priced by stage (a typical body's mass there), so prices stay on the curve.
  Levelled nodes run on for ever, each level dearer, so the tree never runs dry.
- Remote sites bring a share of the main run's haul (they had brought 10x it).

## Next
1. Narrow the spread between players: bold bodies harder ("associated difficulty"), the pickers'
   limits; make the reset clearly pay (galaxy bonus vs playing on).
2. Tune prices toward a reset at ~60 h and a win at ~100 h; check against the calibration runs.
3. Content: bigger body classes, meta branches with capstones, power past fire, the lottery
   placeholder, the galaxy reset.
4. Price sweeps toward a reset at about 60 h and the win at about 100 h.
5. The game: AI panel, cruise mode, statistics page.

## Findings worth knowing
- The cutters pay their running costs from their own cargo. The swarm's store goes on building
  cutters, hulls and research. So a run's growth is bound by energy for building, not upkeep.
