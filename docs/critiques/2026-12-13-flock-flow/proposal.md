# Proposal: flock flow, the cutters moving as a fluid (13 Dec 2026)

Benjamin, 13 Dec 2026, at night: "implement a flock flow system that can bolt
onto the statistical model that lets us treat the cutters much like a fluid
system, meaning we can establish flows and effects near things like jagged
terrain, other machines, and motion driven much like flocks of birds. While
these may be ravenous locusts they are still machines and applying the beauty
of mathematics in their motion establishes the dichotomy of the destructive
elegance of our centerpiece for the game itself: cutters eating away at a
planet."

Earlier the same day, on cutters: "ravenous insects, locusts would be the
closest thing, but we want some elegance and artistry in their formations
and flight patterns. terrifying elegance with some primal hunger mixed in";
on shortcuts: "I have no problem with simulating things with loose accuracy
as long at the visuals are compelling enough to mask the shortcuts."

## What there is now

- **The simulation (truth).** A slot's trip (src/units/slots.rs) is a list
  of stops with fixed times: leave the hauler at t0, reach cell 1 at
  `arrive`, finish at `done`, hop to the next cells, home at `home_at`. Its
  place at a time (`slot_pos`, used when a blast or slide looks for slots)
  is a straight line between those points.
- **The drawing.** game/src/drones.rs draws a slot by turning its trip into
  a `Leg` and placing it on the flock's flow field's way (src/flow.rs: a
  sweep from the hauler over open 2 m squares; the way is the 8-neighbour
  downhill walk, so it runs in 2 m steps at 0/45/90 degrees), then adds
  `swirl` (a sine weave across the flight, up to 4 m, shared by the flock;
  an elliptical orbit of 4.5-30 m round the drop-off point for the idle,
  on real time; a hover at the cell; a 1.2 m shared sine "flow") and
  `formation` (boids on the screen: cohesion and separation among drones in
  view, up to 3 m). None of these know about rock (an offset may put a
  drone inside the ground) or about machines (drones fly through haulers).
  The drawn place and the simulation's place differ by the way's detours
  plus up to about 37 m (orbit + weave + flow + formation).

## The proposal: a flow layer in the simulation crate, drawn as it is

One pure function, `flock_flow::slot_point(flock, slot, trip, t) -> (pos,
heading)`, used by the simulation (`slot_pos`) and by the game (instead of
leg + swirl + formation for slots). The trip's times stay exactly as the
simulation books them: the flow decides only the path between them and the
speed along it. Its inputs are the flock's flow field, a clearance field,
the machines near the path, and hashes of the slot, its wave and its flock.

### 1. Clearance (the terrain the fluid feels)
When a flock's flow field is built, a second pass (a two-pass chamfer
distance transform over the same 2 m squares, O(squares), the cost of the
sweep again) stores each open square's distance to the nearest rock
(`clear_m`, capped at 40 m). Bilinear between squares.

### 2. Streamlines through the open (the mean flow)
A leg's way (hauler to a cell, cell to cell, cell to hauler) starts from the
field's downhill walk and is relaxed into a smooth curve: a few Laplacian
smoothing passes, each point also pushed up the clearance gradient toward
the middle of the passage (as a stream keeps off the walls of a channel),
never into a point with less clearance than 1.5 m or than it had; then an
arc-length table. Jagged terrain shows up as streams bending smoothly round
spurs and taking the middle of gaps. Worked out once per (field, end cell)
and cached per flock (a few hundred bytes each).

