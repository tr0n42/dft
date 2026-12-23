## Art critic: the home base between runs, and the loop around it (design proposal)

**Verdict:** pass with changes. The loop needs nothing new from art except the megacity, the pulse and the trip screen. The proposal describes those three as "drawn in the game's block style" and stops there. No art direction exists for this subject yet.

**Grade:** fiction (a menu, a meta loop, a fictional warp). Spectacle and art lead. I am the arbiter of how all of it is drawn: blocks, palettes, painters, light, motion. Science keeps only the proposal's own consistency.

**No direction exists:** docs/art-direction/ has no home-base or megacity folder. style-choices.md holds only the exotic-device family (E1-E9), and none of it applies here unless a building houses such a device.

### Findings
1. [major] **The megacity must be drawn by the world's renderer, not painted as an egui page.** proposal.md:63 calls it "a full-screen picture" whose buildings open full-screen pages. The pages it copies are drawn in egui with `rect_filled` and hard-coded colours (game/src/treepage.rs:84-91, 99-110). Drawn that way, the city gets no light pass (art-style.md §2: "All light goes through the shared light pass"), no machine raster (machines.rs), no materials (parts.rs:22-35 RUST/STEEL/BRASS...) and no swarm drones (swarmview.rs). Every machine on it would be a one-off. This would break §4 ("A new effect reuses the shared painters and palettes, not its own") and the 20 Dec ruling against flat grey panels. It should be a world scene: game camera, galaxy sky, machines.rs/parts.rs/swarmview, lit by `fx::emit`. Egui is for the pages over it.
2. [major] **The obvious skyline is the wrong picture.** "Megacity" invites towers on a ground line. That brings long rigid bars (§3), a box on legs (habits.md #1) and crew-style top blocks (the no-crew rule). Benjamin's rulings point elsewhere:
   - 15 Dec: the main swarm is "a mass of machines similar to our mother swarms" (upgrade-flow.md:30-31).
   - 15 Dec: the mother swarm "will look like a sky city at some point ... amorphous and varying in density".
   - 13 Dec: it is cellular, with no limbs.
   - 14 Dec: it is drawn as drones, not as a texture.

   Extending those rulings: the city is a huge mother swarm. The five buildings are big generated machines held in it, each told apart by its silhouette at screen zoom (habits #3, #16), not by labels or tint.
3. [major] **Growth must add to the city, never re-roll it.** proposal.md:64 says "growing with the mass brought home". If the city is regenerated from totals each visit, it reshuffles. That breaks the 20 Dec rule that a moving shape keeps its blocks' colours, the 14 Dec rule that only resolution may change, and "Nothing pops" (§4). The fix: keep a persistent layout where each run's haul adds to it. Show the returning arc streaming in and joining, the departure in reverse ("nothing from nowhere"). swarmview's rule that thickness tracks the stockpile it holds (swarmview.rs:5) already gives honest growth by mass.
4. [major] **The pulse, the headline beat, has no drawing.** proposal.md:55-57 sets its cost but not its look. Exit's Departure ends with the swarm climbing out (exit.rs header), so the pulse must play on screen before "Gone".
   - Its light goes through `fx::emit`.
   - Its colour follows the 20 Dec ruling that energy's colour comes from its source (the run's furnace tier), drawn in that tier's palette.
   - The mass spent shows as the swarm's arc thinning by that share.
   - Its exit is eased, not a blink (`look::envelope`).
5. [major] **The trip screen contradicts the game and itself.** "A full black screen ... streaking block stars" (proposal.md:59) has three problems:
   - Black replaces the galaxy sky (galaxy.rs, stars.rs), which Benjamin wanted "as interesting as the foreground" (22 Dec).
   - Streaks are thin lines (§1) and the generic hyperspace look.
   - The proposal itself says targets are "too close to move the sky" (proposal.md:101), so streaking stars contradict it.

   Better: keep the galaxy panorama still or slowly drifting, put the travelling swarm in it, and draw the route as treepage-style links of blocks (treepage.rs:126).
6. [minor] **The thumbnail must be the game's own picture.** "Drawn from the body's own cells" is right (it extends the 9 and 14 Dec rulings: ground marks are drawn as the ground). It must also be:
   - a cross-section, not a shaded sphere (§5);
   - at whole metres a pixel (`look::block_m`);
   - in the body's glamour palette (src/palette.rs).

   Drawn in full, it shows the core and veins and gives away what survey accuracy is meant to hide. Draw the unknown interior in the fog's sonar look (fog.rs header) and let accuracy lift it. That is one language for "unknown" across the whole game.
7. [minor] **The menus need a named palette.** treepage.rs:85, stockpile.rs:74-81 and the five new pages would each hard-code their own colours. treepage.rs:454 uses `Color32::WHITE` for ordinary text, against §1 ("pure white only for the hottest instant"). Name one UI palette in look.rs before the pages multiply.
8. [minor] **Hover is the building lit, not a box.** Extending the 9 Dec marker ruling: the hovered building's own blocks brighten (through `fx::emit`). No outline rectangle and no reticle (habits #17).
9. [minor] **Names invite bad shapes.** "Wheel" invites a casino wheel: a closed ring (habits #17) and comic, against the cold tone of the fabricator-tone rule. "Forge" invites a lit furnace mouth, which can read as a face (18 Dec).

### Challenge
Make the home base the arrival scene played backwards, at home. Benjamin's 15 Dec words (the main swarm, "a mass of machines similar to our mother swarms") suggest a home body: a stripped, half-eaten world. Draw the master swarm as a vast mother swarm above it, with the same camera and sky and with machines.rs and swarmview. The five buildings are Accumulator-class machines in the swarm. Clicking one flies the camera to it (camera.rs) before its page opens over the world. The returning arc files into the swarm on screen. Growth comes for free and honestly from swarmview's mass-to-thickness rule, and the ground sets the grain the city is held to. It reuses every painter and makes the home base look like it was always part of this game. A painted egui skyline never will.

### What I'd need to see
- A still of the home base at the zoom it opens at, with its m/px.
- Tapes of the pulse, the trip (8 s) and the arc joining the city.
- The city after runs 1, 2 and 5 from the same seed, to check nothing re-rolls.
- Three thumbnails at survey accuracy low and high.

### Confidence
Medium. It rests on reading the proposal, the code it builds on and the taste file. There are no pictures yet.

### Questions for the director
1. The master swarm as a sky city: over a home body (which: a stripped core, a half-eaten world?) or in open space against the galaxy? What does each give the city's silhouette at the opening zoom?
2. The five buildings (Archive, Hoard, Forge, Wheel, Survey array): what silhouette names each at screen zoom, as big biomechanical machines held in a cellular swarm, without towers, a casino wheel or a face-like forge?
3. The pulse: what does spending all the energy and 10% of the mass look like on the body, in the furnace tier's colour, and how does the swarm leave it without blinking out?
4. The trip screen: if not streaking stars, what moves in those 8 seconds (the swarm, the route, the sky), and how is warp factor shown so a higher warp looks different?
5. Growth between visits: what does the city gain from one run's haul (about 1,800 kt) that the player can spot at a glance on return?
6. One UI palette for the tree page, the stockpile and the home pages: which colours, and where does it sit against the machines' materials (parts.rs)?
