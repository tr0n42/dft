Subject: The mother swarm redrawn (design proposal)

How real it is: "Invented device ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44).

What it is meant to do (quoted, not summarised): Benjamin's words are quoted
at the top of the proposal (13 Dec 2026).

Proposal: docs/critiques/2026-12-13-mother-swarm/proposal.md

Code (as it is now): game/src/swarmview.rs (the band, specks, currents, the
shared `Shape`), src/swarm.rs (`Mother`, `mother_work`, the pool `parked`,
`allocate`, drops in units/cutter.rs `spawn_harvester` and `drop_s`),
game/src/storage.rs (storage ships inside it), game/src/machines.rs (the
machine designs and palette), game/src/drones.rs (stand-ins and couriers,
`Ghost`, `Courier`).

Evidence: pictures of the mother swarm as it is now: out/units/cover-now2/
snap-*.png (living world, 1.5M cutters asked; the camera plan in
docs/critiques/2026-12-13-swarm-scale/brief.md: whole planet, mid zoom 1.5 m a
pixel, close 0.15 m a pixel, pan), out/units/zooms/snap-2.png and snap-4.png
(the rubble asteroid at whole-body and 8 m a pixel), out/units/devplanet-v3/
(Dev planet, close). The band is the grey speckled arc high over the ground.

Scope: the design: whether it fits the art style and Benjamin's words, and
what it misses or what better way was passed over.
