## Art critic: the whole unit set, Normal, Elite and Overclocked (28 Dec)

**Verdict:** rework for the Overclocked marks and four effects. The Normal and Elite hulls pass with changes. In code the set holds together well: one tier painter (game/src/rigs.rs), the parts palettes, all light through `fx::emit`, smoke through `smoke::wisp`/`pour`, and blocks at the ground's grain (at 0.07 m a pixel both the Tiller's blocks and the ground's are about 14 px). What breaks the style is a short list that repeats across units: graft cores held at pure white, a purple-blue TEMPER splash, dust that fills a flat box, beams drawn as dashes, lattices, and rigid bars.

**Grade:** invented device. Science leads on the ground and what the units do to it; spectacle leads on the machines. I lead on how all of it is drawn. Direction: docs/art-direction/2026-12-28-unit-set/direction.md, built as recommended (choice.md). Benjamin has not picked these directions and style-choices.md has not adopted them, so I hold the set to the director's numbers as a baseline. style-choices.md's exotic family (E1, E6) applies where the Overclocked graft borrows it.

### Findings across the set

1. [blocking] **The Overclocked graft core is held at pure white, and it reads as a screen or a gem, not an organ.** tiller-oc.png: 396 px of (255,255,255) in the graft (crop 250-330, 90-160). maw-oc.png at (376,148) is 255,255,255, and every one of 20 sampled frames has 50-150 white px. The cause is rigs.rs:303-304, `c3(VAT[0], g.light)` with `g.light` up to 1.3 (rigs.rs:271), plus an `fx::emit` of 0.9 at the same spot (rigs.rs:317). That breaks art-style.md §1 ("Pure white only for the hottest instant") and the direction's own Overclocked 1 (a VAT core of 220,255,235 with a pale pixel). Shape: at n = 4-5 the ellipse in rigs.rs:297-300 comes out as a framed square sitting on the Tiller and the Siphon (tiller-oc-zoom.png: a lit monitor perched on the hull) and as an octagonal jewel on the Maw (maw-oc-z.png). The direction asks for "a wet organ of plates and sacs". Fix: hold the core at VAT[0] (light ≤ 1.0); build it from 2-3 lobes of different sizes; sink 1-2 rows into the hull.
2. [major] **The TEMPER bloom reads as a purple-blue paint splash.** `temper_at` (rigs.rs:282) cuts the radius into 4 equal bands, which by area are 6%, 19%, 31% and 44%. So purple (120,70,120) and blue (64,84,150), the most saturated colours on any hull in the set, cover 75% of the bloom (tiller-oc-zoom.png, maw-oc-z.png: a blue doily over rust). Fix: band by area (straw out to 0.5 r, bronze to 0.7, purple to 0.85, blue a ragged rim), with patch dither between steps.
3. [major] **Rig dust fills as a flat box with a straight top.** In dowser-normal frame 120, a uniform 28-30 grey runs from x 160 to 700 between y 36 and 64, with a ruler-straight top and a stepped rectangular right end (out/critic-tmp/art-unit-set/dow-smoke.png). In fracker-normal frame 254, the smoke's standard deviation is 2.4 over 27×13 m and its top sits at y = 62 from x 400 to 560. This is the 12 Dec "invisible box" ruling and the 18 Dec "invisible walls" ruling. The path is the right one (`fx::blast_dust` → `smoke::pour`), but dowser.rs:315-316 pours 8 at once every slam, plus one every 4 m of the front (dowser.rs:341), and fracker.rs:391-392 pours 16 per CREEP wave. I suspect this saturates the module and clips at its grid; the films can't settle it.
4. [minor] **Colours outside the palettes, and two welders that don't match.** There are about 25 `lin()` literals: eater.rs 24-36, 106, 186; maw.rs 29, 40, 191, 225, 263, 268, 383; necromancer.rs 74, 98-138. tender.rs:330 copies eships::FIRE[0..3] and fracker.rs:24-25 copies fissure.rs:42-43 when both could reference the originals. The Tender's arc and the Necromancer's arc (necromancer.rs:98-101, its own three colours) are the same weld in two looks. Make it one weld painter.

### Per unit

