## Cinematic critic: the fluid smoke cloud's end (breaking up into the air)

**Verdict:** rework. It no longer vanishes all at once, and it drifts. But the break-up still reads as a fade in place. The cloud goes flat and uniform, its insides slow to their stillest, and it shrinks as it thins. That is the "homogenous, hangs in the air doing nothing" Benjamin asked to get rid of.

**Grade:** The conventional charge is **real**: science sets lever 0, and my spectacle goes on the lever above 0. The ion cannon is **real physics, never built**: I lead where physics leaves things open (how its laden plume tears, what it rains out). The speckle dither, the palettes and the opacity steps are art's call.

### Findings
1. [blocking] **It goes uniform instead of tearing.** For the 1 kt shot I measured the cloud's density variation (blurred 8 px; spread divided by mean) against the 72 s frame. It peaks at 0.55 at 34 s, then falls to 0.43 at 50 s, 0.31 at 58 s and 0.22 at 62 s. The cap core's brightness spread drops from 10.6 at 16 s to 4.1 at 30 s. Crops at 54 and 60 s (out/critic-tmp/cinematic-fluid-breakup/cap-054.00.png, cap-060.00.png) show one flat brown veil with single-pixel speckle, no rips. Two causes in the code. The thinning (`dil`, plume.rs `step`) multiplies every cell by the same amount. The holes test `0.6*fine + 0.4*lump < BREAK_HOLES*ds²`, which is keyed mostly to the fine churn (about 3 blocks), so it makes pepper, not tears. **Fix:** make thin cells lose smoke faster than thick ones, and cut the holes from a large-scale field (about a third of the cap) that the air's eddies stretch. Target: the variation should rise through the break-up (above 0.6 by 80% of the way), with the cloud in 3 to 6 separate rags by its last third.
2. [major] **It shrinks where it should spread.** For the 1 kt upper cloud (width between the 5th and 95th percentile of its pixels), the width goes from 302 px (785 m) at 52 s to 202 px (525 m) at 64 s, and the height from 206 to 86 px. The cloud's total area peaks at 47 s and only falls after. Something going "into the atmosphere" should get wider and fainter.
3. [major] **Its motion is mostly the whole cloud sliding.** I compared frames 2 s apart and scaled the change by the cloud's density. It falls from 0.44 at 12 s to 0.25 at 30 s and to 0.19–0.21 at 44–54 s. So the cloud is stillest in the middle of its break-up. Meanwhile the cap moves 140 px (about 360 m) left in one piece between 24 and 64 s. The eddy scale is 3× the cap (cine.rs `disperse(..., 3.0 * ...)`), and the smallest octave is about l/6 (plume.rs `air_wind`), so the eddies carry the cap more than they tear it. Put the strongest eddies at 1/2 to 1/5 of the cap. 9 Dec ruling ("subtle changes in density... alive"): the end has to stay alive.
4. [major] **On the ion cannon, the break-up is the tidiest part of its life.** At 40–52 s (ion-frames) the plume is a straight pale pillar, about 400 m wide and 900 m tall, barely leaning. It dithers out by about 58 s, untorn. This goes against the 9 Dec chaos ruling and the 9 Dec repetition ruling (it's a digging tool). The plume carries molten rock, so it should rain grit and tear hardest of all. Out of scope, but please check: at 10 and 20 s there is no column at all, only a puff at the mouth (crop at 10 s).
5. [major] **No parts on the lever.** Nothing in the break-up reads `spectacle`. Today `smoke_life` at 1 (1.8×) only stretches the uniform fade, from about 19 s to about 35 s at 1 kt. The movie end makes it worse. I propose four new parts:
   - `smoke_shear` (real 1, movie 4): at 1, the cap is drawn out downwind into a sloping band several caps long, with a kink in the stem.
   - `smoke_tear` (real 1, movie 2.5): at 1, it breaks into rags that drift apart, each fading on its own clock, so the end becomes a run of small exits.
   - `smoke_fallout` (science sets the real anchor; movie 3): at 1, dirt falls out of the cap's underside in long streaks. Today the dirt rain stops at 20 s.
   - `smoke_spread` (real 1, movie 2.5): at 1, the cap stops at its ceiling and flattens into a wide shelf.
6. [minor] **Every yield ends the same way.** The break-up window is 44 / 48 / 57 s at 0.1 / 1 / 10 kt (`t_br` is capped at 20 s), and each film is framed to fit, so the ends look alike. The lean side comes from one seed bit (`self.seed & 0x40`), which gives only two variants. Pick the wind speed and direction per shot from a continuous seed value. The 10 kt's tendrils at 50–60 s are the best character in these films; aim for that at every size.
7. [minor] **Hard round knots in the stem at 22–26 s** (crops stem-022.00.png and stem-026.00.png): a sharp-edged dark disc about 45 px (115 m) across, and stacked ovals like beads on a string. A likely cause is `knot_a` with `keep`, which holds knots at full strength until they are handed to the gas (medium confidence).

### Challenge
**Let the wind take it.** At its ceiling the cap stops, flattens and is drawn out downwind into a long sloping banner. It thins by being stretched (area up, opacity down), not by dimming in place, until it is a faint streak sliding across the sky. Why this beats the current fade:
- **Readable:** "the atmosphere took it" reads at a glance.
- **Scale:** a streak several cap-widths long against the ground's layers sells the scale.
- **Variety:** wind speed, direction and the stem's kink change every shot, which matters for repetition.
- **Lever:** it is real at lever 0 (shear and a stabilised cloud spreading sideways; science sets how much) and goes further on `smoke_shear` and `smoke_spread`.

### What I'd need to see
- 1 kt and the ion cannon at d4c953e~1 (the commit before this one), for a before/after.
- The 100 t shot to its end (its film stops at 52 s, mid-fade).
- The 1 kt break-up at lever 0 and at 1.
- A second seed, to see the other lean.

### Confidence
Medium-high on the 1 kt findings (measured from 125 full frames). Medium on the 10 kt and the ion (10 to 12 s gaps between frames). The causes in the code are read, not tested.

Files: crops and scripts are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-fluid-breakup\. Code is in C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs and C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\cine.rs.
