## Art director: the home base (megacity, trip, hoard, target cards)

**The obvious version:** The megacity is a side-on skyline of grey flat-topped towers on a ground line, with grids of lit windows. Each of the five buildings has a floating label and a glow outline on hover, and the city grows by adding towers at the ends. The trip is radial hyperspace streaks with a big centred date and a progress bar. The cards are three equal portrait cards, each with a lit sphere and a grade badge coloured like loot. The hoard is flat discs. Nothing is built yet, but the proposal points at three of these: "streaking block stars ... a moving mark" (item 2), "nodes sized by mass" drawn like the tree page (item 3), and a grade ladder with no colour rule (item 4). My own first fill for the city (mock2.png) also fell into the box skyline.

**Defaults spotted** (new habits 29-33 for habits.md):
- **29 The box skyline:** a row of flat-topped rectangles on a ground line. I made it myself in out/critic-tmp/director-home-base/mock2.png, along the ground. Instead: works built up from the rock and hung down from the band, stepped and rounded, joined by filaments.
- **30 Hyperspace streaks:** lines radiating from the middle to say "fast" (proposal item 2). Instead: aberration, see T1.
- **31 The rarity rainbow:** grades in grey, green, blue, purple, gold, like loot. Instead: a heat ladder, see C4.
- **32 The glow outline:** a building outlined on hover. Instead: the building lights itself and the rest of the screen dims.
- **33 The clean infographic:** flat saturated discs and rings on black (treepage.rs:85-115, `disc` and `ring`). That suits shares, but not pages that show matter.

**Readability at game size:** I drew two rough 1-block mocks of my recommendation at 480x270 blocks (mock.png and mock2.png; the tests are tests1.png and tests2.png).
- **Silhouette (filled black):** the converter egg, the listening bowls and the hanging core column read. The trommel merged into the box fill and was lost, so it needs round end rings and clear space around it. The hoard reads only as a cut-away hole (dark air, not wall).
- **Blur to 1/8:** only the forge, the hoard's strata and the band survive. That is right for one focus, but the survey array's blue glints vanish.
- **Three colours:** the cut was sky 8, rock 18 and one tan at 56 that swallowed every work and the forge's fire. Bright blocks were 1.3% of the frame, and the band's teal ropes held 72% of them, so they competed with the forge. Two causes: the focus was too small (an 11x7-block mouth), and the works sat too close in value to each other. With the rock darkened to 25, the city did separate from the ground. Choice H4 sets the numbers.
- **Survey slices** (slices.png): resolution as accuracy reads at once. At 8-block cells the core is ambiguous, which is the point.

### Three directions
1. **The Section.** Home drawn the way runs are: a cross-section of a home rock with the city packed on it and dug into it, Kowloon-dense, every module a working machine with one process window. The master swarm's band arcs overhead and the city grows up toward it and down into the rock. References:
   - Terasawa's cutaway of the Kowloon Walled City, https://www.thisiscolossal.com/2024/07/kowlooon-walled-city-illustration/: every cell a different activity, an uneven roofline, growth by accretion.
   - Hashima, https://en.wikipedia.org/wiki/Hashima_Island: a city that covers its whole rock.
   - mockups/swarm-foundry.html: modules with windows glowing in many colours, cables sagging between them.
2. **The Bivouac.** No ground. The master swarm builds the city out of itself: the band grown into a living ceiling, the works hung under it like organs, joined by filaments, in deep space. It thickens by the in-run rule (STORE_KG_PER_M2). References:
   - https://en.wikipedia.org/wiki/Bivouac_(ants): army ants build their nest from their own bodies.
   - https://en.wikipedia.org/wiki/Black_smoker: chimneys that grow from what they vent.

   Most true to "the master swarm", but it risks reading as a swarm rather than a city.
3. **The Geode** (the strange one). Home is the hollowed carcass of a world, drawn as a full cross-section disc. A rind of rock surrounds a cavity, the city grows inward from the rind like crystals, and the forge burns where the core was. Light leaks out only through cracks: from outside it is a dead rock (the Dark Forest). The city eats its own rind as it grows, so the shell thins every run, until at the planetary scale it breaks out. References:
   - https://en.wikipedia.org/wiki/Geode: a cut rind with crystals growing inward around a hollow.
   - The 1892 Hollow Earth map, https://en.wikipedia.org/wiki/Hollow_Earth.

