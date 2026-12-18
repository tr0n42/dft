Subject: The smoke module's long-haul pass (build review): grids holding their own smoke's room, smoke's clock,
the drawing's reading of coarse cells, burning ground's flames and light in the smoke, and the step's speed.

How real it is: smoke and fire are "Effects in the world" (docs/destructive-toybox.md, "How real each kind is"): the
air's physics where it shows, drawn in the game's style; visual only, not in the simulation or its replays.

What it is meant to do (Benjamin's words, 18 Dec 2026, quoted):
> "Now run some testing on smoke. Optimize it, make it work better with fire, and also check some long haul
> observation of smoke. I'm seeing more of that "smoke stops at invisible walls" thing while scrolling around. Smoke
> also seems to apply different resolutions even at the same zoom level. Smoke is going to be a constant aspect of
> ever changing entertainment for us so it's important it works well."
Design notes: docs/design/smoke-module.md, docs/design/fluid-fire.md (stage 3, "burning ground"),
docs/design/lessons-from-smoke.md. Tunings: data/tune.toml entries smoke_hold*, smoke_busy_hold_s, smoke_warp,
fire_ground_*, fire_smoke_light, fire_smoke_soft, smoke_box*, smoke_off_every, smoke_prolong, smoke_mg_damp.

Code: commits 76ce636 to 3599a6c; game/src/smoke/mod.rs, game/src/smoke/gpu.rs, game/src/shaders/smoke.wgsl,
game/src/shaders/smoke_draw.wgsl, game/src/tune.rs, game/src/view.rs, game/src/sim.rs (a test switch).

What changed, as facts:
1. Each grid asks again, every frame, for the box round the visible smoke in it (its 64 x 64 coarse copy read back
   from the card, extinction over 2e-4 a metre), 24 cells to spare, only within half a view's size round the view.
2. Smoke's slow clock (a fifth of full speed while its air is stirred) holds only while a blast feeds the grid and
   60 s after, easing to full over 60 s more.
3. The drawing: where a grid's cells are coarser than the blocks drawn, each block reads the field displaced by a
   two-octave value noise in the smoke's carried grain coordinates, up to 1.6 cells x (cells/blocks - 1)/3 x
   smoke_warp (1).
4. Burning ground (the simulation's burning cells, in 8 m patches): over the 24 biggest in sight, three tongues of
   fuel (0.01 kg/m3 a second each share) at 700 K over the air rising at 5 m/s, wandering over the patch each 1/12 s,
   on fine room; the 8 biggest patches light the smoke over them in the fire's colour (strength 1, reach 30 m + 4 m
   x root of cells), passing through smoke with 85% of its optical depth discounted.
5. Speed: each grid's step works only in a box round its smoke and this frame's sources (24 cells to spare, squares
   of 64), the whole grid while a blast front crosses it; the pressure solve's coarse correction handed back
   bilinearly at 0.8 (was piecewise at 0.6); grids out of sight with nothing put in stepped every third frame, empty
   ones not at all; the drawing's four cell weights worked out once a pixel.

Measured (this PC; the card's own timers):
- Walls: DFT_SMOKEWALLS counted, each game second, coarse-copy patches in view holding visible smoke inside their
  grid's draining edge. Default game, zoomed to 0.8 m a pixel and panning 600 m each way every 120 s, 5 minutes:
  51 seconds with any before (1,270 patches, 3.5% of the smoky ones in view), none after. Dev planet Accumulator
  soak (1 m a pixel, panning 500 m every 90 s): none either way.
- Grids built in 10 minutes of the default game before: 65 (cell sizes 0.5 m x 43, 1 m x 10, 2 m x 11, 4 m x 1),
  in turn over one Accumulator's area (0.5, 4, 0.5, 2, 0.5, 1, 2 m).
- The step's time a frame (whole step, one timer pair), in-run A/B every 3 seconds: Accumulator soak box off/on
  median 2.94/2.30 ms, slowest tenth 5.13/4.36; default game panning 3.05/2.17 ms. Hot-blob bench (one grid),
  split timing box off/on: 4.70/2.95 ms. Stepping idle grids less: no difference measured (3.13/3.10 ms).
- The pressure solve's divergence left (rms, the finest level, after the solve): 1 kt blast bench, 2 V-cycles:
  4.6e-4 piecewise 0.6, 1.7e-4 bilinear 0.8; 1 V-cycle: 8.5e-4 piecewise, 7.1e-4 bilinear 0.8, diverged at 1.0.
  Five-minute soak: mean 0.108 before, 0.068 after; mean of the last ten readings 0.0117 and 0.00267; no
  non-finite cells.
- The drawing's share of the transparent pass: 0.36 ms before, 0.32 after (the pass 0.91 ms with smoke not drawn).

Evidence (out/critic-smoke/; the view is a cross-section: sky at the top, ground below; 1280 x 720 frames):
- soak-before-sheet.png: the dev planet Accumulator soak, 1 m a pixel, view swinging 500 m every 90 s, frames every
  ~12 game s from 20 to 298 s, before these changes (holds off, old clock); soak-holds-sheet.png the same with the
  holds and new clock (before the box); soak-box-sheet.png the same with everything (to 158 s).
  soak3-t177/189/250.png and soak5-t045/095/145.png: full frames from the last two.
- blast-1kt-base-nobox-box.png: a 1 kt conventional surface blast on dev-planet-earth-g (30 km), 2.6 m a pixel,
  at 4.5, 11, 21.5 and 35 s after it: rows this morning's program, the new one with the box off, with it on.
- warp-0-vs-3.png, ws0-t100.png, ws3-t100.png: the soak at 100 s, smoke_warp 0 and 3 (3 times the default),
  separate runs (the smoke differs run to run).
- fire-flames-off-vs-on.png, fire-light-off-vs-on.png, burn_0/burn_f-t008/015.png: the dev planet's trees set
  alight (150 m round, at 3 s), 0.6 m a pixel, at 8 and 15 s: left/burn_0 without the flames or light, right/
  burn_f with flames (fuel 0.012) and the fire's light at 1.0.

Scope: everything listed under "What changed". Not under review: the Accumulator, the blasts' own pours.
