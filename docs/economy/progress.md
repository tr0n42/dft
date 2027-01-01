# The 100-hour playthrough: progress

Benjamin's brief (31 Dec 2026) and rulings: docs/claude-memory/playthrough-100h.md.
The design: docs/design/progression-100h.md. This file is the status: what's done, what's
running, what's next. Read it first after a break.

## Where it stands (31 Dec, evening)

**The fast model.** It lives in src/progression/, data/progression.toml and bin playthrough. It
plays a 100-hour playthrough in a few seconds, fitted to the full simulation after the hauler fix
(out/cal-1..3: 77 runs, rms 30%).

The curve now (stage prices x2.6, galaxy bonus 0.1 a decade, the swarm keeping today's game across
a reset; 5 seeds each, docs/economy/levers-2026-12-31.md):

| player | win | reset |
|---|---|---|
| cruise (every AI module) | 80 h | 66 h |
| optimizer (bold bodies) | 88 h | 71 h |
| engaged | 90 h | 74 h |
| gambler (every spare core on the lottery) | 109 h | 87 h |
| hands-off (no choices) | 159 h | 129 h |
| casual (safe bodies) | 186 h | 156 h |

- The reset pays: never resetting, the engaged player wins at 128 h (earlier sweep, 97 with it).
- The lottery, used with spare cores, saves about 13% (97 h against 111 h with no spins). Spending
  every core on it starves the Forge.
- Specialising: 71 h (MATTER) to 189 h (DEPTH), so it is not balanced yet. LOCUST TIDE is the
  capstone nearly every player takes.
- What moves the hours most (engaged, halved / doubled): depth 250 / 71; mass prices 79 / 162; core
  prices 85 / 169; mining x0.7 / x1.4 145 / 75; stage prices x0.5 / x2 71 / 188. The run tree's
  costs and the research choices matter little (92-104 h).

**Cruise in the game.** `cruise.bat`; the AUTO switches on the run tree page and in the city.
The run tree's AI is Sim::auto_research_weights, the Forge's is Master::auto_shop and the
survey's is targets::auto_pick. Checked off screen: after tutorial 0 the swarm bought its first
upgrade and sent itself to its next body.

## Done
- 31 Dec: rulings recorded; yesterday's commits pushed; today's pushed at 19:05.
- 31 Dec: a small furnace from the first pebble (6 kg/s). Pebbles 2-6 now research 1-2 levels each.
- 31 Dec: a hauler lifts early when the swarm has nothing to build from (every run after HAULERS
  had lost ~10 minutes at its start).
- 31 Dec: the ladder's --trace, energy by source and use, --research auto|smart.
- 31 Dec: the fast model and its players; the sweeps; cruise in the game.

## Running
- The game-flow critic on the design (docs/critiques/2026-12-31-progression-100h/).

## Next
1. The critic's review: save it word for word, answer it, put its ideas in the ledger.
2. Balance the capstones and specialising (DEPTH and SWARM specialists are slow; LOCUST TIDE is
   taken by nearly every player).
3. Narrow hands-off and casual toward ~1.5x an engaged player (today 1.8x and 2.1x), if Benjamin
   wants that.
4. The game: per-playthrough statistics on the Archive page; a lottery placeholder in the game (the
   model's: wins permanent for the galaxy, at most 25% off a run).
5. The dev log entry for the day.

## Lessons from tuning (31 Dec)
- Bodies are 2D slices: a body's mass goes with r^2. The 64,000 km win world is 2.2e19 kg.
- Once growth is exponential (THE HERD), a body's size barely matters. The late game has to be
  bound by reach, where the needed capability grows with the radius; so the late meta tree's
  effects are budgeted (about x135 in mining x depth x density from stage 3 to 8).
- New nodes are priced by stage (a typical body's mass there), and levelled nodes run on for ever,
  so prices stay on the curve and the tree never runs dry.
- In-run research that multiplies mining in three branches ran away (x30 a run); each branch now
  eases one number.
- Remote sites are a share of the main run's haul (as separate runs they brought 10x it).
- The survey sizes its offers to what the swarm can eat in 30 minutes, so a cautious player still
  moves on.
- A new galaxy that re-plays today's early game as slowly as the first time doesn't pay; keeping
  today's game's nodes does.
- The cutters pay their running costs from their own cargo; a run's growth is bound by energy for
  building.
