## Art critic: the home base and the game loop (build)

**Verdict:** rework. The trip mostly holds together. The city does not: its works are not biomechanical, its smoke is painted squares that pop, it has no light pass, and the band and rock break rules Benjamin has already ruled on.

**Grade:** fiction, so spectacle leads on what is shown. I lead on how it is drawn (blocks, palettes, painters, light, motion). No `choice.md` exists for this subject, so I checked the work against the director's direction (H/T/C/M numbers) as unpicked guidance. None of style-choices.md's standing entries (the exotic devices) applies here.

### Findings
1. [blocking] **The city's machines are not biomechanical.** The lesser works are boxes with cut corners and per-block speckle of RUST, BRASS or VERDI, each with one 2x2 lamp (home.rs:316-345; crop band.png). The Forge is a mirror-symmetric egg with grey 3x3 camouflage patches, shaded across its width (side-lit, not from above), standing on two straight 3x30-block posts (home.rs:366-413). The Wheel is a flat grey pipe on two posts, and its "round end rings" are flat brass bars (wheel crop). This breaks art-style.md §3, the 10 Nov rule against long rigid bars, the 20 Dec "grey and flat" ruling and H3/H7. Fix: build them from the shared parts library (plates, ribs, sagging sinew), as the director's H1 asks.
2. [blocking] **The Forge's smoke is painted squares, and they pop.** Grey 1-4-block squares step up in size (`s = 1 + floor(u*3)`) and loop: at u=1 a 4-block square vanishes and a 1-block one appears at the mouth (home.rs:649-657). The sparks wrap the same way (home.rs:639-647). This breaks H7 ("its smoke is fluid smoke"), §4 "one painter", explosion-rules §2.11 and §2.13, and the 10 Dec and 14 Dec rulings.
3. [major] **No light pass at all.** `fx::emit` is never called. The Forge's mouth is a flat 13x8 fire-coloured block that lights nothing around it, and the rock's lit lip is a painted row at luminance 48 everywhere (home.rs:225). This breaks §2. The author defers it to Benjamin's H1 decision, but as built the city has no shared light.
4. [major] **The band reads as static, and its glints compete with the Forge.** It is three greys picked at random per block (home.rs:247-249), an even strip that does not thin at its edges. Its teal glint, hard-coded [70,150,132], measures luminance 131 against H4's limit of 110. There are 347 glints, 22% of all blocks of 120 or more. The Forge holds 31% of the bright blocks (H4 asks for half or more), and bright blocks cover 1.24% of the frame (H4: 2-5%). Measured on city.png at 2 px a block. This breaks the 12 Dec (static), 14 Dec (drones, not texture) and 15 Dec (no membrane) rulings.
5. [major] **The rock has no grain.** A 70x120-block patch holds 5 colours in all, flat fills with thin lines and black voids at (5,5,6) (crop rock.png). The run's ground is dithered a step per block (§1). Darkening the whole render flattened it (home.rs:218-226).
6. [major] **The Survey array is a dish on a mast.** It is a 2.5-block half-ring outline on a 1-block stick (home.rs:536-551; survey crop). That is what H7 forbids, and an outline circle as well.
7. [major] **Every split-flap digit always has a bar over it.** `since = el - tick` is always under 1/12 s, so every glyph, including the unchanging year, carries a dark OIL band sliding through it all the time (travel.rs:212, 234-239; crop digits.png, trip-2 "2427" cut in half). T4 wants only the flaps that change to fall, with the year's flap clacking alone.
8. [major] **The trip's blocks are 2.5 px, the city's 2.** BW=384 gives alternating runs of 2 and 3 px (measured across trip-2's knot: 49 runs of 2 px, 51 of 3). The city reveal maps the 384 grid onto the 480 grid (home.rs:729-731), so the two grids do not line up. Use one grain, an integer number of pixels.
9. [major] **The trip out ends with a grain jump and a cut.** The target body is a 128-texel texture rescaled every frame (home.rs:760-764). On out-9 it is drawn at 1 px runs, finer than everything else, and its blocks shuffle as it grows (explosion-rules §2.13; 20 Dec ruling). At `land` the body, board and route vanish in one frame (travel.rs:207). The next frame opens on the body as a black (3,3,4) disc about three times larger.
10. [major] **The arc is a thin line that shrinks to a point.** It is three dashed rows of grey 14-24, sitting under the knot rather than in silhouette against it (T2). It collapses to a point as the trip ends (travel.rs:181). By extension of the 14 Dec ruling (a formation shrinking into a point reads as a glitch), the director's arrival idea is the fix: the arc merges into the band.
11. [minor] **Colours that belong to no palette.** `to_lum` rescales palette colours to luminance 45-90, so STEEL[0] becomes (91,90,86), a step of nothing. Also invented: the window teal [0.43,0.67,0.57], the band's greys, the per-element hash colours in the drill core (homepages.rs:248-249), and the couriers' and filaments' colours.
12. [minor] **The Hoard bunker and the reveals.** The bunker sits in a 2-block STEEL frame, which reads as a picture pasted in. Its strata mix four materials at random per block, which reads as salt-and-pepper. Extending the "ground marks drawn as the ground" ruling, they should look like those materials as the world draws them. Both reveals (in and out) dissolve one block at a time at random, which reads as static.
13. [minor] **Pages.** Labels collide: "ROCK 4.87 MT" over "BRECCIA" (hoard), the blurb running into the next card (survey-1), "BODIES EATEN 3 LAST..." (archive). The hoard's links are rigid straight 1-block lines, not sagging sinew (M2). The pages are otherwise on the grid: 92-99% of 2x2 cells are uniform.

The Forge's silhouette, the hanging Archive drums, the C2 slices and the T5 route all read well.

### Challenge
**Bake the city with the world renderer instead of hand-painting it.** Render the home body as a real Planet at 1 m a block, with swarmview's band, works generated from machines.rs and acc_parts, and `fx::emit` light. Do it once, off screen, into the stored texture (the city is already drawn once and re-tinted). Run only the fluid smoke and the couriers live. That fixes findings 1-5 in one stroke and gives growth for free. It is the 13 Dec shortcut: render once, animate only what moves. Seen through only if the band's ropes never circulate (H10); give them a slow live layer.

### What I'd need to see
- The run's first 10 s after arriving from the trip out: is the black body fog, or a missing draw?
- A hover frame for each work.
- The city at 1920x1080, to check the grain.
- A tape of the Forge's smoke at real speed.
- A city after 12 expeditions (a second Archive column, the band thicker).

### Confidence
High on findings 2, 4-9 and 11: measured on the pictures and traced in the code. Medium on 1: biomechanical work at 6-15 blocks is a judgement, though the rule itself is plain.

### Questions for the director
1. At 2 px a block and 6-15 blocks a module, which parts from the parts library make a lesser work read as biomechanical (ribs every N blocks, one sagging sinew loop, a carapace lip)? Mark it on mock.png.
2. Up close, should the band be drawn as drones (the 14 Dec mother-swarm look) or as swarmview's in-run band? How should its edges thin?
3. How does a 12-block-radius survey bowl read as a solid concrete acoustic mirror rather than a ring, for example as a filled wedge with its back buried in the ridge?
4. On survey-1, F in blue and D in purple (TEMPER 3 and 2) read like loot rarity. Keep C4's ladder, or run it all on FIRE and SOOT?
5. What should the trip out's last frame match: the body at the run's opening zoom and place, and in what colour?
