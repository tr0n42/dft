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

## Meta (between runs; swarm and game progression, unlocks)

## Lottery (passive, permanent, special; from +x% to game changers)

## Hooks to keep open

Things the code should keep as data or track per unit, so that a lever
stays possible later.
