## Art director: energy storage ships, generated procedurally by capacity

**The obvious version:** take today's honeypot capsule and scale it by capacity: a small pill, a medium pill, a large pill, with the seed changing the plate count. Or reskin storage.rs (a box with cut corners, towers, pods and belly vents) with green cells where the ore goes: battery barges. Both are the default. Today's ship is already halfway to the first one. One design is baked at 64 x 26 m (game/src/energy_art.rs:2621-2622, `ship_vox_at`). Up to 64 copies fly in an evenly spaced line, 92 m apart, at the swarm's middle (`draw_ships`, `spacing = 92.0 / alt`). When full, each is a flat green lozenge.

**Defaults spotted:**
- **Habit 5, a level shown as random speckle.** Each membrane block is lit at 0.8 or 1.0 on a per-block hash (`dith` in `draw_ships`). In out/critic-tmp/2026-12-20-accumulator-and-storage/ship-anim.png (crop at x 2800-3400), the full ships read as static, the same thing Benjamin rejected in smoke on 12 Dec.
- **New: the glowstick.** When full, 62-77% of each ship's pixels are one saturated hue, the swarm's light colour (measured on ship-anim.png: median luminance 108, p90 135). There is no core, body or edge, and the plates shrink to a zipper of dark teeth along the top and bottom. Habit 4 (one value everywhere) is back, this time in green.
- **New: the battery row.** Identical ships, evenly spaced, in a single line. This is the programmatic geometry Benjamin ruled out on 14 Dec ("rings, lobes, lattices and even spacing").
- **New: eyes on a store.** The prow carries three lamp blocks in a triangle (`(px+3,1),(px+5,0),(px+3,-1)`). That is a head with eyes on a battery, close to the face ban (18 Dec).

**Readability at game size:**
- **Silhouette (solid fill):** a capsule with a pointed prow. Every ship has the same silhouette, so nothing says "big" or "small".
- **Shrunk to 6 m a pixel** (box filter, out/critic-tmp/director-energy-ships/ships-6mpx.png): a ship is 9-10 x 2-3 px. Empty ones are grey smudges (luminance about 35); full ones are green dashes.
- **The game's own frame** (ships-wide-600s.jpg, zoomed crop wide-crop.png): I could not find the two ships at all. Inside the grey-green swarm band (about 105) they disappear.
- **Three colours:** a full ship collapses to "green pill", an empty one to "dark pill". The fill reads, but the ship never does.
- **A mock of the recommendation** (keel plus hanging sacs, compare.png): shrunk to 6 m a pixel, a 113 m ship that is 43% full reads as a bright run plus a dark run of about 18 x 5 px, and a 185 m full one as a 30 px bright bough. You can't count individual sacs at that zoom, but the size and the lit length both read.

### Three directions

1. **Replete Comb.** Real honeypot repletes don't fly alone. They hang in clusters from the ceiling of a nest chamber, like grapes. Each ship is a hard keel (the chamber's ceiling) with 1 to 12 repletes hanging under it. Capacity sets how many there are and how big. Each sac keeps the approved plate-over-membrane fill. References:
   - https://antwiki.org/wiki/Repletes and the Conway 1986 figure, https://www.gwern.net/doc/biology/1986-conway.pdf: repletes hanging from a dome ceiling, their sizes uneven, their plates becoming islands.
   - https://www.kqed.org/science/1978892/honeypot-ants-turn-their-biggest-sisters-into-jugs-of-nectar: a whole chamber of glistening globes, and how their weight sags.

   What changes: one sac becomes many, the line becomes scattered hanging boughs, and size reads by silhouette.

2. **Volta's Pile.** Volta built the battery while trying to explain the torpedo ray. Its electric organ is a block of columns, each a stack of hundreds of flat electrocytes. A ship is a slab of bony columns standing side by side, like a ray's wing organ. Capacity sets the number and height of the columns. Charge rises up each column as lit discs between dark septa. References:
   - https://en.wikipedia.org/wiki/Electric_ray: about 45 columns of about 700 electrocytes, set across the body.
   - https://en.wikipedia.org/wiki/History_of_bioelectricity: Volta's pile and the fish.
   - https://australian.museum/learn/animals/fishes/how-do-electric-rays-produce-electricity/: stacking in series.

   What changes: a rectilinear, mechanical store, the closest to "like the mass ships". The risk is that it reads as a bar chart, or as habit 9's stripes.

3. **The Siphonophore** (the strange one). There are no separate ships. The reserve is one colonial animal that buds a new zooid each time capacity is added, trailing under the mother swarm, up to a kilometre or more at 48 units. Upgrades bud bigger zooids, so the cap is literally its length. References:
   - https://en.wikipedia.org/wiki/Praya_dubia: a 40-50 m colony of specialised zooids budded from one growth zone.
   - https://www.livescience.com/animals/siphonophores-the-clonal-colonies-that-can-grow-longer-than-a-blue-whale: the spiral colony, longer than a whale.

   What changes: everything. It would be unforgettable from orbit, but a continuous kilometre stem risks reading as a limb of a swarm Benjamin ruled cellular (13 Dec). It only works if the zooids are separate machines held in a chain by courier streams.

