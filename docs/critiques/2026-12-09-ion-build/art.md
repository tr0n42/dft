## Art critic: the ion cannon (build)

**Verdict:** rework. The beam blinks on and off along its whole 600 m length. The plume is a stiff rod of beads that rides along with the beam instead of a cloud. The contact moment can't be seen.

**Grade:** Real physics, never built. Science says what is there: a beam, vapour, molten lining, glass. Art leads on how all of it is drawn, at every grade, so every finding below is mine to make.

What works: the shaft lining, 1 m orange molten cells cooling to blue-black glass, sits on the ground's grid and reads as the rock itself changing.

### Findings
1. **[blocking] The beam blinks with each pulse.** Pure-white (255,255,255) pixels per full frame: v90 at 19 s, 1,982 of them, from y=89 to 719 (630 m of shaft). v90 at 12 s, 1. v40 at 19.2 s, 2,531. v40 at 10 s, 0. game/src/ion.rs:165 switches the core between `core_a` 1.0 and 0.0 with no easing, so a column the height of the screen comes and goes 1.25 times a second. This breaks "Nothing pops, nothing blinks" (art-style.md:68, explosion-rules.md:313-320). Fix: keep the core at a floor of about 0.5 opacity and ease each pulse in and out with `look::envelope`, so a pulse moves it 1-2 palette steps, never to off.
2. **[major] Pure white down the whole shaft for 20 s.** `foot = d > -3w` (ion.rs:164) is true for every point below the entry, so the whole shaft is drawn in ION[0], pure white, at full opacity. The rules allow pure white "only for the hottest instant" (art-style.md:24-25), and §7's "one focus" wants the brightest value only at the core. Keep white to the last 1-2 widths at the face. The shaft above it should be ION[1]-[2], dithered.
3. **[major] The plume is a string of beads, and it doesn't rise.** In the v90 6 s crop (out/critic-tmp/art-ion/b6_plume.png) the plume is a stack of separate round FIRE blobs on top of each other. It reads as parts, not one body. It is a chain of `look::puff` (ion.rs:190-203), but explosion-rules.md:266-272 gives smoke and stems to `look::cloud`. The plume also climbs the beam's own slant (`back`, ion.rs:192-194), even after the beam is off. In sweep at 40 s (out/critic-tmp/art-ion/s40.png), 20 s after switch-off, it is a straight rod at 20°, about 780 m long and a constant ~37 m wide (measured at 1.5 m a pixel). It looks like a contrail, not hot vapour rising.
4. **[major] The plume slides with the beam.** The plume is placed from the current `entry` (ion.rs:112, 194), so during the sweep the whole column moves sideways at 15 m/s as one rigid shape. Nothing is left behind along the 300 m track. That is "a picture pasted on top" (art-style.md:57-60).
5. **[major] The contact moment is missing from the film.** At 0.3 s in v90 (out/critic-tmp/art-ion/a03.png) there is no beam, flash, sparks, dust or hole. At 0.05 s only a ~15%-opacity blue column 4 m wide shows, with sky pixels at (117,132,179) against (125,116,158). The film doesn't tell me whether the clock is off or the first half-pulse is dark. Either way the headline beat of "strikes the earth" can't be read.
6. **[major] The sheath's blocks are 3-4 times the ground's grain.** In v90 at 6 s, at 1 m a pixel, the sheath is made of 4×4 px blocks, with loose 4×4 tiles floating 10-15 m away from the column. The ground's blocks are 1 px. This comes from `fine_m(v, n+1, …, 60_000)` (ion.rs:154, 172), where `n` counts every puff along 6 km of column, most of them off screen. That breaks explosion-rules.md:241-247. Count only the puffs on screen.
7. **[minor] The beam is not clipped above the entry.** Puffs at d ≤ 0 are drawn without a clip (ion.rs:151, 167, `&|_,_| false`). On the 40° slope (v40 at 5 s, around (600-620, 66-84)), pale ION blocks lie where rock was at 0.3 s. I can't tell from the picture whether that rock was already gone. Confidence medium.
8. **[minor] Hard-coded colours.** The sparks, lights and steam use hard-coded RGB values (ion.rs:72-82, 179). The steam dust [235,238,242] should come from `STEAM`, and the beam's light should come from ION's steps. The other weapons do the same (antimatter.rs:72), so this is a habit across the game, but it is still off-palette.
9. **[minor] The white shaft lights nothing.** Its walls next to the beam are no brighter in v90 at 19 s than at 12 s. A 600 m white core should light its own walls through `fx::emit` along the shaft (within SKIN_M), not only at the mouth (ion.rs:177-180).

### Challenge
Stop drawing the plume as a shape attached to the beam. Have each pulse release a short-lived `look::cloud` thermal at the mouth: FIRE at first, cooling to DUST, rising "up" the way the game's other clouds already rise, slow churn and lit from above. This one change fixes findings 3 and 4 and part of 1. A slanted beam then gets plume that is upright and buoyant. A sweep leaves a row of rising clouds along its track. The pulse rhythm shows up as puffs leaving the mouth, not as the whole beam blinking. And the ion cannon's smoke matches every other weapon's, because it comes from the same painter.

### What I'd need to see
- A film of v90 from -0.2 to 1.2 s at 30 fps, to settle the contact beat and how the pulse switches.
- A frame pair half a pulse apart (for example 12.0 and 12.4 s).
- v40 at 5 s with the light pass hidden and the ground mask shown, to settle finding 7.

### Confidence
High on findings 1, 2, 3, 4 and 6: they rest on pixel counts, block measurements and the code lines given. Medium on 5, because the film may be offset in time. Medium on 7.

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ion\ (b6_plume.png, b6_mouth.png, cols.png, s40.png, v5.png, a03.png, a005.png).
