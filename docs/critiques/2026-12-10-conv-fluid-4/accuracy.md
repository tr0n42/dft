## Accuracy critic: conventional charge's rising cloud drawn as a fluid (trial, `fluid_smoke`)

**Verdict:** rework. The cloud rises the right way, but it ends wrong, and its stem behaves like heavy gas. It goes from opaque to nothing in about 8 s, under a minute after the blast, where a real cloud this size hangs for many minutes.

**Grade:** Real, so science leads at spectacle 0 and spectacle lives only on the lever. `smoke_life`'s real anchor is 1.0, today's value (src/spectacle.rs:75), so what the films show at 0.35 is also what lever 0 shows. Colours and painting are art's.

**What works:** I measured the cap's middle against `thermal_rise` (cine.rs:257). At 1 kt it was 684/819/1000 m at 22/32/45 s, against the model's 639/805/973. At 100 t it was 395/455 m against 381/473, and at 10 kt 1365 m at 32 s against 1350. The model's 1 kt top is 2.16 km. The Beirut blast (0.7 to 1.4 kt) was seen to reach about 1.6 km, with the standard formulas predicting more (Goldstein, LLNL 2020). Hill's vortex (plume.rs:793-811) matches Batchelor: I checked that the flow joins up at the equator and the poles. On mass, an opaque 290 m stem holds only a few tonnes of fine dust, which the crater easily supplies.

### Findings
1. [blocking] **The cloud vanishes on a timer, not by thinning out.** At 1 kt, the cap at 45 s is opaque and 655 m wide. At 52 s the widest row of cloud left is 55 m, and at 55 s nothing is left (r4-1kt-frames, measured with a colour mask at 2.6 m a pixel). At 10 kt it is 1055 m wide at 45 s and gone by 60 s. At 100 t it is broken into holes by 45 s.
   - The cause is cine.rs:1193-1194, a timed fade that starts at about 0.55 of the life (29 s at 1 kt) and cuts holes into the cloud (plume.rs:1242). The comment at cine.rs:1078-1079 ("kept, thinning over minutes: a real cloud stays opaque") says the opposite of what the code does.
   - In real air, only turbulent mixing and settling clear a cloud. A cloud 300 to 600 m across spreads on a time of about L^(2/3) ε^(-1/3), roughly 7 to 10 min with ε about 1e-3 m²/s³. Dust of 20 µm settles at about 3 cm/s (Stokes' law). Glasstone and Dolan (1977, §2.16) put a nuclear cloud visible for about an hour.
   - Raising `smoke_life` will not fix this alone, for two reasons. The plume is dropped 60 s after its last feed (plume.rs:602). Its grid is sized to the scripted life (cine.rs:1096): at 1 kt the grid's top is about 1380 m, and the cap reaches it at about 75 s.
2. [major] **The stem behaves like a heavy gas.** At 18 to 21 s the stem is an opaque pillar about 290 m wide and 620 m tall, half the cap's width (r4-1kt-30fps-frames, 1:1 crop). From 20 s its top sags away from the cap, and by 32 to 45 s it has slumped into a dense teardrop on the ground.
   - Dust weighs the gas down by up to 3.5 m/s² (plume.rs:36 and 434). Under the style's drag of 0.9 per second, dust-laden air sinks at 2 to 4 m/s.
   - The sum: air holding enough dust to be opaque (optical depth about 3 over 290 m, 10 µm grains, about 115 m²/kg) has about 1e-4 kg/m³ of dust. That makes it heavier than clean air by about 7e-4 m/s², 1,000 to 5,000 times less than the code's weight.
   - The stem's updraft is also forced. cine.rs:1153 sets 0.9 to 1.5 times the rise speed along the whole axis for 0.8 of the life. The comment two lines above (1151-1152) says it falls off as the cube of the height. The code's own Hill flow gives U(a/R)³ on the axis: at 22 s that is 0.15 m/s at the ground, against the 17 m/s forced there.
   - Fix: give dust a weight per style (fine dust about 0 for a blast cloud), and drive the stem with `Hill::at` plus an inflow that decays over the first 10 s or so.
3. [minor] **[defers to Benjamin's 9 Dec ruling, cine.rs:184-186] The fade into space begins at 600 m on the Earth-gravity comparison body.** The fade runs from 600 to 1500 m, so by 45 s a 1 kt cap is down to 40 to 67% of its density, while a real one would still be rising, opaque, toward 1.6 to 2.2 km. A cloud needs air to be buoyant, so it cannot rise on "into space". On the body meant for comparing with footage, give the air an Earth-like depth.
4. [minor] **The game's documents state wrong physics.**
   - docs/explosion-rules.md:401-405 says the cloud is "thinned out by about 30 s" at 10 kt; Glasstone and Dolan §2.16 give minutes to stabilise and about an hour visible.
   - docs/spectacle-lever.md:47 says today's `smoke_life` "is not the real anchor", yet keeps real = 1.0.

### Challenge
Make the cloud's ending physical instead of timed. Once the cap's rise falls below a few m/s (about 2 min at 1 kt), stop the solver and freeze its density as a cheap aged cloud. The aged cloud spreads by Richardson's law (σ² growing as ε t³), drops its coarse dust at Stokes speeds, and thins as its column density falls, with no timer. The grid's window follows the cap, or the aged cloud lives outside the grid. This removes the 8 s vanish, the grid edge and the 60 s drop in one move. It likely costs less than today's solver, since an aged cloud needs no pressure or vortex step. `smoke_life`'s real anchor then becomes minutes, and the lever shortens or lengthens from there.

### What I'd need to see
- 1 kt on the Earth-gravity body to 300 s, with the timed fade and the 60 s drop disabled, filmed at 30, 60, 120 and 300 s.
- The same run with dust weight at 0 for the stem.
- Footage timing for a kiloton HE shot's cloud (Minor Scale or Snowball films) to set the real anchor.
- The bench cost of a cloud kept for 5 min.

### Confidence
Medium-high. The measurements and the code are solid. The real cloud lifetime rests on dispersion physics and Glasstone and Dolan for nuclear clouds, not on a measured HE-cloud lifetime.

Sources: [Goldstein, Beirut Explosion Yield and Mushroom Cloud Height (LLNL/OSTI 1688581)](https://www.osti.gov/biblio/1688581); Glasstone and Dolan, *The Effects of Nuclear Weapons* (1977) §2.16; Batchelor, *An Introduction to Fluid Dynamics* (1967) §7.2.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\cine.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\explosion-rules.md, C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\spectacle-lever.md. Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-conv-fluid-4\ (late.png, mid.png).
