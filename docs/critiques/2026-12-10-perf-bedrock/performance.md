## Performance critic: performance bedrock proposal (10 Dec)

**Verdict:** rework. The bench that's supposed to judge the plan leaves out the worst second of nearly every scene, and its lag column can only ever read 0. The plan goes after the mean cost while the evidence shows the spikes come from elsewhere.

**Grade:** this isn't a kind of blast; it covers every kind. I lead on frame budget, ordering and whether a measurement means what it claims. Anything that changes the look goes to art and cinematic, and anything about physics goes to accuracy.

### Findings
1. [blocking] **The bench window misses the detonation.** The blast fires at game 32 s (main.rs:824), but stress.py:66-67 counts the window back from the last sample, and that sample comes 1.5-2.5 s after the final shot (main.rs:817). So the window starts about 2 s late. What the table therefore leaves out (logs/game-2026-12-10_20-36-19 and the others):
   - **1 Mt at g32.6:** one frame with main ≥331 ms, 318 ms of it in "drones"; fps 40.4.
   - **Fissure:** a 61.7 ms frame with main 50.5 ms.
   - **3 ion:** 41.7 ms frame / 39.3 ms main.
   - **1 kt and 10 kt:** their first seconds.
   
   Fix: start the window at game 32.
2. [blocking] **`behind_s` is 0 by construction.** In the log, `real_s` is the length of each sample (about 1.0 s, log.rs:381,432), not a running clock. stress.py:74 subtracts one sample length from another, so "real" comes out near 0.03 s. Two more gaps: SLOW (sim.rs:784) is never logged, so slow motion can't be told apart from falling behind; and frame times come from `Time` (virtual), which clamps at 250 ms. That's why the 1 Mt shows `fmax 250` against `mmax 331`. Fix: log `target - s.time()` and SLOW, and use `Time<Real>`.
3. [major] **"Headroom read from main" uses the mean.** The proposal's table gives only per-second averages of main. The log's own per-frame max and p95 tell a different story:

   | scene | seconds with a frame whose main > 16.7 ms | worst main p95 |
   |---|---|---|
   | 1 kt | 17 of 40 | 16.8 ms |
   | 10 kt | 36 of 40 | 19.4 ms |
   | 1 Mt | 33 of 39 | 21.5 ms |
   | 3 ion | 27 of 30 | 59.8 ms |

   Main also leaves out the render thread and the graphics card, and nothing measures either. The "slow frame" event (log.rs:350-355) pairs one frame's `dt` with a different frame's parts.
4. [major] **The spikes come from the 20 Hz fluid step, which the plan doesn't touch.** The worst single frame of the drawing part is 3-4 times its mean: 1 kt 17.5 vs 4.8 ms, 10 kt 19.5 vs 4.5, fissure 18.2 vs 4.8. That fits a step every third frame (plume.rs:33, :1009). Shading on the graphics card and a half-resolution velocity grid lower the mean, but the step frame keeps its cost. At 3 ion the fluid step alone averages 3.2 ms a frame, so roughly 10 ms lands on each step frame. Worse, plume.rs:937 lets a late plume catch up 0.5 s, which is up to 10 steps in one frame: a spiral of death. That may explain why 3 ion slides from 60 to 18.5 fps. Cap it at 1-2 steps a frame.
5. [major] **The 1 Mt isn't "one 341 ms step".**
   - For about 6 s after the blast, "sand and heat" costs 580-1035 ms per game second. Publishes drop from about 60 a second to 7-12, so the drawn world updates at 7-12 Hz.
   - After that, a 200-250 ms step comes every ~2 s until the run ends (g39-73).
   - At 10 times the yield the simulation will fall behind.
   - Work spread with `Sim::paced` depends on the machine, and tests that don't record (replay.rs:168) will drift under load. Budget by units of work instead of milliseconds.
6. [major] **Item 6 claims "cost: none", and the author's next run contradicts it.** perf/stress.csv:12 (bedaa89, plume moved onto the drawing pool): 3 ion fell to 11.4 fps with main 141 ms, against 47.4 / 20.4 before. That's a single run. The machine has 20 cores and roughly 45 threads in pools, several at the highest priority (sim.rs:552-575, lib.rs:50, main.rs:592-598). Measure every change to the pools.
7. [major] **Item 4 contradicts itself.** "First in, first out by tick" and "on screen before off screen" clash whenever an earlier blast is off screen and a later one is on it. Say which wins; ordering per region is one way. Also, "settling" happens in the simulation (sapper.rs:4120); deferring it by the camera's position would break replays.
8. [major] **The bench isn't massive.**
   - **No swarm:** quads are 0 in every scene, though 500k drones zoomed out cost about 8 ms (frame-map.md:37).
   - **No scale ladder:** no 10 Mt, no 3 × 1 Mt, no 10 blasts within a second.
   - **3 ion doesn't reach its peak:** its drawing cost was still rising from 8 to 45 ms a frame when the run ended, so the peak isn't known. What grows with time hasn't been found.
9. [minor] **The conditions add noise.**
   - **One run per scene:** the three idle runs alone vary in frame max from 19.3 to 24.8 ms (stress.csv:2-4).
   - **Background window:** `--background` puts it at the bottom of the stack and it is never focused (`focused` is 0 in every sample) while Benjamin works.
   - **Small window:** 1280x720, but he plays maximized (main.rs:565).
10. [minor] **"Any pixel difference is a bug" can't be tested as written.** plume.rs:364 sums floats in parallel with rayon, so a plume isn't bit-identical from run to run. Draw both paths in the same frame and diff them. Item 3 also changes the fields that ion.rs:357/706/759 and units.rs:2185 read. [defers to art on the look]

### Challenge
**Take the fluid off the frame.** Step each plume as a background job, in game-time order, double-buffered. The frame only reads the last finished fields (and, after item 2, uploads them). This removes the step-frame spike that shading on the graphics card leaves behind, and it scales with plume count until the cores are full. When overloaded, the smoke steps less often instead of the frame rate dropping. The cost is smoke one or two frames (17-33 ms) late against the blast, with order kept. The readers in ion.rs and units.rs read the finished buffer.

### What I'd need to see
- **The bench fixed** (window from game 32, `Time<Real>`, the backlog and SLOW logged, the largest publish gap, `parts_max` and main p95 kept), then 3 runs a scene at his real window size.
- **Render-thread and graphics-card time:** Bevy's render diagnostics or PresentMon.
- **Bigger scenes:** 10 Mt; 3 × 1 Mt; 10 × 100 kt within a second; 500k drones plus 1 Mt; 3 ion run to its peak.
- **Per-frame times of the drawing part,** to confirm the every-third-frame pattern.

### Confidence
- **High** on the bench faults (code and logs read).
- **Medium** on the cause of the spikes: inferred from max/mean ratios and the 20 Hz step, not traced.
- **Low** on how much time the render thread and the graphics card take: not measured.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\tools\perf\stress.py, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\log.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\sim.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\perf\stress.csv, C:\Users\bkonen\Downloads\DarkForestTheory-source\logs\game-2026-12-10_20-36-19.jsonl. My scripts are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\performance-bedrock\ (dump.py and win.py).