**Tiller**
- [major] **The claws read as a grille of teeth under a helmet.** The far claw sits only 1 block off the near one (tiller.rs:138-139), so the two shovels merge into one grey block. Across it run a row of OIL slots (tiller.rs:151-152) over a "w w w w" row of teeth (tiller.rs:141, 148-150), under the dome (tiller-n-zoom.png). This is the 18 Dec ruling: no faces, no rows of upright teeth. Offset the far claw 3-4 blocks, drop the slot row and break the symmetry.
- [major] **The claws move in whole-block jumps.** In tiller.rs:127-132 reach and dip are integers (0-2 and -2..3) on a 0.6-0.9 s cycle, so at 0.07 m a pixel the claw jumps 14-28 px at a time. The rest of the body is a rigid sprite in all 8 frames of tiller-normal.png. That is the 17 Dec "fits and jerks" ruling and the 28 Dec "dig and toss like a creature" ruling. Move the claws along an arc in sub-block steps when zoomed in, and heave the shoulders.
- [minor] **It floats over its own pit.** In frames 0, 99 and 119 there is a black void under the hull, and the 2-block legs (tiller.rs:51) dangle into it.

**Fracker**
- [major] **The smoke after the blast is the flat box** of finding 3, at its headline moment.
- [major] **CREEP lights the rock pure white.** fracker.rs:365-368 emits r 5 at 0.7 every 3 m along each tentacle, and the overlaps stack. Frames 412-428 have about 800 more near-white px than the clip's baseline (frk-oc-glow.png: ground blocks at 255,255,255), flickering at 1.3/3.1 Hz. That breaks E6 (one focus). Emit every 6 m at about 0.3.
- (The tentacles lit only along their cracks are right.)

**Express couriers**
- [major] **The two-way traffic doesn't read.** At 0.5 m a pixel the funnel and the column are the same pale grey-tan specks (express-normal-z.png, express-n-zz.png). Direction item 3 asks for "a dark spiral going down, a fat column the colour of ore going up". The empty darts are bare STEEL, which is light, against pale ground. Make the empty darts dark (OIL wings, STEEL[2] at most) and light the ore under the loaded ones from above.
- [minor] **THROAT reads as an outline.** It shows as two 1-block VAT diagonals about 12 m long (express-oc-z.png), not a dark mouth 20-40 m across.

**Dowser**
- [major] **The reveal is a soft vignette with a thin, smooth, breathing line.** Across the edge in frame 250 at y = 200, the values ramp 17 → 63 → 37 over about 10 px with no block steps (dow-edge.png). The code is fog.rs:605 (smoothstep, "soft, round-looking edges") and fog.rs:755-760 (an `exp(-e²)` line). That code was there before this range, but it is now the Dowser's headline effect, and it breaks §1 (no thin lines, no gradients) and habit 30. Draw the front in fog cells as blocks, with opacity in quarters dithered in patches.
- [major] **The slam dust is the box** of finding 3.
- [minor] **The unit can't be judged in its takes.** It is about 60 px wide on the top edge in all three, so the rear-and-slam can't be read.

**Tender**
- [major] **The Elite/Overclocked cradle arm is a straight bar 1-2 blocks wide and about 16 long** (tender-arm.png; tender.rs:190 `Part::Clamp, 9, 18`), with 1-block spikes at the tail. That breaks the biomechanical mandate (no long rigid bars) and is not the direction's "library Clamp, 3x scale".
- [minor] **The hull is mostly flat STEEL grey under a comb of upright fins** (tender-normal.png), which runs into the 20 Dec "grey and flat" ruling and the 18 Dec teeth ruling. The mites, arcs and sparks are right (frames 85-119).

**Siphon**
- [major] **Drinking air shows as a smooth, flat, dark blob round the grille** (siph-air-z.png: soft edge, no light or shade). That is the 9 Dec "weather balloon" ruling and the 12 Dec "flat silhouette" ruling, not direction item 4, "fluid smoke and haze stream visibly into it". Pull streaks in along the fluid's own flow.
- [minor] **The legs are single-block `pen.line`s** (siphon.rs:81-82), which read weak (17 Dec). The Overclocked graft is the monitor box of finding 1.

**Helios flock**
- [major] **BURNING GLASS: the beam's near-white core is held for the whole beam** (eships::FIRE[0] = 1,1,0.94; helios.rs:251). At 0.7 m a pixel the beam is a thin diagonal of 1-3 px, and it is drawn *in front of* the Accumulator's hull, ending on its furnace (helios-oc-z.png). A beam should stop at the first thing it meets. A focus held on the furnace also reads as energy beamed in, against Helios 3 ("carried, never beamed").
- [minor] **The kites read as white mushroom caps** (helios-elite.png). Their faces flash to STEEL 0 × 1.28 (helios.rs:300) over a dark back with a red cell under it. No mirror shows.
- [minor, low confidence] **Possible box of specks.** In hel-48.png there is a near-rectangular block of grey specks about 110×170 px. I can't tell whether these are kites or the mother swarm. If they are kites, it is readable geometry (14 Dec).

