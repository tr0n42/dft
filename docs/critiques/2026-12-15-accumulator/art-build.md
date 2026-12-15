## Art critic: the Accumulator and the energy storage ships, as drawn (build stage)

**Verdict:** rework. The body has the right parts in the wrong pattern: masonry where the carapace should be, a fence of ribs, a grill of glow, a framed screen for a heart. The ships read as a lit office block. In the game the body is a freely rotated sprite, which puts it off the grid.

**Grade:** invented device. Spectacle decides what the devices are. I decide all of how they are drawn: blocks, palettes, light, motion, silhouette.

**Evidence caveat:** all 30 game frames (`out/accumulator-review/game/film-*.png`) are 72-byte 1x1 black images. Nothing in the game is shown. I worked from the viewer strips and the code.

### Findings
1. [blocking] **The body is a rotated, sub-pixel sprite, off the world grid.** accumulator.rs:72-74 turns the sprite by a continuous `p.angle` and places it at unrounded `s.x, s.y`, with nearest sampling (storage.rs:273). That gives off-grid diamond blocks, and the stair pattern crawls as the tilt eases. Both break art-style.md:16-17 ("no rotated shapes that aren't on the grid") and Benjamin's 4 Dec ruling ("sprites that rotate by small amounts"). The viewer is different: it rasters the body through `Raster` (machineview.rs:591-605), so the strips are not what the game draws. **Fix:** raster the body onto the world grid as the machines are. Cache it, and raster again only when the tilt moves its ends by half a block (about 0.3° at 200 m). Round the energy ships' turn the same way (energyships.rs:124).
2. [major] **Shell: a brick wall, not a carapace.** The seams are flat rows at fixed heights 16/28/40 with staggered joints every 18 m (energy_art.rs:96-113). The grain spans only about ±6/255 (shell 71-84 in the 0.25 m crop), so it reads as concrete. **Fix:**
   - Seams that follow the dome (offsets of `top(x)`): overlapping scales with a lit upper lip and a step-dark lower lip, the storage ships' shadowed lower edges (15 Dec reference).
   - Plate sizes varied by noise.
   - A crest of bone spine processes, 3-5 blocks tall every 8-12 m, to break the loaf outline (the turtle's ruined back).
   - Soot streaks running down from the stacks, and grime darkening toward the belly.
3. [major] **Ribs: ten straight, vertical, evenly spaced bars**, 2 blocks wide and about 30 m long, every 15 m (energy_art.rs:118-136). That breaks the 10 Nov ruling (rigid bars) and the 14 Dec one (readable geometry). **Fix:** arched hoops that hug the dome, sweeping up and back, tapering 3 to 1 blocks, spaced 10-18 m by noise and closer toward the rear, with a Light top edge and a Dark shadow under each.
4. [major] **Glow: one flat colour per row, the same in every slot**, measured: rows of exactly (209,69,20), (255,143,41) and (255,204,82) at every slot. It reads as a toaster or a bar meter, with no per-block dither (art-style.md:22-24). **Fix:** irregular slits between the overlapping plates, 1-3 blocks wide, glow hottest at each slit's deep middle, dithered a step per block. Send a dim `fx::emit` per slit cluster so the rib edges catch the light (design round finding 1). Today the ribs are unlit.
5. [major] **Heart: a 13x11 window with a one-block Light frame** (energy_art.rs:160-168), filled flat with no grain (391-409). It reads as a TV set into masonry. Each tier also breaks a motion rule:
   - fusion switches the whole window between two steps (397), which is a blink;
   - antimatter sets random blocks white 6 times a second (398), the 12 Dec "static";
   - at tier 4 the belly gaps go `Dark` (369), so the top tier looks like the dead one and the gauge is lost.

   **Fix:** a bulging dorsal vessel 30-40 m long between plate ridges, its light leaking through cracks with eased brightness. Tier 4 keeps a gauge: the band's FIRE step in the slits.
6. [major] **Light colour is hard-coded orange at every tier**: `[255,150,60]` and `[255,140,60]` (energy_art.rs:382, 419). The antimatter tier glows violet in its ribs and orange on the ground. **Fix:** take the light colour from the tier's palette step.
7. [major] **Underside and legs.** A 5 m Sinew slab runs the full 174 m (energy_art.rs:76): a long rigid bar that reads as a pallet. The legs are plain Armour sticks, 7 to 4.5 to 3 m wide, under a 54 m tall shell. The feet are a one-block Dark line. The far legs are drawn in front of the body (the drones' layer sits over Z 9.2). **Fix:**
   - sagging sinew loops between the hips;
   - a plate skirt overhanging the hips;
   - thighs about 12 m wide with plate bands and a bone knee knuckle of about 5x5 blocks;
   - foot pads 8-10 wide and 3 deep;
   - the far legs behind the sprite.
8. [major] **Head and eyes are too small to read.** Two single-block eyes are 2 px at 0.5 m a pixel. The maw is a flat 8x7 black box. **Fix:** a lowered head on 3-4 vertebrae, a cluster of 6-10 eyes of 2x2 blocks under a heavy brow, and bone mandibles at the maw that part as a courier arrives.
9. [major] **Pops.**
   - Stack fire switches between 2 and 3 blocks on a sine threshold (energy_art.rs:376).
   - The glow's top edge blinks block by block (354-361).
   - A cell is 5,000 E against a 20,000 E buffer (economy.toml:264-267), so the glow drops by a quarter in one frame when a cell leaves.
   - Ship cells light whole, in one frame (energyships.rs:108-113).

   **Fix:** ease the shown charge over about 2 s. Put the stack fire inside a flared, sooted mouth 4-5 blocks wide, rising through quarters of opacity. Fade each cell in over 1-2 s.
10. [major] **Ships.** A flat-bottomed half-dome with ribs every 8 blocks and a lattice of identical, grainless 2x2 lamps (energy_art.rs:494-518) reads as a bus or office block. More problems:
    - Its Armour (about 80/255) is twice as light as the mass ships' (34-44, storage.rs:234), and they ride side by side.
    - The "eye" is one Light block, not lit in the swarm's light (energy_art.rs:519, 537).
    - It is built in random block order, which speckles like static (extending the 12 Dec ruling).

    **Fix:**
    - A ribbed sac, an egg-shaped vessel, with cell nodules of 1x1 to 3x3 clustered at random.
    - A fill line that rises with a 1-block wobble, the swarm's colour dithered a step.
    - A head with an eye cluster, and sinew moorings to its neighbours.
    - Grown by couriers from the keel up.
    - Hull values matched to the mass ships.
11. [minor] **Couriers.** Five couriers on one sine curve with equal lags of 0.06 (energy_art.rs:434-446) make a dotted line (extending 14 Dec, no even spacing). The fuel load is a 1 m Dark block on a courier built of 0.4 m cells, invisible against space. **Fix:** jitter the lags and lanes, and draw the load in the fuel's ore colour. Keep the glowing cells: they match the ships' lamps.
12. [minor] **FIRE and PLASMA are copied** into energy_art.rs:20-21. They match look.rs today but will drift. Share one source.

### Challenge
**Draw the furnace as the body's own light, not as features cut into it.** Paint the shell once with no glow. Each frame, light it through `fx::emit` from 4-6 sources inside the belly, set by charge and tier, so the light falls on the rib and plate edges near the cracks. One focus, the light pass's own palette and grain, no fence of slots. The gauge becomes how far up the flank the warmth reaches, which is the ion-smoke ruling of 9 Dec applied to a machine.

### What I'd need to see
- Real game frames at 0.25, 0.6, 2 and 40 m a pixel, with the body on a slope and also 30° or more round the planet.
- A tape at 0.25x of a cell leaving and of a stride.
- The energy ships beside the mass ships at 0.2 m a pixel.

### Confidence
Medium-high on the code findings and the viewer pixels. Low on the in-game look, because none of it was shown.
