# Upgrade ideas: the ledger

Ideas for the upgrade trees, collected feature by feature (mostly from the
game-flow critic, `.claude/agents/critic-gameflow.md`), kept here until the
trees take shape. Game flow and the three kinds: docs/design/upgrade-flow.md.
The levers themselves: data/levers.toml.

The game-flow critic reads this file before each review. It builds on the
ideas here and doesn't repeat them.

Each idea has:

- **kind**: in-run, meta or lottery;
- **where**: the branch and set it belongs to;
- **how**: the lever it raises or the behaviour it adds, and what the
  player sees change;
- **from**: the review it came from (docs/critiques/...);
- **status**: idea, liked (Benjamin), built, or dropped (with his words).

Benjamin decides what moves past "idea". The author (Claude) adds ideas
from each review here, and never marks them liked on its own.

## In-run (reset every run; numbers and in-run optimisation)

- **Accumulator branch** (its own branch). Throat raises the burn rate: the maw widens and the stacks pour harder. Omnivory makes "anything else" burn better. Cells raise the buffer and cell size. A priority pick trades growth now for energy. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Ship capacity** (Swarm > grid). Raises `ship_e` and `max_ships`: longer cell banks. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.

- **Grid** (Swarm > grid). Three upgrades in order. Capacitors raise the reserve cap, ×1.5 a tier. Digestion speeds up processing (`digest_s`; processing yield moves here). Trickle raises the mother swarm's own output. On screen, the mother swarm's storage organs swell and glow as the reserve fills. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Speed costs power.** Each thruster tier raises a hauler's running draw, and energy reduction in the same branch pays it back. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Heat sink output and count** (Heat sink > thermal). Raises `power_per_tonne` and `keep`. On screen, its tentacles glow brighter. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.

- **Refit Crews** (Swarm > refit crews). Raises the refit numbers: more refits at once (`per_fleet` 20, 10, 5), faster work (`work_s` 20 down to 5), faster descent. You see more courier strands, and faster ones. A priority pick on Swarm makes Hauler tiers spread faster. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Logistics** (Hauler > after Hauling Capacity). Hold doors (`unload_s`), then a fourth and fifth drop-off point per flock (`max_docks`), and patience (`max_stay_s`). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Carapace** (Hauler). Raises service life (`life_s`). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Event horizon reach** (Accumulator > Containment). The black hole's `pull_m`, `ground_m`, `eat_cells_s` in a ladder (reach 30/40/55 m, cells 6/10/16 a second); its field arcs widen. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Digestion of the hole** (+x%, also lottery). `eat_e_per_kg` 2 -> 20 -> 200; the jets fire more often as it pays more. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Flare cadence and size** (Accumulator > Antimatter). Strikes every 90/60/40 s, 0.01/0.03/0.1 kt: more loose ground for the cutters (each costs its charge). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Zap discipline** (durability). `zap_m` shrinks to 0 over tiers, the gimbal's ribs drawn tighter. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **One more arch, rod or claw** per tier of a device: the upgrade shows on the machine. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Gait** (Accumulator > Legs). `walk_mps`, `step_m`, `roam_m`: walking raises antimatter's strikes, so Legs and Antimatter multiply. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Scavenger gait.** The black hole walks to the spot with the most loose ground (sappers' craters) to vacuum it. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Slag recovery** (furnace). Its drips and pours become a crust the cutters mine back, a share of the burnt mass. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.


## Meta (between runs; swarm and game progression, unlocks)

- **Device tiers.** Meta fits fission, then fusion and the rest; in-run tiers tune each. A new organ grows in its back. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Grazing.** It walks to fuel in the ground (coal seams, sulfur, plants) and eats it with its maw. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Herd.** A second and a third Accumulator, each fitted differently. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Charge goes home.** The ships' charge at launch is the next run's starting fill. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.

- **The swarm is the battery.** Every unit's power cells (the recipes' "stores beamed energy") add to the reserve cap. The reserve grows as the swarm replicates, and a hauler that is lost takes its power with it. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Hunger.** While in debt, the mother swarm burns its own stockpile for energy rather than stopping: a starving swarm eats itself. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Triage.** Choose which consumer is fed first while in debt: a priority choice, which suits an idler. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Mother trickle grows with the mother swarm.** `base_power` scales with how far the mother swarm has grown. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **The Reactor**, a producer to unlock (docs/design/game-design-plan.md). from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.

