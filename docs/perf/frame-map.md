# One frame's work (map, 10 Dec 2026)

Written at the start of the performance sub-milestone (Benjamin, 10 Dec:
"take until 9am tomorrow to work on performance") from a read of the code,
to know where time can go. Facts only; file:line as of commit 5e67962.

## Threads and scheduling
- Simulation thread (game/src/sim.rs:560-582, `run` at :589), above-normal priority. Each pass takes the `Sim` mutex and steps until it reaches the target time or has held the lock `BATCH` = 4 ms (:22, loop :794). One step is 0.1 game s (data/economy.toml `tick_s`). The target runs at most 0.25 s x speed ahead (:785); `SLOW` (slow motion in big blasts) scales the speed (:784). Publishes every `PUBLISH` = 15 ms (:24, :840-1240), then `unlock_fair`; yields up to 6 ms while tile readers wait (:1256); sleeps 2 ms once caught up.
- `Sim::paced` (src/replay.rs:166): a recorded "is there still time this tick?"; used by blast work in src/units/sapper.rs (:5359, :5491, :5533, :6014, :6397) with budgets `PrimeTime` 30 ms and `FrontTime` 25 ms a tick (sim.rs:680, :684).
- Rayon pools: (1) global "sim-N", 2/3 of the cores (src/lib.rs:50; main.rs:517): any `par_iter` not inside an `install`, including plume.rs's own (:364-1636); (2) "simulation helper", 2..8 threads, above normal, around `run` (sim.rs:574); (3) `draw_pool` "drawing helper", cores-2 clamped 2..8, highest priority (sim.rs:552): look.rs, fluid.rs, flow.rs, air.rs, runs.rs, live.rs, cine.rs. (4) `job_pool` "background helper", cores-2 clamped 2..6, normal priority (sim.rs, added 10 Dec): plume steps, sky light and painting (plume.rs `feed_on`), the air dust's painting (flow.rs). `on_draw_pool` runs work in place when already on any pool's thread, else on draw_pool, so a background job's parallel loops stay on the job pool.
- Bevy task pools (main.rs:588-597): cores-2 (at least 4); async compute 25% (at most 3: tile builds, tiles.rs:1149); compute the rest at highest priority.
- Main thread at highest priority (main.rs:515); finder (finder.rs:82); sampler (sampler.rs:150, `DFT_SAMPLE`).

## The frame's systems
- PreUpdate: view `track_window`/`controls`; drones `advance_clock`; camera; swarmview `ease`; bench.
- Update: tiles `take_changes -> request -> collect -> place -> sway::draw` (tiles.rs:419); live `take -> paint -> show` (live.rs:119); lava; fog `toggle -> chart -> draw`; `runs::draw` then `air::draw`; `drones::draw` (drones.rs:481-2037: drones, haulers, units, booms, and every blast effect: `cine::draw`, fissure, antimatter, `look::cloud`, `flow::surge` (steps at most 1/30 s), kinetic, ion, dustplume, `plume::draw` (1/20 s steps, half as often off screen, plume.rs:920)); swarmview, storage, stars, finder, saves, watch, blast, dev, tune.
- PostUpdate: `fx::draw` (particles, light map, fx.rs:338), `flash_and_shake`, `rects::send`.
- egui panels; Last: log `sample`.

## How vertices reach the GPU
- `Pos`/`Col` (paint.rs:9). Drones and booms meshes (drones.rs:219): attributes taken out and reinserted every frame (whole mesh re-uploaded, no dirty tracking); fx.rs and swarmview the same.
- rects.rs: thread-local `put`/`put_all` queues (16 B a rect, 5 layers); `send` (:190) replaces the whole shader buffer each frame when there are any.
- look.rs: `paint_rows` (:182) builds row runs on draw_pool into rects; `paint_runs` (:250) keeps runs between fluid steps; `put_runs_cached` (:300) re-sends cached records unless the view or version changed.
- air.rs 32 B squares, rebuilt only when the chunk list changes; runs.rs squares built once a column; tiles one image each; live.rs 512^2 pages; fog image rewritten every frame (fog.rs:578).

## Profiling already there
- `parts_ms`/`parts_max_ms` (log.rs:32-43): 0 tile changes, 1 requests, 2 results, 3 placing, 4 drones (all blast and fluid painting: drones.rs:2036 + air.rs:238 + runs.rs:177), 5 dev panel, 6 fog, 7 lights and effects (fx::draw), 8 plant sway, 9 lava, 10 swarm view. Average a frame over the second, and the worst frame.
- Sample line (log.rs:428-496): fps, frame_ms, main_ms (First->Last wall time), tiles, sim (achieved, cost, prof_ms, step_max_ms, step_max_split), sim_thread, process (mem, cpu), focused; a "slow frame" event over 50 ms.
- Flags: DFT_PLUMEPROF (plume stages), DFT_SLOW, DFT_PROF2, DFT_BLAST_LOG, DFT_FLOWT, DFT_SIZES, DFT_SAMPLE.
- Benches: bench.rs camera scripts; bench-units.bat -> perf/history.csv; tools/perf/fluid_bench.py -> perf/fluid.csv; tools/bench-night/*; tools/prof (sim stack sampler); tools/perf/stress.py -> perf/stress.csv (new).

## The simulation's step (swarm.rs:4323)
- prof[0] drone events; prof[1] sandbox step and consequences (`apply_sandbox`, `pour_lift_run`, `throw_ejecta`, `blast_tick` at sapper.rs:3721: scars, `heights_near`, chain blasts, fissures, primes, `blasts_advance` (:5975, paced), ejecta, talus, `settle` (:4120), `pour.step`/`land_unseen`); prof[2] `body_tick`; prof[3] per-second work.
- Changes to the game: `world.track` (world.rs:412) records 64-cell blocks, rects, moves (cap 400k). Each publish: a pending set of 64-cell leaves, at most `MIRROR_PER_BATCH` = 384 snapshotted, nearest the view first (sim.rs:997-1007), diffed per 8x8 square, written under the mirror's lock; out to tile rebuilds (at most 48 in flight), fine changes, live repaint (`out.live` capped 64; live.rs paints at most 6 ms a frame).

## Known notes before the push
- Drones zoomed out ~8 ms a frame at 500k (HANDOFF.md:152).
- 10 Gt+ settling cell by cell; "settling in blocks" planned (HANDOFF.md:1904; ROADMAP.md:51).
- Plume per-block work on the CPU (paint ~5 ms, put ~3.5 ms, knots ~2.7 ms; HANDOFF.md:3403-3416): moving it to a shader named as next.
- 10 kt fluid smoke 21-25 ms a frame against 11 ms painted (HANDOFF.md:3458).
