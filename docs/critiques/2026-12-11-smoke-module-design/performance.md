## Performance critic: the smoke module (design proposal)

**Verdict:** pass with changes. Moving the smoke onto the graphics card at a fixed step is the right foundation. As written, though, it promises "never a skipped step" without saying what that costs at the game's higher speeds, its cost estimate counts cells when the real cost is the number of passes, and it has no plan for measuring it.

**Grade:** mixed (nuclear, conventional, buried and kinetic charges are real; ion and fissure are the game's fiction). I lead on the frame budget and on what the measurements show at every grade. How it looks goes to art and cinematic, the physics to accuracy.

### Findings
1. [blocking] **The fixed step has no limit at higher game speeds.** The proposal says (proposal.md:68-72) "at 2x two [steps]... never a skipped one... never falls behind". But the game's speeds are `[1, 2, 5, 10, 30, 100, 300, ∞]` (game/src/sim.rs:14). At the proposal's own 1.5 ms of card time per step, 5x costs 7.5 ms a frame, 30x costs 45 ms and 300x costs 450 ms. A single 50 ms hitch also asks for 3 steps at once, and there is no cap, so it can fall further and further behind. Needed: a cap on steps per frame (2-3), and a stated rule for what happens above it. Options are a longer step (semi-Lagrangian stays stable, so state the CFL cost), smoke on its own clock capped at 2x real time with the lag shown, or "kept as numbers" above some speed. Say what each option does to the order of events.
2. [major] **The cost is in the passes, and the pressure solve as specified won't finish its job.** About 60 passes × 3 levels is roughly 180 compute passes, each with its own barrier, every step. Each covers only 65-196k cells, so per-pass overhead, not cell count, sets the cost (§8 counts cells). Separately, 40-60 Jacobi sweeps spread pressure only about 60 cells across a 256-cell grid, so a whole cloud's divergence stays in. Use a warm-started multigrid V-cycle, or red-black Gauss-Seidel run inside each workgroup's shared memory with several sweeps per pass. Then time it per pass.
3. [major] **The swarm and flying rock as "movers" don't fit the 0.5 ms processor budget.** The bench already runs a 100k swarm (21,195 drones on screen, perf/stress2.csv), and the perf workflow targets 500k cutters. A force list built on the processor for 300k discs is about 10 MB a frame to upload, before thrown rock is counted. The drone mesh is already uploaded whole every frame (frame-map.md:21, drones.rs:219). Splat movers on the card from that buffer, or bin flocks into a coarse field, and state the cap.
4. [major] **Game code reads the smoke on the processor today, and the proposal doesn't mention it.** The spotter's laser stops in smoke via `plume::shown` (game/src/units.rs:2214). The ion beam's fork and its other checks use `plume::density` (game/src/ion.rs:357, 706, 759). With the fields kept only on the card, each of these needs a readback: either 1-3 frames late (asynchronous) or a stall. Plan a small asynchronous readback of a low-resolution density copy, and accept and state the delay.
5. [major] **No plan for measuring it, and today's tools can't show its cost.**
   - Bench fps is pinned at about 60 in every row of perf/stress2.csv, so fps can't show how much headroom is left.
   - `gpu_ms` is logged only as an average, and only with DFT_GPUTIME (game/src/log.rs:505-508). stress.py doesn't write it to the CSV. It only counts passes that report their own timing, so a custom compute pass is invisible until it adds its own timers.
   - Noise: three runs of the gpu tag at 10Mt close gave main_p95 of 17.5, 18.9 and 17.3 ms, against 18.7 for cpu. That spread is larger than the effect, so take at least 3 runs per tag.
   - The proposal's lag figure understates its own bench: plume_lag reached 0.49 s (10Mt close, gpu) and 0.59 s (10Mt close movie), against the 0.22-0.31 s it quotes.
   - out/perf/clock.txt (10 kt) is healthy: lag at most 0.069 s, steps an even 0.033 or 0.05 s, the longest hold 0.083 s. The speed complaint therefore comes from the big scenes, and the "before" needs a FLUIDCLOCK trace of 10Mt close.
   - Add to stress2.csv: gpu_ms (average and maximum), smoke steps per frame (maximum), and smoke lag.
6. [minor] [defers to science] **Pulses through the pressure solve.** An outward radial push has no swirl, so the pressure solve removes it. It should go in as a set divergence term in the solve, which costs nothing extra. Early shocks cross many 4 m cells in 1/60 s, so the ring must be swept across the cells it passes through, not stamped where it ends, or thin rings will skip cells.
7. [minor] **The clipmap against the screen, and the ground's walls.**
   - The inner level is 256 × 4 m = 1 km across, against a 2.56 km bench view (1280 px at 2 m a pixel) and 7.7 km at 4K. Most smoke on screen would sit on 16 m cells. [art decides whether that's acceptable]
   - The ground deforms every frame during blasts. Build the wall mask on the card from the ground data, not by drawing it on the processor and uploading each change.
8. [minor] **Old and new fluids running together.** In work stages 1-5 both systems run at once. Bench that combination and report the total.

### Challenge
Use the three clipmap levels as the coarse levels of a multigrid pressure solve, warm-started from the last step. A V-cycle over 256→…→8 with 2+2 smoothing sweeps is about 20 passes a step instead of 180, and it actually converges at the 1-16 km scale of a 10 Mt cloud. That buys the headroom for 2x speed and for 10 blasts at once, which a pass-bound Jacobi solve can't.

### What I'd need to see
A FLUIDCLOCK trace and 3 stress runs of 10Mt close and the 300k swarm with 10Mt close, before and after. Card time per pass, using the module's own timers. Steps per frame at 1, 2, 5 and 30x. A forced 100 ms hitch, to see the catch-up. 10x100kt in 1 s plus a 300k swarm, to test pulses and movers together.

### Confidence
Medium-high on findings 1, 3, 4 and 5, which rest on the code and the CSV. Medium on the cost in finding 2, which is reasoning, not measurement (RTX 3080, 20 cores, clock.txt header).

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\sim.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\units.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\ion.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\log.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\perf\stress2.csv, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\perf\clock.txt
