## Game-flow critic: the energy creature (energy storage as one expandable creature, with relays, umbilicals and runners)

**Leverage:** rich. One creature makes the two strongest storage levers, size and density, multiply, and both show on screen. Under Benjamin's 20 Dec ruling, relays, umbilicals and runners can only be pictures, never levers. They are still where other upgrades show.

**Theme:** Storage only feeds consumption if it turns into growth. One more thing: a glowing animal hanging in the sky is the loudest thing on the planet. In a dark forest that should be a lever, not a fixed fact. The density ladder can double as a silence ladder: the furnace's power is orange and flaring, the black hole's is dark and bends light.

(Grade, invented device: I defer to the other critics on the creature's look and physics. Taste applied: 15 Dec, every unit gets durability, fewer parts and energy reduction; 20 Dec, caps are levers and power levers act only on the rate, the cap and the density.)

### Levers found
1. **Size** (in-run; Swarm > Grid > Growth). Today the cap is `energy_ships × ship_e` (src/units/accumulator.rs:1153), and size arrives in 400 t lumps (data/economy.toml:248). The creature lets size be one continuous number. The levers are E per kg of creature (the "fewer parts" lever: the same cap for less mass) and the size limit (`max_ships` 48, economy.toml:249, re-expressed as a limit in E). You see it as a bigger creature for the same mass, with more zooids budded. Ladder: mass per E ×0.8 / 0.6 / 0.4; size limit ×1.5 a tier.
2. **Density** (meta unlocks a tier; in-run refines within it; Accumulator > Containment). Capacity = size × density (proposal.md:27). Meta unlocks fission's density when it fits fission, and so on. In-run "Compression" gives ×1.25 / 1.5 / 2 inside a tier. Rough steps between tiers: ×1 / 3 / 10 / 30 / 100. You see the colour and light change and the creature look fuller without getting bigger.
3. **Arrival size and fill** (meta). `start_ships` 2 and `start_fill` 0.8 (economy.toml:245-246) become a starting size and a starting fill. At landfall the creature arrives bigger and already engorged.
4. **Durability** (meta; in-run tiers). Earth-level civilisations have missiles and aircraft (docs/design/game-design-plan.md:219), and one floating creature is a single point of failure. Losing size means losing cap. You see the membrane thicken and armour plates appear.
5. **Energy reduction as a metabolism** (in-run). If the creature leaks a small share of its store a second (booked as upkeep, src/energy.rs:50), energy reduction finally has something real to cut (data/levers.toml:74-77 says it does nothing yet). Ladder: 0.1% → 0.05% → 0.02% → 0 a second.
6. **Glow** (in-run and lottery). How bright it is at a given fill. This is a silence lever, kept ready for when waste and light become signals (the "Waste is a signal" idea, upgrade-ideas.md:92).
7. **Hatcheries and relays as the face of production**. These are not levers. Each tier of the Accumulator branch's Throat opens one more hatchery, so production upgrades show on the creature.

### Wouldn't it be cool if...
- **In-run:** *Engorged surge*: above 95% full, builds and research run x% faster, so energy that would be wasted becomes replication. This differs from "Overflow becomes growth" (upgrade-ideas.md:89), which lengthens the mother swarm. *Peristalsis*: growth comes as a steady flow of kg/s while full, not in 400 t lumps, so the creature visibly swells across a run.
- **Meta:** *The creature comes home*: it is the one organ that leaves with the swarm, and it keeps 10 / 25 / 50% of its size into the next run. This keeps capacity, where "Dark battery" (upgrade-ideas.md:91) keeps charge. *Reflexes*: an idle-friendly automation unlock in which the creature's fill moves the player's priority shares (surplus toward Research, debt toward the Accumulator). *Ring closure*: when the colony rings the planet, a milestone unlocks Cold world (upgrade-ideas.md:90).
- **Lottery:**
  - Small: +15% density for one Accumulator tier, rolled per run.
  - New behaviours:
    - *Anemic frenzy*: below 10% full, cutters cut 25% faster and wear out twice as fast. A starving swarm eats harder.
    - *Grid drinker*: runners are sent to civilisations' power plants and drain them. Consumption and silence at once.
  - Game changer: *Tapped worlds*. Each world the swarm finishes keeps one relay rooted in its core, joined by an umbilical across the dark, adding a permanent trickle to every later run. The swarm's dead worlds keep feeding it.

### Hooks missing now
1. [major] **The cap is recomputed on load from the ship count alone.** `load_accumulators` overwrites the saved cap with `energy_ships × ship_e` (src/units/accumulator.rs:1343), although `Grid::numbers` already saves the cap (src/energy.rs:183). Any multiplier on the cap (density, a lottery bonus, meta) would be lost on reload, and since the cap is in the state hash (energy.rs:178), replays of loaded saves would part. Keep instead: one `reserve_cap()` function (size × E per kg × density × bonuses) used for building, loading and hashing, and save size and density themselves. Do it in the same save-version bump that replaces `energy_ships: u32` (src/swarm.rs:854). The creature also retires my earlier "ships as records" hook (upgrade-ideas.md:140): one size number that can rise and fall, plus density, is enough.
2. [major] **Density with several Accumulators.** A herd of mixed tiers is coming ("a number of accumulators later on", proposal.md:19). If density follows whichever Accumulators are alive, losing a fission Accumulator shrinks the cap, and everything above it is dumped as waste (src/swarm.rs:4836-4838). Keep instead: density as one number that never falls (the best tier unlocked or fitted), and the colour mix as picture only. Decide this before density goes into the formula.
3. [minor] **Size can only grow.** Damage, Hunger (upgrade-ideas.md:62) or the creature carried home all need size to be a number that can fall and that has its own durability.
4. [minor] **Growth comes only from surplus.** The grow rule (accumulator.rs:1141-1149) still only grows when full. "Storage from need" (upgrade-ideas.md:142) still applies, and now as a growth rate as well.
5. [minor] **The mother's mix of colours.** All Accumulator output is booked to one source (energy.rs:33; accumulator.rs:718, 899). The game can work out the shares from `AccView.tier` and `burn_frac` (accumulator.rs:1172-1174), so no sim change is needed. The picture's mix should come from there.

### Combos and trade-offs
- Size (Swarm) × density (Accumulator) multiply. If both sit under Accumulator, one pick buys production, density and cap together and becomes the obvious pick. Split them so the two picks compete.
- Growth is paid in mass that would otherwise become cutters: storage starves replication. That is a good tension, as long as the tree shows that size is worthless while the delta is negative. The dev planet at 600 s has -50 E/s and 9 E in reserve (proposal.md:48), and a Grid pick there is a trap.
- Engorged surge works against Reflexes: one rewards sitting full, the other spends the surplus. Two playstyles.
- Anemic frenzy combines with Hunger and Blast harvest (upgrade-ideas.md:88) into a run built around living in debt.

### Confidence
Medium-high. It rests on the code I read (the build, load and hash paths of energy_ships, the grid's books) and on the 20 Dec ruling that power is a delta and a store. I ran nothing and measured no pictures. Every multiplier above is a starting guess, not a tuned value.

Files: C:\users\tron\Downloads\DFT\src\units\accumulator.rs, C:\users\tron\Downloads\DFT\src\energy.rs, C:\users\tron\Downloads\DFT\src\swarm.rs, C:\users\tron\Downloads\DFT\data\economy.toml, C:\users\tron\Downloads\DFT\docs\design\upgrade-ideas.md
