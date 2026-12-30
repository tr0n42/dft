---
name: economy-ladder
description: "30 Dec — every hull buildable + upgradable in sims (data/hulls sheets), full meta-climb economy test (bin ladder) before life on planets; no lottery, no director weapons in it"
metadata:
  node_type: memory
  type: project
  originSessionId: 86b726a6-c6e2-47db-b4eb-eaf234c2c8c1
  modified: 2026-12-30T15:02:38.998Z
---

Benjamin, 30 Dec 2026: "configure all units as you see fit. make them all usable in your sims and allow a full set of upgrades to be applied to each. I'd like a full economy test as we work up the meta tree to find where our roadblocks occur before we implement life on planets, the biggest features and biggest part of the endgame sequence."

Rulings in the same message:
- "Do not apply any weapons sandbox attacks that the director can fire" — kinetic/ion/salvo stay out of every automatic path; "better ways of removing life from planets" is the end-game push.
- "The lottery function should not be tested now because that's what adds flavor to runs and nothing should directly depend on it" — Overclocked tiers and lottery units (phage, shepherd, eater, necromancer) never in the economy test; no progression may require a lottery win.

Built: data/hulls/<kind>.toml sheets (build cost, keep, research lines, [[meta]] unlocks/elite/boosts), src/units/hulls.rs (the swarm builds unlocked hulls in-run), `hullrun` (one run, --compare), `ladder` (whole playthrough from the 50 m pebble, buying meta in order). Early order per his 29 Dec plan: cutter upgrades (1 core) > Stellar Forge (2 cores) > storage ship > haulers > hull ladder.

**Why:** find economy roadblocks before life, the endgame and the big features.
**How to apply:** tune through the sheets and rerun `ladder`; report each roadblock with numbers. Related: [[small-start-remote-sites]], [[hull-ladder]], [[upgrade-flow]], [[elite-variants]], [[lottery-spins]].
