## Accuracy critic: the energy economy's bones (deltas, producers and consumers, a reserve pool)

**Verdict:** rework. The books leak in one place, the heat sink's pay doesn't follow the heat it removes, and `stall` slows things down without bringing spending into line with income.

**Grade:** invented device. That puts me in charge of conservation, of the books' consistency, and of the heat taken from the ground (that heat is the ground's, so science leads there). The device's efficiency and the size of E belong to spectacle. Note: the working tree changed while I reviewed it (a fabricator draw and a 120 s digestion were added). The line numbers below are from the tree as I last read it.

### Findings
1. [major] **`stall` doesn't balance supply and demand, and a brownout can become permanent.** Bays get `budget = dt * self.grid.stall` (swarm.rs:4095), but a bay's energy is paid in full when the job starts. Slowing the bay saves nothing, so the delta doesn't move. The only per-second demands are upkeep (swarm.rs:4759) and now the fabricator. A brownout is still all-or-nothing (`energy <= 0`), and what it does is lopsided:
   - It halts the flown cutters (cutter.rs:517), the far cutters (far.rs:438), the tunnelers (tunneler.rs:158) and the packet (swarm.rs:4434).
   - Those units keep paying upkeep while halted.
   - The packet's `return` comes before its wear (swarm.rs:4438), so packet drones never age out during a brownout.
   - Slot cutters ignore the brownout entirely, so the outcome depends on which cutter model is running.
   
   On the flown model with a packet of more than 20 (0.1 E/s each, against `base_power` 2), the brownout never ends. That contradicts economy.toml:15 ("so the swarm can always recover"). The fabricator's draw (`share = energy/ask`) can spend the reserve down to 0 just before upkeep is due, so it can start this lock-up. One more distortion: `close_second` puts lump purchases into `spent` (energy.rs:138), so a hauler bought in a short second pushes `stall` back towards 1. **Should be:** `stall` = per-second supply ÷ per-second demand, leaving lumps out. Every per-second consumer works at `stall` and pays `stall` × its draw. A paused unit pays nothing.

2. [major] **The heat sink pays by the tonne, not by the heat.**
   - `freeze_cell` cools a cell from T down to CHILL_K = 300 K (heatsink.rs:69, 271). The heat that removes is m·c·(T − 300 + latent_melt_k), and the sim already holds every one of those numbers.
   - At a flat 2 E/t, magma at its freezing point pays for 1,400c per kg removed. Molten sulfur (the variant materials.rs generates, freezing at 368 K, which is above `min_freeze_k` 350) pays the same 2 E/t for 144c.
   - In usable work (exergy to 300 K) the gap is 868c against 21c: sulfur is paid 42 times too much.
   - The "about 220 E/s" in the proposal holds only for magma at its freezing point. Cells the heat model doesn't track default to fk+300 (heatsink.rs:254), which makes cost 1.5 and the rate **144 E/s** for magma, 373 E/s for molten iron, and 110 E/s for sulfur.
   
   **Should be:** E = k · m · (T − 300 + L). The efficiency k belongs to the device and is spectacle's to set. If you want a second-law look, multiply by (1 − 300/T).

3. [major] **Energy from nowhere: mass coming back from the mother swarm is processed a second time.**
   - On delivery, processing is paid on the whole kg (hauler.rs:551, far.rs:715).
   - Then 25% of it goes into `mother.grown_kg` (hauler.rs:556-559).
   - When the mother swarm shrinks, that mass comes back and earns 12 E/t again (swarm.rs:2076). The grid books this as Processing, which hides it.
   
   It's small, but it breaks "nothing from nowhere". **Should be:** no energy when the mass comes back.

4. [major] **A fixed cap plus the 5×upkeep floor can stop all buying for good.** Lump purchases need `energy − cost > 5×upkeep`, but the reserve can't go above 50,000. The refiner (30,000 E) can never be bought once upkeep reaches 4,000 E/s. Haulers (1,000 E) stop at 9,800 E/s. **Should be:** a floor of min(5×upkeep, a share of the cap), or a cap that grows with upkeep.

5. [minor] **Some energy flows never reach the grid.** Cutter tanks burn cargo at 0.012 E/kg to cover 0.1 E/s each (cutter.rs:345-362, slots.rs:1119-1128). That is real mass turned into energy, but it never shows on the grid. At 10,000 cutters it's 1,000 E/s, against a base of 2 E/s, so the HUD's delta misses the largest flow there is. That contradicts the proposal's claim that every change goes through the grid. Book it on both sides; the reserve sees no net change.

6. [minor] **A sapper-then-freeze loop, closed for now.**
   - A 10 kt charge's melt radius is about 4 m/kt^⅓ (docs/explosions-research.md:327), so 8.6 m, about 233 cells, about 630 t in the slice.
   - Freezing that at 2 E/t returns 1,260 E.
   - A fused charge (about 4,000 E, economy.toml:483) plus the sapper (400 E) costs about 4,400 E.
   - It breaks even at about 7 E/t.
   
   Real physics backs the closed loop: building U-238 from iron costs about (8.79 − 7.57) MeV × 238 ≈ 290 MeV per atom (binding energy per nucleon), and fission returns about 200 MeV. Lock that in a test, so that fuser cost > what freezing a charge's melt returns, at any value of `power_per_tonne`. The 200 kg of starting uranium does return a net +860 E per charge. That is stored fission energy and runs out, so it's legitimate.

Determinism: I checked it and it's sound. The order is fixed, rayon results are collected before they're applied, the grid is saved mid-second, and stall and digestion go into the hash. One nit: `short_total ^ digesting` (energy.rs:152) folds two floats into one hash word. Mix them separately.

### Challenge
Bring in Total Annihilation's actual model now, instead of putting it off: every build draws its cost per second over its build time. Then demand is a rate, `stall` = supply/demand settles the books every second, the 5×upkeep gate and the lock-up in finding 4 go away, and a negative delta gives partial progress instead of a freeze followed by a lurch. With lump costs, `stall` has no energy behind it, and these "bones" would have to be redone.

### What I'd need to see
- Peak upkeep and packet size over a long run without a camera.
- A flown-model test that forces a brownout and checks it recovers.
- A test of the invariant: energy = start + made − spent − wasted − digesting.
- Heat-sink E/s by material on the lava world.

### Confidence
Medium-high. It rests on reading the code and on my own sums. I ran nothing, and the tree was being edited while I read it.
