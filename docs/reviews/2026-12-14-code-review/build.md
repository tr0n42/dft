# Code review, 14 Dec 2026: structure, build and leftovers

One of five independent reviewers' reports (both crates, tools/, the .bat
launchers, data loading), shortened a little in wording, every finding and
line kept. Nothing was built, run or edited by the reviewer; figures come
from reading files, the test logs in `logs/`, `du`, and the local cargo
registry. What was done about each finding is in `response.md`.

## Findings, strongest first

### 1. The test suite and the sim benches run the old cutter model; the default has 4 tests
- Evidence: `Economy::load_flown` is used by 14 of the 26 test files, including every long one (`tests/specialists.rs:17`, `tests/heat.rs:12`, 14 uses in `tests/sapper_blast.rs`). No test calls `Economy::load`. Slots are switched on only in `tests/swarm.rs` (4 running tests, plus the lever test and one ignored probe). The sim-only tools are pinned the same way (`simbench`, `unitbench`, `samecheck`, `unitlab`, `legcheck`, `scaletest`, `tutorials`, `unitcheck`, `asteroidloop`, `bodystats`); only `src/bin/stress.rs` can run slots.
- Why: the model the game now ships has no cover for save/load with specialists, blasts' books, heat, far field, thread-count determinism or the fuser.
- Change: give the test helpers a model parameter. Run the determinism and bookkeeping tests on slots and keep one flown smoke test per file. Make `samecheck` print fingerprints for both models.
- Risk: some tests will fail on slots for real reasons, which is the information wanted.

### 2. The suite takes 38.7 minutes, not 25, and two binaries are 75% of it; `run-tests.bat` covers 7 of 26 files
- Evidence: `logs/tests-flow5.txt` sums to 2,320 s: `specialists` 1,084 s (`the_fuser_keeps_sappers_coming`, `conventional_charges_without_uranium`, `heat_sink_bots_freeze_magma_on_a_lava_world`), `heat` 645 s (`clearing_the_dead_keeps_runs_the_same`, `lava_world_same_on_any_thread_count`), `sapper_blast` 264 s, `life` 81, `eruption` 62, `swarm` 52, `ground_units` 42. Cargo runs the binaries one after another; the PC has 20 logical cores.
- `tools/run-tests.ps1:22-30` lists only reference, generator, world, sandbox, bodies, chemistry and swarm, yet prints "ALL PASSED". `CLAUDE.md` says "about 25 minutes".
- Changes: `tests/heat.rs:93-94` and `:115-117` run two independent sims back to back: run each pair on two threads. `tests/specialists.rs:126-143` waits for the 26th sapper (up to 4,800 game s): start its economy with one or two charges of uranium so the third sapper proves it. Split a fast tier from a slow tier and run binaries side by side. Make `run-tests.ps1` enumerate `tests/*.rs`.
- Risk: the fuser test's economy change must still exhaust the fleet's uranium.

### 3. Bevy and bevy_egui are built with default features; the game uses none of 3D, audio, gamepad, UI, picking, scenes or animation
- Evidence: `game/Cargo.toml:26,28` (no feature lists). Bevy 0.20's default is `["2d","3d","ui","audio"]`. Grep of `game/src` finds no `Camera3d|Mesh3d|StandardMaterial|PointLight`, `AudioPlayer|AudioSource`, `Gamepad`, `SceneRoot`, `AnimationPlayer`, bevy_ui `Node`/`Text`. Compiled anyway: `bevy_pbr` (83 MB rlib), `bevy_gltf`, `bevy_ui`, `bevy_audio` with rodio/cpal, `bevy_gilrs`, `bevy_animation`, `bevy_scene`, `bevy_picking`, taffy, parley. The exe is 115 MB.
- Why: compile time, binary size, and at run time an audio output thread, gamepad polling, picking backends and PBR/UI extract systems in every frame's schedule.
- Change: `default-features = false` on both. Starting list for bevy: `default_app`, `std`, `bevy_winit`, `multi_threaded`, `sysinfo_plugin`, `2d_bevy_render`, `png`. For bevy_egui: `render`, `default_fonts`, `manage_clipboard`. Unconfirmed (not built); check with `cargo tree -e features`.

### 4. `DFT_LOOKS` is read from the environment for every tinted pixel in tile builds; about 30 other switches are read every frame or tick
- Evidence: `game/src/tiles.rs:490` inside `look_tint`, per pixel with a look at `tiles.rs:995`; up to 16,384 lookups per tile. Other uncached reads on hot paths: `smoke/gpu.rs:178, 337, 548, 570, 594, 599`; `smoke/mod.rs:925, 1052, 1398, 1445`; `swarmview.rs:299, 684, 688`; `fx.rs:333`; `ion.rs:989`; `main.rs:1094-1128`; `sim.rs:802, 1309`; sim crate `src/units/talus.rs:53`, `src/units/sapper.rs:3747, 3787, 3821`, `src/bodies.rs:1881`.
- 58 distinct `DFT_*` switches are read in sim and game. `DFT_BANDDBG`, `DFT_LIGHTPROF`, `DFT_MACHINES`, `DFT_RUNS`, `DFT_SHOT_SEND`, `DFT_SLOTDBG` are mentioned nowhere outside the source.
- Change: one `flags` module with a `OnceLock<bool>` per switch, plus a single list of them. `DFT_LOOKS` first.

