## Art critic: the spotter drone (build)

**Verdict:** rework. The hull, the swarm-colour lights and the laser now fit the game. The mark does not: it is an outline half-circle painted 100 m and more down through the rock, and it changes brightness a quarter at a time across the whole ring.

**Grade:** not in the grade table. It is an invented machine of the swarm, so spectacle leads on what the device does and science has almost nothing to settle. Art leads on all of the drawing (docs/destructive-toybox.md:47): blocks, palettes, light and motion.

### Findings
1. [blocking] **The ring mark is an outline circle cut through the cross-section.** units.rs:2017-2036 paints each ring as a half-circle band of swarm-coloured blocks (`cell_block_over`) on every solid cell under the spot, out to `rmax` (60-600 m).
   - In out/spot2/wide-frames/shot--01.00.png (1 m/px) the outer ring is about 95 m in radius. It cuts through three strata and reads as a green hologram over the slice, not as the ground being marked. rings-frames/shot--01.00.png shows the same at 0.3 m/px.
   - This breaks art-style.md:15-17 ("no outline circles") and explosion-rules.md:239-240 (the fissure's outline circles were the example given).
   - It also breaks §2.9 (explosion-rules.md:283-287): light reaches into rock only 3 m (`fx::SKIN_M`). Here the light colour is painted 100 m into rock, outside the light pass.
   - Taste, 9 Dec: a ground marker is "the ground itself lit or tinted, not a sprite". A half-ring under the surface is that sprite again, just in a different place.
   - What it should be: keep the part that already works. Units.rs:2037-2043 lights the ring's two crossing points on the real surface through `fx::emit`. Drop the in-rock arc, and make the surface mark carry the weight (see Challenge).
2. [major] **The rings brighten a quarter at a time across the whole ring.** At units.rs:2022 `alpha` is already rounded to 0.25, 0.5 or 0.75 before `alpha_dither`, so the dither does nothing.
   - I counted strongly-tinted pixels in rings-frames. From -1.33 to -1.30 s, about 2,000 pixels go from mid tint to full tint in one frame (269 to 2320). The same jump happens at -0.97/-0.93 and -0.63/-0.60. New rings also appear at 0.25 opacity in one frame (-1.53 to -1.50: 0 to 1333 pixels).
   - This is the "dims in four steps over the whole of it" that explosion-rules.md:316-320 forbids, and the 4 Dec "blinking" ruling.
   - Fix: pass the continuous `k` into `alpha_dither`, and ease each ring in from 0.
3. [major] **The hull is rotated off the grid and shows soft edges at play zoom.** It leans up to 0.35 rad while flying in (units.rs:1803). On top of the planet's up-angle it also wobbles ±0.08 rad at about 3 Hz when the shock passes. Its 1 m blocks sit at sub-pixel positions (the 1.2 m bob).
   - In close-arrive-frames/shot--03.40.png the blocks are visibly turned about 20°.
   - At 1 m/px (kinetic-frames/shot-001.00.png, crop out/critic-tmp/art-spotter2/k1px.png) the edge and tendril pixels are blends of hull and sky (brightness 37-97 between 17 and 110). It reads as a smudge, against ground drawn crisply.
   - This breaks art-style.md:16-17 ("no rotated shapes that aren't on the grid") and the 4 Dec ruling ("sprites that rotate by small amounts").
   - The `Pen` is shared by all units, so the soft edges may be the same for every unit. The lean and the jolt are new here. Show the lean and the shock as whole-block shifts of rows (a shear on the grid). Snap the drawn position to whole blocks or pixels.
4. [minor] **The iris doesn't read as an eye.** It is 5×3 blocks inside a 19×6 black socket with dark-red veins. With the pupil it reads as a green "+" or "#" glyph, and the socket reads as a grinning mouth (crops eye-01.70.png and eye-02.20.png; at 1 m/px the iris is 5×3 px). Make the iris 7×5 with stepped rings (bright core, mid ring, dark rim, all in the swarm colour) so "one great eye" reads at play zoom.
5. [minor] **The laser has uneven knots.** It is sampled every `m` along its length and snapped to blocks (units.rs:1975-1983), which leaves uneven doubled pixels (out/critic-tmp/art-spotter2/laser.png). It is also drawn over the drone's own tendrils and over tree canopies. Walk it cell by cell the way `Pen::line` does, and start it below the tendrils. The knots barely crawl between frames (I measured), so this is minor.
6. [minor] **The ring band is double-painted.** Arc samples land on the same cell more than once, so their opacity stacks into a chain-link pattern (wide_ring.png). This goes away if finding 1 is fixed.

What works: 1 m blocks on the ground's grain, the shared `armour`, `bone` and `sinew` colours, telltales and laser in the swarm colour, a welded single piece (I checked the tendril roots and pincers against SPOT_ROWS), the eye and look-patch lights through `fx::emit`, a fast-in, braking arrival, and a fade-out that eases.

### Challenge
Mark the spot with the ground's own skin, not with shapes. On a cross-section, a ring on the ground is just two points on the surface. Draw each ring as two bright runs, 8-20 m long, of the real surface's top 2-3 m of cells (the light's own skin). Have them run inward along the terrain, over hills and into dips, to meet at the spot. Tint the skin between them a quarter, so the marked stretch of ground closes onto the spot like an iris, faster as the strike nears.

This is exactly Benjamin's "alpha mask to highlight the ground". It takes the ground's real shape each frame, cannot go into rock, and needs no circle. At 1 m/px a 15×3 px green run moving fast is easy to see at play zoom, which is the problem the in-rock arc was trying to solve. I am extending the 9 Dec marker ruling here.

### What I'd need to see
- A Sapper or harvester at 1 m/px in the same frame as the spotter, to tell whether the soft hull edges are house-wide.
- The mark at 1 m/px on uneven ground (a slope or valley) after a change.
- A 30 fps strip of the fly-in, to judge the lean once it is drawn on the grid.

### Confidence
High on findings 1-3: pixel counts, crops and line numbers. Medium on finding 4, since how well the eye reads is a judgement.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-spotter2\.