### Recommendation
**The Section, with the Bivouac's band overhead and a hanging archive, lit by the Geode's dark doctrine.** Why:
- It is the game's own medium: after 35 minutes on a slice, the player reads home's scale at once.
- Kowloon density says "megacity" at every zoom.
- The band, thickened by the same rule as in runs, makes the master swarm the creature the player has been watching.
- It can be drawn by the world renderer, so there is no second light engine.

The Geode is the strongest alternative; Benjamin picked the strange direction on 20 Dec.

### Style choices
**Home screen**
- **H1. A world scene, not a separate picture.** The home is drawn by the world renderer:
  - a home body generated from the playthrough seed;
  - swarmview's band for the master swarm;
  - machines from machines.rs and acc_parts.rs;
  - light through `fx::emit`, smoke through the fluid core, the galaxy sky behind.

  An egui raster with its own lighting would break art-style.md §2 (one light pass): **[needs Benjamin]** if a raster is wanted.
- **H2. Layout.** The ground surface sits 62-72% of the way down the screen and the band's centre 12-20% down. The band's thickness follows the master swarm's mass, clamped to 4-22% of the screen's height.
- **H3. The fabric.** The lesser works rise from the rock and hang from the band, joined by sagging filaments 1-2 blocks wide (20 Dec).
  - No flat top wider than 8 blocks; neighbouring heights differ by 3 blocks or more.
  - No window grids (no crew). Each module has at most one process window: furnace, fluid or sparks.
  - Across the screen, the windows come in at least 4 colours.
- **H4. Values,** measured on a frame:

  | Part | Luminance | Other |
  |---|---|---|
  | Sky | 6-12 | |
  | Rock inside | 30 or less | a lit lip of 45+ along the surface, 1 block thick |
  | Works' metal | 45-90 | spread 25+, mean chroma 20+ |
  | Band glints | 110 or less | |
  | Forge | 150+ | over at least 10x10 blocks |
  | All blocks of 120+ | 2-5% of the frame | the forge holds half or more of them |

- **H5. Materials and age.** Every work carries at least two materials from the parts.rs palettes (RUST, STEEL, BRASS, VERDI, OIL, PRIMER, TEMPER), plus:
  - rust blooms and oil streaks under joints;
  - verdigris on brass;
  - a lit top lip;
  - the lowest 2-3 blocks 40% darker (grime at the foot).
