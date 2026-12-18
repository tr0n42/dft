## Art director: the exotic devices, answers after build round 1

I read the three reviews, startups.md, choice.md and the evidence. I looked at designs-1mpp (crop: out/critic-tmp/director-exotic/d1_hearts.png), designs-4mpp (d4.png) and the three startup sheets.

**The obvious version:** the build is past the orb in a cage. The star reads as a ragged star, and no cage closes round anything. Three defaults have come back in the details:
- **Antimatter is a dumbbell.** Two flat lilac coins joined by a line (d1_hearts.png, middle): a molecule glyph, made worse by passing through each other every 3 s.
- **Every beam is the same white line.** The birth beam, the meal jets and the lash are all one stroke (startup-blackhole 32.6 s and 36.0 s).
- **Mechanisms on clocks:** pushes, spikes and the arc all step on shared beats.

**Defaults spotted (new, for habits.md):**
- **27. The dumbbell:** two discs and a bar read as a molecule. Instead, two bodies that lean toward each other (teardrops), with no bar.
- **28. One stroke for every beam:** beams that differ only in where they sit. Instead, each beam gets its own colour family, texture (smooth or knotted) and direction of travel.
- **29. The shared clock:** many parts re-rolling at one instant. Instead, each part has its own phase and its own random interval.

