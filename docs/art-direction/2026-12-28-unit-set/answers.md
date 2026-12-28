## Art director: answers to the unit-set reviews (28 Dec)

**My test for the two challenges** (out/critic-tmp/director-unit-set/graft-test.png). I took a 28x11 Tiller-like hull and drew it three ways: today's lamp graft with its disc of TEMPER, veins along the seams, and veins with a small sunk knot. I shrank each to 1, 2, 4 and 8 m a pixel (box filter, no light pass).
- **Lamp:** at 1 m a pixel it reads as a monitor, the art critic's finding. At 4 m a pixel the only thing left is a purple-blue patch. So the TEMPER disc is what the player reads, and it is the wrong thing.
- **Veins:** at 1 m a pixel they read as an infection, the strongest of the three. But I drew them on about a quarter of the hull's blocks, and at 2 m a pixel that turned the whole rust hull khaki and wiped out its livery. Veins need a strict density cap.
- **All three at 4 and 8 m a pixel:** none keeps a pixel above 150. Hull marks alone never make the far read, which bears out the cinematic critic.

### Ruling on the two challenges: merge, both accepted

The cinematic critic is right about what tells the player a unit is Overclocked: its behaviour. The art critic is right about the mark: it lives in the hull, not as a lamp on top of it. The tier language becomes:

**Overclocked, "the infection"** (it replaces Overclocked 1-4 and 7 of the direction; 5 and 6 stay, amended):
- **OC-A. The failure (the main read, at every zoom).** Each unit's work goes visibly wrong in its own way, at least once a minute at play zoom, and the failure can be seen at 8 m a pixel as an effect on the world.
  - Tiller RAMPAGE: boulders thrown into craft.
  - Fracker CREEP: as built.
  - Express THROAT: strays sucked in and crumpled in sparks.
  - Dowser ECHO: the defences' lamps swing toward it.
  - Tender SURGEON: grafts fail and cutters fall.
  - Siphon LUNG: cutters flung.
  - Helios BURNING GLASS: ground scorched.
  - Maw GORGE: the overhang collapses.
  - The built units keep the failures named in the direction.
  - The OC surge is when the failure fires (the critic's `oc_overshoot`).
- **OC-B. The veins (the mark, from 0.1 to 2 m a pixel).**
  - VAT runs along seams the hull already has, 1 block wide, on **6-12% of the hull's blocks** (the cap comes from the khaki result above).
  - Mostly VAT[2], VAT[1] where veins meet, and VAT[0] on at most 2 node pixels.
  - The veins run to the working part and end on it: the claws, the blade, the proboscis, the mouth. They replace the filament, except where a free gap between two bodies needs a sagging filament.
- **OC-C. The knot.** Where the veins meet, off the axis: 3x3 blocks (2x2 under 15 m). It is sunk flush or swollen 1 block proud as a blister. Its rim is VERDI[2] or OIL plates, irregular, never a framed square. The silhouette stays the unit's own, so drop the rule that Overclocked breaks the silhouette by 2 blocks. Elite keeps the silhouette tell; Overclocked owns light and behaviour.
- **OC-D. Heat streaks, not a disc:** see art question 2.
- **OC-E. Light.**
  - The knot sends light at a radius of 6-8 m and at most 0.6 through `fx::emit`, flickering on two unrelated rates (as now).
  - During a surge, a light of radius 3-4 at 0.4 runs from the knot along a vein to the tool in about 0.3 s. The tool's working edge then takes VAT[0] for the rest of the surge.
  - The far read at 8 m a pixel is an irregular VAT glow on the ground beside the unit, plus the failure.
- **OC-F. Motion:** surges and stalls unchanged (E8).
- **OC-G. The takeover:** the courier rope and the pod stay. The pod now bursts into veins that creep out from the clamp point along the seams over 2-3 s, block by block, while the unit convulses. That growth is the beat to film.

The art critic checks the infection on a picture (vein share, top value, knot shape). The cinematic critic checks each unit's failure on a film. **[needs Benjamin]**: VAT stays unapproved, and this tier language does not enter style-choices.md until he approves it.

### Answers to the art critic

**1. A body or veins, and what carries the top step?** Veins, plus a small knot (OC-B and OC-C). A 2-3 lobe organ would still be a thing perched on the hull. The top step is **VAT[0], 220,255,235**, never 255. In the painter it is held at light 1.0 at most: drop the 1.3 surge multiplier at rigs.rs:271 and cap the `emit` at rigs.rs:317 to 0.6. It goes on at most 2 knot or node pixels. During a surge it moves to the tool's edge. The pass test: zero (255,255,255) pixels on any Overclocked hull in any frame.

**2. TEMPER: a ragged-rim disc or seam streaks?** Seam streaks.
- Each streak runs 2-6 blocks along a seam from a vein, 1 block wide, starting at TEMPER[0] (straw) next to the vein and stepping to TEMPER[1] (bronze).
- Only about one streak in three ends in a single TEMPER[2] block, and about one in six in a TEMPER[3] block.
- Straw plus bronze must be at least 85% of the TEMPER blocks, purple and blue together at most 15%. TEMPER covers no more than 1.5 times the vein blocks.
- No band follows distance from a centre, so no disc can form.

**3. The Shepherd's kerf: glass on the ground's own cells?** Yes.
- The kerf band is the cut ground's own cell colour at ×0.55, with seeded irregular cells at the cell colour +40 as glass glints. There is no ION ring.
- Each beam contact is a 2x2 ION[1] with one ION[0] pixel, moving round the circle.
- Behind each contact, 3-5 cells cool through FIRE[1] to FIRE[3] (molten rock) to glass over about 1 s.
- The hole left behind is lined with the same glass.
- The sphere is drawn from the real cells cut out, so it keeps the ground's speckle (cinematic minor 2).

**4. The Eater's exit with no ring and no green.** It is marked by what comes through it, in this order:
- **The interior moves.** OIL[1] depth with rubble blocks in the eaten rock's colours that grow from 1 to 3 blocks as they near the opening and fall out. That is steady motion toward the viewer, not static noise.
- **The claws are lit from inside.** 3-5 claws on one side (E1). The inner block of each claw catches an `emit` from the hole at radius 10 m, tinted by the rubble's average colour.
- **A lopsided edge,** flattened on the claws' side.
- **Smeared stars, optional:** a 2-block band outside the edge samples the background rotated 4-8° about the hole's centre (background cells only, no new colour). Drop it if the starfield can't be sampled.
- The pour should be at least a third of the hole's width (the cinematic critic's thin trickle).

