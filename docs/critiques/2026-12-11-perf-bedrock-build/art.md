## Art critic: performance bedrock (build, 5e67962..HEAD)

**Verdict:** pass with changes. The diff adds no new colours, painters, blending or light paths, and frame rates are now steady (10 Mt close: lowest second 8 → 59 fps). But the bench's own 10 Mt film shows hard rectangles in the smoke for 13 seconds, and the new hold-and-repaint scheme lets smoke move in steps.

**Grade:** this work isn't one kind of blast; it covers all of them. At every grade art decides how things are drawn (blocks, palettes, painters, light, motion), so I lead on all the findings below. Each kind's own grade still settles what is shown.

### Findings
1. [blocking] **Straight-edged boxes in the 10 Mt cloud, 11.2–24 s.** In 10mt-close-frames there is a horizontal seam at y=180 px running from x=0 to 980. There are vertical seams at x=980 (12.4–16.6 s), x=810 (16.8–24 s), and x=470 and x=298 (20.2–24 s). Across each seam the brightness jumps by about 12 of 255 in a single pixel. At shot-014.00, row 179 averages 127.8 and row 180 averages 115.1; column 979 averages 119.6 and column 980 averages 107.4. Inside the box the cloud is mottled; outside it is smooth haze. Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-perf\transitions.png and box_024.00.png. This breaks art-style.md §1 (no seams), §4 ("pasted on top") and explosion-rules §2.12, and Benjamin's rulings of 4 Dec and 10 Dec ("sprites drawn over the fluid"). The seams stay put for 13 s, so they follow fixed fluid grids, not the smoke. The +680 m edge (px 980) fits a dust-patch plume's grid (dustplume.rs REACH_M 700 m). Its edge fade (plume.rs:1929-1931) can't thin dust that is dense right up to the grid's edge. **Cause not proven.** It may predate this diff. The baseline ran this scene at 8 fps and lost 16.9 s of game time, so it may never have shown this stage. Either way it is in the scene the bedrock is judged on. Fade by an absolute distance to the grid edge, not only a share, and make overlapping fluids add as one body.

2. [major] **Smoke can now move in steps.**
   - With fluid smoke on, the surge's dust used to be stepped to `now` every frame. It now steps only in whole 1/30 s steps (flow.rs:435), and its picture is repainted off the frame and taken a frame or more later (flow.rs:552). So the air-blast dust wall and the base surge advance every second frame at best.
   - A plume job takes up to 3 steps of up to 0.15 s each (plume.rs:1251-1252). Under load, its picture jumps about 7 times a second, and in between its ghost slides as a rigid picture by whole blocks.
   - This breaks art-style §4 ("anything that moves in steps reads as wrong; he judges explosions frame by frame"). The films sample every 0.2 s, so this is **not shown**.
   - Fix: between steps, move the held picture block by block along the fluid's own velocity, or switch from the old picture to the new one block by block, in `alpha_dither`'s order.

3. [minor] **The spotter's mark can drop under overhangs.** units.rs:1771 starts each column's scan 40 m above its neighbour's top. Under a lip more than 40 m high (a glassed ion shaft or an overhanging crater rim), the mark lands on the floor below and jumps between columns. Fix: when the walk ends more than 40 m below the neighbour's top, rescan the whole column.

4. [minor] **Ground texture cache key.** tiles.rs:679 keys the cache on the planet's memory address and its count of materials. A new body allocated at a freed address with the same count would be drawn with the last body's texture kinds. Key it on the materials themselves (a hash of their names).

Checked and fine:
- The light pass's band table (fx.rs:697-699) gives the same values as before; the sRGB-to-linear conversion is per channel, and indices 0–9 match the old clamp.
- The shared `Falling` is made in Update and taken in PostUpdate, so the order is right.
- The off-frame `under_heights` uses the same test as drones.rs:1264-1275.
- A grep of every added line finds no new colours or falloffs.
- Faint dark vertical streaks in the fissure sky (shot-011.00, near x=570) are already there at 2.0 s, before the charge fires, so I don't count them.

### Challenge
Build the proposal's item 2: shade the fluid on the graphics card, rather than holding CPU pictures across frames. Each fluid writes its fields to a small texture each step. A shader draws world-grid blocks with nearest sampling, takes colour from a palette texture (one row each for FIRE, DUST, SOOT and FUME), keys the dither to a hash of the world cell, and rounds opacity to quarters. All of art-style.md's rules would then live in one place. It would draw every frame, with positions moved along the velocity between steps, so the ghost, the hold and finding 2 all go away. Overlapping fluids would also blend in one pass, which deals with the kind of seam in finding 1. Benjamin wants the fluid retrofitted to every blast (9 Dec). Each retrofit adds to the CPU picture cost that this night's work only moved off the frame.

### What I'd need to see
- The same 10 Mt close scene at 5e67962, 11–24 s, to settle whether the boxes are new. It needs fluid smoke on and a forced fixed timestep so it reaches the same stage despite 8 fps.
- 60 consecutive frames of the 10 Mt base surge and of a 3-ion plume at HEAD, to count frames where the picture is unchanged.

### Confidence
Medium. The boxes are measured and certain, but their cause is not. The motion finding rests on the code alone.
