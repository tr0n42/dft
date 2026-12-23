# Proposal: the home base between runs, and the full game loop

Benjamin, 23 Dec 2026 (word for word):

> The next concept I'd like to introduce to you is the idea of how progression works. why don't
> we mock up a home base sequence in between rounds. it's a glorified menu pretty much, but it
> should reflect a growing machine megacity. after the swarm leaves it's planet, it uses all its
> energy and a portion of it's mass to create a pulse that sends it into lightspeed. Both will be
> upgradeable, percentage mass consumed and warp factor. The swarm then returns in fast forward
> back home, with the stardate (starting on a year and day randomly chosen by the playthrough
> seed), counting up until the swarm reaches home. This first expedition is only about .1 LY. No
> matter what, the trip should take about 8 seconds. The swarm arrivs back home and joins the
> master swarm. From this swarm, we can click on various buildings and choose to explore game
> statistics, mass totals, meta upgrades, permanant upgrades, and choose our next target. The
> statistics menu just tracks all the important minutia of our game. Come up with a list of
> things to put in there and track them throughout our playthroughs. The Material menu is a lot
> like what we already have, but stylized towards the research menu look and reflecting all
> material gathered across all rounds. Meta upgrades will be a whole project in itself, so just
> put a placeholder there. permanent upgrades will need to be fully designed but that'll be the
> gamba system we talked about before. Planet selection should offer three choices selected
> within a new swarm's ability to process it. I want a thumbnail of the planet, an estimated time
> to completion (accuracy upgradable), a list of the most common elements on the planet that
> aren't the top 5 across all of them (accuracy upgradable and number of elements in the list
> upgradeble), along with an overall difficulty ranking (F,D,C,B,A,S,S+,S++) based on fleet
> upgrades and time to consume. Also, distance to the planet in LY. WHen we choose a plaanet and
> confirm, a new starter swarm is sent out, time passes, and we arrive on the planet to consume
> it. Work on all this so we get a full game loop available. We can then start working on
> upgrades and other units to try and work our way up the planetary scales and leverage all this
> generation we've been building.

Earlier, on the meta game (15 Dec, docs/design/upgrade-flow.md): "Once we finish or leave orbit
from a body, we return to the main swarm, a mass of machines similar to our mother swarms on
planets. The resources we gathered are returned to the main swarm and we get to allocate
resources, including planet cores and special materials, to a meta tree." On the exit (22 Dec):
"we will store the materials collected and add it to our total swarm mass in the meta game.
energy is just lost, presumed consumed in the travel back ... it takes time (at c) to return to
the main swarm. I plan to implement a timeline where once we choose a destination, a loading
screen comes up and advances the years until the swarm reaches its target".

## What exists today

- A run: tutorial 0, a 1 km rubble asteroid with an iron core (data/bodies/tutorial-0-1km.toml,
  data/scenarios/tutorial-0.toml). The run ends when the core is harvested; the exit
  (src/units/exit.rs) recalls the cutters and haulers, breaks the ships down into mass, and the
  mother swarm shrinks to an arc that flies out of orbit ("Gone"). Its haul (about 1,800 kt) and
  the core's value (iron: about 100) go into saves/master-swarm.toml (src/master.rs).
- A run takes about 32-37 minutes of game time on the 1 km body.
- The upgrade tree page (game/src/treepage.rs): a full black screen, nodes drawn in 4 px blocks,
  the game's own block font (DFT Block), terse game-voice copy, details on hover.
- A procedural galaxy sky (game/src/galaxy.rs): a position in a generated galaxy, nebulae,
  clusters; HOME_GALAXY seed.

## What I propose to build

1. **The pulse.** When the swarm is Gone, it spends all its energy and a share of its mass
   (10% to start; the "pulse" upgrade lowers it) on a pulse that throws it to light speed. Warp
   factor 1 is light speed; the warp upgrade raises it (speed = warp^3 x c, the old TV formula).
   Only the return pulse costs the haul; the master swarm launches each new starter swarm.
2. **The trip.** A full black screen for 8 seconds whatever the distance: streaking block stars,
   the route from the planet to home with a moving mark, the distance left in LY, and the
   stardate (YEAR 3127 DAY 214) counting up. The playthrough's first date is drawn from its seed.
   0.1 LY at warp 1 is 36.5 days. Time on the planet is added too.
3. **The home base.** A full-screen picture of the master swarm as a machine megacity, drawn in
   the game's block style, growing with the mass brought home and the runs finished. Five
   buildings are clickable, each opening a full-screen page (Esc returns):
   - **Archive:** the statistics.
   - **Hoard:** every material and element brought home across all runs, drawn like the tree
     page (nodes sized by mass, grouped by class).
   - **Forge:** meta upgrades. A placeholder, except four early upgrades that work now:
     warp factor, pulse efficiency, survey accuracy, survey breadth. Paid with mass and core value.
   - **Wheel:** permanent upgrades, the lottery. A placeholder.
   - **Survey array:** the next target.
4. **Target selection.** Three bodies generated from the playthrough seed and the expedition
   number, each one the starter swarm can eat (today: rubble and carbon-rich asteroids of
   0.8-1.6 km with iron or nickel cores). Each card shows:
   - a thumbnail drawn from the body's own cells;
   - the distance in LY (0.08-0.6 LY);
   - an estimated time to complete, as a range, from a model fitted to headless runs (time
     against the work of digging the whole body); survey accuracy narrows the range and adds
     what the samples know (density, hardness) to a size-only guess;
   - its commonest elements, leaving out the five commonest across all three: found by
     sampling the body, where survey accuracy is the number of samples (few samples, a noisy
     list; unsure entries marked "?") and survey breadth the length of the list (3 to start);
   - a grade, F D C B A S S+ S++, from the estimated time over the fleet's strength (1 today).
   Confirm sends a new starter swarm (its 300 t seed taken from the master swarm's mass), the
   trip screen runs again outward, and the swarm arrives on the new body; its arrival plays.
5. **Statistics tracked** across the playthrough, each run's record kept: expeditions; stardate
   now and at the start; years passed; light-years travelled; warp jumps; mass pulsed away;
   mass eaten (all, biggest haul); cores taken by kind and their value; fastest and slowest
   core; best grade beaten; game time on planets; cutters built, lost (crushed, burned,
   starved, worn out); haulers built; peak cutters; upgrades researched by branch; research
   spent (kg, E); energy made; fuel burnt; energy lost to pulses; brownouts; cargo ships and
   energy barges built and scrapped; materials and elements found; the commonest material; the
   rarest element; bodies visited.
6. **Play** (play.bat): the tutorial first, then the loop for ever. Quitting at home starts at
   home next time. home-base.bat opens the home base straight away, to look at it.

## Not in this proposal

The meta tree itself, the lottery's design, bigger starter swarms, other unit kinds, the
galaxy map between stars (targets are within 1 LY of home, too close to move the sky).
