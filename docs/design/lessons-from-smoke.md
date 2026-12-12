# Lessons from the smoke module, and the plan to carry them on

12 Dec 2026. Benjamin: "are there any lessons we've learned from the smoke sim
that could be carried into fluid motion in general as well as terrain
deformation? If so, come up with a plan to implement that next." He is
thinking of using the smoke module throughout the game, so it has to be
cheap and adaptable.

## What the smoke module taught us

1. **Measure before cutting.** Guessing was wrong twice in one morning. The
   card's own timers (`DFT_SMOKETIME`) showed the whole smoke step was 0.3 ms
   a frame and 85% of it the pressure solve. Inside the solve, the cost was
   not the arithmetic: it was the card's fixed overhead per job, paid by
   dozens of tiny jobs on the coarse levels. The coarsest 8 x 8 level alone
   (32 jobs) cost more than the three full-size advection jobs together.
   Coarse timing groups also counted the gaps between jobs and gave 0.7 ms.
   Rule: time each stage at the finest grain the tools allow before touching
   anything, and time again after.

2. **Small work, one job.** Every level of 64 cells and under now goes as one
   job (`bottom`), one workgroup walking down and up the levels with
   barriers between. That saved a quarter of the step. Work that changes
   slowly (the sky's light through the smoke, the distance to the ground)
   is redone every few frames or worked out once into a field, not per
   pixel per frame. Sources are listed once per 8 x 8 patch of cells, not
   checked by every cell.

3. **One medium, not one effect each.** Each blast's smoke on its own grid
   meant smoke vanished where it crossed a grid's edge (Benjamin's "breaks to
   either side"), a coarse grid's leftovers stood downrange (the "zoomed in"
   fade), and two clouds never met. One air per cluster of activity, with
   every effect only a *source* into it, fixed all three at once and made
   interactions (a front shoving a standing cloud) free.

4. **Hand over, don't restart.** When the room outgrows a grid, a new grid
   takes the old one's state by a mass-keeping copy on the card
   (`smoke_remap.wgsl`). Several grids merge the same way. No pop, no
   restart, any resolution to any other.

5. **Carry what the matter is with the matter.** Age, colour and how much
   light it stops ride with the mass in flux form: each face carries mass
   times the upwind cell's value per kilogram. Mixing gives true means, and
   nothing is lost or made. Colour comes from the ground it came off.

6. **The event owns its products.** Smoke counts its age from the blast that
   made it, not from when each bit was put in. Rock trailing dust for a
   minute had otherwise kept a cloud young past its promised 60 s. So an
   effect can promise when it ends, and end evenly.

7. **Ask for room from physics, up front.** A blast claims the room its
   cloud will need from Glasstone's figures before any smoke exists, so the
   grid is the right size from the first frame. No reacting to overflow.

8. **Effects in one air draw in one layer.** The smoke drawn behind the
   ground's tiles got the atmosphere's haze painted over it while drones and
   rock in the same air did not. Most of "too transparent" was draw order,
   not physics.

9. **Visual-only may be loose; the simulation may not.** The smoke is
   visual only, so lists built in any order on the card are fine. Anything
   in the simulation must stay deterministic (replays compare hashes), so it
   stays on the processor or goes to the card only in fixed-order,
   fixed-point form.

## Plan: fluid motion

F1. **Retire the processor's fluids onto the smoke module.** Done 12 Dec
    evening (Benjamin: "remove all old smoke and replace it with the new
    entirely"): fluid.rs, plume.rs, dustplume.rs, flow.rs and fluidpic.rs
    removed, the painted clouds and particle smoke with them; every pour
    goes through game/src/smoke/pour.rs. Left: a small readback of coarse
    density for what asked the old plume how thick it was (the ion beam's
    lightning, a laser's line of sight).

F2. **Everything that makes smoke or moves air goes through
    `smoke::source`, `pulse` and `mover`:** lava pools (heat haze, steam where
    lava meets water or ice), the forester's spreading fire (soot), sapper
    and tunneler blasts (already, as blasts), drone exhausts near the view,
    a heat sink's steam. Each is a few lines at the caller.

F3. **Off screen, approximated** (the off-screen rule): grids out of sight
    step at a quarter of the rate, or sleep and decay by formula, and pick
    up when looked at.

F4. **The module made general: "media", not only smoke.** The grid,
    clusters, claims, hand-over, timers and the two drawing halves are not
    smoke-specific. A second medium for liquids on screen (lava and water
    sloshing between the simulation's ticks, a height-and-speed layer over
    the ground, the simulation's liquid cells as sources and walls) would
    reuse all of it. To decide with Benjamin first: the simulation's liquid
    cells are the truth, and a visual layer must never disagree with them
    for long.

## Plan: terrain deformation (the simulation's side)

The bench's largest number is the simulation's slowest step, not anything
drawn: 46-92 ms in the stress scenes, and 140-170 ms in recent logs (at
start-up and at blasts). Lesson 1 first:

T1. **Find where the slow steps go.** `DFT_SLOW=1` already prints any step
    over 100 ms split by part (sandbox, pour, blast, bodies, units). Record
    the split for each stress scene and for start-up. Add finer splits where
    one part dominates, then fix the largest first. The split in recent
    logs points at slot 3 (rigid bodies' physics, and the sandbox's far
    settling) at start-up, and slot 1 (sandbox, pour, blasts) at blasts.
    *Measured 12 Dec (1 Mt, `DFT_SLOW=1`):* two steps over 100 ms. 130 ms
    at start-up (a one-off) and 120 ms 4.2 s before the blast, all in the
    sapper's part: the blast's whole crater worked out ahead in one step
    (by design, "Working ahead of a blast", 1 Dec). The simulation runs on
    its own thread, so neither costs a frame (the bench's frame times are
    clean), and the 0.1 s it falls behind is made up in the countdown. Not
    urgent. Measure again under a swarm, where the units' share grows.

T2. **Small work, one job (lesson 2), on the processor.** Look for the
    processor's equivalent of the card's job overhead: per-cell map lookups,
    a lock taken per row or per cell, a task spawned per small piece. Batch
    them by leaf or by tile.

T3. **Ground moving in bulk as a continuum (lessons 3-5).** pour.rs moves a
    collapse as columns and grains. For big collapses, a mass-keeping flow
    on a grid of columns (depth-averaged granular flow), with what each bit
    of ground is (material and its looks) carried in flux form as the
    smoke's colour is, would move any amount of ground for the same cost and
    keep the beds' look as they pour. Deterministic, on the processor,
    behind a switch, compared against pour.rs on the collapse tests.

T4. **Hand over between levels of detail (lesson 4).** Far ground deformed
    at the coarse level (FarCut) handed to fine cells by a mass-keeping copy
    when looked at, instead of two separate paths that must agree.

T5. **Room and an end, up front (lessons 6-7).** Each crater or slump
    claims its region from the yield before work starts (wake only that,
    plan its work), and promises when it is settled, so nothing is left
    hanging or still settling a minute later.

## Order

1. T1 now (measure the simulation's slow steps), then whichever fix it
   points at.
2. F2 (sources across the game): cheap, visible, and it tests the module's
   cost with many users.
3. F1: done 12 Dec (old smoke removed; the module is the only smoke).
4. T3 prototype behind a switch.
5. F4 only after Benjamin decides how a visual liquid layer may differ from
   the simulation's cells.
