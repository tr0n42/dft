# The 100-hour playthrough: progress

Benjamin's brief (31 Dec 2026) and rulings: docs/claude-memory/playthrough-100h.md.
The design: docs/design/progression-100h.md. This file is the status: what's done, what's
running, what's next. Read it first after a break.

## Where it stands (31 Dec, night)

**The fast model.** It lives in src/progression/, data/progression.toml and bin playthrough. It
plays a 100-hour playthrough in a few seconds, fitted to the full simulation after the hauler fix
(out/cal-1..3: 77 runs, rms 30%).

The curve now (stage prices x3.4, galaxy bonus 0.1 a decade, the swarm keeping today's game across
a reset; 5 seeds each; docs/economy/levers-2026-12-31.md):

| player | win | reset |
|---|---|---|
| cruise (every AI module) | 84 h | 67 h |
| engaged (the reference: no lottery) | 94-96 h | 74 h |
| optimizer (bold bodies) | 96 h | 76 h |
| gambler (every spare core on the lottery) | 106 h | 81 h |
| hands-off (no choices) | 198 h | 132 h |
| casual (safe bodies) | 201 h | 143 h |

- **The reset pays:** never resetting, the engaged player wins at 118 h.
- **Specialising is balanced:** every branch-first player wins between 76 h (HOARD) and 102 h (BROOD).
- **The lottery:** spins take 18-21% off each run, but its cores would otherwise buy upgrades, so
  over the playthrough it's a wash with spare cores (95 h against 96) and slower all-in (106 h).
  Nothing depends on it.
- **What moves the hours most** (engaged; halved / doubled):

  | Lever | Halved | Doubled |
  |---|---|---|
  | depth | 218 h | 72 h |
  | stage prices | 72 h | 158 h |
  | core prices | 75 h | 145 h |
  | mass prices | 83 h | 115 h |
  | run-tree costs | 93 h | 104 h |

  Mining at x0.7 and x1.4: 125 h and 79 h.
- **The model's smart run-tree module** now ranks branches by what a level does for its price, and
  beats even weights slightly (86-88 h against 88-91, 1 Jan). Stage prices went to x4.1 to keep the
  engaged player at 94-97 h. In the full simulation the game's rule is about even with even weights
  (322 min against 327).

**Cruise in the game.** `cruise.bat`; AUTO switches on the run tree page and in the city.
- The run tree's AI is Sim::auto_research_weights, the Forge's is Master::auto_shop and the
  survey's is targets::auto_pick.
- Checked off screen: after tutorial 0 the swarm bought its first upgrade and sent itself on.
- The Archive counts HOURS PLAYED, UPGRADES BOUGHT and RUNS THE SWARM CHOSE.
- The Evolutionary Accelerator (the city's lottery page) is a working placeholder (1 Jan):
  - spins cost core value (20, then x1.25 each; 5 and x1.35 had been far too cheap for the game's
    cores), and 7 in 10 take hold;
  - the mutations take up to 25% off a run, through the cutters' levers;
  - cruise spins with what's spare.

## Done
- 31 Dec: rulings recorded; yesterday's commits pushed; today's pushed at 19:05.
- 31 Dec: a small furnace from the first pebble (6 kg/s). Pebbles 2-6 now research 1-2 levels each.
- 31 Dec: a hauler lifts early when the swarm has nothing to build from (every run after HAULERS
  had lost ~10 minutes at its start).
- 31 Dec: the ladder's --trace, energy by source and use, --research auto|smart.
- 31 Dec: the fast model and its players; the sweeps; cruise in the game.

## Running
- Nothing.

## Checked 1 Jan
- **A 30-minute cruise in the game, off screen.** It played tutorial 0 and a 630 m body by itself
  and was on its way to a third. It bought CUTTER UPGRADES (the Forge needs two whole cores next).
  No errors. The Archive counted 23.7 minutes played. At the old spin price it had spun 14 times by
  its second body; repriced.
- **Players on the x4.1 prices** (3 seeds): cruise 82-83 h, engaged 91-93, optimizer 94-97, gambler
  108-111, hands-off 165-212, casual 191-239.

## Next
1. Benjamin's answers. The questions are in the 31 Dec report; the design doc's open questions
   cover the same ground.
2. A better run-tree rule for the game (the full simulation), like the model's value-per-cost one.
3. Narrow hands-off and casual toward ~1.5x an engaged player (today ~2.1x), if he wants that.
4. Richness and Hearts on the model's bodies once he says how Hearts pay (the critic's hook).
5. A longer cruise (hours, off screen) once Benjamin has tried cruise.bat himself.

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
