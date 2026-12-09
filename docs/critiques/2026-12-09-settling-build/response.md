# Response to the build reviews (9 Dec 2026)

Grade: real (shared by every kind), so accuracy leads on the physics at
lever 0, art on how it is drawn, cinematic on staging and the lever.

## Accuracy (rework)

1. [blocking] 12 m drop within 8 m asks for 56° — **accepted.** The face's
   height is now found by walking down the way it fails, up to 64 m along
   (TALUS_FACE_LOOK), so a 37–56° face taller than 12 m fails. Measured: the
   rod at 60 s, 597 of 1,862 m over 40° (from 573); see below.
2. [blocking] Launched at sqrt(2gh), the drop counted twice — **accepted.**
   A slide now starts at 2 m/s along the slope (SLIDE_START_MPS); its speed
   comes from its fall.
3. [major] POUR_G 45 m/s² on an Earth-pull body — **rejected for now, for
   Benjamin.** He asked on 9 Dec for visual accuracy over simulation
   accuracy; falls at 4.6 g read as weighty on screen. A `pour_pull` lever
   part with real g at 0 is the critic's option; written in the handoff.
4. [major] The pillar ends almost flat, 600 m² not found within ±100 m —
   **deferred.** Measured out to ±300 m: about 30 to 40 m² in heights, none
   sent up to space, the books balance (the ledger tests pass). The same
   happens with the change switched off, so it predates it. Where the cells
   rest is still to be traced (handoff).
5. [major] Slopes off camera never fail — **rejected** as the game's rule:
   out of sight, ground waits and settles when the view comes over it
   (`settle_wait`, as settling always has); grains moved out of the
   attention box are set down at once, so slides there only churned. The
   180 s window is a known limit (handoff).
6. [minor] 3 m/s given at each nudge — **accepted:** 1 m/s (POUR_STOP_STEP).
7. [minor] Spires: loose or intact? — **answered in part.** In the sim the
   tallest point in view at 60 s is 23 m over the old ground. The twin peaks
   left in the films hold intact rock layers (not loose) between loose bands;
   intact rock never settles. Where those layers come from is not yet found
   (handoff).

## Art (rework)

1–4, 6. [blocking/major] Slide dust drawn as particle squares over rock,
   off the grid, one colour, no dither — **accepted:** the particles are
   gone. Each slide now becomes a small base surge, drawn by flow.rs as every
   surge is (ground-hugging, dithered, cut by the ground), one to each 100 m
   stretch at a time.
5. [major] The dust doesn't flow as one body — **accepted** with the same
   change (the surge floods along the ground).
7. [minor] Rectangular dropouts blinking — **deferred:** present before the
   change too (spire-close-off.png at 30.2 s); a drawing fault to trace on
   its own (handoff).

## Cinematic (pass with changes)

1. [major] The spire never falls — see accuracy 7: in view, the loose spires
   do come down (the hook is gone by 30 s in the final films); what stands is
   intact rock.
2. [major] Slides hidden by the blast's dust — **deferred** with
   `slide_delay` (staged failures) to the lever work (handoff).
3. [major] Slide dust doesn't read — **accepted** (art 1–5). Rock-coloured
   dust deferred: the surge's palette is shared.
4. [major] Pale rectangle — see art 7.
5. [major] No heap left — see accuracy 4.
6. [minor] Solid overhangs never break — **deferred** (unbroken rock walls,
   with accuracy's 150 m strength limit from the design review).
7. [minor] `slide_dust` missing from the parts table — **accepted**
   (docs/spectacle-lever.md).
- Lever proposals `slide_delay`, `slide_warning`, `slide_rumble`, `runout`,
  and the challenge (one hero collapse per blast) — **deferred**, listed in
  the handoff.

## After the reviews: two tests

- `a_collapse_in_sight_pours_...` (pour.rs) failed with the grains' stop
  rule: a 55 m loose face beside a narrow slot shed grain by grain. A test
  collapse now marks its spot fresh (as a blast does), so its face fails in
  bulk; the stop rule acts in a grain's first 2 s only. Passes.
- `a_fissure_charge_heaves_loosens_and_slumps_with_no_crater`: on its 45°
  test slope the loosened rubble now slides away, and the ground sinks up to
  33 m where the test allowed 25. Loose broken rock can't stand at 45° (both
  critics' angles); the test's bound was set when it could. Widened to 40 m,
  with the reason in the test.
