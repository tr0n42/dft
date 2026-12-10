# Response: performance bedrock, design stage (10 Dec 2026)

Performance and accuracy said rework; cinematic and art, pass with
changes. The plan changed course on their findings: the bench first, then
what the corrected bench showed, before anything else.

## Performance

1. **Bench window misses the detonation (blocking): accepted** (5daf183).
   The window opens 0.5 s before the blast at game 32 s.
2. **`behind` 0 by construction; Time virtual (blocking): accepted.**
   Behind is game time against the log's running clock; frame times on
   `Time<Real>`; the slow motion asked logged as `slow`; the lowest
   real-time share reported. (A first try ran the blasts at 4x; caught from
   its numbers, marked BROKEN in perf/stress2.csv, fixed in c6eef9a.)
3. **Headroom from the mean: accepted.** The bench reports the worst
   second's p95 of the game's own work, its longest frame, seconds with a
   frame over 16.7 ms, and the effects' worst frame.
4. **Spikes from the 20 Hz fluid step: accepted, and the challenge taken.**
   Plumes are stepped off the frame on the drawing pool, the frame drawing
   their last picture meanwhile (c6eef9a): 1 kt seconds over budget 19/40 ->
   0/40, 10 kt 26/40 -> 1/39. The catch-up is at most three steps a job,
   longer ones when behind; never more than a second dropped.
5. **The 1 Mt is a repeating stall: accepted.** Stack samples put it in a
   blast's stray-ground scan reading untouched sky from the generator;
   fixed exactly (e2c5dc0): 10 Mt behind 14.6 -> 1.9 s, longest step 898 ->
   440 ms; 1 Mt longest step 320 -> 167 ms. Units of work rather than
   milliseconds for pacing: not done (no new pacing was added).
6. **Item 6 "cost none" contradicted: accepted.** Moving the plume's drawing
   onto the pool lost its rectangles (the queues are per thread) and leaked
   2.6 GiB; reverted, and every pool change measured since.
7. **Item 4 contradicts itself: accepted.** No presentation queue was built
   tonight; when one is, order is per region (accuracy 4).
8. **The bench isn't massive: accepted in part.** Added 10 Mt, 3 x 1 Mt,
   10 x 100 kt within a second, the ion for 60 s, a salvo at the movie end.
   Not added yet: a swarm (500k drones).
9. **Noise: partly accepted.** `--runs` added; most comparisons are still
   one run each, stated as such. Window size and focus unchanged (the
   corner window, 1280x720), stated.
10. **Pixel-exact test: deferred** with the shader port (not started).

## Accuracy

1. **1 Mt at 59-69% of real time, unseen (blocking): accepted.** Now seen
   (`real_min`); the detonation freeze behind it was the air blast's dust
   fluid's first wall pass building plant chunks over kilometres (41a88de):
   1 Mt worst frame 367 -> 29 ms.
2. **The stall's shape: accepted** (performance 5).
3. **Vorticity confinement against the 10 Dec ruling: accepted.** The
   coarse-velocity grid (item 3) was not built; CURL unchanged.
4. **Order per region; the ground and what is on it one unit: accepted**
   for any future queue; none built tonight.
5. **A late plume silently loses time: accepted** (c6eef9a): catches up with
   longer steps; only more than a second behind is dropped.
6. **Merging plumes: accepted** (none merged).
7. **Walls on a coarse grid: accepted** (no coarse grid built).
8. **No projection today: noted.**
9. **Lever 0 rows: not yet.**

Challenge (pay for detonations before they happen): not built tonight; the
freeze it would have hidden was found and removed instead.

## Cinematic

1. **Detonation second cut out: accepted** (performance 1); its freeze
   found and removed (accuracy 1).
2. **Repeating stall: accepted** (performance 5).
3. **The hit never delayed: accepted** for any future queue.
4. **Bench at today's look only: accepted in part** (a salvo at the movie
   end, the ion for 60 s, 10 x 100 kt).
5. **Coarse velocity per kind: accepted** (not built).
6. **The ion's knots: for Benjamin** (written in the dev log).

Challenge (slow motion driven by the backlog): not built; with the stalls
removed there is less to cover. Kept as an idea for the lever.

## Art

1. **Nearest filtering would draw fluid cells: accepted** for the shader
   port (not started).
2-3. **Shader inputs and an exactness test: accepted** for the port.
4. **Knots: for Benjamin.**
5. **No grid switching on screen: accepted** (none built).
6. **Coarse velocity at walls: accepted** (none built).
7. **Two painters: noted.**
8. **Struck techniques** (flipbooks, a curl-noise layer, 1-in-16
   reprojection): agreed; struck from the plan.
9. Bench first: done.
