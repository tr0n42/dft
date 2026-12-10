## Art critic: the fluid smoke cloud's end (break-up into the air)

**Verdict:** rework. The cloud now drifts, leans and shrinks, which is better than before. But for its last 10 to 15 s it is a soft speckled veil with a grain that slides under it. That is "homogeneous" again, shown as dither. The ion cannon's plume ends as a smooth, straight-sided pillar.

**Grade:** Conventional charges are **real**, and the ion cannon is **real physics, never built**. At both grades I lead on how it is drawn: blocks, palettes, light and motion. How fast it really disperses belongs to science.

What works: no new colours, painters or blending in the code. Opaque smoke stays on SOOT and DUST: at 46 s, 65% of the cap's pixels are within 4 levels of a palette step. The 1 kt cloud's end doesn't pop: covered pixels go 7774, then 3311, then 0 over the last second. The 10 kt cloud's stretched tendrils at 60 s are the best moment in these films.

### Findings
1. [major] **It ends as a dithered veil, not torn smoke.**
   - I measured each film against its last frame, which has no smoke in it. Around the 1 kt cloud, speckle (5–70% local fill in a 7 px window) grows from 0.2× the solid area at 30–46 s to 0.77× at 58 s and 5.1× at 62 s.
   - Inside the cap, the spread of tone across 21 m tiles falls from 29 levels at 30 s to 13 at 52 s and 7–10 at 56–62 s.
   - Crops: out/critic-tmp/art-breakup/k63z.png (1 kt, 63 s: salt-and-pepper single blocks) and t70.png (10 kt, 70 s: loose grains, not a mass). This breaks art-style.md §7 ("One body… not speckle") and §2.5 of explosion-rules.md ("breaking up… into holes").
   - Cause: game/src/plume.rs:1502. The hole test adds per-block white noise (`0.15*gb`) to a smooth `fine`/`lump` field, so the edge of the holes becomes a random ramp. The quarter-opacity veil at plume.rs:1486 and :1623 widens that ramp.
   - Fix: cut holes with carried texture several blocks across, with no per-block term in the test, so they have ragged hard edges. Leave the surviving rags at their own opacity steps.
2. [major] **The block grain slides under the drifting smoke.**
   - I matched frames 1 s apart, separately for the blurred body and the high-passed grain. From 54 to 63 s the body moves 3–4 px/s sideways and not up. The grain moves 3 px/s straight up and not sideways. That is about 11 m/s of slip (2.6 m a pixel).
   - Cause: plume.rs:1443 keys `gb` to `p.carried`, which follows only `carry`. The new air wind (`air_wind`, folded into `step`) moves the gas but never the grain.
   - This reopens the slip that the code's own comment at plume.rs:1440 says was fixed. It breaks explosion-rules §2.13 and the 4 Dec ruling against blinking.
   - Fix: carry the grain with the gas, for example by advecting a grain offset per cell, or key it to the carried `lump` coordinates.
3. [major] **The ion cannon's plume ends as a smooth pillar.**
   - In out/crit6/ion-frames/shot-046.00.png the column is about 107 px (480 m) wide. Its sides are nearly parallel from y 139 to 553 (about 1.9 km), its top is flat with two horns, and the inside is an even tan (crop i46top.png).
   - The 9 Dec rulings ("weather balloon"; "far more chaotic") rule this out.
   - Cause: the eddies are `0.25 * reach` across (game/src/ion.rs:1011), wider than the column, so they sway it rather than tear it. Most of the eddy strength sits at 1 to 0.4 times that scale (plume.rs `air_wind`).
   - Fix: eddies at the column's width and smaller, so it breaks into forks and rags as it goes.
4. [minor] **Lit from above turns over.**
   - On the 1 kt cap, the top 15 px against the underside: 78 vs 67 at 40 s, 66 vs 67 at 52 s, 60 vs 68 at 56 s, 53 vs 65 at 60 s.
   - The cap thins at its top first and lets the dark sky through, so the dispersing cloud reads as lit from below. This breaks explosion-rules §2.6.
5. [minor] **The ion plume has no eased fade.**
   - game/src/ion.rs calls `plume::disperse` but never `plume::fade`. The plume is dropped at AFTER_S (ion.rs:193), the moment its break-up finishes.
   - DILUTE=9 leaves e^-3, about 5%, of the density at the end, and the edge threshold is halved by then. Cores near HAND_FULL could still be drawn when the plume is removed, so it may pop.
   - Not shown: the ion frames are 6 s apart (52 s, then 58 s, when it is already gone).

### Challenge
Stop ending the cloud by thinning it, and end it by tearing it. Let a coarse carried tear texture cut holes that grow until the cloud is separate rags. Each rag keeps hard edges, SOOT steps and a lit top, and the air's eddies at a fifth to a tenth of the cap pull the rags into streaks. Then let each rag shrink and go once it is smaller than a few blocks.

This keeps "one body" and the density variation Benjamin praised on 9 Dec at every moment. It removes the quarter-opacity veil that causes findings 1, 2 and 4, and it gives the "disseminates" he asked for as an event the player can see happen. A fog that dims away is not that.

### What I'd need to see
- 1 kt, 55–67 s, at 30 fps or more, full size: to check whether the slipping grain shimmers from frame to frame.
- Ion, 50–61 s, every 0.25 s: to check for a pop at AFTER_S.
- 100 t past 52 s: its end isn't in the film.

### Confidence
Medium-high. The pixel measurements and code paths are solid, and the crops and scripts are in out/critic-tmp/art-breakup/. Lower on finding 2's size, because sky changes between frames make the matching noisy, but the direction of the slip was the same in all three pairs I matched.
