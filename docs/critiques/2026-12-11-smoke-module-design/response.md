# Response to the design-stage critics (smoke module, 11 Dec)

Four reviews: accuracy.md (rework), art.md (rework), cinematic.md (pass with changes), performance.md (pass with changes). Every finding is answered below. The revised design is docs/design/smoke-module.md; it replaces proposal.md. Grades: the nuclear, conventional, buried and kinetic charges' smoke is real (accuracy leads at lever 0, the rest on the lever); the ion's and fissure's is fiction (cinematic leads on what it does); art decides how all of it is drawn.

## Where they agreed

**Pulses and expansion would be projected away** (accuracy 1, blocking; cinematic 1, blocking; performance 6). **Accepted.** The pressure solve targets a set divergence, ∇·u = S. Heat release writes S = (γ−1)q/(γp); a passing front writes S = −(1/ρc²)∂p/∂t from its overpressure history, swept across every cell the ring crosses in the step, not stamped where it ends. Real shoves at lever 0 are accuracy's figures (10 kt: about 20 m at 1 km; 1 Mt: about 85 m at 5 km; 10 Mt: about 200 m at 10 km), part taken back by the negative phase. These are tens to hundreds of metres, so a mark is lasting, never a one-block twitch (art 6). Anything bigger goes on the lever as `smoke_shove` (cinematic's name; accuracy's `smoke_shock`): real 1, movie 6.

**The camera-centred clipmap** (art 1, blocking; cinematic 3 and 4; performance 7; accuracy 8). **Accepted: art's challenge replaces it.** The grid is world-anchored bricks of 32 x 32 cells on a fixed ladder of world cell sizes (2, 8, 32, 128, 512 m). A source places its smoke at the cell size its size calls for, set once for its life; smoke moves to a coarser brick only as it ages and spreads, never because the camera moved or zoomed. Bricks exist only where there is smoke or a force, so cost follows smoke, not the screen. Nothing is re-gridded on a zoom; nothing changes detail at a screen-fixed edge. Off-screen smoke keeps living at its own size, which removes the parked clouds (art 9) except as a cap: past a total brick budget the oldest, farthest smoke coarsens first.

**How fast inside a cloud** (cinematic 2, blocking; art 7; accuracy 3 and challenge). **Accepted, in this order.** First accuracy's out-of-plane entrainment: each column mixes in ambient air at α|w|/r (α 0.25, r the cloud's local half-width). That is the one physical term a 2D slice of a 3D cloud lacks, and it gives the 1/z slowing, fading by dilution and the heavy look. No set churn or roll. Then measure on screen against art's target: the seconds a lump in a 1 km cap takes to cross a quarter of it. Vorticity confinement is scaled by cell size so turnover grows with eddy size the same way at every rung. If it still reads too fast for the 10 Dec ruling, `smoke_heft` (cinematic) damps each rung's motion relative to the next coarser rung's flow, as a game rule at today's look and off at the real end.

**The game's speeds and catch-up** (performance 1, blocking; accuracy 7). **Accepted.** At most 3 steps a frame of 1/60 game s. From 3x to 10x game speed the step lengthens to keep up (semi-Lagrangian stays stable; the cost is a coarser look at speeds where nobody watches churn). Above 10x the smoke's own clock is capped at 10x and its lag is logged and shown in the log; events keep their order because sources and pulses are stamped with game time and applied when the smoke's clock reaches them.

**The carried grain streaks** (art 3; cinematic 5). **Accepted.** Two carried coordinate phases, each re-seeded on its own cycle, swapped between through the block pattern, never blended (Neyret 2003). Every dither and shade keyed to the carried coordinate, not the world block (art 2: proposal §7 contradicted §2).

## Accuracy

