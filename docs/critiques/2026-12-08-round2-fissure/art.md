## Art critic: Fissure charge (100 kt, as it stands)

**Verdict:** rework. The fissure's signature, the crack network, can't be seen at the moment it fires. Its own drawing code uses none of the shared painters and breaks several written look rules.

**Grade:** Invented device. Science leads on the chemistry and the ground, and spectacle leads on the device. Art decides how all of it is drawn, at every lever, and that is what I judge here.

**Note on the evidence:** the sheets' t=0 is when the dart is shot, not when it goes off. The film's 5.00 frame shows the white front knot at the tip and gas at the mouth, which is `FISSURE_DET_S = 5.0` (src/units/fissure.rs:38). So the detonation's own run (det 0 to 2 s) falls between the 5 s and 10 s frames and is **not shown**.

### Findings
1. [blocking] **The cracks disappear once they fill.** At 2.00 s the bores show as dark 1 m lines (out/review/c2-0/fissure-100kt-frames/shot-002.00.png, x 520 to 750, y 225 to 390). By 5.00 s, the instant it fires, they are gone. On the 1,425 crack pixels (screen shake removed, 6 px), 5.00 s is only +3.7/255 brighter than 0.80 s, and the 95th-percentile gain is 0. Cause: once filled, a crack is drawn only as `fx::emit` light and no blocks (game/src/fissure.rs:247-263), and that light doesn't show. The weapon looks as if the rock healed, then the hill slumps for no visible reason. Fix: keep the cracks drawn as blocks the whole time, explosive included.
2. [blocking] **Its own painter instead of the shared ones** (explosion-rules.md:266-277). The gas out of the dart's hole (fissure.rs:557-573), the pool fire (341-355) and the fire flung out of the cracks (463-486) are hand-placed scatters of `cell_block`. None of it goes through `look::cloud`, even though rule 7 names "vent gas". The dust (fissure.rs:186, 439, 452, 460, 577, 591) is `fx::dust`: one square each, growing to 5 blocks (fx.rs:467, 497-500), at opacity 0.4/0.3/0.2/0.1, which is not quarters. Rule 7 asks for `look::puff`, "not one big square". The result breaks three more rules:
   - **Block size changes every frame:** sizes like `(1+1.5r)(1+q)*grid` (fissure.rs:352, 483, 571), with blocks snapped to that size's own grid (paint.rs:194), so blocks jump and land off the world's 1 m grid (rule 13).
   - **Heat re-rolled every frame:** each burning-crack block re-rolls its heat each frame through `bm.seed ^ frame` (fissure.rs:417), so it can jump palette steps every frame. That is blinking, not slow churn.
   - **Opacity not stepped:** none of these blocks uses `alpha_dither` (fissure.rs:425, 547, 317, 354), so opacity isn't in quarters and whole parts dim together (rule 11).
3. [blocking] **Gas drawn to a set shape.** The burning and fuming cracks are drawn along the precomputed `Fissures` path, over everything (fissure.rs:389-431). `gr.open` and `gr.under` are passed in (drones.rs:1343) but never read. Rule 12 (explosion-rules.md:321-332) says gas fills the world's open cells as they are that frame, through `put_all_gas` as cine.rs:914 does. When the roof caves in, this fume stays on the old line over the falling rock. Not shown in the film; the evidence is the code.
4. [major] **Colours from no palette.**
   - The explosive's light: `GEL_FRONT` and `GEL_BACK` (fissure.rs:39-40).
   - The pool blocks: `[0.5,0.52,0.14]*g`, with a smooth per-block tint `g` (fissure.rs:316-317).
   - The bores: `[0.05,0.045,0.04]*g` at alpha 0.88 (fissure.rs:266-267).
   - The driller head: `[1,0.82,0.55]` (fissure.rs:274).
   - The front knot: `[1,1,0.92]`, which is not `FIRE[0]` (fissure.rs:493).
   - Three shock-wall colours (fissure.rs:534).
   - Five different dust browns, none from `DUST`.

   The explosive needs a named palette (a `GEL` palette in look.rs).
5. [major] **The dart is a smooth vector line.** It is drawn with `line()`: a rotated quad with a colour gradient (paint.rs:38-53). Its trail fades from alpha 0 to 0.7, and its head is a 4 px `dot_px` off the grid (fissure.rs:164-166, 180). `block_line` (paint.rs:67) exists for exactly this. At 0.80 s, pixels on either side of the hole column (x 628 and 630, y 224-235) are in-between greys of the rotated line.
6. [major] **One plume, three block sizes, and the cap floats.** The plume over the hill comes from the vent pool's own charge, drawn by the shared beats (cine.rs). I found where each colour change falls along x and y:

   | Part | Changes fall on | Block size |
   |---|---|---|
   | Stem (20.00 s, both levers) | x mod 4 = 0: 5184 of 5609 | 4 m |
   | Base puff | 2 m grid | 2 m |
   | Ground | — | 1 m |

   Cause: `block_m` sizes the stem as a square of `grain_r` (look.rs:123-131, cine.rs:993-995), but the stem is thin, about 6,000 cells against a 60,000 budget. At 10.00 s the cap hangs about 30 m above the top of its stem at both levers, so it reads as two things, not one explosion.
7. [minor] **Shock walls** are blocks 2 m thick (`thick`, fissure.rs:513) beside 1 m cracks, and each wall fades evenly as a whole by `(1-q)²`. Not shown.
8. [minor, defers to science] **Caved beds drip.** At 10 and 20 s the tan beds hang down in 1 px vertical streaks (shot-010.00.png, x 520 to 660, y 330 to 400). They read as dripping paint, not rock breaking into blocks, which explosion-rules.md:427-429 says was fixed.

What works: everything goes through `fx::emit` for light, and the crack fire uses `FIRE` and `FUME`.

### Challenge
Make the cracks part of the world from the moment they are bored. The simulation would open the crack cells as it bores, and the game would draw the explosive, fire and fume as gas in `gr.open` cells: through `look::paint_rows` and the gas layer, with a named `GEL` palette, as the buried blast's gas is drawn. That fixes findings 1 to 4 with one painter. The cracks stay visible, fill and burn where the ground really is open, and move with it as the roof caves in. The fissure becomes recognisably itself, and is drawn the way the other weapons are.

### What I'd need to see
- A sheet timed from the detonation (5.02, 5.1, 5.3, 5.8, 6.5 and 7.5 s), and one of the filling (2.5 to 4.6 s).
- Two frames 1/60 s apart mid-run, to confirm the flicker.
- The same event zoomed in to about 0.25 m a pixel, to see the off-grid blocks.
- A tail sheet for the fissure (none was given).

### Confidence
Medium-high. Findings 1 and 6 rest on measurements from the full-size frames. Findings 2 to 5 and 7 rest on the code as it stands, because the detonation itself isn't in the films.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-fissure\.
