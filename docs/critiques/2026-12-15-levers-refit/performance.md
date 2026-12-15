## Performance critic: machine levers, the hauler's unit sheet, refits in place by couriers

**Verdict:** pass with changes. The levers themselves cost almost nothing to run. Three things don't hold up as written: how new designs get cooked, how fast a refit reaches the whole fleet, and what happens to replays.

**Grade:** invented device. I lead on the frame budget, on events keeping their order, and on replay safety. How refits look is for art and cinematic to judge, and whether the multipliers make sense is for accuracy.

### Findings
1. [major] **A new tier combination stalls a frame.** The proposal says designs are "cooked on a worker thread". The code does something else. `machines::haulers` (game/src/machines.rs:1613-1635) is called from the hauler drawing (game/src/drones.rs:1734). When the design isn't cached yet, it starts one OS thread per variant (12: data/machines.toml:40) inside `thread::scope` and waits for all of them before drawing goes on. With the tiers added to the cache key, every new combination would stall the frame. Those 12 threads would also compete with the simulation thread and the draw pool (docs/perf/frame-map.md:8-11), so `step_max_ms` could jump in the same frame. The "about 20 ms for twelve" figure has not been measured for the largest hold: the bake test only goes up to 80 cells (machines.rs:1957), while cargo tier 4 is 5,000 t × 1.5^4 / 150 t = 169 cells. What it should be: cook on `job_pool`, one design at a time, starting when the upgrade is bought. A refit lasts at least 20 s, so there is plenty of lead time. Draw the old design until the new one is ready, and free a design only when no hauler uses it.
2. [major] **The refit queue's limit isn't tied to any cost, and at scale it never finishes.** In the simulation a refit costs a few field writes. On screen it costs 8 small sprites. Yet `at_once = 4` holds back the whole fleet. Today's logs reach 293-509 haulers (logs/game-2026-12-15_05-49-30.jsonl: 509). Couriers travel at about 24 m/s (`GHOST_MPS`, drones.rs:368) and the trip down is at least 340 m (economy.toml:78, 82), so one refit takes about 35-50 s. That gives 5-7 refits a minute: 43-60 min for 300 haulers and 73-100 min for 509. A hauler lives 60 min (`life_s`, economy.toml:74). The proposal doesn't say what tier new haulers are built at. If they come out at the old tiers, a fleet of 509 never fully gets the upgrade. What it should be: new haulers are built at the current tiers, and `at_once` grows with the fleet so a rollout ends within a set fraction of `life_s` (for example fleet/20). Any cap on drawing belongs only on the couriers in view.
3. [major] **This moves upgrades into the simulation's state, and replay safety isn't covered.**
   - The pipeline draft keeps the simulation's effect immediate, with only the drawing waiting, and calls the look version "drawing state, kept out of the simulation's hash and replays" (docs/design/unit-pipeline.md:135-137). This proposal reverses that without saying so.
   - The "live" labels in data/levers.toml are wrong:
     - Cargo is read through `up("cargo pods")`, which has no `[[upgrade]]` entry (economy.toml:167-201), so it always equals the perk alone. It is also swarm-wide and shared with cutter holds (cutter.rs:153, slots.rs:377).
     - `hauler.speed` has no upgrade at all (hauler.rs:165-167).
     - Agility is marked `sim = "new"` yet `status = "live"` (levers.toml:63-64).
   - What it needs:
     - Say that any recording which buys a hauler upgrade will no longer replay, and re-bless on purpose.
     - Agility must add nothing at tier 0, or every trip time changes.
     - Compute `per_tier^n` with `noise::powi`, as `up()` does (swarm.rs:1758).
     - Time refits in simulation ticks. The courier ghosts the game draws run on their own durations (drones.rs:1704), so the simulation must publish the times and the game must draw to them.
     - Add tiers and the queue to `state_hash`, which mixes only `load` and `t1` per hauler (swarm.rs:4908-4911).
4. [major] **Order of events: a refit must never hold back a lift.** Section 3 doesn't say what happens when a hauler fills partway through its 20 s refit. If it waits, its cutters pile up (`wait_trigger = 6`, economy.toml:77), so the look is bought with lost throughput. Let it lift, and either cancel the refit or finish it in the air.
5. [minor] **Store each hauler's capacity and speed on the hauler.** Work them out once when the refit ends. The 10 places that now compute `capacity_kg * up_cached_cargo` would read that number instead (hauler.rs:88, 112, 253, 436; fleet.rs:87, 172, 194, 344; slots.rs:1566). Don't run `powi` on tiers in those loops.
6. [minor] **Drawing cost grows with the hold.** Each frame, every hauler builds a `filled` HashSet (machines.rs:1706, built even on the face-on path, which never reads it) and `ore_cells` (drones.rs:1800). Both grow with the hold, up to 5x at tier 4. Look up one design set per tier combination per frame, not per hauler: `haulers()` takes a mutex and runs `retain` on every call (machines.rs:1616-1619).
7. [minor] **Design memory isn't counted.** That's 112 pictures × 12 variants for each combination, out of up to 100 possible combinations (5×5×4).

### Challenge
**Budget the bake, not the refit.** The only real cost here is the design cook, and it is paid once per tier combination. Build everything an upgrade needs at the moment it is bought, in the background, a design a frame. Then let refits run as fast as the fleet's schedule allows, with nothing limiting them in the simulation. The draw cap stays only on couriers in view. Off-screen refits still happen at the same simulation times; only their drawing is skipped, so zooming in can't reveal a different state (taste, 14 Dec). This removes the frame stall, and the upgrade reaches the fleet in minutes rather than an hour or more.

### What I'd need to see
- Bake time and memory per design at holds of 34, 80 and 169 cells, on this PC with the simulation running.
- A real-speed `tools/perf/stress.py` run that buys hauler tiers partway through, before and after the change, at least 3 runs each: `frame_ms.max`/p95, `step_max_ms` and `parts_max_ms` for the haulers.
- The time for 95% of the fleet to be refitted, at 300 and at 500 haulers.
- A replay of a recording that buys hauler upgrades.

### Confidence
Medium-high on the code facts, which I read myself. Medium on the rollout times, which depend on courier speed and stay lengths I estimated. Nothing has been measured, because there is no code yet.
