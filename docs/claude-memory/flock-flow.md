---
name: flock-flow
description: "Statistical cutters (slots) with flock flow are the game's default since 14 Dec 2026; cutter upgrades go through CutterLevers; looks come later"
metadata:
  type: project
---

The statistical cutters ("slots") are the game's cutters since 14 Dec 2026 (Benjamin: "integrate the stats based cutter model as the default. we'll make it prettier later"): data/economy.toml `units.slot_cutters = true`; `run-game.bat` runs them, `DFT_SLOT_CUTTERS=0 (its launcher removed 21 Dec)` / `DFT_SLOT_CUTTERS=0` the old flown ones; tests written on flown cutters load `Economy::load_flown`. Their motion is flock flow v2 (src/eikonal.rs, src/flock_flow.rs, game/src/flockflow.rs; docs/critiques/2026-12-14-flock-flow-v2/); HANDOFF.md has the section "Flock flow v2".

Cutter upgrades go through one set of levers (economy.rs `CutterLevers`: speed, cut_speed, cargo, health, lifespan, reach, thrift, cost; economy.toml `[cutter_levers]`, live `cutter_*` in data/tune.toml). Benjamin, same day: "a set of levers is available for cutters as they will be upgraded consistently as we perform each run".

**Why:** see [[swarm-motion-sentinels]]. The flown cutters could not be made smooth: the simulation changed what they did when the camera came near.

**How to apply:** new cutter abilities or upgrades get a lever there, not a number of their own. He said prettiness comes later: don't polish the cutters' look unasked. Check HANDOFF's list of what is owed before picking up. Film with [[tape-time-controls]].
