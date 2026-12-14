# Proposal: flock flow v2, one motion for the cutters at every zoom and through every event (14 Dec 2026)

Benjamin, 14 Dec 2026: "review fluid motion mechanics across zoom levels and
across all events for the cutters. analyze them and realize that it looks like
a patchwork model that isn't smooth, with entire groups of cutters
teleporting, swarms moving positions suddenly, and zooming in and out causing
the cutters to re-initialize and appear to do the same thing again ... a
beautiful and terrifying fluid motion with mathematical elegance but
biomechanical flair."

13 Dec 2026 (flock flow v1, docs/critiques/2026-12-13-flock-flow): "treat the
cutters much like a fluid system ... flows and effects near things like jagged
terrain, other machines, and motion driven much like flocks of birds ...
applying the beauty of mathematics in their motion"; cutters as "ravenous
insects, locusts ... terrifying elegance with some primal hunger mixed in".

This replaces the v1 proposal (docs/critiques/2026-12-13-flock-flow/proposal.md).

## What there is now (read from the code, measured)

**Five descriptions of where the cutters are**, each with its own rules:
1. far sectors: a count per kilometre of surface (src/units/far.rs);
2. far trips: a cutter whose flock is outside the camera's "focus" does its
   whole trip in one step and hangs at its last cell (src/units/cutter.rs
   `far_trip`);
3. flown cutters: one leg at a time, inside the focus (the default);
4. slots: trips booked ahead as stops with times (src/units/slots.rs, behind
   `units.slot_cutters`, off);
5. the pool resting in the mother swarm.

**The camera changes the simulation.** `attention`, `focus` and the far
field's `view` are set from the window every frame (game/src/main.rs:672).
Flown cutters inside the focus (zoom at or under 2 m a pixel, the window plus
half each side) work cell by cell; outside it they work by far trips. A flock
that has been in the focus one second is "caught up": every cutter of it out
on a far trip is sent home at once from its cell (`catch_up`,
src/units/cutter.rs:855). Sectors within three windows of the camera closer
than 5 m a pixel are unfolded into flocks at up to 20,000 cutters a second.
Slots do not read the focus.

**Four ways of drawing, switched by zoom** (game/src/drones.rs):
- under 0.6 m a pixel: each cutter's shape, placed on its leg's way through
  its flock's flow field, plus `swirl` (a sine weave, an orbit round the
  drop-off point on real time, a hover) plus `formation` (boids, shoves);
- 0.6 to 4: a 2-pixel mark per screen cell holding any cutter (how many is
  lost), same way and weave, no formation; slots on the straight coarse way
  with no weave, and a whole waiting cloud of slots as one mark;
- 4 to 5: marks, short flights straight;
- 5 and over: no cutter drawn; one grey square per flock.

**Five patches laid over discontinuities**: `Catch` (fly back onto a changed
path), `Ghost` and `Courier` (stand-ins for cutters moved between flocks),
`Blown` (thrown by a blast), `follow` (a hauler drifting after its point),
feeding streams (long drops). Each handles the causes it was written for.

**The ways themselves**: a flock's flow field is an 8-neighbour sweep over
2 m squares from its landing point on the ground; a way is the downhill walk,
so streams run in straight pieces at 0, 45 and 90 degrees, down from the
drop-off point (60 m up) to the field and along it.

**Measured** (the motion audit, game/src/flowaudit.rs, tools/perf/
flowaudit.sh: one cutter in four watched frame to frame while the camera
glides 0.3 -> 1.5 -> 0.3 -> 3 -> 0.3 -> 4.6 -> 8 -> 0.3 m a pixel over one
flock at 1x, Rubble asteroid, 110 s; a jump is over 3 m at over 60 m/s, a pop
is a cutter drawn in the open one frame and not the next):

| | cutter-frames | jumps | pops in the open | pops at zoom steps | pops in clouds | worst jump |
|---|---|---|---|---|---|---|
| flown cutters (default) | 3.77 M | 77,371 (2.0%) | 199 | 5,623 | 621 | 3,047 m |
| slots | 2.56 M | 6,134 (0.24%) | 174 | 2,835 | 1,391 | 244 m |

