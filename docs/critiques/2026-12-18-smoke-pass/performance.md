## Performance critic: the smoke's long-haul pass (76ce636..3599a6c)

**Verdict:** pass with changes. The box cuts the median step time on the scenes measured. But two of the speed-ups break each other, the tails and whole frames were never shown, and nothing was measured where the frame budget is actually under strain.

**Grade:** effects in the world (visual only, not in the sim or replays). I lead on the frame budget and on what the numbers mean. How it looks belongs to the art and cinematic critics.

### Findings
1. [major] **Off-screen grids read stale coarse copies stamped as fresh, so they lose their box, and smoke can freeze.**
   - Every 6th frame a copy is asked for of every grid (game/src/smoke/gpu.rs:253, 258, 402). But the pass that writes it, `coarse_map`, runs only when the grid is stepped on that frame (gpu.rs:321, 624).
   - The readback is stamped `Instant::now()` (gpu.rs:247), so old contents pass the "fresh" checks: under 1 s for the box (mod.rs:1715) and under 3 s for `empty` (mod.rs:1372).
   - A grid stepped every 3rd frame on phase 1 or 2 never lines up with the 6-frame reads. Its box stays where it was when it left the screen, and smoke drifting past that box is lost along 64-cell straight lines (it is stilled outside every 120 frames, mod.rs:1785). That is the invisible wall again, met when panning back. DFT_SMOKEWALLS counts only grid edges, so it cannot see this.
   - The `empty` test also comes before `near` (mod.rs:1391 vs 1394). Suppose a puff shorter than 6 frames lands in a grid whose last real copy was empty: the grid is then never stepped again until it is fed on a read frame, in view too. That is smoke that stops, which the 11 Dec ruling forbids.
   - Fix: stamp each copy with the step that wrote it, run `coarse_map` whenever a copy is asked for, line the slower steps up with the reads, and test `near` before `empty`.
2. [major] **No whole-frame numbers, and the tails the brief leaves out did not improve.**
   - All the times are DFT_SMOKETIME means over 60 frames (gpu.rs Timing::finish), so the "slowest tenth" is the slowest tenth of one-second means, not of frames. That timer also waits for the card every frame (gpu.rs:810), so those runs are not at real speed.
   - From out/tape/*/err.txt (my sums):
     - default game, box off/on: medians 3.05/2.20 ms, but p90 3.85/3.91 and worst second 7.16/8.14;
     - stepping idle grids less, off/on: p90 3.94/4.20, worst 4.30/8.04.
     These could be noise (about 50 one-second means a side, and the scene differs between phases), but the tails got no better.
   - `gpu_ms` is 0 in every log, so the card's share of the frame is not logged at all.
   - Wanted: real-speed runs without the timer, giving frame_ms p95 and max, the lowest one-second fps and render_ms, more than one run a side.
3. [major] **The saving is missing where the budget is hardest.** The step uses the whole grid while a blast front crosses it (mod.rs:1710) or once the box covers 85% (mod.rs:1755). The 1 kt bench was compared only in pictures, with no times. The measured scenes were nearly all one grid (soak log 17-55-27: one grid for 175 of 178 s; default game: two or three grids 14% of the time). GRIDS_MOST is 6 (mod.rs:368), at 4.5-5 ms each unboxed on the blob bench, which could be 25-30 ms of card time for the smoke alone. "No difference" for idle grids means the case never came up, not that it doesn't help.
4. [major] **The fire's cost was not measured.**
   - Up to 72 tongue sources a frame and 24 fine 120 m claims kept 10 s (mod.rs:956); fine claims push toward more and finer grids.
   - 8 lights, each sampled 12 times out to 3 × (30 + 4√n) m (smoke.wgsl `light`): about 130k cells × 8 × 12 on 0.5 m cells.
   - The burn runs logged no timings, and their logs have rotated away. The 13 Nov ruling asks for each feature's cost as it is built.
5. [minor] **The hot-blob figure (4.70/2.95) is not in the files on disk.** abBox (whole-step timer): 4.81/4.90, no gain. abBoxS (split timer): 4.56/3.38. Say which run and which build it came from.
6. [minor] **Replay safety.** DFT_TEST_BURN changes the simulation from an environment variable outside the recording (game/src/sim.rs:992) and reads it every tick. Read it once at start, and refuse to save a recording, or record the burn as an input.
7. [minor] **Drawing.** The grain reads, the warp noise (8 value-noise lookups) and a second set of cell weights now run before the machine layer's early discard (smoke_draw.wgsl:248). The warp's own cost was never measured, and all timings are at 1280x720. The cost is per pixel, so at 2560x1440 it is 4 times as much.

What works: holding visible smoke's room cut the number of grids alive at once (default game, 2-3 grids: 159 of 325 s before, 67 after; w_def0/1 logs). And the smoke never lagged its clock in any log (`lag_s` 0).

### Challenge
Put the smoke on a budget instead of trimming each grid. Most of a grid's cost is fixed: some 140 passes a step, and the multigrid's bottom level on one workgroup (0.86-1.44 ms of 3.4-4.6 in abBoxS). So cost follows the number of grids. Keep the smoke's card time to a fixed share (say 4 ms), read from timers resolved a frame late rather than waited for. When over it, step grids out of sight at half or a third of the rate, at different moments so they don't all land on one frame, each read back on its own step; and give grids whose cells are far finer than a pixel 256 cells across.

Then ten blasts cost about what one does, and smoke in view keeps its rate. Where it could be seen through: a grid half in view at the edge of the screen; test by panning across that edge during a two-blast scene.

### What I'd need to see
- Real-speed A/B runs, two or more a side, without DFT_SMOKETIME: 2 and 4 simultaneous 1 kt blasts, the burn scene with the flames and the fire's light on and off, and a pan that leaves smoke off screen for 60 s and comes back.
- A DFT_SMOKEWALLS that also counts the box's edges.

### Confidence
Medium-high. Findings 1 and 3 rest on code read line by line, and findings 2 and 5 on my own sums of out/tape/{sBox,dBox,dOff,abBox,abBoxS}/err.txt and logs/game-2026-12-18_*.jsonl. Whether finding 1 shows on screen is not yet shown.

Files: game/src/smoke/gpu.rs, game/src/smoke/mod.rs, game/src/shaders/smoke.wgsl, game/src/shaders/smoke_draw.wgsl, game/src/sim.rs. My scripts: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\performance-smoke\ab.py and lg.py.
