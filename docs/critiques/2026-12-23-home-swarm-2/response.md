# Response: the home swarm, round 2 (23 Dec 2026)

Reviews: art.md and cinematic.md (both rework). The director's answers to their questions, word for
word: docs/art-direction/2026-12-23-home-base/answers-2.md (it picked the cinematic critic's veil,
with the art critic's docked drones as the veil's inner layer). Commits: ebcc8a6, 0fd82e5.

## Art critic

1. **[blocking] The reveal is a ring and pops. Accepted, fixed.**
   - The push now keeps area: r' = sqrt(r² + R²), so the density outside the hollow stays what it was and nothing piles at an edge. The edge is ragged by direction and per drone (`flee`, homeworld.rs).
   - The pointer eases in over 0.25 s and out over 0.7 s, so it no longer opens or shuts in one frame. A wake of its last positions closes over 1.6 s.
   - The body parts with the drones: it is drawn every frame and moved by the same field.
   - Measured on your own test (share of pixels at luminance 60 or more, by radius from a pointer in open swarm, rim.png against rim0.png in out/home):
     - with the pointer: 0.00 / 0.00 / 0.01 / 0.06 / 0.08 / 0.20 / 0.26 / 0.24;
     - without it: 0.11 / 0.16 / 0.17 / 0.18 / 0.14 / 0.23 / 0.26 / 0.22;
     - so it is never more than 1.1 times the untouched swarm.
   - Not done, and different from the director's S2: per-clump lag and the "dive into depth" thinning. The area-keeping push already gives no rim. Lag is next.
2. **[major] Several grains. Accepted, mostly fixed.**
   - The scene is now 640 x 360 cells of 2 m, each a whole number of pixels (3 at 1080p): S1.
   - Barges are drawn at one run block a cell (HOARD_K 1.0).
   - Still open:
     - the Archive's 0.6·(1−0.12k) and the deck's 1.4 (they go with S6's part families);
     - the beetles at one cell per eship block;
     - the body is still 6 m blocks (S3's 2x2 cells, cached and patched, is open).
3. **[major] No light pass. Deferred** to the next session: `fx::emit` from the star and the vats (S8). Written in HANDOFF.
4. **[major] The Forge has lost the focus. Accepted, fixed.**
   - The star is redrawn by the fusion star's rules:
     - granules of about 4 cells with lanes between them, re-forming over 6-10 s;
     - the outer 2 cells a step down;
     - a spot group and a bulge;
     - no colour stepping by distance and no hash on floor(3t).
   - The stages use FIRE 2/3 to FIRE 0/2, then PLASMA for the fusion family (the game has no HALO palette) and ION.
   - The tickers step down to ION 3, and 4-5 at their ends.
   - It is now the brightest thing in the scene (r4.png).
   - Still open: the arm above the star to BRASS.
5. **[major] Rigid bars and outlines. Deferred** to S6: the Gateway's bud cradle, the Labs' beamline/vats/globes, and containment from one side with clamps and pylons. These are the director's answers 3 and 4. They are bigger builds, written in HANDOFF.
6. **[major] The body is a capsule of static.**
   - Fixed: the mass swells round each complex's column and pinches to about half between them.
   - Still open: drones as 2x1 and 2x2 marks by layer (S1). That changes swarmview's painter, which the runs share.
7. **[major] The Archive floats. Accepted, fixed.**
   - The tips are computed at the size each part is drawn, so the arcs and lamps sit on the spires.
   - The ticker is drawn letter by letter and never cut through a letter.
   - Its colours are ION steps.
8. **[major] Squads teleport. Accepted, fixed.** Each leg starts where the last ended. A squad flies as a rope: the leader first, the followers strung out behind and weaving. It heads along its path.
9. **[major] The slice is rotated off the grid. Accepted, fixed** by the director's answer. Each frame it is turned by Paeth's three shears, which move whole rows of cells, at 1/512-turn steps, at 2 px cells. Unknown cells are OIL 1.
10. **[minor] The map.**
    - Fixed:
      - the leaders are block dots;
      - the field stars are dim and mostly cold, so no field star is warm and bright;
      - labels come in at the end of the zoom and keep off every star and HOME.
    - Kept: the straight line at y = 160 is the page's map frame (the title bar is above it).
    - Still open: the galaxy's dotted arms. The sampling is weighted to young light. A dusty band like the sky's is open.
11. **[minor] The Hoard page.**
    - Fixed:
      - the full heat ladder, with dark ink on the bright steps;
      - a key, from a trace to the most held;
      - corner blocks for the hover in place of a 1 px outline.
    - Still open: textured material swatches (M2).

## Cinematic critic

1. **[blocking] Squads teleport, and the seed swarm has lobes. Accepted, fixed** (art 8). The seed swarm mills, each drone on its own breathing radius, with no shared lobes.
2. **[major] The reveal moves only the drones and leaves a ring. Accepted, fixed** (art 1): the body parts, there is a wake, and the edge is ragged.
3. **[major] Nothing is hidden. Accepted, fixed** with your challenge, as the director chose:
   - the complexes sit deeper (the director's S4 positions);
   - the veil, the swarm's body in clumps, covers each about 55% at rest (`home_veil` in tuning);
   - the pointer parts it like a curtain;
   - the hovered complex opens whole.
   - Still open: the docked drones that undock on hover (S5).
4. **[major] The activity can't be read. Partly accepted.**
   - Fixed: the squads are ropes between complexes.
   - Still open: supply lines of 60-150 lit drones (ore Hoard to Forge, drones Forge to Gateway).
5. **[major] The map's zoom goes black in the middle. Accepted, fixed.** Two nearer star fields, 4,000 LY and 1,200 LY, each skipping the ball the next one fills, keep detail coming. The sector fades in from 1,500 LY. Labels land in the last 15% of the zoom.
6. **[major] The targets look like field stars. Accepted, fixed.**
   - They are diffraction-spike stars, with spikes as long as the grade (0-7 blocks) and 2 longer on hover.
   - The field dims to 0.7 on hover.
   - The route is ION beads, one every 4 blocks, moving outward.
   - Still open: easing the camera toward a picked target.
7. **[minor] Tickers cut by a box. Accepted, fixed** (art 7).
8. **[minor] The Gateway is the weakest. Deferred** to the director's bud cradle (cinematic answer 3) and the SEND launch. Written in HANDOFF.
9. **[minor] The thumbnail barely turns. Accepted, fixed:** a scan column sweeps across it every 6 s.
10. **[minor] The Hoard has no payoff. Partly accepted.**
    - Fixed: the colour key.
    - Still open: the cells a run filled counting up on first opening.

**The lever:** the three parts (`spectacle_home_flee`, `_events`, `_map_swoop`) are not built yet. The veil's cover is a tuning slider (`home_veil`) for now.

## Frame cost

The home base now costs 8.9-9.3 ms a frame at 1920x1080. It was 5.8 ms before the body moved to every frame and the veil came in. The director's S3 (a cached body patched only where the field is) is the way back down.
