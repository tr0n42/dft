# Response: the energy creature (design stage)

Nothing is built; the answers below are how the build will go once Benjamin picks a direction.

## Accuracy
1. **Umbilicals and relays are unbooked matter.** Accepted: the whole colony (mother, relays, umbilicals, runners) is booked as one mass taken from the swarm, and umbilicals are drawn at a booked thickness.
2. **Harm to a full creature.** Deferred: to when anything can hit it (civilisations' weapons, blasts in the band). Written here; the rule will be stated then (released as blast and heat, or dissipated), and its matter falls and can be mined.
3. **Capacity can't depend on the charge's origin.** Accepted: density is the best storage medium unlocked, one number that never falls (the game-flow critic's hook 2 says the same). Colour by origin is picture only. A full creature looks less engorged right after a density upgrade; that is shown, not hidden.
4. **Straight umbilicals cut through the swarm or the ground.** Accepted: umbilicals are arcs at altitude (director's choice 12), relays no more than a few km apart (choice 11).
5. **Runner timing.** Accepted: demand is met from the nearest relay; a runner arriving is the relay's refill. Pulses show power delivered, never demand unmet.
6. **"Orbital".** Deferred to Benjamin with the challenge (a real orbital ring, a rotor carrying a still sheath, once the ring closes).

## Cinematic
1. **The gauge sits still for whole sessions.** Accepted: three readings: girth from the fill, heartbeat and squeeze speed from the throughput, the direction of flow from the delta's sign.
2. **A closed ring is a drawn circle.** With the art critic's finding 1: for Benjamin (he asked for it to grow round the planet). The director's answer is a sagging beaded necklace varying ±150 m, closed only at full coverage.
3. **Umbilicals as thin glowing lines.** Accepted: pulses are squeezes (a bolus swelling the cable), not sliding light.
4. **The mix is mud.** Accepted: each density fills whole sacs, densest lowest (director's choice 8). Fission's green kept clear of the swarm's colour by its halo and motion (choice 9).
5. **Runners have no trigger.** Accepted: runners go to refits in place and ground-unit builds.
6. **The bud.** Accepted (the director's budding beat).
7. **Exotic densities barely held.** Accepted as picture (choice 9); harm from them waits on accuracy 2.
- Spectacle lever parts (creature_swell, power_bolus, bud_tear, hatch_burst, density_leak): accepted, named on the lever when built.
- Challenge (umbilicals as a rope of couriers round a sinew spine): for Benjamin, against the director's lymph chambers and the art critic's beads.

## Art
1. [blocking] **The ring.** For Benjamin (see cinematic 2).
2. [blocking] **The mix.** Accepted (whole sacs per density; no averaged colours).
3. **Black-hole power needs a palette.** Accepted: the director's dark contents with an ION crescent; whether the light pass can darken is checked before building.
4. **No painter or light.** Accepted: a baked Vox, the REPLETE value plan in each density's own steps, lighting the swarm through fx::emit.
5. **Shimmer at the cap.** Accepted: girth from the reserve smoothed over 3 s with hysteresis, whole block rows at a time.
6. **Umbilicals through the band.** Accepted: relays at the mother's altitude above each Accumulator; the Accumulator's courier thread carries power up through the band.
7. **Umbilical and pulse pixels.** Accepted (2 blocks thick, edge-joined; pulses move whole blocks).
8. **Runners folding to a point.** Accepted: they dock at a hatchery port that closes over them.
9. **Lamps against energy.** Accepted as the critic reads it: lamps (hatcheries) in the swarm's colour, energy in its source's palette (the director's choice 9 agrees).
- Challenge (beads, not a continuous umbilical): for Benjamin.

## Performance
1. **No budget.** Accepted: its own part in the frame log, about 1 ms on the main thread at any zoom, measured with herd.sh over several runs.
2. **Umbilicals a tree or a chain.** Accepted: a chain along the arc (the cross-section makes it one anyway), flows routed once a second.
3. **One big body breaks the raster.** Accepted: drawn in segments (a scute and its sac each), culled to the view; umbilicals clipped to the screen.
4. **Picture state only where drawn.** Accepted: every pulse, runner and bud a function of game time and the sim's numbers.
5. **Counts by screen, not flux.** Accepted: capped per relay; more power shows as brightness and pulse rate.
6. **No per-place spending in the sim.** Accepted: places come from what the game already draws.
7. **Size as capacity is a sim change.** Accepted: re-blessed on purpose and said in the commit; relays placed from sim state.
8. **Bake the body.** Accepted: baked by scute and fill step.
- Challenge (umbilicals, pulses and runners as particles on the GPU): accepted as the way to draw them.

## Game flow
Ideas to docs/design/upgrade-ideas.md (status: idea). Hook 1 (one `reserve_cap()` for build, load and hash; save size and density): accepted. Hook 2 (density never falls): accepted (accuracy 3). Hook 3 (size can fall): accepted in the data, used when harm exists. Hook 4 (growth from surplus only): with "storage from need", for Benjamin. Hook 5 (the mix from AccView): accepted.
