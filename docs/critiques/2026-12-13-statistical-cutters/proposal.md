# Proposal: cutters as a statistical flock with staged actors, real only when touched (13 Dec 2026)

Benjamin, 13 Dec 2026:

> "could we model cutters in such a way that they only become "real" when
> they are eligible to be affected by something in the game like cave-ins,
> moving from surface block to surface block, and becoming real if they were
> to be affected or affect some other kind of system like explosions and
> smoke? While my initial adherence to reality and physical presence for
> each cutter seemed good at the time, the scale of the game could benefit
> from cutters acting as visual representations of statistical systems while
> interacting with game physics only when it's applicable. I'm thinking back
> to a devlog from Kingmakers (still in development) where soldiers are just
> graphical representations of a simulation but become real when eligible to
> interact with the player or some other system. So instead of constantly
> wasting cpu cycles rectifying the far zoom LOD for cutters to what they're
> actually doing, can we workflow a replacement system that lets them be a
> series of graphical flocks that only really has contantly updating logic if
> an event happens to them? For example, we can estimae drone deaths from
> power starvation per minute. what if instead of tracking heat/power/
> contents, we modeled all that in a statistical system then picked the most
> likely cutters to have an effect placed upon them then play out that
> death/overheat/drop off/etc for a random displayed cutter? Since cutters
> will absolutely be the highest unit count in the game by a factor of 1000s,
> we need a way to make them beautiful, appearing to be efficient, and their
> full lifecycles dispalyed but with a little more of that cheating mechanism
> we just implemented for flock transferrence."

Earlier the same day: "I have no problem with simulating things with loose
accuracy as long at the visuals are compelling enough to mask the shortcuts
... the same outcome without the cycles dedicated to per-meter or per-drone
accuracy".

## What there is now

- **Near the camera** (the focus: the screen and half a screen round it,
  zoomed in to 2 m a pixel or closer), every cutter is an entity
  (src/units/cutter.rs, `Drone`): a phase (idle, out, home, waiting), a
  hold, energy tank, heat, wear, a dock; one event per cell cut; one work
  search per trip. The game draws each from its flight leg (`Leg`), sent
  whenever it changes.
- **Out of the focus**, a flock's cutters do "far trips" (a whole trip
  worked out at once; cells taken at its start).
- **Far from the camera** (past FAR_BUDGET cutters, about 100k), whole
  sectors fold into a count (src/units/far.rs): a sector's level comes down
  every few seconds by what that many cutters would cut; the cut is
  delivered at once.
- Measured today (living world, 1.5M cutters asked, 10x): the simulation
  costs 40-55 ms a game second whole-planet; at mid zoom it falls to 4-6x on
  sand and heat, not cutters; the game draws 40-130k flown cutters at 1-3 ms
  a frame with each drone's route planned once.

## The proposal: three layers

### 1. The flock as the simulation (no cutter entities)
Each flock holds counts and pools, not cutters:
- **Counts by stage:** at the face, flying out, flying home, waiting at a
  drop-off point, resting in the mother swarm. Stage times come from the
  flock's own numbers (its field's mean way to the face and to its points,
  the dig time of what it cuts, flight speed), so the counts move between
  stages as flows.
- **The face:** the flock still cuts real cells, one at a time, at its
  rate: each second it takes the next cells from the same work search as
  today (best first, chain_m apart), as many as `at the face / dig time`
  allows, booking each whole cell (mass, ledger, the world store) exactly as
  `cut_at` does. A cell is **scheduled** a few seconds ahead (its cut time
  known), so the screen can stage a cutter arriving for it.
- **Pools, not per-cutter state:** the hold in transit (kg by material, as
  `transit` is now), energy (spent at the flock's rate, starvation when the
  pool runs dry), heat (the face's temperature against the cutters'
  limits), wear (age structure as a few cohorts). Each gives a **hazard
  rate** (deaths a second: worn out, starved, melted, swallowed lava), and
  deaths are drawn from it deterministically (seeded by flock and tick), so
  replays match.
- **Deliveries:** loads reach the flock's hauler as a flow at the home
  stage's rate; haulers stay entities (they are few and seen).
- **Moves between flocks, splits, merges, the pool:** counts moved (as
  today's moves are instant), shown by stand-ins and couriers (as built).
- The far field (far.rs) becomes the same model at a coarser grain (a
  sector instead of a face), so the two hand over without unfolding
  entities.

### 2. Staged actors (the screen only)
The game keeps a set of **actors** for each flock in view: as many as its
counts (capped by how many can show at that zoom), each a scripted
lifecycle: wait in the cloud by the hauler, fly out along the field, bite
a cell, fly home with its cargo cell showing, hand over, rejoin the cloud.
- **Choreography:** each scheduled cell is given to an actor that can reach
  it in time (the nearest idle one), flown to arrive as the cell goes; the
  chips play then (they already only play on real arrivals).
- **Counts kept honest:** the number of actors in each stage follows the
  flock's counts; extra actors join or leave in the cloud (the dense part),
  as the stand-ins do.
- **Events played on actors:** a death drawn in the simulation (starved,
  worn, melted) is played by an actor of that flock in that stage (the
  likeliest: one at the face for a melt, one flying home for starvation):
  its light dies, it falls as scrap where the simulation puts the scrap
  (the simulation picks the cell from the flock's spread, not a cutter).
- Smoke stirring, shoves, formations: actors only (they already are
  drawing-only).

### 3. Becoming real (promotion)
An actor or a share of a flock becomes **real** (an entity with position,
velocity and hold, as `Drone` is now) only while something in the
simulation can touch it, and drops back to the count after:
- **Blasts and their fronts:** the cutters inside the radius at that
  instant: the count in each stage times the share of that stage's space
  the blast covers (from the flock's field: how much of the way out lies
  inside it). That many are real for the blast: killed, thrown, or burned
  by the same rules as today, and the screen picks that many actors there
  to play it.
- **Cave-ins, slides, lava reaching the face:** the same, with the
  cutters at the face over the moving cells.
- **Cutting itself stays statistical:** a cell is cut by the flock, not by a
  cutter; an actor only shows it.
Outside such events no per-cutter logic runs anywhere.

## What it should save
Per cutter per second today: about one event a trip (out, cut, home), a
search a trip, heat and energy book-keeping, a leg sent to the game. After:
per flock per second a handful of flows and the cells it cuts; per event, the
promoted cutters. The cost should scale with flocks and cells cut, not
cutters, so the same 15x at any count; the screen's actors are capped by
what shows.

## What could go wrong (asked of the critics)
- Cut timing: actors must reach scheduled cells on time without zipping
  (today's lesson).
- Statistics against what is seen: a flock of 300 shows 300 actors close up;
  stage counts must stay believable when zooming in on a busy face.
- Mass: whole cells, kg pools and deaths with their scrap must balance
  exactly (the books tests).
- Replays: everything drawn from seeded hashes and flows, no machine timing.
- Scope: cutter.rs (about 1,500 lines), the cutter parts of swarm.rs and
  far.rs, the game's drone drawing (legs become actors), the units that use
  cutter crews (tunneler, heat sink), the tests.
