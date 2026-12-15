Subject: machine levers, the hauler's unit sheet, and refits in place by couriers (design proposal)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device | fissure, acid; the swarm's machines (cutters, haulers and every other bot: made-up machines mining real ground; 13 Dec)" (docs/destructive-toybox.md:44)

What it is meant to do (quoted, not summarised):
> "let's try this cycle. we need to decide what levers are possible for machine functions as understood by you. they need to be able to be added later as we develop upgrades but it also gives you a basis by which to develop an upgrade tree. instead of a return trip, have couriers descend, envelop a unit, and upgrade it in situ. Queue these upgrades to happen over time and within sim budget. flight speed and agility are the levers for the thrusters. We'll have to invent levers as we go."
(Benjamin, 15 Dec 2026)

> The cycle it is part of: docs/design/unit-pipeline.md (Benjamin, 15 Dec 2026: "let's try this cycle").

Proposal: docs/critiques/2026-12-15-levers-refit/proposal.md

Code: none yet. The lever catalogue as data: data/levers.toml. The haulers today: src/units/hauler.rs (`Hauler`, `hauler_trip_s`), src/units/fleet.rs, data/economy.toml `[hauler]` and `[[upgrade]]` (swarm-wide levels; `Sim::up`, src/swarm.rs:1756; the purchases, src/swarm.rs:4495-4548). The hauler's drawing: game/src/machines.rs (`hauler_vox`, `hauler_design_vox`), game/src/drones.rs (haulers drawn, around line 1726). Couriers already drawn: game/src/storage.rs (couriers between refineries and storage) and game/src/drones.rs (couriers moving cutters between flocks).

Evidence:
- out/hauler-options/4/turns.png: the face-on hauler as it stands (four designs turned -45 to 45 degrees at 0.1 m a pixel; one through its 16 upright steps; all at 0.4 and 1.5 m a pixel). Black is space; brown bands are ground strips.
- docs/critiques/2026-12-15-voxel-haulers/: the previous round on the face-on hauler (the four reviews and the response).

Scope: the lever catalogue (which levers, their branches, what each changes, which part shows it), the hauler's three levers this round (cargo, flight speed, agility), and the refit: couriers descending, wrapping a unit and refitting it in place, queued within a budget, each unit carrying its own tiers.
