---
name: hull-ladder
description: 23 Dec: a linear HULLS branch gates content by hull; 28 Dec: hauler (first unlock, Benjamin 28 Dec) > tiller > sapper > fracker > express couriers > accumulator > tunneler > dowser > heat sink > tender > siphon > helios flock > forester > abductor > maw
metadata:
  type: project
---

Benjamin, 23 Dec 2026 (meta-tree open question 4): the meta tree has "a rather linear branch ... for new hull types. this allows us to gate content based on the unique functionality of each hull." The order, each "a tier of planet clearing ability":

1. Sapper: speeds up gathering in general.
2. Accumulator: solves the early energy crisis as the swarm expands.
3. Tunneler: makes digging efficient, gets through harder material.
4. Heat sink: for the magma layer.
5. Siphon: drinks seas, air and liquid cores. Added the same day: "after the heat sink but before the walkers."
6. Forester: for planets with plant life in mass.
7. Abductor: when life fights back with defences or runs away.

**Why:** each hull opens a class of bodies, so the hull line is the spine of progress.

**How to apply:** branch HULLS in data/meta-tree.toml (game/src/ideas.rs knows it). Body offers and difficulty should key off the hull tier the swarm has reached. A new hull type slots into this line at the wall it answers. Each hull's elite variant ([[elite-variants]]) and its run branches hang under it. Related: [[ground-units]].

28 Dec: Benjamin asked to "place these units where you'd unlock them in the meta tree with all the other units". His seven kept in order, the approved units slotted at their walls: tiller > sapper > fracker > express couriers > accumulator > tunneler > dowser > heat sink > tender > siphon > helios flock > forester > abductor > maw. Reasons per unit: docs/design/unit-roster.md "Where they unlock". Lottery-only units gated on a hull: phage after fracker, shepherd after express, eater of worlds after tunneler.

28 Dec (later), with the small start: "Head of the hull line" for haulers. Haulers are no longer a starting unit: the first run is cutters only, and HAULERS is hull 1 of 15. See [[small-start-remote-sites]].
