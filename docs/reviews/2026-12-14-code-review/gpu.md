# Code review, 14 Dec 2026: the graphics-card code (smoke and the custom-drawn layers)

One of five independent reviewers' reports, shortened a little in wording,
every finding and line kept. Nothing was run or edited by the reviewer;
evidence is from the code, the Bevy 0.20.1 / wgpu 30 sources in the cargo
registry, the critique briefs, and the day's logs. What was done about each
finding is in `response.md`.

**Headline:** the smoke's work on the card is already cheap, so the payoff
is elsewhere. The 12 Dec brief measured 0.31 ms a frame for one grid at one
step (pressure at 512 cells 0.12, at 256 cells 0.06, carry 0.04) and
0.07-0.09 ms for the whole 2D transparent pass. The real costs found are a
main-thread stall caused by the smoke's ground mask, several ways a grid can
still die for good, and an unsynchronised hand-off between threads.

## Findings, strongest first

**1. The ground-mask job stalls the main thread about 20-30 ms every 2 s while a grid lives (rubble asteroid).**
- Where: `game/src/smoke/mod.rs:1117-1182`. Every 2 game-seconds the job re-reads the ground for all 262,144 cells, taking `sh.mirror.read()` once per row (`:1133`, `:1151`). The second loop does up to 256 lookups per edge cell under that one row lock (`:1163-1172`).
- Evidence: `logs/game-2026-12-14_21-35-00.jsonl`. With `grids:0`, main max is 6-10 ms and frame max 17 ms. From the second `grids` becomes 1, main max is 30-43 ms, settling to alternate seconds of about 37 and 20 ms (the 2 s cadence). The parts that spike are the mirror readers: "drones" 11-14 ms (2.5 before), "lights and effects" 8-11, "live ground" 7-12. Every rubble-asteroid log of the day shows a median frame max of 21-42 ms with a grid alive. `game-2026-12-14_20-41-13` (dev-planet-earth-g, grid alive) shows none.
- Likely mechanism (not proven): a long row hold blocks the sim's `mirror.write()` (`game/src/sim.rs:1189`), and parking_lot then queues the main thread's readers behind the waiting writer. The comment at `:1130` records the same fault once before.
- Change: yield the lock every few hundred lookups with `parking_lot::RwLockReadGuard::bump`; cache the last leaf across consecutive lookups; skip the job when no changed block touches the grid; compute the 16x16 fine mask only near the view, and upload only changed rows instead of all 9.4 MB (`gpu.rs:256-268`).
- Risk to the picture: none if the mask is identical.
- Confirm: time the longest single lock hold and count edge cells in the job; compare log `main_ms.max` and `frames_over.ms33` with the job disabled.

**2. A dead grid still stays dead: pressure is warm-started and never checked.**
- Where: `shaders/smoke.wgsl:518-533` guards wind, heat, dust, soot and steam only. Level-0 pressure is written only by `relax` (`:738`), `prolong` (`:809`) and `bottom`, and is never cleared after creation (`gpu.rs:212-221` clears once and notes NaN pressure was seen before).
- Why: once pressure is non-finite, `relax` spreads it over the grid in one V-cycle, and `project` (`:965`) writes NaN wind every step. The guard zeroes that wind each step, and `carry` moves smoke with `clamp(NaN, -lim, lim)` (`:1023`), whose result WGSL leaves undefined. That matches "stayed dead".
- Also unguarded: `coarse` and `agem` (`:504-505`), `tint` (`:507-510`), the activity floats (`:133-141`), and `EXPAND` (`:490`, `:540`), computed from the unguarded `heat0`.
- No detection: nothing on the processor ever learns a grid is sick.
- Change: in `divergence` (`:634-646`, once per step), zero non-finite or absurd level-0 pressure and right side; add `coarse`, `agem` and `tint` to the guard, and compute `expand` from sanitised heat; have `activity` count non-finite cells into a spare activity float and widen the existing readback (`gpu.rs:363`) so the processor can log it and clear the grid.
- Risk to the picture: none on healthy grids.

