## Accuracy critic: the smoke module (design proposal)

**Verdict:** rework. Its main promise, that shocks push smoke, is cancelled by the solver it proposes, and the claim that "SI units give real cloud speeds" does not hold for a 2D slice.

**Grade:** The smoke of the nuclear, conventional, buried and kinetic blasts is graded real, so at lever 0 science leads on rise, spread, the shove a shock gives, settling and mass. The ion and fissure smoke is fiction, so there I hold only conservation and consistency. How the smoke is drawn (proposal §7) is art's call.

### Findings
1. [blocking] **The pressure projection removes pulses and expansion.** §4 makes the wind divergence-free with 40-60 sweeps of a pressure solve. But a ring pushing smoke outward (§5 "pulse") is divergent flow by definition. So is a fireball swelling, and so is heat added at constant pressure. The projection takes each of these out on the step it is put in. Benjamin's "smoke churning next to another explosion is unaffected" would still be true.
   - **Fix, either of two:** (a) a low-Mach solver with a divergence source, ∇·u = S. For heat, S = (γ−1)q/(γp). For a passing front, S = −(1/ρc²)∂p/∂t. (b) Apply the pulse as a velocity that only carries smoke and is never stored in the projected field.
   - **The real size of the shove at lever 0**, from the Kinney-Graham overpressure and positive-phase duration, a 1.8× surface factor and Rankine-Hugoniot wind (sums done in Python):
     - 10 kt: smoke 1 km away moves about 20 m out; 5 km away, about 4 m.
     - 1 Mt: about 85 m at 5 km; about 45 m at 10 km.
     - 10 Mt: about 200 m at 10 km.
   - The negative phase then takes part of that back. Anything bigger is a spectacle part that has to be named on the lever (e.g. `smoke_shock`). The proposal names none.
2. [major] **The overpressure history isn't there to use.** §5 says the pulse takes "the overpressure history (the sim's `AirFront`)". `AirFront` (src/units/sapper.rs:712) holds arrival times only. The sim has overpressure (`kinney_graham`, sapper.rs:970) but no phase durations and no negative phase. The Kinney & Graham (1985) duration fit, scaled as W^(1/3), needs to be added.
3. [major] **A 2D slice is not a 3D cloud, so "SI units give real speeds" is false.** A planar grid simulates line thermals.
   - An axisymmetric 3D thermal slows as w ∝ 1/z. A line thermal slows only as z^(−1/2). Rising tenfold in height, the real one slows tenfold; the 2D one slows 3.2-fold.
   - With 2D's inverse cascade and vorticity confinement, both rise speed and inner churn will come out wrong, whatever the units.
   - §6 drops CHURN/ROLL but is silent on SPREAD (plume.rs:51), the only stand-in for entrainment today.
   - The proposal needs a stated out-of-plane entrainment/dilution term and a test against measurements: Glasstone & Dolan Table 2.12 (1 Mt cloud top about 3 km at 30 s, about 7 km at 1 min) and Scorer's thermal law w ≈ 1.2√(g′R).
4. [major] **Buoyancy has no stated g and no stated form.** Today's LIFT is a fixed 13 m/s² × min(heat,2) (plume.rs:38, 883), the same on dev-planet (3 m/s²) and earth-g (9.81). The module must take the body's own g, the same g as `real_gravity_m_s2` on earth-g. Buoyancy should be g(1 − T_a/T), which is capped near g. The Boussinesq form gΔT/T_a gives 10 g for a 3000 K fireball.
5. [major] **No atmosphere.** Real clouds stop rising where the stratification stops them: a 1 Mt top near 20 km at about 10 minutes (Glasstone Fig. 2.16). They do not stop when a cooling timer runs out (COOL_S 9 s today). §4 needs the ambient density and temperature profile and adiabatic cooling of rising gas. Whether that sky is drawn is a separate question (the air-thickness decision).
6. [major] **Mass is not kept.**
   - Semi-Lagrangian/MacCormack advection does not conserve mass.
   - 50 Jacobi sweeps on 256² barely touch the largest-scale error: the slowest mode falls by about 1 − π²/2N² per sweep. That leftover divergence piles smoke up or drains it, and it also starves the afterwinds.
   - "Dust falling out" has no destination, and today's THIN_S (70 s) simply deletes dust.
   - **Fix:** flux-form (finite-volume) transport of smoke mass, multigrid pressure, and fallen dust booked against the sim's lofted mass. Fading should come only from dilution. Smoke crossing the outer border must go into the parked-cloud list.
7. [major] **The fixed step does not survive the game's speeds.** SPEEDS goes up to 300× (game/src/sim.rs:14). "Never skipped" means 300 steps a frame. The design needs a stated rule there: a parametric cloud, or capped steps that keep the clock true.
8. [minor] **The clipmap's reach.** At 2 m/px it reaches ±8 km from the camera's middle, and about half of that is rock below the ground. A 1 Mt top passes 8 km at about 70 s. The levels should be anchored on the sky, and parked clouds should go on rising by Glasstone's curve rather than freezing.
9. [minor] **Movers can overstate their push.** "Velocity given to the air it sweeps" should be the body's real drag impulse, ½ρC_dAv²·dt, spread over a cell. A 2 m drone must not set a 40 m cell moving. Collective drag of the ejecta curtain is real and should stay.
10. [minor] **The clock diagnosis is half right.** out/perf/clock.txt shows the smoke advancing 0.97-1.02 game s per second, at a steady 3-frame cadence. The "fast forward" look is mostly scale: cell-scale eddies moving at cloud speeds. The pace of the 10 Mt close scene is a real problem (perf/stress2.csv `list`: plume_lag 0.31 s, 0.59 s on the movie lever, not the 0.22-0.31 s §2 quotes). A fixed step alone won't cure the look; finding 3 will.

What works: one fluid that everything acts on, so interactions need no pairing code, and SI units throughout. That is the right shape.

### Challenge
Treat the slice as what it is, a cut through 3D clouds. Give the module one physically grounded out-of-plane term: each column mixes in ambient air at a rate α·|w|/r, with α ≈ 0.25 (lab thermal entrainment) and r the local cloud half-width. Then tune nothing else until the cloud-top-versus-time curve and the fireball rise speed (about 100 m/s at 1 Mt) match Glasstone. That single term fixes three things at once: the rise law, the visible fade by dilution, and the heavy, slowing look Benjamin asked for on 10 Dec. None of them would need set churn.

### What I'd need to see
- Cloud top and width against time at 1 Mt on earth-g, 0-120 s, beside Table 2.12.
- A smoke tracer row hit by a 10 kt front at 1 km, with its displacement measured.
- Total smoke mass over 10 min.

### Confidence
Medium-high on findings 1-2, 4 and 6, which come from the code and standard CFD. Medium on the displacement figures: they rest on the TNT-based Kinney-Graham fits, applied to nuclear yields within about a factor of 2.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\critiques\2026-12-11-smoke-module-design\proposal.md, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\units\sapper.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\sim.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\perf\clock.txt, C:\Users\bkonen\Downloads\DarkForestTheory-source\perf\stress2.csv
