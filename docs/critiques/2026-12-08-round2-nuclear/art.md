## Art critic: Nuclear charges, ground and air (build as it stands)

**Verdict:** rework. The flash is a flat full-screen sprite that lights rock 300 m down, the fireball leaves bare sky in open pockets, and the surge dust has square holes and floats.

**Grade:** Real. Science leads on what is there at lever 0 (sizes and timings, which I defer). Art decides how it is drawn at every lever, and every finding below is about how it is drawn.

### Findings
1. [blocking] **The flash ignores the light pass, lights through rock and fades smoothly instead of in quarters.** `fx::flash_and_shake` (game/src/fx.rs:244-249) lays one sprite over the whole screen at alpha `f*0.55`. `f` falls smoothly and linearly (game/src/drones.rs:1166-1181), so it never steps in quarters. In nuc-surface-10kt at 0.02 s, a rock pixel about 300 m deep, (200,500), goes from (111,100,62) to (204,196,177). The same happens at lever 0 and lever 1, and in the air burst's 0.02 to 0.8 s frames. The whole cross-section turns pale lavender, so the fireball reads as pastel. Buried blasts already lost this flash for the same reason (drones.rs:1156-1160). Fix: make it a light through `fx::emit`: open sky goes white, rock lights only its 3 m skin (`SKIN_M`), and it fades block by block with `alpha_dither`.

2. [major] **The fireball is cut off by the height profile, not by open cells.** `look::cloud` gets `under`, which is built from `heights` (drones.rs:1218, 1508). Open pockets under lifted ground therefore get no fire. In lever 1 at 0.8 s, about 6,400 px that were rock before the blast show plain unlit sky (119,108,159) inside a white-hot fireball: the lavender pockets under the spires at x 500-700, y 150-200 and x 900-1010, y 250-300. Look rule 12 says gas fills every open gap. Fix: fill open cells under the top line through the gas layer, as `Cavity` does (`rects::put_all_gas`).

3. [major] **The surge dust has square holes and floats.** In tail-nuc-surface-1mt at 30 s there is a clear-sky rectangle with straight edges at x 1193-1239, y 435-472 (about 140×110 m), with trees inside it. A second one is at x 166-212, y 380-440. The likely cause: `walls` decides each coarse flow cell by the one world cell at its middle (game/src/flow.rs:149), and `draw` then drops every block in a solid flow cell (flow.rs:613). One tree or flying rock can blank a whole square. In nuc-air-100kt at 5 s (lever 0), the wind dust hangs 60-135 m over the left hill with sky between it and the ground. That probably comes from the box's height being set from the burst point (flow.rs:95), not from the local ground. Fix: decide walls by the share of open cells in each flow cell, test what to draw against the world cell, and measure height from the local ground.

4. [major] **The 1 Mt base surge at 30 s looks like camouflage speckle, not dust banks.** It runs from the ground to the top of the frame (over 2 km): two tones of dust with hard-edged holes. The code calls this look "confetti" and suppresses it only for an air blast's dust (`ring_mps > 0`, threshold 0.08). A crater's surge keeps the 0.015 threshold (flow.rs:639-643). Rule 14 says surge dust floods along the ground.

5. [major] **A white wedge with a smooth colour ramp at 0.3 s (lever 0).** A flat white area (246,244,240), about 150 m long, sits under a crust line 1 px thick and ends at a hard vertical edge at x=572. At its foot, over 120 px, the colour climbs about 10 steps: (163,157,143), (203,202,183), (217,201,183), (231,229,194), (246,245,208), (246,244,240). Those greenish and pinkish tints are in no palette. The light pass rounds R, G and B into bands separately (fx.rs:657, 844), so each channel steps at a different radius. Fix: band by brightness and scale the light's own colour. What makes the wedge itself I can't say: not shown.

6. [major] **Embers are smooth thin lines.** drones.rs:1630 uses `paint::line`, a rotated quad 1-2 px wide with alpha ramping from 0 (paint.rs:38-58). paint.rs:61-65 provides `block_line` to replace exactly that. For nuclear, embers are on from any lever above 0 and full at the default 0.35 (drones.rs:1606). The flung fire's opacity is also continuous, not in quarters (drones.rs:1565). I could not pick embers out in these frames, so this rests on the code.

7. [minor] **A dotted red loop in the sky.** In nuc-air-100kt at 5 s (lever 0), around x 1040-1260, y 260-400, a closed loop of 1-px red dots about 300 m across reads as an outline circle. At 2 s there are 1-px red strands near the lava. It is probably molten cells in the air drawn a pixel each. That cause is inferred, low confidence.

8. [minor] **The 1 Mt cloud is coarser than the ground.** At 60-160 s its blocks are about 4 px (about 12 m); the ground beside it is 1 px. The 160,000-block cap allows this, but it still clashes with the ground. Its holes also leave rings of cloud, which echo outline circles.

9. [minor] **Lifted ground drawn as vertical smears.** At 0.8 s (lever 0, x 560-720), single-colour stripes 1 px wide and 20-40 px tall stand in for rock. I defer to whoever owns how lifted ground is drawn.

What holds: the fireball, cap, stem and condensation shell go through `look::cloud` and `paint_rows` with `FIRE`, `DUST` and `STEAM`, and opacity dithered in quarters. The condensation shell at 2 s is a ragged band of clumps, not a line. In those parts it looks like the other weapons.

### Challenge
Make the flash a light. One large `fx::emit` pulse, brightest in open space and stopping at `SKIN_M` in rock, banded and dithered, would turn the sky and the rock faces white while the planet's interior stays dark. That keeps one lighting engine and follows "never through rock". It is also more striking: a white sky over a dark planet beats a pale wash over everything. It would remove finding 1 and the pastel cast over the fireball.

### What I'd need to see
- Frames at 2.5, 3, 3.5 and 4 s for both kinds, to check that nothing pops between 2 and 5 s. On the ground, the cloud is gone from the frame by 5 s.
- A view zoomed out to about 6 m/px for the 10 kt ground burst, to see whether the cap and stem read as one event.
- `DFT_HIDE=u` and `DFT_HIDE=a` films of the 100 kt air burst, to settle the floating dust and the red loop.

### Confidence
Medium-high. It rests on pixel samples and crops of the full-size frames, with zoomed crops in out/critic-tmp/art-nuclear/. The causes for findings 3, 5 and 7 are read from the code, not proven.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\fx.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\flow.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\paint.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\cine.rs
