## Art director: the home base, round 2 (answers to the art and cinematic critics)

**The obvious version:** five buildings sit on the rim of an even grey oval of speckle. The pointer drags a magnifier circle around. Hover draws an outline and a label. The map is dots with rings. The build is still mostly this. The complexes stick out of the swarm's top edge, so nothing is hidden. The reveal is a circle that follows the pointer. At three colours the Hoard, the Archive spires, the Labs deck and the Gateway shed are all the same lit-window barge rectangle.

**Defaults spotted** (references are to home-0.png unless named):
- **17, the reticle:** the Accelerator's hoop with posts through it (x 1545-1745, y 770-860), and the Forge's cage of 11 arcs.
- **19, the bullseye**, **21, leopard mottle** and **23, flicker** in the star (crop: out/critic-tmp/director-home-swarm-2/forge4.png).
- **3/6, thin lines:** the violet siphons, 1-2 px wide.
- **5, speckle:** the drones are 3-4 px squares with a 1 px lamp.
- **33, the infographic:** the map's dotted arms.
- **New, 37: One hull for everything.** The barge rectangle is stamped more than 25 times across four complexes, so they read as one container repeated. Instead, each complex gets its own family of parts (S6).
- **New, 38: The lens.** A reveal drawn as a perfect circle that follows the pointer, like a magnifier or a spotlight. Instead, a fear field with lag and clumps (S2).

**Readability at game size** (Python on home-0.png; tests are in out/critic-tmp/director-home-swarm-2/):
- **Brightness:** of the pixels at luminance 170 or more, the Archive area holds 3,259 (ticker text), the Forge 1,413 and the Labs 514.
- **Blur to 1/8:** the brightest cell is not the star but the yellow arm above it (luminance 233 at x 1464, y 232). The vats come next. The swarm reads as one even grey lozenge.
- **Three colours:** the cut is (55,55,55), (21,20,18) and (1,1,1), so no hue survives. The star splits 31/37/33 across the same greys as the barges and drones, so the focus dissolves.
- **Silhouette:** filled black, every complex is a rectangle except the star and the hoop.