**Readability at game size** (designs-4mpp, L > 150 in each row's first design):
- Fusion 127 px and antimatter 90 px: their energy leads the unit, as E6 asks.
- The black hole 35 px, as an orange-and-blue blob. It isn't yet E9's "dark spot with an orange crescent": its blue talon arcs are as bright as the disk.
- Fusion's pink core spine reads as strongly as the star at 4 m a pixel (two suns again).

### Three directions
Unchanged: Benjamin's pick ("Leash + trails") stands. These answers refine it.

### Recommendation
- **The art critic's challenge, in full:** every exotic energy is drawn with shared painters. Benjamin said these themes return on later units, so the painters are the family.
- **The cinematic critic's dark flash:** the black hole's birth.
- **The accuracy critic's dose field:** fusion's everyday harm, with the lash kept as the rare paid spike.

Choices E27-E44 below; E4, E5, E10 and E25 revised.

### Style choices (revised and new)
**Shared painters (the art critic's challenge).**
- **E27. Four painters for the whole family, with the device supplying only numbers.**
  - **Rope:** every flare, lash and keeper push. A continuous body with steady edges, after the 9 Dec beam ruling: never a chain of puffs.
  - **`look::Cloud`:** the antimatter stars, the strike and the black hole's implosion.
  - **The ion beam:** the orbital birth beam.
  - **The fusion star:** keeps its own granule painter (E10). The art critic says it works, and a photosphere is not a cloud.
- **E28. Every state change eases.** Side, pull, crowd, slack and scare go to their new value over 0.5-1 s. Each keeper's push, each spike and each arc point keeps its own phase and random interval (habit 29). Check: at 0.25× speed, no keeper moves more than 1 block a frame.
- **E29. Nothing pops.**
  - Flares, lash tails and jets grow from their root, then drain back along themselves or travel out and fade (fast in, slow out).
  - A burnt keeper never returns to its orbit. Its place is taken by the replacement rope (E5).

**Strain (cinematic Q1).**
- **E30. The energy shows the strain.**
  - The star's radius varies with angle. It bulges 2 blocks (lever 0) to 5 (lever 1) toward the side with the fewest pushes, easing over 0.8 s.
  - Every push that lands dents the rim 1 block, with a 2-block ION 1 contact.
  - Keepers stay 3×2 (E2), but the block facing the energy takes the energy's step 3 as a rim light, so they read on grey smoke and on space alike.
  - New lever `acc_strain`: bulge, bristle length and how often the scare comes.
- **E4r. Bristles: the spacing wins over the count.**
  - Every 3 blocks, with neighbours differing by at least 1 block; no 2-3-2-3 comb.
  - Each has one column on its energy side lit at the energy's step 4, so the bodies separate from one another.
  - Under a 16-18 m cradle that means 6 bristles, not 9-15. Changing an approved rule is **[needs Benjamin]**. Until he answers, the extra bristles go on the stalk's last 6 m.
- **E5r. Burnout at the body's real gravity, with a ground check.**
  - Struck by a lash, a keeper is thrown 8-15 m/s along the lash. On a 5 km body it drifts, tumbling.
  - It lands as a FIRE 5 speck at the cell it actually hits.
  - If it hasn't landed by 60 s, it fades evenly over 1 s.
  - Lever 1 burns 3-5 keepers a lash.

**Fusion.**
- **E31. Small flares are open hooks (art Q1).**
  - Two twisted strands of 1 block each (the lash's rope, smaller), rising from one foot.
  - The far end never comes back down: it frays into a spray of 3-6 single blocks.
  - Height is 0.3-0.6 of the star's radius; none before the star is fully grown. Never a closed loop.
- **E32. The lash goes to the ground** (all three critics).
  - At lever 0 the simulation aims it at the ground and the drawing reaches exactly the sim's kill line: a part of its own, `acc_lash`, at 1.0 at the real end (accuracy 1).
  - The lever scales thickness (2 to 4 blocks a strand), head size and splash, never length.
  - At the touch, 4-8 ground cells are thrown sideways (the 9 Dec ion ruling) and the touched cells scorch FIRE 3, then 5, then SOOT, held 120 s.
  - Each burnt cutter flicks FIRE 1 for 0.1 s and falls as E5r.
  - The kill test is distance to the line segment (accuracy 3).
- **E10r. The star follows the burn** (accuracy 4).
  - Banked: 70% of its radius, granules HALO 1-2 with no HALO 0, no flares, keepers slow.
  - Burning: eases to full over 2 s.
  - The sim should spread fusion's burn evenly over time (burn at the rate the cells leave) rather than burn 1% of the time in bursts, or the star sits banked. That is the author's and the accuracy critic's call; the art asks only that it look steady.
- **E33. Dose, the everyday harm** (the accuracy critic's challenge, adopted). This replaces E13's hard 3× edge within 20 m.
  - Cutters' lifespan drains in proportion to burn power / r².
  - Their lamps step toward FIRE 4 with the dose.
  - A cutter killed by dose falls as E5r.
  - This meets "within a minute visibly harms something" without the lash. E14's photogram and E15's sunburnt track also follow burn power.
- **E34. Fusion's iris and core spine top out at HALO 2** (two suns).

**Antimatter.**
- **E35. No orbit: a hauled pair** (cinematic 2, art Q2).
  - Centres 16-28 m apart. The gap wanders as the two teams push, re-drawn every 4-12 s at random and eased over 1.5 s.
  - The axis between them rocks ±20° in the same way.
  - They overlap only in the scare and in the strike's 0.8 s warning, so the startup's split stays unique.
- **E36. Surfaces.**
  - Each star is a `look::Cloud` in PLASMA: a slowly churning core of PLASMA 1-2, lit from above, its edge broken in blocks, with no outline.
  - It stretches 1-3 blocks toward its partner (a teardrop, a contact binary's shape), more as the gap closes.
  - PLASMA 0 sparks only on the facing sides.
  - The bar goes (habit 27). The bridge is sparks between the tips, drawn only when the gap is under 20 m.
  - The stars' size follows the stored charge (cube root, from the seed's size up), not the clock (accuracy 4).
- **E37. Its far read** (cinematic Q4) is two points at least 2 px apart that flare together. Whenever the gap falls under 18 m, both stars and the bridge step to PLASMA 0 within 0.15 s and ease back over 0.6 s. The keepers make that happen at random, every 4-12 s: E9's blink with no clock.
- **E38. The strike's flash** is the toybox's own antimatter burst (`look::Cloud`, PLASMA), at `acc_annihilation`. No bullseye.
- **E39. No plume at all on antimatter's stacks.** It burns nothing. Its crown is the horseshoe (E6).

**Black hole.**
- **E40. The birth: the dark flash** (the cinematic critic's challenge, adopted; cinematic Q2):
  1. The beam swells over 0.6 s.
  2. For 0.4 s a front runs inward from 120 m to the hole. Each lit solid cell it passes (ground, legs, hull, smoke) drops one light band, and every light within 120 m falls to a third.
  3. 0.2 s of nothing: even the beam is cut at the mouth.
  4. The disk lights from the hole outward, its approaching side first, over 0.6 s, and the world's light returns tinted FIRE.

  It never draws on empty sky, so its edge is the world's own outline, broken by terrain and machine. That keeps it from being New 24. Check: three colours on the darkest frame show no circle.
  - The Einstein arc's stars slide out to their lensed places during step 4 (E26): space bending is the reveal.
  - Meals get a dip of half the depth, with no beam.
  - On the `acc_birth` lever, as the cinematic critic named it.
- **E41. The orbital beam: through the V and into the maw** (art Q3), as R3 has every delivery arrive.
  - From the top of the screen it is the ion beam's painter: straight, continuous, ION, 3 blocks wide (lever 0) to 9 (lever 1), entering the V of sky and stopping at the maw's receiver. Its light lands on the cleft's faces.
  - Inside the body it is the core's own medium: the spine glows ION 1-2 down the core. It is never a line painted over plates.
  - Below the collar, a 2-block beam runs from the mouth to the neutron star.
  - It costs the swarm energy (accuracy 10; the amount is theirs to set).
- **E42. The neutron star:** a 3-4 block ION 0 point with a stepped ION 2-3 corona. Its two polar beams do not spin: they wobble ±15° over 4 s, eased (slow churn, never spin).
- **E25r. Jets: the disk's fire, in knots** (cinematic Q3).
  - A continuous FIRE 3 body 2 blocks wide, with FIRE 1 knots of 3 blocks travelling outward at about 60 m/s. It grows from the hole over 0.3 s and drains from its base over 1 s, the last knot travelling out.
  - **Up:** harvested. The jet enters the cradle and rises inside the core as knots of medium: what the device is for.
  - **Down:** waste, and it reaches the ground (accuracy 10). The ground's own cells scorch 4-6 blocks wide (FIRE 4, then 5, then SOOT, held 120 s), and dust is thrown sideways.
  - No meal within 20 s of birth.

  ION travelling down against FIRE knots travelling up, so the two are never the same stroke (habit 28).
- **E43. Spikes are the ground itself** (art Q4, accuracy 7).
  - Only cells the sim marks loose rise. Each spike is the cell's own colour, lifted 1-3 blocks, with its former place left empty.
  - Each spike re-rolls on its own phase.
  - Over bedrock, nothing.
- **E44. One inflow** (art Q4, accuracy 11).
  - Specks and smoke share the same 2-3 unequal arms. Each speck joins its arm at the nearest point, with 0-2 s of delay and ±40% speed of its own, in its cell's own colour until FIRE 3 and then 1 within 10 m.
  - Check: in any frame, the specks 10-40 m out lie on at most 3 arcs of under 90° each. No ring.
  - Smoke is removed at the hole, and the arms run whether or not they're on screen.
  - Growth comes from the kg eaten, booked in the sim (accuracy 6, cinematic 6).
  - The talons' cusp arcs step down to ION 3-4 so the disk's crescent leads (E9).

**Startups.**
- **Cherenkov** (cinematic 4, accuracy 9): ION 2-3 for the glow's body, white only in each rod step's flash. It rises with power, brightest at work, with blue light on the cradle's underside.
- **The furnace:** a whoomph of FIRE 2-3 out of the mouth on a stamp, then a SOOT puff from every stack 0.5 s later.

### Ideas for the cinematic critic
- **The tug of war:** antimatter's drama is the gap. Watch it close, see the flare, see the teams haul. At movie lever, let the scare drag the hull 1 block toward the side that slipped.
- **The dark flash is the black hole's only white-free climax.** Keep the disk's first light small and lopsided so the darkness is the thing remembered.
- **The lash's ground splash:** let a keeper's speck and a cutter's speck land among the thrown cells, so the cost reads in the debris.

### Answers to the critics
**Cinematic 1, strain:** the energy bulges toward its slack side and dents where pushes land, and the keepers are rim-lit (E30). Bigger keepers would break E2. Tethers would make a spoked wheel, which is habit 17.

**Cinematic 2, the dark flash:** dim what is already lit, with a front running inward, and never paint on sky (E40).

**Cinematic 3, the jets:** yes, FIRE and in knots. Up is harvested inside the core, down hits the ground, and no meal within 20 s of birth (E25r).

**Cinematic 4, antimatter's far read:** two points that flare together whenever the keepers let them near, at random (E37).

**Art 1, small flares:** an open two-strand hook that frays at its far end, at most 0.6 of the star's radius, never on a seed star (E31).

**Art 2, the antimatter stars:** `look::Cloud` churn in PLASMA, teardrops toward each other, sparks on the facing sides. No orbit: a hauled pair (E35, E36).

**Art 3, the orbital beam:** down through the V into the maw, carried in the core as medium, then a short beam from the mouth (E41). It differs from the jets in colour, texture and direction (E25r).

**Art 4, spikes and specks:** the real loose cells, in their own colours, their places left empty. Specks ride the smoke's arms with their own delays (E43, E44).

**Findings I side on:**
- Art 1, 2, 6 and 11: all of them. E28 and E29 restate the fixes.
- Art 7: E4r.
- Art 8 / cinematic 8: E34 and E39.
- Accuracy 2: the lash, zaps and eating wait for wake_s and pay from the charge.
- Accuracy 5 (cells that can never ship) is a budget fault outside art, but until it's fixed E36's stars never grow. Settle it first.
- Accuracy 8: E5r.
- E10 against art-style.md §1's "pure white only for the hottest instant": E10r removes HALO 0 from the banked star, so the conflict appears only while it burns.

### Confidence
- **Medium-high** on the diagnosis: the code paths the critics cite, plus d1_hearts.png and d4.png.
- **Medium** on the dark flash and the bulge: not rendered. They need a tape at 0.25× and a still at 8 m a pixel.
- **Lower** on the numbers (gap 16-28 m, dose scale), which are first guesses.
- E4r needs Benjamin.
- E10r's look depends on the sim spreading fusion's burn evenly.