**3. The hand-off to the drawing thread can drop a frame of smoke input.**
- Where: `smoke/mod.rs:1436` does `*FRAMES.lock() = frames` (overwrite); `gpu.rs:161` takes it. Pipelined rendering is on, so `step` (PostUpdate) and `run` (Render) are on different threads with nothing ordering them.
- What is lost: when two `step`s land between two `run`s, the first frame's steps, one-shot sources and wall upload are gone, while `smoke.owed` has already been paid. Two more drop points: `gpu.rs:168-173` returns after taking the frames if any of 21 pipelines is still compiling, and `gpu.rs:205` `continue`s when the buffer is not on the card yet.
- Change: hand over in `ExtractSchedule`; at minimum, append instead of overwrite and re-queue frames whose buffer or pipelines are not ready.
- Confirm: two counters (frames written, frames run), logged each second.

**4. The camera runs 4x MSAA by default.**
- Where: `game/src/main.rs:645-647` spawns a bare `Camera2d`. Bevy 0.20 registers `Msaa` as a required component and its default is `Sample4`. There is no `Msaa` anywhere in `game/src`.
- Size: estimate, 0.5-2 ms of card time at 1440p, plus memory.
- Change: `c.spawn((Camera2d, Msaa::Off))`.
- Risk to the picture: real. Anything not snapped to pixels (swarm ropes, lines, dots) loses edge smoothing. Compare stills side by side.

**5. The pressure solve is a weak multigrid; the second V-cycle buys almost nothing.**
- Evidence: `docs/critiques/2026-12-12-smoke-module-build2/brief.md` gives max residual over max right side as 0.56-0.78 at 2 cycles against 0.60-0.82 at 1.
- Why: `coarsen` averages (`smoke.wgsl:792`), `prolong` is piecewise constant and damped 0.6 (`:809`), and the coarse levels use the plain stencil.
- Change, cheap: film `smoke_vcycles=1`. Pressure is about 60% of the step. Proper: coarse operators from face-open fractions, bilinear prolongation, no damping.
- Risk to the picture: real; motion near ground will change. Needs a tape A/B.

**6. Non-finite cells are drawn, and the draw shader repeats work.**
- Where: `shaders/smoke_draw.wgsl:185` (`if c < 1e-5 discard`) and `:244` (`if a < 0.0625 discard`) both let NaN through, likely the black blocks.
- Change: write them as `!(c >= 1e-5)` and `!(a >= 0.0625)`. No change to a healthy picture.
- Fetch count: each `sample()` (`:82-102`) is 8 fetches. A smoke pixel takes 17 samples plus the fine mask, 137 fetches, of which 68 are the same four SOLID cells. Compute the four SOLID weights once (73 fetches, identical picture).

**7. Smoke work rises when frames slow, and empty grids are stepped in full.**
- Where: `smoke/mod.rs:1023-1037`. At 30 fps it runs 2 steps, at 20 fps 3, and only then lengthens the step. Each grid is 104 dispatches a step, up to 6 grids. Claims hold a grid for up to `feed_s + life/busy_rate + 1` s (`:931`), and it runs all its passes with no smoke in it.
- Change: when the last frame was over budget, lengthen the step before adding steps; skip the plan for a grid whose read-back map (`MAPS`) is all zero and has no sources or fronts.

**8. Other numeric holes the guard does not cover.**
- `face_flux` limits each face to 0.9 cell (`smoke.wgsl:1022`), but a cell emptying through two faces can lose up to 1.8 times its mass; `max(v, 0.0)` (`:1105`) hides that by making mass. Fix: limit to 0.45, or split x and y.
- The churn cap uses `STEP_S`, not the real step (`mod.rs:1259`).
- `smoke_remap.wgsl:74` copies non-finite values into the new grid.
- The near list holds 256, but 272 non-front entries are possible (`smoke.wgsl:268`).

