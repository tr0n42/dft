## Game-flow critic: the Accumulator's look per device, and a parts engine for it

**Leverage:** rich. A parts engine is how the trees get onto the screen. If each part is a lever's tier, the machine's look records the run and the meta.

**Theme:** Today the five devices are told apart mostly by colour. In all-tiers.png the lobes, collar, bay and legs have the same outline at every device; the device shows only in trim colour, the stacks and the heart. On theme would be parts that read as eaten: teeth, maws, trophies, veins carrying what it is burning. Higher tiers could also look quieter, which builds on the silence ladder already in the ledger.

### Levers found
These are the counts the generator already picks. Each could become one lever's tier ladder.

1. **Export pods** (in-run; Accumulator > Cells). `export_pods_min/max` 4-6 (machines.toml:144). More pods means a bigger buffer and larger cells. Ladder: 4 / 6 / 8 / 10 pods, lit from the bottom as it charges (energy_art.rs:1200).
2. **Chimneys and maw** (in-run; Accumulator > Throat). `chimneys_min/max` 2-3 and `maw_w` 12-16 (:126, :108) set the burn rate (`burn_kg_per_s` 500, economy.toml:273). Ladder: 2 / 3 / 4 stacks and a wider maw, with more smoke.
3. **Device crowns** (in-run; Accumulator > each device). `crown_spikes` 7, the horns, the tower and the ring (:132-143) could be one tier ladder per device. This extends the ledger's "one more arch, rod or claw" from the heart to the stacks.
4. **Plate bands** (in-run; durability, which every unit has). `band_min/max` 7-12 (:98): more bands means more armour, and the plates get visibly thicker.
5. **Fewer parts** (in-run; construction cost, which every unit has). The machine drops plates and its pods merge, so the cost saving shows as a leaner outline. Pair it with the bands so the player trades looks against cost.
6. **What runs through the veins** (in-run; Omnivory from the ledger). `AccView.el`, the element being burned, is already tracked (src/units/accumulator.rs:205). The colour in the pipes could be the fuel itself, and each Omnivory tier adds a fuel that shows.

### Wouldn't it be cool if...
- **In-run:** each tier lands as a part fitted by couriers, as hauler refits are. While the Accumulator branch holds the priority pick, the player watches pods and stacks grow on it.
- **Meta:** the parts library *is* the meta tree. Each meta unlock adds a family of parts (shared, or unique to one device) that later runs' generators can draw from, so the machine you land with shows how far the meta has come. A second node, **Adaptation**, turns on planet-weighted picking (`wpick`, `classWeight`: mockup swarm-foundry.html:1437-1445). Parts that fit the world also pay: a gas-class "lung" on an ice moon burns volatiles better.
- **Lottery:**
  - *Small:* +5% energy from one matter class for each part of that class fitted.
  - *New behaviour, Trophies:* when the swarm silences a civilisation or catches fauna, a piece of it (a dish antenna, a skull) is grafted on for good, with a small bonus. The menagerie worn on its back.
  - *Game changer, Heredity:* each run's Accumulator is bred from the last run's best. Its build sheet is carried over and mutated, and parts that paid for themselves are kept. The machine evolves across runs. That is replication with inheritance, and it makes runs differ.

### Hooks missing now
1. [major] **The generator can't see upgrades.** `acc_vox_geo(dseed, tier, p)` (energy_art.rs:180) and the model cache key `(seed, k, tier, generation)` (:769) only know which device is fitted. Nothing goes in for part levels, unlocked library parts, planet class or a carried-over design. Keep open: a build sheet (seed, device, levels per part family, unlocked parts, planet weights) as the generator's input and the cache key. It costs little now. Benjamin wants this engine taken to other units, and every unit that copies today's signature would need the same fix later.
2. [major] **Parts should be stable and additive.** The mockup's grafts already work this way: "Switching one off removes just that feature; the base design does not change" (swarm-foundry.html:1474-1476), with a salt per graft (:1670). In the game, pods are spaced over the count (energy_art.rs:588-589), so going from 4 pods to 6 moves every pod instead of adding two. Keep open: fix the slots when the design is made and let levels fill them, so a refit reads as "it grew".
3. [minor] **The device is one match on `tier`** (src/units/accumulator.rs:200). It switches all of `skin`, `vent_colour` and `draw` (acc_devices.rs:303, :338, :444). Tag each library entry with its device instead. Then the ledger's Hybrid hearts and any lottery chimera can be drawn without new code.
4. [minor] **The heart ignores the seed.** `heart_vox(tier, p)` (energy_art.rs:618) makes every reactor of a device identical. The heart is the device's showcase and the natural place for device tiers, so it needs the design seed and the levels.
5. [minor] **Device stacks have no range.** `tower_h`, `ring_r`, `horn_h` and `crown_spikes` are single numbers (machines.toml:132-143), not `_min`/`_max` pairs. Tiers 1-4 can't vary by seed and have no range to grow along. (The Accumulator rows still missing from data/levers.toml are already on the ledger.)

### Combos and trade-offs
- **Pods (Cells) and Swarm:** pods only pay if couriers come often enough (`courier_every_s` 5, economy.toml:277). A pick on the Accumulator starves Swarm's logistics, and the player sees full pods waiting.
- **Throat and Cutter:** more stacks burn the stockpile faster. Fuel set aside for burning (`fuel_share` 0.25) is mass taken from growth, so a pick on Throat trades replication for energy.
- **Bands and Fewer parts:** this is the one trade-off visible on the machine itself: armour against a cheaper refit.
- **Adaptation and the planet:** parts that fit the world make each body's best path different, so runs differ.

### Confidence
Medium. The code claims rest on what I read in energy_art.rs, acc_devices.rs, machines.toml, economy.toml and the mockup, plus one look at all-tiers.png and mockup-foundry-zoom.png. How the parts should look is art's call, and I defer to it. My ideas are options, not requirements.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\energy_art.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\acc_devices.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\data\machines.toml, C:\Users\bkonen\Downloads\DarkForestTheory-source\mockups\swarm-foundry.html, C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\design\upgrade-ideas.md
