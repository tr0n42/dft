## Game-flow critic: the Accumulator and the energy storage ships

**Leverage:** rich. A five-device ladder, fuel choice, a buffer, two courier flows, and ships whose number and size can grow. It is the first unit you can see in the world that does nothing but make energy. The plan leaves its throughput unnamed, though, and throughput is the number most in-run tiers would raise.

**Theme:** it fits strongly. The swarm eats the planet to power its own eating. The device ladder, from burning to fission, fusion, antimatter and a black hole, is the monster climbing the Kardashev scale. The missing piece is silence. Furnace smoke seen from orbit (proposal.md:38-41) is a signal. Make the ladder a silence ladder too: the furnace is loud, and the black hole gives off nothing and drinks light.

### Levers found
1. **Device tier** (meta to unlock, in-run to tune; Accumulator > devices). Meta fits devices one at a time: fission, then fusion, and so on. In-run tiers raise the fitted device's energy per kg. You see a new organ grow on its back, and each tier brightens it. Ladder: 5 devices × 4 efficiency tiers.
2. **Burn rate, kg/s** (in-run; Accumulator > throat). The maw widens and the stacks pour harder. Ladder: ×1.4, 4 tiers. Not in the plan (hook 1).
3. **Omnivory** (in-run). Raises the "anything else poorly" factor (proposal.md:24) toward 1. The swarm eats less selectively, which is on theme.
4. **Buffer and cell size** (in-run; Accumulator > cells). Bigger glowing cells, so fewer courier trips.
5. **Ship capacity `ship_e` and `max_ships`** (in-run; Swarm > grid). This replaces the ledger's "Capacitors" (upgrade-ideas.md, In-run). The ship banks get longer, and a ship docks to the mother swarm.
6. **`start_fill` and ships at landfall** (meta, plus a lottery +x%). The fleet arrives with more ships, fuller.
7. **Fuel and cell couriers** (in-run; Swarm > Refit Crews). The same strands as refits (economy.toml:250).
8. **Stride and wander range** (in-run, minor). It walks 0.3 m/s over up to 300 m (proposal.md:27).
9. **Shared rows** (levers.toml:46-83). Durability, fewer parts and energy reduction. Durability matters most here: this is the swarm's one big target.

### Wouldn't it be cool if...
- **In-run:** an **Accumulator branch** of its own, alongside Cutter, Hauler and Swarm. Its sets: Throat (burn rate), then Omnivory, then Cells. A priority pick on it trades growth now for energy, which is exactly the Total Annihilation tension you asked for.
- **Meta:**
  - **Grazing.** It walks toward fuel in the ground (coal seams, sulfur pockets, plant matter; game-design-plan.md:126,146) and eats it with its maw. Its wander gets a purpose: it eats the planet itself, not only the stockpile.
  - **Herd.** Meta adds a second and third Accumulator, each fitted differently.
  - **Charge goes home.** The charge the ships carry back at launch becomes the next run's `start_fill`. This makes the ledger's "Dark battery" physical and earned, not a lottery gift.
- **Lottery:**
  - *+x%:* +15% energy per kg from one element, rolled per run. Worlds differ in fuel (metallic hydrogen, game-design-plan.md:151), so runs differ.
  - *New behaviour:* **Antimatter cells.** At the antimatter tier, spare energy is packed into antimatter, and the fuser turns those cells into sapper charges. Overflow becomes blasts, and blasts become mass.
  - *Game changer:* **Event horizon.** The black hole device eats any matter at the same yield, so fuel choice ends and the swarm eats everything. At the end of a run it climbs into the deepest shaft and drops its singularity into the core (the toybox's singularity seed). The whole planet's remaining mass becomes the last flood of energy.
  - *Game changer:* **Brood.** An Accumulator whose buffer stays full for long enough lays a juvenile. It grows by grazing and fits one device. Energy becomes replication.

### Hooks missing now
1. [major] **No throughput in the data.** `[[accumulator.device]]` has fuels and energy per kg, but no `burn_kg_per_s`, `buffer_e` or `cell_e` (proposal.md:26). Without them, output is simply whatever fuel arrives, so the only throughput lever is couriers. Keep all three per device now.
2. [major] **One Accumulator, one tier index.** The plan reads as a single unit with a single tier (proposal.md:26,38). That is cheap to write now and costly to undo later. Keep:
   - a list of Accumulators, each with its own tier and health;
   - a list of fitted devices that burn in parallel, each on its own fuel, so a furnace keeps eating carbon after fusion is fitted.
   
   This also delivers the ledger's "record per producer" hook, and it is due now: this is the producer civilisations will see and hit.
3. [minor] **The cutters' fuel burn reads `processing_energy_per_tonne`** (cutter.rs:346,372; slots.rs:1123). If "processing no longer makes energy" is done by setting that number to 0, the `per_kg > 0` guards stop the burn and the cutters' tanks run dry. Give the cargo burn its own key. That also gives a cutter "metabolism" lever.
4. [minor] **Hard-coded numbers that should be data:** the √stock in the fuel score (an `abundance_exp` lever for diet) and the 30 s "reserve full" trigger for building ships.
5. [minor] **Couriers are only times** (unit-pipeline.md:149). Make a trip's time come from the distance to the Accumulator, or its wandering never touches the economy.
6. [minor] **A signature per device** (smoke, glow) in the data, so silence can become a stat. The ledger's "Waste is a signal" and "Dark hull" ideas build on it.
7. [minor, defers to science] **The furnace needs an oxidiser.** By the game's own rule, burning needs oxygen in the air or a touching oxidiser (data/burning.toml:3-5), and asteroids have no air. Oxidiser supply is a natural second input and lever.

### Combos and trade-offs
- **Landfall diet.** The storage ship brings Fe 60,000 kg and C 4,000 kg, with no H or S (economy.toml:291,294). Scored by √stock, iron outscores carbon about 3.9:1. So unless "poorly" is worth less than about a quarter of carbon, the furnace burns the iron the factory needs for haulers. That is a priority clash on the first run. Fix it with a protected build floor per element, or let it happen as a deliberate early trade-off.
- **Fission against sappers.** U 200 kg is set aside for charges (economy.toml:302), and fission would eat it. Worse, the fuser makes U at 250 E/kg a step (economy.toml:483). If fission pays more than the fuser's chain costs, iron becomes free energy. Cap fission's yield below that cost, or save the loop on purpose as a lottery "Breeder".
- **Fusion and the fuser are one organ.** Fusing elements lighter than iron releases energy; going past iron costs it. Fuser steps below Fe could pay energy instead of costing it. [defers to science]
- **Couriers are shared.** Refit Crews speeds energy logistics too, so a pick on Swarm feeds two flows. When couriers are short, refits and fuel compete.
- **Burning mass against building mass.** Every tier on the Accumulator branch turns cutters' and haulers' mass into energy. A Cutter pick without an Accumulator pick starves the factory, and the reverse burns its stock. That is a real choice between branches.
- **Bigger ships against waste.** Nothing burns while the ships are full (proposal.md:22), so ship capacity lets the Accumulator keep running rather than stopping cold.

### Confidence
Medium-high on the hooks and combos: they come from the code and data as they stand (the energy.rs Source list, the cutter burn paths, start_refined, the fuser). Medium on the ideas, which are options for you. The landfall-diet sum assumes the score is energy per kg × √kg as written.
