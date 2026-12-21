---
name: swarm-motion-sentinels
description: "The swarm moves like the Matrix's sentinels: ropes, milling crowds, tendrils; no readable geometry, no teleports, same at every zoom; cheap particles"
metadata:
  type: feedback
---

Benjamin's reference for how the swarm's machines move (cutters, the mother swarm, anything that flocks) is the sentinels ("squids") of The Matrix: dense ropes whose bends the machines pour through one after another, each corkscrewing; crowds at rest milling on their own looping paths; tendrils trailing and reaching. He wants it "cheap but entertaining": a particle system driven by the simulation's numbers, not machines simulated one by one.

**Why:** 14 Dec 2026 he called the cutters' motion "a patchwork model that isn't smooth, with entire groups of cutters teleporting ... zooming in and out causing the cutters to re-initialize", asked for "a beautiful and terrifying fluid motion with mathematical elegance but biomechanical flair", then pointed at the sentinels. The same day he threw out, on sight: a ring of cutters shrinking into a hauler and bursting out of another; cutters flying up to the mother swarm to change flock ("seems wrong"); a three-lobed coil round the hauler ("too programmatic").

**How to apply:** any formation whose formula can be read off the screen (rings, lobes, lattices, even spacing) is a fault; order belongs to ropes in flight, not to a crowd at rest. Machines go where their work is by the way a watcher expects (along the ground). The camera must never change what machines do, and a change of zoom may change only how finely the same places are drawn. Measure with the motion audit (`sh tools/perf/flowaudit.sh`) before and after. Decoration-only drones are welcome in the mother swarm. Built as flock flow v2: see [[flock-flow]].
