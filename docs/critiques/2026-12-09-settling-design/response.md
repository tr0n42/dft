# Response to the design reviews (9 Dec 2026)

All three critics, separately, made the same challenge: don't move cells
from column top to column top; cut the over-steep wedge loose and hand it to
the existing pour as grains moving downhill. **Accepted:** that is what was
built (src/units/talus.rs). The build is reviewed in
docs/critiques/2026-12-09-settling-build/.

## Accuracy

1. Neighbour-only test can't tell 35° from 45° — **accepted.** Tops are
   compared over a baseline of 1 to 8 columns (TALUS_LOOK).
2. Slopes against a grid-snapped down — **accepted.** Each column's top is
   its distance from the body's centre; columns are a metre apart along the
   arc.
3. Can't fix the evidence; find why settling refuses — **accepted.** Traced
   on the critics' own recording: the spire's cells are loose rubble, but
   each has ground beside it, so the cell rules (`could_settle`) see a
   stable 45° staircase; soil, clay and leaf litter mixed through the pile
   aren't loose and act as anchors. The wedge release passes through gaps
   and pores. Pores turned out not to be the cause (none at 30 s).
4. Timing by passes, not gravity — **accepted.** The wedge's grains move
   under the pour's pull with a starting speed of sqrt(2 g h).
5. Run-out law (axisymmetric vs planar) — **accepted** as a correction; the
   check is not used to tune. Run-out comes from the grains' motion.
6. POUR_G is 45 m/s², not Earth's pull — **deferred.** True and noted;
   Benjamin, 9 Dec, wants visual accuracy over simulation accuracy, and
   falls at 4.6 g read well on screen. Recorded in the handoff.
7. Part 2 already exists and would freeze grains at the top of their arc —
   **accepted.** No new set-down rule; instead the stop-angle rule: a grain
   on ground keeps moving along while the ground ahead drops away steeper
   than 31° (pour.rs, POUR_STOP_DEG).
8. Unbroken rock walls need a height limit — **deferred** to the crater
   work (the crater's planned shape); not shown here.

## Cinematic

1. Today's aftermath stands still at impossible angles — **accepted:** the
   problem the build addresses.
2. Even diffusion reads as melting; use two angles — **accepted.** Fails at
   37°, runs to 31°, as a wedge in one go.
3. Run-out needs momentum — **accepted** (grains with a starting speed).
4. Dust — **accepted.** Each slide raises DUST-palette dust in world blocks
   where it comes down, on a new lever part `slide_dust`.
5. Speed tied to the CPU budget — **accepted** in part: 30,000 cells a tick,
   above what was used in tests (at most about 6,000).
6. Angle by material — **deferred** (one angle and its noise for now; the
   art critic asked for one angle to keep one texture).
7. No pops when grains set down — **deferred** with art 4.
8. Readability rules — **accepted:** docs/art-style.md §7, with "one body"
   and "events in the aftermath".
- Lever parts: `slide_dust` **accepted**; `runout`, `slide_cascade`,
  `slide_boulders`, `slide_rumble` **deferred**, listed in the handoff.

## Art

1. `show_fall` can't draw the slide — **accepted:** slides go through the
   pour, which draws grains moving in any direction at every zoom.
2. Overhangs and see-through rubble — **accepted** in part: the wedge passes
   through gaps; cells hanging under a cap fall by settling as before.
3. No dust — **accepted** (as cinematic 4).
4. Landing pops — **deferred:** no new set-down rule was added; easing the
   landed ghost is left for a drawing pass (handoff).
5. Carry the look byte — **accepted** as it stands: landed loose grains come
   back as RUBBLE (`poured_landed`); scorched rubble landing as RUBBLE loses
   its char — deferred, noted.
6. One angle of repose — **accepted** in part: slides and grains rest at 31°
   ± 3°; cell-by-cell settling keeps its 27° rule (two over, one down).
7. Readability rules belong in art-style.md — **accepted.**
