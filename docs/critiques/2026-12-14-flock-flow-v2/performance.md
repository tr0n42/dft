## Performance critic: Flock flow v2 (design proposal)

**Verdict:** pass with changes. The pure place function is good bedrock, but the cost plan has no measured number, and three of its cost claims are contradicted by the code.

**Grade:** invented device, so spectacle leads on the machines and their motion. I lead only on whether it fits the frame and the tick, and whether the audit measures what is claimed; look goes to art and cinematic.

### Findings
1. [blocking] **The simulation's `place()` lands in loops that visit every trip.** `wreck_slots` walks every trip of every flock with no cull (src/units/slots.rs:834-844), plus a linear `waiting.contains` per trip (:836). It runs per blast (src/units/sapper.rs:8789, :8874); :9087 and :9203 ask again per trip in reach. Today `slot_pos` is one lerp (slots.rs:802-822). `place()` is a streamline walk (88 squares per field radius, swarm.rs:3318) plus sines. At 500k trips, even 1 µs each is 0.5 s in one step, per blast. Needs a flock-box cull (the hit must carry bounds), streamlines cached in the simulation per (field, destination square), and a stated `step_max_ms` limit for ten blasts.

2. [major] **No baseline and no frame gate.** Cost is "to be measured" (proposal:217-221), and the stages gate only on jumps and pops (:205-215).
   - The audit run is vsync-capped (600 frames per 10 s in out/flow-audit/base-slots.txt), so it shows no cost.
   - It holds about 900 to 5,600 slots in view (watched deltas x4) against a 60,000 budget.
   - It covers one flock at 1x, with no blast or hauler event, one run.
   - It skips frames of 1 game s or more (game/src/flowaudit.rs:137), which is a 100 ms hitch at 10x.
   - It locks a mutex per cutter (:74), so audit-on runs can't be timed.
   - perf/stress.csv has no slots scene, and its idle scene is already at frame p95 17.7 ms, step max 23 ms.
   - Sweep time is already printed (src/bin/stress.rs:107) and not quoted.

3. [major] **"One field per flock serves every leg" fails with several docks.** There are up to 4 (data/economy.toml:72), and `pick_dock` takes the nearest *served* one (src/units/fleet.rs:77), not the one T was seeded nearest. T then books the wrong time and steepest descent leads to the wrong dock. Either one T per dock (cost up to 4 x the estimate) or T from the landing point plus a straight rise, as slots.rs:482 does now.

4. [major] **Field swaps under booked legs.** Fields are rebuilt every 15 s (swarm.rs:475). A 160 m leg at 20 m/s (economy.toml:35, :40) lasts 8 s, so about half of long legs straddle a rebuild. "Arrives exactly ... without re-timing" (proposal:112-114) is then false. Every tracer of the flock takes an offset in the same frame, and every polyline of that flock goes stale at once; today's cache budgets 6,000 a frame (game/src/drones.rs:606). Pin each leg to the field it was booked on.

5. [major] **Sweeps at scale.** All due fields are built in one tick a second (swarm.rs:3294, :4588). At the cap of 3,000 flocks (swarm.rs:469) that is 200 builds a game second, or 2,000 a real second at 10x. Each 1 ms a build is then 2 core-seconds a second, on the pool the drawing shares. Spread them by (tick + flock).
   - Memory: a field is 122 KB now (177 x 177 squares), 359 MB at the cap. T as f32 doubles it. Store u16, and only the reached band.

6. [major] **The game side is O(swarm), not "at most 60,000".**
   - Every trip is published with a cloned Vec per cut (slots.rs:494-495).
   - Each is inserted into one HashMap on the main thread (drones.rs:795-799).
   - That map is walked whole, serially, five times a frame (drones.rs:951, 964, 1136, 1219, 1350).
   - Slots walk the field uncached every frame (:1231).
   - Counting "slots in view" for f needs the same walk.

7. [minor] **Replay and keys.** `flow_meander` and `flow_bands` feed the simulation's `place()`, so they must be recorded `sim = true` tunes (src/replay.rs:90). No term of it may fade with zoom, speed or frame rate. `slot_id` is a 31-bit hash (slots.rs:41-43): about 58 collisions expected at 500k, so two slots would share one tracer offset.

8. [minor] [defers to art/cinematic] **Game-time terms alias at speed.** The 3 Hz bite and 0.2 s pounce are 2 and 1.2 frames at 10x (the stills' speed). Fade them by real period, in the game only.

### Challenge
Don't book by T. Keep booking on the existing chamfer distance: outcomes stay bit-identical, nothing is re-blessed, and "books unchanged" comes free. Make T and the streamlines a lazily built pure function of the immutable `FlowField` (docks captured at build, cached on the Arc). The game builds it for flocks near the window; the simulation builds it only when a blast reaches that flock. Both get the same answer, and the simulation's results don't depend on who built it, so R1 holds.

The drawn speed is scaled to meet the booking. The 10/14 metric overstates straight flight by up to 7.7% (at 21.8 degrees), so open flights draw up to 8% slow. Short axis-aligned legs into rock draw roughly 10% fast by my estimate. It can be seen through by timing one cutter on a short hop at 0.3 m a pixel.

Cost falls from 200 eikonal builds a game second to the few flocks on screen or under a blast, and memory falls with it. The same purity lets the game hold only trips of flocks near the window (a late one is drawn mid-flight, in the right place), with each flock's slots kept in hash order so the nested sample is a prefix.

### What I'd need to see
- A slots stress scene (300k asked, plus a blast, at 1x and 10x), three runs, before stage 1 and after each stage: drones part p95 and max, `step_max_ms`, `behind_s`.
- "flow fields: N swept, M ms" at 3,000 flocks, now and with the eikonal sweep.
- `place()` in ns a call, and memory at the flock cap.
- The audit at 10x and 30x, through a blast, a hauler leaving, a flock merge and a field rebuild, with the long frames counted.

### Confidence
Medium. The structural findings are read from code (paths under C:\Users\bkonen\Downloads\DarkForestTheory-source). Every millisecond figure is arithmetic, not measurement: nothing was run, and the present sweep's time is not shown anywhere I was given.
