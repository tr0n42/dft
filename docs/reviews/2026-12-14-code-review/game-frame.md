# Code review, 14 Dec 2026: the game client's CPU side per frame

One of five independent reviewers' reports. Nothing was built or run by the
reviewer. Timings come from the existing `logs/game-2026-12-14_*.jsonl`
(1280x720 window, Ultra 7 265K, RTX 3080); everything else is an estimate
from reading the code, and says so. Bevy claims were checked against
`bevy_render-0.20.1` / `bevy_mesh-0.20.1` in the cargo registry. What was
done about each finding is in `response.md`.

Two cautions on the numbers:
- The benches run at 1280x720, but the game opens maximized. Anything that scales with window pixels (the fog, tile count) is under-measured.
- In taped runs `main_ms` includes waiting for the simulation (`game/src/tape.rs`), so untaped runs were used for main-thread figures.

## Findings, strongest first

### 1. The screen's copy of the ground (`Mirror`) is one RwLock that everything queues on
- **Where:** `game/src/sim.rs:399-449` (`Mirror`), `:1131` and `:1189` (the publish's read, then write). Readers: `game/src/tiles.rs:733-765`, `game/src/drones.rs:1760-1855` and `:2096-2755`, `game/src/fx.rs:465-496` and `:736` to the end of the light pass, `game/src/live.rs:368-421`, `game/src/smoke/mod.rs:1133,1151`.
- **Now:** each reader holds `mirror.read()` while doing one std `HashMap` lookup per cell (`Mirror::get`), sometimes with generator calls inside the hold. The main thread holds it across the whole blast drawing. The sim thread takes `mirror.write()` every publish while holding the sim mutex.
- **Evidence:** publish averages 0.05-0.1 ms in calm zoomed-out seconds, but 3-8 ms (max 15-18) in close-up and blast seconds. In `game-2026-12-14_20-25-41` that is 62 publishes x 4.3 ms = 266 ms/s, against 273 ms/s of total sim hold. Tile painters' wait for the read lock (`tiles.wait_ms`) reaches 390-921 ms per second, while their own hold is 50-145 ms/s. Readers only wait when a writer is queued. `live_backlog` reached 1,522 squares, 32.7 s out of date. The code already records the same convoy once: `smoke/mod.rs:1130` "a 60 ms frame every two seconds".
- **Not proven:** how the 3-8 ms splits between waiting for `mirror.write()`, waiting for `out`, and the copying. The publish has one timer.
- **Change:** leaves are already `Arc` (`LeafSnap::Dense(Arc<[MatId]>)`, `Arc<LeafLooks>`). Add `Mirror::view(rect)` that clones the leaf Arcs over a rectangle under the lock (microseconds) and returns an owned view with the same `get`/`look`. All readers then read from that with no lock and no per-cell hash. The main thread takes one view per frame.
- **Risk:** a reader sees the ground one publish older than now, as tiles already do. Very large rectangles (zoomed far out) need a cap or on-demand path.
- **Measure:** split `publish_s` into mirror-wait, out-wait and copy. Watch `sim_thread.publish_ms_avg`, `tiles.wait_ms`, `live_backlog_age_s` under `tools/perf/stress.py` blast scenes.

### 2. An environment lookup per texel in the ground painter
- **Where:** `game/src/tiles.rs:490`, inside `look_tint`, called per texel at `:995`.
- **Now:** `if std::env::var_os("DFT_LOOKS").is_some()` runs for every texel whose cell has a blast mark. On Windows that is a heap allocation plus a call under a process-wide lock.
- **Size (estimate):** a 128x128 tile inside a crater makes up to 16,384 calls, about 1-3 us each, so 16-50 ms per tile against a normal 4-17 ms `worker_ms_each`. `live.rs` paints through the same function on 8 threads while the main thread waits, so the lock is contended exactly in close-up blasts.
- **Change:** read it once into a `OnceLock<bool>`, as `drones.rs:204` already does for its flags. In the same function, replace the `BTreeMap<String, f64>` composition lookups (`share("Ca")`, `:485`) with a per-material table built once, like `mat_kinds`.
- **Risk:** none.
- **Measure:** `tiles.worker_ms_each` and `parts_ms` "live ground" on a close-up blast, before and after.

### 3. Live ground is the main-thread hot spot in close-up blasts
- **Where:** `game/src/live.rs`.
- **Evidence:** "live ground" averages 11-14 ms a frame (max 46) at 0.24 m/px in `20-25-41` t=201-206, with `main_ms` 21-24 ms, so about 40 fps.
- **Causes:** `paint` (`:541-575`) paints synchronously at 1 m/px or closer: `pool.install` blocks the frame for up to `BUILD_S` = 6 ms, and the first batch always runs. `put_picture` (`:233-292`) writes a square into a 512x512 sheet through `images.get_mut`; the sheets are `RenderAssetUsages::all()` (`:260`), so Bevy clones the whole 1 MB sheet on extract and uploads it whole (estimate: tens of MB a frame when 20-30 sheets are touched). `take` (`:374-420`) does 4-6 std-hash operations per moved cell, plus `surface_radius` and `colour_at` per new mover, while holding `mirror.read()`. Sheets are never freed (`:250-266`): after one big close-up blast, up to about 215 sheets stay, roughly 215 MB RAM plus the same in VRAM.
- **Change:** paint close-up squares in the background as the zoomed-out branch does (`:514-539`), with `hide` snapshotted in an `Arc` (`edits` and `ARRIVE_HOLD_S` already cover a late picture). Upload only the slot's rectangle with `RenderQueue::write_texture` from a small render-world system; keep no CPU copy. Use Bevy's fast-hash maps, take a mover's colour from the moved material, and free empty sheets.
- **Risk:** a square's picture can land a frame after its mover arrives (the 0.15 s hold covers it). Partial uploads must never touch the Image asset again.
- **Measure:** `parts_ms[11]`, `live_backlog`, frame minus main gap.

### 4. Most dynamic geometry still goes the old mesh route at 168 bytes a block
- **Where:** `game/src/drones.rs:460-502`, `:935`, `:1196-1225`, `:1406-1433`, `:1461-1470`, `:1860-1869`, `:2753`; `game/src/swarmview.rs:279-283,698-703`; `game/src/fx.rs:522-534,963-967`; also `farview.rs`, `sway.rs`, `storage.rs`.
- **Now:** each block is six non-indexed vertices of `[f32;3]` plus `[f32;4]`, built per frame, with a `lin()` powf conversion per block (`machines.rs:557`). The meshes are `MAIN_WORLD | RENDER_WORLD`, so Bevy clones them on extract (`render_asset.rs:364`), frees and re-allocates their slab space, and interleaves them again.
- **The modern route already exists:** `game/src/rects.rs` sends a 16-byte record per rectangle into a persistent `ShaderBuffer`. Its header says why: "168 bytes, made anew every frame ... 85 ms frames".
- **Fit:** every cutter, mark, hauler and unit block is an axis-aligned, pixel-snapped, flat-coloured rectangle (`machines.rs:727-735`), which is exactly what a record holds.
- **Size:** HANDOFF records 16,000 slots at "placing 1.1, painting 1.1" ms. Logged `quads` reach 44k on the dev planet and 252k on the Earth test, which is 42 MB of vertex data a frame before the copies. The extract and upload cost sits outside `parts_ms`.
- **Change:** give `rects.rs` more layers (cutters in the open and inside the swarm, haulers and units, swarm far/mid/near, light strips, sparks with an additive material). Have `draw_cutter`, `draw_hauler` and the mark painters push `rects::record` in sRGB bytes.
- **Risk:** `record` truncates to whole pixels (`rects.rs:142`), while marks use a half-pixel origin on odd-sized windows (`fx0`/`fy0`); pass that offset as a uniform. Order within a layer is the order put down. Additive layers need their own material.
- **Measure:** `DFT_DRAWPROF` "flowprof painting" and "motherprof", `tools/perf/swarmbench.py`, the log's `render_ms`.

### 5. The fog of war is shaded on the CPU, every pixel, every frame
- **Where:** `game/src/fog.rs:448-623`.
- **Now:** a half-resolution RGBA image is allocated fresh (`:556`), filled by a parallel per-pixel loop (atan2, five bilinear samples, dots, rings, a pulse), then assigned to `img.data` (`:614-620`). The image is `MAIN | RENDER` (`:219`), so it is also cloned on extract.
- **Size:** 1.3-1.8 ms of every frame in every fog-on log at 1280x720, wall time on about 18 threads. It scales with window pixels: estimate 5-7 ms at 2560x1440 and 12-16 ms at 4K.
- **Change:** a `Material2d` fragment shader over one quad. The CPU uploads only the small charted/live grid and the near grid (tens of KB, when they change), the 8,193-entry surface ring, the craters in view and the time. Stopgap: make the image `RENDER_WORLD` only and reuse the pixel buffer.
- **Also:** `chart` (`:234-436`) is not timed at all; `P_FOG` covers only `draw`. It marks 37 cells per unique charted cell by separate hash inserts (`:414-418`) and can take 60,000 chart points a frame (`flockflow.rs:278`). Time it, and OR precomputed row masks into the 64x64-bit blocks instead.
- **Risk:** the shader must reproduce the stepped look; do the bilinear and smoothstep by hand in WGSL, not with a linear sampler.
- **Measure:** `parts_ms[6]` at 720p and maximized.

### 6. The cutters' data is published and digested for every slot on the body, not for what is in view
- **Where:** `src/units/slots.rs:1327-1343` (`take_slot_clouds`), `:1321` (`take_slot_trips`); `game/src/flockflow.rs:335-481` (`take`), called from `game/src/drones.rs:770-773` inside the `out` lock.
- **Now:** one global `slot_clouds_changed` flag makes the sim re-copy every flock's whole idle list whenever any slot changes, which is every tick. Trips are pushed for every flock with no view gating. On the screen side `take` inserts trips into per-flock std hash maps, pushes up to 400 chart points per flight into a mutex-guarded `BinaryHeap`, runs a linear `picked.contains` (`:402`) and replaces all idle lists, all while holding `out`. `place` then rebuilds each in-view flock's `idle_set` (`:518-520`).
- **Evidence:** Earth test with 4.8 M slots: publish 142-698 ms average, "drones" 13.6-14.2 ms average with 0.9-1.1 s single frames, 2.3 GiB. Dev planet at 88k-150k slots: publish max 89-105 ms, drones max 17-23 ms.
- **Change:** a dirty flag per flock, so only changed clouds are sent. Send trips and idle lists only for flocks within the view's reach, which the sim already knows from `Input::View`; re-send a flock's current trips when it comes into reach. Chart off-screen flocks coarsely, as far sectors are. Do `flow.take` after `out` is released.
- **Risk:** flocks entering reach need their state resent or cutters pop in. The gating must stay out of sim state and hashes, or replays break.
- **Measure:** `swarmbench.py` at 50k/150k, the Earth test, `sim_thread.publish_ms_*`, `parts_max_ms[4]`.

### 7. `Shared::out` is one mutex taken about 30 times a frame, with heavy work under it on both sides
- **Main thread:** `drones.rs:755-883` holds it across the leg-change loop, `flow.take` and `paths.work` (a parallel job), then retakes it seven more times (`:1911-1958`, `:2087`). `fog.rs:255,295,298,300` takes it four times. A dozen other systems take it too.
- **Sim thread:** `sim.rs:1224-1370` holds it for `out.stats = stats.clone()` (a deep clone of string and row vectors, every 15 ms), `out.blocks.extend` and `out.fine.extend` (std `HashSet` inserts, up to 24,576 a publish in a blast, `:1294-1302`), and the far-sector trigonometry (`:1313-1355`).
- **Change:** one system at the start of the frame drains `Out` into resources under a single short lock. The sim builds everything before locking; `blocks`/`fine` become `Vec`s (the receiver tolerates duplicates); the once-a-second part of `Stats` goes behind an `Arc`.
- **Risk:** low, reordering only.
- **Measure:** time waited on `out` from both sides; `publish_ms_avg`.

### 8. The frame's heavy systems cannot overlap, and side data moves through about 20 global statics
- **Where:** `game/src/log.rs:53-81` (`Perf`) is taken `ResMut` by every timed system. `ResMut<Assets<Mesh>>` and `ResMut<Fleet>` are held for whole systems (`drones.rs:722-739` is one system of about 2,000 lines).
- **Now:** Bevy must run the tiles chain, drones, fog, swarm view, far view and live one after another. In untaped logs `main_ms` is the sum of the parts plus about 2 ms.
- **Statics the scheduler cannot see:** `fx::QUEUE` and `fx::LIGHT` (`fx.rs:91,314`), `RECENT_BOOMS` and `FRONTS` (`drones.rs:300,2127`), `MELT` (`fx.rs:548`), `machines::PX_ORIGIN`/`STEADY`/`CUTTERS`, `kinetic::SHOWN`, `ion::STATE`, `cine::FLUID_T`/`GAS_OPEN`, `look::INFERNOS`/`SHARED_FALLING`, the `rects` thread-locals. Their read/write order between unordered Update systems is arbitrary.
- **Change:** make `Perf` atomics behind `Res`. Split heavy systems into compute (own output resource) and a tiny upload. Turn the statics into resources or messages, with explicit sets for order. Break `draw` into legs, slots, haulers/units, blasts.
- **Payoff (estimate):** the serial stretches overlap, perhaps 20-40% off the summed parts. The systems already use all cores inside, so it is not a full N-fold gain.
- **Risk:** today's one-frame-late couplings (light, booms) become explicit and may shift by a frame.
- **Measure:** `main_ms` against the sum of `parts_ms`.

### 9. The light pass rebuilds a CPU grid every frame and asks the generator from the frame
- **Where:** `game/src/fx.rs:571-968`.
- **Now:** up to 70,000 cells; about nine grid-sized `Vec`s allocated each frame (`:588,652,700,795,857,876`), roughly 2 MB. Each lit cell's solidity (`:749-764`) is a mirror lookup under a main-thread read lock, then a cache, then `p.material` or `surface_radius`.
- **Evidence:** "lights and effects" averages 0.4-1.6 ms but spikes to 60-106 ms in three dev-planet blast runs (`19-30-31`, `19-37-13`, `19-41-47`); the cause is not isolated, and a cold `ground` cache on a full-screen flash is the reviewer's reading.
- **Bug:** that cache, `Local<HashMap<(i64,i64), bool>>` (`:354`), is keyed by cell only. After a new body in the same session it answers with the old body's ground until it passes 400,000 entries.
- **Change:** have the tile builder emit a solid/open bitmask per tile, as it already does a lava mask (`tiles.rs:571-586`), and read solidity from that: no generator, no mirror lock on the frame. Keep the buffers in a `Local` and clear only lit cells. Key or clear the cache by body. Longer term, an additive low-resolution render target.
- **Risk:** the tile mask lags by a tile rebuild.
- **Measure:** `DFT_LIGHTPROF` "lightprof", `parts_max_ms[7]`.

### 10. Mother swarm: one oversized task, each drone worked out twice
- **Where:** `game/src/swarmview.rs:533-676`.
- **Now:** one task per rope plus a single task for all the millers (`:538-585`). The millers are about a fifth of the drones and the costliest per drone, so that task bounds the wall time. Every drone is evaluated twice for its heading (`at(real)` and `at(real + 0.1)` at `:573-574`; `on_rope`/`place` twice at `:662-665`). Results are copied again at `:677-682`.
- **Evidence:** 2.3-3.0 ms average (max 8-13) on the dev planet, 20-23 ms on the Earth test.
- **Change:** split the millers' range across tasks; take the heading analytically or from the previous frame; write records (finding 4). Longer term, evaluate the formula in a vertex shader with camera-local anchors.
- **Risk:** headings must still step in sixteenths. On the GPU, f32 precision at Earth radius needs care.
- **Measure:** `DFT_DRAWPROF` "motherprof", `parts_ms[10]`.

### 11. Standard-library hashing on hot maps
- **Where:** std `HashMap`/`HashSet` in `sim.rs` (`Mirror.leaves`/`looks`, `Out.blocks`/`fine`), `live.rs:27`, `flockflow.rs:27` (two tracer lookups and an insert per drawn slot, `:884-935`; `trips`, `idle_set`, `mover_prev`), `tiles.rs:22`, and `drones.rs` (`catch`, `blown`, `cut_col`, `drift`, the formation grid).
- **Now:** `fog.rs:21-24` already switched and says why: "with the standard one, marking what a 17,000-drone swarm sees took 4 ms a frame".
- **Change:** `bevy::platform::collections::{HashMap, HashSet}` throughout the game crate; dense `Vec`s where keys are small.
- **Risk:** iteration order changes. It is already random per process with std, and nothing here feeds the sim.
- **Measure:** flowprof "placing", `parts_ms` drones and live.

### 12. Stability: a dead simulation goes unnoticed, and a load leaves old state behind
- **Sim thread death:** `sim.rs:655-669` drops the `JoinHandle`. The locks are parking_lot, so nothing poisons. If the sim panics, the window carries on over a frozen world with only a log line (`log.rs:257`). The autosave and save-on-quit (`saves.rs:363-382,477-492`) can then write one save of a half-stepped world as `autosave-1`, which `--continue` loads. No panic appears in the kept logs. Fix: wrap `run` in `catch_unwind`, set a `dead` flag with the message, stop autosaving and tell the player.
- **Load or new body:** `finish_switch` (`saves.rs:424-473`) clears `Fleet` and `Tiles` only. Not cleared: `Live` movers, `hide` and `busy` (after F9 to an earlier time in a close-up blast, stale blocks and holes stay until the clock catches up, and `busy` pins their squares); `RECENT_BOOMS` (the mother swarm flinches at the old timeline's blasts once the clock reaches them); `fx` sparks and the `ground` cache (finding 9); `kinetic::SHOWN`, `ion::STATE`; `mem.flora`, rebuilt only when the material count differs (`drones.rs:1757`). Fix: one reset message every module answers.
- **Small:** `tiles.rs:459` `partial_cmp(..).unwrap()` panics on a NaN view; use `total_cmp`.

### 13. Per-frame string work in loops
- `tune::spectacle` (`tune.rs:64`, `src/spectacle.rs:218-222`) does a `format!("spectacle_{}")` plus four `BTreeMap<String>` lookups and two RwLock reads per call. It is called per hauler in view (`drones.rs:1519`) and several times per blast per frame (`fireball_life`, `fireball_now`).
- `cine::life` (`cine.rs:203`) rebuilds the whole `recipe` `Vec` per blast per frame, from `shown.retain` (`drones.rs:1883-1885`, up to 600 blasts).
- Uncached env lookups: `sim.rs:802` (each batch), `:1405` via `debug_dump` (every sim step, under the sim lock), `:1309`; `swarmview.rs:299,684,688`; `fx.rs:333`; `ion.rs:989`.
- **Change:** a per-part table of spectacle factors rebuilt when a tuning generation counter changes; cache `life` on the shown blast; `OnceLock` flags.
- **Size (estimate):** 0.1-0.5 ms with many blasts.

### 14. The old flown-cutter path still runs every frame
- **Where:** `game/src/drones.rs:935-1235`, `:1461-1470`, plus `feeds`, `PathIndex`, `Catch`/`Ghost`/`Courier`, `formation`, `swirl` (about 1,300 lines); `fog.rs:338-373`.
- **Now:** with slots the default, `fleet.legs` is empty, yet each frame six `kinds` meshes and two `detail` meshes get a fresh three-vertex placeholder (eight needless mesh uploads) and the parallel loops run over nothing. It is a second cutter renderer, a second small-mark scheme and a second fog and smoke feed to keep in step.
- **Change:** gate it with `run_if(|f: Res<Fleet>| !f.legs.is_empty())` and leave the meshes untouched when unchanged; remove it when Benjamin retires `run-game-old-cutters.bat`.
- **Risk:** none while gated. Old recordings replay only with the old model.

### 15. Tiles: a dead shortcut and stores that only grow
- `tiles.rs:1290` compares a rebuilt picture with `img.data` to skip the upload. The images are `RENDER_WORLD` only, and Bevy takes the data on extract (`gpu_image.rs:43`), so `img.data` is `None` and the test is always false. Every rebuild re-uploads (up to 841 a second logged). Keep a 64-bit hash of the last pixels in `Slot`, computed on the worker.
- `block_changed` (`:266,366`), `touched` and `areas` (`:272-275,369`) gain an entry for every 64-cell block ever changed, at up to 42 levels, never pruned. Small on an asteroid; hundreds of MB (estimate) on an Earth-size body in a long session. Prune `block_changed` by age; derive `touched` from the mirror's leaf keys.
- Each tile is its own sprite and texture (`:1300`), so one draw per tile: 60 at 720p, several hundred maximized. Shared sheets, as `live.rs` uses, would let Bevy batch them.
- `collect` polls every kept slot (`:1224-1231`) rather than the 48 or fewer in flight. Trivial cost.

## Checked and found fine
- **Precision:** world coordinates stay f64 until `View::to_screen` (`view.rs:23-25`). `flockflow.rs`, `farview.rs`, `swarmview.rs` and `tape.rs` keep to that; `rects::record` clamps to +/-32,000 px.
- **Lock order:** no inversion between `out` and `mirror`. The sim never nests them; the main thread releases `out` before `mirror.read()` (`drones.rs:2085-2096`, `fx.rs:725-736`).
- **Clock going back:** handled for blasts, vents, lifts, surges, thrown machines and slot tracers (`drones.rs:941-942,1880-1923`; `flockflow.rs:488-496`). The exceptions are in finding 12.
- **Bounded lists:** `catch`, `blown` (300k), `cut_col` (200k), ghosts, couriers, chips, deaths, sparks (3,000), `STEADY` (200k), tripods and rigs (30 s), shown blasts (600), `Out`'s queues, the tile cache (2,500), tasks in flight (48).
- **Zero-size window:** the divisions are guarded (`view.rs:38`, `fog.rs:457`, grid sizes). Not run-tested.
- **Bevy 0.20 idioms:** messages and observers are current. Same-size image and buffer updates reuse the GPU object (`gpu_image.rs:69-101`, `storage.rs:346-359`). `rects.rs`, `air.rs` and `runs.rs` already use the storage-buffer route.
- **Saves:** written to a temp file then renamed, packed off-thread. The copy-out hold was 9.5 ms on the asteroid.
- **Tape:** its wait on the sim has a 20 s timeout.
- **Debug flags** in `drones.rs`, `flockflow.rs`, `flowaudit.rs` and `pace.rs` are read once.

## Order the reviewer would do them in
1. Finding 2 (a one-line fix), then 1 and 3. Together they are the close-up blast frame and the simulation's stalls.
2. Findings 6 and 7 for scale.
3. Finding 5 before judging any maximized-window numbers.
4. Finding 4 as the structural change that also unlocks 8, 10 and 14.
