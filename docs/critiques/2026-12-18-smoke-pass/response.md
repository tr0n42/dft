# Response to the smoke long-haul pass review (18 Dec 2026)

Changes in 8522ea5 (after the reviews); films out/tape/soak6 (400 s soak with everything), out/tape/burn_g (the
burning slope), out/tape/haul (10 minutes of the default game zoomed in and panning).

## Cinematic
1. Dead grey ceiling, no wind of the module's own: **accepted.** The body's wind is wired (the lever's `smoke_wind`
   and `smoke_stir`, never used before): air eased over 8 s toward a log-profile wind along the ground, 4 m/s at 100 m
   times the lever, gusting, with slow eddies 240 m across. Upper-frame smoke cover, 180-400 s of the soak: 19-22%
   (46-49% with the holds alone, 33-36% this morning). Filmed to 400 s as asked: no ceiling, clouds drift off.
2. Fire doesn't show in the fluid: **accepted in part.** The light now eases, reaches the ground (fx::emit) and the
   smoke's underside; the tongues wander smoothly. The smoke's own value over a fire (a dark soot wall, warm
   underneath) is **deferred to the director's answers** (answers.md) and Benjamin's eye.
3. The warp reads as a layer: **accepted.** Off by default; when on, set in metres and under half a cell. The real
   cure (one detail resolution in view) is the challenge below.
4. The glow a smooth orange haze: deferred to art (see art 3).
5. The furnace doesn't light its own smoke: **deferred.** Its puffs could feed `light_col`, but the list holds 16
   lights a frame shared with the ion beam and fires; to do with a light budget.
Lever proposals (`fire_glow`, `fire_soot`, `fire_flare`): **deferred**, written here for the stage-2 fire work.
Challenge (one view grid at block size, seeded from the coarse grids): **deferred**, a good form; it overlaps the art
critic's detail field. Written into HANDOFF as the next smoke step.

## Art
1. The warp folds and pops with zoom: **accepted** (off by default; metres, under half a cell when on).
2. Fire lights the smoke and nothing else; flames in rock: **accepted.** The ground round each lit patch through
   fx::emit; tongues only where the air is open (not rock; plants count as open).
3. Halo shape, beige mixes, lights popping: **accepted** for the colour (each grid takes its strongest light's colour)
   and the popping (each patch's light eased in and out over 0.3 s, also after the patch goes out). The halo shape
   (a point per patch rather than the burning gas) is **deferred** to the director's answer on the glow following the
   gas; `energy_art::FIRE` replaced by `look::FIRE`.
4. Tongues re-rolled 12 times a second: **accepted** (smooth wander, about 0.6 Hz). The bullseye drawing of a tongue
   is the fluid fire's drawing (stage 2), deferred.
5. Held smoke a flat grey ceiling: **accepted** (the wind, cinematic 1).
6. Thin old smoke as 1 px scratches: found, not fixed (predates the pass; noted).
Challenge (a detail field over the view, wavelet turbulence): **deferred**, the better form of the warp; next smoke
step in HANDOFF, with the cinematic critic's view grid.

## Performance
1. Off-screen grids read stale coarse copies: **accepted.** Idle-grid stepping is off by default (it gained nothing
   measurable); when on, a grid near the view is tested before "empty", and "empty" needs 2 s with nothing put in.
   The copies' freshness stamp is unchanged; with every grid stepped every frame, each copy is written the frame it
   is read.
2. No whole-frame numbers: **accepted.** The stress bench at real speed, morning build against today's, two runs a
   side: see the table at the end of this file.
3. No saving under blasts: **accepted as a gap.** The box is the whole grid while a front crosses it; the smoke
   budget (the challenge) is the way at many grids, deferred.
4. The fire's cost unmeasured: found, not measured in time; noted.
5. The hot-blob figure: from out/tape/abBoxS (split timing, the box-on half 2.95 ms after the bottom was boxed),
   overwritten by later runs of the same name; the later run reads 4.56/3.43.
6. DFT_TEST_BURN read every tick: **accepted** (read once). It stays a test switch outside the recording, run with
   DFT_NO_RECORD.
7. The drawing's cost of the warp: moot with the warp off.
Challenge (a card-time budget for the smoke): **deferred**, written into HANDOFF.

## Whole frames at real speed (tools/perf/stress.py, no smoke timers, two runs a side, 1280x720)

| Scene | Build | fps low | frame max (ms) | frames over 20 ms | over 33 ms | whole-frame p95 |
|---|---|---|---|---|---|---|
| 1kt | morning (base) | 59.9, 59.9 | 17.4, 17.5 | 0, 0 | 0, 0 | 17.1, 17.2 |
| 1kt | today | 59.9, 59.9 | 22.1, 17.5 | 3, 0 | 0, 0 | 17.2, 17.2 |
| salvo 8x1kt | morning | 59.9, 59.9 | 17.5, 18.0 | 0, 0 | 0, 0 | 17.2, 17.2 |
| salvo 8x1kt | today | 58.8, 59.9 | 30.3, 17.5 | 3, 0 | 0, 0 | 17.2, 17.2 |
| 10x100kt in 1s | morning | 59.9, 59.9 | 17.5, 17.5 | 0, 0 | 0, 0 | 17.2, 17.2 |
| 10x100kt in 1s | today | 59.9, 59.9 | 17.6, 17.5 | 0, 0 | 0, 0 | 17.3, 17.2 |

Both builds hold 60 fps here; the smoke's saving does not show in whole frames on this PC (the frame is held by the
display). Today's build had 3 frames over 20 ms in one of its two runs of 1kt and of the salvo (none over 33 ms); its
other runs were clean. Found, not explained (noise, or a grid rebuilt as the holds grow it): to watch.
Likely cause, from the game's own logs: the long frames fall at 32-33 s, where every run (the morning's too) builds a
second grid and merges it; today's long frames came only in its first run of each scene, the second runs clean, which
fits the new passes' shaders being compiled on first use (a cold cache after a changed build), not the smoke's work.
Not proven.
