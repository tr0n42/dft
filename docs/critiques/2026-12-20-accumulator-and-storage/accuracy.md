## Accuracy critic: the Accumulator after 20 Dec, and the energy storage ships (with the proposal)

**Verdict:** pass with changes. The fuel and energy books are now sound: fuel leaves the bunker only as it burns, and none is burnt into a full reserve. Two things are wrong. The rule for building storage ships hoards, and has a bug. The stack flame shows the same fire whatever the real burn rate is.

**Grade:** invented device. Science leads on the chemistry (fuel energy, mass, energy budgets) and the ground (footing). Spectacle leads on the device itself: the snake legs, the claws and the ship's form. How things are drawn is left to art.

### Findings
1. [major] **The ship-building rule hoards, and big cells make it fire with the reserve empty.** The test is "full" = `energy + cell > cap` while any Accumulator has fuel (`best_fuel(tier, 1.0)`, so 1 kg counts) (src/units/accumulator.rs:1124). Since burning now fills the reserve on demand, this is true nearly all the time. On the tutorial body that gave 26 new ships × 400 t = 10,400 t of hull. That is 36 times the 290 t of fuel burnt. They hold 650,000 E (2.6 TJ) that is never drawn on: the reserve "stays within 1% of its cap". That is storage with no use.
   - Worse, `cell` still takes `cell_mul` from the first Accumulator. For antimatter and the black hole that is 20 × 5,000 = 100,000 E (data/economy.toml:318, 334), which is more than the starting cap of 50,000. So "full" is true even at an empty reserve, and a ship is built every 30 s until the cap passes 100,000. After that, "full" means within four ships of the cap.
   - Cells are only a picture now, so take them out of this rule. Build only when burning was held back for lack of room (fuel wanted × E/kg > room) for 30 s, and the reserve was drawn down by at least a ship's worth in the last few minutes. Storage pays only when demand comes in bursts.
2. [major] **The flame doesn't follow the burn.** The stack fire is lit by `a.burning`, which is any burn over 1e-9 kg (accumulator.rs `ac.burning = burnt.0 > 1e-9`; game/src/energy_art.rs ~1555, fuel, rise and lift are fixed sliders).
   - On the tutorial body the furnace averages 290 t / 1,200 s = 0.24 kg/s. That is 0.05% of its 500 kg/s, yet it draws the same flame as at full burn.
   - Real sizes: carbon with its oxygen gives 2.24 E/kg = 9 MJ/kg of mixture. Full burn is about 4.5 GW: Heskestad's height L = 0.235·Q^0.4 (Q in kW) gives about 110 m of open flame. The tutorial average is about 2 MW: L ≈ 5 m.
   - The exit speed: 500 kg/s of flue gas at 900-1,200 K (ρ ≈ 0.45-0.6 kg/m³) through four stacks about 5 m wide (about 10 px at 0.5 m a pixel in flame-frames/b-*) leaves at about 11-14 m/s. 32 m/s would need 2-3 times that flow, or narrower stacks.
   - The flame now is about 30 m tall by eye (b-t+000012). Fix: scale the flame's fuel and rise by burnt/max (rise about 12 m/s at full), and put it out below about 1%. Taste of 20 Dec: "a unit's animation shows them". Right now it shows a number that isn't there.
3. [minor] **It burns before it wakes.** Burning starts at `landed` (accumulator.rs ~793), while the machine is drawn folded and unlit for `wake_s` = 22 s. That can book up to 22 × 1,118 = 24,600 E, about one ship's worth, while the screen shows a dead package in its crater. Start burning at `landed + wake_s`.
4. [minor] **Fuel that can't be burnt.** `best_fuel` asks for the whole second's load (500 kg × burn_mul) of one element before it burns any (accumulator.rs:353). Each element's last few hundred kg are stuck in the bunker. That is kept mass, not lost, but the ship rule (1 kg) still counts it as "fuel waiting". Burn `min(want, stock)`.
5. [minor] **The black hole goes on eating at a full reserve and throws the energy away** (`acc_eaten`, the `min(room)`). Radiating it as heat is physical, but it breaks the furnace's rule of not burning into a full reserve, and nothing shows the heat. Either stop feeding it when the reserve is full, or show the waste heat.

Checked and sound:
- The fuel energies match oxide formation enthalpies: C 32.8, H 141.8, Si 32.4, Al 31.0, Fe about 7.4 MJ/kg.
- The start fuel's oxygen is exactly right for C→CO₂ (20 t of C needs 53.3 t of O).
- The bunker is paid only as fuel burns, so the courier loads stay a picture.
- The feet: 6 buried out of 368, the deepest 1 m. Feet stand on what is under them, as the 20 Dec taste asks. The 30° step limit matches loose rock's angle of repose.

### Proposal
The cap on the tech tree is fine as a game rule, but it doesn't fix finding 1: a higher cap just makes more room to hoard. For the generated ships:
- Keep capacity in proportion to sim-side mass. Today it is 100 GJ / 400 t = 0.25 MJ/kg, about a lithium-ion pack (0.5-0.9 MJ/kg cells), which is a believable figure.
- The cost must stay in the sim: the mass storage ships are made only in the game (game/src/storage.rs:457). If energy ships copy that, capacity would come free.
- Draw size growing as mass^(1/3).
- No better energy per kilogram for big ships unless an upgrade pays for it.

### Challenge
Size storage to the demand that needs it. The reserve has a job only in lump purchases and brownouts. Record the deepest draw-down over the last N minutes, and keep the cap at about 1.5 times that. Build a ship when the cap falls short, and scrap one (giving its mass back) when ships sit unused. That keeps the hull mass in step with the work it does, gives the procedural ships sizes for a reason, and ends the 10,000 t of idle tanks.

### What I'd need to see
- The grid's make/spend split on the dev planet. The reserve sits at 2-41 of 50,000 E from 200 s to 600 s (walk-sheet, ships-wide-600s), so the swarm is in brownout. Is the furnace short of fuel or burning at its limit? If it is short of fuel, the lit flame in flame-frames/b-* is wrong too.
- A run with the first Accumulator on tier 3 or 4 that logs ships built against the reserve, to confirm finding 1.

### Confidence
High on findings 1, 3 and 4 (read from the code, sums shown). Medium on 2: the flame height is judged by eye, and Heskestad's formula is for open pool fires, not stack exits.
