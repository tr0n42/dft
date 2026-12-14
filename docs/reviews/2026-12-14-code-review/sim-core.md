# Code review, 14 Dec 2026: the simulation crate's core hot paths

One of five independent reviewers' reports (swarm.rs, world.rs, sandbox.rs,
bodies.rs, flow.rs, eikonal.rs, flock_flow.rs, noise.rs, tune.rs,
units/{slots,far,cutter,hauler,fleet}.rs), shortened a little in wording,
every finding and line kept. Read-only: nothing was built or run by the
reviewer; every size is an estimate from reading the code unless quoted
from HANDOFF.md or a code comment. Line numbers are as of commit ba5fa57
plus the levers' edits. What was done about each is in `response.md`.

Facts used for sizing: tick_s 0.1 (10 steps a game second), search_m 160,
chain_m 24, 6 upgrades, MAX_FLOCKS 3000. HANDOFF measures the sim at 44-148
ms a game second at 50,000 cutters, longest steps 287-429 ms. slots.rs:509
records "tens of thousands" of work searches costing 467 ms, so one
full-reach search is roughly 10-45 microseconds.

## Findings, strongest first

### 1. `crush_slots` walks every trip of every flock on each tick that rock falls fast
- Where: `src/units/slots.rs:1175-1187`, called from `src/swarm.rs:2458-2461`.
- Now: `for (h, f) in self.slot_flocks.iter().enumerate() { for (&i, trip) in &f.trips { if let Some(s) = trip.stops.iter().find(...)`; also builds a std (SipHash) `HashSet` of 4 x the crushing cells per call. The flown-cutter path beside it (swarm.rs:2462-2476) uses the `working` cell index and costs O(crushing cells).
- Size: O(all slots out on trips) per tick. About 2-4 ms a call at 50,000, 6-12 ms at 150,000, on every tick where a loose body passes `crushes()` (bodies.rs:129): common on bodies with real gravity. Worst case 20-40 ms a game second at 50,000.
- Change: a `CellMap` from cell to (flock, slot) for stops in progress, filled when a stop is pushed, cleared at its done event, on loss and on fold; look up only the 4 neighbours of each crushing cell. Stopgap: skip flocks whose hub is more than about 450 m from every crushing cell, using `hub_grid`.
- Risk: none if the index is exact (same slots, same order after a sort by (h, i)). Do not prefilter on `reserved`: grab stops are not reserved, and `apply_sandbox` drops reservations.
- Measure: `prof2[3]` and `prof[2]` in stress.rs `SLOTS=1 FREE=50000` on dev-planet-earth-g; a counter of calls per game second.

### 2. The far field's budget is driven by the wall clock outside `Sim::paced`
- Where: `src/swarm.rs:4755` (`self.far.busy_s += clock() - t0`), `src/units/far.rs:290-305`.
- Now: `cost_ms` is a running average of real ms per game second; every 5 s the budget is scaled 0.85 or 1.05 from it; the budget decides which sectors fold and unfold (far.rs:351-407) and how many cutters are spawned (swarm.rs:3862, far.rs:990, 1052-1057). `far.fixed` is set only in unitbench, unitlab and tests/far.rs.
- Why: sim state decided by machine speed. A recording with a camera view and a sim over 60 ms a game second can fold at a different tick on replay and part.
- Change: ask both threshold questions through `self.paced(|| ...)` each 5 s, or record budget changes as an `Input`.
- Risk: the pace log gains entries, so older recordings no longer line up. Saves unaffected.
- Confirm: replay a 3+ minute recording with blasts at `DFT_RECORD_PARTS=1` with a busy loop running during the replay. (The physics reviewer found the same, independently.)

