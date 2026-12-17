# Response to the design-stage review: fire as a fluid (17 Dec 2026)

Reviews: accuracy, cinematic, art, performance (pass with changes each), game flow (some leverage). Direction: docs/art-direction/2026-12-17-fluid-fire/direction.md (the Lit Seam and Ember Plates as the medium's two states, their light as its reach; 29 style choices). The design is revised in docs/design/fluid-fire.md ("Revised after the review"); the answers:

## Settled by all of them

- **The fluid only draws; the simulation decides what burns** (accuracy 10, performance's open choice, game flow hook 1, cinematic 7): accepted. Open choice 2 closed: no ignition from the fluid. The sandbox lights the ground (a fireball's heat reach included); the fluid draws it.

## Accuracy

1. Charges' fuel: **accepted.** Each charge's products from its recipe: RDX's CO (a faint blue afterburn, no soot), the Al/O and Mg/O slurries none (their light is hot oxide: white), no oxidizer carried, so no afterburn in vacuum.
2. No oxygen: **accepted as a cap and a products field**: each fuel's adiabatic flame temperature caps its cells (hydrocarbons 2,250 K, H2 2,380 K, wood 1,250 K); a products quantity stands for the oxygen used, so a rich core starves and smokes.
3. Visibility from particles: **accepted** (and the director's): glow = particle load (soot, dust, oxide) × Planck(T); burn drives where the seams are, not opacity.
4. Radiative cooling: **accepted**: κ by soot with a thick-cloud limit; the calibrated `smoke_cool_s` kept for nuclear.
5. Burn rate from the grid: **accepted**: a source's own turnover (U/R) carried with its gas, never the resolved vorticity.
6. Energy by pressure and volume: **accepted**: the air's pressure from the body, energy spread as a sphere's density, only the heat share (nuclear 15-35%).
7. Expansion counted twice: **accepted**: heat in before EXPAND; nothing else added.
8. Lever parts must not add energy: **accepted for the real kinds** (blasts are Real: science leads at 0). The lever's fire parts act on drawing (thresholds, emission, the seams' width) and on time (the curve's length), never on joules. The cinematic critic's `fire_fuel` is taken as a drawing part (more of the gas shown burning), not more fuel. A disagreement only if Benjamin wants more energy at the movie end.
9. Burning ground's fuel from the mass burnt: **accepted**.
11. Antimatter's hue: **accepted as spectacle**: at lever 0 it glows as hot air; PLASMA is the lever's above 0. NO2's brown in nuclear clouds: **accepted** (a products tint).
12. The entry sheath: **accepted**: an energy source at drag power (a shock-layer cap), ablator char as fuel, not `flame()`.
13. Steam: **accepted** (only condensed steam draws).

## Cinematic

1. Formed in its first frame: **accepted** (and performance 7): the hot gas poured over the Glasstone radius in its first frame, moving out; the fluid takes over the roll, rise and break-up.
2. Lights late and flickering: **accepted** (and performance 2, art 3): an event's light emitted on the processor when it is poured; read-back lights only for fire that lingers, by emission-weighted centre over open cells, eased between reads.
3. The lever's fire parts: **accepted**, mapped: fireball_size and fireball_life to the burn curve's drawing and length; flung_fire and embers to `fire_trails`; `fire_roll`, `fire_soot` (drawing share), `fire_colour`; bursts as fluid bursts. Anchors set at stage 2.
4. Each kind its signature: **accepted**: per charge from its products (accuracy 1) and the director's per-kind rules; flames puff at about 1.5/√D Hz (capped at 3 Hz).
5. Small flames and the grid cap: **accepted**: a flame claims fine room while in view; coarser makes it coarser, never gone; it starts already burning when it comes into view.
6. Stepped flame inside smooth smoke: art's (below).
Challenge (a burn curve per source, the fluid deciding where): **accepted**: the source carries its curve; the local rate is the curve × local mixing.

## Art

1. Stepped lookup: **accepted**: a FIRE step chosen per block, its boundary dithered by the grain, replacing the colour (never blended over grey).
2. Coarse cells drawing rings: **accepted, the challenge**: each block's temperature pushed by the carried grain by about a step, in patches 3+ blocks across, before its step is chosen.
3. Lights jumping: accepted (cinematic 2).
4. Opacity from burn: accepted (accuracy 3).
5. Fire inside machines: **accepted**: what burns inside a machine (the firebox behind the grate, a nozzle's throat) stays in the machine's blocks; what leaves it (flue spit, chimney flame, exhaust) goes to the fluid.
6. Two kinds in a cell: the director's answer: dithered patches each in its own palette, never blended hues.
7. White only at the instant: **accepted** (step 0 gated on the flash's time; the director: at most 2% of a fire after 0.2 s).
8. Cooled clouds don't glow: **accepted**, with a test.
9. Painters that stay: **accepted**: listed in the revised design (look::wall, the surge).
10. No halo: accepted.

## Performance

1. Lights swamping the light pass: **accepted**: fire light on the ground through the `fx::glow` path (cost by cells), at most 8 read-back lights a grid.
2. Readback lights late: accepted (cinematic 2).
3. Integration by frame rate: **accepted**: exact exponential updates; burn stored as a rate.
4. Memory and cost counted too low: **accepted**: 5-7 slots (11-15%, about 7 MB a grid); measured at stage 1 with DFT_SMOKETIME at 1, 3 and 6 grids.
5. Fine flames and cutters: **accepted**: fine room only in view; cutters' flashes and deaths aggregated per coarse cell from their statistics.
6. The source cap dropping flames: **accepted**: fuel and energy in the sort key.
7. The pressure solve can't swell a fireball: accepted (cinematic 1).
8. The saving unverified: accepted: measured at each stage.
Challenge (emission spread by the multigrid's coarse levels, no light list): **accepted** for light inside smoke.

## Game flow (hooks)

1. In the sim: accepted (above).
2. Burnt mass only vented: **deferred to stage 3** (burning ground): an ash share per material in data/burning.toml, a `burned` row in the ledger.
3. Source settings from the unit's tier: **accepted** (the helpers take their inputs from data rows).
4. Glow palette a data row: **accepted**.
5. Spectacle apart from upgrades: **accepted** (upgrades change physics inputs; the lever scales the drawing).
6. A fire happening: **deferred to stage 3**.
Ideas: into docs/design/upgrade-ideas.md.
