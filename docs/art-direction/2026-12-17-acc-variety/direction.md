## Art director: the Accumulator's five devices, and a parts engine for it

**The obvious version:** The obvious "parts library" scatters greebles (small boxes, pipes, tanks and lights) evenly over the hull and tints them per tier. The obvious way to show "technology coursing through" is lit trim lines in the tier colour. The current build is the second of these. In all-tiers.png (and my crops, out/critic-tmp/director-acc-variety/bodies.png) the lobes, crown, cleft, maw, collar, cell and pods are the same blocks in all five panels. What changes:
- the stacks;
- the colour of the 1-block plate lips (pink, violet, blue);
- the heart.

The first idea for the engine, the greeble carpet, hasn't been built yet. I name it here so nobody builds it.

**Defaults spotted** (new, for habits.md):
- **24. The dead centre.** The holding cell is a 42 × 41 m near-black louvred square at the middle of the face (energy_art.rs:1252-1263). It is the largest, darkest and most rectangular shape on the machine. It joins the dark core above it into a column up to about 70 m tall in tiers 0, 2, 3 and 4. I measured value under 0.17 on each panel: a dark run 44-55 m wide. Instead: a framed window onto the device (choice 9).
- **25. Tron trim.** The technology is drawn as lit lips on every plate band in the tier hue. At 2 m a pixel, fusion and antimatter read as hooped barrels (habits 9 and 16 on the skin). Instead: the plates go back to rest areas, and colour appears only where a medium shows through glass, a grate or a vent.
- **26. The greeble carpet** (predicted for the engine). Parts spread evenly with nothing flowing between them read as noise at 4 m a pixel. Instead: parts sit on a circuit, gather at its nodes, and leave rest areas between.
- **27. Scaffold pipes.** Found in my own mock (mock-pair.png): conduits drawn in plate grey with light rails read as a thin railing. At 4 m a pixel they vanish (mock-tests.png, row 2). Instead: the conduit's body is a step darker than the plates, at least 5 blocks wide, with lit glass in it.

**Readability at game size** (tests.png on the build; mock-tests.png on a block mock of the furnace below; all files in out/critic-tmp/director-acc-variety/):
- **Saturated, lit share of the chassis:** furnace 1.2%, fission 0.6%, fusion 2.7%, antimatter 2.6%, black hole 0.5%, in 2-3 hue families. The mockup's machines: at least 12.7%, in 8 families (its grey labels pull the mockup's figure down).
- **At 8 m a pixel:** all five chassis are one grey bottle around a black square. The device shows only as a small coloured dot below it.
- **Three colours:** all five chassis collapse to the same two greys, and the lip colour is gone.
- **The furnace mock** (cell made a lit firebox window, plus stoves, a gas bridge, a skip hoist, and a cable loom to the pods):
  - The lit share rises from 0.9% to 6.3%.
  - At 8 m a pixel the black square becomes a warm lit window, now the one focal point, and the on-blast stove reads as an orange vertical beside the lobe.
  - In three colours the tuyere stocks hold as a pale comb against the dark.
  - Two failures: the skip track and the gas bridge vanish by 4 m a pixel, and the mock stayed in 2 hue families. So outline parts must be masses, not frames, and every device needs a second medium.