- **Castes.** The swarm keeps a hauler design per flock instead of one for all: sprinters (agility) for far flocks, barges (hold) for near ones, chosen by trip length. It changes how the swarm plays, not only how fast. Needs a target per hauler (hook below). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Overhaul.** Each refit also renews service life, and couriers break down spent haulers for their mass: the swarm eats its own dead. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Tier ceilings.** The meta tree raises a lever's `max_tier`; this is how meta decides what a run can hold. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Hybrid hearts.** A higher device keeps a lower one's effects (the black hole with antimatter's strikes): the effects are separate data rows. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Feeding the hole on purpose.** Cutters near the end of their life fly into the hole as their last trip. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.


## Lottery (passive, permanent, special; from +x% to game changers)

- **+15% energy per kg from one element**, rolled each run. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Antimatter cells into charges** (new behaviour). The fuser makes sapper charges from its cells, so overflow becomes blasts. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Event horizon** (game changer). The black hole eats anything. At the run's end it drops its singularity into the core: the planet's last flood of energy. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Brood** (game changer). An Accumulator kept full long enough lays a juvenile. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **A silence ladder** (theme). The furnace is loud and the black hole silent. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.

- **+10% reserve cap** (small). from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Blast harvest** (new behaviour). Each sapper blast pays back a share of its yield as energy: destruction feeds the mandate. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Overflow becomes growth** (new behaviour). Energy wasted over a full reserve lengthens the mother swarm. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Cold world** (game changer). Once the mother swarm surrounds a body, it drinks the core's heat, so power grows with how much of the planet has been eaten. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Dark battery** (game changer). The reserve carries over between runs. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Waste is a signal** (theme). Energy wasted is heat given off, which a dark forest notices. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.

- **Head start** (small). Every run starts at hold 1 and agility 1. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Digestion in flight** (new behaviour). Haulers process their load on the way up and arrive with the energy already made: the hold becomes a stomach. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Budding** (game changer). A full top-tier hauler stops at the end of its lift and roots as a new segment of the mother swarm (`mother_kg_per_m`), so every later trip is shorter: the swarm replicates through its own logistics. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Dark hull** (game changer, silence). Biomechanical fins replace the flames, and civilisations don't escalate against haulers: silence as a stat. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Zapped matter is caught** (new behaviour). A zap books its mass into an antimatter cell. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Hawking bloom** (game changer). At the run's end the held hole evaporates in one flash worth all it ate, which the next run starts with as charge. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Feral orbit** (game changer). An antimatter Accumulator throws its strikes at whatever on the surface makes signals: the strike becomes a silencer. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.


## Hooks to keep open

- **Consumers ask at a rate** (E/s), and orders waiting for energy count as asked, so the stall measures real demand. from: docs/critiques/2026-12-15-energy/gameflow.md.
- **A stall per use, in priority order**, so triage is possible. from: docs/critiques/2026-12-15-energy/gameflow.md.
- **A running draw per unit, in the data** (zero today), so energy reduction has something to cut. from: docs/critiques/2026-12-15-energy/gameflow.md.
- **A record per producer** (where it is, what it makes, whether it is alive), so damage to production can be modelled. from: docs/critiques/2026-12-15-energy/gameflow.md.

Things the code should keep as data or track per unit, so that a lever
stays possible later.

- **Tiers as a list per unit**, indexed by its levers.toml rows, not `[u8; 3]` (src/units/hauler.rs). Due when a second unit's levers go live. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **A refit target per hauler**, not one for the whole swarm (`refit_work`'s `want`). Needed for castes. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **Tier = run + meta + lottery, and cap = catalogue + meta extra**, not just the sum of run levels. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **A refit event** (`Happening`), so the camera, the stats and "on refit" effects can react. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **The refit numbers in levers.toml** (Swarm branch). from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **Thrusters: speed barely shortens a trip** (acceleration-limited at tier 2 and up): let speed tiers raise thrust too, or order agility first. For Benjamin. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- Per-device in-run levels in `AccView` (the drawing can't show tiers of arches, rods, claws yet). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- Accumulator rows in data/levers.toml. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- Cell size travelling with the cell, not read from the first Accumulator (mixed devices). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- A "fed" happening for swallows and zaps (camera, stats, on-swallow effects). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- Overflow (eaten with the buffer full) counted as a waste flow. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
