## Game-flow critic: tutorial 0, how the swarm builds and how the run ends

**Leverage:** rich. The director's new limits, the cost growth per cutter, cargo ship size and drop-off points are all run-tree levers already, and the sweep shows which ones bite. But most of today's tree barely moves the clock. Nearly every set lands at 35-41 min, and you said two runs of the same set differ by about 2 min.

**Theme:** On theme. The body is 97-99% eaten in every set (sweep.csv `eaten`). The exit is the swarm eating its own fleet: hulls go back into its mass (exit.rs:113-117). Missing piece: the breakdown counts *down* ships ("SHIPS LEFT 33", end.png 1837 s). It should count *up* the mass the swarm takes back, so the last thing the player sees is the swarm eating.

### Levers found
1. **Cutter cost growth** (`harvester.energy_cost_growth`, swarm.rs:4186; economy.toml:32 has it at 1.0). Kind: in-run (Swarm > Brood) and meta. This is the gate your 23 Dec ruling ("cost is the gate, not a cap") allows for units. It is the best row in the sweep: growth-1.0002 takes 37.25 min (baseline 37.3) with peak cutters down from 8,749 to 5,739 and haulers built down from 231 to 188. What the player sees: the ring thickens as the growth is lowered. Ladder: 1.0003 → 1.0002 → 1.00015 → 1.0001.
2. **Drop-off points per flock** (`fleet.max_docks`, fleet.rs:214). Kind: in-run (Hauler > Logistics). This turns the hauler branch from a trap (tutorial-0.md, "Open questions") into a real pick. Share of cutter time spent waiting for a hauler: 36% at 1 point, 19% at 2, 8.5% at 4. With 1 point and Hauling capacity ×3 it is 7.8%, with 56 haulers instead of 231. What the player sees: cutters queuing at one hauler, then more stations opening. Ladder: 1 → 2 → 3 → 4. This builds on the ledger's Logistics idea but runs the ladder up from 1.
3. **Cargo ship size** (`storage.ship_kg`, cargo.rs:63). Kind: in-run (Cargo > Hulls) and meta (hull classes). cargo-x4 cuts ships from 26 to 7 and is the fastest single change (35.1 min). The drawing already sizes a hull by its hold, from 20 kt to 64 times that (game/src/storage.rs:45-46, `design(cap, seed)`).
4. **The core finale.** Kind: in-run (Cutters > Cutting power, late levels). The run spends its last 5 min on the core alone: 2% at 25:04 and 100% at 30:12 on the run clock (whole.png). In tutorial-0.md's words it "takes about its radius times the time to cut a cell, whatever the swarm's size". Cutting power is the only branch that shortens it, which gives the idler a real moment to switch priority when the core is bared.
5. **Exit timing** (`recall_s`, `scrap_s`, `depart_s`). The ledger's Departure drill covers this; one hook is listed below.

### Wouldn't it be cool if...
- **In-run, Keels** (Cargo > Hulls): each new cargo ship is built 1.5x the last. The ship count then grows with the log of the haul, not in step with it. On screen: a staircase of ever-longer hulls, the haul made visible.
- **In-run, Brood pressure** (Swarm): each level lowers the cutter cost growth; a priority pick on Swarm visibly fattens the ring.
- **Meta, Replicator lineage:** a permanent cut to the cutter cost growth, bought with cores. Replication itself gets cheaper from run to run, which is the mandate as progression. Paired with Lean frames, the in-run cut to base cost: base cost matters early in a run, growth matters late.
- **Meta, Cargo keel classes:** bigger hull classes unlocked for good, so bodies 1,000 times the tutorial's don't need thousands of ships.
- **Lottery:**
  - *Small:* +1 drop-off point per flock from the start, or the cutter cost growth -10%.
  - *New behaviour, Carrion rain:* worn-out cutters dive onto the bared core as their last bite, so the swarm's size finally speeds the finale. 15,752 cutters were built against a peak of 8,749, so thousands wear out. It builds on the worn-out recycling in slots.rs. The ledger's "Feeding the hole on purpose" is the nearest idea.
  - *Game changer, Engulf:* once a share of the core's surface is bare, the swarm closes over it and lifts it out whole. The finale is gone, and the core comes home one purity step better.

### Hooks missing now
1. [major] **The director's new orders are hard caps** (`max_cutters`, `max_haulers`, `room_share`; diff to economy.rs `FleetSpec`). This sits between two of your rulings: "unit caps" as run upgrades (upgrade-flow.md, 15 Dec) and "cost is the gate, no caps" (23 Dec). That ruling was about upgrade levels; I'm reading it as covering unit counts too. If the tutorial is tuned on hard caps, every later body needs its own caps retuned. Growth exists only for cutters (swarm.rs:4186, 4458). Keep a cost growth per unit kind in data (haulers, cargo ships) and leave the hard caps for the sweep tool.
2. [minor] **Every cargo ship is built at one size** (cargo.rs:63), and Bulkheads multiplies the total at once (cargo.rs:25). Holds jump with no refit on screen, and the ship count grows in step with body mass. `MAX_SHOWN` is 240 (storage.rs:48), so the big bodies will hit it. Put the size rule in data; `cap_kg` is already kept per ship.
3. [minor] **`SCRAP_S` = 6 s is a code constant** (exit.rs:69), separate from the data's `scrap_s`, so Departure drill can't shorten each breakdown.
4. [minor] **Levers that do nothing here.** The rows for `production.fab_kg_per_s` at 1/4 and 1/16, and for `idle_recycle_s` at 600 and 1800 s, give the same core time and the same build counts as baseline. Lean drives cuts hauler upkeep, which is tiny against a +375 to +605 E/s surplus (whole.png, 1504-1760 s). A priority share spent on these is wasted. Drop-off points could take Lean drives' place in the tutorial.
5. [minor] **Late energy surplus has no sink** that I can see: research is capped at 280 E/s (tutorial-0.toml). Whether it is wasted isn't shown. The ledger's waste-flow hook covers counting it.

### Combos and trade-offs
- Cutters × haulers is a real trade-off only if haulers are sized by load. With 4 points per flock they never run short, so the Hauler branch can't hold cutters back. At 1-2 points, a Cutter priority without hauler capacity piles cutters up waiting: 66% of their time with haulers held to 8 (maxhaul-8). Since today's diff, the director stops building cutters for those already waiting (swarm.rs diff, `waiting`).
- Hauler hold × drop-off points multiply: ×3 hold at 1 point matches 4 points with a quarter of the haulers.
- Cargo size × hull cost: 19 fewer ships save about 152,000 E (8,000 E each, from `hull_e`), which goes to cutters early.
- For the base numbers: low cost growth (1.00015-1.0002), 1-2 points per flock, cargo ×4. That is about c5-s15-g15's shape: 37.2 min, 51 haulers, 7 ships, peak 7,735 cutters. It leaves the Hauler and Cargo branches with visible jobs.

### Confidence
Medium. It rests on sweep.csv, one run per set, with core-time differences inside the stated 2 min noise. I rely on counts and time shares, not times, plus the code cited and two frame sheets. Whether the late energy surplus is wasted is not shown.