### Recommendation

**Direction 1, Replete Comb, with Direction 2's discharge arc as its rare event.**
- It keeps the honeypot look Benjamin trialled (16 Dec choice.md) and its fill logic, so it's an evolution, not a reset.
- It gives the variety he asked for ("long low barges, squat stacks...") through count, size and arrangement.
- Hanging sacs are round and swollen, so they can never be mistaken for the mass ships' dark boxes at any zoom.
- It fixes the far read: size by length, charge by lit length.

Direction 3 is worth showing him as a picture. I wouldn't build it without his say.

### Style choices

1. **Keel:** bone/armour, 3-5 blocks thick, bent in at most two places, no straight run over 25 m without a swelling (the 10 Nov mandate). A light rim on its top row, at least 20 luminance over whatever lies behind it.
2. **Repletes:** 1 to 12 per ship, each 10-26 m across, oval (taller than wide by about 1.1), hung by a sinew neck 2 blocks wide and 2-4 long. Neighbours differ in size by at least 3 m, and none is mirrored about the keel's middle.
3. **Capacity is area:** the sum of the sacs' drawn full areas is proportional to the ship's capacity. Base capacity is one sac of about 16 m on a keel of about 24 m; the largest is a keel of about 200 m.
4. **Three temperaments from the seed:**
   - bough: one row under a long keel, the heaviest sacs off-centre toward one end;
   - cluster: two staggered tiers under a short keel;
   - rosary: a keel arched up, the sacs hanging down the arch.

   No temperament is symmetric.
5. **Hanging direction:** the keel faces space and the sacs hang toward the planet.
6. **Fill per sac:** empty plates overlap and the sac is at 60% girth; full, the plates are islands. The lit fraction equals the charge (choice 10 of 16 Dec, kept).
7. **Fill order:** the sacs fill one at a time, so a ship reads as "N full, one swelling, rest dark".
8. **Membrane value plan:** three steps of the swarm's light colour. A core blob covers about 30% of the sac, high and offset; the body is the middle step; the darkest step sits against the plates. Steps come in patches of at least 3 blocks. No per-block dither.
9. **No head, no eyes:** one telltale block, off the keel's centre line.
10. **Placement:** lanes like the mass ships (`LANE_GAP_M`-style), in the lower third of the mother swarm, never evenly spaced. Gaps between ships vary by at least 30%, and the ships fly and lean as storage.rs's do.
11. **Visibility:** each ship is drawn over the swarm's drones. The drones thin to half density within about 8 m of a ship, the hollow's edge ragged, never a ring.
12. **At 6 m a pixel:**
    - a ship of 4+ sacs shows a lit run at least 3 px tall when charged;
    - an empty ship shows as a dark shape at least 30 under the swarm band's value;
    - its length tracks capacity.
13. **The upgradeable cap shows:** each tech step raises the largest capacity the swarm may design, so late skies carry visibly bigger combs. (The cap's numbers are the game-flow critic's call.)

### Ideas for the cinematic critic

- **Budding:** couriers lay the keel, then each sac buds as a shut knot of plates and swells to empty size. No store arrives finished (18 Dec startups lesson).
- **Charge arriving:** the courier stream from the Accumulator ends at the next sac to fill. That sac's plates part by a block a step while its neighbours stay still.
- **Brimming (rare, on the stamp):** when a ship fills, one 1-block arc jumps from its last sac to the keel and grounds along it, a short beat of light in the Volta's Pile spirit. Its order stands against the swarm's churn. Discharge reference: Sandia's Z machine firing (https://en.wikipedia.org/wiki/Z_Pulsed_Power_Facility).
- **Spending:** the newest sac's plates close back over it, the light shrinking to its core and then out. The drain reads in the sky.
- **The money shot:** at full reserve late in a game, the swarm's underside is heavy with glowing fruit. Pan from the Accumulator up its courier thread into that.

### Confidence

Medium. It rests on:
- the code read (energy_art.rs, storage.rs);
- my measurements of ship-anim.png;
- a Python mock tested at 6 m a pixel (out/critic-tmp/director-energy-ships/compare.png, mock-*.png).

The machine viewer doesn't draw energy or mass storage ships, so I couldn't show a variation with the game's own code. The siphonophore is untested against the "cellular swarm" ruling, so it needs Benjamin's eye. The torpedo organ's column count comes from search summaries, not an anatomy text.

Sources:
- https://antwiki.org/wiki/Repletes
- https://www.gwern.net/doc/biology/1986-conway.pdf
- https://www.kqed.org/science/1978892/honeypot-ants-turn-their-biggest-sisters-into-jugs-of-nectar
- https://en.wikipedia.org/wiki/Electric_ray
- https://en.wikipedia.org/wiki/History_of_bioelectricity
- https://australian.museum/learn/animals/fishes/how-do-electric-rays-produce-electricity/
- https://en.wikipedia.org/wiki/Praya_dubia
- https://www.livescience.com/animals/siphonophores-the-clonal-colonies-that-can-grow-longer-than-a-blue-whale
- https://en.wikipedia.org/wiki/Z_Pulsed_Power_Facility
