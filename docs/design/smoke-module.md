# The smoke module (design, 11 Dec 2026, after the design-stage critics)

Benjamin, 11 Dec: "I'd like it to be fully simulated and interact with
everything that can act upon it. If you design it from the ground up to
work like that, then things we implement will simply just work with it.
Maybe it should be a dedicated code module." First proposal and the four
critics' reviews: docs/critiques/2026-12-11-smoke-module-design/ (this
design answers response.md).

## What it is

`game/src/smoke/`: one simulated air for all smoke, dust and steam in the
game, on the graphics card, visual only (not in the simulation's replays).
It replaces plume.rs, flow.rs and dustplume.rs's fluids. Anything that
makes smoke or pushes air does it through one interface, so a new weapon
or unit acts on all smoke, and all smoke on all smoke, with no pairing
code.

## The interface (world coordinates, stamped with game time)

| call | what | used by |
|---|---|---|
| `source(at, r, smoke kinds and kg, heat J, velocity)` | smoke and heat poured in | blast clouds, vents, fissures, the ion's mouth, slides' dust, fires |
| `pulse(at, t0, yield)` | a blast's air front: the ring's radius and overpressure history over time (Kinney-Graham peak and positive-phase duration, W^(1/3), a negative phase), turned into a divergence source swept across the cells the ring crosses | every blast, a kinetic strike's arrival, the ion's air channel |
| `mover(from, to, r, Cd, kg)` | a body's drag impulse ½ρC_dAv²·dt on the air it sweeps, and its wake | drones and flocks (from the drone buffer on the card), thrown rock (air.rs's buffer), falling ground, ships |
| `heat(at, r, W)` | heat without smoke | fireballs, molten ground, the beam |
| wind | the body's wind, growing with height | always |

Reading it back (the spotter's laser stopped by smoke, the ion's checks): a
low-resolution density copy, read back each frame, 1-3 frames late.

## The grid

World-anchored bricks of 32 x 32 cells, on a fixed ladder of cell sizes:
2, 8, 32, 128 and 512 m. A source puts its smoke on the rung its size
calls for, set once for its life; smoke moves to a coarser brick only as it
ages and spreads. Bricks exist only where there is smoke or a force; a
budget of bricks, and past it the oldest, farthest smoke coarsens first.
Rungs exchange at their borders and overlap (a fine brick's flow is the
coarser rung's plus its own). Nothing depends on the camera: no re-gridding
on a zoom, no seams at the screen.

## The step

A fixed 1/60 game second; at most 3 steps a frame; from 3x to 10x game
speed the step lengthens; above 10x the smoke's clock is capped at 10x and
its lag logged. Per step, on the card:

1. Forces: sources, heat, movers, wind, buoyancy g(1 − T_a/T) with the
   body's own g, dust weight; the divergence source S from heat release
   ((γ−1)q/(γp)) and pulses (−(1/ρc²)∂p/∂t).
2. Advection of the wind (semi-Lagrangian with a MacCormack correction).
3. Smoke mass and heat by flux-form (finite-volume) transport: mass kept.
4. Out-of-plane entrainment: each column mixes in ambient air at α|w|/r
   (α 0.25, r the cloud's local half-width): the slice is a cut through
   3D clouds.
5. Ambient atmosphere: density and temperature with height, a tropopause;
   rising gas cools adiabatically and stops where the air stops it.
6. Vorticity confinement scaled by cell size.
7. Pressure: a multigrid V-cycle over the rungs, warm-started from the
   last step, solving ∇·u = S.
8. Walls from the ground (changed leaves uploaded as they change).
9. Kinds: steam evaporates as it mixes and cools; soot is light and hangs;
   dust settles and falls out of undersides in streamers, deposited at the
   ground and counted; the ion's vapour.

Fading only by dilution, never a timer.

## Drawing

Every frame, from the fields, at the world's 1 m blocks at the screen's
grain. Opacity from thickness in quarter steps; colour steps from heat
(FIRE), sky light and the carried texture; one palette per block (DUST,
SOOT, FUME, STEAM, ION), dithered at a boundary, the palettes built from
look.rs's constants. The carried texture in two phases re-seeded in turn and
swapped through the block pattern; every dither keyed to it. Light from the
local radial up, summed through every coarser rung, stopped by rock; a light
pass inside the smoke fed by beams and lightning; fx::LightField on top. Hot
gas feeds fx::emit. Moved on between steps at any screen rate.

## The lever

New parts: `smoke_shove` (real 1, movie 6), `mover_wake` (real 1, movie
4), `fallout` (real as the dust's fall speed gives, movie 3), and
`smoke_heft` only if the first films need it. `smoke_life`'s real end is
Benjamin's open question.

## Measured

The module's own card timers per pass; stress2.csv gets gpu_ms (average,
maximum), smoke steps a frame and smoke lag; 3 runs a tag; old and new
fluids benched together while both run. Targets: the step under 1.5 ms of
card time at 1x, drawing under 0.5 ms, the processor's share under 0.5 ms.
Accuracy tests: 1 Mt cloud top and width against Glasstone Table 2.12 over
0-120 s; a tracer row hit by a 10 kt front at 1 km (about 20 m); total
smoke mass over 10 minutes.

## Order of work (each stage filmed, benched, behind `smoke_v2`)

1. The core: bricks, step, sources, heat, drawing; two 1 kt conventional
   blasts 300 m and 2 s apart, filmed at lever 0 and 1 (the second's shock
   through the first's cloud needs stage 2).
2. Pulses from every blast; the 10 kt-beside-a-standing-plume film.
3. Entrainment and atmosphere; the 1 Mt Glasstone test.
4. Movers: flocks, drones, thrown rock; a flock through a cloud.
5. The remaining kinds: vents, fissures, slides, the base surge and air
   dust; then the ion.
6. Critics on the films; `smoke_v2` on by default; the old fluids removed.
   (Done 12 Dec: the switch is gone, the module is the only smoke.)
