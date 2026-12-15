Subject: machine levers, the hauler's three levers (cargo, flight speed, agility), and refits in place by couriers (built)

Stage: build. The game-flow critic's first review.

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device | ... the swarm's machines (cutters, haulers and every other bot: made-up machines mining real ground; 13 Dec)" (docs/destructive-toybox.md:44)

What it is meant to do (quoted, not summarised):
> "let's try this cycle. we need to decide what levers are possible for machine functions as understood by you. they need to be able to be added later as we develop upgrades but it also gives you a basis by which to develop an upgrade tree. instead of a return trip, have couriers descend, envelop a unit, and upgrade it in situ. Queue these upgrades to happen over time and within sim budget. flight speed and agility are the levers for the thrusters. We'll have to invent levers as we go."
(Benjamin, 15 Dec 2026)

Game flow the upgrades will live in: docs/design/upgrade-flow.md (Benjamin's words, 15 Dec 2026).

Code: commits eefd6d8 (simulation) and a47fff0 (game), diff `git diff 59ef50d..a47fff0`.
- The lever catalogue: data/levers.toml (every unit's levers: sim number, set, the part that shows it).
- Upgrades today: data/economy.toml `[[upgrade]]` (swarm-wide levels bought one at a time by the swarm's own buyer, `bot_buy` in src/swarm.rs), and the `[refit]` table.
- Haulers: src/units/hauler.rs (per-hauler tiers, capacity, speed and acceleration multipliers; `refit_work`; `hauler_flight_s`), src/units/fleet.rs.
- Other units with levers listed: sapper, tunneler, heat sink, forester, abductor (src/units/), cutters (`[cutter_levers]` in data/economy.toml, `CutterLevers` in src/economy.rs).
- Drawing: game/src/machines.rs (`hauler_vox` with tiers, `refit_cells`, `draw_courier`), game/src/drones.rs (haulers drawn at their tiers, couriers).

Evidence:
- out/gameflow-levers/tiers-and-refit.jpg: top two rows, one hauler design at tier 0, hold 1, hold 2, hold 4, speed 4, and hold 4 + speed 4 + agility 3 (0.12 m a pixel, face-on, flames lit). Bottom row: a refit from (hold 1, speed 1, agility 0) to (2, 2, 1), frames left to right: couriers coming down, building block by block, done (0.15 m a pixel).
- The machine viewer may be run as common.md describes.

Scope: how the levers and the refit can be leveraged as upgrades of each kind, ideas for the trees, hooks missing in the code, and the theme.
