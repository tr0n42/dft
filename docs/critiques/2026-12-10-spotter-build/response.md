# Response: the spotter drone, round one (10 Dec)

Commit 61b3ec2 and after. The drone was rebuilt in game/src/units.rs (`spotters`, `SPOT_ROWS`), with its timings in ion.rs and kinetic.rs `targets`.

## Art
1. **2 m blocks** (blocking): accepted. It is redrawn in 1 m blocks at the same 26 m: `Pen { half: 0.5 * cell_px }`, a new 27 by 24 hull (`SPOT_ROWS`).
2. **A second player colour**: accepted. It now wears the swarm's own colour (`lights.rgb()`, passed in from drones.rs as `lc`), and its telltales pulse with `Lights::pulse`. `spotter_hue` and `spotter_colour` are gone, and so is the entry in data/tune.toml.
3. **Tendrils joined at corners**: accepted. Each tendril is one quadratic curve drawn with `Pen::line` (edge to edge), coloured by its place along the curve, not by its position on screen. They trail against its motion and whip when it brakes.
4. **The eye doesn't survey; random glare**: accepted. The glances now go out to four reaches either way along the ground and up to the sky and the swarm, each lasting 0.5 to 1.1 s and swung to in 0.18 s. The iris can sit anywhere in the socket (it is masked to the eye's blocks). There is no random glare: it is steady while it looks about, and flares white-hot only during the lock-on. A dim patch of its light marks where it looks.
5. **The mark can't be read; the spot ignores the slope**: accepted. The rings are now light: the shared light pass (`fx::emit`) at each ring's two points just over the ground, so the ground's own blocks light up. Each ring is also drawn as a half circle down into the rock under the spot, in quarter steps of opacity, dithered. The flat spot patch is gone; the spot is a light.
6. **The laser stops dead at the smoke**: accepted in part. The laser now ends at the first rock or thick smoke on its line, at a lit spot (`fx::emit`), which the smoke catches through the shared light catch. It also goes off 0.5 s after the beam lands (cinematic 5), so it rarely meets the plume now.
7. **Two marks on a kinetic strike**: accepted. The red diamond is gone from kinetic.rs. The spotter's mark is the only one.
8. **Laser blocks not on whole pixels; 0.85 opacity**: accepted for the spotter. Its laser is now ground-grain blocks (`cell_block_over`, rounded to pixels), fully opaque and dithered only as it fades in and out. The shared `block_line` is left as it is, because other machines use it; the fix there is deferred.
9. **The arrival slams in**: accepted. It now comes in from 180 m over its place and 90 m aside: fast at first, braking hard, 6 m past its place and back, then settling.

**Challenge (draw the mark with the light pass)**: taken, together with the cinematic challenge. At play zoom the light's 3 m skin is one or two pixels, so the half rings in the rock carry the mark there.

## Cinematic
1. **The mark** (blocking): accepted. The rings now close in on the spot, the cross-section of a sphere closing, as half circles in the rock with the light at the surface. The tempo runs from a ring every 0.5 s to one every 0.12 s as the blow nears, and the last ring reaches the spot as it lands. The outermost ring is 0.6 of the reach (at least 60 m).
2. **The eye doesn't survey**: accepted, as art 4, including the gaze patch.
3. **Nothing on screen after the press; no lock-on**: accepted. It starts at the call (4 s before the blow, from the panel) from 180 m over its place: dive, brake, overshoot and settle (0.35 s), about 0.6 s of survey, then a 0.3 s lock. In the lock the iris flares and the pupil narrows to a slit, then the laser snaps on.
4. **Not intimidating; flies like a lift**: accepted in part. The new hull has an angry bone brow in a V over the eye, pincers curling in and telltales. It leans into sideways motion, its tendrils trail and whip, and the air shock of a blast rocks it. Size stays 26 m; `spotter_size` is not added (deferred, below).
5. **The laser stays on through the whole beam**: accepted. It goes off 0.5 s after the beam lands, unless the beam sweeps (then it leads it).
6. **Two marks on a kinetic strike**: accepted (art 7).
7. **A spotter on station should take the next call**: deferred. Calls are independent today, and joining them needs the spotter to have a life of its own. It is written down in HANDOFF.md.

**Lever parts** (`spotter_size`, `spotter_mark`, `spotter_lockon`, `spotter_buffet`): deferred. The lock-on and the jolt are built in at one strength; putting them on the lever waits for Benjamin's look at it.

## Accuracy
1. **The side switch at 35°**: accepted. It hovers at 60° above the ground as seen from the spot: downrange of a strike steeper than 45°, uprange (and at least 20° over its path) of a shallower one.
2. **Inside the ejecta's reach**: accepted. At 60°, it is above the 45° curtain. Its distance along the ground is 1.1 reaches (at least 160 m), and for a beam the reach now grows with the cube root of its power.
3. **The laser goes through rock**: accepted. The laser ends at the first rock. The hover is chosen with a clear line to the spot: the other side if not, then 75°.
4. **Still as the blast passes**: accepted. The air shock reaches it at 340 m/s from the hit and rocks it: a tilt and a sideways shove, damped over half a second.
5. **Lead time short for a real strike**: deferred to Benjamin. A 4 s lead is the panel's test feel; a 10 s or longer lead for real strikes at lever 0 is a game-feel call.
6. **The dive is very fast**: accepted as a spectacle matter. It drops 180 m now, not 600 m.
