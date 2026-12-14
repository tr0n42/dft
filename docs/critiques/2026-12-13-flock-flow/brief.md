Subject: Flock flow, the cutters (as slots) moving as a fluid (design proposal)

How real it is: "Invented device ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44).

What it is meant to do (quoted, not summarised): Benjamin's words are quoted
in full at the top of the proposal (13 Dec 2026).

Proposal: docs/critiques/2026-12-13-flock-flow/proposal.md

Code (as it is now, no new code yet): src/units/slots.rs (slot trips:
`SlotTrip`, `slot_plan`, `slot_next`, `slot_pos`, `slot_view`), src/flow.rs
(the flocks' flow fields), src/swarm.rs (`Leg`, `Leg::plan`, `drawn_at_plan`),
game/src/drones.rs (`slot_leg`, the slot drawing loop in `draw` near the
comment "Cutters as slots", `swirl`, `formation`, `flight_env`), the
statistical cutters' design and reviews in
docs/critiques/2026-12-13-statistical-cutters/ (design-v2.md, response.md).

Evidence: pictures of slots as they are drawn now: out/crit-slots/work.png and
work-frames/ (0.1 m a pixel on the frames, 0.2 on the sheet; Dev planet,
radius 5 km; a working flock with two haulers and their clouds at about 130
game s; a 1 t test charge at the middle of the view is in frame),
out/crit-slots/work-mid.png (0.4 m a pixel, about 400 game s),
out/crit-slots/work2/snap-2.png ... snap-8.png (0.1 and 0.3 m a pixel), and
out/units/waves3/ and out/units/arms/ (waves and hand-overs, 0.12 m a
pixel). The view is a cross-section: a slice through the planet, the rock
under the surface line is drawn. Spectacle lever 0.35 in all of them.

Scope: the design: whether the flow layer would give Benjamin's "fluid"
look with flows and effects near jagged terrain, other machines and
bird-like motion; whether it keeps the simulation's outcomes and the art
style; what it costs; what it misses, and what better way was passed over.
