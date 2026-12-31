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

## Running
- Calibration playthroughs, seeds 2 and 3 (out/cal-2, out/cal-3), about 3 hours each.

## Next
1. The fast run model (src/macro_run.rs): run time from body size and the swarm's stats, fitted to
   the traces; it has to reach bodies far past what the full simulation can play.
2. The playthrough simulator with per-playthrough statistics and the AI modules.
3. Content: bigger body classes, meta branches with capstones, power past fire, the lottery
   placeholder, the galaxy reset.
4. Price sweeps toward a reset at about 60 h and the win at about 100 h.
5. The game: AI panel, cruise mode, statistics page.

## Findings worth knowing
- The cutters pay their running costs from their own cargo. The swarm's store goes on building
  cutters, hulls and research. So a run's growth is bound by energy for building, not upkeep.
