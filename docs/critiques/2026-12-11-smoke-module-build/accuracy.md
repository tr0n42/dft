## Accuracy critic: the smoke module (build)

**Verdict:** rework. A real kind's headline number is wrong: the 1 Mt cloud rises to about a third of Glasstone's height. The module also loses or makes matter in several places, including on every frame that takes no step.

**Grade:** nuclear, conventional, buried and kinetic charges are graded **real**, so at spectacle 0 science leads on their smoke, dust, heat and air fronts. The ion cannon and the fissure charge are fiction, so there I hold only conservation and the ground's dust. How any of it is drawn I leave to art.

Checked and found right: the Kinney-Graham overpressure and positive-phase fits (mod.rs:134-147), the Rankine-Hugoniot speeds (mod.rs:151-156), and the 10 kt front moving air 1 km away by about 20 m (I get u = 100 m/s, t+ = 0.53 s, u·t+/e = 19.5 m). The buoyancy form g(1 − Ta/T) suits a constant-density solver.

### Findings
1. [blocking] **The 1 Mt cloud rises to a third of the real height.** Glasstone and Dolan Table 2.12 gives 3.2 km at 18 s, 6.4 km at 42 s, 9.7 km at 66 s and 16 km at 150 s. The brief's own readback is 2 km at 30 s, 3 km at 60 s and 4 km at 90 s. In 1mt-frames/shot-120.00.png (20 m a pixel) the top is about 110 px, 2.2 km, above the ground. The heat put in is not short: about 2.6e15 J, some 60% of the yield. The likely cause is the entrainment model (smoke.wgsl:201-213):
   - `r_loc = clamp(0.25·z, 4h, …)` ignores a thermal's virtual origin. A 1.1 km fireball starts about r₀/α ≈ 4.5 km below the ground, so at 30 s the real radius is 1.5-2 km, against 512 m in the code. It over-entrains about 3-4×. The rate also depends on the grid's rung, not on the cloud.
   - The heat that entrainment removes feeds `expand` as contraction, so an entraining cloud pulls in on itself. Entrainment from outside the slice should add volume: about +2α|w|/R divergence in the slice, with concentration falling at 3α|w|/R.