Held at 3 m a pixel the flown cutters jump in 5% of cutter-frames (far
trips). Stills at each zoom: out/flow-audit/old/ and out/flow-audit/slots/.

## The proposal

### Rules the design is held to
- **R1. The camera never changes the swarm.** Nothing the simulation does to
  a cutter, and nothing in its motion, reads the window. Slots become the
  only cutters (the flown model and its focus are retired when Benjamin calls
  it; until then the flow is built for slots, behind the same switch).
- **R2. One place.** A cutter's place is one function of game time, used at
  every zoom and by the simulation when a blast asks.
- **R3. Nothing teleports.** A drawn cutter's place is continuous in time. It
  appears and disappears only inside something that holds cutters (a hauler,
  the mother swarm) or off the window.
- **R4. Zoom changes resolution only.** The same places drawn as shapes when
  big enough and as dithered blocks of the same matter when not; the amount
  of machine on screen per square metre of world is kept.
- **R5. Events are forces.** A blast front, a hauler leaving, the ground
  changing, a shove, a death push the flow; it bends and recovers. No event
  re-plans the picture.
- **R6. One clock**: game time.

### Layer 1: streamlines by Fermat's principle (simulation crate)
For each flock, a second sweep over its field's open squares solves the
eikonal equation |grad T| = 1 / F (fast marching; the "FM squared" method of
Garrido, Moreno et al. 2006): T is the flying time from the drop-off points,
F the local speed as a share of cruise, 1 in the open and falling toward 0.5
within 6 m of rock (the clearance: a chamfer distance to the nearest square
holding any rock; the field's sky lid is not rock). The sky above the lid is
open: lid squares are seeded with their straight distance to the nearest
drop-off point (Huygens' principle), so T below the lid is the true time
from the point itself. A cutter's way to a cell is the path of steepest
descent of T: the path light would take through a medium that thickens near
rock. It is straight in the open at any angle, bends smoothly round spurs,
takes the middle of gaps, and never touches rock. One field per flock serves
every leg out and home: no per-leg relaxation, nothing cached per leg,
nothing for a blast to fill in. It is a pure function of the ground, built
on the simulation's threads with the existing sweep (only when slots are on).

The simulation books each leg by T (out: T at the cell; home the same), so a
cutter drawn along the path at local speed F x cruise arrives exactly when
the simulation says, without re-timing, and is never drawn faster than
cruise in flight. Hops between cells (within chain_m, 24 m) are an arc
lifted off the face by up to 2 m, booked on the straight distance.

### Layer 2: the place function (simulation crate, pure)
`place(slot, t)` = streamline point + lane + flow terms + cloud term:
- **Lane**: each slot keeps a lane across its wave's tube by hash; the tube's
  half width is 0.6 x clearance, at most 2 m + 0.9 x sqrt(the wave's count)
  (a comet: wide blunt head, lanes spread toward the tail), so streams pinch
  in gaps and bloom in the open.
- **Meander**: the whole stream snakes: a sideways wave of 70 m length
  travelling down the stream over 9 s, amplitude 0.35 x clearance up to 7 m,
  shared by every wave of the flock so successive waves trace the same
  slowly moving river.
- **Density bands**: places along the stream shift by B sin(k s - w t), B
  2.4 m on 30 m bands (density contrast 3:1, no folding since B k = 0.5):
  the stream bunches into dark knots that run toward the face (Procaccini et
  al. 2011 on starlings).
- **The waiting cloud**: Kepler orbits round the drop-off point: each slot on
  its own ellipse (periapsis outside the hauler, apoapsis within
  wait_cloud_m), period by Kepler's third law (9 s at 8 m, about a minute at
  28 m), shells turning opposite ways, the ellipses precessing slowly; the
  cloud squashed against the ground below. Inner cutters whip round the
  hauler, outer ones drift.
- **Leaving and arriving**: the orbit term fades out over the first 25 m of a
  leg out and in over the last 25 m home, so a cutter peels off its orbit
  onto the stream and spirals back into the cloud: its place is continuous
  between waiting and flying.
- **At the face**: it brakes as the rock nears (F), then pounces over its
  last 0.2 s onto its cell with a half-metre overshoot and recoil; cutting,
  it hovers at the cell's open side and bites in and out about three times a
  second.
All terms are bounded and fade so cuts and hand-overs happen at the exact
cell and point; the total sideways offset is clamped to 0.8 x (clearance -
half a cutter - 0.5 m).

### Layer 3: tracers (game, the only state)
Every drawn cutter is a tracer: its drawn place is place(slot, t) + d, where
d is a small offset the game integrates (a damped spring toward zero with a
speed limit). d is the only motion state, kept only for cutters being drawn.
- **Continuity by construction**: if place() moves further in a frame than a
  cutter can fly (its trip changed, its drop-off point moved, its field was
  rebuilt, it was given to another flock, anything not yet thought of), d
  takes up the difference, so the cutter is drawn where it was and flies the
  gap at no more than 1.5 x cruise. This replaces Catch, Ghost, Courier and
  follow.
- **Containers**: a slot that starts being drawn well inside the window, not
  at a hauler or the mother swarm, is first drawn inside the nearest hauler
  of its flock and flies out to its place; one that stops existing is flown
  into the nearest hauler and dropped there (unless the simulation says it
  died: then its death beat). Moves between flocks need no code of their own.
- **Forces on d** (the biomechanical part): a blast front as drawn pushes
  each tracer outward when it passes (the simulation's Push), each a little
  more or less, and the spring brings the stream back together; shoves
  (lunge and knock, as now); separation from neighbours and from haulers'
  drawn bodies (an ellipse along each hauler's axis); a flinch away from a
  death beside it. Up close only; when a cutter is under 2 pixels d is not
  simulated.
The simulation's place for a slot (`slot_pos`: what blasts and slides find)
becomes place(): what is drawn, less d.

### Layer 4: one painter (game)
- A slot is drawn if hash(slot) < f, where f falls smoothly with the number
  of slots in view over a budget (60,000); the sample is nested (zooming out
  only ever removes slots from it) and each drawn one stands for 1/f.
- Cutter 5 pixels or more: its shape (`draw_cutter`, heading from the
  streamline's tangent with hysteresis).
- Smaller: each drawn slot adds its area x 1/f to a grid of 2-pixel blocks;
  a block is drawn in the machine palette when its coverage passes a
  per-block threshold (ordered dither from a hash of the block), with eye
  lights in the swarm's colour on a share of blocks. One cutter is a faint
  speck; a stream is a dark ribbon; density bands read as knots.
- 2 to 5 pixels: a blockout of the shape (body block, eye pixel), cross-
  faded by dither with the coverage blocks.
- The flock squares at 5 m a pixel and over go: the same blocks draw there.
  Far sectors (counts only) keep their marks until the far field is rebuilt
  on slots (not in this proposal).
- A lever part `flow_presence` scales the area a cutter counts for when
  small (real 1, default 2, movie 6).

### What is not in this proposal
- The far field at flock grain for slots (slots do not fold into sectors
  today; a covered Earth needs it).
- Tunneler shafts, catching thrown rock, fuel venting on slots (open from
  the slots build).
- Removing the flown model.

### Lever parts
`flow_meander` (amplitude), `flow_bands` (contrast), `flow_presence`,
`flow_flinch` (blast push on tracers), `flow_shove` (how often).

### Stages, each measured with the motion audit and filmed
1. The eikonal sweep, streamlines, booking by T, `place()`; slot numbers
   that stay with a slot between flocks. Tests: arrivals exact, never in
   rock, books unchanged, dig pace against the 13 Dec figures.
2. Tracers and the one painter for slots at every zoom; the old slot drawing
   and the flock squares removed for slots. Audit target: 0 jumps, 0 pops in
   the open, 0 at zoom steps.
3. The flow terms (meander, bands, cloud orbits, pounce and bite) and the
   forces (blast fronts, shoves, haulers' bodies).
4. Critics on the build; then Benjamin's eye; then the flown model's removal
   is his call.

### Cost (to be measured, not promised)
- Simulation: one more sweep per field build over the same squares
  (estimated 2-3x the present sweep's time); booking unchanged in count.
- Game: place() per drawn slot per frame (a path lookup on a polyline kept
  per trip in view, a few sines), at most 60,000 a frame on all cores.
