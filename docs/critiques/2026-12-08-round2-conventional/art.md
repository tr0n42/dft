## Art critic: Conventional charges, buried and on the ground (10 kt, levers 0 and 1, tail)

**Verdict:** rework. The fireball, cavity gas and surge use the shared painters and named palettes. But the drawing in drones.rs that belongs to the charge alone breaks three written rules: it draws thin anti-aliased lines, washes the whole screen with light (rock included), and draws an outline ring through solid rock.

**Grade:** Real. Science leads on what is there at lever 0, but art decides how everything is drawn at every lever (art-style.md §6: "never whether they are made of blocks"). So the lever cannot excuse any finding below.

### Findings
1. [blocking] **Embers are smooth thin lines.** drones.rs:1626-1630 draws each ember with `paint::line`: a rotated strip 1-2 px wide, off the grid, fading from alpha 0 to 1. Lever 0, surface, 0.8 s (crop of x 360-560, y 0-90): pale yellow streaks with soft tails. At lever 1, 2 s, a rain of dozens of them fills the sky on the right. This breaks art-style.md:15-17. paint.rs:61-67 already offers `block_line`, written because of this exact fault. Use it, or `look::puff`.
2. [blocking] **The flash is a veil over the whole screen.** fx.rs:246 draws a sprite of the whole window, colour (1.0, 0.97, 0.9), alpha f×0.55 with no steps, over everything. Lever 0, surface, 0.02 s: rock 300 m down at (300,450) goes from mean RGB (34,37,35) to (115,113,106), and the sky from (122,113,153) to (153,145,168). The light skips the light pass and lights rock that should stay dark (art-style.md:31-34). Lever 1 is worse (alpha about 0.31). Send it through `fx::emit` instead.
3. [blocking at lever 1, faint at the default] **The buried shock ring is an outline drawn over solid rock.** drones.rs:1389-1442 draws it in hard-coded colours (no palette) with alpha that isn't in quarters. Lever 1, buried, 0.02 s: a closed, faceted ring about 190 px (95 m) across with a band 6-10 px wide, over untouched strata. This is the "outline circle" fault named at explosion-rules.md:237-240. At lever 1, ring_k = 0.45 × 3.5, so it is fully opaque.
4. [major] **A sky-coloured gap around every rock face.** Buried, lever 0, 5 s, rows y=120-192, x 520-800: runs of 4-10 px (2-5 m) of lilac sky between the fume and each spire or ground face. The likely cause (medium confidence) is flow.rs:599-610: it skips a whole fluid cell (box/200 m, several metres) if that cell is solid, rather than checking the world's cell. The gas then looks cut out and pasted on, which breaks the rule that gas fills every gap (art-style.md:57-58). Test each drawn block against `open` instead.
5. [major] **The cavity gas is twice as coarse as the ground.** cine.rs:543 asks `block_m(.., 60_000)`, which gives 2 m blocks at 0.5 m/px. Buried, 0.8 s (crop x 580-640, y 40-90): the gas column is in 4×4 px blocks beside rock in 2 px grain. This breaks explosion-rules.md:241-247. Raise the budget or start from `grid_m`.
6. [major] **Ground on the move loses its grain.** Surface, 0.3 s, row y=130, x 470-580: a smooth ramp 180→161→184 with a hard vertical edge, where before it varied 117-180 every few pixels. Buried, 0.3 and 0.8 s: the dome is drawn as flat vertical streaks 1-3 px wide and 20-60 px tall. The fault is in the code that draws moving ground (live.rs or air.rs, not identified), but it is on screen at the blast's headline moment.
7. [major] **Rock in the air is drawn as rotated squares.** Surface, 2 s, x 410-540, y 140-170: tilted dark squares. air.rs:1-4 turns them on purpose. This breaks "no rotated shapes that aren't on the grid" (art-style.md:16). It is shared by every kind.
8. [major] **The swarm's lights blink.** drones.rs:1651 switches alpha between 1.0 and 0.35 three to seven times a second. "Nothing pops, nothing blinks" (art-style.md:68).
9. [minor] **Colours and blocks outside the shared system.** Green sparks [150,255,90] (drones.rs:1149). Vent dust [120,92,60] (drones.rs:1702). Five different hand-picked warm light colours (drones.rs:1359,1381; cine.rs:343,488,932). The `block` helper (drones.rs:1190) snaps to pixels, not the world grid, and its alpha isn't in quarters (flung fire uses 0.95×alpha).
10. [minor] **Trees in the blast break into dashed lines.** Buried, 2 s, x 75-210: trunks are spaced blocks with gaps, not one contiguous piece.

What works: the fireball (FIRE palette, ragged, in steps), the fume cloud (it samples exactly as FUME[0] and FUME[1]), and the condensation shell in STEAM.

### Challenge
Take the charge-only drawing out of drones.rs (1348-1655: flash, ring, flung fire, embers, lights) and make each piece a beat in `cine::recipe`, drawn by look.rs. The flash would be an `fx::emit` beat, so it lights the sky and the ground's face but not the strata. Embers would use `block_line` with FIRE. The rock's shock would be its own cells stepping one dither step lighter inside the band, not a ring painted over them. explosion-rules.md:359-363 already says a kind should be "a recipe of beats". Every finding above except 4-7 comes from the one place that skips it, and fixing it there fixes nuclear and kinetic too.

### What I'd need to see
- The buried 0-0.3 s at lever 0.35, to see how strong the ring is at the default.
- 60 fps frames for 0-1 s, to judge pops and blinking (the lights, ember fade, the fireball turning to smoke between 0.1 and 0.3 s).
- What the dark red-brown disc at the charge is (about 36 px, RGB about (51,38,38), still there at 160 s), with the material shown.
- A 0.1 m/px close-up to confirm the cause of the halo.

### Confidence
High on 1-3, 5, 8 and 9: code and pixel measurements agree. Medium on 4 (cause inferred from code) and 6 (source file not pinned down). Low on 10.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-conv\
