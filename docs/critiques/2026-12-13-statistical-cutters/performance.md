## Performance critic: cutters as a statistical flock with staged actors (design proposal)

**Verdict:** pass with changes. Going from cost per cutter to cost per flock is the right direction for the coverage goal, but the proposal doesn't measure what it would save. It aims at a cost that isn't behind today's misses. And its plan for blasts (turning cutters into real entities) would put a stall into the very step that must stay short.

**Grade:** invented device, so I lead on frame budget, sim pacing and replay. The look of the actors goes to art and cinematic, and the books balancing goes to accuracy.

### Findings
1. [major] **It aims at the wrong bottleneck for today's misses.** The cutters themselves are cheap. On screen they cost 1.1-2.7 ms a frame. In the sim, drone events plus work searches cost 20-35 ms a game second, and the sim keeps 10x in every phase but one (out/units/plan-on.sum, cover-now2.txt). The real misses lie elsewhere:
   - **Far zoom and grow:** about 45-53 fps because "swarm view" takes 11.5-12.4 ms a frame and "live ground" 11.2 ms (cover-now2.txt, far phase; plan-on.sum, grown phase). Swarm view is the mother-swarm band, rebuilt by trig on the main thread every frame (game/src/swarmview.rs:262-330). It has nothing to do with cutters. Drones cost 0.15 ms there.
   - **Mid zoom:** the sim gets 3.3x. Of 800 ms a game second, the per-second work called "packet" takes 437, sand and heat 248, and drone events 21.

   The proposal says the far zoom wastes cycles on cutters. The numbers don't back that. Built in full, it would leave all three misses as they are.
2. [major] **The biggest number is mislabelled, and it may be the far model itself.** `PROF_NAMES[6]` "per-second: packet" times everything from t4 to t5 (src/swarm.rs:4456-4519): packet_work, **far_work**, tunnelers, specialists, life, fauna, haulers, site safety, waiting heat, flows and allocate. The proposal also misquotes its own evidence ("falls to 4-6x on sand and heat"): in plan-on the main cost at mid is this lump. The 437 ms could be far.rs folding and unfolding sectors when the camera moves to mid. That is the model layer 1 wants to generalise. prof3 already splits it, but nothing logs it. Find out before building on far.rs.
3. [major] **The cost still grows with cutters, only by a smaller factor.** The flock still "cuts real cells, one at a time … exactly as `cut_at` does", with the same work search. On a covered planet, cells cut per second grow with the number of working cutters, so the claim "scale with flocks and cells cut, not cutters" doesn't follow. The saving is only the work done per trip rather than per cell. Today each event costs about 3.3 µs (19.4 ms / 5,867 events, pan phase) and each search 5-7 µs. Nobody has measured how much of that is cut_at, the ledger, the world store and the sand it wakes, which all stay. The saving could be anywhere from most of the drone-events cost down to a few ms a game second.
4. [major] **Promoting cutters on a blast is a step spike.** A 10 Mt front covers whole flocks in one tick. Creating N `Drone`s at once, applying today's rules and folding them back afterwards is O(N) work in one step: exactly what `sim.step_max_ms` and the event order forbid. far.rs already needed UNFOLD_PER_S = 20,000 (src/units/far.rs:62) for this reason. Settle kills and burns from the counts (covered share times count, seeded by hash) and stage the thrown ones as actors on screen. Make nothing real except what something later reads back (a cutter left lying in loose rubble, say). The sapper ruling already says far is pure math. Test with 10 blasts at once on a busy face, and report step_max_ms and how far game_s lags.
5. [major] **The existing far budget follows the machine's clock outside `Sim::paced`.** `far.budget` shrinks or grows on `cost_ms` from `clock()` (src/units/far.rs:289-303, src/swarm.rs:4548), and that decides which flocks fold. As far as I can see this is a replay hole today. The proposal should either remove it, which one model at two grains would do, or fix any cap on promoted cutters at a constant. Results change in either case, so re-bless on purpose and say so.
6. [minor] **Choreography can go O(n²).** "The nearest idle actor that can reach it in time", searched for every scheduled cell, is actors × cells per frame at a busy face. Keep a free list of idle actors per flock, sorted by reach.
7. [minor] **Gains not counted:** memory (the 17k-143k dead drones kept, and PathIndex's plan slot of about 90 B per drone ever flown) and removing the leg traffic between threads. Memory is the one limit he accepts, so measure it.

### Challenge
Measure the ceiling before building anything. unitbench and unitlab can already fix `far.budget` (src/bin/unitbench.rs:176). Run the same 1.5M swarm on the same camera plan at budgets of 0, 100k and 400k. The difference in sim ms per game second, divided by the number of cutters flown, is the most the per-cutter layer could ever save. It takes an afternoon and gives a number for the proposal's empty "What it should save". If the ceiling turns out small next to swarm view, sand and heat, and the per-second lump, do those first. Then build the flock model with promotion only as far as finding 4 allows.

### What I'd need to see
- The budget sweep above, three runs each: ms per game second, step_max_ms and how far game_s lags.
- The mid-zoom "packet" lump split by prof3, with far_work on its own.
- A profile splitting each drone event into cut_at and booking against everything else.
- After building: 10 simultaneous 10 Mt blasts on a busy face, real time (frame max, p95, step_max), and a replay of a recording made after the change.

### Confidence
Medium. It rests on plan-on.sum and cover-now2.txt (one run each, so differences under about 3 ms may be noise) and on reading swarm.rs, far.rs and swarmview.rs. Nothing is built, so every saving here is a ceiling, not a measurement.
