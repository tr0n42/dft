## Art critic: the ion cannon's plume, mouth ejecta and its light through its own smoke

**Verdict:** rework. On narrow beams the lit smoke still reads as a pale, straight-sided sleeve many times wider than the beam. That is the "two different widths" Benjamin rejected. Its colours are teal, which is in no palette, and the plume's grain is three times the ground's.

**Grade:** real physics, never built. Science says what is there: a white-hot channel lighting the smoke around it. Art leads on how it is drawn: blocks, palette, light pass and motion. Plume excitement is not mine to judge.

Note: game/src/ion.rs changed while I was reviewing (a new `up_v` field, new lobe spawning at lines 454-474). My findings are about the frames supplied and the code as the frames show it.

### Findings
1. [blocking] **The lit smoke reads as a second, fatter beam at narrow widths.** In w3 shot-018 the lit blocks run from x 611 to 655 on every row from y 160 to 400. That is about 40 m wide either side, parallel-sided, the full height of the plume, round a beam drawn 2-3 px (4-6 m) wide (crop out/critic-tmp/art-ion3/w3-018-zoom.png). Measured lit widths are about 60, 80, 130 and 220 m for beams of 3, 6, 20 and 60 m. That is 15x the beam at 3 m and 4x at 60 m, so it does not scale with the beam; the `+60` in `reach = 4w + 60` (ion.rs:401) dominates below 15 m. The cause: an emitter every other step (7 m apart at w3), each reaching 72 m, so about 20 overlap at any point. Their sum hits the light pass's 1.5-band cap (fx.rs, `q`) and flattens into a hard-edged plateau of constant width. That plateau is a fat copy of the beam, which the 9 Dec ruling forbids (taste/art.md, "a second copy of the light source's shape").
2. [major] **The lit colours are teal and in no palette.** At 018, 42%, 39%, 27% and 17% of lit pixels (w3, w6, w20, w60) have green at least as high as blue, for example (160,182,180), (145,176,174) and (149,180,178). Every ION step has blue clearly above green (look.rs:87-94). The cause: per-channel banding with the cap. Blue clips first, green catches up and red stays low. The light is also not stepped: `thick` (look.rs:451) scales it continuously per block, giving 519 distinct lit colours at w3 in a 200x270 px crop. The rule is steps down a named palette (art-style.md §1). Fix: map light level to an ION step blended a step either way with the smoke's own step, rather than adding raw linear light.
3. [major] **The shared painter now lights every cloud, untested.** look.rs:446-458 applies the light field to every `look::cloud` call. That includes fireballs, which emit their own light, so FIRE blocks are pushed past their palette step toward white for as long as the light lasts. This conflicts with explosion-rules §2.3 ("pure white only for the hottest instant") and §2.9. It is not shown in any film I have.
4. [major] **The smoke grain is 3x the ground's.** Run lengths in the plume are 3 px, i.e. 6 m (445 to 593 runs of exactly 3 in the w3 and w60 crops). The ground, beam and blobs are 1 px (2 m). The cause is `blocks: 30_000.0` (ion.rs:268), where explosion-rules §2.2 gives 160,000 for a smoke cap. By block_m's formula, 160,000 would give the ground's 2 m here.
5. [major] **The plume is in parts, and the parts are balloons.** At 030 for every width: an inverted cone plus two round balls with sky between them and the stem, and a third small ball under the right one (out/critic-tmp/art-ion3/w3-030.png). At 018 the side lobes are smooth-edged spheres. This breaks "one explosion, not parts" (art-style.md §4). Extending the 9 Dec "weather balloon" ruling: two more rounded shapes don't fix one.
6. [minor] **The light flickers and changes with zoom.** The emitter comb is indexed from the beam's moving end (`k % 2`, ion.rs:400), so it slides from frame to frame. Its spacing `step = max(0.6w, grid)` with `w >= 3·grid` (ion.rs:328-329) means fewer emitters when zoomed out, so the smoke dims as the view zooms. An emitter turns on in one frame once a thermal's centre comes within reach (`any(... < rr)`), so the light can pop on.
7. [minor] **Hard-coded colours.** ion.rs:290 `[255,150,60]`, :317 `[255,140,60]`, and the light colours at :141, :145, :358, :415, :422, :427. Use `pal255(FIRE/ION, q)`, as the new sparks already do.
8. [minor] **The blobs read as confetti.** In w6 shot-018, 238 red pixels are scattered from x 206 to 1212: single 3 px dots across the sky, not one spray (art-style.md §7, "one body"). Their blocks are on the ground's grid and in FIRE steps, which is correct.

What works: the smoke takes the ground's cut-off, it is lit from above (lobe top 111 against bottom 100 in mean red), and no light goes through rock.

### Challenge
Let smoke block light in the one light pass, like lightning inside a thundercloud. A single source stays on the beam axis; its light is marched through the smoke's density on the light grid, so blocks behind thick billows sit in shadow. The lit part then takes the smoke's own shape: bright faces on the inner side of each billow, dark lobes behind, holes letting light through. No radius sets a width, so nothing reads as a second beam. Its reach follows from the beam's strength alone, so it scales with width without a floor. It also gives every weapon smoke with self-shadowing for free, through one engine.

### What I'd need to see
- A 30 fps sequence of 2-3 s at 012 s, at two zooms (2 and 8 m a pixel), for the light's pops, flicker and zoom change.
- Films of a nuclear and a chemical blast at lever 0.35 with the new look.rs, against the same blasts at 5450c19, for finding 3.
- A frame from 21 to 23 s, as the beam switches off.

### Confidence
Medium-high. The measurements come from the full-size frames. The mechanisms are read from the code, which was changing while I worked. Finding 3 rests on code alone.

Files: crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ion3\. The code is in C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\ion.rs and C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\look.rs.
