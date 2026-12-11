# Proposal: one smoke module, fully simulated (design stage, 11 Dec 2026)

## The ask

Benjamin, 11 Dec 2026, after watching the fluid smoke:

> "the fluid smoke definitely looks like it's moving in fast forward and it
> even slows down or speeds up. I think your fluid sim isn't running at the
> same speeds at all times. Also, smoke needs to be affected by shocks and
> blasts. smoke churning next to another explosion is unaffected. I think
> you need to do a full pass again on fluid smoke to work on it's look,
> scale, and interaction with both itself and other plumes and blasts and
> shock fronts. I think that even units that fly through it should place
> some form of force upon it. I'd like it to be fully simulated and interact
> with everything that can act upon it. If you design it from the ground up
> to work like that, then things we implemnt will simply just work with it.
> Maybe it should be a dedicated code module."

Earlier rulings that stand (docs/critiques/taste/): pure fluid, no shapes
drawn over it (10 Dec: "looks like there's sprites drawn over the fluid sim
and it's ugly"); "the smoke movement is way too fast within the cloud"
(10 Dec); the fluid smoke chosen as the house style on 9 Dec ("subtle
changes in density... way more volumetric and alive").

## What exists now (measured or read from the code, commit bb11ccf)

Three separate fluids in game/src, each with its own grid, clock and drawing,
none able to act on another:

| fluid | file | grid | step | used by |
|---|---|---|---|---|
| plume (blast clouds, ion column, the shared dust fluid's patches) | plume.rs (2,160 lines) | one grid per plume, 240 cells along its longer side, cells sized to its reach | 0.05 game s (20 a second), stepped in background jobs of 1-3 steps; half rate off screen; past 1 s behind it restarts from now | cine.rs (blast clouds), ion.rs, dustplume.rs (fissure, vents, base surge dust) |
| air-blast dust and base surge | flow.rs (750 lines) | one grid per surge, 200 cells along its longer side (341 m cells at 10 Mt) | 1/30 game s, painted off the frame | drones.rs |
| shared core | fluid.rs (340 lines) | sampling, advection, vorticity, walls | | both |

- Since this morning both are drawn by the graphics card from a picture
  painted once a step, moved along the step's wind between steps
  (fluidpic.rs).
- Clock, 10 kt conventional, 25 s, measured frame by frame (DFT_FLUIDCLOCK):
  the picture changes on one frame in three (a step every 50 ms on a 60 Hz
  screen); over each second the smoke advances 0.98-1.04 game seconds;
  it trails the game by 0.03-0.07 s. In the 10 Mt close scene this morning
  the lag reached 0.22-0.31 s, made up in bursts of up to three steps.
- What moves the smoke now: its own buoyancy (LIFT 13, heat), dust weight
  (WEIGHT 3.5, settle), drag, vorticity confinement (CURL 3.2), a body wind
  growing with height (WIND_1KM 10 m/s), the air's eddies for break-up
  (AIR_EPS 0.0043 m²/s³, four times a real day's on today's lever), a
  thermal's own churn (CHURN, a share of its rise speed), Hill's-vortex roll
  (ROLL 0.4) for blast clouds, sources poured in, and molten chunks of an
  ion beam stirring its own plume (`stir`).
- What does not: shock fronts and air blasts of other explosions; drones,
  ships and thrown rock passing through; one plume's smoke on another's;
  the air dust (flow.rs) on any plume, or the reverse.

## The proposal

### 1. One fluid, one module: `game/src/smoke/`

A single smoke simulation for the whole visible world, replacing plume.rs,
flow.rs and dustplume.rs's grids. Every source of smoke and every thing
that pushes air goes through one interface. Visual only (not in the
simulation's replays), as the present fluids are.

### 2. On the graphics card, at a fixed step

- Simulated on the graphics card in compute passes (wgpu through Bevy's
  render graph), every frame.
- A fixed step of 1/60 game second: at 1x one step a frame; at 2x two; in
  slow motion fewer, the picture moved on between them as now. Never a
  longer step, never a skipped one: at 60 Hz on the card a step is cheap
  enough that it never falls behind (budget below), so the smoke's speed is
  the game's speed at every moment.
- Fields per cell: wind (2), heat, and smoke as mass per area of a few kinds
  (rock dust, soot, steam/condensation, the ion's vapour), each with its own
  colour and weight; a carried texture coordinate for its grain (as the
  present `grain`); the ground's walls as a mask.

### 3. One world grid at three scales (a clipmap)

- Three nested square grids round the camera, each 256 x 256 cells, each
  four times the cell of the one inside it: at 2 m a pixel close in,
  cells of about 4, 16 and 64 m, so the inner covers 1 km, the outer 16 km.
  Cell sizes follow the zoom in powers of two.
- Each level holds the whole fluid at its scale; finer levels are restricted
  into coarser each step and coarser ones fill a finer level's border, so
  smoke leaving the view keeps living at coarse scale and comes back when
  the camera does. Panning shifts the grids by whole cells (wrapped
  addressing), nothing is copied.
- Off the outer level (beyond 8 km from the camera's middle) smoke is not
  simulated: a cloud there is kept as a few numbers (where, how big, how
  much, its age) and is put back into the grid as a source when the camera
  comes near (the present fluids drop such smoke).

### 4. The step

Per level, per step: add forces; advect wind and everything carried
(semi-Lagrangian with a MacCormack correction, so fine detail survives);
buoyancy from heat, weight from dust (settling); vorticity confinement;
pressure projection (Jacobi or multigrid, 40-60 sweeps on 256²) so the air
neither piles up nor empties; walls from the ground; cooling, mixing into
the air (turbulent diffusion), and dust falling out. All in SI units
(m, s, kg), so a cloud's speeds are a real cloud's at the lever's real end.

### 5. Everything acts on it through one interface

Each frame any system can add, in world coordinates and game time:

- **source**: smoke, heat and a velocity poured in over a radius (blast
  clouds, vents, fissures, the ion mouth, dust a slide raises, fires);
- **pulse**: a ring travelling outward from a point with a speed, a
  thickness and an overpressure history (the sim's `AirFront` for every
  blast: the positive phase pushes smoke out, the negative phase pulls it
  back; the ion's air channel; a kinetic strike's arrival);
- **mover**: a body passing through, as a disc moving from one place to
  another this step with a radius and a drag share: its velocity is given
  to the air it sweeps and a wake is left (drones, ships, flocks in bulk,
  thrown rock, falling ground, the ion beam's chunks);
- **heat**: heat added without smoke (a fireball, molten ground, the beam);
- **wind**: the body's own wind, growing with height (as now).

Every effect we add later uses these five, so it acts on all smoke, and
all smoke acts on all smoke, with no pairing code.

### 6. Scale: how fast smoke turns over

The present inner speeds are set as shares of a cloud's rise speed
(CHURN 0.15, ROLL 0.4). Proposed: no set churn or roll at all. The fluid's
own buoyancy and vorticity make them, and how fast a cloud of size L turns
over follows from its buoyancy (velocity ~ sqrt(g' L)) and the cell size.
Real reference numbers to be checked against film before tuning: the
lever's `smoke_churn`, `smoke_stir` and `smoke_wind` parts kept as
multipliers on the forces, not on drawn motion.

### 7. Drawing

On the graphics card, from the fields directly, every frame: the world's
1 m blocks at the screen's grain, colour from a palette texture per smoke
kind (FIRE, DUST, SOOT, FUME, STEAM) by heat and amount, opacity in quarter
steps, dither keyed to a hash of the world block, light from above by a
vertical pass through the smoke's own density (as `sky_light` now), and the
one lighting engine's light field (fx::LightField) taken as a texture. The
art rules of docs/art-style.md in one shader.

### 8. Cost (budget, to be measured)

Three levels x 65,536 cells, about 60 passes a step (40-60 of them the
pressure solve): some 12 million cell updates a step, a few hundred
thousand per pass. The card here does one frame's present passes in 1.5 ms
(DFT_GPUTIME, 10 Mt close). Target: the whole smoke step under 1.5 ms of
card time at 1x, drawing under 0.5 ms; the processor's share (building the
force list, uploading wall changes) under 0.5 ms.

### 9. Order of work

1. The module with sources, its steps and its drawing, behind a switch
   (`smoke_v2`); the ion plume moved onto it first (the most churn, the
   best-known look), films side by side with the present one.
2. Pulses from every blast's air front; blast clouds and vents moved on.
3. Movers: flocks and drones, thrown rock, falling ground.
4. The air-blast dust and base surge moved on (flow.rs gone).
5. Off-view clouds kept as numbers.
6. Critics on the films; the switch on by default; plume.rs, flow.rs and
   dustplume.rs's fluids removed.
