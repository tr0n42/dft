# Proposal: an upgradeable energy storage cap, and energy storage ships of varying capacity

## Benjamin's words (20 Dec 2026)

Told that, with power booked by the economy, the swarm built 28 energy storage ships in 20 minutes (2 before):

> "I'm not sure yet. I think we should have a storage cap that is upgradeable via the tech tree. I also think we need a
> procgen system that allows us to build ships of varying capacity, kind of like we did with the mass storage ships.
> let's run another ctiric pass on the accumulator and the storage ships."

## How energy storage works today (facts)

- The reserve's cap is the energy storage ships' total: each holds `ship_e` = 25,000 E (data/economy.toml:244). The swarm
  arrives with `start_ships` = 2, 80% full (245-246).
- A ship more is built when the reserve has been full for `build_when_full_s` = 30 s while an Accumulator has fuel
  waiting to burn, at `ship_mass` = 400,000 kg, up to `max_ships` = 48 (247-249; src/units/accumulator.rs
  `energy_ships_work`). Over 20 minutes on the tutorial body: 28 ships, reserve 700,000 E (tests/swarm.rs
  the_accumulator_feeds_the_swarm).
- The ships are all one design, the director's "honeypot ant" (16 Dec): hard back plates over a membrane that glows and
  stretches as it fills; 64 x 26 m (game/src/energy_art.rs `SW`, `SH`, `ship_vox_at`, `draw_ships`), baked face-on at 9
  fill states, flying in a line at the mother swarm's middle (game/src/drones.rs draw_ships call).
- The mass storage ships (game/src/storage.rs, module notes): "When the stockpile runs past what the storage drones
  already hold, the swarm builds one to take the overflow: a base one for a little, a bigger one for more (up to
  MAX_CAP), each designed for what it carries. So the swarm fills with all kinds of them: long low barges, squat stacks
  of bays, armoured blocks with towers and pods, from a few dozen metres to a couple of hundred." Each is generated from
  its capacity and a seed (docs/critiques/2026-12-13-cutters-haulers/proposal.md:14).

## The proposal

1. **A storage cap** on the energy reserve (how much storage the swarm may build), raised by upgrades in the tech tree.
2. **Energy storage ships generated procedurally**, of varying capacity, as the mass storage ships are: each designed
   from its capacity and a seed.
