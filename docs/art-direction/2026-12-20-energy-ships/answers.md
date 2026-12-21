(The art director's answers to the build critics, 20 Dec 2026, word for word. The questions were in
docs/critiques/2026-12-20-energy-ships/art.md and cinematic.md.)

## Art director: energy storage ships, answers to the build critics

**The obvious version:** the specimen jar with a candy stripe. A flat side profile, a flank-long window, five equal lit bands, and a squash for the turn. The build is still mostly that. The body plan and kits are right. What is wrong is the drawing of the fluid, the plates and the turn.

**Defaults spotted:**
- **Habit 9, the level as stripes, now in five colours.** In kits-0.5mpp.png every layer's 2-3 blocks are nearly all lit rows (eships.rs:1210-1216).
- **New default, the cage.** Straight vertical joint bars across a dark window, every segment the same.
- **New default, the flat accent.** Accent plates with no grain (eships.rs:683, std 0.0).
- **Habit 17, the outline circle.** The tortoise ring.
- **The card-flip turn.** A 2D squash standing in for a 3D move.
- **Forced equality in the evidence.** Shares of 0.12/0.14/0.12/0.10/0.08 make the flag worse than real play will (the swarm test gives 0.68/0.31). The fix still has to hold at equal shares.

**Readability at game size:** I made a Python mock of the current fluid against the plan below: a 180x20-block window at the brief's shares, drawn at 0.5, 2 and 6 m a pixel and cut to three colours. It is in C:\users\tron\Downloads\DFT\out\art-refs\energy-ships\answers\compare.png; the script is C:\Users\tron\AppData\Local\Temp\claude\s\728335364066\scratchpad\mock.py.
- **Current fluid, three colours:** the whole fluid becomes one pale slab.
- **Current fluid, 2 m a pixel:** five pastel bars.
- **Planned fluid:** a dark body with one lit line per layer, wrapped over a black dome. The dome survives at all three zooms and in three colours, and at 6 m a pixel it shows as a bump in the level.

