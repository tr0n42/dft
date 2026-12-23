---
name: cell-density-meta
description: 23 Dec: cell density (fission, fusion, antimatter, singularity cells) is a meta upgrade, each tier permanent and a major, costly step
metadata:
  type: project
---

Benjamin, 23 Dec 2026 (meta-tree open question 5): "cell density is a meta upgrade. it permanently unlocks better energy tiers for every run after that. these are major upgrades and won't be easy to move to."

**Why:** energy tiers are a milestone in the swarm's growth, not a per-round purchase.

**How to apply:** four meta nodes in data/meta-tree.toml (cell-fission, cell-fusion, cell-antimatter, cell-singularity), at stages 3 to 6, each priced steeply. The in-run `cell density` [[upgrade]] in data/economy.toml leaves the run list once the Forge can sell it. COMPRESSION (the density multiplier) stays in-run, since he didn't say otherwise. Related: [[energy-creature]], [[forge-prices]].
