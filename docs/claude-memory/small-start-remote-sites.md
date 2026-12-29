---
name: small-start-remote-sites
description: "28 Dec — game starts on a 50 m asteroid (one core, cutters only, haulers the first unit upgrade, meta tree central from run 1); RETURN TO SWARM meta node leaves a body eating on slowly for passive income"
metadata:
  node_type: memory
  type: project
  originSessionId: 86b726a6-c6e2-47db-b4eb-eaf234c2c8c1
  modified: 2026-12-29T00:13:20.714Z
---

Benjamin, 28 Dec 2026, two decisions (proposal and critics in docs/critiques/2026-12-28-small-start/):

1. **A small start.** The 1-2 km first asteroid is "a little too much": nothing to do, no real decisions. A new class of tiny asteroids in the body generator, starting "as little as a 50 meter wide asteroid" with one core, "only cutters returning material back to the swarm", and "haulers get introduced as the first unit upgrade to make cutters a little more efficient". Meta upgrades become "the central focus of the game" from the first run, not something waited on until end-game runs. Goal: agency, no "staring at something for 15 minutes that does nothing".
2. **RETURN TO SWARM** (meta tree): "after a certain point" the player may go back to the swarm while the body being eaten "continue[s] its journey, albeit a little more slowly", with "a series of upgrades allowing higher efficiency for the secondary mining sites". This is the idle portion: choose a larger body, gather, then "receive passive income from planets as they're consumed while we are working on a more interesting planet or destroying all life or harvesting plant life with a purpose".

**Rulings, 28 Dec (after the critics):** the 50 m pebble **replaces** tutorial 0 (the 1 km rock later on the ladder); RETURN TO SWARM opens **after a share eaten** (the core is the site's finale); haulers **head the HULLS line** (15 hulls); offline income is **THE FREIGHTER**, a ship hull that jumps a site's material to the master swarm through a wormhole ("it doesn't take thousands of years to return home"). Its upgrades: concurrent planets harvested, freighter size, freighter speed, and whether Hearts can be retrieved from the core (overrides "never a Heart" for sites). Sites are played headless to a shipment schedule, not estimated (both critics).

**29 Dec, the base economy:** Benjamin: "you should be able to play through the first couple levels (all procgen) without any upgrades whatsoever" with "only non-upgraded cutters going directly to the swarm"; the first swarms "not engulf the entire body but ... sit over the entry point and not grow much in width. we'll star surrounding a body when haulers come into play." Built: economy flags `seed_swarm.cutters_home` / `haulers` / `mother_max_m`, the pebble rungs (data/campaign.toml `[pebble]`, targets.rs `pebble`), data/scenarios/pebble.toml, `--bin firstruns` (the study), game `--pebble <rung>[:n]`.

**Why:** smoother start, early agency, and an idle layer that pays for big bodies.
**How to apply:** design first (critics on the proposal), then build. Remnant swarms must obey [[courier-lifecycle-rule]] (a real share of the run's machines stays; income arrives as real shipments). Related: [[upgrade-flow]], [[cores-and-hearts]], [[home-base-loop]], [[hull-ladder]] (haulers head it).
