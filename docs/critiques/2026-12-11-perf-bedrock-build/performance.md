## Performance critic: performance bedrock, the build (5e67962..HEAD)

**Verdict:** pass with changes. The main-thread savings are real and were timed at real speed: 10 Mt close went from 159 to 19 ms main p95, and game time lost from 17 s to 0. But the bench reports main-thread time as if it were whole frames, frames on the real clock still run over 16.7 ms every second under load, and the simulation still stalls for 100-160 ms on a two-second beat.

**Grade:** this is not a weapon kind; it covers every kind. I lead on whether frames fit the budget and whether the numbers mean what they claim. On the look I defer to the art and cinematic critics, and on physics to the accuracy critic.

### Findings
1. [blocking] **"Over budget" counts the game's own work, not frames.** `over` is computed from `main_ms.max` (tools/perf/stress.py:96). table.py:25-31 drops `frame_max` altogether. Yet test-performance.bat:11-12 tells Benjamin it means "seconds with any frame over budget". The snapshot3 logs, read on the real clock, show seconds with a frame over 20 ms:
   - 10 Mt close: 32 of 32 (table says 9/30)
   - fissure: 31 of 33
   - 10 Mt: 26 of 41
   - 3 ion: 20 of 33, worst frame 48.7 ms (table says 1/30)
   - swarm 300k + 10 Mt: 39 of 40
   - idle, for comparison: 1 of 23.

   Frame p95 sits at 19-24 ms while main p95 is 9-11 ms (fissure tail; logs/game-2026-12-11_04-41-45.jsonl). Each "after" figure is one run. On the 3 ion scene, frame_max was 26.2 ms (spotfix) against 48.7 ms (snapshot3) on code changed only in the light pass and hash maps, so 0-1 seconds over is noise; main p95 repeats to within about 1 ms (the two strays-par runs). Fix: report frame-level counts (frames over 20 ms and over 33 ms) and give the bench and the .bat honest labels.
2. [major] **The swarm scenes still fail, are left out of the table, and are misnamed.** Swarm 300k + 10 Mt runs at 50-58 fps for 13 s, with main p95 at 20-21 ms (log 04-49-46). It has no baseline3 row, so table.py drops it. Its "swarm grown" event shows 16,408 drones, not 300k. "Swarm 100k" flew 38k-60k drones depending on the run, so those runs are not the same workload. Every scene runs with `--no-fog` (stress.py BASE), which leaves out fog::chart, a cost that grows with the drone count. Ten times the drones has not been tested.
3. [major] **The simulation still takes long steps every other second, to the end of each run.**
   - 10 Mt close: 100-160 ms steps alternating with 25-35 ms steps, through all 31 s (log 04-49-00; split[1], sand and heat)
   - 10 Mt: 70-87 ms, in 24 of 41 seconds
   - swarm 100k + 1 Mt: 60-100 ms.

   The 0.25 s backlog allowance (game/src/sim.rs, the `target` clamp) absorbs these, so "game time lost 0.0" hides them. Meanwhile nothing new is published for 6-10 frames, then everything arrives at once. Split this periodic pass with `Sim::paced`, in order, so it is recorded for replay.
4. [major] **The renderer and the graphics card are not measured, and whole buffers are still re-sent every frame.** rects.rs:196-214 replaces every layer's buffer and material each frame. Cached plume and flow pictures are put again every frame (look.rs `put_runs_cached` calls `put_slice`). put_slice cuts the main-thread copying, but each frame still writes the whole buffer to the card (`write_buffer` in bevy_render 0.20.1 storage.rs:353). The log has no render-thread or GPU time. The live.rs repaint (6 ms budget, live.rs:50) is not in `parts`: in the fissure tail, main averages 8.7 ms while the parts add up to 3.3 ms. The proposal's step 1 (find the slow frames) is not done.
5. [major] **Deferred work has no counters for lag or age, and the views never move.**
   - A plume stepped off the frame silently resets its clock past 1 s behind (plume.rs `feed_on`: `now - p.t > 1.0`).
   - A flow picture painted in a background job can be several steps old (flow.rs `painting`).
   - live.rs repaints squares nearest the screen centre first, with no limit on how long the others wait.

   Every bench view is fixed. Plume pictures are painted off the frame for the last view, and a pan or zoom sends that painting back onto the frame. Without these counters and a moving camera, nobody can show that the tricks cost nothing in order of events.
6. [minor] **Simulation change in `strays_near`** (src/units/sapper.rs, around line 3680). Reference and thread-count tests pass (logs/tests-perf2.txt). No recorded game with a blast was replayed across the change. The skip assumes the generator puts nothing more than REACH+4 m above `surface_radius` in untouched leaves; no test checks the old and new methods find the same column tops.
7. [minor] **Threads.** A fourth rayon pool was added (sim.rs `job_pool`, 2-6 threads, normal priority). The proposal's step 6 (size the pools) was not done, and docs/perf/frame-map.md still lists three pools. CPU averages 50-60% in 10 Mt close, so contention is not proven either way. Smaller points:
   - `mat_kinds` is cached by the planet's memory address (tiles.rs), so a new planet at the same address could get stale results.
   - Environment variables are read on every step (sapper.rs DFT_SCANT; flow.rs DFT_FLOWT and DFT_FLOWKEY).
   - Tracing spans now ship in release builds (cine.rs, fog.rs, drones.rs).
8. [minor] **[defers to art]** These savings change the look:
   - Plants out of the game's copy of the world no longer act as walls to dust (drones.rs `base_material`).
   - The spotter mark misses ledges hanging more than 40 m over the next column (units.rs).
   - A straight-edged lighter rectangle shows in the smoke in 10mt-close-frames shot-013.00 and shot-014.00 (edges at pixel x≈980, y≈180, 2 m a pixel). A before film is needed to tell whether this work caused it.

### Challenge
Build the proposal's step 4, one frame budget, instead of a separate budget in each system:
- **One queue for deferred work**, oldest simulation tick first, with a time budget shared across main and render time measured each frame.
- **An age on each item**, logged as the maximum lag per second.

Today live.rs takes 6 ms, plumes and flow go to background jobs, and walls are found in slices. Each system picks its share without knowing about the others, and they already add up past 16.7 ms in the fissure. At ten blasts at once they compound. A single scheduler makes the smoke and mirrors measurable: what was put off, and by how many frames.

### What I'd need to see
- Three runs per scene with the window focused and vsync on: frames over 20 ms and over 33 ms, plus render-thread and GPU time.
- slow_frames.py with its threshold on the whole frame, not main.
- DFT_SLOW output for 10 Mt close's periodic step.
- Counters for plume clock resets, picture age and the live.rs backlog.
- A camera-script scene: zoom out during a 10 Mt blast, with fog on.
- Swarm scenes that actually reach their named size.
- A 5e67962 recording of a 10 Mt blast replayed on HEAD.
- A baseline film of 10 Mt close at 13 s.

### Confidence
Medium-high. It rests on the snapshot3 per-second logs (logs/game-2026-12-11_04-35-15 to 04-49-46), perf/stress2.csv and the diff. I did not run anything. Whether 20-25 ms frames actually make the screen repeat a frame is not shown.
