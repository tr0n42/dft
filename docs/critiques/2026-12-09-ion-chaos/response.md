# Response: the ion cannon's smoke and light, rounds 1-4 (9 Dec 2026)

Covers docs/critiques/2026-12-09-ion-smoke-light/ (art), -2/ (art, cinematic),
-3/ (art, cinematic) and 2026-12-09-ion-chaos/ (art, cinematic). Benjamin's
rulings in between (taste/art.md, taste/cinematic.md, 9 Dec): the light
"without it looking like a fatter version of the beam"; the plume "like a
weather balloon", wanting side ejection and material blasting out; then "far
more chaotic". Commits 05744af, 55291c6.

## The light in the smoke (every round)
- Round 1 art (fatter column, no scaling at small widths, off-palette, second
  engine, pop at switch-off, gate): **accepted.** Smoke now catches the one
  light pass (`look::cloud` and the ion plume's field read `fx::LightField`),
  in quarter steps of the light's own colour, cooled smoke only; it dies away
  over 1.2 s after switch-off; no yes/no gate.
- Rounds 2-4 (no visible light; white not blue; teal from clipping; a tube or
  lanterns rather than a beam through smoke; reach not scaled with the beam):
  **accepted** in turn. Gain capped as one so the hue stays ION's; lights
  placed on the beam's own line at fixed steps, only where it crosses thick
  smoke, reaching 3 beam widths (art asked 2-3, cinematic 3-5).
- Art challenge (light marched through smoke density, self-shadowing):
  **deferred**; the field now makes it possible (game/src/ion.rs `Field`).

## The plume
- Weather balloon, symmetric lobes, speckle, mosaic of grains, FIRE vs DUST,
  nothing at the mouth after: **accepted.** Thermals thrown along 3-5 drifting
  jets plus bursts, painted as one density field at the ground's grain (art
  challenge, round 4), FIRE cooling to DUST, lit from above; a stem breathes 8 s
  after switch-off.
- Cinematic challenge, a collapsing fountain (round 2): **not taken**: the jets
  and field answer the same findings; open if Benjamin wants it.
- Width barely changed the show: **accepted**; a wider beam heaves a broader,
  lower plume, more and bigger chunks.

## Material thrown out
- Ejecta invisible, then confetti: **accepted.** Molten blobs per pulse, 1-4
  hero chunks with ember streaks, the rest small and dark.
- Blobs vanish on landing (art minor): **deferred.**

## Ending
- No end beat, afterglow invisible: **accepted.** A flare at the face, a bigger
  exhale, the glass lining itself glowing white to orange to dark over 7 s.

## Other
- Lightning in the plume (cinematic challenge, round 4): **accepted**,
  `ion_arcs` (real 0.5, movie 3).
- Widest beam leaves the weakest scar: **deferred** (depth is physics; a wide
  beam's own payoff, a glazed bowl or lava lake, is in HANDOFF).
- The 10 kt blast with the shared painter: checked, unchanged (art critic
  agreed, round 4).
- Lever parts proposed (ion_chaos, ion_hero_debris, ion_finale, ion_fork,
  ion_light, ion_afterglow, ion_burst, ion_spatter): **deferred**, listed in
  HANDOFF.
