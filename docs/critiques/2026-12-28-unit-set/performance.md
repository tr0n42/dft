## Performance critic: the whole unit set, in its three tiers

**Verdict:** rework the evidence; pass with changes on the code. The frame-time table cannot show whether any unit fits the 16.7 ms budget, because the way it is collected misses the worst frames. Reading the code, I found no unit whose own work comes near the budget. I did find structural problems that will matter once there are many rigs.

**Grade:** invented device. On frame budget and on what the measurements mean I lead at every grade. Where a fix would change the look (work arriving in one-second pulses, the dowser's dust, the wave cut off by culling), I say what changes and leave the verdict to the cinematic and art critics.

Taste entries applied: 13 Nov ("performance impacts more than we need actual performance"), 11 Dec (the simulation rate must stay steady where it shows), 15 Dec (a one-off cost well over a frame is a dip).

### Findings

1. [blocking] **frame-times.txt misses the worst frames by construction.**
   - `frame_ms` is `pace.raw`, the time between the previous frame's start and this one's (game/src/pace.rs:70-72). It is logged only on kept frames (game/src/tape.rs:384).
   - The wait for the simulation happens inside the kept frame itself (tape.rs:328-347), so it never appears in that frame's `frame_ms`. Kept frames fall on whole game seconds, which is exactly when the simulation runs its once-a-second batch.
   - Only 1 frame in 6 is sampled at all (`len@1x/6`, tools/film/rigfilm.sh:15).
   - The only takes whose index.csv survives are out/tape/rig-tiller-{normal,elite,oc}. In rig-tiller-normal:
     - the table gives max 73.3 ms, but `wait_ms` reaches 243.4 at game 66.0, 109.6 at 53.0 and 114.4 at 79.0;
     - 57 of the 140 whole-second frames waited more than 16.7 ms.
   - Medians sit at 16.6-16.8 ms in 28 of 29 takes, with p95 within 0.5 ms. That is the display's refresh, so the table shows no headroom at all.
   - There is no `main_ms`, `parts_max_ms`, `sim.step_max_ms` or game-clock lag, and the PC had other work running.
   - Result: the spikes in dowser-oc (132.5 ms), fracker-oc (70.9), helios normal/elite/oc (62.4 / 68.5 / 50.0) and siphon-normal (p95 27.1) can't be blamed on the units or cleared of blame. Their tapes are gone.

2. [major] **Every rig runs inside a once-a-second batch that already costs too much.**
   - Rigs are "stepped once a game second" (src/units/rigs.rs:8). `rigs_work` sits in `specialists_work` (src/units/platform.rs:726), which runs under `tick % ticks(1.0) == 0` (src/swarm.rs:5025), on the same tick as `slot_second`, `packet_work`, `far_work` and `tunnel_work`.
   - The batch is not new and not caused by the rigs. Takes with no rig show the same thing: unit-cutter-normal waits a median 19.3 ms on whole seconds against 1.3 ms otherwise, unit-sapper-normal 13.8 against 1.8. Tapes from 18 Dec (jets, bh, blastbox) already had 13-17 ms.
   - Fixed-time stalls appear with or without a rig: 213.8 ms (unit-sapper-normal) and 218.6 ms (unit-accumulator-normal) at game 66.0.
   - The batch grows over time. From game 136 s in both tiller takes, the frame before each whole second takes 23-80 ms (rig-tiller-normal: 73.3 at 144.0, 60.0 at 150.0, 62.9 at 160.0).
   - Whether the tiller adds to this is not shown: there is no control take without a rig.
   - Effects-in-order cost: each rig's whole second of work lands on one tick. The Maw lifts up to 60 cells (`maw_power_cells`) and the Eater about 100 at once (`MOUTH_R` 12 m, 4 m a second). [defers to cinematic] whether these pulses can be seen. A 0.25x tape of the Maw and the Eater would settle it.

3. [major] **The twelve units have no cost line.**
   - `unit_prof` has seven buckets (swarm.rs:5923-5929). `rigs_work` and `tier_tricks` are charged to the forester (platform.rs:719-747: everything after `q`, minus the abductor, goes to `U_FORESTER`).
   - On screen, `rigs::draw` shares one part with `units::draw`, `unit_marks` and `steam` (game/src/drones.rs:2412-2417).
   - So neither log can show what a Maw or a Dowser costs, which is the "impacts" Benjamin asked for on 13 Nov.

4. [major] **Per-thread state in the drawing code causes duplicate effects.**
   - The dowser's `FRONT` (game/src/rigs/dowser.rs:24-27, 304-326) and the fracker's `WAVES` (game/src/rigs/fracker.rs:33, 379) are `thread_local!` state, not caches.
   - `drones::draw` is an ordinary system (drones.rs:901, no NonSend), so it runs on whichever thread of Bevy's compute pool is free (main.rs:813-819, up to cores minus 2).
   - When it lands on a thread holding an old entry, the dowser:
     - takes it for a new slam (8 `blast_dust` and 10 sparks again);
     - re-emits dust from 0 out to the current front (dowser.rs:336-343). During an ECHO (step 12 m, reach 2500 m) that is about 270 dust bursts a side in one frame.
   - A fracker CREEP wave can likewise get its dust twice.
   - How often this happens is not shown. Fix: keep the state in a `Local` or a resource, as the helios does with a Mutex (game/src/rigs/helios.rs:24).

5. [major, estimated not measured] **The ECHO's fog charting holds the simulation's outbox lock.**
   - game/src/fog.rs:508 calls `charting(&run.0.out.lock().rigs, …)`, so the lock guard lives for the whole computation. That blocks the simulation thread's publish.
   - During an ECHO (`dowser_echo_m` 2500 m, about 3.5 s), `charts` scans a square of half-width n = ceil(1.3·2500/12)+1 = 272: about 297k cells a frame, with sqrt and atan2 on the ring.
   - It then marks about 14k fog cells across up to 26 grid levels (fog.rs:238-263). The band is 0.3 s of wave travel (281 m), so each ring is marked again for about 18 frames.
   - Fixes:
     - clone the dowser's view out before scanning;
     - scan each row only across the ring;
     - mark only the ground between last frame's front and this frame's.
   - dowser-oc holds the table's worst spike (132.5 ms), but that can't be tied to this without logs.

6. [minor] **The culling breaks the house rule.**
   - game/src/rigs.rs:165-170 culls by the rig's middle plus a guessed 160 m, which CLAUDE.md's culling section forbids.
   - The dowser's wave is drawn out to its reach: 320 m (480 m Elite), 2500 m for an ECHO. Its front will vanish whenever the dowser is more than 160 m outside the view.
   - The six kinds that fly up to the mother swarm get a box that reaches the swarm (distance to it plus 300 m), so they are almost always drawn. That is fine for one rig, not for many.
   - [defers to cinematic] on the vanishing. Fix: an honest box from `pts`, the wave's reach and the trips.

7. [minor] **Scaling is untested.**
   - Every take has one rig. Rigs only enter through `Input::Rig` (src/replay.rs:313); nothing builds them yet.
   - The fracker's shape cache clears itself above 16 entries (fracker.rs:52-54). With 17 or more fields on screen, every frame recomputes `Fissures::sideways` for every one.
   - `rig_views` clones each rig's `pts` on every publish (rigs.rs:463).
   - An upgraded Shepherd's ball (radius allowed up to 40 m, rig_shepherd.rs:36) would lift about 5000 cells in one tick (rig_shepherd.rs:73-98).

8. [minor] **Replay safety.**
   - The rest is clean:
     - no clock or core count in the simulation;
     - the HashSets are used only to test membership (rig_maw.rs:341, the eater's `seen`, fissure.rs:1241);
     - all randomness comes from `rig_hash` on the tick.
   - The gap: `rigs_hash` mixes only id, position and state (rigs.rs:507-513). A divergence in `a`-`d`, `pts`, the Overclocked surge timers or `worked_kg` goes unnoticed until it moves a rig. Mix in the tier, the timers and the `pts` length and contents.

### Challenge
**Put the per-second work on a phase wheel.** Give each rig the tick `id % 60` (and later every per-second subsystem one of its own), instead of stepping all rigs on the second.
- The batch they join is already 12-19 ms and grows to 25-80 ms by game 136 s. Twelve kinds times N rigs all landing there puts an O(N) cost at the worst possible moment: 15 Dec says such a dip must be spread.
- Rigs don't depend on each other, so staggering doesn't change the order of events within any rig. The screen already moves each rig on its own `t0`/`t1`.
- Stepping a smaller share every tick also smooths the one-second pulses.
- It changes results, so the replays need re-blessing on purpose.

### What I'd need to see
- Each take's game-log sample lines at real speed (DFT_SHOTS_REALTIME=1): `frame_ms` max and p95, the lowest one-second fps, `main_ms`, `parts_max_ms`, `sim.step_max_ms`, and how far the game clock lags real time. Or keep the tapes and report `wait_ms` plus every frame (`/1`).
- A control take with no rig: same body, seed and time span.
- A cost bucket per rig kind, in the simulation's profile and in the screen's parts.
- 10 of each rig at once on the dev planet, and 10 Overclocked dowsers echoing.
- A 0.25x tape of the Maw and the Eater, to check for one-second pulses.
- What causes the base scene's stalls at game 53, 66 and 79 s.

### Confidence
- **High** on the measurement flaw: I read tape.rs and pace.rs and checked the tiller CSVs.
- **Medium** on the per-thread state: the executor is certainly multithreaded, but I haven't measured how often the draw system changes threads.
- **Low** on how much the ECHO charting costs: I worked it out from the code; nothing was timed.
