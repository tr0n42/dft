Subject: the Accumulator and the energy storage ships, as drawn (build stage, first graphics pass)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device" (docs/destructive-toybox.md:44).

What it is meant to do (Benjamin, 15 Dec 2026, quoted):
> "Implement Energy Storage ships much like mass storage ships. Include a starting pool included in said ships to bring to the planet at landfall. Also implement a drone called an "Accumulator" that sits low to the ground on four legs and slowly migrates across the surface of a planet. One is included and dropped for free with the initial swarm. It meanders around, a lot like the giant turtle walkers from Elden Ring. It is our main energy converter. Couriers run material from the swarm above into it, where it converts matter to energy, complete with a number of procedural devices depicting fossil fuel burning, nuclear power, fusion power, antimatter power, and black hole rotational energy gathering. ... the accumulator should be pretty massive and visible from orbit in some form, even if it's a few pixels."
> "the accumulator's spare energy is containerized in some form and hauled back to the swarm for storage in energy storage ships."
> Later the same day, on seeing them: "We definitely need graphics passes on the energy units though. they look awful."

The design round's reviews and answer: docs/critiques/2026-12-15-accumulator/ (proposal.md, art.md, cinematic.md, response.md).

Code: game/src/energy_art.rs (the Accumulator's body painting `design`, `pose`, the per-frame `draw` of legs, glow, stacks, heart, couriers; the energy ship's `paint_ship`), game/src/accumulator.rs (its sprite, smoke), game/src/energyships.rs (the ships in the mother swarm), game/src/smoke/pour.rs (`stack`), src/units/accumulator.rs (the simulation: strides, trips).

Evidence (all in out/accumulator-review/):
- Machine viewer (game/src/bin/machineview.rs `anim_png`, the same drawing code): `acc-walk-0.5mpp-8frames.png` (8 frames across one 32 s cycle of four strides, 0.5 m a pixel, flat ground, the camera on its body, its smoke drawn here as soot squares, not the game's fluid smoke), `acc-walk-0.25mpp-4frames.png` (0.25 m a pixel), `acc-tier1..4-0.5mpp-2frames.png` (the heart at device tiers 1 fission, 2 fusion, 3 antimatter, 4 black hole), `ship-build-0.2mpp-8frames.png` (an energy ship built block by block, then its cells lit, 0.2 m a pixel scaled to 5 px a block).
- The game (`game/`, frame-locked off; real-time screenshots ten a second, every sixth kept): `game/film-0001..0055.png` the Accumulator at 0.6 m a pixel about 75-81 s of game time on the dev planet (it lands at 15 s); `film-0061..0115` at 0.25 m a pixel; `film-0121..0157` at 2 m a pixel; `film-0163..0175` the mother swarm's middle at 0.4 m a pixel (the energy storage ships, two, among the swarm). 1280 by 720 frames. The view is a cross-section of the planet; black is space.
- The machine viewer may be run as common.md describes (`--serve` is the interactive previewer; its `/anim.png?unit=accumulator|ship|hauler&tier=&mpp=&frames=` gives strips).

Scope: how the Accumulator and the energy storage ships look and move: their bodies, the legs and gait, the furnace glow, the stacks and smoke, the heart at each tier, the couriers, how they read at each zoom; a graphics pass.
