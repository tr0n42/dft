# Response: the spotter drone, round four (10 Dec)

All three passed it with changes. This is the last round tonight; Benjamin's eye decides from here.

## Art
1. **The mark down a hole under trees** (blocking): accepted. The skin works out the ground's top along the whole mark once. A column more than 3 m below the highest top within 6 m either way is taken as buried and skipped, as the light pass does (`TOP_SPAN_M`).
2. **Rings painted over the ground**: accepted. The skin is at most half opacity (1/2, 1/2, 3/8, 1/4 down its four blocks), so the ground's grain shows through. The light at the ring heads still carries the brightness.
3. **The laser cut in clear sky**: accepted. It stops at drawn smoke: `plume::shown`, the shown gas plus the knots' bodies, not the density field, which runs ahead.
4. **The gaze and iris pop**: accepted in part. The swing up the blow's incoming line and the swing down onto the spot at the lock are eased over 0.2 s. The cone no longer comes back after the laser goes off (it shows only before the hit). Within the survey, glances already swing over 0.18 s.
5. **The painted cone**: accepted. The gaze is now light: a row of `fx::emit` lights from the eye to where it looks, widening to 15 m, drawn by the one light pass in the air and on whatever it falls on.
6. **The puff's colour**: accepted. It uses STEAM.
7. **Engulfed in the linger**: accepted (accuracy 2 and 4). It backs off sideways now.

**Challenge (the whole mark as light)**: taken for the gaze and the lit zone. The rings keep a half-opacity skin as well as their light, because at play zoom the light's 3 m skin is a pixel or two (the cinematic critic, rounds one to four). That is noted for Benjamin.

## Cinematic
1. **The eye looks away at the climax**: accepted. It holds on the spot for 1.5 s after the blow lands. While the beam runs it glances only at the destruction (the plume over the spot, the mouth). There are no sky glances and no gaze light after the hit.
2. **The survey points at the wrong ground**: accepted. Glances are on the ground only, and the search narrows in: each glance's range shrinks from four reaches to half a reach by the lock.
3. **Lost in the plume**: accepted. It backs off sideways as the plume grows, up to half its height aside. As it leaves, its eye dims.
4. **The blow barely touches it**: deferred to the lever (`spot_knock`). The accuracy critic holds the physical shove to a few metres.
5. **The mark reads only up close**: noted; see art 2. Benjamin to judge.
6. **The same choreography every call**: accepted. Each call rolls its own drop height (0.75-1.25 of 180 m), side offset (0.6-1.4 of 90 m, from either side) and overshoot.
7. **The lock beat**: accepted. It drops 1.2 m in recoil as the laser fires.

**Challenge (the ground flinches under the rings)** and the lever parts: deferred (HANDOFF.md).

## Accuracy
1. **The kinetic mark twice the sim's crater**: accepted. The sim now passes the rim of the crater it works out (`Incoming::rim_m` = 1.25 × the transient crater's half width), and the rings run out to that. Without it (a salvo's warheads), Collins' gravity rim scales with the yield to the 0.26, not 0.29.
2. **The ion drone inside the plume**: accepted. It backs off sideways (9 m/s, up to half its height) as the beam runs. Whether the plume itself is too wide (wider than a real plume's 6-12° stem) is a question for the plume, written in HANDOFF.md.
3. **Air effects on airless bodies**: accepted. `SpotTarget::air`: no air, no braking puff, and the knock comes at +0.1 s and softer (the vapour, not an air shock).
4. **The back-off along the same ray**: accepted (as 2).
5. **The rod's sonic boom**: deferred (HANDOFF.md).
6. **The lead time out of step**: accepted. One constant, `units::SPOT_LEAD_S` (5 s), sets both the panel's lead and each weapon's arrival.
7. **A supersonic dive**: deferred to spectacle, as before.
8. **The strength crater's π_V** (outside scope): written in HANDOFF.md for the kinetic strike's own pass.

**Challenge (one envelope from the sim)**: partly taken (the crater's rim and the air). The ejecta angle, plume width and shock arrival from the sim are deferred.
