## Performance critic: cutters and haulers as built, and the procedural-machines proposal

**Verdict:** pass with changes. Today's scenes fit the frame budget easily, but nothing measures the close-zoom paths at real swarm sizes. The proposal's cost section is guesswork and keeps a drawing method that won't scale.

**Grade:** invented device. I lead on frame cost, on scaling and on whether the numbers mean what they claim, at any grade. Whether a level-of-detail change looks right is for the art critic; I only say what it would change.

### What I checked
The game logs of the two films: logs/game-2026-12-13_15-36-58.jsonl (asteroid) and logs/game-2026-12-13_15-40-04.jsonl (Dev planet). Their camera events match the snap counts in the brief. I also read the drones.rs code paths the brief names, src/swarm.rs and src/flow.rs.

What works: every second of both films ran at 60 fps, worst frame 17.5 ms, p95 17.3 ms. Worst `main_ms` was 12.75 ms (Dev planet at 0.2 m a pixel, about 11.8k drones, 67 haulers). The game clock kept to time (achieved 1.97-2.07).

### Findings
1. [major] **Each frame, every flying drone near the view re-walks its flock's flow field.** `Leg::drawn_at` → `leg_way` (src/swarm.rs:5088) calls `way_in`, `meet_m` and `along` (src/flow.rs:179, 240, 265) each frame. These are walks of up to 4096 or 100,000 steps, and their answers depend only on the leg, which changes only when a new leg arrives. The logs show the cost. Past MIN_PX (3 px; drones.rs:214) the drawing switches from the grid to the per-drone path, and the drones part jumps from 0.33 to 1.44 ms on the asteroid (t 177→179), with no more drones on screen. On the Dev planet it goes from 0.45 to 1.57 ms, max 2.0. The cost grows with path length, so with planet size and flock reach. Fix: when a leg changes, store `ea`, `eb`, `da`, `db` and `dj` (the end points, their distances and where the two ways meet) in `Fleet`, and do only the `along` walk each frame, or a lookup in a polyline built once per leg. This is drawing-only, so replays are safe.
2. [major] **No stress scene covers this subject.** The swarm scenes in tools/perf/stress.py:60-72 use 2.0 and 20 m a pixel. At those zooms cutters are grid cells and haulers are single marks, so the shape drawing, hauler blocks, tentacles, formation and shoves never run under load. The only numbers come from these films: about 12k drones, one run each, at 2x. Add "swarm 300k + 0.15 m/px" and "swarm 300k + 1.5 m/px" (haulers drawn as blocks) to stress.py at real speed, 3 runs each.
3. [major] **The logged numbers can't show what haulers cost.** Each hauler adds 1 to `quads` (drones.rs:1025) but draws about 90 hull blocks plus 40-60 tentacle blocks. Units are not counted at all. So `quads` falls from about 1000 to 670 as the camera zooms in, while the blocks drawn don't drop. `P_DRONES` (drones.rs:1959) lumps cutters, haulers, units, spotters, animals and explosions into one timer. Count every block drawn and time haulers, cutters and units separately.
4. [major] **Hauler drawing is serial and only extrapolated beyond about 50.** At exactly 1.5 m a pixel, haulers are 8.0 px wide. That is right at `HAULER_MARK_PX` (drones.rs:280, 913), so each hauler is drawn as about 150 quads, each 0.67 px wide, in a single-threaded loop. Each one also pays a `Mix` collect plus `ore_cells` (two allocations a frame, same result each time), and a 30x30 `position` search (drones.rs:924-943). The measured cost is 0.35-0.5 ms with 28-54 haulers. At 1000 haulers in view that is roughly 10 ms on the main thread, by extrapolation, not measurement. Option: raise the mark threshold to about 2 px a block (24 px), or cache each hauler's hull. That changes the look at mid zoom, so the art critic decides.
5. [minor] **A once-a-second lump in the simulation grows with the swarm.** `step_max_ms` reached 31.7 ms at 7.5k drones (Dev planet t 135), almost all in "per-second: packet". That covers swarm.rs:4433-4451: `hauler_work`, `flow_work`, `allocate` and more. In stress2.csv the 300k scene shows step_max 70.6 ms. The game log doesn't record `unit_prof[U_HAULER]`, so I can't say how much of it is haulers. Log it.
6. [minor] **The brief misdescribes the films.** Both logs say speed "2x", not 5x. The snaps were at game_s 301-366, not "about 750". Frames 0.15 s apart are 0.3 game s apart, not 0.75. This matters to whoever judges motion.

### On the proposal
- "A few ms" for generation and "the same blocks per unit as now" are estimates, not measurements.
- Upper bound, by arithmetic: at the shape zoom (≤0.167 m a pixel) a fully covered planet could put up to about 25k cutters on screen. At 20 blocks each, 6 vertices per block and 28 bytes per vertex, that is about 84 MB built and uploaded per frame. Today's 9 blocks already gives about 38 MB.
- Generation must be seeded per variant and single-threaded, or variants differ between runs and film comparisons drift. It is safe for replay only while size never feeds the simulation. "Tech level scales size" must stay drawing-only, or it goes through the simulation and is re-blessed.

### Challenge
Since variants become fixed block masks made once, don't emit their blocks again every frame. Pack every variant into one texture atlas and draw each machine as one rotated quad per instance: position, angle, variant, shade and light strength, about 32 bytes. Then cost per unit no longer depends on detail, so the proposal can add as many organs as art wants. The animated parts (tentacles, hold fill, lights, legs) stay as small block overlays. Art must confirm that rotated nearest-neighbour sampling reads the same as today's rotated block quads.

### What I'd need to see
- The two 300k close-zoom stress scenes, before and after the leg cache, 3 runs each at real speed: `frame_ms.max`, `parts_max_ms`, block count.
- A hauler count sweep (50, 500, 2000 in view) at 1.5 m a pixel.
- `unit_prof` per unit in the game log.
- The generator's measured load time.

### Confidence
Medium. The film numbers are single runs at about 12k drones, 2x speed and VSync on. The scaling claims are code reading plus extrapolation, marked as such.

Files: C:\users\tron\Downloads\DFT\game\src\drones.rs, C:\users\tron\Downloads\DFT\src\swarm.rs, C:\users\tron\Downloads\DFT\src\flow.rs, C:\users\tron\Downloads\DFT\tools\perf\stress.py, C:\users\tron\Downloads\DFT\logs\game-2026-12-13_15-36-58.jsonl, C:\users\tron\Downloads\DFT\logs\game-2026-12-13_15-40-04.jsonl
