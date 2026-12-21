## Game-flow critic: energy storage ships, five cell kinds, insect cosmetics

**Leverage:** rich. It adds volume, density, a multiplier that compounds per kind, a growth trigger, a cost per segment and ship records, and nearly every one of them is a number in data/economy.toml. Two hooks are wired wrong or not at all.

**Theme:** It fits. The ships are the swarm's stomach, swelling with what it has eaten. The planet's matter turns into ever denser fluid, and spending skims the light cells first, so the oldest and most violent energy settles at the bottom (src/cells.rs:120-131). Nothing here speaks to **silence** yet. The ships glow brighter the higher the kind, which in a dark forest is a signal.

### Levers found
1. **Tank volume per ship** (in-run; Swarm > Grid > Gestation): `segs = [4, 9]` and `new_segs = 2` (data/economy.toml, [energy]). A tier raises the range: [4,9], then [6,12], then [8,16]. You see longer beetles, so growth shows on screen.
2. **Fleet cap** (in-run; Swarm > Grid > Capacitors): `max_ships = 48`. Benjamin wants the cap upgradeable (taste file, 20 Dec). It is still counted in ships. Each tier adds about 50%.
3. **Segment cost** (in-run; Grid > Lean Tanks; this is "fewer parts" for this ship): `seg_mass = 80000`, which works out to 16 kg a combustible E. Tiers: 80, 60, 45, 30 t. You see thinner plates and fewer cosmetic parts.
4. **Growth trigger** (in-run; Grid > Gestation): `build_when_full_s = 30`, tiers 30, 20, 10, then 0. Ships bud faster.
5. **Cell kind** (meta; see hook 1): "cell density", levels 0-4 (economy.toml). Each level unlocks the next fluid layer, the most visible progression in the feature.
6. **Density multiplier** (in-run; Accumulator > Containment): effect 1.125 a level on `density_mult = 2.0`. It compounds as mult^k (cells.rs:85), so at kind 4 the levels give ×16, ×25.6 and ×41. It is worth nothing until deeper kinds are unlocked, which makes a real ordering choice.
7. **Arrival fleet** (meta): `start_ships`, `start_segs`, `start_fill`. More and fuller ships arrive at landfall.
8. **Durability and energy reduction** (the shared levers, taste file, 15 Dec): absent. Ships have no health and no leak, so neither lever has anything to act on.

### Wouldn't it be cool if...
- **In-run: "Settling."** Old light cells are slowly re-packed into the best kind at a rate (E/s, upgradeable). You would watch the top layer thin and the bottom layers thicken, and the cap would rise with no new hull. Today, unlocking fission while the store is full of combustible adds no room at all, because the cap is what is held plus the room left (cells.rs:95-97). Settling makes the unlock land at once. It builds on `settle()`.
- **In-run: "Ballast" pick.** While Grid is the priority pick, new segments get cheaper but cutters lose share: growing storage now against growing the swarm.
- **Meta: one cell kind per Accumulator device.** Unlocking the fission device unlocks fission cells, and so on, so the two ladders climb together, as Benjamin asked on 20 Dec ("following each tech level of the accumulator").
- **Meta: kits as trophies.** Each kind of world consumed unlocks an insect kit, so the fleet over the swarm becomes a record of what has been eaten. It replaces the `ship_kit` slider.
- **Lottery, small:** +10% `seg_e`, or +1 segment on every ship at arrival.
- **Lottery, new behaviour: "Gravid fleet."** A ship that is full and at its most segments buds a 2-segment daughter for free every N minutes. Storage replicates.
- **Lottery, new behaviour: "Lightless keel."** Singularity fluid emits nothing, and ships holding mostly singularity go dark. This is the first silence lever, ready for when light becomes a signal.
- **Lottery, game changer: "Collapse."** At a run's end, every ship holding singularity fluid sinks into the core as a seed singularity. The world is eaten from inside, and its whole mass comes home as next run's starting fleet, packed as the densest kind.

### Hooks missing now
1. [major] **The cell kind is a bought number, not tied to the Accumulator's devices.** `cell_level()` reads only the "cell density" upgrade (src/swarm.rs, `cell_level`), and devices are chosen per drop (`drop_accumulator(.., tier)`, src/units/accumulator.rs:761), so nothing connects the two. A swarm with only a furnace can pack singularity cells. Two missing pieces would let the meta tree link them: a record in the sim of which devices are unlocked, and a `requires` field on `[[upgrade]]` (economy.rs:477-490 has `max_level` but nothing like it). The same gap shows today. "density multiplier" (450M) is cheaper than "cell density" (500M), so `bot_buy` takes the cheapest first (swarm.rs:4647) and buys a multiplier that does nothing at kind 0 (cells.rs:85: mult^0 = 1).
2. [minor] **Charge is one pool, not per ship.** `held` is global (cells.rs:50) and `layers()` is global, so every ship draws the same bands. A lost ship can't take its charge with it, durability has nothing to protect, and "Gravid fleet" or "Collapse" can't pick a ship. Keeping `held` per ship, with the totals summed, is still cheap while the save is version 31. This is not logistics, so it stays inside the 20 Dec ruling that power is a delta and a store.
3. [minor] **The growth trigger is still hard-coded:** the store must be full and an Accumulator held back (accumulator.rs, `energy_ships_work`). At 600 s the store sat at 30 of 50k with no growth (game-wide-4mpp-t600.jpg, HUD). The trigger is already on record ("Storage from need"); it is still open.
4. [minor] **Ship designs repeat every run.** `seed_for(n)` doesn't mix in a run seed (cells.rs:60), so every run flies the same fleet. Kit choice lives in a screen slider (game/src/eships.rs:149-158) rather than the sim or meta state, so nothing can unlock it.
5. [minor] **The cap is counted in ships** (`max_ships`), and the segment range is data but no upgrade raises it. This is on record already.

### Combos and trade-offs
- Density and volume are the same cap reached two ways. Density is cheap per E but comes in late and steep; segments cost mass now. Picking Grid starves Cutter while the cap is the bottleneck. Picking Accumulator > Containment pays only after the kinds are unlocked.
- Throat (burn rate, on record) with no room is wasted, because burning stops at the cap. Throat, Gestation and Settling form a chain, so the in-run order matters.
- Density lowers hull mass per E, so it competes with Lean Tanks for the same benefit. Keep both, but ladder them so neither is clearly the better pick.
- "Spend the lightest first" plus Settling: a run that runs a deficit (the store draining) keeps its dense fluid longest, which suits Hunger and Triage (both on record).

### Confidence
Medium-high. It rests on src/cells.rs, the diff of src/swarm.rs and src/units/accumulator.rs, the [energy] and [[upgrade]] entries in data/economy.toml, and two evidence pictures. I didn't measure how far into a run the swarm can afford the later density levels.