### Three directions
1. **The Circuit (flow first).** Each device is a closed process drawn on the outside: intake, preparation, reaction (the heart), conversion, storage, exhaust. The engine places the stages' parts on fixed mounts, then routes conduits between them. Colour comes only from what flows, seen through glass.
   - Blast furnace plant, 1931 (https://commons.wikimedia.org/wiki/File:Modern_blast_furnaces_(Wonder_Book_of_Engineering_Wonders,_1931).jpg): vessels of unequal height linked by pipes that bridge open air.
   - Tuyere stocks (https://commons.wikimedia.org/wiki/File:Blast_furnace_tuyeres.jpg; https://www.ispatguru.com/blast-furnace-tuyeres-and-tuyere-stocks/): a ring of elbows with peep sights, hardware dark against heat.
   - ASME A13.1 pipe colours (https://blog.projectmaterials.com/pipes/asme-a13-1-pipe-color-coding): the colour belongs to the contents, not the pipe.
   - Sight-flow indicators (https://news.thomasnet.com/featured/types-of-sight-flow-indicators-and-their-applications): windows, plus rotors and flappers that show flow by moving.
   - Murray's law (https://en.wikipedia.org/wiki/Murray%27s_law): the cube of a trunk's radius equals the sum of its branches' cubes.
2. **The Colony.** The lobes become a stem that buds specialised modules, the mockup's makeRefinery growth (a parent, a side, a bridge) on a siphonophore's plan: one stem, repeating groups of specialised zooids (https://en.wikipedia.org/wiki/Praya_dubia; https://pmc.ncbi.nlm.nih.gov/articles/PMC6064665). It gives the most seed variety and comes straight from the mockup. The cost is the bi-lobe tower he approved (17 Dec, "much better"), which would dissolve into a cluster.
3. **The Marble Run** (the strange one). Energy travels as one big, readable token per device, and it rides an exposed track wrapped round the whole body: a coal skip, a fuel pellet, a plasma bead, a trap bottle, a slug. Each beat it drops, rolls, is lifted, trips a valve and swings a lever, so the machine is a visible chain of causes. References: Rowland Emett's kinetic machines (https://en.wikipedia.org/wiki/Rowland_Emett; https://commons.wikimedia.org/wiki/File:Visivision_Machine_by_Rowland_Emett.jpg). It would be unforgettable, but alone it risks whimsy over menace.

### Recommendation
**Direction 1 as the engine, with Direction 3's token as each device's signature, and Direction 2's budding only on the flank slots.** It answers his words directly: "different technology coursing through" is the media, "shared library and pieces unique to each reactor type" is the slots, and "linkage ... even if hidden ... rube Goldberg ... somewhat plausible" is the routed circuit and the token's chain. It keeps the approved silhouette. Both critics reached the vein network independently. This adds outline parts and the chain, which make it a show and not a pipe diagram.

### Style choices
**The engine (shared by every unit).**
1. **The pieces.** The engine has five pieces:
   - **Anatomy:** named mounts per unit class.
   - **Library:** parts. Each part has a size range in blocks, ports, a function class, a matter class (FEATURE_CLASS), tags (`shared` or a device) and a motion rule.
   - **Recipe:** per device, a stage graph with a medium on every edge.
   - **Router.**
   - **Media:** a palette and a motion each.
   The seed picks, `claim`/`roomFor` reserve space, and `wpick` weights shared parts by the planet. Device-unique parts are never weighted by the planet, because they are the identity; only their wear (rust, frost, grime) is. Parts are grafts: each can be switched off alone. Life parts appear only on worlds with life.
2. **The Accumulator's mounts:**
   - A, the cell window;
   - B, the rear outer flank (an outline slot up to 16 × 50 m);
   - C, the shoulder deck (stacks);
   - D, the crown;
   - E, the V of sky (0-1 bridge);
   - F, the front outer flank (up to 12 × 40 m);
   - G, face panels, one per plate band per lobe;
   - H, the collar header;
   - I, the pod column.
3. **Parts per seed:**
   - A, B and F take device-unique parts, picked from 2-3 options each.
   - C as built.
   - D: the unique part or the shared mast.
   - E: a unique bridge with probability 0.6.
   - 3-5 shared parts in G, with at least 40% of the bands and at least two areas of 15 × 15 m per lobe left bare.
   - One collar header.
   - About 10-12 parts in all.
   - **Seed test:** six seeds of one device at 1 m a pixel. Every pair differs in at least 3 of: the option at B, F and D, the filled G slots, the conduit route, the bridge, the stove count.
4. **Routing:**
   - Every part has at least one visible connection, and every flow ends somewhere visible (heart, stack, pod, ground).
   - Conduits are sunk in channels cut into the plates: a 1-block Dark border, a Sinew body, and sight glass 3 blocks long every 10-16 m showing the medium.
   - Conduits stand proud only where they cross air (E) or run along a unique part.
   - Widths follow Murray: trunk 7, branches 5, capillaries 3. Nothing under 3 blocks except the electric looms.
   - Rigid runs are at most 12 m between bone clamps, and each clamp swells by 1 block. No run longer than 25 m without a knuckle (3 × 3 bone) or a part. This covers the art critic's finding 4 on the riser and manifold.
5. **Hidden linkage.** Where a route passes behind a lobe, show a bone flange 1 block wider than the conduit where it enters and where it leaves. Its pulse leaves and comes back after the hidden length divided by the flow speed: the eye fills in the pipe.
6. **The shared library:**
   - pump bulb, 7-9 square: squeezes on the beat and starts the pulses (a heart graft on living worlds, bellows elsewhere);
   - vat, 6 × 10 to 10 × 16: its level is the fill (habit 5);
   - gas globe, 8-12;
   - valve wheel, 5 × 5: turns a quarter on events;
   - bellows joint, 5 × 6: breathes ±1 block;
   - flyball governor, 6 × 10: the balls rise 0-3 blocks with output (https://en.wikipedia.org/wiki/Centrifugal_governor);
   - gauge cluster, 2-3 dials of 3 × 3 with lamp-coloured needles;
   - fins, 6 × 8: their roots glow one step under load;
   - inspection hatch, 4 × 4 with a lit peep;
   - bone braces and eyes, as in the mockup;
   - sinew cable looms with lamp-coloured sparks;
   - **the capacitor ladder:** 6 × 20-30 blocks, 5-8 rungs, above the pods. It charges rung by rung, then sparks climb it bottom to top in 0.3 s into the pods (a Marx generator "erecting": https://en.wikipedia.org/wiki/Marx_generator). Every device ends in it, so every Accumulator reads as one species.
7. **Media and coverage** (art question 4): at 2 m a pixel, 8-14% of the chassis is saturated and lit.
   - The device's primary medium is at most 60% of that, a second medium at least 15%, and the swarm's lamp colour at least 10%.
   - No plate is lit. Media show only in framed glass, grates and vents, with Dark around them.
   - PLASMA 0 and FIRE 0 appear only at events.
8. **Generalising.** Haulers: jaws, hold, thrusters, with ore in the ground's colours and thruster heat. Refineries: the mockup's works become library parts with ports. The sapper: its unstable core as the medium. Cutters only take the medium's colour on their lamp.

**The devices.** Each device gets its media (art question 1), its cell window (art question 3), its outline parts and its token.

9. **Furnace.**
   - **Media:**
     - hot blast: FIRE 3/2 slugs 4-6 blocks long, surging at 6 m/s for 1.5 s on each 6.5 s cough, then creeping at 1 m/s;
     - stove and top gas: SOOT with FIRE 5 embers at 3 m/s;
     - fuel: lumps in the ground's own colours (this fixes the art critic's finding 7).
   - **B:** 2-3 hot-blast stoves, 10-14 m wide and 35-50 m tall, unequal, with stepped domes. One is on blast, with a 2-block FIRE 2-3 checker window. They swap every 40-60 s with a valve clank.
   - **F:** a skip hoist that follows the lobe's curve. A 6 × 4 m car tips into the maw every 20 s.
   - **E:** a gas bridge from the maw over the rear lobe, down into a dust-catcher cone and on to the stoves.
   - **A:** 5-7 copper tuyere stocks of unequal length and spacing (neighbours differ by at least 25%), each with a FIRE 1-2 peep. Behind them the firebox glows over at most 40% of the window, darkest at the top.
   - **Token:** the skip.
10. **Fission.**
    - **Media:** a hot leg of CRIT 1-2 beads, 2 blocks long, at 12 m/s, spaced at random like a Geiger counter (0.2-1.2 s); a cold leg two steps dimmer; STEAM 1-2 flecks rising in the steam lines.
    - **B:** two steam-generator capsules, 10 × 40 m, green glass low and steam glass high.
    - **F:** a pressurizer, 6 × 24 m, with a level glass.
    - **C:** a stepped turbine cone, 30 m, with a governor, feeding the cooling tower.
    - **D:** a fuel carousel, 12 m across, turning one chamber per excursion.
    - **A:** the two primary pump bulbs and the crossing of the hot and cold legs, behind a grate of square holes that glows CRIT 2.
    - The rods get vertebral collars every 6-8 m.
    - **Token:** a pellet.
11. **Fusion.**
    - **Media:** a continuous HALO 2 stream with a HALO 1 bead every 16 m, at 30 m/s, on closed loops; on the cryolines, frost in STEAM 0-1 whose vapour sinks at 2 m/s. It is the only device whose vapour falls.
    - **E:** a beamline of 5-7 bone ring magnets on a 3-block tube, gripped by its drones. This replaces the 1-block arch (art finding 6).
    - **B/F:** two neutral-beam injectors, each in 3 knuckled sections 24-30 m long in all, angled down at the torus and firing 0.5 s HALO 1 pulses; or a frost coldbox, 12 × 20 m.
    - Twisted coils stand proud of the band seams (https://commons.wikimedia.org/wiki/File:Interior_of_W7-X_stellarator.jpg).
    - **A:** an iris porthole of bone blades onto the torus's pink.
    - **Token:** a bead.
12. **Antimatter.**
    - **Media:** violet PLASMA 1 motes in 2 × 3 bottles, one every 10 m. They index 6 m in 0.2 s, then hold 1 s. At the converter each bottle flashes for 2 frames, and the calorimeter glows FIRE 3, fading over 3 s: violet in, heat out.
    - **D:** a decelerator horseshoe of 8-10 magnet blocks (4 × 4), a 240° arc open at the bottom, lit in sequence. Never closed (habit 17).
    - **B:** the trap train, a closed bottle conveyor down the flank to the heart (https://en.wikipedia.org/wiki/ALPHA_experiment).
    - **F:** tungsten calorimeter slabs, 14 × 30 m.
    - **A:** a bubble-chamber window: single 1-block violet spiral tracks curling and fading over 0.5 s (https://en.wikipedia.org/wiki/Bubble_chamber).
    - **Token:** a bottle.
13. **Black hole.**
    - **Media:** reversed. Matter lumps in the ground's colours fall toward the hole, speeding from 2 to 20 m/s. The glass darkens one ION step every 15 m nearer the hole. Out-slugs in FIRE 1 run up the catcher line at 40 m/s.
    - **F:** a Penrose sling, a mass-driver of 6-8 ring coils, 30-40 m long, firing a 2-block slug every 3-6 s. The slug splits at the hole: half falls in dull red, half flies out to:
    - **B:** a catcher horn with a 14 m mouth and ION field ribs inside, which lights the ladder (https://en.wikipedia.org/wiki/Penrose_process: up to 20.7% gain).
    - Every cable on this machine sags toward the hole, not down.
    - **A:** dark glass with ION ribs bowing inward.
    - **Token:** a slug.

### Ideas for the cinematic critic
- **The cascade:** on each stamp, the token runs its chain in 1.5-3 s. For the furnace: the skip tips, the maw flares, the bustle pulses, the peeps flare and the stacks cough.
- **Priming:** at boot the media fill the conduits from the heart outward, glass by glass. One stall and backfire before the flow catches.
- **The refit:** the old medium drains (the conduits go dark top down), then the new one primes.
- **Black hole:** the half-slug falling in dull red while its twin rockets up into the catcher. The ladder fires a beat later.
- **Lever:** take `acc_flow`. Keep `acc_spill` to the lower third of each lobe, on blocks only (choice 54).

### Answers to the critics
- **Art 1:** see choices 9-13 for each device's medium, width, speed, rhythm and steps. The veins show in sunk channels across the seams, on the collar header, up the cleft and in the cell, as sight glass every 10-16 m.
- **Art 2:** the slots and counts are in choices 2-3, and the per-device parts in 9-13. Weight by the planet: yes for shared parts and wear, never for device-unique parts.
- **Art 3:** the cell becomes a framed window per device (A in 9-13). The core's lit mouth shows inside it, which also restores parity with the viewer.
- **Art 4:** 8-14% at 2 m a pixel, split as in choice 7.
- **Art 5:** break the ring. A FIRE 1 arc about 200° on the approaching side, the receding side FIRE 3-4, a gap of at least 3 blocks at the bottom, and FIRE 0 only in a swallow's flash of at most 0.2 s. The rule and 31r win over choice 30.
- **Cinematic 1:** a window, not a cutaway. Only the cell, which is already a hole, changes, so the lobes keep their dark rest areas. The cutaway was rejected on 17 Dec as speckle at 8 m a pixel.
- **Cinematic 2:** sunk. Veins on the lips bring back Tron trim (habit 25). The five flows stay apart at 2 m a pixel by hue (orange, green, pink, violet, ground colour plus blue) and by rhythm (surge, tick, stream, hop, fall). Glass 3 blocks long is 1.5 px there, which is enough to carry colour. Motion carries it at 8 m a pixel.

### Confidence
Medium.
- **High** on the diagnosis: measured on all-tiers.png, and both critics found the same.
- **Medium** on the engine and the furnace. The block mock is crude and on a still, but it shows the window becoming the focal point and the share rising from 0.9% to 6.3%.
- **Low** on the other four devices' numbers: they are untested, first guesses for films to settle.
- The new parts must be tested at 4 m a pixel before building. In the mock, the thin ones (the skip track, the bridge) failed there.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\director-acc-variety\ (bodies.png, tests.png, mock-pair.png, mock-tests.png); references in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\art-refs\acc-variety\contact.jpg.

Sources: the URLs cited inline above, plus https://en.wikipedia.org/wiki/Centrifugal_governor, https://sites.google.com/site/reploglesteel/-b-furnace-skip-hoist and https://ipp.mpg.de/14824/magnetspulen.
