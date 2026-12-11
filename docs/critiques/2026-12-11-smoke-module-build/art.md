## Art critic: the smoke module (build)

**Verdict:** rework. Three art rules break in the films. Smoke is drawn over rock in squares the size of the solver's cells. Smoke appears as smooth discs and concentric rings. Each block is coloured by a lottery between two palettes, which reads as salt-and-pepper speckle.

**Grade:** a mix: nuclear and conventional are real, the ion cannon is fiction. Whatever the grade, I decide how the smoke is drawn: blocks, palettes, light and motion. How much smoke there is, and where it goes, belongs to science and spectacle.

### Findings
1. [blocking] **Smoke is drawn over rock, and the ground shows through square holes in the smoke.**
   - **Evidence:** in swarm-1mt-frames/shot-020.00.png the top of the left hill (about 30 px, about 90 m) is covered by smoke. A rectangle with straight edges shows the hills and the sky in their original colours. At 60 s a rectangle of smoke with straight edges sits over the rock on the right. My crop is out/critic-tmp/art-smoke/sw-compare.png, comparing the frame at -1 s with 20 s and 60 s. The ion film shows the same thing on a smaller scale: there are slivers of sky between the smoke and the ground (ion2-ground.png).
   - **Cause:**
     - game/src/smoke/mod.rs:540-543 decides ground or air once per solver cell, which can be 2 to 512 m. A cell counts as air unless 3 of its 4 sample points are in rock.
     - smoke_draw.wgsl:123 throws away blocks by that cell, not by the world's own blocks.
     - The ground map is only refreshed every 2 s (mod.rs:521).
     - The smoke is drawn at depth 15.005, above the ground at depth 4.
   - **Rules broken:** art-style §2 ("light never shines through rock"), §4 (effects "take the ground's real shape that frame") and explosion-rules §2.12.
   - **Fix:** decide which blocks are ground in the drawing, at the world's block size (`look::grid_m`), from the world's current copy of the ground.
2. [blocking] **Smooth discs and outline rings.**
   - **Ion beam:** at 2 s it sits in a flat brown disc about 400 px across, about 800 m (ion-frames/shot-002.00.png). Its edge is a clean circular arc. At 30 s another round blob is still there (top of the frame).
   - **1 Mt:** at 5 s and 10 s it sits in a grey disc about 207 px, about 4.1 km (1mt-005.00.png and 1mt-010.00.png).
   - **Concentric bands:** inside the 1 Mt disc the hot smoke shows clean bands: white, yellow, orange, red, dark red, then a pale ring (1mt-5-core.png). The ring is FIRE's last step (0.38 grey) set against SOOT at about 0.31-0.34, which makes it an outline circle. The cause is smoke_draw.wgsl:155: colour follows heat, with only 0.15 of the grain mixed in.
   - **Rules broken:** §1 (no smooth circles, no outline circles), and the 9 Dec ruling that a plume reading as one simple rounded shape is a finding ("weather balloon").
3. [blocking] **Two palettes mixed block by block, a speckle far bigger than one step.**
   - **Cause:** smoke_draw.wgsl:149-161 gives each block either SOOT or DUST at random, weighted by each one's share.
   - **Evidence:** in two-1kt-lever1 at 2.2 s I sampled the speckled blocks: SOOT at 0.36 sits next to DUST at 0.56-0.63, a jump of 4-5 DUST steps. In the 1 Mt cloud at 90 s, pale DUST blocks are scattered through flat SOOT (1mt-90-zoom.png).
   - **Rules broken:** §1 ("dithered a step either way"), §7 ("not as speckle shimmering in place"), and look.rs:162's record of Benjamin's "polka dots".
   - **Fix:** blend the mix into one palette step, or choose the palette in patches a few blocks across (`look::patch`).
4. [major] **The beam's light in its smoke is gone, and the module ignores the shared light map.**
   - **Code:** when the module is on, plume.rs:1123 returns before plume's beam-light and `fx::LIGHT` code runs. smoke_draw.wgsl reads only the module's own sky light.
   - **Evidence:** in ion-frames/shot-012.00.png the beam passes through the smoke and not one block changes colour (ion12-beam.png). The fireball and lava light none of the smoke either.
   - **What it breaks:** this undoes the 9 Dec ruling (light on a medium is shown by the medium's own blocks) and §2 (one light pass).
5. [major] **Two fireballs.**
   - **Evidence:** the module's banded hot core sits behind `look::cloud`'s mottled fireball, and their edges don't line up (1mt-5-core.png).
   - **Rules broken:** §4 "one explosion, not parts", and the 10 Dec ruling against anything drawn over the fluid as a separate body.
   - **Fix:** while the module's heat is over 900 K, either it or the fireball draws, not both.
6. [major] **Flat silhouettes with marbled bands, and no visible variation in density or light from above.**
   - **Code:**
     - Opacity uses 8,700 × soot × 30 m (smoke_draw.wgsl:143), which saturates, so the inside of every cloud is fully opaque: see ion-frames/shot-030.00.png, where it looks like flat paint.
     - The lighting moves the colour along SOOT, whose six steps only run from 0.27 to 0.38, so a lit top can't be seen.
     - The colour dither comes from smooth 40 m noise rather than each block's own roll, so the colour steps form marbled contour lines (l1-3s-zoom.png and ion12-beam.png).
   - **Rulings it misses:** 9 Dec ("subtle changes in density") and §2.6 (top a step lighter, applied after the palette whatever the palette).
7. [minor] **Drawn above drones and thrown rock.** Depth 15.005 is above the drones (14 and 15) and the flying chunks (13.8), so anything flying inside smoke disappears (explosion-rules §2.8).
8. [minor, defers to science] **The 1 kt blast at lever 0 has almost no smoke.** At 6 s it is a lone tilted slab with straight edges (l0-6s-zoom.png).

What works: every colour I sampled is an entry of FIRE, SOOT or DUST, built from look.rs (mod.rs:341). Opacity stays in quarters, and the blocks sit on the world's grid at `grid_m`. Between the 1/60 s frames of the 10 kt film, at most 162 pixels change from one frame to the next, so nothing pops.

### Challenge
Keep the solver's grid for the physics only. Draw the smoke from the same inputs every other effect uses:
- the world's open or rock map at the size of the drawn blocks;
- the `fx` light field;
- `look`'s rules for choosing a palette and lighting from above, taken from look.rs rather than copied.

The coarse cells explain findings 1, 2 and 6. They are the right scale for the pressure solve but the wrong scale for the picture. If the drawing reads the world and the light at the world's own block size, the smoke will look as if it was always part of this game.

### What I'd need to see
- A 1/60 s frame sequence across one of the module's 3 s grain restarts. The two noise patterns swap block by block over 1.5 s, and that may shimmer.
- A close-up of drones and thrown rock flying through smoke, to see whether they stir it.
- Two frames of the 1 Mt crater taken 2 s apart, to see the smoke against ground the blast has just dug.

### Confidence
High on findings 1-4 (seen in crops at full pixel size and traced to code lines). Medium on finding 6, since how strong the effect is depends on the tuning numbers.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-smoke\ (sw-compare.png, 1mt-5-core.png, 1mt-5-edge.png, ion2.png, ion12-beam.png, l1-2s-zoom.png, l1-3s-zoom.png, 1mt-90-zoom.png).
