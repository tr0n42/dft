# Proposal: the energy economy's bones (deltas and a reserve pool)

Benjamin, 15 Dec 2026 (his words):

> "Energy is not a cumulative economy like mass is. It's an economy of deltas with a usable reserve pool. If you review the old game "Total Annihilation" and later "Supreme Commander", it's energy is defined as a positive or negative delta with an expandable reserve pool. As long as you produce more energy than you consume, you are good. You can produce whatever you want. However, if enough damage is done to your energy production, you go into the negative and everything you produce starts eating the energy debt from your reserve pool. I want energy to work like that, with producers and consumers. We don't have the units for that implemented but I want the bones to be there. We generate energy from specific units both in the swarm and on the ground (heatsink, and more to come). This production is offset by drone creation, parts creation, maintenance, research, and other end-of-run mechanics I'll define later. For now though, we should implement the bones of the delta-based energy system and begin the game flow critic thinking about how we can integrate this into upgrades and the game at large."

## Today (src/swarm.rs, data/economy.toml)

- **The stock.** `Sim::energy` is a stock with no cap. It starts at `seed_swarm.start_energy`, or `production.start_energy` with a factory.
- **Income:**
  - `base_power` 2 E/s, always;
  - processing, at 12 E for every tonne delivered (swarm.rs:4462, hauler.rs:551, far.rs:715; `processing yield` upgrade).
- **Spending:**
  - lump sums when a unit is bought or built: cutter 50, hauler 1,000, heat sink 2,000, tunneler 20,000;
  - refits;
  - the fuser (spare energy only);
  - `upkeep()` per second for packet cutters, scouts, refiners and tunnelers.
- **Running dry.** At 0 the stock is clamped and a `brownout` counted. Builders check "energy − cost > 5 × upkeep" before a lump, and otherwise wait.
- **The heat sink** has `power_per_tonne = 0` ("no power beamed yet: the economy is undecided").

## The bones (this change)

1. **One grid (src/energy.rs).**
   - Producers are named sources: mother swarm (base), processing, heat sink, and slots for more.
   - Consumers are named uses: upkeep, cutters, haulers, parts, refits, ground units, fuser, research (empty), and other.
   - Every energy change in the simulation goes through `produce(source, E)` or `consume(use, E)`, so the books show who makes and who spends.
2. **Deltas, per second.**
   - Each second the grid publishes production and consumption, in E/s, per source and per use, and their difference (the delta).
   - The HUD shows the delta and the reserve: "+120 E/s · 34,000 / 50,000".
3. **A reserve pool with a cap.**
   - The stock becomes the reserve, capped at `[energy] reserve_e` (start 50,000).
   - Production over a full reserve is wasted and counted as wasted.
   - The cap is a lever (swarm: reserve), so it can be expanded.
   - The dev mode that never runs short (benchmarks: 10¹² E) is exempt.
4. **Debt eats the reserve, then everything slows.**
   - While the delta is negative the reserve drains.
   - Once it is empty, supply covers only part of the demand. That share, `stall` (0 to 1), is the simulation's own number, worked out each second from what was asked and what was there.
   - Builders work at `stall` speed: the factory's bays and its fabricator. Lump purchases still wait for their price, as today.
5. **The first ground producer: the heat sink.**
   - It makes `power_per_tonne` E for each tonne of magma it freezes. It takes heat out of the ground, and the swarm keeps it.
   - The start is 2 E/t: about 220 E/s while freezing, against the mother swarm's 2 E/s and processing's 12 E per tonne delivered.
6. **Saved and hashed.** The grid's numbers are saved and mixed into the state hash (sim save 24).

## Not in this change (next)

- Builds that draw energy over their build time, as in Total Annihilation, instead of a lump at the start.
- More producers: reactors, the mother swarm's own collectors, special units.
- Research as a consumer (the run tree's research by priority, docs/design/upgrade-flow.md).
- Energy reduction as a working lever for every unit (data/levers.toml, `energy`, planned).
- What ground damage to producers does.
