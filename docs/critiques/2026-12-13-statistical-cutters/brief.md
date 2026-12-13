Subject: Cutters as a statistical flock with staged actors, real only when touched (design proposal)

How real it is: "Invented device ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44).

What it is meant to do (quoted, not summarised): Benjamin's words are quoted
in full at the top of the proposal (13 Dec 2026). Also, the same day: "if you
look at SimCity 1-4's statistical modeling of visual objects, I have no
problem with simulating things with loose accuracy as long at the visuals are
compelling enough to mask the shortcuts. The accuracy critic still needs to
evaluate the result but the other critics can suggest cheats like this to
enhance the pretty factor while still having the same outcome without the
cycles dedicated to per-meter or per-drone accuracy."

Standing goals: "a planet covered in working drones at 15x (he will cap the
game at 10x; the 5x is headroom for the units and features still to come),
on every body up to 4x Earth ... Memory is the only real limit he accepts."
(HANDOFF.md:729-734, 15 Nov). Mass conservation: docs/explosion-rules.md:31
("Matter is never made or lost").

Proposal: docs/critiques/2026-12-13-statistical-cutters/proposal.md

Code (as it is now, no new code yet): src/units/cutter.rs (the cutter entity,
`Drone`, its events and cuts), src/units/far.rs (the far field's count model),
src/swarm.rs (`Leg`, focus, catch-up, flock moves, the pool), src/units/fleet.rs
and hauler.rs (drop-off points and haulers), game/src/drones.rs (drawing each
cutter from its leg; stand-ins and couriers for moves, `Ghost`, `Courier`).
Records of today's work on cutters: docs/critiques/2026-12-13-cutters-haulers/
and 2026-12-13-swarm-scale/ (reviews and responses).

Evidence: the numbers in the proposal's "What there is now" (from
out/units/cover-now2.txt, plan-on.sum and the DFT_CUTDBG runs described in the
2026-12-13-swarm-scale response). No films of the proposal (it is not built).

Scope: the design: whether the three layers (flock as the simulation, staged
actors, promotion when touched) would keep the game's outcomes, look and
budget; what it misses; what better way was passed over.
