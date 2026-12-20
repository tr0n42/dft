The art director's answers to the art and cinematic critics' questions (docs/critiques/2026-12-20-accumulator-and-storage/art.md and cinematic.md), 20 Dec 2026, word for word. The storage ships' direction is docs/art-direction/2026-12-20-energy-storage/direction.md.

## Art director: the Accumulator after 20 Dec (flame, claws, power states) and the energy storage ships: answers to the critics

**The obvious version:** a chimney flame is drawn as a burning ball sitting on the stack, with a white-yellow middle and orange and red rings around it. A big foot is a flat pad with toes drawn as lines along the ground. For "the machine shows the economy", the default is to make the heart brighter or dimmer. The current work is the first two:
- The flame in out/tape/flame-c2 is still often a ball. In out/critic-tmp/director-acc2/c2-zoom.png, panel 2 (t+13.35 s, 0.5 m a pixel) shows a ball about 35 x 30 m with a pale core over the stacks.
- The claw is the flat pad (cinematic-acc/anim3feet.png).

The fix is not only smaller numbers.

**Defaults spotted:**
- **Habit 19, the bullseye fireball.** c2-zoom panel 2: FIRE 1 core, FIRE 3-4 rings.
- **Habit 22, the comb, turned round.** Most frames light only one stack (c2-stacks.png).
- **New habit 27, the cylinder flame.** A vent flame poured into fluid cells about as wide as the jet (smoke cells up to 2 m; the jet is 2 m wide) spreads out round and becomes a ball. The grid can't hold a tongue narrower than 2 cells. The belch makes it worse: r 2, fuel 0.05, about 12 times the steady pour (energy_art.rs:1582). The balls in c2 at t+13.35 and t+18.68 are most likely belches. Do instead: a vent flame narrower than 3 fluid cells is a staged tongue drawn in blocks at the lip; the fluid takes only its soot and heat.
- **New habit 28, the skid foot.** A claw whose talons lie along the ground under a pad that touches the ground. With no sky under the foot it reads as a slab (feet.png, about 26 x 2 m). Do instead: the weight sits on the talon tips, with sky under the knuckles and under the pad.
- **Habit 5 (speckle) and the glowstick**, on the full ship (ship-full.png), as found in today's storage direction.

**Readability at game size:**
- **Claw.** I mocked it in Python at 1 m blocks: out/critic-tmp/director-acc2/claw-mock-06.png, and claw-sil-2.png in solid black at 2 m a pixel.
  - Today's foot fills black as a "T" on the ground line.
  - The proposed foot (pad raised 3 m on three arched talons) fills black as a tripod with two sky holes. It still reads as "gripping" at 2 m a pixel, where it is about 7 px wide.
- **Flame.** The tongue I want already appears by chance. In c2-zoom panel 4 (t+26.68) the right stack carries a tongue about 6 x 10 m, joined to its FIRE ring. Cut to three colours it stays "stack + flame". The 35 m ball in panel 2 becomes one blob that covers two stack tops, which is Benjamin's "obscures the smokestacks".
- **Ships at 6 m a pixel.** The swarm band is grey at about 105 with green specks (wide-crop.png). A sac lit in the body step of the swarm's own colour (luminance about 120) disappears in it. Only a core step at about 200 or more, or a sac hung out in black sky, can be seen.

### Three directions (for the flame and the feet; the ships keep today's Replete Comb)
1. **Flare stack.** A steady jet that follows the burn, a pilot flame when idle, and a soot gout on the cough. Reference: gas flaring, https://en.wikipedia.org/wiki/Gas_flare (a pilot that always burns; black smoke when the gas is rich). Take from it a flame with only three states, each readable at a glance.
2. **Wellhead.** The flame fills the throat at its root, then turns hard into a black column 10-20 times its height. Reference: the Kuwait fires, https://commons.wikimedia.org/wiki/File:Operation_Desert_Storm_22.jpg (already fluid-fire choice 14). Take the ratio and the hard change from flame to black.
3. **Throat fire** (the strange one). No flame above the lip at all. The fire lives inside the chimney and shows through 1-block slots cut up each stack, like a cupola furnace's tuyeres, so the stack glows like a lantern and only soot leaves the top. It might be wrong, because Benjamin asked for a flame, but no other machine in the game would look like it.

