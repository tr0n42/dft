# Proposal: the energy creature (energy storage as one expandable creature)

Stage: design. Nothing built.

## Benjamin's words (20 Dec 2026, in order)
> "I think we should have a storage cap that is upgradeable via the tech tree. I also think we need a procgen system
> that allows us to build ships of varying capacity, kind of like we did with the mass storage ships."

Shown the art director's three directions for energy storage (docs/art-direction/2026-12-20-energy-storage/direction.md:
Replete Comb recommended, Volta's Pile, the Siphonophore):
> "i like 3 actually. why don't we make an exppandable creature that acts as the status for our current power
> situation, engorged when storage is full and anemic when empty. all power-based couriers emanate from it's
> hatcheries. give power several types of density, which will also be an upgrade path. each is a color and lighting
> based on it's origin following each tech level of the accumulator. I'd imagine it floating above the swarm. my
> concern is about distribution on larger planets. should it have a colony of intermediate and fast children that
> deliver power to remote places, connected by orbital umbilicals so the whole thing grows as another biomechanical
> feature along with the swarm?"

> "remember there will be a number of accumulators later on."

> "also the general rule for power is that it's a delta and storage so we don't need to track every power cell
> movement. you're right that it's picture only."

## The proposal
- **The mother.** One creature floating above the mother swarm. Its body is the reserve's gauge: engorged at a full
  reserve, anemic at an empty one. Growing it costs mass; its size is its capacity.
- **Density.** Capacity = the creature's size × the density of the power in it. Each Accumulator tier (Furnace,
  Fission, Fusion, Antimatter, Black hole) unlocks a denser kind of power with its own colour and light, taken from its
  origin. Density is an upgrade path; the storage cap rises with size and density.
- **Relays (intermediate children).** One hangs over each Accumulator, and more bud over the swarm as it spreads. Each
  Accumulator's couriers rise into its relay; every power courier hatches from the creature's hatcheries (the mother's
  or a relay's). Each relay glows in its source's colour; the mother holds the mix.
- **Umbilicals.** Orbital umbilicals join the relays to the mother and to each other; pulses of light travel along them
  where power flows. On a large planet covered by the swarm the colony closes into a ring round it.
- **Runners (fast children).** Untethered; they carry power to a sudden demand far from any relay and fold back into
  the nearest relay.
- **Picture only.** In the simulation power stays one delta (made minus spent) and one store (the reserve against its
  cap). Relays, umbilicals, pulses, runners and couriers are drawn from those numbers (which Accumulator makes what,
  where the swarm spends) and change none of them.

## Facts about energy today
- The reserve is `Swarm::energy` against `grid.cap`; the cap is `energy_ships × ship_e` (src/units/accumulator.rs,
  `energy_ships_work`). data/economy.toml [energy]: ship_e 25,000 E; start_ships 2 (starting cap 50,000 E), filled to
  80%; build_when_full_s 30; ship_mass 400,000 kg; max_ships 48.
- A ship is built when one second of an awake Accumulator's burn would overflow the reserve, with fuel there to burn,
  for 30 s, and the swarm has the mass. Tutorial body (2 km), 1,200 s: 27 ships, reserve within 1% of its cap, 281 t
  of fuel burnt (tests/swarm.rs the_accumulator_feeds_the_swarm). The dev planet (25 km radius) at 600 s: reserve 9 of
  50,000 E, delta -50 E/s, no ship built.
- Each landed Accumulator burns `burn_kg_per_s` (500 kg/s × its device's factor) of fuel from the bunker into the
  reserve as far as it has room (accumulator.rs). Its hopper, buffer and couriers are its picture.
- The ships are drawn in game/src/energy_art.rs (`ship_vox_at`, `draw_ships`: 64 × 26 m, baked at 9 fill states, up
  to 64 in a line 92 m apart at the swarm's middle). The save keeps the ship count and build times.
- Up to 16 Accumulators can be on a body (the testbed's drop). Bodies run from a few km to 30 km in radius
  (data/bodies).
- The mass storage ships: game/src/storage.rs (designed from capacity and seed, in lanes; drawn only in the game).
- The swarm is ruled cellular (Benjamin, 13 Dec; docs/critiques/taste).
