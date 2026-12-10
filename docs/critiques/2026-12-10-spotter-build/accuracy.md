## Accuracy critic: the spotter drone (build)

**Verdict:** pass with changes. The drone hovers where the brief's numbers put it (measured 348 m over its ground against h = 345 m). But the rule that places it ignores the incoming path and the debris, and its laser never checks for rock in the way.

**Grade:** this is a made-up machine. Spectacle leads on the device itself (its hull, its hover, its speed). I lead on what physics does around it: straight lines (the beam, the rod's path, the laser), ballistic debris, the air blast, and the timing of the real kinetic strike at spectacle 0. Device-only points are marked as deferring.

### Findings
1. [major] **The angle where it switches sides is the drone's own elevation angle.**
   - The code puts the drone uprange when the strike comes in at 35° or steeper (units.rs:1690), at d = max(2.5·reach, 220) and h = 0.55d + 40 (units.rs:1691-1693). Seen from the spot, that places it 31° to 36° above the horizon (220 m: 36.2°; 555 m: 32.2°).
   - So an incoming strike at 35° to 38° flies straight through it. For a 1 kt rod (reach 100, d 250 m, h 177.5 m) the path at d is 250·tan35° = 175 m, which is 2.5 m from the drone's centre; the hull reaches +10 to −16 m.
   - At 0.1 kt and 35°, the path is at 154 m against a drone at 161 m.
   - Just below 35° it jumps downrange, which is exactly where docs/destructive-toybox.md:68 says shallow strikes throw their rock.
   - Fix: pick the side and the height together, with at least 15° between the drone and the incoming path. For strikes at 45° or shallower, go uprange and above the path: the uprange side gets little ejecta in oblique impacts (Gault & Wedekind 1978, *Proc. Lunar Planet. Sci.* 9). For steeper strikes, go downrange, where nothing comes in, and ejecta is near-even all round at those angles.
2. [major] **It hovers inside the ejecta's reach.**
   - Ejecta leaves at about 45° (Melosh 1989, *Impact Cratering*, ch. 6). So any point below 45° elevation within ballistic range is swept by the ejecta curtain. At 31° to 36° the drone is in that zone.
   - Kinetic, 1 kt at Earth's pull (my sums): the crater radius is about 64 m (Collins, Melosh & Marcus 2005, eq. 21, for an iron ball at 10 km/s). To reach the drone at (250 m, 177 m) a piece needs at least 69 m/s, which in Housen-style scaling is about 18% of the crater's ejecta. A piece at 100 m/s passes the drone's height 3.5 s after impact, while it is still lingering (t_end + 3 s).
   - Ion, the film's beam: the drone sits about 555 m out. I ran a Monte Carlo on pulse_out's speeds and angles (ion.rs:250-260, k_spray = 1 at 0.35). About 2.5% of the blobs thrown its way cross its 28 m-tall body. At 19 a pulse, 25 pulses, that is roughly 12 molten blobs through an unreacting drone per 20 s beam.
   - The close sheet at 20.5 s shows a blob 37 m from it (125 px at 0.3 m a pixel).
   - Invincible is not the same as letting matter pass through it. Fix: hover above the ejecta cone (60° or more above the horizon), or let pieces splash off the carapace.
3. [major] **The laser goes through rock and trees.**
   - units.rs:1805 draws a straight block_line from the emitter to `s.ground`, never testing `solid`, although `solid` is in scope (units.rs:1674).
   - The drone looks down at 31° to 36°, about the steepness of a settled crater wall (30° to 40°). A second strike into a fresh crater, or a beam into its own shaft, will draw the laser through the rim.
   - In out/spot/rings-frames/shot--01.00.png it already passes through two canopies and a trunk. It clears the crest by only about 8 m (crop measured at 0.3 m a pixel).
   - Fix: step along the line, end it at the first solid cell, and move the drone to a place with a clear view.
4. [minor] **The strike is still and silent as the blast passes it.** Not shown: no kinetic film.
   - At about 306 m from a 1 kt surface burst, the overpressure is of order 10 psi (70 kPa) with winds over 100 m/s. That is scaled from the 1 Mt surface-burst ranges in Glasstone & Dolan 1977, ch. 3, by cube root; medium confidence.
   - The drone holds its 1.5 m bob throughout. A jolt or a drift when the shock reaches it would be honest.
5. [minor] **The lead time is short for a real strike.**
   - The lead is 4 s (blast.rs KINETIC_LEAD_S) and lasing lasts 2.4 s. The descent from 100 km altitude at 8 to 10 km/s alone takes 10 to 20 s, so at 4 s the rod is already about 35 km up.
   - Real laser-guided bombs are lased for about the final 10 s ([Air University](https://www.airuniversity.af.edu/Portals/10/ASPJ/journals/Chronicles/neuenswander.pdf); [Wikipedia, laser-guided bomb](https://en.wikipedia.org/wiki/Laser-guided_bomb); low confidence on the exact figure).
   - docs/destructive-toybox.md:59 ("on its way for seconds") understates this too. That is fine for the test panel; a lever-0 call-in should be 10 s or more.
6. [minor, defers to spectacle] **The dive is very fast.** It drops 600 m with smoothstep easing over 1.6 s (units.rs:1703). That peaks at 560 m/s (about Mach 1.65 in Earth air) and 6·600/1.6² ≈ 1,400 m/s², about 143 g, without a sound or a trail.

Works: the drone is where the code says (eye 290 px × 1.2 m above its ground in s1-frames/shot-000.00.png), the laser is hidden behind dense dust as it should be, and nothing blocks its view in this film.

### Challenge
Place the drone by physics instead of by a fixed ratio. From the spot, cast two cones: the ejecta cone, 45° above the horizon all round, and the incoming path, ±15°. Put the drone above the ejecta cone (about 60° elevation) on whichever side the path isn't, and check that the laser line is clear of `solid`. One small function handles every weapon, angle and crater, and stays right on a 30 km planet, where ballistic debris travels far: g ≈ 0.023 m/s² for rock of density 2,700. The fixed 2.5 × reach guess can't.

### What I'd need to see
- A kinetic strike, 1 kt and 10 kt, at 36°, 34° and 60°, on dev-planet-earth-g, in a wide film: is the drone in the rod's trail or its ejecta curtain, and does it react to the blast?
- A second strike aimed into a fresh crater, to see whether the laser crosses the rim.
- The ion beam at 1 PW (r_base grows about 3.7× with power while the hover distance stays put): does the plume reach the drone?

### Confidence
Medium-high on 1 and 3: they are geometry from the code's own constants. Medium on 2: it uses scaling laws, plus the code's spray speeds for the ion. Medium-low on 4 and 5.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\units.rs (1687-1696, 1805), C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\kinetic.rs:35-36, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\ion.rs (211-212, 250-260), C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\blast.rs (KINETIC_LEAD_S). Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-spotter\.

Sources: [Air University](https://www.airuniversity.af.edu/Portals/10/ASPJ/journals/Chronicles/neuenswander.pdf), [Wikipedia, laser-guided bomb](https://en.wikipedia.org/wiki/Laser-guided_bomb), [FAS on laser-guided bombs](https://man.fas.org/dod-101/sys/smart/lgb.htm).
