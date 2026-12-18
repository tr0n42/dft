# The Accumulator as scenery: the herd bench (18 Dec 2026)

Benjamin, 18 Dec: "We will have a number of these walking around so we have to make them cheap to maintain per frame
because they are pretty much complex scenery."

Bench: `sh tools/perf/herd.sh` (DFT_ACC_HERD=8: eight Accumulators landing side by side, devices in turn; real speed,
150 s, dev planet 25 km; medians after 60 s; `python tools/perf/herd_report.py`). "Before" is the code as it stood
(built one by one, legs sampled every 0.6 m whatever the zoom). Main thread and frame times are the whole game's.

| view | in view | their drawing a frame | main thread | frame p95 |
|---|---|---|---|---|
| close, 0.7 m/px, before | 5 | 21.2 ms | 28.6 ms | 39.9 ms |
| close, 0.7 m/px, after | 5 | 5.8 ms | 13.3 ms | 27.3 ms |
| zoomed out, 2 m/px, before | 8 | 17.0 ms | 24.0 ms | 30.0 ms |
| zoomed out, 2 m/px, after | 8 | 2.5 ms | 8.1 ms | 17.1 ms (vsync) |
| far, 4 m/px, before | 8 | 6.8 ms | 13.3 ms | 17.1 ms |
| far, 4 m/px, after | 8 | 1.6 ms | 7.7 ms | 17.1 ms |

What did it:
- Each Accumulator in view built on its own thread (a pool of 8 of their own) into its own buffers, laid into the
  frame in parallel, its smoke poured on the main thread in order (game/src/accumulator.rs `build`, `pour`; drones.rs).
- Build buffers pooled across frames: fresh 10 MB buffers a frame each were serialised on page faults (the first
  parallel try was no faster than one by one).
- The legs sampled at the zoom's drawn cell (0.6 of a cell), not every 0.6 m.
- The hull's still blocks baked once a design (skin, finish and linear colour); zoomed out, one model cell per drawn
  cell (`thinned`).
- Every machine's block grid 4 bytes a cell instead of 20 (machines.rs `Raster::flush`).
- Fusion's granule points once a frame and its star a block a drawn cell; the black hole's ground spikes one batch.

Tried and kept out: legs every 0.85 m (the plates' seams drop out); skipping hole-filling for unturned batches (0.2%
of pixels change: specks in the leg seams).

Still the biggest costs close in: one Accumulator about 3.2 ms on its thread (legs 1.5, hull 0.66), and laying plus
pouring about 2 ms on the main thread for five (about 20 MB of vertices: each 1 m block its own quad).
