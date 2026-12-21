---
name: energy-creature
description: "20 Dec: energy storage is ships cruising above the swarm (the creature/colony idea dropped); five cell kinds, fluid layers, insect looks"
metadata:
  node_type: memory
  type: project
  originSessionId: 6686f152-a5d8-448e-84d4-4bd6a7551e0e
  modified: 2026-12-21T02:39:20.860Z
---

Energy storage is shown as procedurally grown storage ships that cruise above the swarm (Benjamin, 20 Dec 2026: "I'm not sure about the colony concept. let's go back to energy storage ships"). This replaced the floating energy creature, the Siphonophore and the Colony, which were picked and built earlier the same day.

- There are five cell kinds, each 2x the last: combustible, fission, fusion, antimatter, singularity jet. Each kind is unlocked in turn, and the multiplier can be upgraded.
- The energy is suspended in a sloshing fluid, the kinds layered by density like oil and water. The fluid only needs to look right, not be exact.
- The ships have insect looks drawn from real beetles and other insects.
- Couriers fly to and from the ships.

**Why:** power is one delta and one store. Ships, cells and couriers are only its picture. There will be many Accumulators later.

**How to apply:** don't track individual cells. Store changes go through src/cells.rs, and the drawing through game/src/eships.rs. See [[no-crew-features]] (no cabins or bridges on these machines either).