2. [blocking] **Sources poured on a frame with no step are thrown away.** gpu.rs:161 `continue`s past the frame, and its source list is never kept. Callers scale what they pour by the frame's time (drones.rs:1366, 1379; mod.rs:433). Above 60 fps most frames take no step, so at 144 Hz roughly half of all smoke, dust and heat never enters. The amount depends on the machine: matter is lost.
3. [blocking, seen in code, not in the films] **The air turns unstable on weak-gravity bodies.** smoke.wgsl:182-185 fixes Earth's lapse rate (6.5 K/km) but uses the body's own g/cp. Wherever g < 6.5 m/s² (the dev planet's g is about 0.02), rising air gains heat over the air round it: `heat -= (g/1004 − 0.0065)·w·dt` grows for any upward motion, even in clear air. The lapse should be no more than g/cp (for example 0.0065·g/9.81). The tropopause should scale with RT/g. Dust's fall speed `settle` (0.6 m/s) should scale with g too (Stokes).
4. [major] **Matter is not kept.**
   - When the ground mask changes, smoke in ground cells is zeroed (smoke.wgsl:214-221).
   - `max(v,0)` (smoke.wgsl:585) makes mass when the Courant number goes past 1. At fast-forward a step can be 0.056 s, which happens on a 2 m grid at 36 m/s.
   - Grid edges make mass when air flows in: `at()` clamps, so the edge cell's flux into itself is upwinded from its own value.
   - Dust can never cross into the ground, because faces next to ground are closed (smoke.wgsl:553). It piles up in the lowest cells. The design (§9) says it is "deposited at the ground and counted".
   - Entrainment scales dust and soot by `mixr` (smoke.wgsl:202-205). So the "smoke mass the same to five figures" readback cannot hold with entrainment on. Say what that run had switched off.
5. [major] **Energy is made when hot gas mixes.** Heat is carried as excess kelvin per volume. Real energy per volume goes as (1 − Ta/T). Mixing equal volumes of +4000 K gas and air gives +2000 K in the code. The true answer is about +250 K: by mass the hot gas is 6.7% of the mix. Carry the density deficit (1 − Ta/T), and set the heat from a fraction of the yield, not a temperature cap (`max(heat, w·heat)`, smoke.wgsl:175).
6. [major] **A nuclear burst pours about 26,000 t of soot, out to twice the fireball's radius.** That is 0.01 kg/m³ × (π/2)^1.5 r³ (drones.rs:1371). The Gaussian's tail to 2r (smoke.wgsl:163) is opaque out to its cutoff (8700·3.4e-6·30 m gives τ 0.9). That is the hard 4 km grey dome in 1mt-frames/shot-005.00.png. A burst over bare ground has no carbon to make soot: its cloud is soil dust, NOx and condensed water. The ion's 800 m disc at 2 s (ion.png) looks like the same thing, smoke placed rather than carried. I didn't trace its source.
7. [major] **The drag from moving bodies has no physical size.** The drag rate is worked out for an 8 m cell (mod.rs:414 `h = LADDER[1]`; air.rs:218 `/512`). It is then applied over a radius of 2h_grid. The momentum given to the air ranges from about 0.4× (2 m grid) to about 1600× (128 m grid) for the same drone. So `mover_wake`'s "real 1" is not real.
8. [major] **There are air fronts on airless bodies.** drones.rs:1340 checks only `!bm.buried`. The comet and the metal asteroid have `atmosphere_m = 0`, but a surface charge there still raises ground dust and shoves smoke. Gate it on the body's air, as `air_m > 0` gated the old surge.
9. [major, medium confidence] **Conventional charges make almost no cloud at lever 0.** The heat goes in for 0.1 s over 26·kt^⅓ m: about 2.3e10 J, 0.5% of 1 kt. The detonation products and their afterburning hold tens of percent of the energy. In two-1kt-lever0-frames/shot-010.00.png there is a puff of about 25 px (65 m). Morton-Taylor-Turner gives about 0.7 km for that heat, against about 2 km for a third of the yield.
10. [minor] **The fireball cools at one rate for every yield.** `cool_s` = 3 s for all yields, toward a floor of 1000 K over the air. Glasstone's t_max = 0.0417·W^0.44 s spans 20× between 1 kt and 1 Mt.
11. [minor, defers to art] **Concentrations are inflated to suit a fixed 30 m line of sight.** With 30 m (`smoke_depth`), clouds are filled at about 20 g/m³ where real ones hold 0.1-1 g/m³, so the kilograms stop meaning anything.

### Challenge
Keep a ledger for each blast. Put a fraction of the yield in as buoyancy, about a third for nuclear and 20-40% for chemical charges. Take the lofted dust from the crater's own ejected mass. Carry the density deficit as the heat field. Then model entrainment as a positive divergence at 2α|w|/R, with R measured from each cloud's own spread rather than from height. The rise then follows from energy, and Table 2.12 becomes a test that passes or fails, not a number to tune toward.

### What I'd need to see
- The 1 Mt readback at lever 0, with entrainment off and with R taken from the cloud.
- Total smoke mass against poured mass at 60 and 144 Hz, and at 10× game speed.
- A blast on the comet.
- The source of the ion's disc.
- A minute-long film of a 1 kt conventional charge at lever 0, measured against Sailor Hat or Minor Scale footage. I found no cloud height for Minor Scale, so that number is open.

### Confidence
High on findings 2-8: code read and sums shown. High on finding 1's gap from Glasstone (Table 2.12). Medium on its cause and on finding 9.

Sources: [Glasstone and Dolan 1977, ch. II, Table 2.12](https://bkardell.com/effects-of-nuclear-math/html/chapter2.html); [DTRA PDF of Glasstone 1977](https://www.dtra.mil/Portals/125/Documents/NTPR/newDocs/NTREReport/Glasstone%201977%20-%20The%20Effects%20of%20Nuclear%20Weapons.pdf); [Minor Scale](https://www.Wikipedia.org/wiki/Minor_Scale).

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\shaders\smoke.wgsl, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\smoke\mod.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\smoke\gpu.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\air.rs
