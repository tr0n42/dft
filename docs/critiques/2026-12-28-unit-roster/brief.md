Subject: new drone types, a third tier from the lottery, and a PROVISION meta branch (design proposal)

How real it is: "Invented device | A made-up machine doing real things (real chemistry, real
ground) | Science for the chemistry and the ground. Spectacle for the device | ... the swarm's
machines (cutters, haulers and every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md, "How real each kind is"). The proposal's lottery-only units
(PHAGE, SHEPHERD, GATEMOUTH, THE WORM) have no grade in that table yet.

What it is meant to do (quoted, not summarised):
> "spend some time brainstorming additional unit types to help desconstruct planets more quickly
> while fitting into the ethos of the game's current structure, assuming our upgrade paths are
> relevant. I'd like to add more progression to the game in the form of additional drone types,
> including special ones that can only be procured through the lottery system. I'd suggest we even
> add a third tier to each drone that can only be procured through the lottery system. One thing
> I'd like to point out as far as meta upgrades that will affect future runs is that there should
> be a branch at the base of the meta tree that lets you bring more material back as well as start
> with more material and energy upon entering orbit. Use relevant critics to determine the
> potential efficacy of additional drone types that can even affect logistics, etc. Keep in mind
> that we haven't implemented the factory system of the game but it will simply be a
> representation of the simulation and therefore any logistical drone types would be boons to that
> system that's currently underdeveloped."
(Benjamin, 28 Dec 2026)

Earlier rulings this touches, quoted:
- Elite variants: "Each special unit will get an elite variant that mitigates its weaknesses and
  makes it more efficient, all through the meta tree. when the elite version is unlocked, it is
  buildable at the start of every run so not tech tree dependent." And: "the elite units can be
  won as a shortcut in a research breakthrough on the lottery." (Benjamin, 23 Dec;
  docs/design/meta-tree.md, "Edge cases")
- The hull line: "a rather linear branch ... for new hull types. this allows us to gate content
  based on the unique functionality of each hull" (Benjamin, 23 Dec): sapper, Accumulator,
  tunneler, heat sink, siphon, forester, abductor (docs/design/meta-tree.md).
- Lottery spins cost core samples; outcomes are gated by the hull line, for now (Benjamin,
  23 Dec; docs/design/meta-tree.md, question 11).
- In-run upgrades: no caps, cost is the gate (Benjamin, 23 Dec; meta-tree.md, question 13).
- Couriers "only a picture of the logistics math. Material moves as flows with distance delays"
  (docs/design/ground-units.md, "Couriers").
- Power: "the general rule for power is that it's a delta and storage so we don't need to track
  every power cell movement" (Benjamin, 20 Dec; docs/critiques/taste/gameflow.md).
- "Destruction is our hobby but consumption is our mandate." (Benjamin, 15 Dec)

Proposal: docs/critiques/2026-12-28-unit-roster/proposal.md

Code: none yet. The current state: data/meta-tree.toml (166 ideas), docs/design/meta-tree.md,
docs/design/ground-units.md, docs/design/swarm-production.md, docs/design/upgrade-ideas.md,
data/economy.toml, data/scenarios/tutorial-0.toml, src/bin/tutsweep.rs, src/master.rs
(`apply_overlay`).

Evidence:
- docs/critiques/2026-12-28-unit-roster/evidence/sweep.csv and sweep2.csv: tutorial 0 (the
  1 km asteroid `tutorial-0-1km`, data/scenarios/tutorial-0.toml, none of its stored lever
  options: the tool printed `options []`) played headless by
  src/bin/tutsweep.rs, once per set, to the core's harvest. The sets are in sets.txt and
  sets2.txt, one per line, `name | economy changes`, applied by `apply_overlay` over the
  tutorial's economy. Columns: core_min (run minutes to the core), cutters built and peak,
  out_share / wait_share / dry_share (shares of cutter-seconds out cutting, waiting at a drop-off
  point with a load for a hauler, and in flocks with nothing left to cut; the rest is resting or
  flying down), haulers built, peak, idle share, recycled, cargo ships peak, seconds browned out,
  haul (Mt), share eaten.
- Three baseline runs (sets2: baseline-a; baseline-b and -c with a 0.01% cost change) gave the
  same numbers to the digit: 18.4 min, 12,711 cutters built.
- `production.fab_kg_per_s` at 0.05x, 0.2x and 4x gave the baseline's numbers to the digit.
- Only tutorial 0 was swept. The campaign's bodies (src/bin/economy.rs, 24 runs on 23 Dec,
  docs/critiques/2026-12-23-meta-build/economy-summary.txt) run 26-73 min to the core, median
  48, and haul 0.8-4.4 Mt.

Scope: everything in proposal.md: the ten new units, the five lottery-only units, the third tier
(its rules and the strains named), the PROVISION branch and its sinks, and where each slots in the
tree. Not up for review: the decided rulings quoted above.
