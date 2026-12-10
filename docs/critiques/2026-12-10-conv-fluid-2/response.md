# Response: the conventional charge's cloud as a fluid, round two (10 Dec)

Commit 9ce732c.

## Accuracy (rework)
1. **No pressure projection**: deferred to Benjamin. A projection (or the critic's axisymmetric r-z solve) would change the shared fluid core under the ion cannon's plume, which he signed off; it is a change to make with him, and to time. Written in HANDOFF.md. The cloud's roll is still driven by placed flows in the cloud's rising frame.
2. **A horseshoe that splits**: accepted in part. The outward push at the rim is halved. The pair is still the shape-maker; the projection in 1 is the real fix.
3. **Leaning in still air**: accepted. Its lopsidedness is on the lever: `smoke_lean`, real 0, movie 2 (today 1). At 0 the two sides of the ring are equal.
4. **The stem comes apart**: accepted. Soot and dust are now one plume with two tracers (`Source::tint`). The stem's dust is poured at the ground and carried up into the cap with the rising frame, so the column joins the cap. It is fed for 0.6 of the cloud's life (it was 2 × the rise time + 8 s), after which it rises off.
5. **Dust vanishing on a timer**: accepted. Thinning is 150 s (was 40 s and 30 s). The fade into space goes by each block's own height (`plume::space`), so ground dust no longer fades with the cap. Settling at Stokes speeds is deferred: the dirt rain (knots laden with rock falling out of the cloud) carries the coarse fraction down.
6. **smoke_life's real anchor**: accepted. The lever doc notes it is not the real anchor (minutes, for a kiloton HE cloud's dust).
7. **The cap all soot**: accepted. A quarter of the fireball's knots are rock dust.

**Challenge (axisymmetric r-z with a pressure solve)**: deferred with 1.

## Art (rework)
1. **The pop** (blocking): accepted. The cause was the blast's whole life, which ended at the cloud's life; it is now 15 s longer with fluid smoke, so the plume thins out first.
2. **Two objects** (major): accepted (accuracy 4): one plume, two tracers, as the challenge asked.
3. **Simple rounded shapes**: in part. A gentler rim, lean on the lever, dirt rain from the underside. Lobes bulging 15% of the radius are not measured yet.
4. **Grain fixed to the screen**: accepted. Each block's roll is keyed to the plume's carried frame (`carried`, added up over its steps).
5. **20 Hz judder**: accepted. Between steps the picture is shifted by the frame's motion since the last step (`put_runs_cached`'s shift).
6. **The crater dust box**: pre-existing, another beat; noted in HANDOFF.md.
7. **Little density structure**: open for round three.

**Challenge (two tracers)**: taken.

## Cinematic (pass with changes)
1. **Two bodies**: accepted (as above).
2. **Lit top as bright as the sky**: accepted. The cap's cooled smoke sits darker on its palette (`Style::tone` 0.68 against 0.52).
3. **The box over the crater**: pre-existing (art 6).
4. **The same shapes every time**: in part. The lean is per shot and the dirt rain falls differently each shot. Lobes breaking out by the shot are deferred.
5. **Nothing thrown sideways**: in part. The six laden knots are now dust-tinted and full strength in the same plume.
6. **The inside barely moves**: open for round three.
7. **The ending off screen**: the films for round three are framed to show the whole life.

**Challenge (dirt rain)**: taken. Knots laden with rock drop out of the cap's underside at 1.5 a second, falling out of its rising frame by their load.
**Lever parts**: `smoke_lean` added; `smoke_black`, `smoke_fire`, `smoke_roll`, `dirt_rain` deferred.
