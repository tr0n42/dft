Subject: the home base redrawn as a swarm, and the font pass (build)

How real it is: fiction. A game menu drawn as a scene: the master swarm and five complexes.

What it is meant to do (quoted, not summarised): Benjamin, 23 Dec 2026, in
docs/art-direction/2026-12-23-home-base/choice.md (his words in full, and his sketch,
benjamin-sketch.png beside it); his ruling on the text: "Also do a pass for font and font sizes,
shifting them dynamically based on window size. it's way too blocky right now."

Code: the working tree after commit c215277; files: game/src/homeworld.rs (new: the scene, drawn in
the world as three meshes over everything), game/src/home.rs (the overlay: hover, clicks, status,
the Archive's tickers), game/src/blockfont.rs and tools/blockfont_ttf.py (the soft cut of the font,
window-sized panel text), game/src/homepages.rs (page titles), game/src/storage.rs (its barge
designer opened to the home base), game/src/eships.rs (`allow_designs`).

Evidence (in docs/critiques/2026-12-23-home-swarm/; 1920 x 1080 screenshots unless said):
- home.png: the home base with a sample book of three made-up runs (5.10 MT held), nothing
  hovered. Middle: the master swarm (the run's own drone painter, swarmview `Painter`, drones
  drawn at twice their run size). Top left: the Hoard (girders, storage barges from storage.rs in
  bays, three barges shuttling to the swarm). Top middle: the Gateway (a drydock holding a barge,
  a small swarm milling round it, an observatory on its gantry). Top right: the Stellar Forge (a
  star in a cage of plates, at its first stage, three energy-ship beetles from eships.rs fed by
  plasma streams, a barge-hulled foundry left of it sending drones to the swarm). Bottom left: the
  Archive (six spires, arcs between their tips, statistics scrolling above as tickers). Bottom
  right: the Evolutionary Accelerator (three vats with fluid and a drone inside each, a ring with a
  pulse running round it, two globes with arcs inside). Cables from the swarm to each. The sky is
  the home galaxy panorama, darkened.
- trip-into-home.png: six frames, 0.9 s apart, half size, the last 4 s of the trip home and the
  first seconds at home: the home base comes in under the trip's picture from the knot outward.
- survey-page.png, tree-page.png: two pages with the font after the pass.
- fonts.png: the old block cut and the soft cut at 14, 20 and 32 px.
- Frame cost of drawing the home base (DFT_TRIPDBG, this PC): 3.2 ms a frame, about 25,000 blocks
  in front plus the rest.

Scope: the home base's look, its motion as far as stills show it, and the font pass.