### Three directions (for the fixes)
1. **Lit lines over dark bodies.** Keep the window and change only the value plan. Cheap, and it removes the pastel. Five lines over dark still reads as strata.
2. **Swollen lenses** (the art critic's challenge, adapted). One bulging window per segment between overlapping tergite plates, with the level continuous through all of them. References: honeypot ant repletes, https://en.wikipedia.org/wiki/Honeypot_ant (the plates part as the gaster swells); oil beetle, https://mdc.mo.gov/discover-nature/field-guide/oil-beetles (bare segmented abdomen).
3. **The Geoid Dome** (the strange one). The singularity does not lie as a bottom band. It pools into one black lens, and every layer and the free surface bulge up over it, the way the sea surface rises over a seamount's mass. The top kind becomes a shape, not a stripe. References: NOAA altimetric bathymetry, https://www.star.nesdis.noaa.gov/socd/lsa/AltBathy/LSA_AltBathy_seamts.php (sea level rises over extra mass); Sandwell, https://topex.ucsd.edu/marine_grav/explore_grav.html.

### Recommendation
Use all three together. Direction 1 fixes the values, direction 2 gives the carapace and the engorged/anemic body, and direction 3 makes the top of the scale the most striking thing on the ship. Each one alone leaves a critic's finding open.

### Style choices (these replace choices 3, 4, 7 and parts of 8 and 9 in direction.md)

**Fluid value plan**
1. **Rows per layer of T blocks (at 0.5 m a pixel and closer):**
   - Row 1 is the lit step.
   - Row 2 is the "under" step, and only when T >= 6.
   - Every other row is the dark body step.
   - Lit rows never exceed max(1, T/3).
   - Pale steps (HALO 0-1, PLASMA 0-1, ION 0-1) are allowed only as one-block-thick lines or as moving single blocks, never as resting areas.
2. **Steps by name. Contrast (lit minus body) climbs about 48, 94, 135, 165, 225:**

   | Kind | Lit | Under | Body | Moving events |
   |---|---|---|---|---|
   | Combustible | FIRE 4 | none | FIRE 5 | FIRE 3 bubble; soot rafts FIRE 6 |
   | Fission | CRIT 2 | CRIT 3 | CRIT 4 | CRIT 0 motes |
   | Fusion | HALO 2 | HALO 3 | HALO 5 | HALO 3 plumes; flare core HALO 1, tip HALO 0 |
   | Antimatter | PLASMA 1 | PLASMA 3 | PLASMA 5 | PLASMA 0 flashes |
   | Singularity | ION 2 rim | none | (8,8,13) | ION 1 / ION 0 hot spots |

   - White events per ship also climb: none, motes about 1 a second per segment, a flare every 3-6 s, flashes 1-2 a second, then the jet.
   - Window light strength stays 0.15 / 0.3 / 0.5 / 0.7 / 0.6.
   - Take the colours from `look::FIRE`, `CRIT`, `HALO`, `PLASMA` and `ION`, not literals. Fades go in palette steps, never `mixc`.
3. **Each interface moves its own way, so no two read as the same stripe:**
   - Combustible's free surface: slow, carrying rafts.
   - Combustible over fission: flat and glassy (the one calm line).
   - Fusion's top: domes 1-2 blocks over each convection roll.
   - Antimatter: a lozenge per segment, 1 block clear of every rib and of the floor.
   - Singularity: the dome (choice 4).
4. **The singularity lens (the Geoid Dome):**
   - **Placement:** one lens per ship, centred at a seeded 0.55-0.7 of the tank's length from the front, 1.2-2 segments wide.
   - **Size:** its area equals the singularity's share of the window, as a parabola, so depth = 1.5 x area / width. At the brief's 0.08 share that is about 40 blocks wide and 10 deep. Never smaller than 8 blocks wide and 4 deep.
   - **Bulge:** every interface above rises over it by 3 x (1 - |dx|/width) blocks, and the free surface rises by half that.
   - **Lopsided** (habit 8): the side facing the heading is steeper.
   - **Rim:** ION 1 on the forward half, ION 3 on the trailing half. 2-4 ION 0 hot spots run along it from back to front at 4 blocks a second.
   - **Motes:** 2-5 one-block motes in the lit steps of the layers above fall into it, speeding up.
   - **Hull:** blocks beside it are one step darker.
   - **The jet** rises from the lens crest.
   - The lens is not a closed curve: the floor bounds it.
5. **Far reads (this revises choice 7; no more forcing every layer to 1 px):**
   - **2 m a pixel (2-block cells):** bands are rounded to whole cells. A band under half a cell is not drawn and merges into the one below. A 1-cell band shows its lit step. The lens keeps at least 4x2 cells: an ION 2 crest cell over black.
   - **6 m a pixel:** exactly three colours in the window:
     - the top cell is the top kind's lit step (the level);
     - the middle is the body step of the thickest layer;
     - the bottom cell is the densest kind present.
     - For singularity, the bottom is 2-3 black cells with one ION 2 crest cell, and the level steps up 1 cell over it.
   - **20 m a pixel:** unchanged from choice 7, but the fill for singularity is ION 2.

**Carapace (biomechanical, not panels)**

6. **Tergites:**
   - Each segment's back plate overlaps the next by 2 blocks: a lit lip (step +1) on its trailing edge and a shadow row (step -1) on the plate under it.
   - Each tergite domes 1 block higher at its middle, so the top line is scalloped and reads as segmented at 2 m a pixel.
7. **Grain on accents:** accent plates take the same per-block `gr` grain as armour (wing-case luminance std of at least 4). Wing cases also get striae: rows of 1-block dark pits running lengthwise, 3-4 blocks apart, broken every 5-9 blocks.
8. **Ribs, not bars:**
   - Joints across the window are 2-block sinew ribs in the membrane colour, bowing toward the head by 1-2 blocks at mid-window.
   - Neighbouring ribs bow by different amounts.
   - Each rib swells to 3 blocks where it meets a plate.
9. **Swollen lenses** (direction 2): each segment's window bows outward with the fill, and the whole ship swells and shrinks with the store.
   - **Full:** the belly line dips 2 blocks at mid-segment and the plates cover 22% at the top and 10% at the bottom.
   - **Empty:** no dip and 34% / 14%.
   - This covers every kit and answers "engorged and anemic" (20 Dec).
10. **Membrane above the fluid:** Metal::Dark grain at step -1, plus 3-6-block stretch marks one step lighter, starting from each rib's top corner at 30-60°. The flat (28,30,32) is gone.
11. **Other body parts:**
    - Legs have three parts: femur 4 tapering to 3 blocks, bowed 1; tibia 3 tapering to 2, with a 1-block spur; tarsus a 2-3-block claw. Joints swell by 1 block.
    - Eyes are an unlit 5x4 Dark oval with one sheen row at step +1.
    - Each segment has one 2x2 dark spiracle above its window at a seeded position. When the store is full it breathes a 1-block STEAM wisp every 6-10 s.

**The densest kinds mark the outside** (cumulative: each kind present marks its own band's height, E7)

12. **Combustible:** belly plates in SOOT steps. A 1-block FIRE 5 drip beads at a belly seam every 5-10 s per ship, falls 3-6 blocks and goes out. Grimy (17 Dec).
13. **Fission present:** rib blocks at the fission band's height carry a steady 1-block CRIT 3 seep on their inner edge.
14. **Fusion present:**
    - Keepers (E2: 3x2 bone, 1 lamp) crawl on the glass at the fusion band: 2 + segments/3, at most 5. They move 1-3 blocks a second, re-target every 5-10 s, and crowd to the last flare.
    - E3 push lines run 2-4 blocks into the band, at most 40% at once.
    - A flare domes 3-5 blocks into the layer above. Where it reaches within 3 blocks of the back plate, that plate bulges out 1 block for 1.5 s and keeps a 3-5-block SOOT 2 scorch for 60 s.
    - Ribs at fusion height are 1 block thicker (stretched).
15. **Antimatter present:**
    - Wall flashes land on the rib block itself: PLASMA 0 for 0.4 s, stepped down, leaving a SOOT 4 scorch for 60 s. At 0.3 a second a ship carries about 18 scorches, a pocked band.
    - The keepers form two teams at this band.
    - E5 burnout every 40-90 s per ship: the keeper falls through the swarm below as a FIRE 5 speck. Its replacement leaves a hatch in the pronotum.
16. **Singularity present:**
    - The back plate over the lens sags 1-2 blocks: a notch in the top line, visible at 2 m a pixel.
    - A 2x2 dorsal spiracle over the lens is where the jet vents into space.
    - Up to 6 outside motes (swarm dust, courier sparks) within 1 L curve in toward the lens over 2-4 s.
17. **Window light:** the window light comes from the lower window side, radius 0.35 L, with two emitters on ships over 6 segments. Its colour is the densest kind's lit step, so the swarm under a singularity ship is lit ION. This removes the checker disc.

**The turn: rear, roll, tip** (a stall turn with a vertical roll in place of the yaw; https://en.wikipedia.org/wiki/Stall_turn)

18. **Sequence, 10 s, always moving except for the hang:**
    1. **Pull up, 3.0 s:** the ship pitches nose-up to 90° in the screen plane. That rotation is free; it is how ships already follow the planet's curve. It climbs about 0.5 L above its lane on its own momentum.
    2. **Hang and roll, 2.5 s:** 0.25 s hold, a 180° roll about the long axis over 2.0 s eased, 0.25 s hold.
    3. **Tip forward, 3.0 s:** pitch over toward the new heading, diving back through its lane.
    4. **Pull out, 1.5 s.**
19. **The roll is drawn as a cylinder, so the silhouette never narrows:**
    - **Mapping:** per column of the body, take radius R = local half-height. A screen offset s across the body at roll φ shows surface angle θ = φ + asin(s/R). For |θ| <= 90°, sample the side picture at w = mid + R sin θ. Past 90°, mirror it (the far flank).
    - **At φ = 90°:** the back plates fill the middle and the windows become slivers at the edges. Add a 1-block dark elytral suture at θ = 90° along the wing cases.
    - **Appendages:** legs fold in for the turn. The horn and mandibles lie along the vertical axis, so only their small dorsal offset turns, by cos φ.
    - **Fluid:** vertical, the layers are perpendicular to the roll axis and do not change through it.
20. **Fluid while pitched:**
    - Tank blocks fill by world height (sorted along world up), keeping shares.
    - The surface lags the pitch with a 0.6 s response, with the choice 8 slosh on top driven by the pitch rate.
    - Vertical, the stack becomes five thick slabs across the body, singularity at the tail. At 2 m a pixel that is the clearest scale read in the game.
    - Tipping out sends a gravity current along the floor.
21. **Grid:** the pitch must not reshuffle blocks. Film it frame-locked at 60 fps before calling it done.

**Tortoise flange** (Q4)

22. **Shape and opacity:**
    - A side view sees the tortoise shield as a dome, not a ring: front lobe 6-10 blocks ahead of the pronotum, hiding the head (drawn over it); 3-5 blocks over the back; a rear lobe 4-8 blocks past the end plate.
    - It is joined to the body along the whole top line and down to the belly line at both ends: one contiguous piece.
    - Opacity is 1/2, in quarters.
23. **Veins:**
    - Reticulated like the real shield's clear margin (https://uwm.edu/field-station/tortoise-beetle/, https://mdc.mo.gov/discover-nature/field-guide/golden-tortoise-beetle).
    - 1-block Dark veins radiate from the top line every 6-9 blocks, unevenly, crossed by 1-2 irregular cross-veins, so the shield reads as cells.
    - Where the veins meet the edge, it thickens to 2 blocks. There is no continuous rim.
24. **Cell colour, stepped by fill:** at 2/3 full or more, the densest kind's body step; from 1/3, its darker step; under 1/3, FIRE 5.

**Small kit fixes**
- Stag: the far mandible 4 blocks back, with a 3-block tine.
- Firefly: the lantern 3 rows of Bone with the window above it.
- Bombardier: wing cases Metal::Dark with an ION 4 sheen row.

### Ideas for the cinematic critic
- **The rear** is the turn's beat: the stack shown upright as slabs, the dome at the tail, then the dive.
- **A delivery** is a bloom of the delivering kind along the floor, 8 blocks wide, lifting every interface by 1 block for 2 s, timed to the courier's actual arrival. I support `spectacle_store_bloom`.
- **The jet** rises from the lens crest out of the dorsal spiracle into space.
  - At spectacle 0.35: 2 blocks wide, 0.6 L long, 1.2 s, every 25-40 s.
  - At spectacle 1: 3 blocks, 1 L, 2 s, every 15 s.
  - Every interface it passes kicks 2 blocks. At 6 m a pixel it is a 1 px line 20-35 px long: the far signature.
- **The harm beat:** a burnt-out keeper falling through the swarm. I support `spectacle_containment` driving the flare, flash and burnout rates.

### Answers to the critics
- **Art Q1:** both. Lit rows scale with thickness (choice 1), and the under and body steps go one step darker (choice 2). Neither is enough alone.
- **Art Q2 and cinematic Q1:** it never reads as a band. It is the dome (choice 4): the only shape in the window, the highest contrast, the only thing everything else moves round, with the jet as its far signature. The ION rim covers only the crest, so it never becomes a white stripe.
- **Art Q3 and cinematic Q2:** neither a 45° yaw (that needs a voxel beetle and still passes edge-on) nor a card flip. Rear, roll and tip (choices 18-21): pitch is free in a side view, and a roll keeps a cylinder's silhouette.
- **Art Q4:** neither as asked. A dome of reticulated half-opacity cells with veins radiating from the body (choices 22-24). That is how the real shield looks from the side, and veins are the beetle's real structure.
- **Art challenge:** adapted.
  - **Taken:** the overlapping plates, the swollen window per segment and the honeypot swelling on every kit (choices 6-9).
  - **Rejected:** windows that each show a single colour. The level must read as one continuous line (habit 5), and Benjamin asked for layers that "stack on one another logically like oil and water" (20 Dec), so the stack is the point.
  - The flag is solved by values, distinct interfaces and the dome, not by hiding the layers.

### Confidence
Medium. It rests on:
- the critics' measurements, which I checked against kits-0.5mpp.png and kits-2mpp.png;
- the Python mock (compare.png): the dome reads at 0.5, 2 and 6 m a pixel and in three colours;
- the altimetry sources for the bulge.

Not tested:
- the cylinder roll and the world-height fill in motion;
- shimmer during the pitch, which needs a frame-locked tape.

Sources:
- [NOAA altimetric bathymetry](https://www.star.nesdis.noaa.gov/socd/lsa/AltBathy/LSA_AltBathy_seamts.php)
- [Sandwell, marine gravity](https://topex.ucsd.edu/marine_grav/explore_grav.html)
- [UWM tortoise beetle](https://uwm.edu/field-station/tortoise-beetle/)
- [MDC golden tortoise beetle](https://mdc.mo.gov/discover-nature/field-guide/golden-tortoise-beetle)
- [Stall turn](https://en.wikipedia.org/wiki/Stall_turn)
- [Honeypot ant](https://en.wikipedia.org/wiki/Honeypot_ant)
- [Oil beetles](https://mdc.mo.gov/discover-nature/field-guide/oil-beetles)
