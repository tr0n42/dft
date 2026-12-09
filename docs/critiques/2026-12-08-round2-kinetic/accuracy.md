## Accuracy critic: kinetic strikes (long rod 25°, slug 45°)

**Verdict:** rework. A 54 Mt rod strike leaves no crater, the ground at the point of impact survives, the energy budget comes to more than 100%, and loose rubble stands at 70°.

**Grade:** Real. At lever 0, science leads on everything here: penetration, crater, energy, slopes. Spectacle may only enlarge named parts above 0. Art decides how things are drawn.

Paths are under C:\Users\bkonen\Downloads\DarkForestTheory-source\. Frames are from the -frames folders: rod at 1.5 m a pixel, slug at 1.0 m a pixel.

The checks that hold: the energies (2.25e17 J, and 8.37e6 kg for 100 kt), the rod's size (18.8 m by 375 m), the bore speeds, the penetration of about 1 km (the rod's measured channel, at 0.3 and 0.8 s, totals about 1,030 m), and the slug's crater width (about 225 to 260 m, against about 320 m if Meteor Crater, 1.2 km from about 10 Mt, is scaled by E^0.29).

### Findings
1. [blocking] **The rod makes no crater, and the ground where it hit survives.**
   - Collins, Melosh and Marcus give a transient crater of 1.66 to 1.71 km (rho_t 2,500 to 2,700, g 9.81). The game's own SHOT_CRATER table, at its scaled depth (424 m / 54,000^0.294 = 17), gives a radius of 1,030 m and a depth of 670 m.
   - What the films show:
     - At 10 and 20 s (lever 0), ground from 350 m downrange to 160 m uprange of the entry (x 400 to 740) stands at its old height.
     - At 160 s (tail), the surface is within about 20 to 45 m of where it was for x 400 to 700, and up to +80 m above it at x 280 to 330. Measured by tracing the sky edge against the -0.5 s frame.
   - Cause:
     - The impact crater is skipped once it exceeds IMPACT_CELLS (src/units/kinetic.rs:471).
     - All 54 Mt is then set off as a point charge where the rod stops, 1 km along its path (kinetic.rs:411-413).
     - That is wrong physics at 15 km/s. Above about 3 km/s an eroding rod is used up along its path (Alekseevskii-Tate steady state), putting in about E/P = 2.2e14 J per metre all the way down. "Stops, breaks up, goes off" is how an intact penetrator behaves below about 2 to 3 km/s. docs/explosion-rules.md rule 13 states the wrong model.
2. [blocking] **Rubble stands far past its angle of repose.** At 160 s (tail-kin-rod-shallow shot-160.00, x 120 to 164) a rubble face rises 123 px (185 m) over 44 px: 70°. Loose rock rests at 30 to 40°. The lever does not cover slopes, so this is wrong at every setting.
3. [major] **The energy budget exceeds 100%.**
   - The impact crater is scaled from the whole ½mv², and then at least a fifth more goes off at the bottom (BLAST_LEAST, kinetic.rs:134 and 505).
   - The slug has 0.2 × 100 kt = 20 kt left over at about 104 m down. That is a scaled depth of about 43, the best depth for cratering, so a second crater gets dug.
   - It shows: at 20 s the slug's crater has two pits (x ≈ 480, down to y ≈ 365, and x ≈ 590) with a mound between them. A 45° impact makes one bowl, and craters stay round down to about 15° (Gault and Wedekind 1978).
4. [major] **The whole target is judged by one cell, 1.5 m under the entry** (kinetic.rs:278-284, 443-452).
   - The slug's channel measures 145.5 m (0.3 s frame, 4x crop). That matches ρ = 1,300 (soil, 147 m), not the beds it actually crosses, which give 102 to 106 m.
   - The crater is then sized on soil (Y 0.3 MPa), giving a transient crater 276 m across. The same code gives 124 to 147 m in that rock. The slug's crater width is right only by accident.
   - The blast also uses a fixed 2,700 for its run along the channel (src/units/sapper.rs:5531): 72 m along the ground against the 104 m the slug actually went. Average ρ and Y over the transient depth instead.
5. [major] **The strength-regime formula has its density term upside down** (kinetic.rs:454).
   - The code multiplies by the projectile's volume, m/δ. In Holsapple's pi_V = ρ_t V/m, the strength term carries (δ/ρ_t)^((2−6ν)/2) ≈ (δ/ρ_t)^0.2.
   - At the same K, tungsten's volume comes out about 10 times too small: (2,700/19,300)^1.2 ≈ 0.095.
   - For the same mass and speed, ice digs 21 times tungsten's volume. In reality tungsten digs somewhat more.
6. [minor] **The crater's lopsidedness contradicts its own source.** KINETIC_REACH (sapper.rs:1170) makes a 45° crater 1.22 times as long downrange and 0.85 times uprange, 1.44 to 1, yet the comment cites "round to about 15°". The ejecta speed factors (kinetic.rs:571) make downrange throws reach 7 times as far as uprange ones at 45°, too strong for a 45° strike.
7. [minor] **The projectile's own mass is lost.** About 2e9 kg of tungsten (about 7,000 cells in the slice) is never put anywhere. That breaks rule 3; it should end up as melt or vapour in the crater.
8. [minor] **The channel is opened only partway** (JET_CELLS, kinetic.rs:68). The rod's channel is open for about 585 m. Past that, the rock is only marked as crushed in place (0.8 s frame), so its volume is never displaced.

### Challenge
Model every hypervelocity strike as a **line charge along its channel**: E/P joules per metre (the rod: about 54 kt a metre over 1 km), fed into the crater machinery the game already calibrated against real cratering shots.
- It conserves energy: the energy is split along the path, never added on top.
- It is correct for an eroding rod.
- It reduces to a shallow point source for a ball (P is about 2.7 diameters).
- It gives Benjamin's "pushing out and down along the shaft" from physics, not by fiat.
- It removes both the IMPACT_CELLS cliff and BLAST_LEAST.
- Check it against Collins: about 1.7 km for the rod, about 0.4 to 0.5 km for the slug in the gravity regime.

### What I'd need to see
- The rod's tail films at lever 0 (30 to 160 s), and the same strike filmed at 4 to 8 m a pixel so the whole 2 km should-be crater is in frame.
- `blast log` lines for both strikes: the sampled ground density, the transient crater sizes, and the blast share.
- The slug on bare granite, and an ice slug of the same mass and speed.
- The slug's dust cloud reaches only about 150 m by 20 s. Its height at 60 s is not shown.

### Confidence
Medium-high. Findings 1 to 3 rest on direct measurement from the frames and on the code. The density claim in finding 4 is inferred from the measured channel length, not from a log. The exponents in finding 5 come from Holsapple's general form as I know it; I could not reach his table online (keith.aa.washington.edu refused the connection).

My scratch crops and overlays are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-kinetic\.
