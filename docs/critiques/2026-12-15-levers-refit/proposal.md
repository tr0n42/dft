# Machine levers and in-place refits (design proposal, 15 Dec 2026)

## What Benjamin asked

> "let's try this cycle. we need to decide what levers are possible for
> machine functions as understood by you. they need to be able to be added
> later as we develop upgrades but it also gives you a basis by which to
> develop an upgrade tree. instead of a return trip, have couriers descend,
> envelop a unit, and upgrade it in situ. Queue these upgrades to happen over
> time and within sim budget. flight speed and agility are the levers for the
> thrusters. We'll have to invent levers as we go."
> (Benjamin, 15 Dec 2026; the cycle: docs/design/unit-pipeline.md)

## 1. The lever catalogue

data/levers.toml: one row a lever, for every unit: what it changes, the
economy number it multiplies, whether the simulation reads it per unit yet,
which part of the model shows it and how, its multiplier a tier and how far
it goes. Each sits in a branch (logistics, propulsion, extraction, reach,
endurance, thermal) as the basis of an upgrade tree. New levers are new rows.

## 2. The hauler's unit sheet (the pilot)

data/units/hauler.toml (stage 0 of the cycle): the hauler's levers this round
are **cargo** (the hold), **flight speed** and **agility** (the thrusters):

- **Cargo**: capacity_kg x 1.5 a tier, up to 4. The hold shows one cell per
  150 t, so a bigger hold has more cells and a bay more a tier.
- **Flight speed**: hauler.speed x 1.25 a tier, up to 4. The vents get
  bigger, then more of them; flames longer.
- **Agility**: new. Each trip is spent partly speeding up, turning and
  slowing down: agility cuts that share (x 1.3 a tier, up to 3), so trips
  are shorter; shown as steering vanes on the flanks, more and longer each
  tier.

## 3. Refits in place

- **Unlocks.** When a lever's tier is unlocked (an upgrade bought), every unit
  of that kind is behind it and joins the **refit queue**.
- **The queue and its budget.** At most `refit.at_once` refits run at a time,
  swarm-wide (4 to start); each takes `refit.secs` (20 s) once the couriers
  arrive; a hauler is refitted only while it works at its drop-off point
  (hovering, loading), never in flight; first come first served.
- **What happens.** A group of couriers (8) peels off the mother swarm,
  streams down to the hauler, swarms round it until it is wrapped (it keeps
  loading inside), works over it with glints of the swarm's light, and
  streams back up. The model changes to the new one while it is wrapped.
- **When it counts.** Each hauler carries its own tiers; its capacity, speed
  and agility are its own and change when its refit ends. A hauler not yet
  refitted works at its old tiers.
- **The model.** Each tier combination in use is its own design, cooked on a
  worker thread when first needed (about 20 ms for a set of twelve), the old
  ones kept while any hauler still uses them.
- **Saves** keep each hauler's tiers and the queue.

## 4. The workbench

The previewer gets a slider for each of the hauler's levers, to see every
tier of the hold, vents and vanes before an upgrade exists, and a refit scene:
couriers coming down, wrapping a hauler, the model changing.
