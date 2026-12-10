## Art critic: conventional charge, rising cloud as fluid (round three, 9ce732c)

**Verdict:** rework. The cloud is drawn well up close: blocks, grain, light and motion all follow the style. But in the second half of its life it comes apart into separate flat shapes, and its soot is drawn mostly outside the SOOT palette.

**Grade:** Real, so science decides what is in the cloud (soot, rock dust, how it rises) at lever 0. I decide how it is drawn: blocks, palette, painter, light, motion, and whether it reads as one body.

What passes (I checked these):
- **Block size.** Blocks fall on a 1-to-2-pixel rhythm. 14% of rows and columns repeat, which is what 3 m blocks at 2.6 m a pixel should give.
- **Grain moves with the cloud.** In the 30 fps frames the cap steps up exactly 1 px every 3 to 4 frames, and the leftover difference drops once you allow for that shift.
- **Light** comes only through `fx::LIGHT`.
- **Opacity** is in quarters, and the cloud uses the one painter, `plume::draw`.

### Findings
1. [blocking] **In its second half the cloud reads as a stack of parts, not one cloud.**
   - 1 kt (conv1kt-fluid3-frames, 28–40 s): the lower stem comes loose as a smooth spindle floating above the ground.
   - 1 kt, 36–53 s: a pale DUST cushion hangs under the cap with clear sky between them (n045 crop, about 25 px = 65 m gap). It then shrinks away on its own.
   - 1 kt, 54–60 s: all that is left is two round balls about 45 px (117 m) wide, about 100 px apart (conv1kt-n 60 s).
   - 100 t (conv100t-j, 32–45 s): two dark ovals with a pale smear under them. At 45 s it reads as a face.
   - Rules broken: "One explosion, not parts" (art-style.md:67), "One body" (art-style.md:109), and the weather-balloon ruling of 9 Dec.
   - Cause in code: every dust-tracer knot (stem ring, cine.rs:1113, load 0.6–0.9; dirt rain, cine.rs:1239, load 0.7) gets `cf = 1 - min(2·load, 1) = 0` (plume.rs:538). So the dust is never carried at all: it stays put in the world while the cap rises, and that is what makes the cushion.
   - Fix: carry dust in proportion, for example `cf = 1 - load²`, so it lags the cap and drips from it rather than parking under it. Also don't stop feeding the stem at 0.6 of the life (cine.rs:1203) while the cap is still drawing it up.
2. [major] **The cloud's shapes are flat, rounded discs.**
   - Late in life the rim lobes are flat fills inside a dithered fringe. Brightness varies by only std 3.1 to 3.7 (out of 255) inside a lobe, against 8.3 in the 22 s cap and 26 in the rock beside it (1 kt 50 s lobe; 100 t 32 s ball).
   - That is the "soft disc" art-style.md:15 forbids, and it loses the "subtle changes in density" Benjamin chose this system for (9 Dec).
   - The whole outline is smooth too. A rough measure (radius at 72 angles, minus its own smoothed curve) gives about 6% of the radius for the fluid cap at 4 s and at 22 s, against 13–15% for the painted cap (conv1kt-a 8 s and 14 s). At 2–6 s the cloud is a round ball (early.png).
3. [major] **The soot is drawn outside its palette.**
   - The lit-from-above shade multiplies colours in 0.07 steps (plume.rs:1135–1136). That step is bigger than one SOOT step (about 6%), and `tone: 0.68` (cine.rs:1251) already starts near SOOT's dark end.
   - Measured: 40% of the 22 s cap, and 92–98% of the late lobes, are darker than SOOT's darkest step (69,56,51), down to (49,45,42). SOOT's two lightest steps cover under 1% of the cap.
   - So the colour comes from the multiplier, not the palette. That is the overrun SOOT was made to end (look.rs:99–102). Rule 6 allows "a step or two" darker; this is four or five.
   - The cap is also browner than the painted cloud's neutral grey: red minus blue is 16–21 here, against 6 in the painted cap (97,92,89 and 81,77,75). The switch changes the cloud's colour, not just how it moves.
   - Fix: shade by palette steps (move q along SOOT, clamped at FIRE's darkest smoke), and set the tone so lit tops reach SOOT's lightest step.
4. [minor] **Dust salt on the soot rim.**
   - 25% of cap knots are dust-tinted (cine.rs:1133). Dust and soot are switched by a dithered threshold (plume.rs:1122), so the rim gets single pale DUST blocks: 200 of about 5,000 pixels in the 22 s rim, about 7 SOOT steps lighter.
   - That breaks "dithered a step either way".
   - Rim and stem blocks also re-roll at each fluid step: 10–17% of pixels change per 20 Hz step. Most changes are clustered (only about 14% stand alone), so this reads as boiling more than twinkling. I can't rate it from stills.

### Challenge
Fade the late cloud as one body, from its edge inward, instead of letting the fluid's leftover density decide the ending.
- What happens now: the rim's two vortex cores and the parked dust keep their density while the middle drains, so the last 20 s show the fluid's skeleton (cushion, balls, face).
- The change: in `draw`, find which blocks belong to the main mass that frame (a cheap flood fill on the coarse grid). Thin small pieces cut off from it and the outer rim first, and open holes across the whole body as the fade deepens (rule 5, "breaking up from the edge into holes").
- Why: the cloud would end as one shrinking, ragged sheet whatever the fluid does underneath. This is purely a drawing decision, so it is mine to ask for. It also stops future kinds (buried, kinetic) from each ending in their own strange pieces.

### What I'd need to see
- Frames every 0.25 s from 55 to 75 s at 1 kt, to show whether the two balls fade or pop at the end of the extended life (cine.rs:229).
- A 30 fps clip of the stem's base and the cap rim at 1:1, to judge the re-rolling blocks.
- The ion plume's cap colours measured the same way, to see whether the shade's overrun is new with SOOT.

### Confidence
Medium-high. Findings 1 to 3 rest on pixel measurements of the given frames and on code lines at 9ce732c. The roughness figures are rough (crude sky threshold). Finding 4's motion needs the clip asked for above.

Crops and contact sheets are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-conv-fluid-3\ (late.png, t100.png, n045.png, z50mid.png, diff.png).