**5. May BURNING GLASS ever rest on the furnace?** Never. Helios 3 holds: energy is carried, never beamed.
- The focus walks at random over ground and courier lanes 40-120 m from the flock, and is never placed on a swarm hull.
- The beam stops at the first solid cell.
- The beam's body is 2 blocks of FIRE[2]-[3], contiguous with steady edges. FIRE[0] appears only in the 2x2 spot where it lands.
- Ground under the spot steps through FIRE, then soot-dark, then glass, so it leaves a scorch trail (cinematic finding 2).
- On an airless body the beam could be cut to 50% dither, leaving the spot to carry it.

**6. The Maw: overlapping plates along the whole spine, or the conveyor showing?** The conveyor showing. Plates along the whole spine would be another repeat, and the conveyor's motion sells power (cinematic finding 2).
- 3-4 groups of 2-4 plates. Plates are seeded at 10-22 blocks long and overlap like millipede body plates, with one OIL shadow row at each overlap.
- Remove the evenly spaced vertical OIL ribs.
- Between groups, 2-3 open stretches of 12-25 blocks show the conveyor: rubble blocks of 1-3 blocks, in the ground's colours, travelling rearward at 4-8 m/s.
- No lattice. At most 60% of the spine is armoured.
- Each group's crown is a different height (±2 blocks) and has its own tooth rhythm.
- The boom becomes a sheathed arm of 2-3 overlapping plates (as the Siphon's proboscis) with spoil pouring off its tip, not a `pen.line`.

### Answers to the cinematic critic

**1. The Maw's bench on a uniform world.** Use fresh rock. Space weathering darkens exposed regolith, and digging exposes lighter, immature rock: fresh craters on the Moon show bright ejecta that fades only over ages ([LROC, "Ejecta sweeps the surface"](https://www.lroc.asu.edu/images/86); [NASA, bright crater rays](https://science.nasa.gov/photojournal/bright-crater-rays-and-boulders/)).
- Every cell the blade exposes, on the bench floor and on the riser, is drawn one step lighter (+15-20) than the untouched surface, and stays that way.
- The spoil heaps use the same light rock with 1-block rubble texture, against the smoother old surface.
- The riser is a 2-6 block step; the top light leaves its face darker, with a 1-block shadow row on the floor below.
- The legs leave irregular 1-block dents every 2-3 m on the floor.
- Result: a light terrace with a dark step, readable at 8 m a pixel. Every digger's scars would gain from this, so it is a ground-wide drawing change: **[needs Benjamin]**.

**2. Express: two-way traffic at 0.5 m a pixel against the nebula.** Value alone fails here, because a dark dart disappears against black space. Split the two streams by how they light and how they move:
- **Down:** dark bodies (OIL wings, STEEL[2] at most) with their one swarm-colour lamp lit. The descent reads as coloured points winding down a funnel that narrows from about 30 m to 8 m radius, fast. Against ground it shows as dark specks.
- **Up:** lamps off. A 2x2 ore block underneath, its top row lit +30 by top light. They climb straight at half the descent speed, packed twice as dense: a warm column the colour of ore.
- Pass test: in a three-colour cut, the down stream holds lamp-colour pixels and the up stream holds ore-colour pixels.
- THROAT: the funnel's last turns pack into a dark mouth of darts, 20-40 m across, with no VAT outline (E1). Strays visibly bend into it.

**3. Helios: a flock shape that holds against the mother swarm.** Use alignment and flash, not outline. Silvery fish schools flash in a wave as each fish turns in sequence ([PLOS ONE 2023, flash waves in schools](https://pmc.ncbi.nlm.nih.gov/articles/PMC10361475)).
- **Every kite is tilted the same way, toward the star.** At 1 m a pixel the flock is a field of parallel slashes, against the swarm's random specks.
- **Shape:** a ragged lens 3-5 times wider than tall, its long side square to the star, flying in the clear band above the swarm's top edge, never inside it. It bends as a whole, so it is not readable geometry.
- **The flash wave:** at seeded random gaps of 3-10 s the flock re-trims. Faces flash STEEL 0 in a wave rolling end to end over about 1 s, each kite for 0.2-0.4 s.
- Between flashes the faces sit at STEEL[2] tinted with the sky, which ends the "white mushroom caps".

**4. The Shepherd tearing free, in blocks.**
- **(1) Strain, 0.8 s:** the tow beam latches. The sphere shudders 1 block from side to side (motion, not shimmer). The beam steps brighter twice. Dark 1-block cracks run 2-4 blocks out from the glass kerf into the ground.
- **(2) Snap:** the sphere jumps 2 blocks in one frame, then eases upward. A dust pour goes along the surface rim (`smoke::pour`, a few small pours spread over a second, not one burst; see the art critic's box finding). 10-20 shell cells peel off the sphere as real debris and fall back into the hole, with 4-8 glass glints among them.
- **(3) Climb:** it tumbles slowly at 5-15° a second, so its strata bands turn.
- **(4) Hold:** the camera holds 1.5 s on the glass-lined hole while its rim slumps 2-3 times over 3-5 s, then follows the ball up past the swarm.

### Confidence
Medium. The merge rests on the shrink test and on the critics' measurements, which agree. The vein cap of 6-12% and the knot sizes are inferred from one mock and need a first film of the Tiller and Maw at 0.07, 0.35, 2 and 8 m a pixel. The fresh-rock bench and the smeared star edge are untested in the game. VAT, the new tier language and the fresh-rock bench all wait on Benjamin.

Sources:
- [LROC: Ejecta sweeps the surface](https://www.lroc.asu.edu/images/86)
- [NASA Photojournal: bright crater rays and boulders](https://science.nasa.gov/photojournal/bright-crater-rays-and-boulders/)
- [PLOS ONE 2023 (PMC10361475): waves of flashes in fish schools](https://pmc.ncbi.nlm.nih.gov/articles/PMC10361475)
- [PMC9214278: detectability of silvery schools by alignment and density](https://pmc.ncbi.nlm.nih.gov/articles/PMC9214278)