**9. Pass count, and the free savings.**
- Count from `gpu.rs:498-664`: per step, 7 passes + 2 V-cycles x 46 + 5 = 104 dispatches, 40 of them over all 512 x 512 cells.
- Free, identical picture: dispatch red-black `relax` over half the cells (`smoke.wgsl:714` returns at once for the other colour; 24 full-size dispatches a step). Drop `carry_done` and `grain_done` (pure copies of 14 fields) by swapping slot bases.
- Not worth it now: sparse tiles, or moving fields to textures.

**10. Measurement gaps.**
- `tools/perf/fluid_bench.py` was deleted in 7c3e298 and `perf/fluid.csv` dates from the old processor fluid, so the smoke module has no standing bench.
- The log's `gpu_ms` needs `DFT_GPUTIME` and leaves out the smoke compute, which is submitted outside the render graph.
- DFT_SMOKETIME blocks every frame (`gpu.rs:724`), and nothing times `run` on the drawing thread.
- DFT_SMOKEDBG does a blocking readback every 60th frame (`gpu.rs:337-381`): don't bench or tape with it on.
- `DFT_GPUTIME` and `DFT_GPUDIAG` together add `RenderDiagnosticsPlugin` twice (`log.rs:149`, `smoke/mod.rs:693`), which Bevy normally panics on.

**11. Close-in textured rock in the air has been dead since 30 Nov.**
- Where: `game/src/air.rs:267-269`. The loop that raises `texels` sits in the `else` branch where `ppm < 2.0`, so `(texels * 2) as f64 <= ppm` is never true. Commit 6e74e85 inserted the `else` above it.
- Effect: falling rock is flat squares close in, and the texel path in `make` and `air.wgsl:91-93` is unreachable.
- Change: move the loop after the if/else, or delete the path if flat is now the intended look. Either choice changes the look, so it is the owner's call.

**12. The "same picture, no upload" check in tiles never fires.** `game/src/tiles.rs:1290` compares against `img.data`, which Bevy takes at extraction, so every rebuild re-uploads 64 KB. Keep a hash of the last picture in the `Slot`.

**13. A new grid is a 55 MB allocation plus clear.** `smoke/mod.rs:979`, `gpu.rs:219`. Recycle retiring buffers (`mod.rs:994-1014`). The `SEEN` list (`gpu.rs:215`) grows without bound.

**14. Small per-frame material and mesh churn.** Lava mutates every visible tile's material each frame just to set the time (`game/src/lava.rs:155`, `:206`); use Bevy's globals time. Rects still build the corner mesh as three floats a corner (`game/src/rects.rs:168`), and all five layers draw their full room even when empty.

**15. Duplication and leftovers.** Slot numbers live in four places (`smoke.wgsl:183-211`, `smoke_draw.wgsl:52-60`, `smoke_remap.wgsl:52`, `gpu.rs:343-348`); `to_linear`, `ViewHead`, the hash and `at`/`sample` are each copied 3-4 times; `pour` keeps dead parameters (`smoke/pour.rs:15`, `:57`); `sim.rs:617` still cites plume.rs; `std::env::var` is called inside `plan` and `vcycle` (`gpu.rs:548`, `:594`, `:599`).

## Checked and found fine
- Uploads: rects, runs and air use `ShaderBuffer` properly; Bevy 0.20 keeps the buffer and writes only the live bytes when the size is unchanged.
- Readback: the coarse-map readback never waits (`gpu.rs:184-199`, `:353-377`).
- Advection: the MacCormack limiter is present (`smoke.wgsl:587-589`), and vorticity confinement is bounded once the wind is.
- Bounds: the buffer layout matches between `levels()`, `buffer_floats()` and the `arrayLength` slots; the `P` block is 156 bytes in a 160-byte binding.
- Retired fluids: plume.rs, flow.rs, dustplume.rs and fluidpic.rs are gone, as are the `smoke_v2` and `fluid_smoke` switches.
- Other layers: stars is one static sprite; lights.rs and storage.rs do no heavy card work; add.wgsl is trivial.
- Vacuum rules: the sign of `cool_s` is handled consistently.
- Device loss: not handled anywhere; this is Bevy-wide.
