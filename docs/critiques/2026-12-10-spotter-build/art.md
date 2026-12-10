## Art critic: the spotter drone (build)

**Verdict:** rework. The drone is drawn at twice the world's grain, it uses a second "player colour" that ignores the swarm's own, its tendrils join only at the corners, its eye doesn't survey anything, and its mark can't be seen at the wide zoom.

**Grade:** not in the table. It's an invented swarm machine, so spectacle leads on what the device is and does. Art leads on everything in this brief's scope: blocks, palette, light, motion and the biomech look. Nothing here defers to science.

### Findings
1. [blocking] **Hull drawn in 2 m blocks.** The spotter's `Pen` uses `half: cell_px` (game/src/units.rs:1737). Every other unit uses `cell_px * 0.5` (units.rs:486, 1561), which gives 1 m blocks. I measured it: hull blocks are 13.3 px in out/spot/close-frames/shot-000.00.png (0.15 m a pixel), so 2.0 m. The laser and the ground's cells in the same frame are 6.7 px (1 m). This breaks docs/art-style.md:10-14 ("1 m blocks... matched to the ground's"). The 2 m emitter block sitting on a 1 m laser shows the clash in out/critic-tmp/art-spotter/close0.png. Fix: redraw it in 1 m blocks at the same 26 m size, which also gives the detail room it needs.
2. [major] **A second player colour.** The swarm already has one colour the player picks, worn by every machine it builds (game/src/lights.rs:1-4, the F8 wheel). The forester's eyes and laser use it through `lamp` (units.rs:1331-1346). The spotter makes its own from the `spotter_hue` setting with its own hue-to-RGB code (units.rs:1631-1643), a saturated (38,255,38) that doesn't match the default lamp colour (hue 0.37, saturation 0.9, brightness 0.8) and doesn't follow the wheel. "Player, chosen color" means `lights.rgb()`. Drop the `spotter_hue` setting.
3. [major] **Tendrils join at corners, jump, and read as stiff legs.** Each block's sway is rounded on its own (units.rs, the tendril loop), so when two neighbouring blocks get different offsets they touch only at a corner. That breaks art-style.md:26-27, "no diagonal-only bits". You can see it in out/critic-tmp/art-spotter/arrive.png, bottom row, right tendrils. The sway also moves in whole 2 m jumps, and the tip's colour is keyed to the swayed position, so it changes as it moves. The rest of the time they hang as four straight 2-block-wide columns. Draw them as edge-joined curves, as the forester's stalks are (`tri_path`/`bez`, units.rs:1339).
4. [major] **The eye doesn't survey, and it flickers.** The iris position is set by direction only, rounded to 2 m steps, so it has two or three possible spots. I tracked the iris centroid over the 3.2 s linger (close-leave-frames 20.0-23.2): x stays at 643.5-645.4 px, and y jumps one block only twice (21.9→22.0 and 22.5→22.6). Its brightness changes at random every 1/3 s (mean green 143↔189 in 3-frame steps, from `glare` = `shade(id, tt*3)`). That is the 4 Dec "blinking" ruling. Benjamin asked for an eye "surveying the ground and looking at various things."
5. [major] **The mark can't be read at the viewing zoom, and the spot ignores the slope.** Rings are 2 cells deep. At 0.8 m a pixel they are nearly invisible: out/critic-tmp/art-spotter/widering.png (wide-frames −1.0 s) shows one faint dab. That fails art-style.md:102-104 (blockout). The 5×3 spot patch uses one ground height, `top(a0)`, for all five columns, so on a slope one side sits in rock and the other floats. Its opacity, 0.6·pulse, isn't in quarters or dithered, and it resets on a sawtooth (a pop every 0.28 s).
6. [major] **The laser stops dead at the smoke.** It is drawn under the plume and cut off at the cloud's edge for most of the beam (out/critic-tmp/art-spotter/s1_012.00.png and s1_016.00.png). I'm extending the 9 Dec ruling (light on a medium is shown by the medium's own blocks): the dust along the laser's path should step toward the laser colour, and it should end at a lit spot in the dust, not in mid-air.
7. [major, code only] **Two marks on a kinetic strike.** The old red diamond is still drawn (game/src/kinetic.rs:64-81, `[1.0,0.25,0.15]`). It switches hard on and off and shows from 6 s before the hit (`MARK_S`), while the spotter's green rings start at t_hit−2.4. That is two colours and two styles for one event. Benjamin's quote describes the new mark as the reticle "just more animated and a little bit bigger", which reads as a replacement. Not filmed.
8. [minor] **Laser blocks don't sit on whole pixels.** `paint::block_line` → `dot_px` doesn't round to whole pixels, unlike `block_at`. At 0.3 m a pixel each laser block is 2 solid pixel rows plus two blended ones (e.g. (89,219,110) against a core of (65,241,77), rings-frames −1.00, x=700). Its opacity is 0.85 (not a quarter), and it is one flat colour with no stepped core. Fix it in the shared painter.
9. [minor] **The arrival slams in.** It drops 600 m in 1.6 s. In close-arrive it covers 36, then 20, then 6 m per 0.1 s and stops dead, and it is on screen for 0.3 s with the laser already on while it falls (−2.5 s). It leaves the frame in 0.5 s.

What works: it uses the shared `armour`/`sinew`/`bone`, the rings follow the ground's real top column by column, and its lights go through `fx::emit`.

### Challenge
Draw the rings and spot with the light pass instead of painted colour. Emitters in the swarm's colour would race out along the surface (`fx::emit` at the band's points), so the ground's own blocks light up in stepped bands, fade with depth through `SKIN_M`, never show through rock, and scale with zoom. That is exactly "an Alpha mask to highlight the ground instead of a dedicated sprite". It sits under the one-lighting-engine rule rather than beside it, and one mechanism also fixes findings 5 and 6.

### What I'd need to see
- A kinetic-strike film with the spotter, to settle finding 7.
- The rings at 60 fps: at 15 fps they move 33 m a frame, so I can't judge strobing.
- The spotter with the F8 colour changed.
- The spotter and a sapper in one close frame.

### Confidence
High on findings 1-6 and 8: measured in the frames listed and confirmed in the code. Medium on 7 (code only) and 9 (one zoom).

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-spotter\
