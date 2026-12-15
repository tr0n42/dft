## Performance critic: face-on voxel haulers (design proposal)

**Verdict:** pass with changes. Drawing a baked picture each frame would cost about what today's hauler costs. But the proposal counts the pictures wrong by about 3x, calls an unmeasured bake "milliseconds", and does that bake on the draw thread.

**Grade:** invented device. I lead on the frame budget and on whether the cost claims hold. The look (shading, how turns read, grime) belongs to art and cinematic, the hold count to accuracy.

### Findings
1. [major] **The in-plane turns are undercounted.** The proposal (proposal.md:53-55, 63) wants "a few small banking steps... not the sixteen full turns", 12 x 7 x 5 = 420 pictures.
   - The camera never rotates (game/src/view.rs:23-25), and every hauler is drawn upright to the body: `angle = atan2(y,x) - pi/2`, held at 16 steps (game/src/drones.rs:1742-1743, 1758). A hauler on the far side of the planet is drawn upside down on screen. So all 16 in-plane steps are needed, whatever the yaw.
   - Banking turns about the same axis, so it is just an offset of ±1 step. It adds no new pictures, and it can't be finer than 22.5° unless the step count doubles.
   - The real count is 7 yaws x 16 steps = 112 per design, **1,344 in all**, against 420 claimed and 384 today (16 steps x 2 facings x 12, game/src/machines.rs:961-999). If banking means 3D pitch, that is another axis and multiplies again. The proposal should say which.
2. [major] **The bake cost is unmeasured, and it runs inside a frame.**
   - `haulers()` bakes every design under a global mutex, lazily, on the first frame that draws haulers (machines.rs:1148-1155, called from drones.rs:1726). It also re-bakes on any new `hold_n` or numbers generation.
   - My only number: the whole viewer `draw_all` took 82, 81 and 83 ms in 3 runs. That covers 32 cutter bakes, 384 hauler bakes, every panel drawn and the PNGs written, so it is only an upper bound on today's hauler bake.
   - The voxel bake does 3.5x the pictures. If each one projects about 3,000 voxels instead of rotating about 200-250 cells, that is roughly 12x the input per picture. My estimate, not measured: anywhere from about 100 ms to over 1 s, in one frame.
   - Taste, 15 Dec: "a one-off cost well over a frame is a dip".
   - Fix: bake at body load on a worker thread and draw the 8-px mark (drones.rs:1763) until it is ready. Or bake each (design, yaw, step) on first sight, under 1 ms each. Log `hauler_bake_ms` either way.
3. [major] **The yaw needs no voxels past the first 7 pictures.** An orthographic picture turned in the plane is the same as the model turned and then photographed. So project each yaw once (12 x 7 = 84 voxel projections) and feed it to the existing 2D turn-bake and weld (`bake_hauler`). That makes 1,344 cheap 2D bakes, about 3.5x today's, instead of 1,344 3D projections. The look it changes: "lit from above" stays lit from the hauler's own top at every step. That is art's call. [defers to art]
4. [minor] **Each cell's colour is still worked out every frame.**
   - `draw_hauler` calls `lin()` (an sRGB-to-linear conversion, three powf) and a grime hash on every baked cell of every hauler in view, every frame (machines.rs:1242, 570-578).
   - Under the proposal, the per-hauler `id` grime plus the face shade keep that cost.
   - Bake the linear colour into each picture's cells. Grime per design and voxel, not per hauler, makes it a plain copy.
   - Where it shows: two haulers of one design side by side at 0.1 m a pixel.
5. [minor] **Per-hauler locks and lookups.**
   - Each hauler drawn takes the `params()` mutex and does about 12 lookups by string name (machines.rs:1208-1229, 1279-1285), plus the `STEADY` mutex (machines.rs:389-397).
   - A held yaw adds a second hold lookup.
   - Read the numbers once a frame and pass them in. Keep the yaw's hold state in the drones' `mem`, on the draw side only. Nothing here touches the simulation, so replay is safe as long as yaw stays out of the simulation.
6. [minor] **The design cache never drops old designs.** `HAULERS` is keyed by (seed, hold_n, generation) and nothing is evicted (machines.rs:1148).
   - Estimate: about 1,344 pictures x 300 cells x about 24 B is roughly 10 MB a set.
   - The viewer's `--watch` makes a new set on every save of data/machines.toml (machineview.rs:315), so Benjamin editing for an hour grows it by hundreds of MB. Keep only the newest generation.
   - Also a trap for later: the hold is drawn from the base capacity (game/src/sim.rs:1148), not the upgraded one (src/units/fleet.rs:87). If that is fixed, every cargo upgrade re-bakes everything in the middle of play.
7. [minor] **The frame cost itself looks neutral.** A face-on silhouette of 18-26 x 10-14 m (proposal.md:31-32) gives about 130-260 cells, and about 18-28 m wide at 45°. Today's are 187-221 (round two's count). The claim "in play, as today's baked turns" (proposal.md:65) is plausible, but only if findings 2 and 4 are dealt with. The per-frame allocations from round two are still there (`filled` set, Raster grid, `ore_cells`: machines.rs:1223, 490; drones.rs:1772-1774), as the round-two response itself says (docs/critiques/2026-12-15-haulers/response.md:84-86).

### Challenge
**Use voxels only at design time.** Make 84 projections and stop. Everything downstream stays the pipeline that works today: the 16-step turn-bake and weld, the 8-px mark, the live arms.
- Then finish round two's deferred texture bake: about 1,344 pictures of about 30x30 texels each, about 5 MB, in one shared atlas, drawn as one textured quad per hauler. The arms, the hold fill, the flames and the lamp stay live.
- The voxel model then costs nothing per frame and little per bake, and it scales with picture memory instead of with haulers x cells.
- Where it could be seen through: grime per design (finding 4), and a seam where the live arms meet their sockets at a yaw.

### What I'd need to see
- The viewer printing the hauler bake time on its own, today's against the voxel prototype, 3 runs each.
- In the game, a timer around the hauler loop only (drones.rs:1733-1806), logging haulers drawn, cells put and quads. Still open from round two.
- Run at real speed (`DFT_SHOTS_REALTIME=1`), 3 runs, on docked crowds and the mother swarm's idle haulers at 0.1, 0.4, 1.5 and 3 m a pixel. Report `frame_ms` max and p95, `parts_max_ms` (drones), and the first frame's `main_ms`.

### Confidence
Medium-high on the code reading: the camera never rotates, haulers are drawn upright at 16 steps, the bake runs lazily under a mutex, colour is worked out per frame, and the cache never evicts. Low on the milliseconds: the only measurement is an 81-83 ms upper bound on today's whole viewer pass, and the voxel figures are my estimates.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\machines.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\view.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\bin\machineview.rs. Viewer runs: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\performance-voxel-haulers\run1 (also run2, run3).