### 3. Each slot in a sortie wave runs its own full work search, all flocks in the same tick
- Where: `src/units/slots.rs:497-530` calling `slot_plan` (:633-689), then `pick_target` and `weigh` (`src/units/cutter.rs:1385-1516`).
- Now: up to `WAVE_MOST.max(n/3)` slots per flock each call `pick_dock`, `field_for` and a whole ring scan from the same point with the same reach and field. Slots have no equivalent of the flown cutters' parallel `prefetch_searches` (cutter.rs:905-946). All flocks due run in the one tick where `tick % 10 == 0`.
- Size: about 800 trips a second at 50,000 at 10-45 microseconds each: 10-35 ms a game second, landing as one long step each second; three times that at 150,000.
- Change: one `weigh` per flock per wave with a larger candidate cap; hand cells out best first with the existing `pick_from` rule (cutter.rs:952-968), searching afresh only when the list runs out; run the per-flock `weigh` calls side by side with rayon (read-only, ordered collect); hoist `pick_dock` and `field_for` out of the per-slot loop; spread flocks over the 10 ticks of the second (flock h on tick `h % 10`).
- Risk: the same on any thread count, but not bit-identical to today, so hashes change and old recordings stop matching.
- Measure: `unit_prof[U_CUTTER]`, `counts[1]`, `counts[3]`, longest step in swarmbench.py, eaten share (must not drop).

### 4. A whole-world state hash every game second while recording, outside every prof counter
- Where: `src/replay.rs:288-293` (`HASH_EVERY = 10`), `src/world.rs:1933-1978`. Recording is on for every game run.
- Size: O(all stored nodes): about 2 microseconds a dense leaf plus 0.5 a node; 10,000 dense leaves is about 25-40 ms a game second, ten times that per real second at 10x. Not in the sim's profile; stress.rs does not record.
- Change: a cached hash per leaf, cleared where `mark()` already fires, nodes combined by an order-free sum of hash(key, node hash). Stopgap: `HASH_EVERY = 100`. If rewritten, also fix the packing at world.rs:1948-1953 (`(*b as u64) << (8 * i)` packs 8 u16 `MatId`s at 8-bit steps: ids of 256 and up overlap).
- Risk: hash values change, old recordings stop matching.
- Measure: time `record_tick`; `DFT_NO_RECORD=1` against default in swarmbench.py. (The physics reviewer found the same.)

### 5. Slot trip views grow without bound in headless runs, with two trip clones per cut
- Where: `src/units/slots.rs:729-735, 738-756, 1321, 1327-1343`.
- Now: `slot_views.push` has no cap and no opt-in; only game/src/sim.rs drains it, so stress.rs, tests/replay.rs and every test with slots never do (`slot_moves` is capped at 100,000 for this very reason, slots.rs:1309). `slot_next` clones the trip for three numbers and again for the view; `slot_view` re-sends all stops each time. `take_slot_clouds` copies every flock's idle and waiting ids whenever anything changed, at each publish.
- Size: 4,000-5,000 views a game second at 50,000: 0.5-1 MB a game second leaked headless (hundreds of MB over a 440 s stress run, possibly skewing slots-against-flown comparisons), plus 3 heap allocations per cut event.
- Change: views opt-in like `leg_track`, or capped; build the view from a borrow; send only the new stop or the home leg; a cloud-dirty flag per flock.
- Risk: none to the sim (screen data only).

### 6. Flocks are never retired, and each new cutter costs O(all hubs)
- Where: `src/swarm.rs:2929-2940` (`new_flock` only pushes). Per spawn: cutter.rs:82 (`individuals()`), slots.rs:239-241 (`slot_count()` sums every flock), slots.rs:253-256 (`min_by_key` over every hub), far.rs:448-450 and 990 (`near_count()`).
- Now: dead flocks stay in `hubs` and about 15 parallel vectors; roughly 20 per-second loops run over all hubs.
- Size: a long idle game could reach 100,000+ entries in hours; a burst of 5,000 spawns x 3,000 hubs is tens of ms in one step.
- Change: a sorted `live_flocks` list; `slot_total` as a running count; pick the spawn flock once per batch.
- Risk: none to results for the live list and the counter.

