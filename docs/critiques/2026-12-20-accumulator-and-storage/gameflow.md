## Game-flow critic: the Accumulator (20 Dec build) and the energy storage proposal

**Leverage:** rich. The storage proposal is one of the best upgrade surfaces so far, but the sim cannot carry it yet: ships are only a count. The leg, foot and flame work adds levers you can see on the machine.

**Theme:** Storage is replication you can see: the swarm grows organs to hold what it has eaten. Today, though, it is hoarding with no purpose. On the tutorial body, 26 ships at 400 t each sank 10,400 t of mass, against 290 t of fuel burnt (brief:83-84, economy.toml:248). The reserve then sits within 1% of its cap and is never drawn on. That is consumption feeding nothing. Storage should exist to carry the swarm through a hungry stretch (research bursts, debt), not to keep a full tank full. The stack flame is the best silence hook here: a crude furnace is loud, and a refined one burns clean and dark.

### Levers found
1. **Reserve cap** (in-run; Swarm > Grid > Capacitors): the total in E the swarm may build. You see more ships in the line, and bigger ones. Ladder ×1.5 a tier (50k → 75k → 112k → 170k E). Meta raises the ceiling the in-run ladder starts from.
2. **Ship size** (in-run; Swarm > Grid): the largest ship the swarm may design, like the mass ships' `MAX_CAP` (game/src/storage.rs:46). You see the line change from many small honeypots to a few swollen ones. Ladder: 25k → 100k → 400k E per ship.
3. **Ship cost** (in-run; Swarm > Grid, the shared "parts" lever): `ship_mass` per E stored (economy.toml:248). Ladder 16 → 10 → 6 kg per E. The membrane looks thinner and the back plates fewer.
4. **Build trigger** (meta): `build_when_full_s` (economy.toml:247). The meta tree can switch the rule from "full while fuel is waiting" to "bought before a deficit" (see Hooks).
5. **Burn rate** (in-run; Accumulator > Throat): `burn_kg_per_s` 500 → 800 → 1,300. You see stacks pour harder and a wider maw. This idea is on record already (upgrade-ideas.md:25).
6. **Burn efficiency** (in-run, with meta tiers; Accumulator > Refinement): a factor on E per kg at accumulator.rs:875 (`per_kg`). You see the stack flame shrink, soot 0.03 → 0.01 → 0, and the plume go dark. Ladder ×1.25 a tier. This is Benjamin's "churning and burning but eventually more efficient" (taste, 15 Dec).
7. **Footing** (in-run; Accumulator > Legs): the search radius of `acc_secure` (accumulator.rs:402), set today at a fifth of a stride. Tiers widen it and add a toe (`acc_toes`). You see more talons, and the machine walks onto rubble fields it now avoids. That is also where the Scavenger gait goes.
8. **Orbital drop** (meta, with a lottery version): `drop_accumulator(over, tier)` (accumulator.rs:738) is now a working "deliver a machine from beyond orbit mid-run" call, crater included.

### Wouldn't it be cool if...
- **In-run:** a Grid branch whose three sets are Capacitors (cap), Gestation (ship size) and Lean Hulls (cost). If the cap is picked over the Accumulator's Throat, production idles at the cap (accumulator.rs:870-876 burns only into room), so the two branches pull against each other.
- **Meta: Brood chambers.** Ships stop being only batteries. A ship full for N minutes splits and spends its charge building cutters at a discount. Storage turns into replication.
- **Meta: Mid-run reinforcement.** At a set amount of the body eaten, a second Accumulator falls from orbit as a kinetic strike, using the drop the testbed already has. Meta upgrades choose its device and where it lands.
- **Lottery:**
  - Small: +10% to every ship's capacity.
  - New behaviour, **Hunting drop**: the reinforcement aims its strike at the loudest signal on the surface. The landing crater silences a civilisation, and the machine then eats what is left.
  - New behaviour, **Clean burn**: the furnace runs at efficiency tier 3 from the start, with no flame, only heat shimmer. The loudest machine goes quiet.
  - Game changer, **Swollen queen**: one ship has no cap and grows for the whole run, its membrane spreading over the mother swarm. At launch its charge becomes the next run's starting pool and seeds a second mother swarm. Dark battery and brood in one body.

### Hooks missing now
1. [major] **Ships are a count, not records.** `energy_ships: u32` and `ship_built_at` (src/swarm.rs:854-856) are all there is, and the cap is `count × ship_e` (accumulator.rs:1133, 1322). The save keeps only the count and the build times (accumulator.rs:1193-1203, 1282-1290). Ships of varying capacity, ship tiers, lost ships and brood all need a per-ship record (`cap_e, seed, mass, built_at, fill`) in the sim and in the save. It is cheap now and a save-format migration later. The mass ships keep their design in the game crate (storage.rs:457-461). Energy ships set the cap, so theirs has to live in the sim.
2. [major] **The cap is counted in ships, not E.** `max_ships = 48` (economy.toml:249) cannot be the upgradeable cap Benjamin asked for once ships vary in size. It should become `cap_max_e`, with ship count a free result. Otherwise every tier of ship size quietly raises the cap as well.
3. [minor] **Storage grows from surplus, not need.** The trigger is "full while fuel is waiting" (accumulator.rs:1124). Storage therefore follows production and is never used as a buffer. Keep the trigger as data (surplus, deficit or a target) so the meta tree can change it. The Research use already exists (energy.rs:63) and needs a reserve sized for its bursts.
4. [minor] **No efficiency factor.** `per_kg` comes straight from chemistry (accumulator.rs:875). Add a factor, and pass it through `AccView` so the flame numbers (energy_art.rs:1568-1572, screen tune only today) follow it. Without that, the upgrade can't be seen.
5. [minor] **The cell size is read from the first Accumulator** (accumulator.rs:1121), as already noted (upgrade-ideas.md:116). Mixed herds and drops make it wrong.

### Combos and trade-offs
- Grid cap × Throat: burning stops at the cap (accumulator.rs:870), so a Throat pick without Capacitors stalls once the reserve is full. The fuller the reserve, the less one branch is worth on its own.
- Ship cost × Cutter branch: storage is paid in mass taken from cutters. At today's numbers, 10 kt of storage equals a whole cutter-building budget. Lean Hulls frees mass for cutters, which is a real choice between priorities.
- Efficiency × silence: fewer kg per E means more of the body left for mass, and a darker plume. If "Waste is a signal" (upgrade-ideas.md:84) is ever built, efficiency becomes a stealth lever as well.
- Both extremes are in the evidence. The tutorial body floods (reserve within 1% of its cap). The dev planet starves: −50 E/s, 9 of 50k E at 600 s (ships-wide-600s.jpg, top right). Runs that differ in fuel already differ in what energy needs, which is good for priority picks.

### Confidence
Medium. It rests on reading accumulator.rs, energy.rs, swarm.rs and economy.toml, and on the brief's tutorial numbers. I did not look into why the dev planet's reserve is empty (no fuel in the bunker is my guess; not shown). The legs and flame are judged only as places where upgrades could show, and their look I leave to the art and cinematic critics.
