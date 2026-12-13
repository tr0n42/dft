# Cutters as slots: design v2 (13 Dec 2026, after the design critics)

Benjamin: cutters as "visual representations of statistical systems" that
become real only when something can touch them; "ravenous insects, locusts
... terrifying elegance with some primal hunger". Reviews and answers:
this folder.

## The model
- **A flock** keeps: its slot count N, its trip schedule (sortie waves),
  kg pools by material (holds in flight, at the face, waiting), a heat
  histogram per stage, wear cohorts, its face (the work search's candidate
  cells, as now), its drop-off points and haulers (entities, as now).
- **A slot** (flock f, index i) has no stored state. Its trip is a pure
  function `slot_at(flock, i, t)` -> (stage, position, hold kg, heat bin,
  cell): wave w = phase of i in the flock's sortie pattern; within the trip:
  wait in the cloud, fly out along the field to cell 1, cut, hop to the next
  cells until 90% full, fly home, hand over. Cells come from the flock's
  scheduled cut list (assigned to slots in order when a sortie lifts).
- **The simulation** advances flocks, not slots: each tick it books the cuts
  whose time has come (whole and part cells, exactly as cut_at), hand-overs
  as kg flows into haulers, fuel vented, heat histogram steps, deaths from
  heat thresholds and wear cohorts (scheduled ahead on a slot whose path
  passes the scrap cell), and sortie waves lifting.
- **Events** (blast fronts, slides, lava) evaluate `slot_at` for the slots of
  flocks they reach, in distance shells at the front's arrival; kills and
  throws by today's rules on those slots; scrap and their cargo booked from
  the flock's pools.
- **The game** draws `slot_at` for the slots in view (the same function: no
  legs sent, no plans), with formation and ribbon offsets added on game time
  so the simulation's positions match; chips at cut times; deaths, heat
  glow, power flicker and hold swelling from the slot's state.
- **The far field** becomes a flock model at sector grain (counts and pools,
  no slot detail); a sector comes near by giving its count slots, which
  appear only inside the mother swarm or a hauler's cloud.

## Stages (each measured and filmed before the next)
1. **Slots under today's flocks** (behind a switch, `cutter_model`): flock
   schedule and `slot_at`; cuts booked at slot arrival; holds as flock pools;
   haulers fed by flows; the game draws slots. Old model kept for A/B.
   Measure: sim ms per game second against today on the coverage plan,
   cells cut per minute, the books, a closure test.
2. **Sorties and the locust look**: waves, surges onto the face, competing
   for cells (shoves kept), ribbons; the hand-over (arms reach).
3. **Pools that show**: heat histogram (glow, retreat), fuel vented, power
   flicker, wear cohorts and recycling.
4. **Deaths and events**: scheduled deaths as a beat; blasts, slides and lava
   on slots by distance shells; thrown dead with the survivors.
5. **Far field at flock grain**; stand-ins and joins only inside haulers,
   the mother swarm or dense clusters; remove the entity model.
