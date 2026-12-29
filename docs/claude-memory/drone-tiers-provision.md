---
name: drone-tiers-provision
description: 28 Dec: tiers are Normal, Elite, Overclocked (OC, lottery only, erratic); some drone types are lottery-only; a base meta branch for carrying more home and starting with more material and energy
metadata:
  type: project
---

Benjamin, 28 Dec 2026: "I'd like to add more progression to the game in the form of additional drone types, including special ones that can only be procured through the lottery system. I'd suggest we even add a third tier to each drone that can only be procured through the lottery system." And: "there should be a branch at the base of the meta tree that lets you bring more material back as well as start with more material and energy upon entering orbit." Logistics drones are "boons" to the factory, which "will simply be a representation of the simulation".

**Why:** more progression through drone types; the lottery gets things that can't be bought.

**How to apply:**
- Tiers: Normal (meta unlock), Elite (meta, [[elite-variants]]), Overclocked / OC (lottery only). Benjamin, 28 Dec: "the verbage for higher tier units will be Normal, Elite, and Overclocked. OC Units behave erratically as you outlined." Each overclock keeps its own name (CREEP, THROAT ...); tree nodes are "OC <UNIT>". Never say "strain" (the old working name).
- **Not the cutter or the Accumulator** (Benjamin, 29 Dec: "there are no elite variants of cutters. also there are no variants of the accumulator."): both are one tier; GORGER and GLUTTON removed from code, meta tree and unit page.
- Lottery-only drone types sit beside the necromancer ([[necromancer-lottery]]).
- The base branch (proposed name PROVISION) gathers pulse lens, brood seed, arrival fleet and new carry-home and start-with nodes.
- Measured 28 Dec on tutorial 0: more opening stock alone didn't speed a run, so the branch needs sinks for it.
- The roster proposal and the critics' reviews are in docs/critiques/2026-12-28-unit-roster/.
- Related: [[hull-ladder]], [[lottery-spins]], [[upgrade-flow]].
- Approved 28 Dec: the FRACKER (was HARROW): burrows like a sapper, spreads tentacles across a field, climbs back out, fires them like the fissure charge ("the fuel air bomb we have implemented" = Charge::Fissure, src/units/fissure.rs), churning the ground round each tentacle. Tree nodes fracker / tentacles / elite-fracker / creep (OC FRACKER), state "approved". Other roster units still ideas.
- Approved 28 Dec: EXPRESS COURIERS, in place of THE LIFT: a courier stream sent from the mother swarm to where cutters wait longest for haulers, taking their loads up; evens haulage spikes, haulers stay the steady service. A real, costed unit, unlike the free visual couriers ([[courier-design]]). Tree nodes express / dispatch / elite-express / throat (OC EXPRESS COURIERS).
- Approved 28 Dec: the TILLER (new): roams the surface for hard exposed deposits, crunches them to loose rubble, sideways more than down, to an upgradeable depth; "the main scouring agent"; must "dig and toss material around like a creature instead of a precision instrument". Nodes tiller / claws / elite-tiller / rampage (OC TILLER). Asked whether it replaces WEDGEROOT.
- Approved 28 Dec: the TENDER, as proposed, "it has tiny repair drones that fix and refuel cutters with small lasers" (the drones picture a pooled rate; energy from the swarm store).
- Approved 28 Dec too: DOWSER (seismic strikes lift fog in a half circle, more each strike, and loosen a little), MAW (bulldozer scraping layers one way, any material), HELIOS FLOCK (was HELIOSTAT: supplementary solar energy, flying), lottery-only PHAGE (hive machine breeding far better cutters, digs out a circle, recalls, moves on), SHEPHERD (single use: lasers cut a sphere, tow beam home, credited 1 for 1), THE EATER OF WORLDS (was THE WORM: wormhole mouth, exit drops a mound). Still ideas: WEDGEROOT, BROOD SHIP, GATEMOUTH HOME, PROVISION nodes.
