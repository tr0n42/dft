## Performance critic: energy storage ships, the redesign (21 Dec)

**Verdict:** pass with changes. At 2 m a pixel the frame fits. The close-zoom case has no whole-frame evidence, yet the ships' drawing alone already overruns the 16.7 ms budget there, and design spikes were never tested.

**Grade:** invented device, so the cinematic and art critics judge the look. I lead on whether the frame fits and whether the numbers mean what they claim, as at every grade. What works: the diff 6825480^..HEAD touches only `game/` and docs, and the ships are picture only, so replay is safe.

### Findings
1. [major] **No whole-frame test at close zoom, where the ships alone blow the budget.** The brief gives 14.0 ms median and 24.3 ms max for the ships' drawing alone at 0.5 m a pixel. Add the game's other work (main p95 7-10 ms with 2 ships, shipbench.txt) and that comes to roughly 21-24 ms, about 40-45 fps. That is my estimate; it was not measured. shipbench.txt does not record its zoom, its length or how many runs it had, and nothing is in perf/*.csv. `grid_m` (machines.rs:41) is 1 at both 0.2 and 0.5 m a pixel, so each ship costs as much at 0.2 as at 0.5. Whether 48 ships (`max_ships = 48`, economy.toml:270) can all be in view at 0.5 m a pixel is not shown. The fake ships all fly over one swarm. On n05.png I measured a 6-segment ship at 190-260 m (pixels that differ from the background, ×0.5), so a 640 m wide screen holds 48 only when the swarm is small.
2. [major] **Every block is rebuilt and re-uploaded every frame.** `flush` writes 6 vertices per block (machines.rs:673-674), at 28 B each, which is 168 B a block. A 9-segment ship has 10,900 blocks at 1 m cells, so about 1.8 MB per ship per frame. With 48 ships that is about 88 MB a frame, about 5 GB/s. It is copied again in eships.rs:1804-1806 and then uploaded. These are my sums from the code, not measurements. The evidence does not separate the render thread or the graphics card from the CPU. The brief does not report the quad count `shipprof` already prints (drones.rs:2038).
3. [major] **Design spikes run on the main thread and were never tested.** `pic_now` builds a design (2.0 ms) inside the main loop, holding the PICS lock (eships.rs:1285-1290). The key includes the store's fill in eighths (1247), and that fill is shared by every ship. So each eighth crossed redesigns the whole fleet: about 48 frames in a row each pay +2 ms. Age changes at 20/60/900 s (529-539) and segment growth add more. shipbench's worst main frame with 48 ships is already 16.4 ms (10 kt), so a design on top gives about 18.4 ms. The bench appears to hold fill steady, so this was not shown. Designs are also made before the off-screen check (1552 against 1709), so unseen ships use up the one-a-frame budget. **Fix:** build designs on the draw pool or a background thread. The fallback to the nearest cached design (1265-1280) already covers the wait.
4. [minor] **The design cache can hold about 0.4 GB.** `C::Raw([f32;3])` makes `C` 16 bytes. `Cell` grows from 10 bytes (old enum) to 24, and it repeats `base[ci]`. `far` is allocated for every block but used only for `F_FINE` ones. That puts a Pic at about 0.7 MB, and the cap is 600 entries (1253), so up to about 0.4 GB. That is an estimate. The paint loop also reads every Cell every frame, so its working set more than doubles. **Fix:** keep Raw colours only in `base`, make `far` sparse, and set the cap in bytes.
5. [minor] **The heap is churned per ship, per frame.** `Raster::new` reserves 256 entries (machines.rs:523), grows to about 11k `puts` and `rank` entries (about 7 reallocations each), and `flush` allocates a fresh grid (602). That is about 0.35 MB per ship per frame across the draw threads. **Fix:** reuse these buffers in `BUFS`.
6. [minor] **The numbers carry noise and have no before.** The extra main-thread time for 48 ships over 2 (p95) is +7.9 ms quiet but +4.5/4.5/4.7 ms under the 1 kt, salvo and 10 kt blasts. The ships are the same in every scene, so this spread is about ±3 ms of noise, from a single run per scene. There is no number for the old design, against the 13 Nov ruling ("performance impacts"). So the redesign's own cost is unknown.

### Challenge
**Bake the still hull once and stop repainting it.** Most blocks are `Raw`/`M`/`Acc` and fall straight through to `p.base[ci]` (eships.rs:2511). Bake their quads once per (design, cell size, angle step, mirror), with the angle snapped as `Raster::px` already does for units (machines.rs:534-535). Keep the bake as a mesh of its own that only moves, snapped to whole pixels. Paint and upload only what changes every frame: tank glass, glows, sight glass, valves, lamps, the flange, marks and growth. Fall back to today's full paint during the roll and while building. This would remove most of the CPU paint and most of finding 2's upload; the share of changing blocks is not measured.

Look and order of events: a ship's angle drifts slowly along its arc. At 0.5 m a pixel, one angle step that shifts a 380 m ship's tip by one pixel is about 0.0026 rad. In the worst case the tip pixels step where today they flip anyway.

Where it could be seen through: a ship speeding up or braking (the lean, ±0.03 rad, 1716), at 0.2 m a pixel. Film that.

### What I'd need to see
- Whole-frame shipbench at 0.2, 0.5, 2 and 6 m a pixel with 48 ships, with the zoom and duration written down, 3 runs each.
- The same with 2 ships and with the old design (c5586f8), for the deltas.
- `shipprof` quad counts, and the render thread and graphics card times.
- A run that sweeps the fill across several eighths with 48 ships, giving main max and the frames over 20 ms.
- Ships in view at 0.5 m a pixel in a real late-game save.
- Resident memory after an hour.

### Confidence
Medium. Findings 2, 4 and 5 are sums from the code, not measurements. Finding 1 rests on the brief's own numbers. The bench's conditions are undocumented.
