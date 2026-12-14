Subject: Flock flow v2, one motion for the cutters at every zoom and through every event (design proposal)

How real it is: "Invented device ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44).

What it is meant to do (quoted, not summarised): Benjamin's words of 14 Dec
and 13 Dec 2026 are quoted in full at the top of the proposal.

Proposal: docs/critiques/2026-12-14-flock-flow-v2/proposal.md

Code (as it is now; nothing of the proposal is built): src/units/slots.rs
(slot trips: `SlotTrip`, `slot_plan`, `slot_next`, `slot_pos`, `slot_move`,
`slot_reroute`, `slot_view`), src/units/cutter.rs (`in_focus`, `catch_up`,
`far_trip`), src/units/far.rs (sectors, unfolding), src/flow.rs (the flocks'
flow fields, `clearance`), src/flock_flow.rs (a first draft of the 13 Dec
proposal, not called from anywhere), src/swarm.rs (`Leg`, `drawn_at_plan`,
`field_for`, the field sweep near `FIELD_SKY_M`), game/src/main.rs
(`attention`: what the window tells the simulation), game/src/drones.rs (the
cutter drawing in `draw`: the branches `icons`, `tiny`, and the close one;
`Catch`, `Ghost`, `Courier`, `Blown`, `swirl`, `formation`, `slot_leg`),
game/src/machines.rs (`draw_cutter`), game/src/flowaudit.rs and
tools/perf/flowaudit.sh (the motion audit, commit 5d2e0cc).

Evidence:
- The motion audit's figures are in the proposal ("Measured"); its raw
  output shot by shot is out/flow-audit/base-old.txt (flown cutters) and
  out/flow-audit/base-slots.txt (slots). One run each.
- Stills of the swarm as it is drawn now, one flock's neighbourhood, Rubble
  asteroid (the default body), 1280x720, game speed 10x while they were
  taken, spectacle lever 0.35. The view is a cross-section: a slice through
  the body, so the rock under the surface line is drawn; the sky is dark.
  - out/flow-audit/old/ (flown cutters, the default): snap-2.png at 0.3 m a
    pixel, snap-4.png at 1, snap-6.png at 3, snap-8.png at 4.5, snap-10.png
    at 6, snap-12.png at 12; taken 3 s after each zoom was set, at about 400
    to 570 game s.
  - out/flow-audit/slots/ (slots): snap-2.png at 0.15 m a pixel, snap-4.png
    at 0.3, snap-6.png at 1, snap-8.png at 3, snap-10.png at 6.
  In them: the block-built grey machines are haulers at their drop-off
  points; the small marks are cutters; grey squares along the surface at 6
  and 12 m a pixel are the flock marks; the long speckled arc off the
  surface is the mother swarm.
- No film: the motion is described by the audit's counts, not shown.

Scope: the design: whether it would give one smooth motion at every zoom and
through every event, and the look Benjamin asks for; whether it keeps the
simulation's outcomes and the art style; what it costs; what it misses, and
what better way was passed over.
