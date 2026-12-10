## Art critic: conventional charge's rising cloud drawn as a fluid (commit 233b009, fluid_smoke=1)

**Verdict:** rework. The whole cloud's opacity drops a quarter at a time in a single frame, which breaks "nothing pops". The cap is lit from below rather than from above. The silhouette settles into two matching balls at every yield.

**Grade:** Real. Science says what is there (soot cap, dust stem, how long it lasts). At every lever I decide how it is drawn: blocks, palettes, light, motion. Size and duration at lever 0 are not mine to judge.

Blocks and palettes pass. The cap is on the grid, 1 to 2 px blocks at 2.6 m a pixel. 99% of its opaque pixels are exact SOOT or DUST steps: 14 colours in the 22 s cap, `r7-1kt-frames/shot-022.00.png`. Debris inside it carries the ground's own colours.

### Findings
1. **[blocking] The whole cloud's opacity steps at once.** plume.rs:1419 caps every block's opacity at 0.75 once `p.fade` drops below 0.7, then at 0.5 below 0.4. `alpha_dither(0.75, gb)` with gb between -0.5 and 0.5 always rounds to 0.75, so no block is dithered. I counted the cloud's exact-palette pixels (only fully opaque blocks are exact). Between 33.50 s and 33.75 s they go from 27,345 to **0**. Between 44.75 s and 45.00 s the cloud's area drops from 15,273 px to 9,502 px as it steps to half opacity (r7-1kt-frames). The same happens in lever0 at 38 s and 10kt at 45 s (0 opaque blocks). This is the four-step dimming of the whole cloud that explosion-rules.md:316-320 forbids (Benjamin, 3 Dec). Fix: multiply `fade` into `a` before `alpha_dither`, or rely only on the holes breaking up from inside (line 1304).
2. **[major] The underside is lighter than the core, so the cloud is lit from below.** Mean brightness by row through the 1 kt cap at 22 s: top 86, core 62, underside 70-75. Lever 1 at 45 s: the top band is SOOT's two darkest steps, the same as the body, and the band at y 240-260 is lighter (79/87). The cause is plume.rs:1350, which lifts dust up to 4 ladder steps *after* the sky shade adds at most 2 steps darker (line 1337), so rising dust cancels the shadow. This breaks explosion-rules.md §2.6 ("underside a step or two darker").
3. **[major] The silhouette is two matching balls ("a heart"), or at lever 1 one smooth ellipse.** In 100t at 14 s the two crowns' tops are 3 px (4 m) apart, with a 27 px (38 m) notch centred between them (`shot-014.00.png`). The same shape shows in 100t at 8-30 s, 1kt at 30-38 s and lever0 at 30-38 s. In lever1 at 45 s the cap is a clean ellipse on a vase-shaped stem. The lopsided start in cine.rs is gone by 8 s. This is the "weather balloon" ruling (9 Dec), and §2.10 says "never a mirror image".
4. **[major] The stem is a glass cone with blobs in it.** The stem's outer veil is a half-opacity scatter of blocks with straight edges. Its right edge runs 666→689 px over 150 rows (100t at 22 s) and 662→703 over 170 rows (1kt at 22 s), within about ±3 px of a straight line. Separate dark knots sit inside it (`out/critic-tmp/art-conv-fluid-5/100t-22.png`). That is two layers, not one body (art-style.md §7 "One body").
5. **[minor] The light direction snaps to a grid axis.** The new `sky` pass marches along x or y, whichever is nearer to `up` (plume.rs, `if uy.abs() >= ux.abs()`). A blast about 45° round the planet is lit up to 45° away from its real sky, and blasts at 44° and 46° are lit from perpendicular sides. The march also counts only smoke, never rock: under an overhang or in a crater wall, sky light passes through the ground (art-style.md §2). Not shown; it matters for the buried blast, which is next.
6. **[minor] Red rash at lever 1.** At 4 s FIRE's dark red (115,38,20) is the most common colour in the ball, 23% of it. It sits in clumps out to the upper rim (`l1-4.png`) instead of hot at the core (§7 "One focus").
7. **[minor] The pale crater-dust slab is still at the stem's foot at 22 s.** It is flat-topped and straight-edged, a light rectangle under a dark column (`z22-stemfoot.png`). Another beat draws it, but now the fluid's foot should swallow it ("one explosion").
8. **[minor] Two shading models in one painter.** The ion smoke keeps the multiplied `over_cell` shade, while blast clouds use `sky`. The same smoke painter now lights smoke two ways.

### Challenge
Stop summing material and light on one joined DUST+SOOT ladder (plume.rs:1349-1353). Use a two-way lookup instead: the dust tracer picks *which palette* (DUST or SOOT, dithered where they mix), and the sky light picks *which step*, counted from that palette's own lit end. Shadow then always darkens and dust always reads as dust, so neither can cancel the other (finding 2). SOOT's narrow range (97→69 in 8-bit over six steps) also stops swallowing the lit top: the top takes SOOT's lightest step, or the grey-smoke step FIRE already ends on. The lit-from-above rule would hold for any mix of soot and dust, and the same table carries over to the buried and kinetic kinds without retuning.

### What I'd need to see
- A 60 fps capture of 33-35 s, to confirm the step lands in a single frame.
- An explanation for the 30 fps clip: every third frame is unchanged (about 50 px differ, against 3,000-8,000 on other frames). Is that the film tool or the cloud's cached runs holding?
- A shot about 45° round the planet, and one beside a cliff, for finding 5.

### Confidence
High on 1 and 2, which rest on pixel counts and the code. Medium on 3 and 4, which are measured edges plus judgement.

Crops and zooms: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-conv-fluid-5\
