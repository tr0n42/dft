## Accuracy critic: Fire as a fluid, stage 1, and the Accumulator's fire

**Verdict:** rework. The flame-temperature hold creates heat that no fuel paid for, and the impact fireball on a Real kinetic strike is hotter and holds more energy than the impact itself had.

**Grade:** The medium serves every kind. The Accumulator is an Invented device, so I rule on the chemistry and the ground. Its kinetic landing is Real, so science rules there at every lever, because the fire puffs are not on the lever (energy_art.rs FirePuff values are fixed; `fire_pour_k` scales fuel but not heat). How it is drawn (the seams and plates) is for art to decide.

I checked: the diff ec7be98..2c7eb8c (smoke.wgsl, pour.rs, mod.rs, energy_art.rs, kinetic.rs), fluid-fire.md §"Revised after the review", taste/accuracy.md, the entry and furnace sheets, and frames 14.217, 14.483, 15.017 and 15.683.

### Findings
1. [blocking] **The flame hold makes energy.** The code sets `heat1 = max(heat1, flame_d)` (smoke.wgsl:586) and writes the result back to the heat slot (smoke.wgsl:649). The next step reads that slot for buoyancy (smoke.wgsl:484-487) and as the burn's `t_now`. So it is not only drawn: it is the gas's real temperature. A cell holding fuel ≥ FUEL_LIT (0.003 kg/m³) is pinned at 2,250 K every step, whatever entrainment, radiation and adiabatic cooling just took away.
   - The sums: 0.003 kg/m³ × 4.5e7 J/kg = 1.35e5 J/m³. Heating gas at constant pressure from ignition (500 K) to 2,250 K takes 3.5p·ln(4.5) = 5.3e5 J/m³, four times as much. The fuel alone could only reach about 730 K.
   - Once a cell is held, its own burning adds nothing (`min(..., max(t_now, FLAME_K))`), so the joules it releases are thrown away and the free hold stands in for them.
   - Volume is unbalanced too. Radiative cooling is counted as contraction (`cooled`, line 585), but the reheat to the hold is not counted as expansion, so every held cell above 1,288 K is a steady sink that draws air in.
   - Fix: hold only in the drawing (a temperature worked out from fuel in smoke_draw), or let the burn pay for heat strictly as q·T/(3.5p) with no floor.
2. [blocking] **The impact fireball is wrong for a 2 km/s strike.** It is poured at 2,600-3,200 K over the air, which is 2,900-3,500 K (energy_art.rs:1805), with the comment "rock vapour and melt-laden air".
   - At 2 km/s, an impactor of 300 kg/m³ gives a peak pressure of about ρv² ≈ 1.2 GPa. Incipient melting of crystalline rock needs tens of GPa (Melosh, *Impact Cratering*, 1989, ch. 3), so this strike makes no vapour and no melt.
   - The hottest gas physically there is the shock-heated air: T₀ = 288 + v²/2c_p ≈ 2,280 K.
   - The energy is also too large. In frame 14.483 the dome measures 350 × 140 px, or 315 m × 126 m. Taken as an axisymmetric half-ellipsoid, that is about 6.5e6 m³ at the held 2,250 K, holding about 3.1e5 J/m³ above ambient, about 2e12 J in all. The impact's whole kinetic energy is ½ × 8e5 × 2000² = 1.6e12 J (0.38 kt), and only part of it goes to heat.
   - The poured fuel is about 55 t: 5 sources × about 3 pours, each 0.015 kg/m³ over a Gaussian volume (π/2)^1.5 × 50³ ≈ 2.5e5 m³. Burned, that is 2.5e12 J of chemistry, more than the impact itself, from "char" that is not debited from the package (§1 rule 3).
   - The code comment says this fireball is "not burning ... drawn as plates", but its fuel is above FUEL_LIT, so it is held and drawn as burning (Lit Seam, frame 15.017).
   - Fix: hot gas at ≤ 2,300 K, from about 20% of the impact's energy at most, plus a dusty cold curtain. Set fuel only from a stated shield char mass taken out of the package.
3. [major] **There is no oxygen budget.** The revised design says "a products quantity stands for the oxygen used, so a rich core starves and smokes" (fluid-fire.md:136), but that quantity was not built.
   - Every cell burns all of its fuel. Richness only slows the rate by 1/(1+rich), smoke.wgsl:429.
   - FUEL_STOICH is fixed at 0.08 kg/m³, the figure for cold air. Hot gas holds T_air/T as much oxygen: at 2,250 K the stoichiometric fuel is about 0.010 kg/m³, so richness is understated about 8×.
   - Result: the belch's 0.06 kg/m³ core is drawn at full flame temperature. A real rich core runs cool and sooty, and burns only where air comes in.
4. [minor] **Soot cooling time is fixed and ignores the soot load.** SOOT_COOL_S is 0.5 s for any load that outweighs dust (smoke.wgsl:575).
   - Optically thin soot: κ ≈ 1,270·f_v·T. For 0.0008 kg/m³ at 1,500 K, cooling takes about 0.3 s, so 0.5 s fits the wake.
   - A thinned wisp with 1e-5 kg/m³ should take about 25 s. Scale the time as 1/(soot·T³).
5. [minor] **Quenched fuel loses mass.** Quench turns fuel into soot at 0.12 kg/kg (smoke.wgsl:459), so 88% of the unburnt fuel's mass vanishes. Condensed vapour or char should keep its mass.
6. [minor] **Stack fuel is made from nothing.** The stacks' fuel (about 2-40 kg/s by the same Gaussian sum) is not taken out of the furnace's feed (economy.toml:273, 500 kg/s at most). It is small, but it should be booked.
7. [minor] **The ignition temperature disagrees with its own docs.** The shader uses IGNITE_K = 500 K. The Source doc in mod.rs (in the `fuel`/`burn` fields) says "over about 650 K". Pick one: hydrocarbon autoignition is about 500-750 K, char about 700 K or more.

The crater stepping is fine. Growth is worked out from absolute time (`q = (now - t0)/t_grow`), so the totals and the final ground are unchanged. Ejecta launches are bunched into 9-tick (0.15 s) batches, which is an error under a metre at these ejecta speeds and can't be seen.

### Challenge
Use the energy-ledger form the revised design itself promises: "energy poured against burnt". Carry one "unreleased heat" scalar per cell (fuel × HC), and spend it only through the burn. Draw the flame's look from fuel and mixing in smoke_draw, not by writing temperature into the sim. That removes findings 1 and 3 together, and gives a bench number (joules released against joules poured) that can be checked each frame.

### What I'd need to see
- The stage-1 bench's "energy poured against burnt" sum for this landing.
- The same landing at `dev-planet-earth-g`, where the hold's false buoyancy will show.
- The heat field (not the drawing) at a held flame's core, for a lean pour against a rich one.
- The blast log line for this crater (t_grow, blast_share).

### Confidence
High on findings 1 and 2, which rest on the code paths cited and the sums shown. The 2D-to-3D volume is my assumption (an axisymmetric cloud). Medium on the stack fuel rates.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\shaders\smoke.wgsl, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\energy_art.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\smoke\mod.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\design\fluid-fire.md
