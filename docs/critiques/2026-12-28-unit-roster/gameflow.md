## Game-flow critic: new drone types, a third tier from the lottery, PROVISION

**Leverage:** rich. Ten units, each with a run branch, an elite and a strain, give the run tree many new branches. But several units repeat ideas already on record, and one rests on evidence that points the other way.

**Theme:** Mostly on theme. PHAGE (it replicates without a factory), SHEPHERD (it brings a second body home), BROOD SHIP (it takes spent cutters back for parts) and DOWSER (the hunt; its elite "sees Hearts") are the best of it. Nothing in it is stealth, which is right (ruling of 23 Dec). SUN TRAP only destroys. It would be on theme if what it burns became energy or loose ground. BLIGHT, THE WORM and LEVIATHAN shrink the core or eat it. The core pays the samples that buy lottery spins (meta-tree.md:320-327), so these three wins would cut the income that pays for spins. Make their cost something else (swarm losses, wear), never the core.

### Levers found
1. **How loose the ground is** (in-run; Cutters > a new Scoops set). Today it is one number, `loose_s = 1.0` "whatever it is" (data/economy.toml:36), and a cell is either loose or not (`self.loose.contains`, src/units/accumulator.rs:494). A ladder of 1.0 / 0.6 / 0.35 s would make the rubble behind every loosener disappear faster. It also multiplies with Cutting power, because `cut_speed` also speeds up picking up loose rock (economy.toml:61).
2. **How high the mother swarm hovers** (in-run; Swarm > Descent). 400 / 300 / 200 / 150 m. It shortens every hauler lift and every TETHER cable at once, and on screen the swarm sinks lower over the face.
3. **The starter load as a choice** (meta). Sending a swarm already takes its load plus an outward pulse from the home stock (src/master.rs:512-524). So PROVISION's real levers are the share of that load the outward pulse burns, and how big a load the player may send. That makes "start with more" a trade against Forge spending, not something for nothing.
4. **Taming each strain** (in-run; the last set of each unit's branch). The hazard rate goes x0.7 a tier, as the exotic devices' Containment does (docs/design/upgrade-ideas.md:51). A priority pick then buys either output or safety. The proposal gives strains no run levers.
5. **How well a unit suits the body** (meta, shown on the survey card). The heliostat falls off with the square of star distance, the sling with gravity, the harrow with hardness; the maw only pays on big bodies. Each unit's worth is a number worked out from the body, and that is what makes runs differ.
6. **BROOD SHIP's reclaim share** (in-run; Brood). 20 / 40 / 60% of dead cutters back as parts. You see wrecks drawn into its bays. Overlaps OVERHAUL (data/meta-tree.toml, `overhaul`).
7. **TETHER's throughput** (in-run; Cable). Make it a flow in kg/s, not climbing trips, as couriers already are (ground-units.md:135). The cable thickens and its sacs climb closer together.

### Wouldn't it be cool if...
- **In-run:** a **Rubble economy** set. While Cutters is the pick, loosened cells stay loose longer, so harrow and sapper work piles up for the flocks instead of being lost.
- **Meta:** **TITHE**. At the Gateway the player sets what share of the stock goes down as seed, and the seed pays up front for the run tree's first levels, in the order of the weights (as swarm-production.md:152 already plans). PROVISION's nodes lower the outward pulse on that seed. Also **MUTATE**: a costlier Accelerator spin that rolls only within the strains of one elite the player names. That keeps the gamble but avoids drowning in outcomes that don't apply.
- **Lottery:** +10% `loose_s` speed. New behaviour: **Herd of moons**, where SHEPHERD's towed moonlet becomes one of the next survey's cards, already part-eaten (builds on SPORE PULSE). Game changer: **GATEMOUTH HOME**, where the far mouth opens in the master swarm, so the haul skips the return pulse altogether.

### Hooks missing now
1. [major] **Partly softened ground.** Looseness is a yes/no set with one pickup time (economy.toml:36; accumulator.rs:494). WEDGEROOT ("pries over minutes"), the harrow's elite on basalt and QUAKE CALLER all need a per-cell weakening fraction, or a map of cut-time multipliers. Keep that next to `loose` now.
2. [major] **"Works here" as data.** Each unit needs a factor computed from body properties (gravity, star distance, hardness, size), read both by the run-tree generator and by the survey card. With ~20 hull kinds and `paths = 4` (data/scenarios/tutorial-0.toml:126), any branch the player doesn't pick gets a sliver of research. Branches whose unit can't work on the body should drop out, and the card should say why.
3. [minor] **Lottery weights.** ~21 strains, plus 5 lottery-only units, plus 24 existing lottery nodes, with spins costing more each time (meta-tree.md:320-327). Each outcome needs a weight in meta-tree.toml, and a strain for a hull the player hasn't used lately should come up rarely.
4. [minor] **Repeats of the ideas on record.** BANKED CHARGE is "Charge goes home" (upgrade-ideas.md:83) and sits next to DARK BATTERY. SEED STOCK is BROOD SEED's +150 t. CHARGED ARRIVAL is ARRIVAL FLEET. ASSAYER is Assay plus Pulse draw order (upgrade-ideas.md:68, 119). ALCHEMIST is Philosopher's maw or Transmutation (169, 118). TAPROOT is BUDDING (145). Merge them. Don't add new nodes for them.

### Combos and trade-offs
- The proposal's strongest finding holds: diggers and carriers multiply each other. Cutting 4x plus quick loading gives 12.48 min against 18.43 (sweep2.csv). So HARROW (with Scoops) and TETHER are the pair to build first.
- TETHER beats extra drop-off points on the measured cost: four points took 192 haulers to get waiting down to 0.7% (sweep2.csv `docks-4`). The trade it creates: research spent on Machines (TETHER) leaves the Hauler branch short.
- **SLING has the evidence against it.** Its stand-in, haulers flying 3x, came out *slower*, 19.38 min (sweep.csv). Travel isn't what holds up small bodies, and small bodies are the only place a sling works. Cut it, or fold it into TETHER's elite.
- **The table hides some slowdowns.** Seed 4x and 10x gave 19.35 and 19.93 min: +5% and +8%, not "none". The test meant to show the noise floor doesn't show it. A 0.01% change came out identical to the digit, which means nothing moved, so ±5% can't be read as either noise or an effect. Run a few seeds per set first.
- The sweep never tried `research.kg_per_s` / `e_per_s` (tutorial-0.toml:122-123), the rates PROVISION's burst and pre-paying act on. None of the 17 runs browned out (`brownout_s` 0 everywhere), so HELIOSTAT and CHARGED ARRIVAL answer no wall that tutorial 0 has.

### Confidence
Medium. It rests on the two sweep files, master.rs, economy.toml and the ledger. Only tutorial 0 was measured, and there is no noise floor yet. Bigger bodies may make SLING, TENDER, DOWSER and HELIOSTAT worth having.
