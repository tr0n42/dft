Subject: face-on voxel haulers (design proposal)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device | fissure, acid; the swarm's machines (cutters, haulers and every other bot: made-up machines mining real ground; 13 Dec)" (docs/destructive-toybox.md:44)

What it is meant to do (quoted, not summarised):
> "I don't like the tails being put onto the haulers. let's make them "face-on" because most of our creations will be from the front. I'd like to add some rotational generation as well so the sprites can turn a bit and face up to 45 degress away from the camera. I'd propose a voxel-style rendering but I fear it'll be too costly and complex but perhaps it would be beneficial to add variety and add depth to our procedural generation options. What do you think?"
> "so we're baking the 3d objects like Donkey Kong Country, right?"
> "let's try it. go ahead and expose the viewer so I can run it too."
(Benjamin, 15 Dec 2026)

> "[hauler] big drones over each flock: fill up from the cutters, carry it up to the mother swarm" (data/economy.toml:69)

Proposal: docs/critiques/2026-12-15-voxel-haulers/proposal.md

Code: none yet for the voxel haulers. The haulers as they stand: game/src/machines.rs (`hauler_design`, `hauler_design_e`, `bake_hauler`, `draw_hauler`), numbers in data/machines.toml under `hauler.` (`style` 0, 1, 2; `scale`). The machine viewer: game/src/bin/machineview.rs, built at game/target/release/machineview.exe.

Evidence:
- out/hauler-options.png: the haulers as they stand in four styles (the 13 Dec design; it with the storage ships' light and dark; the 15 Dec redesign, side-on with a tail of vertebrae, the game's default; the redesign 1.3x), each: six designs at 0.1 m a pixel (hold empty, half, full in turn), turning through its steps at 0.25 m a pixel, all designs at 0.4 and 1.5 m a pixel. Black is space; the brown bands are strips of ground at that zoom.
- docs/critiques/2026-12-15-haulers/: the previous round on the haulers (brief, proposal, the four reviews, response).
- out/critic-haulers/storage-ships-0.25mpp.png: the game's storage ships (game/src/storage.rs) at 0.25 m a pixel, holding 20,000 t to 1,280,000 t (ore drawn in one placeholder brown; lamps as flat green).
- The light pass (lamps lighting hulls) is not drawn in these pictures.

Scope: the proposal: a hauler generated as a 3D block model, photographed onto the 2D grid at seven yaw angles (0 to 45 degrees each way) and a few tilts, face-on, no tail; how it is shaded; how it turns; what it costs; what the viewer shows. Behaviour, flight paths and the economy are not under review.
