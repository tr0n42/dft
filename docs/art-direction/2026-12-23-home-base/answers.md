## Art director: the home base build (answers to the art and cinematic critics)

**The obvious version:** For the city, a row of boxes with one lamp each under a speckled strip, an egg on posts, a dish, and a hoard pasted into the rock. For the trip, a still sky with a counter. The build is still mostly that. city2.png has moved on from city.png: streaked plates, curved forge legs, a filled bowl and no frame on the hoard. But the lesser works are still upright rectangles with cut corners. The band is still static noise. The forge is still a mirror-symmetric egg, and nothing happens at the homecoming.

**Defaults spotted** (new habits 34-36):
- **34. The crescent moon.** The filled bowl in city2.png (x 860-910, y 285-315) reads as a moon, not as concrete. Instead: a trapezoid block with a dish cut into it (B1-B4 below).
- **35. The cow hide.** Evenly spread pale 3x3 STEEL patches on a body (the forge in city2). This is the light version of habit 21. Instead: riveted bands, heat tint and slag runs (F1-F3).
- **36. A rarity ramp I made myself.** My own C4 ladder used TEMPER 3 (blue) and TEMPER 2 (purple) for F and D, which is the loot rainbow I warned against in habit 31. The art critic was right (Q4).

**Readability at game size** (Python on city2.png, 1 px a block):
- **Bright blocks:** blocks of luminance 120 or more cover 2.8% of the frame (H4 asks 2-5%, so that passes). But the forge holds only 12.6% of them, against H4's half or more. The left ground works hold 39% and the HUD text 20%. Steel-bodied works run up to 166, and the forge's body has a median of 79.
- **Sky behind the forge:** median 30, p90 49. The galaxy core sits behind it (H4 asks 6-12).
- **Three colours:** the cut gives (5,4,4), (23,20,17) and (72,61,52). The forge, every work, the band, the hoard and the galaxy streak all fall into the same tan, and the forge's fire does not separate.
- **Blur to 1/8:** the forge only just leads. The white trommel and the grey hoard (mean luminance 80, salt-and-pepper) compete with it.
- **Silhouette:** the egg, the archive drums and the sacs read. The lesser ground works merge into one comb of rectangles.

### Three directions (for the lesser works, the blocking finding)
1. **Kilns and sacs.** Ground works are ribbed bulb kilns with off-centre vent stacks. Hanging works are ribbed sacs on a neck. The ribs and the bulge carry the biological read, and the plates stay machine.
   - Bottle kilns, https://en.wikipedia.org/wiki/Bottle_kiln: a bulb-shaped industrial body that still reads as built.
   - Weaver-bird nests, https://en.wikipedia.org/wiki/Ploceidae: pendant sacs on a neck.
2. **Library racks.** Each work is assembled literally from acc_parts.rs's shared kinds (Vat, PumpBulb, Globe, Valve, Gauges, Fins, Hatch) by its layout engine on a 6-15-block sheet. This is true to "shared library first", but those parts were drawn at Accumulator scale and turn to mush at this size.
3. **Barnacle crust** (the strange one). No separate modules: the lesser city is one crust of calcified tubes grown over the rock and up the filaments, each tube with a process mouth at its tip, thickening with mass. Reference: https://en.wikipedia.org/wiki/Riftia_pachyptila. It would be unforgettable, but it risks reading as reef rather than machine, which is under the 75% mechanical rule (20 Dec).

### Recommendation
Direction 1, with one library part from direction 2 on every work. I drew it at game size so the builder has something to match: out/critic-tmp/director-home-build/kit-game.png (2 px a block, as the game shows it) and kit-close.png (6 px a block). At 2 px a block the kilns read as ribbed, stacked organs, not as boxes.

On the city as a whole, I back the art critic's challenge: draw the city once with the world renderer (swarmview's band, fx::emit light), and run only the smoke, the band's drones and the couriers live. That is what H1 already asked for.

### Style choices (W, F and B are new; C4r and T6-T9 replace or extend earlier choices)

