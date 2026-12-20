# Benjamin's pick

**20 Dec 2026:** "I like the colony. let's make it about 75 percent mechanical and 25 percent bio. correct on the ring
following the swarm's growth. accumulators shouldn't be traversing the whole planet earlier than the swarm arrives on
the other pole. if we complete these two rings, then the mass side and energy sides of the economy get a visual
representation. Right respect to the umbilicals, since we're going to have so much of it (gaps are acceptable here,
too), we chould design a system much like normal ships to allow us procedural generation of all connective objects."

So:
- Direction 1, **The Colony** (budding segments along a stem; relays are segments that broke away and stay tethered;
  runners are shed end segments), not the director's mix. The parts of the mix that answer critics' findings and don't
  change the direction carry over (capacity and fill shown apart; each density in whole sacs; activity shown by motion).
- **About 75% mechanical, 25% biological**: machine plates, joints, valves and hatches over a minority of living sac and
  sinew.
- **The ring follows the swarm's growth**, closing only when the swarm has covered the planet; gaps are fine.
- Accumulators don't cross the planet ahead of the swarm (today they roam within the mother swarm's span plus
  `roam_out_m`, src/units/accumulator.rs `acc_walk`), so relays only appear where the swarm is.
- Two rings, one per side of the economy: mass and energy, each shown when complete.
- **Connective objects generated procedurally**, like the storage ships: one generator for every umbilical, tether and
  link, from its span, its flow and a seed, gaps allowed.

On the first prototype (rigid housings in a line, tube umbilicals), 20 Dec: "I'm watching you prototype and I think you need to reconsider the connective segments. they're pretty rigid and I
believe you need to have sacs with distribution nodes on the end with procgen filaments between the sacs and other
functional equipment like nests and distribution centers."
