## Accuracy critic: Flock flow v2 (design proposal)

**Verdict:** rework. The design's main promises (a cutter is drawn where it is booked, arrives exactly, never exceeds cruise, never touches rock, books unchanged) are each contradicted by its own terms.

**Grade:** invented device, so I lead on the ground, the budgets, and the device's own consistency (its stated cruise, drawn = booked, Benjamin 14 Dec). I defer on the look of the motion.

What works: making the simulation's `slot_pos` the drawn place removes today's straight-through-rock lerp (src/units/slots.rs:802). The Kepler sums check: 9 s x (28/8)^1.5 = 59 s, and periapsis speed for an 8 to 28 m ellipse is 7 m/s, under cruise.

### Findings

1. [blocking] **Tracers put back "shown in one place, booked in another".** `d` has no bound (proposal.md:154-159), and blasts test place() without it (slots.rs:839).
   - Slots' worst measured jump is 244 m (out/flow-audit/base-slots.txt). Closed at 1.5 x 20 m/s that takes 8 s, or 24 s if the place flies away at cruise. A cut is 13 s (data/economy.toml:37), so ground vanishes with no cutter there.
   - The container rule (proposal.md:160-164) fires on "starts being drawn", not on a simulation event. A camera cut, a load, or f rising on zoom-in makes cutters booked at the face erupt from haulers. That is the "re-initialize" of 14 Dec, and it breaks R1 on screen.
   - Proposal.md:170 says `d` "is not simulated" under 2 pixels. That is above roughly 1.5 m a pixel (inferred from shapes at 5 px replacing today's 0.6 m a pixel), where 80% of slots' jumps were counted (5,231 of 6,507 in the by-zoom columns).
   - Instead: use containers only for simulation events; a newly sampled slot appears at place(); book moves between flocks as real trips (as `slot_reroute` does, slots.rs:239); cap |d| at about 2 m outside blasts; keep `d` at every zoom.

2. [major] **"Arrives exactly, never faster than cruise" (proposal.md:112-116) does not hold.**
   - Fields are rebuilt every 15 s and on 12 m of drift (src/swarm.rs:475-476, 3306). Legs last 5 to 8 s, so a third or more straddle a rebuild: T changes, the booked time does not.
   - Meander: A·k = 7 x 2π/70 = 0.63, so the path is 10% longer. Homebound against a 7.8 m/s wave, sideways speed is 17 m/s, total 1.33 x cruise.
   - Bands: B·k·v = 2.4 x 0.209 x 20 = 10 m/s, so 10 to 30 m/s unless the knots ride with the cutters, and then they are not waves.
   - Hops are booked straight at cruise where the approach is held to 0.5 x cruise. A 2 m lift on a 2 m hop is 2.3 x cruise.
   - T is seeded from "the drop-off points", but a flock has up to 4 (economy.toml:72) and legs use chosen ones (slots.rs:423, 479; src/units/fleet.rs:77). Steepest descent leads to the T-nearest, not the booked one.
   - A path's own integral of ds/F differs from first-order fast-marching T by several percent on 2 m squares.
   - Instead: place by T level (the point where T = t - t0); one T per point; a leg finishes on the field it was booked on.

3. [major] **"Never touches rock" (proposal.md:107) is false with F floored at 0.5.** Turning cost at standoff r is θ·12r/(6+r), which goes to 0 at the rock, so any turn over about 1 radian hugs the corner. My check (0.25 m grid, 32-direction Dijkstra round a 2 m spur; out/critic-tmp/accuracy-flock-flow-v2/eik.py): closest approach 0.12 m at floor 0.5, 4.6 m at 0.25, 5.8 m at 0.02. FM² as published takes F to 0 at walls. The tube (0.6 x clearance) goes to zero width there, and the clamp at proposal.md:147 goes negative. The 10/14 chamfer (src/flow.rs:390) is octagonal, up to 7.7% off, which brings back 45-degree facets. Instead: floor at 0.25 or less, or bar wall-touching squares except at a leg's end.

4. [major] **"Books unchanged" (proposal.md:208) cannot be true.** Open flight gets up to 7.7% shorter (Euclid against 10/14). The last 6 m costs 8.3 m of flying (12 ln 2). A 4 m slot runs at F = 0.67, so 1.5 x the time. Upkeep burn follows trip seconds (slots.rs:585). State the pace change and re-tune cruise to hold the 13 Dec figures within a named percent.

5. [major] **The cloud's losses are not where its cutters are drawn.** Blasts sample a uniform disc (slots.rs:860-866), kill the last idle slot (912) and drop the wreck within 6 m of the point (911). Kepler orbits dwell at apoapsis, up to 30 m out. Use place() for cloud slots too.

6. [minor] **The audit cannot fail this design.** `d` makes jumps and pops zero by construction. A jump needs 3 m in a frame, which is 180 m/s at 60 fps (game/src/flowaudit.rs:24-25). The "pops at zoom steps" column adds jumps to pops (373 + 2,462; 1,386 + 4,237). One run each.

7. [minor, defers to spectacle] Procaccini's density reading was tested by Hemelrijk et al. 2015, who found orientation waves; the real waves run at about 13 m/s away from the predator (checked from abstracts only). The orbits are thrust, not gravity: μ = 250 m³/s² against a loaded hauler's 3.3e-4.

### Challenge
Modulate at the source, like a swung, pulsed hose. The simulation already strings each wave's departures over 1.6 s (slots.rs:376). Pulse those times and knots exist for real, running to the face at cruise. Give each departure a lane of A·sin(ωt) and the stream snakes while every cutter flies a near-straight line. No speed over cruise, arrivals exact, the same at every zoom, and nothing for `d` to hide.

### What I'd need to see
- Histograms of |d| and of drawn speed over cruise, per zoom, including a camera cut and a field rebuild.
- Cuts booked with the cutter drawn more than 2 m away.
- A blast on one side of a cloud, drawn deaths against booked.
- Dig pace before and after stage 1.
- A film at 10x.

### Confidence
High on the sums, the code readings and the corner result (analytic and numeric agree). Medium on finding 1's zoom threshold (cutter size inferred) and on leg durations (estimated from 160 m reach at 20 m/s).

Sources:
- [Procaccini et al. 2011, Propagating waves in starling flocks under predation](https://research.buaa.edu.cn/en/publications/propagating-waves-in-starling-sturnus-vulgaris-flocks-under-preda/)
- [Hemelrijk, van Zuidam and Hildenbrandt 2015, What underlies waves of agitation in starling flocks](https://link.springer.com/doi/10.1007/s00265-015-1891-3)
- [Hemelrijk et al. 2019 follow-up](https://link.springer.com/10.1007/s00265-019-2734-4)

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\critiques\2026-12-14-flock-flow-v2\proposal.md; C:\Users\bkonen\Downloads\DarkForestTheory-source\src\units\slots.rs; C:\Users\bkonen\Downloads\DarkForestTheory-source\src\flow.rs; C:\Users\bkonen\Downloads\DarkForestTheory-source\src\swarm.rs; C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\flowaudit.rs; C:\Users\bkonen\Downloads\DarkForestTheory-source\out\flow-audit\base-slots.txt; C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-flock-flow-v2\eik.py
