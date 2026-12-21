---
name: dev-planet
description: Dev planet (data/bodies/dev-planet.toml) must exercise every drone; any new drone gets its work added there
metadata:
  node_type: memory
  type: feedback
  originSessionId: ebfac6cb-75a0-4091-986e-490ec8b078be
  modified: 2026-11-13T20:51:27.302Z
---

Benjamin (13 Nov 2026): the "Dev planet" is a planet type that exercises every type of drone in the game. "Any other drones added should also have their abilities added to this Dev Planet." Animals there are placeholder life that panics, plentiful, so the abductor can be tested; no special development of them yet.

**Why:** one body to test the whole roster on, instead of hunting for a body that has each unit's work.
**How to apply:** when adding or reworking a drone, add what it needs to data/bodies/dev-planet.toml (and its header list), check `cargo run --release --bin unitcheck -- dev-planet` builds it, and keep the "dev planet" case in samecheck showing it at work. Placeholder animals live in src/fauna.rs. Related: [[perf-workflow]], [[fauna-plan]].