The feet borrow from the scrap industry's orange-peel grapple. Its tines hang from a hub and close in from several sides, so the load sits inside the curve and never under a flat face (https://www.cat.com/en_US/products/new/attachments/grapples/orange-peel-grapples/130702.html). They also borrow from the raptor's foot: long front talons, a short thick hind toe, and the weight on the curve.

### Recommendation
Direction 1 shaped by Direction 2, with Direction 3's slots kept as a small accent (choice F6). It answers every one of Benjamin's 20 Dec words:
- "Tied to its vent": the root sits on the lip.
- "Not a fireball": the tongue is at least twice as tall as it is wide, with no pale core.
- "Turns into its smoke": a black column from the tip.
- The three states (pilot, working, full) give the cinematic critic his economy for free.

### Style choices
**The Furnace's stack flame (art Q1)**
- **F1. Staged, not poured.** The tongue is drawn in FIRE blocks at the lip (shared fx particles for the breaking flamelets). The fluid gets the heat and soot at the tip, not the fuel. This is the 13 Dec shortcut: at 0.25-2 m a pixel the eye can't tell, and the outcome is the same.
- **F2. Root.** The bottom flame row is the row directly on the mouth's top block, with 0 blocks of gap in every frame. The root is the mouth's inner width (the mouth minus one block each side): 2-4 blocks on today's 4.5-6 m mouths. Set `stack_fire_lift` to 0 and keep it there.
- **F3. Shape.** A tongue, widest at 30% of its height and never more than 1.5 times the root (at most 6 m), tapering to a 1-block tip that leans 1-2 blocks downwind. Bounding box height at least 2 times its width in every frame. That is the test against the ball.
- **F4. Length follows the burn** (burn_frac smoothed over 3 s):
  - full burn: 8-10 m (16-20 px at 0.5 m a pixel);
  - half burn: 4-5 m;
  - below 0.3: the pilot (F7).
- **F5. Steps.**
  - FIRE 2 only as a pocket 1-2 blocks wide in the lower third, at the root.
  - FIRE 3 for the body; FIRE 4 for the edges and the upper third; FIRE 5 at the tip.
  - Never FIRE 0 or 1 in the steady flame. FIRE 1 is allowed only at the root of a cough, for 0.2 s.
- **F6. The stack's own fire.** Keep the 2-block FIRE ring 3 m under the mouth (devices choice 10). Add 1-2 slots of 1 x 2 blocks lower on the tallest stack, glowing FIRE 4 and dropping to FIRE 5 between coughs.
- **F7. Every stack, its own rhythm.**
  - At burn 0.3 or more, every mouth is lit.
  - Neighbouring lengths differ by at least 25%, and one stack is dominant.
  - Each puffs about once a second (1.5/sqrt(D), D about 3 m), on its own phase.
  - A flamelet 1-2 blocks across breaks from the tip on each puff and goes FIRE 5, then SOOT, within 2 m.
  - Below 0.3 burn, the pilot: one 2-block FIRE 3 tongue on the tallest stack only.
- **F8. The cough** (devices choice 10, on the stamp, the payoff or the bank-down):
  - The tongue doubles (16-20 m, still at most 6 m wide) for 0.4 s.
  - At once a SOOT 5 slug twice the mouth's width leaves the lip.
  - Soot, not fuel: a cough never makes a wider flame than F3 allows.
- **F9. Into its smoke (art finding 2).**
  - From the tip, a SOOT 4-5 column at least 3 flame lengths tall before it joins the general smoke. It is the darkest smoke in the frame, at least 15 under the smoke body round it (habit 24).
  - Soot cells within 1.5 flame lengths of the tip, and the column's underside, take FIRE 5 in patches of 3 or more blocks. No halo sprite.

**Claws at 0.35-0.6 m a pixel (art Q4)**
- **C1. Three talons, not four, unmirrored.**
  - Outer (away from the body): 13 m, root 4 m (4 blocks).
  - Hind (toward the body): 8 m, root 3.5 m.
  - A dew talon of 6 m under the pad, angled down, most of it hidden.
