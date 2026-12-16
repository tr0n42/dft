# Answer to the build reviews (art, cinematic) and the director's answers

The director's answers are in docs/art-direction/2026-12-16-accumulator/answers.md (it revised
its style choices 4, 5, 6, 7, 10, 11 and added 12). Built from them the same day.

## Art critic (rework)

1. Shins long rigid bars: **accepted**, the director's choice 4 (a buttress and a pier: thigh 66,
   shin 72, pier 32 on a 16 m plinth, widest at the hip, swellings every 11 m, 3 m wider; the inner
   legs frame the heart). Numbers in data/machines.toml [accumulator].
2. The heart lights the air, not the belly: **deferred**. The director's route is the light pass
   counting machine blocks as solid (fx.rs `solid_at` treats only the ground as solid), one engine
   for every light; a recolour inside energy_art.rs would be a second lighting engine, which is
   Benjamin's call. Added meanwhile: a pool of the heart's light on the ground under it, sliding
   with the swing (the ground is solid, so it lights today).
3. Hearts 2-4 not the lightest value: **accepted**. Fusion: the core 72% of the width, cage bars a
   block thick. Antimatter: two shells split open toward the camera, the core through the gap,
   the cut edges lit. Black hole: Luminet's eye (a tilted, ragged disk, its approaching side two
   steps brighter, a black hole, a lensed arc over it).
4. The fish heart: **accepted, and the cause found**: the turn bakes models in whole columns, as
   for a box, so a round organ grew a flank lobe beside it. The heart is now drawn face on at
   every turn.
5. The heart pops: **accepted** (choice 12). Its blocks change one by one in an ordered dither
   across a palette step, always on the palette (no mix with dark). The device change (the moult)
   is still a swap: **deferred**, see cinematic 5.
6. Tendons invisible: **accepted**, drawn in bone with a lit edge.
7. Stack smoke flat: **deferred**. Both critics found it; the director tightened choice 11 (soot
   darker than the hull, a lit top rim). It is the smoke module's stack pour, the open item since
   15 Dec.
8. Plain hull, legs the hull's value: **partly accepted**: the legs a value step darker (far ones
   two), the front a tower (mid 0.66 of a 46-50 m front). The face's biomechanical organs are
   still open.
9. Ships: **accepted**, the director's answer A5: a teardrop fattest in its rear third, tapering to
   a tip (no separate tail), plates overlapping with a lit lip and a shadow when empty, small
   islands on a glowing membrane full, a highlight on the swell, the light rim.
10. Code: the palettes are copied because energy_art.rs is shared with the viewer and has no
   Bevy; **deferred** to moving look.rs's palettes into a module both can use. The fuel's colour
   and the stack light stay hard-coded for now.

## Cinematic critic (pass with changes)

1. No hit at the footfall: **accepted**: a 4.5 m drop in 0.45 s as the foot lands (seconds, not a
   share of the stride), a 15% rebound, recovery over 2.5 s. The sideways dust and the undertrack
   (the director's answer: the ground's own layers bowed in a lens under the foot, fading over
   40 s) are **deferred**: they need the ground's drawing to take marks.
2. The heart sways: **accepted**: a damped pendulum kicked as each foot lands (period 11 s,
   dying over 12 s), flaring at the bottom of each swing: its vents step up, its cradle lights, and
   the pool of light on the ground under it brightens.
3. Smoke: **deferred** (art 7).
4. Feeding has no consequence: **deferred** (the pulse down a sinew to the heart, the stacks
   coughing): next, with the "one clock".
5. The device change a swap: **deferred**: the moult (dark first, the shell breaking, the bare
   core held white, regrowth; the director's answer Q3) needs the simulation to change a device
   over time. The viewer's refit read a renamed number (`reactor_hang`): **fixed**.
6. Underlight: art 2. 7. A second bright thing (steam and dust): **deferred** with the smoke.
8. Export pods are lamps: **deferred**.
Spectacle lever parts (acc_footfall, acc_censer, acc_heart_light, acc_feed_pulse, acc_belch,
ship_gulp): **deferred** until the motions they scale exist.
