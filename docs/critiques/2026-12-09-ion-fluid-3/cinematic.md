## Cinematic critic: ion cannon smoke, ejecta and beam light (120d94c)

**Verdict:** rework. The default 6 m beam still shows the "weather balloon" plume with no light in its smoke, and at every width the light in the smoke dies inside heavy smoke, which is the opposite of the flashlight effect Benjamin asked for.

**Grade:** real physics, never built. So science leads on what physics settles (energy, buoyant rise, what glows). I lead where physics leaves it open (how chaotic it looks, the beats, the switch-off) and on the lever above 0.35. How it is drawn is art's call.

### Findings
1. [blocking] **The default beam is the weakest show.** The default width is 6 m (src/units/ion.rs:87), so this is the version he will see most often (taste, 9 Dec: "we'll be seeing it a lot"). In w6 at 14 and 18 s it is a smooth pole about 100 px (200 m) wide and about 370 px (740 m) tall. In the w6 sheet at 22 s it pinches into two stacked balls, a weather balloon twice over (taste, 9 Dec). There is no light in its smoke at all. Pixel row y=300 at w6 14 s reads tan 7d7363 right up to the beam's grey 898b8c. The 6 m beam needs the most chaos per metre, not the least.
2. [major] **The light in the smoke is dimmed by the smoke, never scattered by it.** plume.rs:546 only weakens the light with density. Nothing makes dense smoke glow, so heavy smoke goes dark and only thin rims light up: the crown's pale outline at w60 19.3 s and 20.9 s. At w20 14 s the smoke 3 px (6 m) from the beam is untouched 7d7363. At w60 14 s, row 280, the lit part is a straight-sided band about ±20 px (40 m) wide, coloured grey 9d9c99, not blue. That is the "fatter version of the beam" Benjamin rejected. The grey comes from adding pale ION onto tan (plume.rs:649-653, k=0.55). The fix: make the glow equal light × density, strongest in thick smoke next to the beam, reaching at least max(4 beam widths, 40 m). Tint toward ION steps 2 and 3 by multiplying, so it reads blue. The lit edge should follow the smoke's lumps, not the beam's straight line.
3. [major] **The smoke is frozen between pulses.** Counting pixels that change from one 0.1 s frame to the next (knots-w20, lower region of 168k px): about 4,500 between pulses and 7,000 to 10,000 at each 0.8 s pulse. Frames 9.0 to 9.7 show nearly the same outline. At the mouth (crops at 12.9 to 13.7 s) a pulse is a few brown specks: no hot fist punching out, and the knots' heat fades in 0.9 s (plume.rs:573). Benjamin's "material... making it go in all kinds of directions" needs to be visible on each beat.
4. [major] **Too little material is thrown out.** ion.rs:245 gives 6+3√(w/6) blobs a pulse: 9 at 6 m and about 11 at 20 m. Most are 1 block (2 m, 1 px). At w20 14 s they read as about 25 sparse sparks with dotted trails, which is confetti, not "lots of material blasting out". Rock that falls back out of the plume never shows as streamers. Extending his sideways-throw ruling (9 Dec): sprays of 30 to 80 pieces per pulse, low and to the sides, with clear sky between them.
5. [major] **The same rabbit ears at every width.** The beam cuts a V-shaped notch in the crown in w20 at 14 s, w60 at 14 and 18 s, and w60 at 24 to 26 s, where it ends as a symmetric Y. The same outline on every shot will read as stamped, and taste (9 Dec) calls tidy, symmetric plumes a finding. Also, w60 at 4 s is a smooth dome about 290 px (580 m) across: the balloon again, in the first frames.
6. [minor] **The switch-off is too short, then nothing happens.** The pale wash over the plume lasts 2 frames (20.9 to 21.0 s). After that there is no slump and no surge rolling along the ground, and the shape barely changes from 25 to 26 s. The glowing hollow at the mouth (21.5 to 23 s) is the best moment of the whole effect: hold it longer.
7. [minor] **The lightning barely registers.** Two bolts in 6 s at w20 (11.4 and 12.3 s), 1 to 2 px thick, and the smoke around them doesn't light. ion_arcs is in src/spectacle.rs:120 but missing from docs/spectacle-lever.md's table.

### Lever (above 0.35)
- **Go further:** ion_plume to 2.5 at 1 (now 1.8). ion_spray to 3.0 at 1 (now 1.5).
- **New parts:**
  - **ion_glow:** at 1, three times the reach and twice the glow, so the whole lower plume glows like a storm cloud lit from inside.
  - **ion_ejecta:** at 1, four times the pieces per pulse, plus falling curtains.
  - **ion_punch:** at 1, each pulse brightens the beam and sends a ring of dust out from the mouth.
  - **ion_collapse:** at 1, the column slumps at switch-off, a base surge rolls out along the ground, and the white wash lasts 0.6 s.

### Challenge
Make the pulse the hammer. Today a pulse is a small bump in a steady flow. Instead, give each pulse three things at once: the beam flares, the mouth throws a white-to-orange fist of fresh knots that tears through the old smoke and opens holes of sky, and a ring of pieces flies out sideways. That turns 25 s of steady state into about 30 readable beats. It stays interesting on repeat viewings, because each blow tears the smoke in a different place. It also creates the chaos he asked for out of the beam's own order, which is exactly the contrast in his 9 Dec ruling.

### What I'd need to see
- A film from 0.8 to 3 s (the first contact), every 0.1 s, at w6 and w60.
- The w6 switch-off from 19 to 30 s.
- The scar after the smoke has cleared, at 60 s or later.

### Confidence
Medium-high. It rests on the sheets, full-size frames, pixel samples and frame-difference counts, plus a read of plume.rs:472-672 and ion.rs:225-307 and 530-650. Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion3\.
