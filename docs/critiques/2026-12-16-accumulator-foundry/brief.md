Subject: the Accumulator and the energy storage ships, redrawn (build stage, the second graphics pass)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device" (docs/destructive-toybox.md:44).

What they are (Benjamin, 15 Dec 2026, quoted):
> "a drone called an "Accumulator" that sits low to the ground on four legs and slowly migrates across the surface of a planet ... It is our main energy converter. Couriers run material from the swarm above into it, where it converts matter to energy, complete with a number of procedural devices depicting fossil fuel burning, nuclear power, fusion power, antimatter power, and black hole rotational energy gathering. ... the accumulator should be pretty massive and visible from orbit in some form, even if it's a few pixels."
> "the accumulator's spare energy is containerized in some form and hauled back to the swarm for storage in energy storage ships."
> "the accumulator needs to be a 3d model like everything else. and it should sit visually somwhere between the walking mausoleum from Elden Ring and the Factory Strider from Helldivers 2. More mechanical than biological but still using biomechanical organs. I envision the heart being the reactor hanging below the strider and the upper part being the mechanisms, receiving and export bays, smokestacks (which should change based on the tech being used), and other procedural elements."

The art direction for it: docs/art-direction/2026-12-16-accumulator/ (direction.md, the art director's direction; choice.md, which direction Benjamin picked, 16 Dec 2026: "lets try with the director's option for now").

The devices (the viewer's "tier"): 0 furnace, 1 fission, 2 fusion, 3 antimatter, 4 black hole. An energy storage ship holds 25,000 units of energy.

Code: game/src/energy_art.rs (`acc_vox` the chassis model, `heart_vox` the heart, `pose` the gait, `draw`; `ship_vox_at`, `draw_ships` the ships), data/machines.toml `[accumulator]` (every number the Accumulator is built and walks from), game/src/accumulator.rs (its smoke and footfall dust in the game). `git diff 777ef43..HEAD -- game/src/energy_art.rs data/machines.toml` is this pass.

Evidence (all in out/director-accumulator-build/):
- The game, game/film-0001..0149.png: 960 by 540 screenshots ten a second, real time, on the dev planet, game clock 3:45 to 3:59 (bottom-left of each frame). Frames 0001-0060 follow the Accumulator at 0.6 m a pixel, 0061-0110 at 0.25, 0111-0140 at 2, 0141-0149 the mother swarm's middle at 0.4 (the two energy storage ships). Shot boundaries are within about two frames. The view is a cross-section of the planet: black is space; the Accumulator stands on the planet's side, so the ground runs top to bottom and the planet's centre is to the left. The panels and text at the corners are the game's interface. In these frames the swarm's energy reserve is 50 of 50,000 (the Energy line, top right), so the ships hold nothing.
- The machine viewer (game/src/bin/machineview.rs, the game's drawing code), upright, on flat ground:
  - viewer/acc-tier0..4-0.25mpp-8frames/ (8 frames across one walk cycle of four strides at each device, 0.25 m a pixel, 1240 by 1008; the strips are beside the folders);
  - viewer/acc-tier0-0.6mpp-32frames/ (32 frames of one cycle at 0.6 m a pixel);
  - viewer/acc-sheet-0.6mpp.png (standing: rows the seven turns, -45 to 45 degrees, top to bottom; columns the five devices, left to right; the game draws the turn in the third row from the top, -30 degrees);
  - viewer/acc-refit-0to1-0.4mpp.png (12 frames: furnace to fission, couriers coming down, the old stacks taken down, the new built, done; chassis and heart only, no legs);
  - viewer/ship-0.15mpp-24frames/ (an energy storage ship built from its keel, then filling from empty to full, and a second ship).
  - The viewer's smoke is drawn as soot squares, not the game's fluid smoke.
- You may run the machine viewer as common.md describes; `--set accumulator.<key>=<value>` (data/machines.toml) shows a variation.

Scope: how the Accumulator and the energy storage ships look and move at every zoom they are seen at: the hull's massing, stacks per device, legs and gait, the heart and its light, bays, couriers, smoke; the ships' form and how they show their charge.