- **C2. The knuckle rises to 0.5 of the talon's length** (outer 6.5 m, hind 4 m above the ground; today 0.3). The last 2 m of each talon falls within 20° of vertical and bites 1 block into the ground.
- **C3. The pad rides 3 m up on the talons.** It is 9 m wide, the leg's end width (Benjamin 17 Dec, 15 to 9 m). The weight shows on the tips only, with at least 3 x 5 blocks of sky under each knuckle and between the pad and the ground.
- **C4. Tones.** Talon body Armour; upper edge 1 block Bone lit; lower edge Dark; the last 1.5 m Bone lit 0.75, so the points of contact are the brightest part of the foot.
- **C5. The test.** At 2 m a pixel, filled solid black, the foot shows at least two sky holes. At 0.6 m a pixel no planted talon is under 3 px thick at its root.
- **C6. Lifted.** The talons curl under the pad into a fist (tips within 2 m of the pad's midline), so the open-and-plant reads as a gesture.

**The full ship's membrane (art Q2).** Three named steps made from the swarm's light colour `lc`. Add them to look.rs as a palette, `REPLETE`:
- R0 = lc mixed 45% toward white (luminance about 200 or more);
- R1 = lc;
- R2 = lc x 0.55.

How they lie on a sac:
- **M1. The R0 core** is one blob, 25-35% of the sac, high (toward the keel) and off-centre.
- **M2. R1 is the body. R2 is a belly crescent** 2-3 blocks deep and runs along the plates' edges.
- **M3.** Dither only on the boundary between steps (a ragged edge 1 block wide). At most 15% of a patch's inner blocks are dithered, and none on a checkerboard.
- **M4. No fill line inside a sac.** The gauge is the count of full sacs plus the one swelling (storage choice 7). A horizontal level line in a sac is habit 9.

**Generated ships (art Q3, cinematic Q3)**
- **S1. Fixed in every ship:**
  - the bone keel with its lit top rim;
  - sacs hung planetward on sinew necks;
  - REPLETE membrane, with the plates turning to islands as it fills;
  - one telltale block, off-centre.
- **S2. Varies with capacity:**
  - bud: 1-3 sacs, keel 24-50 m;
  - bough or cluster: 4-7 sacs, 60-120 m;
  - rosary or forked bough: 8-12 sacs, 130-200 m, the fork at most one branch.

  The seed sets the temperament, which sacs are biggest and the bends. Capacity is the sacs' total area (storage choice 3).
- **S3. Never, so none reads as a mass ship:**
  - a box hull, flat sides or cut corners;
  - towers, pods or belly vents;
  - ore or rock colours;
  - any straight run over 25 m.
- **S4. Gathering.**
  - Keels sit in the bottom 10-20 m of the swarm band, and the sacs hang 0-30 m out under it into clear sky.
  - Ships come in 2-4 trusses along the band, each of 1-5 ships.
  - Gaps vary by at least 30%, and the depths below the band vary, so no two neighbouring ships hang at the same depth.
  - The newest truss is nearest the Accumulator's courier thread.
  - Each ship leans with the band's wave, up to 8°.

**Finding the ships (cinematic Q2)**
- **V1. In black sky, under the band**, never inside it (S4).
- **V2. At 6 m a pixel**, a charged sac shows an R0 point of at least 2 x 2 px, the brightest thing in the band region.
- **V3. Empty**, a sac shows its plates' Bone rim at least 40 over the sky.
- **V4.** The drones thin within 8 m of a keel (storage choice 11), and the courier thread ends at the sac that is filling.

**Banked and starving (cinematic Q1).** The states are read from smoothed burn_frac and from reserve against cap:
- **E1. Banked:** reserve at 97% of cap or more; it leaves at 93% or less.
- **E2. Starving:** delta below 0 and reserve at 5% of cap or less.
- **E3. Working:** everything else.
- **E4. Timing.** A state holds at least 10 s, and moves between states take 4-6 s. That kills the on/off flicker at the cap.

The Furnace in each state:

| | Banked | Working | Starving |
|---|---|---|---|
| Heart | FIRE 4-5 embers, one FIRE 3 crack of 3+ blocks | as built | FIRE 1-2 pocket 40% of the heart, all grate tongues lit |
| Stacks | pilot only (F7) + a thin SOOT wisp | F4 jets | all jets full, a cough on every stamp |
| Lobe seams (devices choice 9) | FIRE 5 | as built | FIRE 3 |
| Fuel couriers | hold in a loose stack 20-40 m off the bay, slow and uneven orbits, bay full to the brim | as built | tight lanes at 1.5 times the speed, half the gaps, no milling |
| Export cells | reach the ships and stop | as built | peel off into the band within 30 m, never reaching the ships |

The other devices, one line each:
- **Fission:** the aperture shuts to 4 m when banked and opens to 12 m when starving.
- **Fusion:** flares no more than one in 20 s when banked, every 2-4 s when starving, with the keepers crowding.
- **Antimatter:** three times the annihilation sparks when starving.
- **Black hole:** its jets stay tied to the matter it eats (Benjamin 18 Dec). Only its containment strain shows the state: the cusp arcs flicker ION 1-3 when starving and hold ION 3 when banked.

### Ideas for the cinematic critic
- **The probe** (his challenge, taken): the foot hangs open (C6), the talons splay, the outer tip taps once, and 2-4 DUST blocks trickle away. On loose ground it lifts and moves 3-6 m; on firm ground the knuckles drop 1 block (the clench), then the stamp and the cough (F8) land together. Vary it: one tap, two taps, a reject in about one step in five.
- **The pilot moment:** at the bank-down, the jets shrink to the one pilot tongue, then one last soot cough at 2.5 s (already built). The machine visibly exhales.
- **Starving on screen:** cells peeling off before they reach the ships, so the sky's fruit visibly isn't getting fed.

### Answers to the critics
- **Art 1 (the flame):** F1-F9. Yes: a steady jet that follows the burn, with the cough tongue on top on the stamp. The belch becomes soot, not a fuel gout (F8). Fix the belch first: it is the most likely source of the remaining balls.
- **Art 2 (the membrane):** M1-M4, the REPLETE steps. A full ship is a hang of fruit, each with a bright high core and a dark belly, not a pill.
- **Art 3 (the ship families):** S1-S4. Trusses under the band, never a line.
- **Art 4 (the claws):** C1-C6. Three talons, the knuckle at half the length, the pad raised 3 m, sky under every knuckle.
- **Cinematic 1 (banked and starving):** E1-E4 and the table. Smoothing and hysteresis are needed whatever look is chosen.
- **Cinematic 2 (finding the ships):** V1-V4. Hang them out of the band; the R0 core beats every drone lamp.
- **Cinematic 3 (fixed against varying parts):** S1 fixed, S2 varies, S3 banned.
- **On his finding 1, framing the feet:** agreed, frame the tower whole; it's his call.

No rule in docs/art-style.md is broken. F1 is a staged effect, and that is already allowed. REPLETE is a new named palette, which is an addition, not a rule change.

### Confidence
Medium.
- The flame findings rest on measured crops of flame-c2 (c2-zoom.png).
- The claw rests on a Python mock (claw-mock-06.png, claw-sil-2.png), not the game's own drawing. The arch is hardcoded at 0.3 in energy_art.rs, so the viewer can't show it with `--set`.
- That the fluid can't hold a 2 m tongue is inferred from the cell size and the pictures. A film at `stack_fire_lift 0` with belches turned off would confirm it.
- The power-state thresholds are untested against the tutorial body, where the reserve sits within 1% of its cap.

Files: C:\users\tron\Downloads\DFT\out\critic-tmp\director-acc2\ (c2-stacks.png, c2-zoom.png, claw-mock-06.png, claw-mock-2.png, claw-sil-06.png, claw-sil-2.png).

Sources:
- [Gas flare (Wikipedia)](https://en.wikipedia.org/wiki/Gas_flare): the always-burning pilot; black smoke from rich gas.
- [Kuwait oil fires, 1991](https://commons.wikimedia.org/wiki/File:Operation_Desert_Storm_22.jpg): flame at the root, the black column.
- [Cat orange-peel grapple](https://www.cat.com/en_US/products/new/attachments/grapples/orange-peel-grapples/130702.html): curved tines closing from a hub, the load inside the curve.
- [Liebherr multi-tine grabs](https://www.liebherr.com/en-us/material-handling/attachments/grabs/multi-tine-grabs/gmm-50-5-4342777): tine shapes for different loads.
