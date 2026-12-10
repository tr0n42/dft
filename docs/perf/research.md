# Performance research: keeping 60+ fps through salvos and megaton blasts

Sourced techniques, what each claims, how it fits this game, and the risk to the look.
"Estimate" marks my own arithmetic, not a source's number.

## 1. Falling-sand worlds at scale

**Noita (GDC 2019, Petri Purho).** World split into 64x64 chunks; each keeps a **dirty rect** of
the pixels that need updating, so still ground costs nothing. Threads update **every other chunk
in a checkerboard over 4 rounds**; a pixel may move inside its chunk plus 32 px in each cardinal
direction, so threads never collide and need no locks or atomics. Updated bottom-up, with a
per-frame counter so a pixel moves once per tick. Big enough explosions turn the hit pixels into
"collapsing sand" materials.
[80.lv interview](https://80.lv/articles/noita-a-game-based-on-falling-sand-simulation/),
[GDC Vault talk](https://gdcvault.com/play/1025695/Exploring-the-Tech-and-Design).
*Fit:* cost tracks what moves, not world size. A megaton blast turns many chunks dirty at once,
so frame time then depends on how many cells move. That is why the budget ideas in section 4
matter. On a 20-core Intel chip with P- and E-cores, each round of the checkerboard waits for its
slowest chunk, so use many small chunks (work stealing) rather than one strip per thread
(estimate). *Risk:* none to the look. Dirty rects that are drawn too small leave cells stuck at
chunk edges ([sandengine notes](https://github.com/sgshea/sandengine)).

**The Powder Toy.** Particles live on the pixel grid (`NPART = XRES*YRES`), but air pressure,
velocity and gravity run on a coarser map, `CELL = 4`. Its own source says that should stay above
1 "to prevent extreme lag".
[SimulationConfig.h](https://github.com/The-Powder-Toy/The-Powder-Toy/blob/master/src/SimulationConfig.h).
*Fit:* the same split applies here. The fields (smoke, wind, heat) can run coarser than the 1 m
cells they push.

**Sandspiel.** A Rust/WASM grid of 4-byte cells is uploaded each frame as one RGBA texture, and a
fragment shader colours it. Rendering "blocks the CPU for less than 1 ms". Wind is a GPU fluid
(Dobryakov's WebGL solver). The hard part was reading the wind back to the CPU.
[Making Sandspiel](https://maxbittker.com/making-sandspiel).
*Fit:* this is the model for section 3. It also warns that a GPU fluid the CPU sim must read is
painful.

**GPU sand** (Margolus 2x2 block automata, e.g. sands-of-rust) runs the whole grid on the GPU
([repo](https://github.com/wg-romank/sands-of-rust)). Not recommended here: it breaks the
deterministic CPU replays.

## 2. Real-time 2D grid fluids

**Stam, "Real-Time Fluid Dynamics for Games" (GDC 2003)** is the semi-Lagrangian advection plus
projection base this game already uses.
[Autodesk](https://www.research.autodesk.com/publications/real-time-fluid-dynamics-for-games/).

**GPU Gems ch. 38 (Harris 2004).** The whole solver runs in textures. About 6x faster than the
CPU on a GeForce FX; a 128x128 cloud sim ran at over 80 steps/s on 2003 hardware. Pressure needs
40-80 Jacobi iterations, and fewer than 20 shows error. Vorticity confinement restores the swirl
that coarse grids lose.
[NVIDIA](https://developer.nvidia.com/gpugems/gpugems/part-vi-beyond-triangles/chapter-38-fast-fluid-dynamics-simulation-gpu).

**GPU Gems 3 ch. 30 (Crane/Llamas/Tariq, Hellgate: London).** fp16 storage runs at about twice
the speed of fp32 "with little visible degradation". For smoke and fire, 20 Jacobi iterations
looked "very similar" to 1000. A higher-order advection (MacCormack) gives more detail than a
finer grid. Smoke is drawn at low resolution, with full resolution only at edges a Sobel filter
finds.
[NVIDIA](https://developer.nvidia.com/gpugems/gpugems3/part-v-physics-simulation/chapter-30-real-time-simulation-and-rendering-3d-fluids).

**Dobryakov's WebGL fluid:** velocity grid 128, dye grid 1024, 20 pressure iterations. The motion
runs on a small grid and the visible dye on a large one, in separate buffers.
[script.js](https://github.com/PavelDoGreat/WebGL-Fluid-Simulation/blob/master/script.js).
*Fit:* this is the main lever here. Run velocity and pressure at 120x120 (a quarter of the cost),
then advect the 240x240 density with that velocity (estimate: about 3x cheaper per plume). *Risk:*
small swirls go soft. Vorticity confinement and MacCormack advection give them back cheaply.

**Wavelet turbulence (Kim, Thürey, James, Gross 2008).** A coarse sim is upsampled, and
procedural, temporally coherent turbulence is added where the coarse sim's wavelet energy says
small eddies belong. It needs no linear solve. Demo: 80x64x64 amplified to 720x576x576.
[Project page](https://www.cs.cornell.edu/~tedkim/WTURB).
*Fit:* a cheap 2D version is a tiling curl-noise offset added to the density lookup, scaled by
the local vorticity. *Risk:* noise that ignores rock and the edges of the 1 m blocks would break
the chunky-art rule. Snap the offset to whole cells.

**Sparse / active-tile grids (NVIDIA GDC 2015, Alex Dunn).** Simulate only the bricks that hold
fluid, and grow a brick when the velocity says fluid will reach it. On a GTX 980 the full 3D grid
rose to about 20 ms and then about 65 ms as the size grew, while the sparse grid stayed at about
2-6 ms. The cost is about 75% per brick, and the CPU sees occupancy 2 frames late, so the next
bricks are predicted.
[Slides](https://developer.download.nvidia.com/assets/events/GDC15/Dunn_Alex_SparseFluidSimulation.pdf).
*Fit:* split each 240x240 plume into 16x16 tiles, skip empty ones, and have plumes share one tile
pool. On the CPU there is no readback lag. *Risk:* none if tiles grow with a margin of
max-speed x dt.

**Fixed timestep plus interpolation.** Step at a fixed dt and draw a blend of the last two states
by the overstep fraction. Capping steps per frame avoids the "spiral of death".
[Fix Your Timestep](https://gafferongames.com/post/fix_your_timestep/),
[Bevy example](https://bevy.org/examples/movement/physics-in-fixed-timestep/).
*Fit:* fluid at 30 Hz with the density blended on the GPU halves its cost. Different plumes can
step on alternate frames (time-slicing).

## 3. Moving per-block shading to the GPU in Bevy

**Pattern:** keep the sim on the CPU, write each plume's density (and temperature) into a small
texture, and let a `Material2d` fragment shader do the shading and opacity.
[shader_material_2d example](https://bevy.org/examples/shaders/shader-material-2d/). Bevy's
[compute_shader_game_of_life](https://www.github.com/bevyengine/bevy/blob/main/examples/shader/compute_shader_game_of_life.rs)
shows one `Image` used as a compute storage texture and as a sprite.

**Cost (estimate):** one 240x240 plume as R8G8 is 115 KB; 8 plumes at 60 fps is about 55 MB/s,
tiny against PCIe 4.0 bandwidth. As instanced rects, 57,600 rects of about 32 bytes is 1.8 MB per
plume per frame, plus the CPU shading of every block. The texture route is about 16x less data
and moves the shading off the CPU. For an upload every frame, write straight to the GPU texture in
the render world (`RenderQueue::write_texture`) rather than mutating `Assets<Image>`, which can
redo asset preparation. Bevy 0.18.1 also had a race with images changed in the same frame as a
Material2d ([fix commit](https://git.adamlamers.com/PublicArchive/bevy/commit/dc2cd990822aa67ffd3eb67676d127c644a8a7cc)).
*Risk:* none if the shader samples with nearest filtering, keeping 1 m blocks and the stepped
palette. The lighting must stay the same single engine.

**Full GPU fluid (compute):** fastest. But float results on the GPU vary by driver, so it must be
draw-only. If the sim reads smoke (to block light, hide things, or push drones), keep that part on
the CPU, or replays will break.

**GPU particles:** [bevy_hanabi](https://github.com/djeedai/bevy_hanabi) claims millions of
particles; good for sparks and debris that are only drawn.

## 4. Frame budgets and amortization

**Budgeted work queues.** Cesium's JobScheduler gives each job type a ms budget per frame, lets it
borrow idle budget, and guarantees at least one job per frame
([source](https://ci-builds.cesium.com/cesium/main/Build/Coverage/Firefox%20145.0%20(Linux%200.0.0)/engine/Source/Scene/JobScheduler.js.html)).
Allen Chou's time slicing: 10% slices cut the per-frame raycast CPU from 1.87 to 0.21 ms, with 10
frames of latency, and double-buffering keeps readers off half-done results
([post](https://allenchou.net/2021/05/time-slicing)).
*Fit, in causal order:* the sim's ticks stay whole and in order. What gets spread is the
**presentation**: crater-edge settling far from the camera, shading of plumes off screen, and
spawning of debris visuals, all in one FIFO queue keyed by tick. Never let a later blast's job
pass an earlier one's. *Risk:* far effects appear a few frames late. That is unseen off screen and
visible on screen, so rank the queue by visibility.

**Significance and budget scaling (Unreal Niagara).** Effect types rank instances by significance
and keep the top N. As the global FX budget fills, curves shrink the cull distance and the
instance count
([Epic docs](https://dev.epicgames.com/documentation/unreal-engine/performance-budgeting-using-effect-types-in-niagara-for-unreal-engine)).
*Fit:* in a salvo, the plumes far from the camera drop to a half-rate step and the coarse grid,
and merge when they overlap.

**Temporal reprojection (Horizon Zero Dawn clouds).** Each frame updates "1 out of 16 pixels for
each 4x4 pixel block" and reprojects the previous frame. With a half-resolution render that made
the shader "10x faster or more", for a 2 ms target
([slides](https://www.advances.realtimerendering.com/s2015/The%20Real-time%20Volumetric%20Cloudscapes%20of%20Horizon%20-%20Zero%20Dawn%20-%20ARTR.pdf)).
*Fit:* any per-block lighting of smoke (for example sky light through the plume) can refresh a
quarter of the blocks each frame. *Risk:* smearing in fast motion, though blast-front blocks can
always refresh.

**Baked flipbooks / impostors.** Unreal bakes sims to tiled flipbooks for "non-hero effects that
may be farther in the background"
([Epic](https://dev.epicgames.com/documentation/unreal-engine/niagara-flipbook-baker-quick-start-guide-in-unreal-engine)).
*Fit:* bake a few chunky plume sequences from the game's own fluid, and play them for distant or
50th-in-a-salvo blasts. *Risk:* repeats are noticeable, they ignore terrain and wind, and they
must not feed the sim.

## 5. Bevy-specific

- **Retained render world (0.15+)** skips "processing and uploading data that hasn't changed";
  GPU-driven rendering in 0.16 is **3D only**, and custom WGSL materials stay CPU-driven
  ([0.16 notes](https://bevy.org/news/bevy-0-16/)). For 2D, keep the terrain in persistent chunk
  textures and update only dirty chunks, rather than rebuilding meshes or instance lists.
- **Extraction** holds both worlds exclusively and "takes significant amounts of time in large
  scenes" ([issue #5082](https://github.com/bevyengine/bevy/issues/5082)). Extract small dirty
  deltas, not whole buffers.
- **`RenderAssetBytesPerFrame`** caps CPU-to-GPU asset bytes per frame for smoother frames; the
  limit is soft
  ([docs](https://dev-docs.bevyengine.org/bevy/render/render_asset/struct.RenderAssetBytesPerFrame.html)).
- **Thread pools:** Bevy gives I/O and async 25% each (max 4) and Compute the rest
  ([cheatbook](https://bevy-cheatbook.github.io/setup/perf.html)). Rayon's global pool defaults to
  every logical CPU, so a rayon-heavy sim inside a Bevy system can run about twice as many threads
  as there are cores (estimate). Size rayon's pool explicitly, or run the sim through Bevy's pool.
  Pipelined rendering is "often 10-30%" faster, at one frame of latency.
- **Profiling:** `--features bevy/trace_tracy` (live, with `trace_tracy_memory` for allocations)
  or `bevy/trace_chrome` (a JSON trace for ui.perfetto.dev)
  ([profiling.md](https://docs.rs/crate/bevy/0.16.0/source/docs/profiling.md)). Measure before
  and after each change, in a staged megaton salvo bench.

## Suggested order

1. Move smoke shading and opacity to a fragment shader with one texture per plume (largest
   CPU win, no change to the look).
2. Active tiles plus half-resolution velocity and pressure for plumes.
3. A visibility-ranked FIFO presentation queue with a ms budget.
4. Thread-pool sizing and Tracy captures of a salvo.
5. Flipbooks or impostors for distant plumes, only if still short.
