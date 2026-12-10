## Art critic: buried charge and fissure smoke/dust as fluid smoke

**Verdict:** rework. The fissure's dust works. The buried charge's base surge was made worse: it is now a flat pill of a second palette at twice the grain, sitting beside the fluid. And a shared change to plume.rs lets sky light through rock in every shaded fluid cloud.

**Grade:** the buried charge is real and the fissure is an invented device. Either way I lead on how it is drawn: blocks, palettes, painters, light, motion. What is there (how high the dust goes, how long it hangs) belongs to science, and I defer to it on that.

**Evidence gap:** in out/crit7/bur-fluid-frames, every frame from 4 s to 40 s is a 1×1 black image. For the buried fluid run I used bur-1-gif-frames (0 to 30 s). Its end (30 to 40 s) is not shown.

### Findings
1. [blocking] **Sky light now passes through rock.** At plume.rs:1481 a solid cell's density went from 1e3 to `1.0 + ld[k]`, and the attenuation is kx = 10/max(nx,ny), about 0.042 a cell at 240 cells (plume.rs:31, 1437). On the dust plume's grid of roughly 6 to 9 m cells, 100 m of bare rock still lets about 55% of the sky light through. The change covers every `shade_steps` plume, so the surface blast's cloud is hit too (cine.rs:1319). That breaks art-style.md:35 and the 4 Dec ruling. The code comment says "a deep overhang still shades", and that is false in magnitude. Fix the tree's shadow column some other way: let plant cells dim the light like smoke while rock stops it, or bring sky light in over a narrow cone so a thin occluder casts only a short penumbra.
2. [major] **The surge is a flat, soft-edged pill.** In bur-1 frame 8 s, 71% of a 135×60 m box in the surge's core is one colour, (153,143,128), which is FUME step 1. Around it are flat bands at 0.75 and 0.5 opacity: a soft disc built from quarter steps (full-008, foot12). The cause is flow.rs:581. FUME has 3 steps, and q ≈ 0.45 ± 0.12 almost always lands on the middle one, so there is no per-block dither (rule 2). The painted surge (bur-0, 8 s) had dark lumps and several steps. Its 0.5–1.0 alpha bands (flow.rs:592) make contour rings. In frame 2 s (f2z) the burst reads as a rounded rectangle with a flat top. Late on (surge-026) it breaks into flat cut-out rectangles at one opacity. Under taste 9 Dec ("subtle changes in density") and 10 Dec ("sprites drawn over the fluid sim"), this is the look he rejected.
3. [major] **One blast, two materials.** The vent cloud is DUST (dustplume.rs:106) at 2 m blocks (grid_m, 1.33 px). The surge beside it is FUME at 4 m blocks (flow.rs:454 sizes by the whole view: √(0.5·1920·1080/150000) = 2.6 m, rounded up to 4 m, so 2.7 px). In frames 8–12 s the surge's paler grey and coarser stair edge make a visible seam against the plume. This breaks rule 10 (one explosion) and art-style.md:72 (one painter for smoke and dust). The comment at flow.rs:579 claims "one body with the cloud over it", and the frames refute it. It is also inconsistent with the surface conventional blast, whose fluid cloud is SOOT with a DUST tracer (cine.rs:1319). Here the explosive's own gas has no SOOT at all.
4. [major] **Not fast in.** Cloud top over the crater: painted run at 0.6/1/2 s is y 516/500/476, about 100/130/165 m. Fluid run is y 545/541/537, about 60–70 m. That top is the surge pill, and nothing rises. The fluid's vent cloud reaches about y 483 only at about 12 s (gif frames). From 0 to 2 s the dome burst and the jets have no silhouette (§7, blockout first). Bring the burst in at the painted version's rate by pouring hard over its first second. vent_fluid's t_burst is clamped to at least 1 s and is shared out over 8 small pours (drones.rs:2048).
5. [minor] **The surge hangs in the air.** At 12 s its flat underside is about 40 px (about 60 m) above the downslope (foot12), against rule 14. The painted version does the same, so this predates the commit, but fluid mode keeps it.
6. [minor] **Vent dome, 6–12 s.** It is one smooth half-disc combed with concentric streaks (z-012, spin.png). Taste 9 Dec (weather balloon) applies. It tears into fingers only after 15 s.
7. [minor] **Possible pops, from the code (not shown at 4 fps).** Once the dome bursts, the painted gas above the ground is cut the instant `after > 0` (cine.rs:851). The painted version fades it over about 2.5 s, and the pour only starts a frame later because fluid_dt returns 0 on its first call. The vent's pour rate also drops 4× in one frame at t_burst (drones.rs:2048).
8. [minor] **Overlapping patches.** Patches join only within 420 m (dustplume.rs:18-19) but each grid spans about 1400 m. Any dust spread wider than 420 m starts a second plume that overlaps the first, which is the double-drawn "dark box" the comment describes. Not shown at this size.

The fissure (fis-1, 5.5–14 s) follows the rules. It is DUST in 1 m blocks, dithered across 4 or more steps, lit by the pool's glow through its own blocks, passes behind the trees, and tears into chaotic fingers by 14 s, as the 9 Dec ruling asks.

### Challenge
Put the base surge into the dust fluid instead of restyling flow.rs. plume.rs already walls its fluid with `open`, so the surge's dust would flood over the ground in the same fluid as the vent and the skirt. That gives one painter, one grain, one palette (SOOT with a DUST tracer, as the surface blast uses) and one sky light. Findings 2, 3 and part of 1 would disappear, and art-style.md:72 would hold for real. If flow.rs must stay for speed, draw its density through plume's colour and shading path so the two can't drift apart.

### What I'd need to see
- The buried fluid sheet re-shot past 2 s, out to 40 s.
- 30 fps frames from −0.1 to 2 s round the dome burst (findings 4 and 7).
- An overhang or cliff beside a fluid cloud, with the old and new `dens` (finding 1).
- A fissure with reach over 450 m, or a 1 Mt buried charge (finding 8).

### Confidence
Medium-high. Findings 2 and 3 rest on pixel counts and code. Finding 4 compares two different runs; the ground is at a similar y in both. Finding 1 rests on code and arithmetic, with the cell size estimated.

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-burfis\ (f2z.png, z-008.00.png, foot12.png, surge-026.00.png, early.png, fis10.png, fis14.png)
