## Art critic: the home base as a swarm, and the font pass

**Verdict:** rework. The reused barges, beetles, couriers and drones look like this game. The structures around them are a new set of hand-drawn bars, cones, tubes and outline circles. There is no light pass, and the soft font shows seams.

**Grade:** science fiction (a menu drawn as a scene). Spectacle decides what is there; I decide how all of it is drawn. No numbered direction exists yet for the swarm version: choice.md drops H2-H7 and W1-W8 and keeps "built from the game's own machine generators … drawn by the world renderer". So I hold the work to choice.md, H1, H8, H10, A1 and the standing E1-E9.

### Findings
1. [blocking] **Four of the five complexes are new vocabulary, not the game's machines.** The Hoard and the Gateway are rectangular lattices of straight girders (homeworld.rs:521-565, 579-601; home.png 55-585 × 115-345 and 845-1100 × 110-320). The Archive is six plain symmetric cones (634-653). The labs are test tubes on posts (662-689). All of this breaks 10 Nov (no long rigid bars), 20 Dec (flexible sagging filaments, never girders) and 23 Dec ("built from the machines already in the game … not from a new hand-painted vocabulary"). acc_parts.rs:137-138 already has `Vat` and `Globe`, yet the labs draw their own. Build them from acc_parts layouts on storage or eships hulls, joined by sinew.
2. [blocking] **Outline circles and thin lines.** The globes are dashed outline circles (homeworld.rs:685-688; globe crop at 1600,755). The ring is a closed ellipse (674-679). The masts are 1 px wide at x 883/898/913 (599-602). The dish is an open arc (591-595). The prominences and orbit loops are 1-block chains, and the plasma streams are dotted lines with gaps (803-810). The 9 Dec ruling says a beam is one continuous body.
3. [blocking] **No light.** The scene never calls `fx::emit`. The star lights nothing: not the beetles, the cage or the foundry. Hover is a colour multiply (×1.3 / ×0.7, lines 144-148, 312-318), not a palette step (H8). This breaks art-style.md §2, H1 and choice.md ("world renderer"). acc_parts::draw (1773) already returns its lights.
4. [blocking] **The Forge star breaks the exotic family.** An even, closed cage of 8 plates (608-624) does not touch the star, which fails E1 and E2. There are no keepers and nothing is harmed. The four prominences run on fixed periods (721-731), which fails E8. acc_devices.rs:1262 (fusion) is the house star.
5. [major] **Seven grains in one frame.** Barge cells are 3 px, beetle cells 1 px (`scr_ship` mpp/1.25, line 742), star and spires 4 px, the swarm's body 6 px, the cage 10 px, the masts 1 px. `blk` rounds each block's own centre (132-137), so blocks sit on no shared grid. The swarm's 5 m body blocks fall 6.4 px apart but are drawn 6 px wide, which leaves 1-px seams with the sky showing through (crop 1000-1060 × 540-590).
6. [major] **Colours off the palettes.** Each vat holds 68-105 distinct colours (`g*0.7`, 871-872), and its saturated purple and blue fills read as candy. The hover and dim multiplies (146, 494-499, 818-822) also push colours off the palettes. The swarm's body is a smooth falloff (`0.8+0.3*edge`, 398). The ticker colour is a hard-coded scaling of ION (home.rs:153).
7. [major] **The swarm reads as a membrane.** Measured occupancy is 0.40 and 0.37 at the top and bottom edges against 0.26-0.29 in the middle. The left end drops from 0.57 to 0.04 within 40 px (15 Dec ruling: never densest at the edges). Rope drones get a random lane each (line 460), so no ropes form and the mass reads as even grey gravel.
8. [major] **No focus.** Bright blocks (luminance ≥120) cover 0.87% of the frame. HUD and ticker text hold 43% of them, the vats 20% and the star 11% (§7 One focus, E6).
9. [major] **The homecoming contradicts the trip.** The arc arrives at the right (trip-into-home frame 3). The return stream then enters from the left at x −760 (915) as one single-file sine wave (920). That is something from nowhere and readable geometry (14 Dec rulings), and it is not A1's rope.
10. [major] **Seams inside the soft font's strokes.** Every block is its own contour (blockfont_ttf.py:60-103). The 32 px soft line in fonts.png has seams on rows 176 and 185, and the survey page's title has a seam on row 69 crossing every letter. Merge the contours into one outline (fontTools/pathops overlap removal).
11. [minor] **Archive tickers.** They are overlay text in a box that cuts glyphs at both straight ends (home.png x≈90 "E 2427", x≈545 "YE"), and nothing projects them.
12. [minor] **The Gateway's seed swarm is an even ellipse** (776). builders::draw_site is the house picture of a swarm engulfing a build.
13. [minor] **Tree page labels collide at the new size.** CARGO overlaps Hatches and Bulkheads at y≈820-850, and a branch crosses Matter compression at y 202. Also, the survey page's title reads "SURVEY ARRAY" while the code says "GATEWAY" (homepages.rs:150), so this screenshot predates the code.
14. [minor] **Sky too bright.** The galaxy band has median luminance 47 behind the swarm and the Archive. That muddies the grey swarm (F4 guidance: 14 or less).

### Challenge
Add no new primitives at all. Make each complex a swarm build in progress (builders.rs `Site`) around generated machines:
- the Hoard: storage barges docked hull to hull in sinew;
- the Forge: the Accumulator's fusion heart grown large, with its keepers;
- the Evolutionary Accelerator: an acc_parts sheet (Vat, Globe, PumpBulb) on a barge hull;
- the Gateway: the next starter vessel engulfed.

Every pixel would then come from a painter Benjamin has already judged. Light comes along with acc_parts, and the master swarm literally becomes the city.

### What I'd need to see
- A 20 s idle tape at 1×, a frame every 0.1 s (churn, blinking, the drones' texture).
- A still of each complex hovered (H8).
- A tape of the homecoming.
- The panels at 720 and 1440 px window heights.

### Confidence
High for the code and pixel findings (crops in out/critic-tmp/art-home-swarm/). Medium for motion, which rests on stills only.

### Questions for the director
1. Archive: are the holograms in-world ION blocks projected from the spire tips (as scanlines?), or overlay text in the soft font?
2. Which existing part should a spire grow from (Accumulator stacks or horns, fission rods), and what silhouette rule applies?
3. Hoard: if not girders, what holds the barges: hull to hull in sinew, a raft, or clamped into the swarm's body?
4. Forge: does the star take E1-E9 in full (keepers, harm to nearby drones)? What does each of its five stages look like?
5. One cell size for the whole scene: the barges' (3 px at 1080) for everything, beetles included?