- **H6. Dark doctrine.** No floodlights, beacons, blinking lamps or sky glow. All light comes from processes at work, and none crosses rock.
- **H7. The five works.** Each is a distinct black silhouette and a gauge of its own page:
  - **Forge:** a Bessemer-type converter egg on trunnions, 40-60 blocks tall, mouth up (https://en.wikipedia.org/wiki/Bessemer_process). Embers (FIRE 5-6) when nothing is affordable; a white-yellow mouth and sparks when something is. It pours into the rock, and its smoke is fluid smoke.
  - **Hoard:** a cut-away bunker in the rock. One stratum per run, in the colours of what came home and in proportion. Height grows with log10 of the mass.
  - **Archive:** a column hanging from the band, one drum (9-12 blocks) per expedition, banded in that body's materials (after core samples, https://en.wikipedia.org/wiki/Core_sample). A second column starts at 12 drums. A column that reaches the rock roots there.
  - **Wheel:** a trommel drum near the ground, tilted 1:10, with round end rings and perforations (https://en.wikipedia.org/wiki/Trommel_screen).
    - As a placeholder: still, its hatch shut, one amber lamp.
    - No roulette, slot machine, capsule or dice imagery.
  - **Survey array:** concrete listening bowls on the highest ridge, facing up and out (https://en.wikipedia.org/wiki/Acoustic_mirror). One bowl per accuracy level (1-6); survey breadth sets their size. A blue (ION) glint at each focus, and no dish on a mast.
- **H8. Hover.**
  - The work's lamps step up one band, a swarm-coloured pulse runs down its filament, and the rest of the screen dims one step.
  - One line of DFT Block at the bottom left (`FORGE  4 READY`).
  - No outline, no floating label.
- **H9. Growth.** The zoom pulls out with log10 of the mass, so the city keeps filling 55-75% of the frame's width. Old works stay put and become a district. Additions appear during the arrival beat, never between visits.
- **H10. Idle motion.** The band's ropes circulate, a few couriers ply between band and works, the forge smokes. Nothing repeats where the eye can see it (E8).

**Trip**
- **T1. The sky in aberration.** Full black. galaxy.rs's sky crushes toward a point 60% across and 45% down, the knot ahead brightening and shifting a step toward ION blue, everything else going to 6 or less. The effect ramps in over 1.2 s, holds, and eases out over the last 1.2 s. No streaks, no tunnel. Reference: https://hexadecimal.uoregon.edu/relativity/ (the 0.9 c and 0.99 c renders).
- **T2. The swarm.** The arc is a dark silhouette against the knot, a sixth of the screen wide, its glints out (energy spent).
- **T3. The pulse.** The consumed share of the arc's blocks flashes PLASMA 1 to 5 and falls away over 0.4 s. White only on the first frame.
- **T4. The stardate on a split-flap board** in DFT Block (https://en.wikipedia.org/wiki/Split-flap_display).
  - Dark OIL flaps that fall in 3 block-row steps.
  - At most 12 flaps a second are seen: the counter skips values rather than blurring.
  - The year flap gets its own clack.
  - The board slows over the last second and stops on the true arrival date.
- **T5. The route.** A dotted thread along the bottom, the expedition a bead on it (as farview's haulers are), `0.07 LY` beside it. No bar.

**Cards**
- **C1. Slices.** Three cut-away slices, cores shown, in true relative size (the largest 30% of the screen's width at most).
- **C2. Accuracy as resolution.** Survey accuracy sets the cell size (8, 4, 2, then 1 blocks), with unknown cells OIL-dark (slices.png). Noise, never blur.
- **C3. The element list as a drill core.** A vertical strip 6 blocks wide with bands by share; unsure bands are hatched and marked `?`. Survey breadth sets its length.
- **C4. The grade as a stamped DFT Block letter coloured by heat:**

  | Grade | F | D | C | B | A | S | S+ | S++ |
  |---|---|---|---|---|---|---|---|---|
  | Step | TEMPER 3 | TEMPER 2 | TEMPER 1 | TEMPER 0 | FIRE 4 | FIRE 2 | FIRE 1 | FIRE 0 |

- **C5. The time estimate as a block bar:** solid where the estimate is sure, dithered at the uncertain ends.

**Hoard page**
- **M1. Layout.** The tree page's layout, as asked.
- **M2. Nodes are the matter.** Each node is filled with its material's ground texture (grain of ±18%, a second tone, a lit lip). Links are dark sinew, and a bead runs along a link once when a run adds to that node.

### Ideas for the cinematic critic
- **The pulse:** the arc's lights go out one by one, then the mass is shed, then the sky collapses into the knot.
- **The year flap's clack**, alone in the silence.
- **Arrival:**
  - the knot opens back into the sky;
  - the arc merges into the band, which visibly thickens;
  - the haul pours as a falling stream of coloured blocks into a new stratum of the hoard;
  - a new drum lowers onto the archive with a clunk.
- **Buying in the forge:** couriers carry a core from the hoard, the converter tips and blows, and the city is lit orange for 2 s.
- **Budding:** the starter swarm pinches off the band like a drop, and the band thins where it left.
- **The milestone of a playthrough:** the first archive column roots into the rock, closing the gap between swarm and ground.

### Confidence
**Medium.** It rests on four things:
- the cross-section matching how runs are drawn;
- the Kowloon and mockup references;
- two crude mocks and their tests (out/critic-tmp/director-home-base/);
- reusing the world renderer.

**Unproven:** whether the very first visit, with one run done, reads as a "megacity". It needs a seeded starting city with all five works.

References are saved in out/art-refs/home-base/.
