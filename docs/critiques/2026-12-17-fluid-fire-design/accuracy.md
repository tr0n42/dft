## Accuracy critic: fire as a fluid (design proposal)

**Verdict:** pass with changes. One medium with additive energy is sound physics. But the reaction as written has no local oxygen, no flame-temperature cap and no optical depth, and it makes visibility come from "burn" rather than from glowing particles. Each of these will draw fire that real chemistry doesn't make.

**Grade:** Real for conventional, nuclear and kinetic. Real physics, never built, for antimatter and ion. Invented device for the machines and cutters. So I lead on the chemistry, the energy and what glows and why, at lever 0. How a glow is drawn (steps, palettes, dither) I leave to art.

### Findings
1. [blocking] **"Rich in CO and H2" fits none of the game's charges as stated.** The charges are in data/economy.toml:444-466.
   - RDX (C3H6N6O6) detonates, by the Kistiakowsky-Wilson rules, to 3 H2O + 3 CO + 3 N2. That leaves about 0.38 kg CO per kg. It burns as a near-invisible blue CO flame, worth about 3.8 MJ/kg (roughly 0.6 times the yield), and makes no soot.
   - The Al/O and Mg/O slurries are exactly stoichiometric (0.5293 = Al's share of Al2O3; 0.603 = Mg's share of MgO). They have zero afterburn fuel. Their light is oxide smoke at about 3000-4000 K: white.
   - TNT (not in the game) would leave about 0.43 kg CO and 0.185 kg solid carbon per kg, about 10 MJ/kg of afterburn. That is where black smoke and orange flame come from (docs/spectacle-lever.md:77-78 already says this).
   - Fix: take fuel, soot and products from each charge's recipe. "Oxidizer carried in the source" must be zero for all three, or the fireballs afterburn in vacuum.
2. [major] **There is no oxygen field, so starvation can't happen.** The proposal tracks only fuel and burn (proposal.md:41-45). The oxygen is "the air's share by its density" (:51), which is unlimited in every cell. A rich core then burns as fast as its edge, and "more soot when oxygen-starved" never fires. Carry one more quantity: mixture fraction, or products. Alternatively, cap each burning cell at its fuel's adiabatic flame temperature in air. That is about 2,250 K for hydrocarbons, about 2,380 K for H2, and about 1,250 K for wood (data/life.toml:125). Without that cap, a fuel-dense cell can pass 3,000 K and be drawn white (the clamp allows δ up to 0.98, smoke.wgsl:534).
3. [major] **Visibility must come from particles, not from "burn".** Flame light is incandescent soot, oxide or dust: emissivity scales with particle load times path. Lean H2 and CO flames are barely visible in daylight. As written (:62-64), an RDX afterburn and a hydrogen fire (data/burning.toml:69-71) draw opaque orange. Use emission = (soot + dust + oxide) × Planck(T).
4. [major] **T⁴ cooling needs optical depth, and it doesn't end flames.**
   - Air at constant pressure holds about 3.5p ≈ 3.5×10⁵ J/m³, whatever the temperature. Sooty gas with κ ≈ 0.5 /m at 1,500 K loses about 5.7×10⁵ W/m³, a time constant of about 0.5 s. That is real.
   - Clear air has κ ≈ 0, so it barely radiates.
   - A km-wide fireball is optically thick: only its skin cools. Per-cell T⁴ cools it from the inside in seconds.
   - At 600 K the T⁴ rate is 2.5% of the rate at 1,500 K. Tips go out because fuel and soot are used up, not by radiation (claim at :60).
   - Fix: use κ ∝ soot plus a thick-cloud limit, and keep the calibrated `smoke_cool_s` (mod.rs:1116) for nuclear.
5. [major] **A burn rate taken from resolved vorticity depends on the grid.** |ω| ≈ U/L falls as cells grow (0.5 m to 512 m ladder). The same charge would burn at different rates depending on which grid claims it, and that depends on the view. That breaks the 14 Dec ruling ("outcomes must not depend on where the camera is"). Use the fireball's own turnover rate (U/R), or a sub-grid term.
6. [major] **Additive joules need the air's pressure and the source's 3D volume.**
   - ΔT/T = E/(3.5 p V). The module knows only a vacuum flag (mod.rs:1116), not the air's pressure, and with p → 0 the result is undefined.
   - E must be spread as a sphere's density, E/(4/3 π r³). Spreading it as a slice's area per cell is wrong.
   - Done right, it gives Glasstone's altitude scaling for free: r ∝ p^(-1/3).
   - Only the energy left as heat goes in. For nuclear that is roughly 15-35% of the yield, not the blast or thermal pulse. Otherwise 1 kt expands to ΔV = 0.286E/p ≈ 1.2×10⁷ m³ (r ≈ 140 m), against Glasstone's 1 kt maximum of about 55 m (from 1 Mt at about 870 m, scaled by W^0.4).
7. [major] **Expansion would be counted twice.** EXPAND already follows from the change in heat: dV/V = dδ/(1−δ) (smoke.wgsl:484-490). If the reaction adds expansion as well as heat (:54-55), the volume and the energy are both double-counted. Put the heat in before line 490 and add nothing else.
8. [major] **The lever parts must not add fuel or energy.** `fire_size` and `fire_life` (:113-114) must act on emission and drawing thresholds. If they work by injecting more fuel, they break "energy budgeted at every lever".
9. [minor] **Burning ground's fuel and energy must come from the mass the sim burns.** Use cells burned per second (sandbox.rs:1305-1313) × kg × heat of combustion (wood about 16 MJ/kg), not the count of burning cells per 8 m patch (sim.rs:611-618).
10. [minor] **Fluid flame must stay drawing only.** A GPU fluid lighting plants makes outcomes depend on the machine, and replays break (CLAUDE.md, record/replay). Close that open choice (:115-116) as "no".
11. [minor] **Antimatter at lever 0 glows as hot air,** the same black-body air plasma as a nuclear fireball. A separate PLASMA hue is spectacle. Nuclear clouds also turn reddish-brown from NO2 (Glasstone and Dolan 1977, §2.21-2.22).
12. [minor] **The entry sheath is not a flame.** At 2 km/s the stagnation temperature is v²/2c_p + T ≈ 2,300 K: orange at most. The X-15 at a similar speed showed no glowing sheath. Use an energy source at drag power, plus ablator fuel if the shield chars, not `flame()`.
13. [minor] **Combustion steam is invisible until it condenses.**

### Challenge
Drop "burn" as a drawn quantity. Make glow = particle load × Planck(T), with a thick-cloud limit, using particles the module already carries plus an oxide share.
- Nuclear dust, TNT soot, white Mg-oxide light, an invisible H2 flame and a dark RDX afterburn would all fall out of one rule, with no per-kind palette.
- The hand-over to smoke that "still reads as a fireball breaking up over a grey ball" (open since 12 Dec) goes away, because the smoke is the same particles cooling.

### What I'd need to see
Stage 1's bench, with numbers:
- per-charge fuel and energy totals, poured against burned (MacCormack is not conservative);
- 1 kt fireball radius and glow life, against Glasstone and against measured HE fireballs;
- the same charge on two grid sizes, to show the burn rate doesn't depend on the grid;
- a vacuum shot, with no afterburn.

### Confidence
Medium-high. It rests on the stoichiometry from the game's own charge recipes, the module's shader (smoke.wgsl:370-547) and standard radiation figures. My HE fireball sizes are not checked against a measured record.
