## Art critic: conventional charge's rising cloud as a fluid (round two)

**Verdict:** rework. The drawing code is sound: it goes through the shared painter, the named palettes and the light pass. What it draws breaks four style rules. The cloud vanishes in one frame. From 8 s the cap and the dust column are two separate objects. Its shapes are a ball, then an arch, then balloons. Its grain stays fixed to the screen while the body moves through it.

**Grade:** Real. Science decides what is there at spectacle 0: whether the column still reaches the cap, soot against dust, how fast it rises. I decide how the game draws it: blocks, palettes, painter, light, motion.

What passes: the new code in cine.rs (block under `fluid_smoke`) sets no colours of its own. It uses `p.pal` (SOOT/DUST), FIRE for heat, `look::paint_runs` and `fx::LIGHT`. The cap measures on SOOT: (79,71,66) is exactly SOOT[3], and the other colours are SOOT steps times the lit-from-above shading. Blocks are 1 px (2 m), the ground's grain.

### Findings
1. [blocking] **The cap pops out.** In conv1kt-fluid2-frames the cap covers 5,270 px at 53.25 s and 28 px at 53.50 s. Over the 1.25 s before that it had thinned only from 7,050 px (at 52.0 s). This breaks "nothing pops" (docs/art-style.md:69; docs/explosion-rules.md:313-320). Part of the cap is off the top of the frame, but what is on screen goes in one frame. Likely causes, not checked: the cut `if tt > life + 15.0 { continue; }` (game/src/cine.rs:1018), or `space <= 0 → continue` (cine.rs:1030), skipping `plume::draw` while blocks are still above EDGE. Fix: stop drawing only when the plume draws nothing, not at a set time.
2. [major] **Two objects, not one explosion.** From 8 s a dark SOOT cap floats over a pale DUST cone, and nothing joins them. The gap, measured in conv1kt-l-frames at 2 m a pixel, is 86 m at 14 s, about 190 m at 22 s and about 370 m at 32 s. The cap's soot is 68–104 sRGB and the cone's dust 116–162, with no blend between them. The painted cloud (conv1kt-a) keeps one continuous stem. Rule: art-style.md:67; explosion-rules.md:293. Whether the column should still reach the cap is for science to say [defers to science]. Either way, the cap needs a visible wake or dust drawn up under it, so that both read as one event.
3. [major] **Simple rounded shapes, Benjamin's "weather balloon" ruling (taste 9 Dec).**
   - From 2.5 to 4 s the cap is a circle. Its upper outline radius varies only 6% across 10° sectors (coefficient of variation 0.064, 0.059 and 0.059 at 2.5, 3 and 4 s), so the 1:2:4 lobes don't show.
   - From 8 to 22 s it is an upside-down U with two hanging legs, the same at 100 t (conv100t-i) as at 1 kt, so it reads as a template.
   - From 32 to 53 s it breaks into two or three round balls.
   - The dust column is a smooth candle-flame cone at 8 to 22 s, then an egg at 32 s (my crop stem32.png).

   Lobes need to bulge the outline by 15% of the radius or more.
4. [major] **The grain is fixed to the screen while the body is carried.** Each block's random roll is keyed to the world cell: `gb = hash(seed,i,j)` (game/src/plume.rs:1019) and `g = patch(seed,i,j)` (:1061). With `carry` the whole cloud now moves through those cells. Measured with the camera still (the ground differs by 0.07 levels between frames): the cap's fine texture from 20.0 to 21.0 s correlates 0.256 at zero offset and only 0.107 at the cloud's own 10 px rise. Over 0.5 s the figures are 0.331 and 0.205. So the cloud slides behind a still grain, against "its texture travelling with it" (taste 9 Dec). Fix: hash in the plume's carried frame, `(i - ox/m, j - oy/m)`, with the carry offset added up over time.
5. [minor] **It moves at the fluid's 20 Hz.** In the 30 fps film (20.0 to 21.0 s), 3.2–3.8% of the cap's box changes in each of two frames and 0.0% in the third, every time. At 2 m a pixel that is under a block a step. At 1 m a pixel it becomes a one-block judder (explosion-rules.md:333; art-style.md:65). Fix: draw the plume shifted by `carry*(now - p.t)`.
6. [minor; pre-existing, the same in the painted film] **The crater dust is a box at a coarser grain.** From 1.75 to 8 s it has a flat top and a straight right side, in blocks of about 2 px against the fluid's 1 px (fluid2 frames 2.50 and 6.00; painted 6.00). This breaks explosion-rules.md:241 and :321. The fine fluid now rises straight out of it, so the mismatch shows side by side.
7. [minor] **Little density structure inside.** With contrast boosted, the cap at 14 s is one dithered vertical ramp, light at the top and dark at the bottom. There are almost no darker creases between knots, which is the "subtle changes in density" Benjamin chose it for (taste 9 Dec).

### Challenge
Draw the cap and the column as **one plume with two tracers** (soot and dust) in one fluid grid, instead of `key` and `key2` on separate grids with separate palettes. Each block would take a SOOT or DUST step from the carried soot share, dithered where they mix. Dust drawn into the cap's underside would then show itself, and so would the wake left behind. The join would be continuous whatever science decides the stem does, which settles finding 2 without drawing a stem shape. The inflow under the cap would also tear its outline into lobes, which helps finding 3. It costs a second density field and a larger grid, so it needs timing.

### What I'd need to see
- The end of the cloud filmed zoomed out, with the whole cap in view, to confirm the pop away from the frame edge.
- 1 kt at 1 m a pixel, 30 fps, 18 to 22 s, for findings 4 and 5.
- The ion fluid plume shown alongside at the same zoom, to judge finding 7.

### Confidence
Medium-high. Findings 1, 4 and 5 rest on pixel measurements. Their causes in code are inferred, not traced.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-conv-fluid-2\ (end_strip.png, f2_5.png, cap14_contrast.png, cap32.png, stem32.png, base006.00.png).
