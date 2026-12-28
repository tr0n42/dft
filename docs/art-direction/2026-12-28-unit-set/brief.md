Subject: the whole unit set, and the look of its three tiers (design stage)

How real it is: invented device (docs/destructive-toybox.md, "How real each kind is": "A made-up machine doing real
things (real chemistry, real ground) ... the swarm's machines (cutters, haulers and every other bot: made-up machines
mining real ground; 13 Dec)").

What it is meant to do (quoted, not summarised):

The three tiers, every unit:
> "the verbage for higher tier units will be Normal, Elite, and Overclocked. OC Units behave erratically as you
> outlined."
(Benjamin, 28 Dec 2026.) Elite, Benjamin 23 Dec: "Each special unit will get an elite variant that mitigates its
weaknesses and makes it more efficient, all through the meta tree." Overclocked, the rules written with the critics
(docs/design/unit-roster.md, "Three tiers for every drone"): only the lottery gives it; it can come up only once that
unit's elite is owned; a new trick, not a bigger number; barely tamed like the exotic devices: within a minute of
watching, it visibly harms ground or craft near it, never the core.

The units, in the order they unlock (docs/design/unit-roster.md, "Where they unlock"). Built in the game today: cutter,
hauler, sapper, Accumulator, tunneler, heat sink, forester, abductor, couriers. Not built yet: the rest.

> Tiller: "Works its way along the surface, preferring harder ground, crunching up the nearby material into easily
> collectible loose rock for collectors to quickly grab. It works more laterally than deep but tries to stick to
> deposits of harder material exposed to the surface. it reaches an upgradeable number of meters under the surface and
> becomes the main scouring agent. I prefer it actually dig and toss material around like a creature instead of a
> precision instrument."

> Fracker: "It works a lot like the fuel air bomb we have implemented. It buried itself much like the sapper, extends
> its tentacles acorss a field, then emerges back to the surface, detonating the tentacles to create an explosion that
> churns the ground up around the tentacles." (The weapon meant is the fissure charge, src/units/fissure.rs.)

> Express Couriers: "Cover areas of high traffic where Haulers are struggling to keep up with demand. A stream of
> couriers that visit waiting batches of cutters, grabs material, and heads up. It's purpose is to help even our
> demand spikes for haulage."

> Dowser: "It applies seismic surveying equipment to reveal more and more of the fog of war in a semicircular pattern,
> revealing a bit more every time it strikes. Those strikes also loosen grouns nearby kind of like the Tiller does but
> less effective."

> Tender: "Almost exaclty as described. it has tiny repair drones that fix and refuel cutters with small lasers." (As
> described: "A field nurse that drains a flock's pooled wear and heat", for dangerous bodies.)

> Siphon (Benjamin 23 Dec, docs/design/meta-tree.md:117): "drinks liquids and gas (seas, air, a liquid outer core)".

> Helios Flock: "A supplementary energy generation unit useful on planets with high solar energy, flying around and
> generating passive energy for the swarm."

> Maw: "WOrks like a tiller but much larger. It's closer to a bulldozer that uses it's incredible power to scrape up
> layers of material in a single direction and is irrespective of any specific material."

Lottery only (no tiers):
> Necromancer (23 Dec): "it's a super fast ship that just goes around resurrecting rapidly as long as there's energy to
> do so."

> Phage: "a localized flock that is driven by a large machine that generates specialized cutters that are far more
> effective than existing cutters, digging out a radius of material, recalling said drones, then moving on to another
> spot."

> Shepherd: "a single use unit that flies down from the swarm, uses specialty lasers to cut a solid sphere of material
> out of the ground, then attaches a towing beam to it and flies directly back to the master swarm, cashing in the
> material 1 for 1 back home."

> The Eater of Worlds: "a giant worm, working its way through the earth with a wormhole entrance at its mouth. That
> then sucks up material and then spits it back out at a wormhole exit for cutters to pick up easily, falling out of
> the wormhole exit and creating a mound of material."

Each unit's elite and overclock as proposed: docs/design/unit-roster.md (unit sections and "Overclocks for the units
already planned").

What it will be shown on: a review page of the whole set, each unit at work in clips filmed from the game in its
three tiers, then built into the game.

Code: none yet for the new units. The built units are drawn in game/src (drones.rs, machines.rs, units.rs and the parts
library game/src/parts.rs); the standing rules are docs/art-style.md and docs/art-direction/style-choices.md.

Evidence: none yet (design stage).

Scope: the look of each unbuilt unit, the look that tells Normal, Elite and Overclocked apart on any unit (built ones
included), and what the player sees each one do.
