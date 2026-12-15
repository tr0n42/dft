# Proposal: the Accumulator and the energy storage ships

Benjamin, 15 Dec 2026 (his words):

> "Implement Energy Storage ships much like mass storage ships. Include a starting pool included in said ships to bring to the planet at landfall. Also implement a drone called an "Accumulator" that sits low to the ground on four legs and slowly migrates across the surface of a planet. One is included and dropped for free with the initial swarm. It meanders around, a lot like the giant turtle walkers from Elden Ring. It is our main energy converter. Couriers run material from the swarm above into it, where it converts matter to energy, complete with a number of procedural devices depicting fossil fuel burning, nuclear power, fusion power, antimatter power, and black hole rotational energy gathering. It will start out churning and burning but evenutally we'll be able to make it more efficient as we go. This will cost mass (starting with the most efficient elements to burn or use in abundance) and give energy. This way, the swarm only consumes energy and the accumulator produces it along with the heatsink. we'll implement the heatsink later but let's build energy storage and the accumulator now. the accumulator should be pretty massive and visible from orbit in some form, even if it's a few pixels."

> "the accumulator's spare energy is containerized in some form and hauled back to the swarm for storage in energy storage ships."

Energy today: docs/design/energy.md, src/energy.rs. The swarm's reserve is capped at 50,000 E. Processing delivered mass makes energy, digested over 120 s. The mother swarm makes 2 E/s. Builds draw their cost over their build time.

## The plan

### Energy flows (simulation)
- **The swarm only consumes.**
  - Processing deliveries no longer makes energy.
  - The mother swarm's trickle goes to 0.
  - Producers: the Accumulator, the heat sink (later), and the cutters burning their own cargo, which is booked on both sides.
- **The loop.**
  - Couriers carry fuel down from the stockpile to the Accumulator.
  - It burns the fuel in its devices, filling its own buffer of charge.
  - Its spare charge is packed into cells, and couriers carry the cells up to the energy storage ships, where the energy enters the swarm's reserve.
  - Nothing is burnt while its buffer is full, and no cells go up while the ships are full, so no mass is wasted.
- **Fuel choice.** It burns the best fuel the stockpile has, scored by energy per kg times the square root of the stock, so a fuel in abundance can beat a rarer, slightly better one.
  - At tier 0 (furnace) it burns carbon, hydrogen and sulfur well, and anything else poorly ("churning and burning").
  - Fuel costs mass: elements leave the stockpile and credited mass is spent.
- **Devices in tiers** (data, `[[accumulator.device]]`): furnace, fission, fusion, antimatter, black hole. Each has the fuels it uses and energy per kg. Tier 0 only for now; upgrades raise the tier later.
- **Walking.** It starts on the ground under the mother swarm and meanders: a new goal every 1-3 minutes, up to about 300 m along the surface, at about 0.3 m/s. It rides the real ground at its four feet, craters and digging included.

### Energy storage ships (simulation)
- The reserve's cap is the ships' total: `ship_e` 25,000 each, 2 at landfall.
- They arrive charged: `start_fill` 0.8 of their capacity is the starting pool. This replaces the start energies.
- When the reserve has been full for 30 s with charge waiting below, the swarm builds another ship, paid in mass, up to `max_ships`.

### Drawing (game)
- **The Accumulator.**
  - A massive four-legged biomechanical walker: about 70 m long, its shell about 25 m high, low on four thick jointed legs.
  - A shell of plates and ribs. A maw at the front takes the fuel couriers.
  - Its devices sit on its back: the furnace stacks with fire and smoke (the sim's own wisps), a fission dome, a fusion torus, an antimatter vessel and a black hole's accretion ring. The ones it has unlocked work; the others aren't fitted.
  - Its legs step in turn, slow and heavy, its feet planted on the ground.
  - Couriers come down to the maw carrying fuel blocks in the fuel's colour, and go up from its back carrying glowing cells.
  - From orbit it is never less than a few pixels: a dark mass with its devices' glow.
- **The energy storage ships.** Drawn like the mass storage ships, in the mother swarm, with banks of cells in place of holds. The cells light in the swarm's light colour with the reserve's fill.
- **The workbench.** The machine viewer gets the Accumulator at each device tier.
