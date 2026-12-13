# Response to the critics: the mother swarm (13 Dec 2026)

Built in this pass (game/src/swarmview.rs `draw`, game/src/drones.rs, game/src/sim.rs):
the band is one density field at world grain (the art critic's challenge), not specks.

## Art
1. Outline ring at whole-planet zoom: **accepted.** Blocks of at least 2 px far out, at least 3 blocks thick; from orbit the band is a ragged ring of clumps with gaps (out/mother/lw-snap-2.png).
2. Ghosted machines inside: **accepted.** Drawn solid, darker (tint 0.4), no alpha.
3. Off-palette colour: **accepted.** Metal::Dark / Sinew / Armour / Strut by density, with grime; the lights' colour only in eyes (5% of packed blocks); no tint.
4. Off the grid: **accepted.** Blocks are whole multiples of look::grid_m.
5. No light: **deferred** to the next pass (light map and fx::emit per group).
6. Pops: (a) **accepted in part**: each block shows while the density is above its hashed threshold, and the texture travels with the flow; (b) **accepted in part**: members drawn as cutters only under 0.25 m a pixel, capped at 3,000; the change-over not yet filmed; (c) **deferred** with the columns.
7. Too many painters: **accepted** for the columns, when they are built (they will be couriers on slot legs).
8. Loops read as spin: **accepted.** The little 2.5 rad/s loops are gone; hunting ribbons sweep long arcs along the band.

## Cinematic
1. Outline ring: **accepted** (as art 1).
2. Groups sized in drones: **accepted.** Lumps are sized in metres (30x the band's half thickness, 300 m to 2.5 km), drifting, swelling and parting.
3. Feeding columns as the headline: **accepted, deferred** to the next pass (tendrils to drops and unloads, with the lean before a new flock).
4. Two drivers on one cue: **accepted.** Thickness stays the stockpile; hunger (the share resting in it, from `parked_count`) drives only motion: drift speed, flow, and how many ribbons hunt.
5. No reaction to blasts: **deferred** (swarm_flinch, next pass).
6. Visible looping: **accepted in part.** Lumps drift on incommensurate paces and the texture flows; event-driven variety comes with the columns.
Lever parts (swarm_boil, swarm_lean, swarm_flinch, feed_columns): deferred with 3 and 5.

## Performance
1. A budget: **accepted.** At most about 18,000 blocks a frame (the grain coarsens past it) and 3,000 members as cutters. Measured on the living world (1.5M asked), 4x: swarm view 0.49 ms whole-planet (worst 1.2), 0.56 at 30 m a pixel, 0.28-0.33 at mid zoom; one run, vsync on.
2. The 168-byte path: **deferred.** Still Bevy meshes; moving the band to rects (or the shader, the challenge) is written down for the next pass.
3. parked_count, not resting_count: **accepted.** `mother_resting` is `parked_count()`; no simulation work added.
4. Columns drawn twice: **accepted** for when they are built.
5. Margins: **accepted.** Lumps and ribbons are evaluated by arc position (two lumps and one ribbon span either side), so nothing seeded off screen is missed.
6. No boids: **accepted.** All pure functions of position, seed and time.
