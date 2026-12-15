## Performance critic: the Accumulator and the energy storage ships

**Verdict:** pass with changes. Nothing in the plan breaks the frame budget by its nature. But it leaves open the four things that would: how the ground under the feet is sampled, smoke that never stops, how the 70 m machine is drawn, and how the streams scale.

**Grade:** invented device. Science leads on the chemistry and the ground, spectacle on the device, and art on the look. I lead on frame time, the order of events and measurement. Where a saving changes the look, I say what changes and leave the call to art and cinematic.

### Findings
1. [major] **Sampling the ground under the feet can take a whole step.** "Rides the real ground at its four feet" doesn't say how.
   - **Simulation side.** `ground_radius` marches down one cell at a time from `max_radius+1` with no limit (src/swarm.rs:1837-1843). The code's own note on `ground_at` says "a crater's ground took 90 ms" (src/units/platform.rs:443-447). Four feet at 10 ticks a second through that path would push `step_max_ms` well past the 16.7 ms frame and hold back the blast work that runs in the same tick.
   - **Game side.** The walkers' rig samples every planted foot and the body every frame (game/src/rig.rs:244, :253). Each sample marches down from +40 m (game/src/units.rs:983-990). The mirror returns None for cells still as generated (game/src/sim.rs:512-519), so every untouched air cell on the way down is worked out by the generator, on the main thread.
   - **Fix.** The simulation keeps one position along the surface and samples with `ground_from(.., near)` (platform.rs:450), starting from its last height. It samples only after moving 1 m or more, or when the world reports a change under its footprint. The game starts each foot's march just above that foot's last height and keeps the result until the foot lifts.
2. [major] **A furnace that always burns keeps smoke alive for the whole game.**
   - Pouring it with `pour_hot` claims 700 m of room (game/src/smoke/pour.rs:11). That keeps a 512² grid stepping on the graphics card, up to 3 steps a frame, for the whole game.
   - Next to cutters' wisp claims it merges with them (`fine &= fb`, smoke/mod.rs:332) and pulls their 0.5 m cells to 2 m or coarser. That is a change to the look, for art to judge.
   - The furnace's sources outrank the wisps under the cap of 128 sources a grid (mod.rs:1352-1354), so wisps get dropped.
   - It holds one of the 6 grids (mod.rs:360) for good, so a salvo merges onto coarser grids sooner.
   - What it costs the card isn't measured: `gpu_ms` reads 0 in all 20 logs of 15 Dec that I checked. `render_ms` medians were 1.4-2.4 ms with no grid against 1.7-2.4 ms with one, but those come from different scenes and could be noise.
   - **Fix.** Pour only while its room is in view, as the cutters' wisps do (game/src/drones.rs:1928-1931). Resume it already aged on coming into view (drones.rs:1939-1958), so zooming in never shows it starting up (taste, 14 and 15 Dec). Use small, fine wisp-sized sources (±24 m claims), not `pour_hot`'s.
3. [major] **How the 70 m machine is drawn.**
   - Baking it as haulers are baked means 112 pictures a design (7 yaws by 16 turn steps, game/src/machines.rs:1513, :1541; "about 10 ms" for a hauler, :1811). That grows with cell count and is multiplied by 5 device tiers.
   - Sixteen steps also snap the body 22.5° at a time, about 13 m at its ends, and can't tilt it to the slope between its feet. That one is art's call.
   - Drawing it each frame at its true angle (`Raster::new` takes any angle, :468) is one machine. My estimate is about 2,000-2,500 blocks (shell π/4×70×25 ≈ 1,370, plus legs and devices), or 0.4 MB added to the drones' mesh, which is re-uploaded whole every frame (docs/perf/frame-map.md:21). The 18:11 log sample has 2,120 quads in its whole frame, so the Accumulator alone would double that.
   - **Fix.**
     - Cache the turned shell cells, and turn them again only when the angle moves about 0.8° or the zoom's grid changes. Draw the legs and devices fresh each frame.
     - Below 8 px wide, draw one marker square, as the haulers do (drones.rs:1810).
     - Bake on its own thread. The blocking `haulers_t` path builds on the main thread the first time it is asked (machines.rs:1768, drones.rs:1743), so a tier upgrade would cost a frame as long as the bake.
     - Don't copy `draw_hauler`'s per-frame HashSets (machines.rs:1947, :1973).
4. [major] **Couriers and cells grow with yield and game speed.** The plan gives no burn rate, cell size or courier load.
   - At processing's 12 E/t (data/economy.toml:17), 1,000 E/s would burn about 83 t/s.
   - **Simulation.** Keep fuel and cells in flight as bounded batches (an amount and a due tick, as the foresters' bags do, src/units/forester.rs:544), so the queue's length doesn't grow with the rate.
   - **Game.** Draw the streams without stored state, from (index, game time), as the refit couriers are (drones.rs:1867-1896). Cap the count so it doesn't grow with the rate: at 300x (game/src/sim.rs:14), a stream timed in game seconds would be 300 times as thick.
   - **Side effect.** Fuel taken from the stockpile counts as stock spent. game/src/storage.rs:546-566 then sends up to 24 couriers a frame (one per 20 t, 600 at most), flying to random places in the swarm. That is a second stream for the same mass, going to the wrong place.
5. [minor] **Energy ship fill.**
   - Mass storage repaints and re-uploads a ship's whole picture whenever its fill moves 1% (storage.rs:578-588). Energy swings fast, and if every ship shows the same shared fill, every ship re-uploads at once.
   - Fill them one at a time, or crop the lamp layer with `Sprite::rect` so nothing is uploaded.
   - Storage ships are built and moved on real time (storage.rs:412, :794). The energy ships' number is the reserve's cap, so it must come from the simulation.
6. [minor] **Replay.**
   - New goals must come from the simulation's seeded hash of tick and id, in game time, the same whether seen or not (taste, 14 Dec).
   - Score fuels once a second, not every tick.
   - Dropping the energy from processing and the mother swarm's trickle changes results. Re-bless replays and the reference on purpose.

### Challenge
Let the simulation take **strides, not slides**. At 0.3 m/s the walker creeps 3 cm a tick, and the rig has to guess its gait from that creep (rig.rs:214-218). Instead, the simulation could move it one stride at a time, about 3 m every few seconds, sampling the ground once at each foot's landing. That is about 1-2 samples a second instead of 40 or more. Each footfall becomes a simulation event, so the dust and the step happen in order and match what is drawn, and the walk is the same seen or unseen. It costs nothing between strides. It would show if the body visibly jerked forward at each stride. Film it at 0.1 m/px to check.

### What I'd need to see
- **Stress scenes.** Real-speed `stress.py` runs of idle, 1 kt, salvo 8×1 kt and 1 Mt, each with the Accumulator in view, out of view and absent. Report `frame_ms` max/p95, `main_ms`, `parts_max_ms[4]`, `step_max_ms`, `smoke.grids` and `render_ms`, three runs each.
- **Graphics card.** A timer on the card for one smoke grid.
- **Drawing.** Its draw time at 0.1, 0.5, 1.5 and 4 m/px.
- **Bake and rig.** The bake time for each design, and the rig's generator calls per frame.
- **Speed and replay.** A 300x run (courier counts, `behind_s`), and a replay that matches.

### Confidence
Medium. It rests on reading the code and the 15 Dec logs. Nothing has been built or measured yet, the graphics card's cost is unknown, and the block counts are my estimates.
