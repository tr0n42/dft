---
name: upgrade-flow
description: "Game flow and the three upgrade kinds (run, meta, lottery); run tree = radial branches researched in parallel by priority share"
metadata:
  node_type: memory
  type: project
  originSessionId: 8c84ccf7-6877-402d-8e71-adfbed0290db
  modified: 2026-12-15T18:12:07.247Z
---

Benjamin, 15 Dec 2026, on game flow and upgrade trees:

- **An idler.** The player mostly watches. Active decisions are upgrade PRIORITY, not individual upgrades.
- **Run tree (reset every run).** A centre node with a dynamic number of branches in a circle (first run on a tiny asteroid: Cutter, Hauler, Swarm).
  - Each branch is a sequence of upgrades unlocked in order. Only the next upgrade's details are visible.
  - The hauler's first set is Thrusters and Hauling Capacity, leaves off the hauler node.
  - Every upgrade costs mass and energy.
  - All branches are researched at once. A priority pick gets the lion's share: picking Cutter of three gives Cutter 50% and the other two 25% each.
  - The number of priority picks is raised through the meta tree.
  - On an unlock, the units are upgraded and the next upgrade in the line begins.
  - Mostly numerical upgrades: capacity, unit caps, in-run optimisation.
  - Which upgrades the run tree contains (the rest hidden) is decided by the meta tree.
- **Meta tree (between runs).** It is more linear.
  - After finishing or leaving a body, the swarm returns to the main swarm, a mass of machines like the planets' mother swarms.
  - The gathered resources, including planet cores and special materials, are spent on the meta tree.
  - It is the feature unlocker and special-effects hub, e.g. unlock the Sapper, then the nuclear sapper.
- **Lottery (later).** Permanent stat bonuses and rare exotic tech that can change the course of the game, including permanent upgrades from the very start.

**Why:** these three kinds classify every upgrade: Run-based, Meta-based, Passive-Permanent-Special.

**How to apply:**
- Levers ([[flock-flow]], data/levers.toml) are what run-tree upgrades raise.
- Tag each lever or upgrade with its kind.
- Model research as parallel progress split by priority, not one-at-a-time purchases.
- The per-unit refits in place (15 Dec) are what happens "once an unlock occurs".
