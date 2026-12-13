## Performance critic: the 13 Dec cutter, hauler and pathing changes at swarm scale

**Verdict:** pass with changes. Measured against 8954bec, the day ends with no loss in frame rate at any zoom, and pan and mid zoom got better (worst frame 33.8 to 22.6 ms). But the headline "back under budget at coverage" claims too much: the scale target is still not met, the test never draws a covered planet, and the cache credited with the gain has no on/off switch.

**Grade:** invented device. On frame budget and on whether the measurements mean what is claimed I lead at every grade. How things look goes to art, physics to accuracy.

### Findings
1. [blocking] **The scale target still fails. Today's work didn't cause this, and it doesn't fix it.** Figures are f8ad912, then the baseline.
   - Far zoom: 48.4 fps (47.4). Every frame over 20 ms (785 of 979). The swarm view part alone takes 12.7 ms a frame (cover-now2.txt).
   - Mid zoom: the simulation ran at 6.1x when 10x was asked, and 3.7x in the snap that follows. It fell 72 game seconds behind in 19 s. One step took 462 ms. The cost is "sand and heat", 100-154 ms per game second.
   - "at coverage" overstates the test. Only 39k-96k drones are simulated one by one. About 1.46M of the 1.5M sit in the far-sector count (`packet`; my sums over logs/game-2026-12-13_18-23-03.jsonl). Only 2.9% of the body was eaten by the end. This is not "a planet covered in working drones".
2. [major] **The cache credited with the gain was never measured on and off.** `DFT_NOLEGCACHE` only turns off `leg_ends`' cache (src/swarm.rs:5225), which is older (c43498a). The leg_over cache (`LEG_OVERS`, src/swarm.rs:5129-5183) has no switch. So ab-cache/ab-nocache measured the old cache: pan drones 11.4 against 13.3 ms, 53 against 43 fps, one run each. The 19.7 to 2.6 ms is cover-now against cover-now2, which changes two things at once (Raster and leg_over). The only clue that leg_over's cache was the cause is drawprof-before-route-cache.txt: cutters 14-15 ms, haulers 0.02-0.1 ms.
3. [major] **The caches have no fixed memory cost, and they break down at scale.** There are two global maps, each 64 shards of up to 8192 entries, keyed on the leg's ends as raw float bits. When a shard fills, all of it is cleared.
   - Memory: by my estimate up to about 130 MB together. The run's memory went up 1.64 to 2.01 GiB at pan end and 1.50 to 1.73 GiB once grown. Dormant cells also rose 25% (15.6M to 19.5M), and nobody explained why. A candidate, not shown: `spill_cargo` on each of about 1,500 deaths a game second. Memory is "the only real limit he accepts".
   - Scale: once more than about 524k legs are live (10x the individuals), every shard clears over and over. The draw falls back to the 14 ms cost, plus two locks and two SipHash lookups per drone per frame.
4. [major] **The GPU is not measured, and the shape counter no longer counts the drones.**
   - `gpu_ms` is 0 in every sample of all five logs.
   - At 60 Hz the fps average can't go above 60, so "58 to 60" can't show headroom. Use main_ms, which went 9.8 to 9.1 ms in pan.
   - The render thread went up: pan 3.1 to 4.2 ms, near 1.9 to 2.7 ms.
   - `quads` at near zoom fell from 1739 to 3, because block-drawn cutters go to the detail meshes, which nothing counts. So the vertex volume of the new block-drawn machines (6 vertices per cell, and folded cells skip a duplicate only when it comes straight after, machines.rs:496-503) is invisible to the log.
5. [major] **Single runs, and the noise is bigger than the claims.** The same plan, with nearly the same code, gave pan drones 11.4 ms (ab-cache) and 2.6 ms (now2). The simulation lagged 16.5 game seconds in pan on the baseline and kept up on f8ad912, and nothing in the diff explains that. The final far phase is not a fair comparison: f8ad912 had **0** individual drones there (drones 0 -> 0) against 17-56k on the baseline, so its 53 against 47 fps is not a gain.
6. [major] **Making cutters fly cuts the work done per individual, and individuals are a budgeted resource.** On the Dev planet: 15.4k cutters against 19.6-22.3k, and 0.0014 eaten against 0.0021-0.0026 (35-45% less). The number of individuals is capped by the far budget (src/swarm.rs:3703), so each cutter flying 2.4 km for a minute is a working drone missing on screen. A cheaper simulation bought with less work is not a speed-up. This bears on the cutter count mandate. Whether it matters for the game is Benjamin's call.
7. [minor] **Replay after the simulation changes is not shown.** `relocate`, `drop_to` and `spill_cargo` change results. They look deterministic: they key on tick and hash, and the caches are drawing-only (`drawn_at` is never called from the simulation). But no recording made on f8ad912 has been replayed.
8. [minor] **Culling skips long flights.** A drone with both ends more than 400 m off screen is skipped (drones.rs:719), so long flights across the screen vanish. That is cheap, but it costs the look **[defers to art]**.

### Challenge
Drop the global hash caches. Work out each leg's fixed parts (fields, way lengths, cruise) once, when the simulation reports a change of leg (the `changes` list at drones.rs:504 already exists), into a slot array indexed by drone id in `PathIndex`. That means no locks, no hashing, no float-bit keys and no clear-all cliff. Memory is a known 64-80 B per individual, it scales linearly to 10x, and stale entries can't build up as drop-off points sink.

### What I'd need to see
- Three runs each of the coverage plan on 8954bec and f8ad912, plus f8ad912 with leg_over's cache switchable. For each phase: min one-second fps, frame max, main_ms p95, render_ms and step_max.
- gpu_ms actually measured, and a count of the detail-mesh vertices.
- Memory with the caches off, and the dormant-cell rise traced.
- The same plan with the individual budget at 10x.
- One replay of an f8ad912 recording.

### Confidence
Medium-high. It rests on the five game logs, summed per phase by me, and on the diff. Every comparison is one run, so differences under about 3 ms or 5 fps may be noise.
