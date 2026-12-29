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

## The Accumulator and the energy storage ships (15 Dec)

Benjamin: "a drone called an "Accumulator" that sits low to the ground on
four legs and slowly migrates across the surface of a planet. One is
included and dropped for free with the initial swarm ... It is our main
energy converter ... This way, the swarm only consumes energy and the
accumulator produces it"; "the accumulator's spare energy is containerized in
some form and hauled back to the swarm for storage in energy storage ships."

- **The swarm only consumes.** Processing deliveries makes no energy, and
  the mother swarm's trickle is 0. Producers: Accumulators, heat sinks, and
  the cutters' own cargo burn (booked on both sides).
- **The Accumulator** (src/units/accumulator.rs, game/src/accumulator.rs,
  `[accumulator]` in data/economy.toml):
  - a 200 m four-legged walker, free with the swarm, lowered at landfall;
  - it walks in strides (one foot at a time, solid ground sampled where the
    foot lands, slopes limited) and meanders under the mother swarm;
  - couriers carry fuel down from a bunker: a share of every delivery,
    plus 20 t of carbon and its oxygen it lands with;
  - it burns the fuel into its buffer. The furnace's yield for each element
    comes from the element table's oxide energy, and the oxygen is booked
    with it, as is the exhaust;
  - couriers carry its spare charge up in cells to the ships;
  - devices: furnace, fission, fusion, antimatter (denser cells, no net
    energy), black hole. Tier 0 only for now.
- **Energy storage ships** (game/src/energyships.rs): the reserve's cap is
  theirs (`ship_e` 25,000 each, 2 at landfall, 80% charged). A new one is
  built when the reserve has no room for another cell. Each ship's cells
  light with its own share of the reserve.
- Reviews: docs/critiques/2026-12-15-accumulator/.

## Next

- More producers: reactors, the mother swarm's own collectors.
- Research as a consumer (docs/design/upgrade-flow.md).
- A running draw for each unit, so the energy-reduction lever has
  something to cut.
- Damage to producers, one record per producer.
- Upgrade ideas: docs/design/upgrade-ideas.md.
- Reviews: docs/critiques/2026-12-15-energy/.

## Units (29 Dec 2026)

Benjamin: "come up with a unit of measure (MW?)". One E is a megajoule, so a flow of E a second is
megawatts. Stored energy reads in MJ, GJ or TJ and flows in kW, MW or GW (game/src/power.rs). The
small start's store of 30,000 E is 30 GJ; a cutter costs 50 MJ to build and draws 100 kW working.
