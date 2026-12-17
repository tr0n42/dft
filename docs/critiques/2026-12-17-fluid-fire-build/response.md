# Response to the build review: fluid fire stage 1 and the Accumulator's fire (17 Dec 2026)

All four asked for rework. Changes in 40a9135 (and the crater slicing with it); films out/tape/fire9 (landing),
out/tape/fire10 (furnace).

## Accuracy
1. The hold makes energy: **accepted.** The gas now carries only the heat its burning paid for (q·T/3.5p, no
   floor); the flame's look is drawn from the fuel in smoke_draw. Consequence, filmed: hot pours spread thin
   by the grid's own expansion within a step or two, so the fireball's pour is kept up through its 0.4 s of
   growth (the real gas keeps its heat as it swells; the grid can't).
2. The impact fireball: **accepted.** Shock-heated dusty air, 1,500-2,000 K over the air (under 2,300 K), no
   fuel, about a fifth of the strike's energy by its volume; a cold dust surge along the ground. Filmed: under
   these rules it hardly glows (warm-lit dust); the burning wake coming down onto the machine carries the fire
   at the hit.
3. Oxygen: **accepted in part.** Richness now against the air a hot cell holds (T_air/T). A products field is
   not built: deferred to stage 2.
4. Soot cooling by load and T³: **accepted.**
5. Quench keeps mass: **accepted** (all to soot).
6. Stack fuel booked from the feed: **deferred** (drawing's fuel, a few kg/s against 500; to the ledger at
   stage 3 with burning ground).
7. Ignition figure: **accepted** (500 K in both).
Challenge (an unreleased-heat ledger and a poured-against-burnt bench): **deferred to the stage-1 bench**,
not built today.

## Cinematic
1. No moment at the hit: **partly accepted.** A light that burns down over 2.5 s, the wake's fire coming down
   onto the machine, the dust surge. The dome engulfing the machine (drawing the fluid in front of it) and the
   shell splitting into petals: **deferred** (the draw order of the fluid against machines is a bigger change).
   The 214-243 ms frame at the hit (the crater's setup gathering half a million cells): **deferred**, found not
   fixed.
2. The wake a pipe: **accepted** (shed from alternate shoulders, thrown aside, uneven sizes).
3. Symmetric dome: **accepted** (uneven lobes; surge out along the ground at 55-95 m/s).
4. Grey aftermath: **accepted in part** (the wake's char soot 4x darker). Warm-lit soot near fire: the light
   now lasts 2.5 s.
5. The furnace lollipop: **accepted** (a puffing tongue sized to the stack). Burning drips: **deferred**
   (the device already drips drawn fire; fluid drips later).
6. Crater scar: not reviewed here (the crater is the impact model's, 280 m).
7. The lever: **deferred** (stage 2, with the fireballs), and noted that at lever 0 science rules the landing.
Challenge (the shock climbing the column): **deferred**, a good idea for stage 2; the band seen is the wake's
own front.

## Art
1. The black lens: **accepted** (darkened smoothly by fuel toward SOOT's darkest, warmed toward FIRE 5 near
   its folds).
2. 1-px seams: **accepted** (folds on a two-block lattice).
3. White in a steady flame: **accepted** (a burning cell's step is never 0).
4. The kinetic fireball drawn as a chemical fire: **accepted** (no fuel). Ember Plates are still not seen in a
   film: the stage-1 bench must show them.
5. The wake a pipe: accepted (cinematic 2).
6. No light of its own: **accepted for the landing** (2.5 s light); light from the fluid's hot cells at large is
   stage 2.
7. The furnace lump: accepted (cinematic 5).
Challenge (seams from the fluid's own burn, not noise contours): **deferred to stage 2** (a burned-rate slot);
noted as the better form.
Questions for the director: carried to the director at stage 2.

## Performance
1. The stride's hitch: **accepted.** A slice of about 60,000 cells a tick, each cell moved by all the push-out
   since its last turn, its walls loosened once every slice has had its turn after it is grown. Measured
   (taped, 0.9 m a pixel): 15-25 s median 21.4 ms, p95 37.9, max 60.3, none over 100 (were 12 over 100, max
   157); 25-40 s median 20.6, max 55.1.
2. The medium's cost unmeasured: **accepted as a gap**; the "holds fuel" skip and an A/B against ec7be98 on
   the 10 kt smoke bench are to do.
3. Frame-rate dependence: **accepted** (pours by game time).
4. Over budget between spikes: found, not fixed (median about 21 ms after the hit; the Accumulator's drawing
   is 4-6 ms of it).
5. The wake's claims: **accepted** (one a frame).
6. Replay: big craters' outcomes change with the slicing; recordings with a big impact made before 40a9135 won't
   replay. Said here; no test covers one.
7. The hit frame: deferred (cinematic 1).
