Subject: a small start (a 50 m first asteroid, a ladder of small bodies, haulers as the first
unit unlock) and remote sites (RETURN TO SWARM, the idle layer) (design proposal)

How real it is: game design and economy, not a weapon, so it has no row in docs/destructive-toybox.md
"How real each kind is". The bodies are real-world kinds (rubble asteroids), made by the game's
body generator; the swarm and its machines are fiction. Mass is conserved on the swarm's books
(standing rule).

What it is meant to do (quoted, not summarised):
> So I was thinking that starting with a 2 km asteroid is probably a little too much because
> there's not a whole lot to do at the beginning of the game and no real decisions to make. So I
> think we should develop a class of asteroids on the planet generation system to start out with
> something as little as a 50 meter wide asteroid with only cutters returning material back to the
> swarm and haulers get introduced as the first unit upgrade to make cutters a little more
> efficient. So I think we should start out with a 50 meter asteroid with a core, just one core,
> and begin the process of the meta upgrades as being the central focus of the game versus waiting
> for the full upgrade tree to happen on the end game runs. I think this would smooth out the
> starting experience more, while letting players exercise a little bit more agency without
> getting bored staring at something for 15 minutes that does nothing. Another feature I want to
> add is a return to swarm function in the meta tree that allows us to enable the idle game portion
> of this whole program. After a certain point, we should be allowed to return to the swarm and the
> one that's eating the current planet should be able to continue its journey, albeit a little
> more slowly, with a series of upgrades allowing higher efficiency for the secondary mining sites.
> My vision is for players to eventually be able to choose a larger body to start working on and
> gather materials and eventually receive passive income from planets as they're consumed while we
> are working on a more interesting planet or destroying all life or harvesting plant life with a
> purpose.
(Benjamin, 28 Dec 2026)

Proposal: docs/critiques/2026-12-28-small-start/proposal.md

Code: none yet. What exists that it would change or build on:
- the first body and its economy: data/bodies/tutorial-0-1km.toml, data/scenarios/tutorial-0.toml,
  docs/design/tutorial-0.md; the tutorial tool src/bin/tutorial.rs (or wherever `--bin tutorial`
  lives);
- the campaign and its offers: data/campaign.toml, src/targets.rs; the home base and trips:
  game/src/travel.rs, game/src/homeworld.rs, game/src/home.rs, game/src/starmap.rs,
  docs/design/home-base.md;
- the master ledger: src/master.rs (saves/master-swarm.toml);
- the meta tree: data/meta-tree.toml, docs/design/meta-tree.md, docs/design/upgrade-flow.md;
- the run tree and cutter levers: src/units/research.rs, data/economy.toml `[cutter_levers]`;
- the body generator: data/bodies/*.toml (archetypes such as rubble-asteroid), src/spec.rs.

Evidence: none filmed (design stage). The tutorial tool's timings for today's first body are in
docs/design/tutorial-0.md ("Since 24 Dec").

Scope: the whole proposal: the pebble class and its sizes, the cutters-only start, the first runs'
pacing and the order of early meta unlocks, RETURN TO SWARM and its OUTPOSTS branch, how a remote
site's rate and shipments are worked out, offline progress, and the open questions the proposal
lists.
