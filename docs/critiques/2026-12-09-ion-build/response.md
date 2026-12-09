# Response: the ion cannon (build), 9 Dec 2026

Reviews: accuracy.md (pass with changes), cinematic.md (rework), art.md (rework).
New films after the changes: out/ion2/v90.png (1 m a pixel), out/ion2/wide.png (2 m a pixel, shows the beam from the sky, the plume and the spotter drone), out/ion2/sweep.png.

A note on time zero: the films' "t+0" is when the test blast is called; the beam reaches the ground at t+1 s (its precharge is the second before). The briefs said the beam reached the ground at 0, which is why the 0.05 and 0.3 s frames showed nothing. In the new wide film the contact is at 1.0-1.2 s: a white flash, sparks, the hill lit, a screen shake.

## Accuracy
1. Spray 6-17x too slow [blocking]. **Accepted.** JET_MPS 70 to 300 m/s; `ion_spray` real 0.5 to 1.0 (movie 1.5); sideways spread 0.7 to 0.3 of the speed (a jet up a shaft is collimated). Arrival delayed by depth/v: **deferred** (droplets still leave from the mouth at once).
2. Plume 13-20x too low, not buoyant [major]. **Accepted.** The plume is now a thermal let go each pulse at the mouth, rising at 1.3 sqrt(g r) and widening a quarter of its rise (Morton, Taylor and Turner); upright whatever the beam's slant, left where it was let go during a sweep. In the wide film it is ~1 km tall at 25 s and rises out of frame by 50 s. Not the full 10-15 km: it is drawn, not modelled, for 40 s.
3. Lining charged for 1 m, lever makes the shaft shallower [major]. **Accepted.** The beam pays for a 5 mm skin (SKIN_PAID_M); the drawn metre and the lever's extra are free. The 6 s shaft went from 287 to 377 m (90°), 282 to 337 m (40°): tests/ion.rs.
4. Spall every tick, behind the lining, free glass [major]. **Accepted.** Spall once a pulse (`spall` flag set at each pulse), from the lining outward, thrown as broken rock, not glass.
5. Mouth doesn't flare [minor]. **Deferred** with the vent model (below).
6. Air channel blast radius [minor]. **Deferred:** the 10% air share is the device's (spectacle); the contact ring stays.
7. Glass density, slice blanket thickness [minor]. **Rejected for now:** the game keeps a cell's mass when it changes material (same-density rule, materials.rs); the slice's blanket is the game's 2D bookkeeping, shared with every kind.
Challenge (one vent model: pressure, exit speed, spall depth, mouth flare, plume): **deferred**, written in HANDOFF as the next ion step.

## Cinematic
1. No impact beat [blocking]. **Accepted** (partly a time-zero error in the brief, above). Contact now shakes the screen (6 px x sqrt(ion_contact), dying over 0.6 s) and lights the hill for half a second, not one frame.
2. Plume hides the beam [major]. **Accepted:** the plume no longer climbs the beam's column; it rises beside it as thermals.
3. Focus leaves the frame [major]. **Deferred:** the player holds the camera in the game; the films' camera is fixed.
4. Scar a hairline, glass doesn't read [major]. **Partly deferred.** Each bed already turns to its own glass (obsidian, tachylite, silica glass...), but they are drawn alike. Tinting glass by its rock: deferred (art).
5. No arc, no ending [major]. **Deferred:** a last gout and a melt pool/plug (the challenge).
6. Nothing nearby sells its power [major]. **Partly accepted:** the spray now leaves at 300 m/s; the mouth flare is deferred.
7-8 [minor]. Deferred to art.
Lever ideas (ion_shake, ion_mouth, ion_heat_halo, ion_last_gout): written down in HANDOFF; ion_shake done as part of ion_contact.
Challenge (travelling incandescent head, melt pool, plug): **deferred**, next ion step with the vent model.

## Art
1. Beam blinks with each pulse [blocking]. **Accepted.** Each pulse eases from half to full and back (`look::envelope`), never off.
2. Pure white down the whole shaft [major]. **Accepted.** White only at the face (its last 1.5 widths); ION's pale blue steps up the shaft.
3. Plume a string of beads, not rising [major]. **Accepted:** the challenge taken: each pulse lets go a `look::cloud` thermal, FIRE cooling to dust.
4. Plume slides with the beam [major]. **Accepted:** thermals stay where they were let go.
5. Contact missing [major]. **Accepted:** see cinematic 1.
6. Sheath blocks 3-4x the grain [major]. **Accepted:** block size from the puffs on screen only.
7. Beam not clipped above the entry [minor]. **Accepted:** above where it enters it is clipped by the ground.
8. Hard-coded colours [minor]. **Deferred:** a habit across every weapon; one pass for all.
9. The white shaft lights nothing [minor]. **Accepted:** lights every 6 widths down the shaft, brighter at the face.
