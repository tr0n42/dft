---
name: courier-lifecycle-rule
description: "Nothing comes from nowhere - every unit/courier/cutter spawns at a real launch point (a craft, or an opaque spot in the swarm) and despawns only at its landing point"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 86b726a6-c6e2-47db-b4eb-eaf234c2c8c1
  modified: 2026-12-21T16:41:31.309Z
---

Nothing in the game appears from nowhere or vanishes without a destination. Every courier, cutter, delivery or other moving thing spawns with a discrete launch point and a landing point, and its sprite is removed only when it lands. If something must spawn "out of thin air", it spawns from an otherwise opaque point in the swarm (its dense middle, hidden) or from another craft (a hatch, a valve, a bay). It needn't be flight-modelled or carry real cargo, but it must spawn and despawn reliably.

Benjamin, 21 Dec 2026: "every courier must have a discrete launch and landing point before you remove the sprite ... it's still an in game object and needs to spawn and despawn reliably"; then "the raw material delivery ships are just spawning out in space ... These need to come from somewhere" (fuel now comes from the nearest cargo ship, i.e. storage drone, carrying it; every swarm starts with one); then "cutters spawning from the swarm ... need to emanate from the swarm itself ... You should see a pattern here. nothing should come from nowhere and have no destination. If you need to spawn something out of thin air, make sure you do it from an otherwise opaque point in the swarm or some other craft."

**Why:** things worked out statelessly each frame, or launched from a computed point in empty space, blinked in and out, jumped lanes, switched ships, and popped up in the open; he saw it again and again on 21 Dec.

**How to apply:** for any new unit, courier, effect carrier or spawn, ask "where does it come from, where does it go?" before drawing it. Keep moving things in a game-side ledger (eships.rs `LEDGER`, energy_art `book_trips`, drones.rs `REFIT_BOOKS` are the pattern): fix source craft (by id/seed, not list index), route, launch time, duration and cargo at spawn; rate/count decisions only decide launches, never existing flights; identify sim items by their own start time, not list position; a sim item ending early must not delete its picture. Related: [[swarm-motion-sentinels]] (no teleports), [[offscreen-shortcuts]].
