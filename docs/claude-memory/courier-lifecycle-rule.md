---
name: courier-lifecycle-rule
description: "Every courier is an in-game object - fixed launch and landing point at spawn, sprite removed only on landing; never recomputed or culled away mid-flight"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 86b726a6-c6e2-47db-b4eb-eaf234c2c8c1
  modified: 2026-12-21T16:31:58.630Z
---

Every courier (storage ships', Accumulator's, hauler refit, cutter courier groups, storage couriers, any future one) spawns with a discrete launch point and landing point, and its sprite is removed only when it lands. It needn't be flight-modelled or carry real cargo, but it must spawn and despawn reliably. Benjamin, 21 Dec 2026: "making a rule that every courier must be have a discrete launch and landing point before you remove the sprite ... it's still an in game object and needs to spawn and despawn reliably."

**Why:** couriers worked out statelessly each frame (from today's rate, a list index, the sim's trip list, the nearest ship) blinked in and out, jumped lanes and switched ships mid-flight; he saw it repeatedly on 21 Dec.

**How to apply:** keep couriers in a game-side ledger (eships.rs `LEDGER` is the pattern): fix ship (by seed, not list index), route, launch time, duration and cargo at spawn; count/rate decisions only decide launches, never existing flights; identify sim trips by their own start time, not their place in a list; a sim trip ending early must not delete its picture. Related: [[swarm-motion-sentinels]] (no teleports), [[offscreen-shortcuts]].
