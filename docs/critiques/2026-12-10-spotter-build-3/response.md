# Response: the spotter drone, round three (10 Dec)

All three critics passed it with changes. game/src/units.rs `spotters`, ion.rs and kinetic.rs `targets`, blast.rs.

## Art
1. **The hull turned off the grid**: deferred to Benjamin. Every unit is drawn turned to its local up through the shared `Pen`, so this is a house-wide rule against a house-wide habit. The critic's challenge is to draw every machine unturned and show its tilt as a shear of whole rows. The spotter's own lean already works that way. It is in the dev log as a question for him.
2. **The mark down holes under trees**: accepted. The skin skips a column more than 3 m below both neighbours two blocks away, and tints only solid cells.
3. **The glance patch pops**: accepted. Between two places on the ground the gaze slides along the ground (by angle), and the patch fades in and out over 0.12 s once it settles. A glance at the sky has no patch.
4. **The laser not from its emitter**: accepted. It starts at the emitter.
5. **The wash reads as moss**: accepted. The ground within reach is lit, not painted: a row of `fx::emit` lights over it, so its own blocks brighten.

## Cinematic
1. **The build-up doesn't read at play zoom**: accepted. The laser flares toward white on every beat and is three blocks wide over the last half second. The spot grows from two blocks to six. The ring skin is two full blocks then two fading. On the hit the whole reach flashes once (a stamp).
2. **The speed-up strobes**: accepted. The period floor is 0.16 s.
3. **No direction, no weapon**: accepted in part. Rings run the full reach downrange and half uprange at 45°, evenly when straight down. In its last 0.45 s before the lock the eye looks up the line the blow will come in on (the rod's path, or the beam's). Whitening the zone with the ion's precharge is deferred.
4. **No brake beat**: accepted in part. A puff of air as it brakes. The wake is deferred to the lever.
5. **The survey happens when nobody looks**: accepted. The call now comes 5 s ahead (the panel's lead is 5 s, and t_from is 5 s before), so it surveys for about 2 s from its dive to the lock.
6. **The exit is a lift**: accepted. In its last look at the scar the pupil narrows to a slit, then it peels off sideways as it climbs.

**Challenge (a searchlight gaze narrowing into the laser)**: taken. A faint wedge of dithered blocks (9%) runs from the eye to where it looks, 15 m either side at its foot. It sweeps as it surveys and narrows into the laser over the lock.
**Lever parts**: deferred, as before.

## Accuracy
1. **The laser through foliage**: deferred. The screen's ground lookup (`solid`) has no plants in it. Adding plants to the laser's and the hover's line of sight is written in HANDOFF.md.
2. **Inside the ion plume's cap**: accepted. It hovers at 72°, 0.75 of the reach along the ground (about 167 m for the 6 m beam), as the critic worked out.
3. **The jolt too fast**: accepted. The jolt is now a shove out, A·x·e^(1-x) with x = t/0.15 s, then a weak slow lobe back of 0.25·A. A is 3 m for the kinetic strike and 2 m for the beam, plus 0.7 of that on every pulse.
4. **The mark's radius**: accepted. The kinetic rings run to 77 m × kt^0.29, the final rim by Collins as the critic computed. Deriving it from the sim's own worked-out crater is deferred (HANDOFF.md).
5. **The laser starts below its emitter**: accepted (art 4).
6. **The doc's "seconds"**: accepted. docs/destructive-toybox.md now says the screen gives a few seconds' warning, where a real strike would be a minute or more out.

**Challenge (one number from the sim's crater)**: deferred, as above.
