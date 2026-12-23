## Art critic: the home base's swarm reworked, the Hoard page and the Gateway's star map

**Verdict:** rework. The headline feature, the swarm running from the pointer, draws an outline ring and pops when the pointer enters or leaves. The scene still mixes grains and has no light pass. The Forge's star loses the focus to overlay text.

**Grade:** fiction, so spectacle decides what is there. I decide how it is drawn: blocks, grain, palettes, light, motion. Style choices checked: E1, E6 (extended from the fusion family to the Forge's star, which Benjamin described in the same terms), H1, H8, C2, M2 (choice.md withdraws only H2-H7 and W1-W8). Habits 17-23 and 33 also apply.

### Findings
1. [blocking] **The reveal is a ring, and it pops.**
   - homeworld.rs:543 pushes every drone inside a zone out to 1.08-1.20 of its radius, so the drones pile up on the edge.
   - Measured in home-pointer-archive.png (share of pixels at luminance 60 or more, by radius, upper half): 0.53 at the rim, 0.19-0.25 outside the circle and in home-0, and 0.01-0.05 inside.
   - That breaks "no outline circles" (art-style §1), the 14 Dec ruling (no rings in a crowd) and the 15 Dec ruling (density never peaks at an edge).
   - homeworld.rs:351 (`(_, t) => t`) skips the smoothing when the pointer enters or leaves, so the hole opens or shuts in one frame ("nothing pops").
   - The dark 5 m backing tiles stay put inside the hole (home-pointer-gateway.png), so the body under the drones reads as a backdrop, not as the swarm.
   - Fix: thin the drones in clumps with a falloff (lowest density at the centre, normal density at the edge, no rim), give each drone inertia, and ease the zone in and out.
2. [major] **Several grains, the "disproportional" Benjamin named.**
   - The grid is `g = S/mpp` (homeworld.rs:139), about 2.47 px, so blocks come out 2 or 3 px wide: hoard barge runs are 2 px 41% of the time and 3 px 25%.
   - The energy beetles are drawn at `mpp` (homeworld.rs:833), 1 px a cell (62% of runs), beside barges at 2-3 px.
   - The drones use swarmview's own grid, and the swarm body is 5 m tiles (about 6 px).
   - Barges are resampled at 0.85, 0.6 to 0.46 and 1.4 (homeworld.rs:571, :732, :741), which drops or doubles cells. A moving barge reshuffles its colours (20 Dec ruling).
   - Fix: one whole-pixel cell for the scene, and machines at whole multiples of it only.
3. [major] **No light pass.** homeworld.rs never calls `fx::emit` (art-style §2; H1 still stands). The drones beside the star are plain grey (forge.png), and the star lights neither the beetles nor the swarm.
4. [major] **The Forge has lost the focus (E6).**
   - Of the pixels at luminance 170 or more in home-0, the Archive's ticker text holds 59% and the star 26%. The star's median luminance is 59.
   - homeworld.rs:805-807 steps colour outward with distance from the centre: a bullseye (habit 19).
   - FIRE 6-7 blocks inside the disc make leopard mottle (habit 21).
   - homeworld.rs:801 keys its noise on `i + floor(3t)`, so the texture jumps a column three times a second (habit 23).
5. [major] **Rigid bars and outlines.**
   - The Gateway's masts are 2-3 px bars of one flat grey, it has a straight crane bar (mast8.png, gateway.png), and the masts end clear of the furnace (habit 18).
   - The Accelerator's ring is a hollow ellipse with posts through it (homeworld.rs:754-762, ring8.png). That is an outline circle and the reticle (habit 17).
   - The Forge's cage is 11 arc segments round the star (homeworld.rs:707), which breaks E1 (extended).
   - These breach art-style §3 and the 20 Dec "grey flat" ruling.
6. [major] **The body is a capsule of static.**
   - The lump term is now 0.86 ± 0.19 (homeworld.rs:221). That allows at most about 1.6:1 change in thickness; I measured about 1.25:1 between x 720 and 1680 in home-1.
   - Benjamin's sketch is lumpy, and the 15 Dec ruling asks for an amorphous body.
   - The drones are 3-4 px grey squares with a 1 px lamp (swarm.png), which reads as TV static (12 Dec ruling; habit 5).
7. [major] **The Archive floats.**
   - `spire()` places the tip at 0.6 a part, but the spire is drawn at 0.6·(1 − 0.12k) (homeworld.rs:732). The arcs and tip lamps sit 35-60 px above the spires (archive.png), against the 18 Dec ruling that beams reach what they hit.
   - The ticker is cut off mid-letter at its box edge ("YE", ": 2427").
   - Its colour is ION scaled by (200, 220, 255), which is not an ION step (home.rs:146-155).
8. [major] **Squads teleport.**
   - homeworld.rs:1099 draws a new start complex each cycle, unrelated to where the squad last arrived, so the squad jumps.
   - The knot is a uniform ±15 × ±9 m box, and every drone faces sideways even when the squad flies up or down.
9. [major] **The turning slice is rotated off the grid.**
   - starmap.rs:438-448 rotates a 256-texel texture with NEAREST sampling into about 185 px, so texels are smaller than a pixel. Cells turn out uneven (slice4.png) and the rim reshuffles every frame (4 Dec and 20 Dec rulings).
   - This conflicts with Benjamin's "make them rotate in 2d" and art-style §1 ("no rotated shapes"); I'm raising it rather than choosing.
   - Unknown cells are hard-coded (30, 26, 28), not OIL (C2).
10. [minor] **The map.**
    - The label leader is a 1 px anti-aliased line (starmap.rs:332).
    - The galaxy's arms are thin dotted spirals (gal0.png), an infographic (habit 33) unlike the sky's dusty band.
    - Most sector stars are drawn orange or red (starmap.rs:138-150), the same hues as the C and B grades, so those targets sink into the field (map-zoom-3).
    - At 1.2 and 3 s the galaxy's stars stop at a straight line at y = 160.
    - Labels pile up at 2.2 s.
11. [minor] **The Hoard page.**
    - `gamma_multiply(0.55)` (homepages.rs:251) crushes the heat ladder: lit cells sit at luminance 87-114. O (2.05 MT) reads 111 and Al (114 kt) 113, so brightness doesn't show quantity.
    - The material swatches are flat squares, where M2 asks for ground texture.
    - Hovering an element outlines it with a 1 px stroke (homepages.rs:263).

### Challenge
Build each complex as a skeleton the swarm's own drones dock onto, so its hull is drones sitting in place. Revealing a complex then means its drones undock and stream off, not a lens shoving drones into a ring. That makes the complexes literally part of the swarm, one material at one grain. It ends the ring and the backdrop tiles, and the hover becomes an event.

### What I'd need to see
- A tape (30 fps) of the pointer sweeping across the swarm, then leaving and re-entering the window.
- A squad across a cycle boundary.
- The hover state with a real pointer: H8 is not shown.
- The slice turning at 10 frames a second.

### Confidence
High on findings 1-8 and 11: measured pixels plus the cited code lines. Medium on 9, which turns on Benjamin's request.

### Questions for the director
1. The reveal: should the cleared space be drones peeling away into streams toward the next complex, or a soft density hollow? Which reads as "running away" without a rim?
2. One grain: what one cell size should the home scene use, a whole number of pixels? Should the beetles be redrawn at it, or should the zoom be set so S lands on whole pixels?
3. Which shared-library parts should replace the Gateway's masts and crane and the Accelerator's hoop and vat frames?
4. The Forge's star under E1-E9: how should the containment read without a ring? Where does the brightest value sit, and should the ticker step down to make room for it?
5. The slice: re-rasterise it every frame onto a screen-aligned grid of cells at least 2 px wide, or turn it in fixed steps (1/32 of a turn)?

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-home-swarm-2\