**Maw**
- [major] **It reads as a freight wagon.** It is 14-15 identical panels between evenly spaced vertical OIL ribs, under a repeating sawtooth crown (maw-z.png). By the 14-15 Dec rulings, repetition reads as programmatic and plain panels read as awful. Vary the segment length by ±30%, overlap the plates, and vary the crown.
- [major] **The spreader boom is a single straight 1-block line about 15 m long** (maw.rs:383 `pen.line`; right end of maw-normal.png): a long rigid bar and a thin line. The Overclocked filament to the blade also reads nearly straight.

**Necromancer**
- [minor] **A flat banded brick** (necro-z.png): no elytra dome, carapace or legs, so the burying beetle doesn't read. Its arc colours are its own (finding 4).

**Phage**
- [major] **The pores are a lattice.** Three rows of 10, evenly spaced, jittered by ±0.75 blocks (phage.rs:41-46), make a waffle (phage-z.png). That is the 14 Dec ruling on lattices and even spacing. Scatter them, size them 1×1 to 3×2, and cluster them as a Surinam toad's back is.
- [minor] **The pore insides blink** lit/dark at random 3 times a second (phage.rs:151): the 4 Dec "blinking" ruling.

**Shepherd**
- [major] **The beams are dashed.** Every third block of each laser takes a lighter edge colour (shepherd.rs:118). The tow beam has travelling stripe bands plus a side block every other row (shepherd.rs:140-145), so it reads as a barber pole (shep-170.png). By the 9 Dec ruling a beam is one contiguous body with steady edges. Make it a constant 2-block core and let the pulse travel as a whole-beam brightness.
- [minor] **The kerf reads as an outline circle.** It is a 1-block ION ring (shepherd.rs:150-176; shep-125.png). The direction asks for exactly this, so it is a question below.

**Eater of Worlds**
- [major] **The exit's rim is a 1-block swarm-green crescent** (eater.rs:29-31, edge → `f.light`; eater-exit-z.png), half a portal ring: against E1 and habit 28. Inside the hole, the block noise of stars and greys reads as static (12 Dec).
- [minor] **The body reads as identical barrels joined by white and red ladder rungs**, with no sinew between segments.

### Challenge
Stop drawing the Overclocked graft as a lamp. Draw the takeover *as the hull*: the VAT spreads through the existing plates as veins (1-block VAT runs along the seams the Elite already has, brightest where they meet the working part), the TEMPER sits only in a ragged rim round the veins, and the unit's top value stays where it is used (the claws, the drill, the mouth) during a surge. That reads at 8 m a pixel as an irregular flicker of light, keeps the silhouette the unit's own, and removes the monitor, the gem and the paint splash in one move. It also follows the 17 Dec "connected systems" ruling better than a box plus a filament.

### What I'd need to see
- Dowser takes framed on the unit at about 0.15 m a pixel through one rear-and-slam, plus a black-fill test of each Normal and Elite pair.
- The fracker and dowser dust with the pours cut to a quarter, to tell overfill from a smoke-module clip.
- The Overclocked takeover rope filmed on one unit (none of the takes shows it clearly).
- Express at 0.25 m a pixel on a dark-ground body.

### Confidence
Medium-high on the graft, TEMPER, beams, lattice and bars: measured on lossless PNGs and traced to lines of code. Medium on the smoke boxes: seen clearly, cause inferred. Lower on fine edges taken from the webp clips, which are lossy and soften pixels; I leaned on the code there.

### Questions for the director
1. The Overclocked graft: should it be a body (a sunk organ of 2-3 lobes) or veins running through the existing plates, as in my Challenge? And which value carries the top step, given that pure white is ruled out? Picture: tiller-oc.png and maw-oc.png.
2. TEMPER: should straw and bronze carry most of the bloom, with blue only as a ragged rim, or should the bloom be heat streaks along seams instead of a disc?
3. The Shepherd's kerf: should the cut be shown as glass on the ground's own cells (no lit ring), with the ION only at the three beam contacts? Picture: shep-125.png.
4. The Eater's exit rim: with no ring and no swarm green, what marks the lens? Smeared stars at its edge, or the claws lit from inside? Picture: eater-exit.png frame 57.
5. Helios BURNING GLASS: may the focus ever rest on the furnace, or is it only ever a wandering hazard on ground and couriers (Helios 3: carried, never beamed)?
6. The Maw: which of the Bagger's references should break up the repeated segments: overlapping tooth plates along the whole spine, or a visible conveyor bed between plate groups?

Crops and frames I made are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-unit-set\.
