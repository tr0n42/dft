## Accuracy critic: conventional charge's rising cloud as a fluid (round three)

**Verdict:** rework. The rise physics is right, but the drawing throws it away: at lever 0 the cloud is gone at a third of its real climb, and the uniform frame carry lifts the stem's rock dust off the ground as a floating block.

**Grade:** Real, so science leads at spectacle 0: height, timing, rise, persistence and how the dust behaves. Art decides how it is drawn. Benjamin's 9 Dec ruling (quoted at cine.rs:184-186) decides that clouds fade "into space".

**What works:** The cap's height over time matches `thermal_rise`, measured on conv1kt-n (2.6 m/px, ground at y≈590): the cap's top is 570 m up at 8 s, 990 m at 22 s and 1.23 km at 45 s, against cap centres of 300, 640 and 975 m from the code. The rise at 18-21 s is 20 m/s, measured and computed alike. The cap's radius is about 0.24 of its height at 45 s, the usual spread of a rising thermal. The ceiling is right too: at 3.9 kt TNT (Minor Scale's 4.74 kt of ANFO, which is about 0.82 TNT) `thermal_rise` levels off at 3.0 km, and Minor Scale's cloud ran from 1.7 to 4.6 km, a middle of 3.15 km.

### Findings
1. [blocking] **The cloud vanishes at a third of its climb, at lever 0 as well as today.** The cloud lives `45+8·cb` = 53 s at 1 kt (cine.rs:178), fades over 15 s more (cine.rs:1260), and `smoke_life` has real = 1.0 (spectacle.rs:75). In the film only two faint knots are left at 60 s (conv1kt-n, the 60 s frame) and nothing at 75 s. The code's own physics says otherwise: B = 9.81·0.3·4.184e12/(1.2·1005·288) = 3.5e7 m⁴/s², which gives a top of 3(B/N²)^¼ = 2.16 km, reached to 90% at about 310 s. Minor Scale scaled to 1 kt by W^¼ (×0.71) gives a top of about 3.3 km and a bottom of about 1.2 km, at its full height when seen at about 5 min and stable after that. spectacle-lever.md:44 admits that 1.0 isn't the real anchor and keeps it anyway. Fix: give the real end a life of at least 300 s (`smoke_life` real ≈ 6), and let the cloud thin only after it levels off.
2. [major] **The fluid's frame carry lifts everything, the ground air included.** `carry` adds the cap's rise speed to every cell (plume.rs:441-451). The ground stays fixed in the world, so every part of the cloud that isn't fed climbs at the cap's speed: about 34 m/s at 8 s and 11.5 m/s at 45 s. Seen on screen:
   - 100 t at 22 s: the stem has broken, with a 32 m gap.
   - 100 t at 45 s: a bar of rock dust 266 m above the ground with nothing under it.
   - 1 kt at 45 s: a pale rock-dust blob 620-780 m up, detached.

   Real rock dust settles. Stokes gives 0.07 m/s for 30 µm grains and 0.8 m/s for 100 µm. The air under a thermal moves only where the thermal stirs it, and outside the thermal that flow falls off as (a/r)³. The stem should stay on the ground, thin out and settle, with its top drawn into the cap. The same mechanism lifts the six laden "ground runners" (cine.rs:1108-1114): once their load drops below 0.5, after 1-3 s, they ride up with the frame (plume.rs:544-545) instead of running along the ground.
3. [major] **The footage rig can't show the real cloud.** dev-planet-earth-g has `atmosphere_m = 600` (dev-planet-earth-g.toml:31), so the space fade runs from 600 m to 1.5 km (cine.rs:187, SPACE_FADE at :289). Even with finding 1 fixed, the cap centre would pass 1.5 km at about 118 s and be gone, at 45% of the real height. The model also contradicts itself: `thermal_rise` assumes Earth's 10 km troposphere (N = 0.0115, cine.rs:270), but a thermal has no buoyancy above its air. With 600 m of air it would stop and spread at about 600 m, not float on into space. I don't overrule Benjamin's ruling for game bodies [defers to his 9 Dec ruling]. But the rig exists to compare blasts with footage, so give the rig Earth's depth of air (or no space fade).
4. [minor] **Rock in the dirt rain disappears in mid-air, then the streamer climbs again.** A knot's load decays as e^(-t/5) and nothing is drawn falling out (plume.rs:532). Once its load is below 0.5 the knot goes back to being carried up (plume.rs:544). So drawn rock falls, vanishes, and the knot rises as smoke, which breaks conservation in what is shown (explosion-rules §1, rule 3). Make the dropped rock fall out as particles, and don't let an unloaded knot rejoin the frame.
5. [minor] **`smoke_lean` real = 0 breaks the log blend.** `0^(1-s/0.35)` is 0 for every s below 0.35 and jumps to 1 at 0.35 (spectacle.rs:135), so it is a step, not "evenly on a log scale". Use a small real anchor (0.1) or a linear blend.
6. [minor] **Heat share (cine.rs:283).** 0.3 ignores TNT's afterburn: its products burn in air at about 15 MJ/kg against 4.6 MJ/kg of detonation. Twice the heat raises the top by 2^¼, about +19%. This matters for TNT, not for ANFO.

### Challenge
Replace the uniform `carry` with the velocity field of a moving Hill's spherical vortex added on top, centred on `thermal_rise(t)`, radius = the cap's. Inside it the flow is a rolling ring, up the middle at 1.5U and down the sides. Outside it is a dipole falling off as U(a/R)³, so the air near the ground stays still except for an updraft along the axis, which feeds the stem. The rim's roll-over, the stem drawn in under the cap and dust left behind to settle would then come from the flow itself, with no pushers scripted at cine.rs:1158-1193. Along with `fluid_project` (now in HEAD, off), it would keep the drawn smoke conserved too.

### What I'd need to see
- A 1 kt film at lever 0 out to 6 min on a rig with Earth's air.
- Stem frames at 30-60 s after the stem stops being fed.
- Any Snowball or Sailor Hat cloud-height record (I found none).

### Confidence
Medium-high. Code read; pixel masks on 2.6 and 1.4 m/px frames; thermal sums shown. The Minor Scale heights come from a search summary of the LANL dust paper; I couldn't open the PDF myself. ANFO's TNT equivalence is the usual figure.

Sources: [LANL Minor Scale dust cloud](https://sgp.fas.org/othergov/doe/lanl/lib-www/la-pubs/00411797.pdf); [Minor Scale](https://en.wikipedia.org/wiki/Minor_Scale); Morton, Taylor & Turner 1956, Proc. R. Soc. A 234; Batchelor 1967, *An Introduction to Fluid Dynamics* §7.2 (Hill's vortex).

Working crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-conv-fluid-3\ (late.png, early.png, mid.png, t100-22.png, t100-45.png)
