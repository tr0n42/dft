## Game-flow critic: the Accumulator's five devices and the rebuilt legs

**Leverage:** rich. Every device effect is already a data row per device (src/economy.rs:709-749, data/economy.toml:281-318), so most levers are just numbers to tier. The gaps are a zap that feeds nothing, no per-device level that the drawing can show, and no Accumulator rows in levers.toml.

**Theme:** The black hole is the mandate made flesh. It eats ground, rubble and its own cutters and turns them into charge (src/units/accumulator.rs:415-465, 477-481). It is also the quietest, so it carries the silence ladder already on record. The antimatter zap is pure destruction: the cutter goes through `slot_take` (src/units/slots.rs:1572-1586, which returns 100 kg plus cargo), but `acc_eaten` is only called for `EatCutters` (accumulator.rs:407-410). The swarm loses mass and gains nothing, so as built the zap is a hobby, not the mandate. The flare at least loosens ground the cutters can take (accumulator.rs:388 calls `blast_start`), so it digs for free.

### Levers found
1. **Event horizon reach** (in-run; Accumulator > Containment): `pull_m` 32, `ground_m` 30, `eat_cells_s` 6. The player sees the field rings widen and more of the ground rise into the disk. Ladder: reach 30/40/55 m, cells 6/10/16 a second.
2. **Digestion of the hole** (in-run, lottery +x%; Accumulator > Containment): `eat_e_per_kg` = 2, while the same device's hopper gives `any` = 40,000 E/kg (economy.toml:311-318). Eating ground directly is worth 1/20,000 of fuel brought in by courier, so the ladder has room: 2 → 20 → 200 E/kg. The jets fire more often as it pays more.
3. **Flare cadence and size** (in-run; Accumulator > Antimatter): `flare_every_s` 90/250, `flare_kt` 0.01, `flare_m` 25. More craters along its path means more loose ground handed to cutters. Ladder: every 90/60/40 s, 0.01/0.03/0.1 kt.
4. **Zap discipline** (in-run, the shared Durability lever applied to the swarm): `zap_m` 24, `zap_gap_s` 90. Containment tiers shrink the zap radius until it reaches 0 (no more losses), shown as tighter cage hoops.
5. **Containment drones / rods / arches** (in-run; one tier type per device): five fusion arches (game/src/acc_devices.rs:893, `n_arch = 5`), five fission rods (:793), four black-hole claws. Each tier could add one arch, rod or claw. This is the cleanest way to make an upgrade show on the machine.
6. **Gait** (in-run; Accumulator > Legs, the same lever the sapper, forester and abductor have): `walk_mps` 0.45, `step_m` 36, `roam_m` 300, `graze_s`. Walking raises the flare rate (accumulator.rs:391), so the Legs tier and the antimatter tier multiply each other.
7. **Device tier itself** (meta): `tier` 0-4 (economy.toml `tier = 0`; accumulator.rs:91). A new organ in the back is already on record as "Device tiers". I'm only noting that this build makes each step a different machine, which is exactly what a meta unlock should feel like.
8. **Shared three** (in-run): durability, fewer parts, energy reduction. Not present for the Accumulator.

### Wouldn't it be cool if...
- **In-run: Scavenger gait.** The black hole's next goal is the spot with the most loose cells within `roam_m`, not a random point (accumulator.rs:640, a hash), so it walks to the sappers' craters and vacuums them. The player watches it plod toward every blast.
- **In-run: Slag recovery** (furnace). The drips and pours (visual only today, acc_devices.rs `Mem`) become a slag crust that cutters can mine back, for a share of the burnt mass. On screen, the pools get harvested.
- **Meta: Hybrid hearts.** Device effects are independent rows, so a meta unlock lets the black hole keep the antimatter's flares (the effects are already separate rows in the data). Effects stack across tiers instead of replacing each other.
- **Meta: Feeding the hole on purpose.** Cutters near the end of their life fly into the hole as their last trip: the swarm eats its own dead (it builds on "Overhaul").
- **Lottery:**
  - *+25% `eat_e_per_kg`* (small).
  - *Zapped matter is caught*: a zap books its kg into an antimatter cell (new behaviour).
  - *Game changer, Hawking bloom*: when the run ends, the held hole is released and evaporates in one flash, worth all the mass it ate, which the next run starts with as charge. The planet is left silent and smaller.
  - *Game changer, Feral orbit*: an antimatter Accumulator throws its flares at whatever on the surface is making signals (civilisations), so the flare becomes a silencer.

### Hooks missing now
1. [major] **The zap discards its mass** (accumulator.rs:407-410). Book it somewhere (charge, cells or scrap) with a parameter (`zap_e_per_kg`, 0 today). Otherwise every later "zap feeds" idea has to reopen the ledger and the test (tests/accumulator_devices.rs balances books on today's rule).
2. [minor] **No per-device level.** `AccView` carries only `tier` (accumulator.rs:196). The drawing can't show in-run tiers (arch, rod and claw counts are constants at acc_devices.rs:793, 893). Add a small `levels` array to the view now.
3. [minor] **No Accumulator rows in data/levers.toml** (grep finds none). The device numbers are already data, so adding rows costs little.
4. [minor] **Hard-coded rubble per tick**: `take(2)` (accumulator.rs:457). This should be a data row next to `eat_cells_s`.
5. [minor] **The energy ships read the first Accumulator's `cell_mul`** (accumulator.rs:690). That blocks "Herd" with mixed devices. Make cell size travel with the cell.
6. [minor] **Swallows and zaps only raise `Happening::Losses`** (slots.rs:1578). There is no "fed" event the camera, the stats or on-swallow effects can react to. `AccEvent` is screen-only and not saved (accumulator.rs:100-102).
7. [minor] **Overflow**: once the buffer is full, eaten mass is lost (accumulator.rs:480) while eating goes on. That is fine, but keep it as a counted waste flow so "Waste is a signal" and "Overflow becomes growth" can read it.

### Combos and trade-offs
- Sapper yield × black-hole reach: blasts make the loose ground the hole eats, and Scavenger gait closes the loop. A Sapper priority pick feeds the Accumulator branch for free. That is the kind of cross-branch multiplier an idler wants.
- Antimatter flare rate × Legs × cutters: more walking means more craters, which means more for cutters to take, but also more cutters within `zap_m`. A Legs pick raises output and losses together until the zap is contained or fed.
- The black hole eats loose ground the cutters would otherwise haul as mass. Mass and energy compete: a Containment pick turns the planet into charge, a Cutter pick turns it into swarm. That is a real choice, as long as `eat_e_per_kg` is tuned so neither one is always best.
- The game frame shows "Energy +0 E/s · 300 / 50k" at 150 s (game-antimatter-150s.png, top right). If a producer's work doesn't read in the HUD, the player can't feel these tiers pay off. [defers to the other critics on why]

### Confidence
Medium-high on what exists (I read the code at the lines cited). I didn't play or measure how often the events fire in the game. The ideas are options for Benjamin, not requirements.