### 3. A tube with lanes (continuity, Poiseuille)
A wave's slots fly in a tube round the streamline. Slot i has a lane u in
[-1, 1]: by its order in the wave (a chevron: the later it left, the further
out) plus a hash. Its sideways offset is u * w(s), where the tube's half
width w(s) = min(W_MAX 6 m, 0.7 * clear_m(s)): streams pinch through gaps and
bloom in the open, never touching rock. Along the tube, speed goes as 1/w(s)
(the same flux through a narrower tube flows faster; clamped to 0.6-1.8x the
cruise), and lanes near the wall go slower than the middle where the passage
is tight (Poiseuille's parabola, factor 1 - 0.5 u^2 scaled by tightness): in
a narrow gap a wave's front bends into an arrowhead. Each slot's time along
its path is re-normalised so it still arrives exactly when the simulation
says.

### 4. Stirring (birds and locusts: curl noise)
On top, a displacement from a divergence-free field (Bridson et al. 2007,
"Curl-noise for procedural fluid flow"): psi(x, t) = ramp(clear_m / D0) *
sum of 3 octaves of smooth noise (scales 60, 25, 10 m, drifting); the
displacement is A * (d psi/dy, -d psi/dx). Divergence-free stirring folds a
stream into murmuration-like ribbons and bulges without bunching it into
clumps or leaving holes (the area of any patch of the flock is kept); the
ramp makes it run along walls, never into them; A grows with clearance
(laminar in tunnels, turbulent in open sky). It fades to zero at both ends of
every leg so cuts and hand-overs happen at the exact cell and hauler. Each
wave also gets its own smooth sideways bulge of the whole tube (amplitude by
clearance), so successive waves take visibly different lines through the
open, squeezed back into the same gap where it is tight.

### 5. Machines in the stream (potential flow round a cylinder)
Haulers (and any other machine of the flock's near the path: sappers,
tunnelers, heat sinks) bend the streams round them like a cylinder in a
flow: a point at distance r < 3R from a machine of radius R is moved out
radially to sqrt(r^2 + R^2) (a smooth one-to-one map of the plane onto the
plane outside the machine: nothing passes through it, streams crowd at its
flanks and close again behind). The hauler a slot is handing over to is
left out over the slot's last 2R. Behind a machine (downstream within 8R),
a Karman vortex street: an alternating sideways sway of frequency f = 0.2 U /
(2R) (the Strouhal number of a cylinder), growing with distance behind it.

### 6. The cloud at the hauler (a vortex)
Idle slots circle their drop-off point as a Lamb-Oseen vortex: a slot at
radius r turns at omega(r) = G / (2 pi r^2) * (1 - exp(-r^2 / rc^2)), so the
inside turns as one and the outside lags. Their starting angles are seeded
in a few clumps; the differential turning shears the clumps into spiral arms
that wind up and are re-seeded slowly (each slot's clump changes on its own
slow hash clock). The cloud is squashed against the ground below it (radius
along local up limited to 0.8 x clearance), on game time (now real time).

### 7. Waves leaving and arriving
A wave lifts from the vortex tangentially (each slot leaves along its
orbit's direction, blended onto its lane over the first 20 m) and arrives
the same way at the face, fanning out from the tube to its own cell over
the last 15 m; the drawn heading is the path's direction (finite difference
of the pure function).

### What it costs and who sees it
- Simulation: the clearance pass per field build (alongside the existing
  sweep, on the same threads); `slot_point` only when an event asks
  (blasts, slides: as now). Nothing per tick.
- Game: per drawn slot per frame, one arc-length lookup, a curl-noise
  evaluation (3 octaves, analytic derivatives), up to a few machines; target
  under 0.5 us a slot (3,000 drawn: 1.5 ms of one core, run on all cores);
  the curves cached per flock; formation (boids) and swirl are no longer
  run for slots.
- Flown cutters (the old model) unchanged.
- The simulation's place for a slot becomes the drawn place (now they differ
  by tens of metres), so a blast kills the slots it is seen to hit.

### Lever
`spectacle_flow` (0.35 default): scales the stirring amplitude and the waves'
bulge (0: laminar streams along the streamlines; 1: big murmuration folds).

### Stages
1. Clearance + streamlines + tube + time re-normalisation; `slot_pos` and
   the game on the same function; tests: arrivals exact, never inside rock,
   the books unchanged.
2. Curl stirring, wave bulges, the vortex cloud, leaving and arriving.
3. Machines in the stream and their wakes; the lever.
