# Response to the build-stage critics (performance bedrock, 11 Dec)

Four reviews: performance.md, art.md, cinematic.md, accuracy.md. Every finding answered below. Grades: none of its own; each kind keeps its own. The art critic decides how things are drawn, the accuracy critic leads at lever 0 on real kinds, and the performance critic decides whether frames fit and whether numbers mean what they claim.

## Where they agreed

**The straight-edged boxes in the 10 Mt smoke** (art 1, blocking; performance 8; cinematic 3; accuracy 7). **Accepted, fixed** (e8732bd).
- Cause: the air blast's dust (flow.rs) had one field of 201 × 13 cells, each 341 m across at 10 Mt. Its lighting from above (`shade`) and its heat were taken per cell and used flat for every block in the cell, so each light step stood in a cell-shaped box. The seams at ±340 m and ±680 m and the top at 460 m are cell boundaries.
- Now both are sampled between cells, as its dust is. Across the old seams the brightness jump was 7-15 grey levels; it is now under 1 (out/perf/head-20.png against out/perf/fix-20.png; picture in devlog/img/m7b-boxes.jpg).
- Attribution: new since 5e67962. Filmed at 5e67962 in film mode at 20 s (out/perf/base-20.png), there are no boxes. At 5e67962 the dust drifted by a clock-driven noise that moved each block's sample point and hid the cells; that noise is off under the fluid smoke (Benjamin's 10 Dec ruling against drawn-on texture).
- The first suspects were checked and ruled out by film: the background painting, the wall slices, the mushroom, the lights, and the shared dust fluid. DFT_HIDE=d now hides the shared dust fluid.

**Smoke moving in steps** (art 2, cinematic 4, cinematic 5, accuracy 1).
- Plume catch-up steps: **accepted** (60bc243). A plume behind its clock takes up to three of its own 0.05 s steps, never longer ones. Further behind, it shows late, and the log keeps how late.
- The air dust's 30 Hz picture: **tried, measured and kept at 30**. At 60 steps a second, still painted off the frame, 10 Mt close missed 8 to 12 of the screen's refreshes in 30 s (three runs: 9, 12, 8). At 30 it missed 0 and 3 (two runs; perf/stress2.csv, tags fixedstep and fixedstep30). The real answer is the art critic's challenge: draw the fluids on the graphics card every frame, positions moved along the velocity between steps. **Deferred**, written in HANDOFF as the next bedrock piece.
- The plume ghost slid by whole blocks between steps (art 2): **deferred** to the same graphics-card work. Its 20 Hz stepping predates this build (9 Dec).

**The fluids' clocks unmeasured** (accuracy 1, performance 5). **Accepted** (60bc243).
- `fluid::note_lag` and `note_reset`: each second the log keeps how far behind the plumes and the air dust are, and how often one gave up time. The bench reports these as `plume_lag`, `dust_lag` and `fluid_resets`.
- The air dust now catches up a second, as a plume does (was 0.5 s), at most four steps a frame.
- First readings: 10 Mt close plume up to 0.22-0.31 s behind, dust 0.04-0.06 s, no give-ups; 1 Mt 0.07 s; 10 Mt 0.08 s.
- Accuracy's request to show the cloud top at 20 s is the same with the job pool loaded and idle: **deferred**. The fixed step makes rise speed independent of load by construction; the film comparison isn't made.

## Performance critic

