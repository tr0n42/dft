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

- **Refit Crews** (Swarm > refit crews). Raises the refit numbers: more refits at once (`per_fleet` 20, 10, 5), faster work (`work_s` 20 down to 5), faster descent. You see more courier strands, and faster ones. A priority pick on Swarm makes Hauler tiers spread faster. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Logistics** (Hauler > after Hauling Capacity). Hold doors (`unload_s`), then a fourth and fifth drop-off point per flock (`max_docks`), and patience (`max_stay_s`). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Carapace** (Hauler). Raises service life (`life_s`). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.

## Meta (between runs; swarm and game progression, unlocks)

- **Castes.** The swarm keeps a hauler design per flock instead of one for all: sprinters (agility) for far flocks, barges (hold) for near ones, chosen by trip length. It changes how the swarm plays, not only how fast. Needs a target per hauler (hook below). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Overhaul.** Each refit also renews service life, and couriers break down spent haulers for their mass: the swarm eats its own dead. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Tier ceilings.** The meta tree raises a lever's `max_tier`; this is how meta decides what a run can hold. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.

## Lottery (passive, permanent, special; from +x% to game changers)

- **Head start** (small). Every run starts at hold 1 and agility 1. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Digestion in flight** (new behaviour). Haulers process their load on the way up and arrive with the energy already made: the hold becomes a stomach. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Budding** (game changer). A full top-tier hauler stops at the end of its lift and roots as a new segment of the mother swarm (`mother_kg_per_m`), so every later trip is shorter: the swarm replicates through its own logistics. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Dark hull** (game changer, silence). Biomechanical fins replace the flames, and civilisations don't escalate against haulers: silence as a stat. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.

## Hooks to keep open

- **Tiers as a list per unit**, indexed by its levers.toml rows, not `[u8; 3]` (src/units/hauler.rs). Due when a second unit's levers go live. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **A refit target per hauler**, not one for the whole swarm (`refit_work`'s `want`). Needed for castes. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **Tier = run + meta + lottery, and cap = catalogue + meta extra**, not just the sum of run levels. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **A refit event** (`Happening`), so the camera, the stats and "on refit" effects can react. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **The refit numbers in levers.toml** (Swarm branch). from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **Thrusters: speed barely shortens a trip** (acceleration-limited at tier 2 and up): let speed tiers raise thrust too, or order agility first. For Benjamin. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.

Things the code should keep as data or track per unit, so that a lever
stays possible later.
