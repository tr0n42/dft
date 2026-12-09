## Accuracy critic: Kinetic strike, tungsten rod (2e9 kg, 15 km/s, L/D 20, 25°)

**Verdict:** rework. All 54 Mt goes off as a point charge at the far end of the channel. That leaves the entry point standing where a 2 km impact crater should be, and 300 to 500 m rubble spires stand for 10 s or more under Earth's gravity.

### Findings
1. [blocking] **The energy is released at the end of the channel, not along it.** Rule 13 (docs/explosion-rules.md:154 on) and kinetic.rs:16-19 say the rod "breaks up and its energy goes off where it stops". The code does that: kinetic.rs:413 puts kt × blast_share in one blast at the stop point. In Alekseevskii-Tate erosion (Tate 1967, J. Mech. Phys. Solids 15:387) the rod erodes at v − u for its whole path and is used up at the hydrodynamic depth, so nothing is left at the end to break up. My numbers: D = 18.8 m, L = 375 m, u = 10.9 km/s, P = 1003 m (424 m down, 909 m along the ground), done in 0.092 s. The energy goes in evenly, about **54 kt per metre of channel**, so the top 100 m alone gets about 5 Mt. Collins, Melosh and Marcus (2005, MAPS 40:817), with a 58 m ball of equal mass at Earth's gravity, give a transient crater 1.66 km across and 590 m deep, and a final crater about 2.1 km across and about 400 m deep. The entry point lies well inside that crater.
   - **Lever 0 (kin-rod-shallow, 1.5 m/px, 20 s):** the ground from the entry to 270 m downrange is within ±30 m of its level at 0.02 s. At 5 s the hole there had been 75 to 200 m deep, and it filled back in.
   - **Wide view (4 m/px, 80 to 120 s):** I matched the 0.02 s frame into the wide view, scaled ×0.375 (match error 3.5 of 255, against 7 to 12 at other scales). The entry is at wide (415, 165), right of the middle and not left as the brief says. At 120 s it is at its original height, with its layers intact.
   - **Fix:** a line source along the channel. Its energy centroid is 212 m deep (λ′ ≈ 8.6), so the crater would be centred near mid-run and would take in the entry.
2. [blocking] **Rubble spires stand far steeper than loose rock can.** rod-earth 10 s: one spire is about 70 m wide and 430 to 510 m tall (wide x 139–157, rows 172–300); a second is 75 m wide and 330 m tall. At 20 s the first is still about 320 m tall and 40 to 60 m wide. Under 9.81 m/s² the top would fall 430 m in 9.4 s, and a column of loose rock fails faster than that. By 120 s the flanks are 25 to 40°, which is right, but for at least 10 s they stand at 6:1.
3. [major] **The impact-crater model never runs for this rod.** kinetic.rs:471 drops it when π·out² > 600,000 cells. Here the strength-regime crater is 920 m, so out is 1380 m and π·out² is 6e6 cells. So the rod's entry ("pushing out and down … along the shaft") is not what's filmed. What's filmed is a buried 54 Mt blast, handled as a chemical charge: Kinetic is not `nuclear()` (charge.rs:95), so it gets CONVENTIONAL_DEEPER 1.3 and VENT_S_CONVENTIONAL. Yet it is drawn glowing like a nuclear blast (sapper.rs:5707). At 15 km/s the shock in the rock is about 590 GPa, which vaporises it. That is vapour, not explosive gas: use the nuclear constants.
4. [major] **The 2 million tonnes of tungsten disappear.** The rod's mass is used only to size things (kinetic.rs:439, 454) and is never put into the world. That breaks rule 3 (explosion-rules.md:31). In the slice it is about 7,000 cells (18.8 × 375 m), which should end up as melt and droplets in the channel walls, the breccia and the crater floor.
5. [minor] **Slumping and the crater don't depend on gravity.** I compared rod-earth (9.81 m/s²) with rod-noair (about 0.004 m/s²) frame by frame. Fewer than 1.3% of ground-band pixels differ, and those are all dust. A slump should take about 50 times longer at the weak pull (time goes as 1/√g), and rock thrown faster than about 6 m/s should leave the body. Also: data/bodies/dev-planet-earth-g.toml:26 gives a radius of 5000 m, not 30 km.
6. [minor] **The trail glows far too high.** It is drawn glowing up to 40 km (game/src/kinetic.rs:24), but the body's air is atmosphere_m = 600.
7. [minor] **The 0.09 s bore fits inside one 0.1 s tick** (economy.toml tick_s), so the rod burying itself can't be seen at lever 0. Nothing is in the ground at 0.1 s; the channel first shows at 0.3 s.

### Challenge
Drop the stop-point blast altogether for v ≫ 3 km/s. Split ½mv² into 8 to 10 equal sub-charges spaced evenly down the channel. Or, more cheaply, put one equivalent charge at the energy centroid (half the depth, half the run) and size its crater by the larger of the Collins and shot-table results, so no cell cap switches the physics off. This is what Tate erosion actually does. It gives the shape Benjamin asked for, out and down along the shaft, without the trough hack (sapper.rs:5182). It also stays right at any size, with no 300,000-cell cliff.

### What I'd need to see
- The wide view at t = 0, to measure the final crater's width and depth against its original ground.
- A blast log of crater_for's wl, wr and dmax for this strike.
- A ground profile along the channel at 5, 20 and 120 s.
- The lever-0 film at 4 m/px.
- The earth-g film with flying rock drawn, to see where the ejecta lands.

### Confidence
High on findings 1, 2 and 4: they rest on code, sums and measured pixels. Medium on the crater's full extent: the downrange edge is outside the wide frame and there is no before-frame for it.