### 7. The sector-unfold step (HANDOFF: 287-429 ms, "open") has three avoidable parts
- Where: `src/units/far.rs:545-649`.
- Now: `self.place_docks()` (far.rs:645) runs once per unfolded sector, each call deep-cloning every flock's docks (fleet.rs:199) and re-placing every live flock; `new_flock` then `survey_arc` leaves the hub grid stale, so each new face makes `work_near` take its all-hubs fallback (swarm.rs:3810-3813); `std::env::var("DFT_DEBUG_FAR")` is read per sector.
- Change: `place_docks` once after the unfold loop; add the new hub to `hub_grid` inside `new_flock`; read env flags once.
- Risk: docks placed once instead of N times should end the same but treat it as a hash change.
- Measure: timers round survey_arc, place_docks and spawn inside `far_unfold` under DFT_SLOW; swarmbench.py longest step.

### 8. `reindex()` rebuilds the whole hauler index on every hauler release and send
- Where: `src/units/fleet.rs:314-316, 488-491`; rebuild at `src/swarm.rs:2888-2900`.
- Change: set the flag only where indices really change; in `send_to_dock`, move the one index between the two site lists, kept ascending.
- Size: 1-4 ms a game second at 3,000 flocks, more in a mass fold.

### 9. Every flock's flow field is re-swept every 15 s whether or not its ground changed
- Where: `src/swarm.rs:3328-3347`, sweep at 3390-3470, `src/flow.rs:72-150`.
- Now: a 177 x 177 field per sweep; `ground_at` does `y.atan2(x)` per cell outside dense leaves; the bucket queue is taken and dropped at each distance step (about a thousand small allocations a sweep).
- Size: flocks / 15 sweeps a game second: 200 a second at the cap, 100-200 ms of CPU a game second across the pool.
- Change: sweep when dirty (count cells opened or filled within reach of each flock), with a long fallback period; reuse the bucket Vecs.
- Risk: fields refresh at different times, so hashes change.

### 10. `weigh` inner loop: two hash lookups per candidate, and smaller repeats
- Where: `src/units/cutter.rs:1402-1403, 1424-1428, 1447-1449, 1471-1478`.
- Change: kg left and the reservation count in the bucket entry; a per-material dig-time table rebuilt when levers or upgrades change; walk only the ring's edge; borrow the field instead of cloning the `Arc`.
- Risk: `reserved` is written in many places, so a missed update is a real bug risk. Do after finding 3 and only if the profile still shows it.