1. [blocking] "Over budget" counts the game's own work, not frames. **Accepted** (eda6d1f).
   - The log now counts whole frames over 20 and 33 ms each second, times the render thread's frame (to presenting), and with DFT_GPUTIME times every pass on the card. The bench turns the card's timing on.
   - The bench and table report **refreshes missed**: frames short of the screen's 60 each second, i.e. a frame shown twice. The `.bat` now says which figure is which.
   - What this found: every second of 10 Mt close had 60 or 61 frames, even seconds with 14 frames over 20 ms. A long gap was followed by a short one, so frames come unevenly, not fewer. Late in the blast the game's own work is 9 ms (p95), the render thread 5 ms and the card 1.5 ms.
   - Missed refreshes in the 11 Dec snapshot: 0 in 13 scenes, 1 in 10 Mt, 2 in 10 Mt close, 48 in the swarm under 10 Mt. 10 Mt close at 5e67962 missed 1,891 (its own build's log).
   - The uneven gaps are a pacing issue: the clock advances by an uneven dt while the screen shows frames evenly. **Deferred** (HANDOFF: pace the display clock).
2. [major] Swarm scenes misnamed, out of the table, no fog. **Accepted** (6a6da34).
   - Renamed "swarm 100k asked + 1Mt" and "swarm 300k asked + 10Mt close", with the past rows renamed to match. The far field holds most of a big swarm, and the `drones` column is the ones flown near the view.
   - Added "swarm 100k asked + 1Mt fog" with the fog of war on.
   - The swarm under 10 Mt is the scene still short of the budget, now said so on the page.
   - Ten times the flown drones: **not done**.
3. [major] Long simulation steps every other second. **Accepted, fixed** (this commit).
   - The cause was the stray scan, re-run round a fresh blast every 2 s. Its walk asked `leaf_untouched`, which counts any leaf the far field reaches as touched. On a body the swarm eats out of sight, that is every surface leaf, so the walk went through the generator cell by cell, 600 cells a column.
   - Found by the sampler on the simulation helpers (GenCache::get under World::untouched).
   - Above the generated sky a leaf with nothing stored is air whatever the far field does (it only ever opens ground), so the walk now asks `leaf_unstored`.
   - 10 Mt close: the scan went from 80-120 ms to 13-18 ms a pass. The same tops are found: the full test suite is in logs/tests-perf3.txt.
4. [major] Renderer and card unmeasured; whole buffers re-sent each frame. **Measurement accepted** (finding 1). **Buffer re-send deferred**: the render thread is 4-6 ms of its 16.7 late in the 10 Mt blast and the card 1.5 ms, so it isn't the limit today. live.rs's repaint is still missing from `parts`: deferred.
5. [major] Deferred work has no counters, and the views never move. Counters **accepted** for the fluids (see above). A moving-camera scene and the live.rs backlog counter: **deferred**.
6. [minor] The `strays_near` change has no replay check. The accuracy critic checked the code and found the skip exact. The reference and thread-count tests pass. **Deferred**: replaying a 5e67962 recording on HEAD.
7. [minor] Threads.
   - frame-map.md lists three pools; the fourth (job_pool) is recorded in HANDOFF. **Accepted, to fix in the doc.**
   - mat_kinds is now keyed by the materials' names (6a6da34).
   - flow.rs reads its debug switches once (6a6da34). sapper.rs's DFT_SCANT is read once a 2 s pass, not every step.
   - Tracing spans in release builds: **kept**. They cost nothing measurable without a tracing subscriber and serve slow_frames.py.
8. [minor, defers to art] Plants out of the mirror aren't walls to dust: **kept**. A plant is no wall to fluid cells tens of metres across (drones.rs comment, 10 Dec). The spotter's ledge: fixed (art 3). The boxes: fixed.

Challenge (one queue for deferred work, with ages): **deferred**. The lag counters are the first piece. The proposal's item 4 is in HANDOFF as next.

## Art critic

1. [blocking] Boxes: fixed (above).
2. [major] Smoke in steps: see "Where they agreed".
3. [minor] Spotter mark under overhangs: **accepted** (6a6da34). A column ending more than 40 m under its neighbour is looked down again from the top.
4. [minor] Texture cache key: **accepted** (6a6da34).

Challenge (shade the fluid on the graphics card): **accepted as the next bedrock piece, not built tonight**. It answers the 30 Hz picture, the ghost slide and overlapping fluids in one go.

## Cinematic critic

1. [major] Dropped frames on the beats. Measured again with the honest figures: the worst frames are uneven gaps, not missed refreshes (0-2 missed in every blast scene but the swarm under 10 Mt). The 48.7 ms 3-ion frame was in snapshot3 only; spotfix's run had 26.2 ms on nearly the same code, so it is noise or something outside the game. **Partly accepted**: pacing deferred (perf 1). The ladder of what gives way first: deferred with the scheduler.
2. [major] Lever's movie end benched only at 1 kt. **Accepted** (6a6da34): "1Mt movie", "10Mt close movie" and "3 ion movie" added; their rows are in the next snapshot. The new parts (`debris_trails`, `surge_size`): **deferred** to the smoke-and-explosions work after this sub-milestone, recorded in HANDOFF.
3. [major] The box: fixed.
4. [major] The surge dust at half rate: see "Where they agreed" (measured, kept at 30, deferred to the graphics card).
5. [minor] Catch-up blurs the churn: **accepted** (fixed steps).
6. [minor] The ground repaint yields more: the fissure's lowest second went 55 → 59.7 fps with the change. Its film shows nothing missing (out/perf/fissure-9.png). Not shown at 60 fps: **deferred**.
7. [minor] Grey domes inside the fireball: they are in the 5e67962 film too (out/perf/base-20.png at 20 s; the accuracy critic's frames 3-10 s). **Not new; deferred** to the explosions work.

## Accuracy critic

1. [major] Fluid clocks: accepted (above).
2. [major] Grey domes: not new (above); deferred.
3. [major] The fireball's glow at lever 0.35 is shorter than real (14 s against about 60 s). It breaks the lever's contract. **Not this build's; deferred** to the explosions work, recorded in HANDOFF.
4. [major] Rock needles at 10 Mt ground zero: not this build's; **deferred** to the explosions work, recorded in HANDOFF.
5. [minor] Fissure embers hang: not this build's; **deferred**, recorded.
6. [minor] `achieved` can't resolve 10%: **accepted, deferred**. `behind` over the whole window is the bench's timing figure (0.0 s everywhere but swarm 300k: 0.1 s).
7. [minor] Straight lines in the smoke: fixed (the boxes).
8. [minor] "Three ion beams called at once" was wrong: **accepted**. Each goes off 5 s and 400 m after the last. The scene is now "3 ion 5s apart", and the dev log is corrected.

Challenge (a fixed 0.05 s step never lengthened, lateness logged): **accepted** (60bc243). One difference: past a second behind, a fluid still starts again from now, and that is counted (`fluid_resets`: 0 in every scene measured).