### 5. A panic on the simulation thread leaves a frozen game with no message; 44 drawing-side `lock().unwrap()` calls cascade on poison
- Evidence: the sim thread is spawned detached at `game/src/sim.rs:655-657`; no `is_finished|join()` in `game/src`. The panic hook (`game/src/log.rs:257`) only writes a log line. 42 global `static Mutex`/`RwLock` values pass data between Bevy systems; 44 are locked with `.lock().unwrap()` (`look.rs:388`, `air.rs:329`, `runs.rs:243`, `fx.rs:98-713`). One panic while holding `fx::LIGHT` makes every later frame panic.
- Change: keep the `JoinHandle` or set an `AtomicBool` from the hook, and show an on-screen line with the message and log path; switch the statics to `parking_lot::Mutex` (already a dependency); over time move the per-frame queues into Bevy resources.

### 6. Saves and recordings do not store the cutter model or the data they were made with; some sim switches bypass the recording
- Evidence: `DFT_SLOT_CUTTERS` is applied only in `make()` (`game/src/main.rs`). A load goes through `saves.rs:314-315` to `build_body` to `Economy::load`, so `run-game-old-cutters.bat` followed by F9 or `--continue` runs with `slot_cutters = true` while the launcher says old cutters. `Recording::start` (`src/replay.rs:412-417`) rebuilds from the current `data/economy.toml`; after any edit to it a replay reports "differs from tick N", which looks the same as a determinism bug. `DFT_NO_TALUS` (`src/units/talus.rs:53`) and `DFT_NO_PRIME` (`sapper.rs:638`) change sim results and are not inputs. The two replay tests are `#[ignore]`.
- Change: write the model flag and a hash of the data files read into the save and recording headers, and report "data changed since recorded" on mismatch. Apply the env switch on load too, or refuse. Route the two sim switches through `Sim::apply`.
- Risk: the save version bumps.

### 7. About 45 GB of build leftovers and 7.6 GB of `out/` with no cleanup
- `game/target-b`, `-base`, `-orig`, `-prof`, `-trace`: 19.2 GB (only `target-trace` is still used, by `tools/perf/slow_frames.py:39`). `game/trace-1797004023999512.json`: 8.6 GB. `game/target/release/incremental`: 12 GB. `game/target/release/deps`: 5.1 GB (each Bevy crate three times). `target/fulltest` 2.1 GB and `target-t` 0.5 GB: referenced nowhere. `tools/prof/target` 0.43 GB. `out/` 7.6 GB.
- `logs/` is bounded for .jsonl (`KEEP_LOGS = 40`) but not for `shot-*.png`, `film-*.png` or `dump-*.ppm`.
- Change: a `clean-disk.bat` that deletes the stale target dirs, traces, the incremental folder, and `out/` subfolders older than N days.
- Risk: the next build is a full one.

### 8. No Cargo workspace: three lockfiles and three target trees for one sim crate
- Evidence: `Cargo.lock` (72 packages), `game/Cargo.lock` (639), `tools/prof/Cargo.lock`, `viewer/Cargo.lock`. The sim and its dependencies are compiled separately in `target/` and `game/target/`. Every shared package is at the same version today, but nothing keeps it so.
- Change: a root `[workspace]` with members `.`, `game`, `viewer`; `tools/prof` stays apart.
- Risk: profiles move to the workspace root; the scripts that name `game/target/release/dark-forest.exe` need the new path; one full rebuild.

### 9. The game has no optimised profile; frame budgets are measured on the edit-loop build
- Evidence: `game/Cargo.toml:39-44` sets `codegen-units = 16`, `incremental = true`, no LTO. Only the sim has `fullopt`. `dft_sim::noise::value` (`src/noise.rs:27`) is not inline and is called from the game at 14 sites, including per block per octave in `look.rs:414-419`.
- Change: `[profile.fullopt]` for the game (`lto = "thin"`, `codegen-units = 1`, `incremental = false`) for benches and anything handed out. Mark `noise::value`/`fbm` `#[inline]`.

### 10. The hand-rolled `IVirtualDesktopManager` call: layout is right, COM lifetime and threading are not
- Evidence: `game/src/main.rs:994-1067`. CLSID, IID and vtable order are correct, `Release` is called. `CoInitializeEx` (`:1040`) has its result ignored and is never balanced; `to_corner` (`:826`) is an ordinary system, so it can run on any compute-pool thread (up to about 33 calls), leaving worker threads as single-threaded apartments with no message pump. The second `desktop_of` and `on_current` results are unchecked (`:1050-1052`). Only runs under `--corner`.
- Change: pin the system to the main thread (a `NonSend` parameter), call `CoInitializeEx` once and check it.

### 11. `--ignore-rust-version` is no longer needed, and the toolchain is not pinned
- Evidence: the highest MSRV among the locked crates is 1.97.1; `rustup show` lists stable 1.99.1 (active) and a leftover 1.97.0. No `rust-toolchain.toml`, so a `rustup update` silently rebuilds everything and can shift float code generation under saved recordings.
- Change: drop the flag; add `rust-toolchain.toml` with `channel = "1.99.1"`.

