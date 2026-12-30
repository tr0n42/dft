# What was done with the unit agents' shared requests (30 Dec 2026)

The agents' reports: [2026-12-30-hull-reports.md](2026-12-30-hull-reports.md).

## Done

- **Research paid for hulls that weren't there** (all seven agents). `research.rs` level_applies took
  every unknown key as applying, so a hull's branch drew its share from minute 0. A `<kind>_...`
  key now applies only while that hull is out, on order, or has been built this run
  (`hulls.rs` hull_research_live). Tutorial 0 with the tender and sapper branches open
  (paths=0): core 18:40, against 18:36 with neither and 20:14-20:52 before the fix. The tender
  branch now starts at 15:07, when the first tender comes out.
- **A lost cutter's booked cell was never given back** (sapper agent). `slots.rs` slot_lose now
  frees the cell a working trip was headed for, for every loss (blasts, rigs, fire, crushing).
  The burn and crush paths' own releases moved into it; the sapper's workaround is gone.
- **Fissure field through the body's middle divided by zero** (openers agent). `fissure.rs`
  FissureJob::new: no up at the middle, straight up the y axis there.
- **A saved tunneler bound for the core or home loaded as Hard** (deep agent). `platform.rs`
  reads all five aims.
- **Heat sink ordered spares it couldn't launch** (deep agent). `hulls.rs` counts only heat sinks
  at work, plus work waiting.
- **Energy unit** (harvest agent). One E is 4 MJ in the simulation (`per_mj` 0.25 E a MJ; the
  Helios flock and rig lift divide by 4e6 J). The game read it as 1 MJ, so every figure on
  screen was a quarter of the truth. `game/src/power.rs` MJ_PER_E = 4. hullrun and ladder
  print E.

## Not done yet

- far.rs: credit ground a tiller or Maw loosens in a far sector (as sappers do).
- rigs.rs rig_throw: a clump poured from height lands under its start off screen (worked around
  in rig_maw.rs only).
- Cutters crushed by a rig's spoil (the Maw's main cost).
- A per-source harm key for the fracker's fissure blasts.
- hull_launch lands a hull at the busiest flock, not where its useful rule found work.
- Statistical cutters never join a tunneler's shaft staging points.
- A built sapper never goes to a far stall.
- Rigs can't see each other while stepping (tenders and express couriers double up).
- hullrun: a `--tune` flag; the share of time cutters wait at haulers.
- A growth gate for hull builds (only the tunneler and heat sink have one, inside their files).
- Saves: hull orders and the hull book aren't saved, so research on a hull's branch could
  differ after a load.
