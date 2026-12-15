## Game-flow critic: the energy economy's bones

**Leverage:** rich. The design has a reserve cap, producers, consumers, debt and stall, and each one could become an upgrade lever. But as proposed, debt can never happen in the game, so the levers on debt and stall would have nothing to act on.

**Theme:** strong where the energy comes from eating. The heat sink makes power by freezing magma, so the swarm drinks the planet's warmth and leaves it cold and quiet. Processing turns delivered mass into power. The spending side is neutral bookkeeping. An idea for later: wasted energy could be heat the swarm gives off, a signal that a dark forest punishes.

### Levers found
1. **Reserve cap** (in-run, plus meta and lottery; Swarm > a new "grid" set). The proposal starts it at `reserve_e` 50,000. In-run tiers: ×1.5 each, 4 tiers. Meta raises the starting cap; the lottery gives a permanent +x%. On screen: the mother swarm's storage organs swell and glow with the fill.
2. **Processing yield** (in-run; Swarm > grid). It already exists as an upgrade (data/economy.toml:198) and is the main producer lever. Move it into the grid set. A lottery version could multiply energy for one material.
3. **Mother trickle** (meta). `base_power` is a flat 2 E/s (economy.toml:15). Make it scale with how much the mother swarm has grown (`mother_kg_per_m`, economy.toml:26), so as the swarm replicates it produces more.
4. **Heat-sink output and count** (in-run; Heat sink > thermal). The output is `power_per_tonne` (economy.toml:431); the count is capped by `keep` 3 (economy.toml:425). On screen: the tentacles glow brighter and the magma greys over faster.
5. **Energy reduction** (in-run; every unit > construction; levers.toml:73-83). See hook 4: right now it has nothing distinct to reduce.
6. **Triage** (meta). Which consumer is fed first while in debt. This is a priority choice, so it fits an idler.
7. **Overflow sink** (lottery or meta). Where production over a full reserve goes. Today the fuser takes only energy above `spare_energy` (economy.toml:479); everything else over the cap is simply wasted.

### Wouldn't it be cool if...
- **In-run:** a Swarm > **Grid** set: Capacitors (the cap), then Digestion (processing rate, hook 2), then Trickle. Hauler thruster tiers could raise each hauler's running draw, with energy reduction in the same branch to pay it back. Speed would then cost power.
- **Meta:**
  - **The swarm is the battery.** Every recipe already holds power cells, "Stores beamed energy" (economy.toml:553; recipes at economy.toml:759-777). Each living unit's cells add to the reserve cap. The reserve grows as the swarm replicates, and lost haulers take power with them.
  - **Hunger.** While in debt, the mother swarm burns its own stockpile at the processing rate, as each cutter already burns its cargo (src/units/slots.rs:1120-1128). A starving swarm eats itself rather than stopping.
  - **The Reactor** as a producer to unlock (docs/design/game-design-plan.md:327).
- **Lottery:**
  - **+10% reserve cap** (the small one).
  - **Blast harvest** (new behaviour). Each sapper blast pays back a share of its `yield_kt` (economy.toml:369) as energy. Destruction feeds the mandate.
  - **Overflow becomes growth.** Wasted energy lengthens the mother swarm.
  - **Game changers:**
    - **Cold world:** once the mother swarm surrounds the body, it drinks the core's heat, so power rises with how much of the planet has been eaten.
    - **Dark battery:** the reserve carries over between runs.

### Hooks missing now
1. [major] **Debt can't happen, so stall is always 1.**
   - The only spending the swarm can't refuse is `upkeep()` (src/swarm.rs:4499).
   - In the game, every term in it is zero. The packet never grows. Scouts and refiners are off (`LEGACY_UNITS = false`, swarm.rs:446). Tunnelers aren't deployed (`game_deploys = []`, economy.toml).
   - Every other spend first checks that energy minus the cost stays above 5× upkeep, then waits if not: `build_now` (swarm.rs:4249), `start_unit` (4297) and refits (src/units/hauler.rs:348).
   - Builds waiting for energy book no shortfall, since `short` is booked only when the reserve is empty (src/energy.rs:106).
   - So `stall = spent/(spent+short)` (energy.rs:133-135) stays at 1. It also gets diluted by whatever lump purchases happen in the same second.
   - **Keep open instead:** consumers declare demand as a rate (E/s asked), and waiting orders count as asked. Give the fabricator an energy cost per kg now (`[production] fab_e_per_kg`). Today `fabricate()` draws nothing, though Benjamin named parts creation as a consumer. That one change makes debt reachable and gives stall something real to slow.
2. [major] **Income arrives in lumps.**
   - Processing is paid all at once when a hauler unloads: hauler.rs:551, far.rs:715 and swarm.rs:4466.
   - One tier-0 hold is 5,000 t × 12 E/t = 60,000 E, more than the 50,000 cap. A tier-4 hold (×1.5⁴) pays about 304,000 E.
   - So most of each delivery is wasted, and the per-second delta reads as huge spikes.
   - **Keep open instead:** delivered mass goes into a digestion queue processed at a rate, next to `stock.refine` (swarm.rs:4714). That makes income a real flow and gives a "digestion rate" lever. It is cheap to do now, while every income call is being routed through the grid anyway.
3. [minor] **One stall for every use** (energy.rs:77). This blocks triage. Keep an ordered priority list of uses in data.
4. [minor] **Energy reduction has nothing to reduce.**
   - No unit except the cutter has a running draw; `[hauler]` has no `upkeep` (economy.toml:68-81).
   - Fewer parts already cuts the hauler's `energy_cost` (levers.toml:65).
   - Keep a per-unit draw in data now, at zero, so the lever has its own target.
5. [minor] **Producers are totals, not units.** `Source` sums by kind (energy.rs:20-29). "Damage to your energy production" needs a record per producer: where it is, what it makes, whether it is alive.
6. [minor] **The HUD delta needs smoothing.** Show a 30-60 s average beside the last second's value, or lumps make it unreadable.

### Combos and trade-offs
- **Bigger holds against the cap.** Hauler cargo × processing yield makes each lump bigger, so a priority pick on Hauler without one on Swarm > grid wastes energy over the cap. That is the right kind of trade-off for an idler.
- **Research against the factory.** When research becomes a running draw, a priority pick (50% of the research flow to one branch) raises total demand and can push the grid into debt. Debt slows the factory, so fewer cutters come out. Picking a branch then costs growth. This is the Total Annihilation tension in idler form.
- **Speed costs power.** If thrusters raise each hauler's draw, a faster fleet empties the reserve, and the heat sink and Hunger become the answer.

### Confidence
Medium-high on the hooks: they come from the code as it stands, including the in-progress src/energy.rs and the 5,000 t × 12 E/t sum. The ideas are options for you to choose from.