**Lesser works**
- **W1. Silhouette.** The widest row sits 30-40% of the way up and is at least 1.4 times the neck's width. The neck is the top 30%. No straight vertical side runs longer than 4 blocks. The crown steps in twice to a vent stack 2 blocks wide, 3-5 tall, at least 1 block off-centre, its top block soot (FIRE 6 or 7). No flat top wider than 4 blocks.
- **W2. Ribs.** Every third row over the lower two-thirds: an OIL 0 band 1 block proud on each side, with the row above it lit (the material's step 0).
- **W3. Root claws.** 2-3 footings, 1 block wide, reaching 1-3 blocks into the rock: one at each end and one off-centre. No flat base.
- **W4. Sinew.** Each ground work has one PRIMER 3 sinew, 1 block wide, to a neighbour or to the band, sagging at least a quarter of its span (2 blocks minimum). Biological parts stay at or under 25% of a work's blocks.
- **W5. Hanging works.** A 3-block neck, widest at 60% of the length, a rounded bottom, ribs every 3 rows, and a 1-block drip that forms and falls at random every 4-9 s.
- **W6. One library part on one side only,** touching the body, 2-4 blocks: a Valve wheel (BRASS 1-2), Gauges, Fins, a Hatch or a PumpBulb.
- **W7. Materials.** Bodies take palette steps 1-3 as they are; drop `to_lum` (art critic, finding 11). Step 0 only on rib tops and the crown's lip. Noise of ±8% on 2x3-block plates. Each work gets:
  - one OIL 0 streak from the window, 1 wide and 2-5 long;
  - one rust bloom (RUST 1-2, 2x4) under a rib on the side away from the part;
  - its lowest 3 rows at 60%.
- **W8. Values.** No block of a lesser work above 120 except its 2x2 window. A work's mean stays between 55 and 85, so steel bodies use STEEL 2 only.

**Forge and city**
- **F1. Break the mirror** (after the Bessemer engraving, https://en.wikipedia.org/wiki/Bessemer_process):
  - the mouth cocked 3-4 blocks off the axis;
  - a gear rack on one trunnion only (BRASS 2, 3 wide, a tooth every 2 blocks);
  - a blast pipe 3 blocks wide sagging down the other flank into a wind box at the base.
- **F2. Piers, not posts.** Two piers 6 blocks wide at the plinth, tapering to 4 at the trunnion (habit 10).
- **F3. The skin.**
  - Riveted bands every 7 rows: 1 block wide, rivets every 2, the top lip lit.
  - TEMPER heat tint down from the mouth: steps 0, 1, 2, 3 over 12 rows. That is what TEMPER is really for.
  - 3-5 slag runs (FIRE 5-6), 3-8 blocks long, from the lip.
  - The pale patches go.
- **F4. Sky behind the city** at 14 or less, galaxy core included. Glow is light, and light comes only from processes (H6).
- **F5. The hoard's strata** drawn the way the world draws each material, in bands of whole blocks, never mixed per block.

**Survey bowl** (Denge, https://en.wikipedia.org/wiki/RAF_Denge; photo saved in out/art-refs/home-base-build/denge_s.jpg)
- **B1. The block.** Drawn in section, as everything is: a concrete trapezoid 2R tall with a 1.5R base, its back sloping 1 in 3 and stepped every 3 rows, its foot buried 3 blocks in the ridge.
- **B2. The dish.** Cut into the upper front as an arc of radius R, at least R/3 deep, opening up and away from the city.
- **B3. Concrete in STEEL.** STEEL 2 body; a lit inner face 2 blocks thick in STEEL 1; formwork seams every 3 rows and 1-block rain streaks at 75%. The top rim is at least 4 blocks thick, so the shape never thins to a horn.
- **B4. The pickup.** A 1-block OIL pole, 5 long, from the dish's middle, with a 2-block ION 2-3 glint at its tip. It touches the body (habit 18).

**Cards**
- **C4r. The grade by heat (red heat, https://en.wikipedia.org/wiki/Red_heat).** Each letter has a body and a lit top lip:

  | Grade | Body | Lip | Luminance (body / lip) |
  |---|---|---|---|
  | F | FIRE 6 | STEEL 2 | 58 / 102 (cold iron) |
  | D | FIRE 5 | FIRE 4 | 53 / 95 |
  | C | FIRE 4 | FIRE 3 | 95 / 159 |
  | B | FIRE 3 | FIRE 2 | 159 / 206 |
  | A | FIRE 2 | FIRE 1 | 206 / 235 |
  | S | FIRE 1 | FIRE 0 | 235 / 254 |
  | S+ | FIRE 0 | FIRE 0 | 254 (white) |
  | S++ | FIRE 0 | FIRE 0 | 254, plus 1-block FIRE 2 drips under the letters and 2-3 rising sparks |

  No blue or purple anywhere on the ladder. The ladder is drawn on the mock sheet.

**Trip out**
- **T6. The last frame is the run's first frame without its panels:**
  - the same camera centre and zoom;
  - the target's own galaxy sky, with the aberration easing into it over the last 1.2 s;
  - the body as the run first draws it (fog, black).
- **T7. The body grows on the 2-px grid only.**
  - It is a silhouette of its real outline, in the fog's colour, with a 1-block rim at the local sky value +25 on the side toward the galaxy core.
  - Never a scaled texture.
  - The surface is first lit by the Accumulator landing.
- **T8. The starter swarm's dot** sits where the Accumulator will land. The panels enter 0.8 s after control passes to the player.

### Ideas for the cinematic critic
- During the hold, the arc's ropes circulate and the cargo pods sway. The swarm moves even when the sky can't.
- I endorse your challenge to stage the pulse in the world over the scar. Until then, use the timing in A2.

### Answers to the critics

**Art, Q1 (which parts make a work biomechanical):** W1-W8. The ribbed bulb, the root claws and one sagging sinew carry it at 2 px a block. The marks are on kit-close.png, not mock.png.

**Art, Q2 (drones or the in-run band; how the edges thin):** One and the same. Draw swarmview's band live (its ropes, millers, three depths and storage drones), not a cached texture.
- Thickness varies 3:1 along the visible length.
- The underside sags 2-6 blocks at each filament's anchor and over the forge.
- No density rise at the edges (15 Dec).
- Occupancy fades to nothing over the outer 35%, in clumps of 4-8 blocks, never per-block random. The top frays 1.5 times wider than the underside.
- Glints ride the ropes, at most 0.5% of the band's blocks at once, all at or under 110.
- Fallback without the world renderer: 2x1 and 3x2 drone glyphs in the cached layer, plus about 300 live particles in 6-10 ropes.

**Art, Q3 (the bowl as concrete):** B1-B4. It is a filled wedge with its back buried, and the dish is a cut in it. The bowl on kit-game.png is drawn at R=12.

**Art, Q4 (the grade colours):** Drop TEMPER and run the whole ladder on FIRE, from cold iron to white heat (C4r). My mistake (habit 36).

**Art, Q5 (the trip out's last frame):** T6-T8. If the black disc in out-10 is a missing draw rather than fog, that is not shown in the evidence, so fix it first.

**Cinematic, Q1 (the arc into the band, and the bulge):**
- **A1. The rope.**
  - 150-400 of swarmview's drone glyphs, their lamps dark (energy spent), 30-60 blocks long, the last 20% sparse.
  - It enters from the left and runs under the band, then rises into it tangentially over the hoard.
  - The head slows from 60 to 8 blocks/s. Each follower trails on the leader's path with 1-3 blocks of sideways wander, re-drawn every 1-2 s.
  - Drones vanish only inside the band's opaque body (nothing from nowhere).
- **Merge.** The pods let go and fall as the pour.
- **The bulge.**
  - Whole blocks: amplitude clamp(round(2 + 2·log10(haul/1e7)), 3, 8) blocks over 30 columns.
  - It splits into two humps travelling outward at 25 blocks/s. Each hump keeps its area (half the height at twice the width, never under 1 block), with stepped tops.
  - The humps are lamp-dark. Behind them the glints come back one by one over 2 s: the master swarm recharging the swarm that came home.

**Cinematic, Q2 (the pulse's form and PLASMA steps):** Both shapes, in sequence, and never a closed ring (habit 17).
- **A2. Timing.** The sky finishes coming in at 0.6 s. From 0.6 to 0.9 s the glints go out from tail to head. At 0.9 s the arc's blocks go white for one frame.
- **The fan.** A ragged rear fan, 70° wide, behind the arc on the side away from the knot.
  - Chunks of 2-4 blocks with 1-3-block gaps, reaching twice the arc's width in 0.4 s.
  - Front chunks step PLASMA 1, 2, 3; trailing chunks PLASMA 4-5.
  - It goes dark chunk by chunk.
- **The scrap.** The consumed share leaves as 40-80 pieces of 1-2 blocks in the arc's own materials, their leading edges FIRE 3 to 5, flung backward and gone by 1.5 s.
- **The knot.** The crush starts at 1.3 s, ahead of the arc. No PLASMA 2-3 block comes within 10 blocks of an ION 1-3 block.
- **At spectacle 0:** a fan 1.2 times the arc's width and 20 pieces.

**Cinematic, Q3 (the haul's colours on the arc):** Yes, but as cargo.
- **A3.** 1-block pods slung under at most 1 drone in 4, coloured in the world's colours for the top 3 materials by share, kept within luminance +10 of the drones so the arc stays one silhouette. The drones keep the swarm's colours (OIL, STEEL 2, RUST 3).
- The arc's width scales with log10 of the haul: an eighth to a quarter of the screen for 1e7 to 1e10 kg.
- The pods are what pours into the new stratum.

### Confidence
**Medium.** It rests on:
- measurements of city2.png (crops and test images in out/critic-tmp/director-home-build/);
- the Bessemer and Denge references (saved in out/art-refs/home-base-build/);
- my own mock sheet, which is a sketch, not the build.

**Unproven:** whether kilns 6-8 blocks wide still read as ribbed with the light pass on, and whether swarmview's band can run on the home screen without the world renderer. Benjamin has not yet picked a home-base direction (there is no choice.md), so all of this is still guidance.