### 12. The stress bench is fragile, and its before/after table now compares across the model change
- `tools/perf/stress.py:92` calls `subprocess.run(..., timeout=900)` with no `try`; `:147, :152-153` index `parts_max_ms[4]` and `[11]` by position although the log header carries the names; `:87-93` finds the new log by a before/after glob; the env at `:88` does not set `DFT_SLOT_CUTTERS`, so the swarm scenes run slots now while `baseline3` (10 Dec) was flown.
- Change: catch the timeout per scene; look parts up by name; record the model in the CSV row and re-baseline.

### 13. `cargo test` builds 23 empty test harnesses for the bins; five bench bins overlap
- Change: `cargo test --release --lib --tests`, or `test = false` on the bins. Still used, so do not delete: `stress`, `probe`, `refsheet`, `abundance`.

### 14. `viewer/` is not built by anything and has probably rotted
- Evidence: last commit 10 Nov; it calls `Sim::step` on wasm, where `src/bodies.rs:1883` calls `std::time::Instant::now()` on every slab step, which panics on `wasm32-unknown-unknown`. `ROADMAP.md:24` still presents it as live.
- Change: add a `cargo check --target wasm32-unknown-unknown` for it and replace `bodies.rs:1883` with `clock()`, or retire the crate and the ROADMAP row.

### 15. `machines.toml` uses a hand parser that swallows every error, and the data folder is a compile-time path
- Evidence: `game/src/machines.rs:181-197` skips any line it cannot parse; `:211` turns a missing file into an empty map; `:166` gives 0.0 for an unknown key. `data_dir()` (`main.rs:462-468`, duplicated at `machines.rs:200-206`) prefers `env!("CARGO_MANIFEST_DIR")/../data`.
- Change: parse with the `toml` crate and warn on unknown keys; prefer the exe-relative `data/` when present.

### 16. Tune keys: none dead; 27 read in code have no entry in `data/tune.toml`, so no slider
- Absent from the file: `blast_gas_over_ground`, `far_info`, `far_presence`, `flow_budget`, `flow_mark_px`, `flow_tendrils`, `ion_blob_pull`, `mother_budget`, and 19 `smoke_*` (`buoy`, `cool_s`, `curl`, `depth`, `depth_max`, `edge_cells`, `entrain`, `expand`, `grain_m`, `grain_s`, `hold_take`, `light_every`, `light_k`, `plume_k`, `pour_k`, `settle`, `thick_m`, `vcycles`, `z`).
- Each `tune::screen` call is a read lock plus a string-keyed BTreeMap lookup; `spectacle()` also allocates a `String` per call, at 38 game call sites.

### 17. Tests and the game run with overflow checks and debug assertions off
- Evidence: every documented invocation uses `--release`. The sim has 1,059 narrowing `as` casts and 5 `debug_assert`s.
- Change: `overflow-checks = true` in the sim's `[profile.release]`, which is test-only (the game takes its own profile). The cost needs measuring.

### 18. Smaller leftovers and stale notes
- `src/units/slots.rs:7` says "off by default"; it is on.
- `game/Cargo.toml:14` and `ROADMAP.md:365` name `run-floraview.bat`, which does not exist.
- `tests/swarm.rs:131, 149` are ignored "rebalanced in the economy pass", with no owner.
- Silenced unused values left by retired painters: `game/src/ion.rs:986`, `look.rs:381`, `paint.rs:168`, `blast.rs:366`, `drones.rs:2791`, `fx.rs:97`, `src/units/slots.rs:45`.
- Duplicate dependency versions the project controls: `toml 0.8` in the sim against 1.2 from wesl; `png 0.17` against 0.18 from `image`.
- No `rustfmt.toml`, `clippy.toml` or `[lints]`; lines run past 200 columns.
- 83 tracked files under `docs/critiques` contain `C:\Users\bkonen\...`; the repo is pushed to GitHub.
- `HANDOFF.md` is 334 KB (5,246 lines) and CLAUDE.md tells every session to read it first.
- 28 `info_span!` sites in drawing code create tracing spans every frame even without `trace_chrome`.

## Checked and found fine
- Modules: every `pub mod` in `src/lib.rs` has users. `game/src/flow.rs` and `plume.rs` no longer exist. `look::cloud` and `look::puff` are still called.
- Lints: no crate-level `#![allow]` in either crate.
- Ignored tests: all are probes or benches with documented `--ignored` runs.
- Profiles: dependencies are optimised in the game's dev profile; release is opt-level 3 for everything.
- Launchers: all .bat files use `cd /d "%~dp0..."`.
- Saves: written atomically, three autosaves kept.
- Data errors: TOML errors return messages, not panics; `tune.toml` is re-read on change with the error shown in the panel.
- Secrets: no keys or tokens in tracked files.
- Unsafe: only in `main.rs` (window and COM), `sampler.rs`, `sim.rs:605` (thread priority) and one byte cast at `smoke/gpu.rs:260`.
