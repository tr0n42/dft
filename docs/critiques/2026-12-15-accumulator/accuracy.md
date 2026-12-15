## Accuracy critic: the Accumulator and the energy storage ships

**Verdict:** rework. As drafted, burning deletes matter, the furnace gets energy out of rock that is already burnt, and "antimatter power" contradicts the game's own data.

**Grade:** invented device. So I lead on the chemistry, the nuclear physics' energy ceilings, conservation and the ground. Spectacle leads on the device itself: its look, how efficient each device is (at most 1) and the size of E. The working tree already holds a draft (src/units/accumulator.rs, uncommitted), and I cite it as the plan's intent.

### Findings
1. [blocking] **Fuel mass vanishes.** The draft takes the fuel out of the stock, subtracts it from `mass`, adds it to `spent_mass` and burns the hopper down to nothing (accumulator.rs, the courier-down and burn blocks). Real conversion is tiny: burning carbon turns 3.7e-10 of the fuel's mass into energy, fission 0.09%, fusion 0.7%. One kg of C plus 2.66 kg of O gives 3.66 kg of CO2. This breaks explosion-rules.md:31 ("vented as gas (booked)"). **Should be:** book the exhaust as vented and draw it as the stacks' smoke (500 kg/s of C makes 1.8 t/s of CO2). Send helium and fission products back to the stock. Only accretion onto a black hole may remove mass, and then E = η·m·c².
2. [blocking] **Energy from nowhere: burning rock that is already burnt.** The stock splits delivered rock into pure elements (recipes.rs:280), and refining costs no energy (swarm.rs:4793). So the furnace "burns" carbon from limestone, and hydrogen from ice or ocean water at 142 MJ/kg, exactly the energy splitting that water would cost. A nonzero `any` also burns oxygen, He and Ar, and the uranium that `plan_in` keeps for sappers (recipes.rs:~312). The fuel list is also wrong by the game's own table (data/elements.toml oxide_kj): S gives 9.2 MJ/kg, while Si gives 32.4, Al 31.1, Mg 24.8 and Ca 15.8. **Should be:** only unburnt materials are fuel: coal, oil, tar, graphite, methane, hydrogen, sulfur (data/burning.toml), and metallic iron-nickel (7.4 MJ/kg). Take the oxygen from the air where the body has it (dev-planet.toml:27, 0.21), otherwise from the stock at the right ratio (2.66 kg O per kg C, 7.94 per kg H). The other fix is to make refining cost each oxide's formation enthalpy.
3. [major] **Antimatter can't produce energy.** economy.toml:285 says it is "made ... at a loss for the making". Making antimatter costs at least 2mc², so annihilation can only store energy. A black hole's rotational energy is the hole's own spin, at most 1 − 1/√2 = 29% of its mass. Matter fed to a hole yields at most 0.42mc² (extremal Kerr), or 0.32 at spin a = 0.998 (Thorne 1974). **Should be:** the producing tiers run furnace, fission, fusion, black hole. Antimatter becomes the *cell* (9e16 J/kg): the "containerized" energy Benjamin asked for.
4. [major] **No yield ladder, and a fuser loop.** These are the ceilings per kg, and `any` has to obey them:
   - furnace: C 32.8 MJ, or 9.0 counting its oxygen
   - fission: 8.2e13 J, from U and Th only
   - fusion: 3.4e14 (D-T) to 6.4e14 (H to He), light elements only, nothing at iron or above
   - black hole: at most 3.8e16

   Use one scale from joules to E. The heat sink gives 2 E per tonne per 1,000 K (economy.toml:436), which is about 1e9 J, so 1 E ≈ 0.5 GJ. That makes carbon 0.066 E/kg and fission 1.6e5 E/kg. The fuser charges 250 E/kg a step (economy.toml:483), so fusing iron into uranium and then fissioning it makes free energy. In reality, building U from Fe costs about 1.2e14 J/kg, more than the 8.2e13 J/kg fission returns. Lock this in with a test: fission E/kg < the fuser's E per kg of U.
5. [major] **The reserve can never grow.** Cells go up only while reserve + cells in flight + `cell_e` ≤ cap, so the reserve stops at 45,000 of 50,000. A new ship needs ≥ 0.95 × cap = 47,500 (`energy_ships_work`). With the mother swarm's trickle at 0 and processing off, nothing fills the gap, so the third ship is never built. Also:
   - A ship takes 400 t from `mass` but no elements from `stock`.
   - Loading a save with the accumulator off sets `grid.cap = 0` (`load_accumulators`), so everything made after that is wasted.
   - Charge in the buffer and in cells in flight is not counted in the energy books.
   - A destroyed Accumulator loses that charge without booking it.
6. [major] **Walking on things that aren't ground.** `ground_radius` (swarm.rs:1837) stops at any cell that isn't vacuum: trees, lava, water, loose rubble. The dev planet has forests and open lava pools. The forester's `terrain_at` (forester.rs:462) already leaves out plants and loose rock. The draft also has:
   - No slope or leg-reach limit: r = max(middle, highest foot − 6) climbs vertical pit walls.
   - When ground is dug out from under it, it drops to the new ground in one step each second. A fall should take √(2h/g): g ≈ 0.006 m/s² at the dev planet's 5 km radius (ρ ≈ 4,500), so 98 s for 30 m.
   - It starts under the mother swarm's middle, where the flocks dig.

   Limit slopes to about 30°: loose rock's angle of repose is 30-40°.
7. [minor] **Determinism holds** (goals come from hashes, the order is fixed). The hash leaves out `speed`, `goal_a`, `r`, `next_up`/`next_down` and `ship_full_since`. The courier also takes raw kg off `mass`, which is credited kg (kg × multiplier, forester.rs `credit`).

### Challenge
Keep a **fuel pool by material** instead of choosing fuel by element. When a material is delivered (`collected_mats` is already per material), add its unburnt chemical energy: coal, methane, sulfur, metal, plants. The furnace burns from that pool. This fixes findings 1 and 2 at once and matches Benjamin's "most efficient ... in abundance": carbon and methane worlds feed the furnace well, while barren and ice worlds starve it and push the player towards fission. The physics then becomes the reason to upgrade.

### What I'd need to see
- The `[[accumulator.device]]` table with E/kg for each device.
- A test of mass in = stock + vented + products.
- A test of the energy books that counts the buffer and the cells.
- The fuser-against-fission test.
- A film of it crossing a lava pool, a forest and a fresh cutter pit.

### Confidence
High on findings 1-5: they rest on sums and code I checked. Medium on finding 6: the draft is still being written, and I haven't seen it run.
