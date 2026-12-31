# The 100-hour playthrough (design, 31 Dec 2026)

Benjamin, 31 Dec: "I plan on this game being a 100h experience start to finish with the option to
reset around the 60 hours mark (new galaxy). run some sims to determine various runtimes with
various pricing on various levers between the meta tree, in game tech tree, research selections,
etc. I want a highly customizable meta tree with many branches to select from to allow players to
specialize their playthroughs ... a bare rock playthrough being manageable is the best idea I can
come up with right now." His answers the same day are in docs/claude-memory/playthrough-100h.md:
- The win is eating a rock world five times Earth's width (64,000 km) in about an hour.
- The hours are counted with the game running and its speed-ups used.
- A new galaxy at about 60 hours keeps a bonus that makes the next climb faster.
- Capstone points are bought with cores, about a third of the branches' worth.
- The lottery placeholder is worth up to 25% of a run, kept for the galaxy.
- Body offers come in mixed steps.

The model and its numbers: src/progression/, data/progression.toml. A playthrough:
`cargo run --release --bin playthrough -- --profile all --seeds 3` (each a second or more). The
status of the work: docs/economy/progress.md.

## Why a model

The full simulation plays a body cell by cell and takes up to 40 minutes of computer time for a
1.5 km body; it can't play the bodies past a few kilometres at all. The model plays a run in a few
hundred steps, using the same quantities as the game:
- **The swarm:** X kg of it.
- **Mining:** y kg a second per kg of swarm, slowed by hard rock.
- **Energy:** a fixed furnace, plus THE HERD, which grows with the swarm.
- **Building:** e_kg of energy per kg of new swarm.
- **Reach:** how far into the body the swarm can work, which caps how much swarm the body can hold.

Its numbers for today's game are fitted to the full simulation's ladder runs (`--calibrate`,
rms 35-45% over 30 runs from the first pebble to 1.5 km). Past that it is the design the game has
to build towards.

## What shapes the curve

- **Bodies are slices.** The game's bodies are discs 1 m thick, so mass goes with the radius
  squared. The win world is 2.2e19 kg, nine orders of magnitude past a 1.5 km asteroid (2e10).
- **Early on, energy binds.** The furnace makes a fixed power, so the swarm grows steadily and a
  run's length goes with the square root of the body's mass. Furnace upgrades set the pace. This
  is today's game.
- **THE HERD makes growth exponential.** Accumulators built in every run make power grow with the
  swarm. After it, a run's time depends little on the body's size.
- **The late game is bound by reach.** Once the swarm fills everything it can reach, eating time
  goes with radius over (mining x depth x swarm density). So depth is the late lever: the DEPTH
  branch, the class gates, and tunnelers in the run tree.
- **Late effects are budgeted.** From asteroids to giant rocks the needed capability grows about
  x15,000. The meta tree gives about x135 of it; the run tree, capstones, lottery and galaxy bonus
  give the rest. A meta tree that gives more makes the end a rush (it did: moon to giant rock in
  an hour).
- **Prices follow the curve.** New nodes are priced by stage: a stage's typical body mass and core
  value a run, times a weight. Levelled nodes go on for ever, each level half a stage dearer, so
  there is always something to buy. Today's nodes keep their own prices.
- **Bold bodies are harder.** The survey's bold offer is 20% harder rock and its easy offer 15%
  softer (Benjamin: "a larger or much larger planet and associated difficulty"). Offers are sized
  to what the swarm can eat in 30 minutes, so a cautious player still moves on.
- **Two currencies pull different ways.** Mass comes with a body's size; core value grows only
  slowly with size. Many short runs earn cores, big runs earn mass.
- **Remote sites add a share.** Each brings a share of the main run's haul (25%, more with FAR
  SITES); half that for a player who only relaunches them from home.

## The players (AI modules)

Each kind of choice has a plain setting (what a player who makes no choice gets) and an AI module
(src/progression/ai.rs):

| Choice | Plain | AI |
|---|---|---|
| The run tree | every branch alike | the branch that eases what binds now, cheapest first |
| The body | the middle offer | the biggest the survey says takes 25 / 35 / 45 min or less |
| The meta tree | the tree's order, whatever lights up | the advisor: most time saved for the share of the wallet |
| The lottery | no spins | spins with what's spare |
| Remote sites | relaunched from home | relaunched as each finishes |

Profiles: hands-off (all plain), casual (safe picks, lottery), engaged (all AI, a player's pace at
home), optimizer (bold picks), cruise (all AI, the AI's quick stops at home: the self-play).

## Content added in the model (not in the game yet)

- **Body classes past asteroids:** planetoids, moons, planets, super-earths, giant rocks. Each needs
  hulls to eat well; a class missing one reaches a fifth as deep.
- **Power past fire:** THE HERD, then fission, fusion, antimatter and the black hole, each device
  with its cells.
- **Cutter marks:** MK II to VI.
- **Brood:** chambers, lean brood, spawning pools.
- **Depth:** bore lattice, shaft crews, deep lattice, mantle hollowing.
- **Provision:** seed ships, moon holds, world holds.
- **Matter:** conversion.
- **Knowledge:** more paths, game speed 2x to 10x.
- **Voyage:** the freighter, far sites.
- **Hoard:** core salvage.
- **Tending:** tender patterns.
- **Machines:** foundry bays.
- **Capstones:** twelve, one a branch.

## Open questions for Benjamin

1. A hands-off player (no choices at all) wins at about 1.8x an engaged player's time. Is that the
   gap you want?
2. The galaxy bonus (every rate x(1 + 0.25 for each factor of ten of the largest body eaten), the
   starter swarm x10): should anything else carry over (a capstone point, lottery wins)?
3. The game can't play bodies past a few kilometres cell by cell. Planetoids and up need a
   statistical layer (the way slot cutters stand in for flown ones), or the model itself as the
   economy beyond the camera.
