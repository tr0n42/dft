## Art critic: Kinetic strikes (long rod shallow, short rod steep), as built

**Verdict:** rework. The steep rod mostly holds the style. The long rod breaks the block rule from 2 s onward, in the part of the strike the viewer looks at longest.

**Grade:** Real. Science leads on what is there at lever 0. Art always decides how it is drawn, so everything below is in my lane. I have not judged physics.

### Findings
1. [blocking] **Thrown rock is drawn as off-grid, rotated squares of flat colour.** Zoomed out, a clump of thrown ground is drawn as one square of one material's colour, placed at its exact position and turned by its spin (src/bodies.rs:1018-1034, air.rs:385, shaders/air.wgsl:90-95). The fire tint on top is a smooth smoothstep blend, not a palette step (air.rs:286-292).
   - Rod, lever 0, 5 s (shot-005.00.png, x 0-280, y 150-350): a wall of mustard tiles about 11 px across. The tiles carry 1-px darker seams (red channel 172-175 against 190), and the seams fall at x=107, 118, 129, 131 and 132, so the tiles are not on any shared grid. The main colour is (190,153,63), which is no palette step.
   - Rod, 20 s (x 150-300, y 400-520): grey triangles and squares with sky showing in the gaps between them.
   - Fix: a clump no bigger than `grid_m`, snapped to the grid, not turned, with the ground's texture, and the fire tint as a FIRE step.
2. [major] **The trail's blocks are 7 to 18 times the ground's grain, and change size as each puff ages.** `fine_m` divides its 60,000-block budget by every puff along 40 km of path (kinetic.rs:89, 115), though only about 30 are on screen. Each puff also works out its own block size from its current width, which breaks look rule 13 (a thing's block size is set once for its life).
   - Measured: at 0.1 s the trail's blocks are 9-10 px (14 m); at 2 s they are 17-18 px (26 m). The ground beside it is 1 px. The steep rod's are 6 px against 1 px.
   - My sum for the long rod: width 18.75 m, 577 puffs, blocks of about 12 m. Counting only on-screen puffs would give about 3 m.
3. [major] **The boring head pops in as a flat square.** At 0.02 s it is a 25 px (37 m) square of hard-coded [1,1,0.9] at (431-456, 350-375), deep in rock that is still whole, with no channel behind it. At 0.1 s nothing at all is drawn underground. At 0.3 s the whole channel is there (kinetic.rs:122-131: no fade in or out, no palette).
4. [major] **The open crater shows the sky's smooth gradient, with stars, below the ground.** Steep rod at 2 s and 5 s, both levers. A column through the hole goes from (70,63,96) to (8,9,15) in 1-level steps over 36 px, with stars visible inside it. No gas or dust fills it (look rule 10). I suspect the air's haze reaching into eaten ground (tiles.rs:64-66); medium confidence on the cause.
5. [major] **The sky's haze drops out in soft vertical bands and rectangles.**
   - Rod, lever 0, 5 s against -0.5 s: the sky's blue channel falls 20-38 levels in blurred vertical streaks over x 0-720, with a soft edge.
   - Tail, 30 s: a lavender rectangle about 60x17 px at (458-517, 281-298) is cut straight into the dust cloud over the ridge.
   - I did not trace the cause. The 8x8-cell squares that live.rs repaints with `no_air` (tiles.rs:666-668) are my guess.
6. [major] **The rod's gas is drawn in 18 m blocks with sharp rectangles.** The crater gas takes one block size from the blast's whole reach (cine.rs:543): 12 px against ground at 1 px.
   - Rod, 10 s: a flat red-orange rectangle with square corners round the ridge top at (642-685, 271-295), and a flat band along the ridge below it.
   - The veil over the rock in the air, plus the fire tint, gives colours on no palette, such as (130,56,31).
7. [minor] **The spotter's mark breaks three rules.** It is an outline ring of 8 blocks in hard-coded red [1,0.25,0.15], at opacity 0.9 rather than a quarter, blinking on and off at 2-8 Hz (kinetic.rs:51-65). It sits lopsided at (624-636, 255-267) in the -0.5 s frame. I rate it minor only because it is small and works as an indicator.
8. [minor] **The ground's shock ring at lever 1 reads as a dotted line.** It shows as sparse 1-px dots in a curve through about 300 m of rock (rod, lever 1, 0.8 s, x≈580-630). Its colours are hard-coded (drones.rs:1419) and its opacity is not in quarters (drones.rs:1439).

What works: the steep rod's dust cloud is at the world's grain, in DUST steps, dithered, and follows the ground. The trail goes down FIRE from white to smoke. The light goes through `fx::emit`, and I saw none through rock. Neither film shows any swarm-built machine.

### Challenge
Draw thrown rock as ground, not as sprites. The two strikes look like two different weapons: the steep rod in fine dust, the long rod in a brick wall of tinted tiles. The cause is the clumping in findings 1 and 6, not the weapon.
- Cap the clump size at `grid_m(v)`, as look rule 2 already requires.
- Snap clump positions to the grid in air.wgsl, and drop the turn for any clump bigger than one cell.
- Pick the fire tint as a FIRE step chosen per cell, as `look::puff` does.

That one change fixes the seams, the triangles, the off-palette colours and the "pasted on" slab. It also makes the long rod's rock read as the same ground the steep rod's does. The cost is block count, which the existing per-frame budget can pay for on-screen blocks only.

### What I'd need to see
- A 30 fps clip of the long rod from 0 to 0.4 s, to see the head and channel appear.
- A 30 fps clip from 1.8 to 2.4 s, to see the trail and clumps re-tile.
- The long rod at 0.5 m a pixel at 5 s.
- The same 5 s frame with the air layer and live.rs squares hidden in turn, to pin down finding 5.
- The steep rod at 0.3-1 s, to see whether anything ever fills its crater.

### Confidence
High on findings 1-3 and 7: pixel measurements plus the code lines that make them. Medium on 4-6: what is wrong is measured, but which code causes it is inferred. Motion between the sampled frames is not shown.