### Three directions (how the complexes live inside the swarm)
1. **The Curtain** (the cinematic critic's challenge). The complexes are whole working machines sitting deep in the mass, 50-70% veiled, with their process light leaking through. The swarm parts in front of the pointer and closes behind it in a wake. References:
   - Storms et al. 2019, starling escape patterns, https://pmc.ncbi.nlm.nih.gov/articles/PMC6404399/: take the vacuole and the flash expansion, a flock opening around a threat with no fixed edge.
   - The fountain effect in fish schools, https://en.wikipedia.org/wiki/Shoaling_and_schooling: the school splits and re-forms behind the predator.
2. **The Beard** (the art critic's challenge). Each complex is a frame clad in docked drones. Hover undocks them. Reference: festooning bees, https://ucanr.edu/blog/bug-squad/article/festooning, where a living mesh of bodies hangs on a structure and follows its shape. Its strength is that the complex is literally part of the swarm, at one grain. Its weakness is that at rest you see five lumps of drones, and the reveal shows bare frames, which is less payoff than a working machine. It also can't touch the star (E1).
3. **The Flinch** (the strange one). Nothing local. The whole mass recoils from the pointer like a touched Mimosa (https://en.wikipedia.org/wiki/Mimosa_pudica): the lobe over a complex draws back 30-50 m and bares the complex whole. It is unforgettable, but if the whole outline moved on every pointer move it would make people seasick.

### Recommendation
**Direction 1, with direction 2's beard as the veil's inner layer, and direction 3 only on a hover that dwells.**

The two critics agree on most of it:
- the complexes belong inside the mass;
- the reveal must be the drones acting, not a lens;
- the body has to part too;
- there must be no rim;
- hovering should be an event.

They disagree on what you see at rest: a skeleton clad in drones, or a machine under a loose veil. I pick the veil. Three reasons:
- Benjamin asked for the complexes to be built "using the procgen tools we built for orbital production structures" (23 Dec), so the hulls stay real machines.
- "the swarm reveals it fully" implies something hidden that is worth seeing.
- The star can't be clad (E1).

The beard keeps what is right in the art critic's idea. A hover first undocks the drones clinging to the hardware (the event), and then the curtain opens.

### Style choices (H11-H20 for the home base; checkable on a frame or a tape)
- **S1. One grain.**
  - The scene is laid out in **640 x 360 cells**, each 2 m (S stays 2). That makes the scene 1280 x 720 m, so scale today's layout constants by 0.85.
  - Pixels per cell: g = max(1, floor(min(W/640, H/360))). That is 2 at 720p, 3 at 1080p, 4 at 1440p and 6 at 4K. Any extra window is sky.
  - Every block sits at whole cell coordinates.
  - **One run block = one cell for every machine** (barges, eships beetles, the Accumulator, parts). Delete HOARD_K 0.85, the Archive's 0.6·(1−0.12k) and the deck's 1.4. Size varies by picking a bigger design, never by scaling.
  - Drones:
    - far layer: 1 cell;
    - mid layer: 2x1 cells (body plus a tail cell, heading snapped to 8 directions);
    - near layer: 2x2, and one in three gets a 1-cell lamp;
    - lanterns: a 3x3 cross.
  - No drone part is smaller than a cell. Lamp glimmer changes at 1.5 Hz or slower.
- **S2. The fear field (the pointer).** All of it is stateless, so it fits swarm() as written.
  - Keep 1 s of pointer history.
  - Each 12 m clump of drones reads the pointer at its own lag, τ = 0.05 + 0.75·hash^1.5 s (±0.05 s per drone).
  - Presence eases in over 0.25 s and out over 0.7 s. That fixes `(_, t) => t`, which has no easing.
  - R = 110 m × (0.8-1.25 per clump); r = distance / R; f = exp(−(r/0.85)²).
  - Push outward by only 0.3·R·exp(−r²).
  - The rest is thinning: drones with hash < clamp(1.25f − 0.15, 0, 0.92) dive into depth. They are drawn at far-layer value, at most luminance 30, lamps off, so they are still there, not vanished.
  - I simulated this: visible density is 0 inside 0.4R, 0.1 at 0.6R, 0.4 at 0.8R, 0.8 at R, and never above 1.11 beyond. The build's rim is about 2.5 times its surroundings.
  - At spectacle_home_flee 0 / 0.35 / 1: τmax 0.5 / 0.8 / 1.6 s, and R 90 / 110 / 150 m.
- **S3. The body parts.**
  - Drop the static 5 m tiles. Body blocks are 2x2 cells, OIL 0-1 with Metal::Dark grain, and 1 in 12 carries a dim RUST 3 or STEEL 2 glint (no lamps).
  - Cache the body's vertex buffer, copy it each frame, and rewrite only the blocks inside the field's box. Those get the S2 displacement, and their opacity steps down in quarters by f, in 3x3-block clumps.
  - No body block sits at full opacity where f > 0.6.
- **S4. The veil at rest.**
  - Centre the complexes at Hoard (−390, 85), Gateway (0, 95), Forge (380, 70), Archive (−360, −90) and Labs (370, −85).
  - The outline swells over each complex to cover it by 30-60 m, with waists between at 0.45-0.55 of the greatest thickness. Top and bottom edges are independent noise, and no two lobes are the same size (±25%).
  - Measured on hull cells, each complex is 55-70% covered. Its brightest 2% (windows, arcs, vat glow) always shows through.
- **S5. The beard.**
  - Docked drones cover 45-60% of each complex's hull cells: never its windows, never the energy. They are mid-layer marks, lamps at 25%, on the hull's upper side and edges.
  - When the complex's reveal goes above each drone's threshold (ranked nearest the pointer first), that drone flies a curve of 1-2 s out to 40-120 m away from the pointer.
  - They re-dock over 2 s in follow-the-leader ropes of 5-12.
  - A hover that dwells 0.25 s grows the opening to the complex's own outline plus 8 cells, never an ellipse around its box.
- **S6. A family of parts per complex**, each drawn through `parts::blocks` at its requested w and h in cells, never resampled:
  - **Hoard:** barges.
  - **Archive:** spires stacked from K::Capsules, K::Coldbox and K::Calorimeter, stepping in toward the top, each crowned by a K::Ladder (its Marx-generator spark climbs it). Arcs jump from the Ladder's drawn top cell.
  - **Labs:** see answer 3.
  - **Gateway:** see the cinematic answer 3.
  - **Forge:** see answer 4.
- **S7. Values.**
  - 60% or more of the frame's pixels at luminance 200+ lie on the star, its flares and its beams.
  - The tickers stay at luminance 150 or less (ION 3 body; the newest character ION 2).
  - The ends of each ticker step down three characters into darkness, never clipped mid-glyph.
  - The arm above the star drops to BRASS 1-2, with only its pouring lip at FIRE 3.
- **S8. Light:** see the light paragraph under answer 4.

### Answers to the critics

**Art 1 (streams or a hollow):** Both, layered. The docked drones peel off into streams (S5): that is the "running away". The loose swarm thins in depth with a lagged wake (S2), which leaves no rim. Thinning, not pushing, is what kills the ring: a pure push has to pile the drones somewhere.

**Art 2 (one grain):** S1. Set the zoom so the cell is a whole number of pixels: 640 x 360 cells, which scales to every common screen. Redraw the beetles at one cell per eship block, like the barges. Don't move S.

**Art 3 (parts):**
- **Gateway:** the masts become the cradle ribs below. Part::Mast survives only as aerials of 8-12 cells on two rib tips. The crane becomes a Part::Clamp holding an umbilical. The scope tube carries K::Fins and K::Gauges.
- **Accelerator, hoop:** replace it with a **K::Beamline** that snakes between the vats with right-angle turns: a HALO 2 beam 2 cells thick with HALO 1 beads. A **K::Horseshoe** clamps each bend (open yokes, never closed), and the line ends in a **K::Calorimeter** beam dump.
- **Accelerator, vat frames:** the frames go. The vats are **K::Vat** at 14-20 x 34-48 cells, whose own walls are the frame, fed by K::PumpBulb with K::Valve wheels. A K::TrapTrain carries samples between them, and dim drone glyphs hang inside, twitching.
- **Accelerator, globes:** they become K::Globe sitting on the deck, touching it. One K::Bubble chamber is the visible experiment.

**Art 4 (the star):**
- **The star itself.** Use the rules of the Accumulator's fusion star (acc_devices.rs `fusion`, E10):
  - granules of 3-5 cells with lanes between them, re-forming over 6-10 s;
  - the outer 2 cells a step down;
  - 1-2 connected spot groups, at most 6% of the disc;
  - a bulge toward its slack side.
- **Its stages:**

  | Stage | Granules | Lanes |
  |---|---|---|
  | 0 | FIRE 2 | FIRE 3 |
  | 1 | FIRE 1 | FIRE 2 |
  | 2 | FIRE 0-1 | FIRE 2 |
  | 3 | HALO 0-1 | HALO 2 (the fusion family) |
  | 4 | ION 0-1 | ION 2 |

  The disc's median luminance is 180 or more at every stage; the build measured 59.
- **Containment from one side only:**
  - two Part::Clamp arms and a cluster of three K::Pylons with iron bristles, all rooted in the foundry hull at the lower right, covering at most 120° of the limb and reaching to within 3-5 cells of it;
  - 14 keepers (E2: bone drones of 3x2 cells drawn from the swarm) making E3 ION pushes.
- **Harm:** drones that stray within 1.3 star radii burn out (E5), one to three a minute. That gives a scorched clearing that fades smoothly, not a ring, and it is the "visibly harms something within a minute" the exotic-device choice asks for. The foundry's faces toward the star carry TEMPER 0-2 scorch.
- **Siphons:** K::Beamline beams in the star's own stage colours, leaving radially for 6-10 cells and turning once into each beetle, with beads running outward.
- **The ticker:** yes, it steps down (S7).
- **Light (S8, which art finding 3 asks for):** the star emits through `fx::emit`, reaching 3.5 star radii in its stage's step 1. Drones on its side get a 1-cell rim of light, and drones in front of it stand out dark against it. The vats and arcs emit at half that radius.

**Art 5 (the slice):** Neither of the two options as asked. Every frame, rotate the slice from its source with **Paeth's three-shear rotation** (https://ocf.berkeley.edu/~fricke/projects/israel/paeth/rotation_by_shearing.html), with the angle snapped to 1/512 of a turn.
- Each shear shifts whole rows of cells, so every cell keeps its colour (the 20 Dec ruling).
- The source has as many cells as the display: 2 px cells at 1080p, which is 96 cells for a 192 px slice.
- Steps of 1/32 of a turn would pop.
- Unknown cells are OIL 1.
- Add the cinematic critic's scan line: a 1-cell ION 3 column sweeping across every 6 s.

**Cinematic 1 (a body that parts):** S3. Body blocks are the swarm's own dark material at 2x2 cells, kept in a cached vertex buffer and patched only where the field is. They step down in opacity quarters in clumps, and they move with the same field as the drones. It stays one mass because outside the field nothing changes.

**Cinematic 2 (a destination star):** A diffraction-spike star (https://en.wikipedia.org/wiki/Diffraction_spike, where brighter stars throw longer spikes).
- **Core:** a 3x3 plus, its centre FIRE 0 and its arms the grade's lip step from C4r.
- **Spikes:** 1 block wide, on the axes only, never diagonal, stepping down the palette.

  | Grade | F, D | C | B | A | S | S+ | S++ |
  |---|---|---|---|---|---|---|---|
  | Spike length (blocks) | none | 2 | 3 | 4 | 5 | 6 | 7 |

- **Field stars:** 1 block at luminance 110 or less, 75% cold (ION 3-4 and STEEL) and the rest FIRE 5-6 at 70 or less. No field star uses FIRE 0-4, so warm, bright and spiked always means a target.
- **On hover:** the spikes grow 2 blocks over 0.2 s, and the field dims to 0.7. The route is beads of 1 block every 4 blocks, ION 3, moving outward at 8 blocks/s, with no line between them.

**Cinematic 3 (the Gateway, ready to deploy):** A bud opening. I took the swing arms of a launch umbilical tower (https://en.wikipedia.org/wiki/Launch_Umbilical_Tower) and made them ribs.
- **The cradle:** 5 bone ribs a side, of uneven length (70-100% of the vessel's height), 3 cells thick at the root tapering to 1, with a lit outer lip.
- **The vessel:** the real starter kit at its own blocks. The Accumulator with its legs stowed (18 Dec), and the seed barge slung under it by two Part::Clamp.
- **The starter swarm:** a cocoon over the vessel. It is 2 cells deep when empty and 6-10 deep when loaded, fed by ropes from the Forge.
- **Not ready:** the rib tips curl over the vessel to within 6 cells of each other.
- **Ready:**
  - the ribs splay 25-35° outward;
  - the vessel stands above them;
  - the cocoon's lamps are lit;
  - 3-4 PRIMER 3 umbilicals go slack.
- **The observatory:** a cluster of 3-5 K::Globe lenses on the tallest rib. The lens facing the picked target shows a 2-cell ION 2 glint.

### Ideas for the cinematic critic
- **SEND:** the ribs snap open, the umbilicals drop one by one, and the cocoon flares. The kit lifts off up and to the right (as in the sketch) at the head of a rope of the starter swarm. It punches out through the mass's top edge, and the hole closes over 2 s.
- **Supply ropes as work:** ore from the Hoard to the Forge, new drones from the Forge to the Gateway, 60-150 drones each with lamps lit. Each squad starts where it last arrived.
- **First visit after a run:** every complex is fully bearded. The beards undock in a wave from the Hoard outward while the new barge docks.

### Confidence
**Medium.** It rests on:
- the pixel tests above;
- the simulated density profile for S2;
- the parts' real shapes in acc_parts.rs and parts.rs.

**Unproven:** whether a veil of 55-70% still lets a first-time player find the five complexes. S4's leaking light is the bet, and it needs a tape at rest to check. Also unproven: the body patch's cost, though a copy plus patch should stay under 1 ms.

Sources: [Storms et al. 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6404399/), [Shoaling and schooling](https://en.wikipedia.org/wiki/Shoaling_and_schooling), [Festooning, UC ANR](https://ucanr.edu/blog/bug-squad/article/festooning), [Mimosa pudica](https://en.wikipedia.org/wiki/Mimosa_pudica), [Rotation by shearing](https://ocf.berkeley.edu/~fricke/projects/israel/paeth/rotation_by_shearing.html), [Paeth 1986](https://graphicsinterface.org/wp-content/uploads/gi1986-15.pdf), [Diffraction spike](https://en.wikipedia.org/wiki/Diffraction_spike), [Launch Umbilical Tower](https://en.wikipedia.org/wiki/Launch_Umbilical_Tower).
