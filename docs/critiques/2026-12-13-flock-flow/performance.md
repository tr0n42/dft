## Performance critic: Flock flow

**Verdict:** rework. The look-side maths is cheap enough, but the proposal costs only the frame. It leaves out the simulation step at a blast, where its cost has no limit, and it gives a 0.5 us target with nothing measured to hold it against.

**Grade:** Invented device. On frame budget, measurement and replay safety I lead whatever the grade. How the streams look is for the art critic, and outcomes are for the accuracy critic.

### Findings
1. [blocking] **A blast would place every slot on the planet in one step.** Each blast's scan calls `slot_pos` for every trip of every flock (src/units/sapper.rs:9064-9086), and `wreck_slots` does the same (src/units/slots.rs:821-831). The scan can't be paused partway, and it charges a flat `work += 2` a slot. Today `slot_pos` is a straight-line lerp (slots.rs:789-809), costing nanoseconds. Under the proposal it needs a smoothed curve, and the simulation never draws, so it has no curves stored when a blast asks. Hops between cells give nearly one curve per slot in flight. My estimate (not measured): 5-20 us a curve x 100k slots = 0.5-2 s inside one step. That breaks `step_max_ms` and holds back every event queued behind it, and 10 blasts at once is 10 such scans. The fix:
   - first skip whole flocks whose field square (352 m across: radius `search_m`+16, swarm.rs:3315) misses the blast's reach;
   - then skip trips whose stored bounding box misses it (the raw downhill way, plus 6 m of tube, the stirring at most, 3R and the smoothing's travel);
   - run `slot_point` only on what is left, and charge its real cost to the budget.
2. [major] **The game side is already per-slot, serial and re-planned every frame.** drones.rs:1212-1234, and when zoomed out drones.rs:1132-1137, loop over every slot trip in the world, place each one before culling, and call `Leg::drawn_at`. That works out the whole way again every frame (swarm.rs:5130 → `leg_ends` → `way_in`, `meet_m`, `along` walks, swarm.rs:5378, flow.rs:183-263). `LegPlan` was built to avoid exactly that (swarm.rs:5138-5140), but only drones use it. So "per drawn slot … run on all cores" describes culling and threads that don't exist yet. Build each curve once, when its trip view arrives, in a store the game owns (no lock shared with the simulation thread), with a limit per frame. Cull on the stored box, then place on `par_chunk_map`.
3. [major] **What the curves are stored under, and the rebuild every 15 s.** "Per (field, end cell)" doesn't fit hops between cells: those depend on both ends, so almost none can be reused. Each flock's field is rebuilt every 15 s, spread across flocks (swarm.rs:475, :3303). So every second, one flock in 15 loses all its curves at once, and a frame that rebuilds them lazily gets a spike. A path that changes mid-flight also jumps, and any jump over 40 m is read as a flock move and spawns a stand-in (`JUMP_M`, drones.rs:370). Instead, tie each leg to the field it set off with: keep that field's `Arc` (about 94 KB a field, at most two alive per flock). A rebuild then costs nothing on screen and doesn't move the simulation's place for the slot.
4. [major] **Re-timing each slot is not "one arc-length lookup".** Speed depends on w(s) times (1 - 0.5u² x tightness(s)), and that doesn't separate into a part for the path and a part for the lane. So every slot's map from time to distance along is its own integral. Done naively that is O(samples) a slot a frame, which by itself blows 0.5 us. Store cumulative-time tables for about 5 lane values per curve, interpolate in u and look up by binary search. Take the heading from a tangent table, not a finite difference, which doubles the cost. Three octaves of drifting curl noise alone come to about 150-300 ns (my estimate). With the tables, 0.5 us is plausible; without them it isn't.
5. [major] **No starting numbers, and nothing to measure with.** tools/perf/stress.py:42-77 has no scene with slots. game/src/log.rs logs neither a slot count nor the slot loop's time, and `parts_ms[4]` lumps it in with all blast painting. Before stage 1:
   - a stress scene with `DFT_SLOT_CUTTERS=1`, a grown swarm and blasts;
   - a slot count and slot timer in the log, and the blast scan's time in the simulation's profile;
   - before-and-after runs, three of each.
6. [minor] **Zoomed out isn't covered.** The tiny-drone branch places every slot. Beyond 4 m a pixel the 6 m tube is 1.5 px and the stirring is under a pixel, so keep the straight coarse path there. It could be seen through as a pop when zooming across 4 m/px while a wave is in flight: test that.
7. [minor] **Replay.** Everything `slot_point` reads in the simulation must be the simulation's own state:
   - `spectacle_flow` must be `sim = true` (data/tune.toml:4, recorded as `Input::Tune`, replay.rs:90);
   - the noise must run on game ticks;
   - machine positions must be the simulation's, not the drawn ones (sway, blown back).
   Field ids come from a counter shared across the process (flow.rs:43): fine for naming stored curves, never as a hash input. Which slots a blast kills will change, so re-bless any run with slots on knowingly.

What holds up: the clearance pass. The chamfer is O(squares) over about 31k squares, run on the threads that already build the fields; stored as u8 quarter-metres it is about 31 KB a field.

### Challenge
**Smooth the field's tree, not each leg.** The downhill ways form one tree rooted at the hauler, and every out, home and hop leg is a path in it. When the field is built, add one pass (O(squares), on the simulation's threads, depending only on the world, so deterministic): a smoothed position and a smoothed distance to the hauler for every reached square. That is Laplacian smoothing over parent and children plus the clearance push, about 125 KB as i16 offsets. The game already receives it in the field it is sent (`paths.fields`). This gives:
- no per-leg curves, nothing to look up curves by, no spikes when a field is rebuilt;
- nothing for a blast to fill in before it can answer;
- a walk as cheap as today's `along`, and close to O(1) if each slot keeps its last segment.

Per-wave lane time tables sit on top. On the look, branches merging into a trunk would read like a drainage basin; that is for the art critic.

### What I'd need to see
- The stress scene above, before and after, three runs each: `frame_ms.max`/p95, `main_ms`, the drones part, `step_max_ms`.
- The blast-scan time at 10k, 100k and 300k slots, with 1 and 10 blasts.
- The time per slot measured, not targeted.

### Confidence
Medium. It rests on reading the code. Every microsecond figure above is my estimate, because nothing with slots on has been measured.

Files: C:\users\tron\Downloads\DFT\src\units\sapper.rs, C:\users\tron\Downloads\DFT\src\units\slots.rs, C:\users\tron\Downloads\DFT\game\src\drones.rs, C:\users\tron\Downloads\DFT\src\swarm.rs, C:\users\tron\Downloads\DFT\src\flow.rs, C:\users\tron\Downloads\DFT\tools\perf\stress.py
