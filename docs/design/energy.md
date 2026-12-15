# Energy: deltas, producers and consumers, a reserve pool

Benjamin, 15 Dec 2026:

> "Energy is not a cumulative economy like mass is. It's an economy of
> deltas with a usable reserve pool. If you review the old game "Total
> Annihilation" and later "Supreme Commander", it's energy is defined as a
> positive or negative delta with an expandable reserve pool. As long as you
> produce more energy than you consume, you are good. You can produce
> whatever you want. However, if enough damage is done to your energy
> production, you go into the negative and everything you produce starts
> eating the energy debt from your reserve pool. I want energy to work like
> that, with producers and consumers. We don't have the units for that
> implemented but I want the bones to be there. We generate energy from
> specific units both in the swarm and on the ground (heatsink, and more to
> come). This production is offset by drone creation, parts creation,
> maintenance, research, and other end-of-run mechanics I'll define later."

## The bones (built 15 Dec; src/energy.rs, `[energy]` in data/economy.toml)

- **The grid's books.** Every E made is booked to a producer and every E
  spent to a consumer.
  - Producers: mother swarm, processing, heat sinks, cutters' cargo, other.
  - Consumers: upkeep, cutters, haulers, parts, refits, ground units,
    fuser, research, other.
- **Rates.** Each second the grid publishes the rates per producer and per
  consumer, and the delta between them.
- **The reserve pool.** It is capped (`reserve_e`, 50,000 to start). What
  is made beyond the cap is wasted, and the waste is counted.
- **Builds draw over their build time**, as in Total Annihilation:
  - each factory bay asks for its job's cost per second;
  - the fabricator asks for `fab_e_per_kg` for every kg it works on;
  - upkeep asks by the second.
- **Debt.** When the reserve can't pay, demand goes unmet. `stall` is the
  share that was paid, and everything working by the second works only
  that share of the time.
- **Income is digested.** Delivered mass turns into energy over about
  `digest_s` (120 s), a flow rather than a lump at each unloading.
- **The first ground producer is the heat sink.** It makes energy from the
  heat it takes out of magma: cooling it to 300 K, plus the latent heat.
- **The game's Energy window** (top right, under Swarm matter) shows the
  delta, averaged over about 30 s, and the reserve against its cap. Open,
  it shows each producer and consumer, digestion, waste and debt.

## Next

- More producers: reactors, the mother swarm's own collectors.
- Research as a consumer (docs/design/upgrade-flow.md).
- A running draw for each unit, so the energy-reduction lever has
  something to cut.
- Damage to producers, one record per producer.
- Upgrade ideas: docs/design/upgrade-ideas.md.
- Reviews: docs/critiques/2026-12-15-energy/.