1. Projection: accepted (above).
2. No overpressure history: **accepted.** The game builds each blast's history from its yield and distance (Kinney-Graham overpressure, which the sim has, and the Kinney & Graham 1985 positive-phase duration scaled as W^(1/3), with a negative phase). Visual only, so it lives in the smoke module, not the sim.
3. 2D slice: accepted (entrainment above). Test: 1 Mt on earth-g, cloud top and width against time 0-120 s beside Glasstone Table 2.12, and Scorer's w ≈ 1.2√(g′R). SPREAD goes; entrainment replaces it.
4. Buoyancy: **accepted.** The body's own g where the smoke is (the earth-g body's `real_gravity_m_s2`); buoyancy g(1 − T_a/T).
5. Atmosphere: **accepted.** An ambient profile (density and temperature with height, a tropopause) and adiabatic cooling of rising gas; a cloud stops where stratification stops it, not on a timer. The drawn sky is the air-thickness decision's (clouds rise on past it and fade).
6. Mass: **accepted.** Smoke mass moved by flux-form (finite-volume) transport; multigrid pressure (performance's challenge); fading only by dilution; dust that falls out is deposited at the ground and counted. Booking it against the sim's lofted mass: **deferred**, the smoke is visual only; the count is logged so a later sim link can use it.
7. Speeds: accepted (above).
8. Reach: accepted (world bricks, anchored where the smoke is).
9. Movers: **accepted.** Each mover gives the drag impulse ½ρC_dAv²·dt, spread over the cells it sweeps; a 2 m drone cannot move a 128 m cell. Flocks and the ejecta curtain add up collectively. `mover_wake` (cinematic) on the lever.
10. Clock diagnosis: **accepted.** The fixed step fixes the pace under load; entrainment and scale fix the look. The proposal's lag figure was wrong: it reached 0.49 s (10Mt close) and 0.59 s (its movie lever) in perf/stress2.csv.

## Art

1. Seams and grain with the camera: accepted (world bricks).
2. Dither keyed to the world: accepted (carried coordinates).
3. Streaks: accepted (two-phase reset).
4. Colour: **accepted.** Thickness sets opacity only; the colour step from heat (FIRE), sky light and the carried texture; one palette per block, dithered at a kinds' boundary; ION added; the palette texture built from look.rs's constants at start, never copied into WGSL.
5. Light: **accepted, all four.** (a) Light from the local radial up. (b) Light from above sums density through every coarser rung over a cell. (c) Stopped by rock. (d) A light pass inside the smoke, fed by beams and lightning, as plume.rs's `lit` does now; fx::LightField added on top for the world's other lights.
6. Pulses not a twitch: accepted (real shoves are lasting; film a 10 kt beside a standing plume).
7. Churn speed: accepted (above).
8. Fire: **accepted.** The fireball stays `look::cloud`'s for now; hot gas in the fluid feeds `fx::emit` so it lights the ground.
9. Parked clouds: accepted (removed by world bricks).
10. 144 Hz: **accepted.** The picture is moved on between steps as fluidpic.wgsl does now.

Challenge (world-anchored sparse bricks): **accepted** as the grid.

## Cinematic

1. Projection: accepted (above).
2. Heft: accepted (above; `smoke_heft` if needed after entrainment).
3. and 4. Detail follows the camera, zoom pops: accepted (world bricks, fixed world cell sizes).
5. Grain streaks: accepted (above).
6. Kinds behave differently: **accepted for three:** steam evaporates as it mixes and cools; soot is light and hangs; dust falls out of a cloud's underside in streamers (with `fallout` on the lever). The ion's vapour condensing into bright flecks: **deferred** to the ion's move onto the module (a look Benjamin signed off).
7. Order of work: **accepted.** The first film is two 1 kt blasts 300 m and 2 s apart, the second's shock crossing the first's cloud, at lever 0 and 1. The ion moves last.

Lever parts: `smoke_shove`, `mover_wake`, `fallout`, `smoke_heft` accepted. `shock_crease`: **accepted as a consequence, not a drawn band:** with ∇·u = S the front compresses the smoke it crosses, which darkens it by its density; the lever multiplies S, so at the movie end the crease shows. No band drawn over the fluid (Benjamin, 10 Dec). `smoke_life` further toward the movie end: **deferred** to Benjamin (the real-end life is his open question).

Challenge (the interaction between blasts as the feature, a coarse field of what is left): **accepted.** Old smoke stays on coarse bricks for minutes (fading only by dilution), so each new strike's shock is seen in what earlier ones left.

## Performance

1. Speeds: accepted (above).
2. Passes, and Jacobi won't converge: **accepted.** A multigrid V-cycle over the brick ladder, warm-started from the last step, red-black smoothing in workgroup shared memory; passes counted and timed one by one.
3. Movers' processor cost: **accepted.** Movers splatted on the card from the drone buffer the drones already upload each frame; flocks in bulk as a coarse density of moving drones; thrown rock from air.rs's buffer, likewise already on the card. Processor share stated and measured; a cap of 300k movers a frame.
4. Readback: **accepted.** A low-resolution density copy read back asynchronously each frame, 1-3 frames late, for the spotter's laser and the ion's checks; the delay is stated in the code.
5. Measurement: **accepted.** The module's own timestamp queries per pass; stress2.csv gets gpu_ms (average and maximum), smoke steps a frame (maximum) and smoke lag; 3 runs per tag; a FLUIDCLOCK trace of 10Mt close as the "before".
6. Pulses: accepted (above).
7. Clipmap and walls: clipmap gone; walls **accepted in part:** the ground's changed leaves uploaded as they change (live.rs already gets that news), the wall mask built from them on the card.
8. Old and new together: **accepted:** benched together in every stage.

Challenge (multigrid using the levels): **accepted** over the brick ladder.

## Left for Benjamin

- How long a cloud lasts at the lever's real end (`smoke_life`), already his open question.
- Whether `smoke_heft` is needed at all after entrainment: his eye on the first films.