### 11. Sandbox and thrown ground: per-cell allocations and a full sort each tick
- Where: `src/sandbox.rs:1354, 1172, 1403-1407`; `src/bodies.rs:1404, 1461`.
- Now: `self.by_mat[m as usize].clone()` per awake reacting cell per tick; `cells.sort_unstable_by_key(|&((x, y), _)| (x * x + y * y, x, y))` over all awake cells each tick; `clock()` twice per out-of-sight fluid cell; `step_drops` clones each drop and calls `ceiling()` (an atan2) twice per drop per tick.
- Size: with 150,000-210,000 awake cells (HANDOFF.md:1126) the sort is about 10 ms a tick and the clones 10 ms or more; drops at the cap about 5 ms a tick.
- Change: index `by_mat` in place; store a packed key with each cell and use rayon's `par_sort_unstable_by_key`; time the far block once; borrow the drop.
- Risk: none to results for these four. (Overlaps the physics reviewer's finding 2.)

### 12. Far field per second: repeated trig, and an atan2 on every untouched read once anything is cut
- Where: `src/units/far.rs:230-274` (per open sector at :336), 784-788; `src/world.rs:255-293`; `src/swarm.rs:249-279`.
- Now: `far_must_near(k)` recomputes the camera's angle wedge (5 atan2) for every sector; `far_plan` recomputes cos/sin for the same 16 columns in each of 12 looks; `far_work` allocates about seven per-sector Vecs a second; `FarCut::state` does `fy.atan2(fx)` for every untouched cell read above the lowest cut level; `CellBits::retain_in` iterates every tile though its comment says otherwise, and `far_forget` calls it twice per bite, up to 400 bites a second.
- Size: an Earth-size body has about 39,000 sectors: about 6 ms a game second for the wedge alone.
- Change: the wedge once per `far_work`; precompute each sector's 16 unit vectors; in `retain_in`, look up the box's tiles directly when the box covers fewer tiles than the map holds.
- Risk: none to results if the hoisted values come from the same expressions.

### 13. Director loops that are quadratic at the flock cap
- Where: `src/swarm.rs:3065-3070` (merge), 3111 (split), 3130-3152 (help), 3702-3720 (`open_flocks`); `src/units/cutter.rs:1058-1075` (`sort_adrift`).
- Size: at 3,000 live flocks about 9 M distance tests every 5 s (10-25 ms in one step). Small at today's 150 or so flocks.
- Change: use `hub_grid` for nearest-flock lookups; keep a set of buckets with 4+ faces.
- Risk: ties must resolve as now (lowest index).

### 14. Id and counter hazards
- `compact_drones` leaves `grabs` unmapped (`src/swarm.rs:4498-4536`): it renumbers drones and remaps `events`, `parked`, `site_wait`, `working`, but not `grabs: HashMap<u32, u64>` (swarm.rs:1235). After a compaction `self.grabs.remove(&id)` (cutter.rs:576) misses, or takes another drone's body. Flown-cutter path only.
- `slot_uid` wraps (`src/units/slots.rs:227-231, 45-48`): a u32 that only counts up; every far unfold takes one per slot, up to 20,000 a second, and `slot_id` keeps 31 bits. Tens of hours of game time with much folding gives two slots one screen id; at the full wrap `trips.insert` overwrites a live trip.
- Mixed `-= 1` and `saturating_sub` on u32 counts (`hub_load`, `SlotFlock::n`; swarm.rs:3569 against slots.rs:211): in release a miscount wraps to 4 billion silently.
- Zero speed: `slot_plan` (slots.rs:674-681) divides by `cutter_speed()` with no floor.

### 15. Antiquated and duplicated code
- Flown and slot cutters carry parallel copies of the same rules: `slot_cut` (slots.rs:911-968) against `cut_at_inner` (cutter.rs:724); `slot_deliver` (slots.rs:1279-1305) against `unload_into` (hauler.rs:107-136), the same body line for line; the grab booking (slots.rs:771-797 against cutter.rs:1114); the heat model (slots.rs:808-834 against cutter.rs:208-220); wreck and crush.
- Flags and paths always one value: `LEGACY_UNITS = false` (swarm.rs:445, 4449-4455); `POUR_ON = true` (sapper.rs:263); `SlotFlock::next` (slots.rs:132-134, kept only for the save layout); the packet path (`individual_cap = 100000000`, so `packet` stays 0 with the economy on).
- Three hand-rolled Taylor-series trig helpers (`turn` and `cos_sin_deg` at swarm.rs:1324-1350, `noise::cos_sin`), written so results match "on every machine", beside free use of library `cos`, `sin`, `atan2`, `exp`, `hypot`. Recordings are therefore only same-machine exact. Either route all sim trig through the `libm` crate or drop the hand-rolled ones.
- Profiling by numbered arrays (`prof`, `prof2` .. `prof5`) with about 40 `clock()` calls a step.
- `CellHasher` has no `write_usize` or `write_u32` (swarm.rs:86-101), so `(usize, usize)` and `u32` keys fall back to the byte-at-a-time loop.

## Checked and found fine
- Rayon: all uses only read the world and collect in order; results don't depend on thread count.
- Std random-state maps and sets (`grabs`, `claimed`, `by_from`, `lgrid`, `serving`, `called`, `moved`, the place_docks grid): looked up or retained only, never iterated into results. Fast-hash maps that are iterated are sorted or order-free.
- Clock: apart from finding 2, every `clock()`/`Instant` use feeds only prof counters or DFT_SLOW prints.
- `self.up("name")`: under 1 ms a game second at 50,000. `Tune::get`: negligible. `heat_drone`'s harvester clone: a plain copy.
- `CellBits`, `CellQueue`, `MinCells`, the `EventQueue` wheel: sound. Slot event heap: stale entries skipped safely.
- World edits already walk ancestors once per leaf. Bodies: caps hold; rapier built with enhanced-determinism.
- flow.rs and eikonal.rs: good designs; only the allocation churn in finding 9.
- NaN and division: divisors floored; `Sim::ticks` maps NaN to 1; `sector_of` safe for (0, 0).
- Not reviewed here: units/sapper.rs, fissure, kinetic, ion, pour.rs, flora, life.
