## Cinematic critic: the smoke module, second build round

**Verdict:** pass with changes. The shove and the merging now work as Benjamin asked for. But the opacity push has flattened the big clouds into cut-outs, a forest burst comes up paler than bare ground, and the hard 60 s life ends a 1 Mt before it gets its payoff.

**Grade:** Real (nuclear, conventional). Science leads at spectacle 0, so my asks go on the lever above 0. How the clouds are drawn is art's call.

### Findings
1. [major] **Opaque clouds have lost their inner life.** The 100 kt cloud at 40 s and 58 s (out/crit12/1kt-then-100kt-frames/shot-040.00.png and shot-058.00.png) is one lump about 1.3 km across, with no stem and no cap. Inside it there are only three tones of speckle, sampled (100,90,83), (137,124,113) and (155,141,127), and nothing lights the top or shades the underside. The sea cloud (sea-1kt, 6 to 45 s) is flat white, sampled (224,224,230) and (247,247,252): it reads as cotton wool. Looking through each cloud's own width (smoke_draw.wgsl, the new `depth`) pushes alpha to 1 across the inside, so the density changes he praised are gone (taste, 9 Dec: "subtle changes in density... volumetric and alive"). The 100 kt silhouette is a ball sitting on the ground, the "weather balloon" he rejected on 9 Dec. Fix: keep the opacity, and show the density as light and shade instead (see Challenge).
2. [major] **The 60 s life cuts the 1 Mt off before its payoff.** In 1mt.png the cloud at 45 s is about 90 x 105 px at 25 m/px (2.3 km wide, 2.6 km tall). By 55 s it has gone to dark static, and at 60 s nothing is left. The biggest blast in the film leaves the smallest mark on screen and never forms a cap. This follows his ruling of 12 Dec ("at most 60 seconds"), which was given while watching 1 kt clouds. I'm raising the conflict rather than choosing: ask Benjamin whether the cap was meant for every yield. Also, the lever's `smoke_life` part (real 1.0, movie 1.8) isn't read anywhere in game/src/smoke/mod.rs, and `life_s()` clamps to 60 (mod.rs:172), so that part of the lever does nothing for this module.
3. [major] **A forest burst doesn't read as burning plants.** The burst on the wooded hill (two-1kt, the 5 s blast) rises pale olive, sampled (153,153,136) and (173,173,154) at 45 s. The burst on bare ground is brown, (102,85,85). The plants make the cloud lighter, not sootier: `smoke_plant_soot` at 0.025 a cell barely shows. With R equal to G, the olive also reads greenish against the lavender sky, more like a chemical cloud than smoke. I'm extending his 12 Dec ruling ("imply what kind of material may be mixed up"): the cloud's colour has to tell you at a glance what the ground was.
4. [minor] **On black space the fade turns to static.** At 1 Mt, 55 s (1mt-frames/shot-055.00.png), the quarter-step dither leaves dark grey speckle that reads like a burnt-out sprite. Over the lavender sky (two-1kt, 56 to 62 s) it thins evenly and quickly, as he asked. [defers to art]
5. [minor] **The interaction film can't be read.** In 1kt-then-100kt at 4.5 s, the 1 kt cloud is about 20 px across at 6 m/px, so you can't see whether the 100 kt front shoves it. The shove does read well in two-1kt: by 20 s the first cloud has been torn into a hook about 600 m across, plus a ring. That is the best beat in the set.

### Spectacle on the lever
- `smoke_shove`: a movie end of 30x is fine. At 0.8 it already makes the hook.
- New, `smoke_material`: how strongly the ground colours the cloud. At 0, today's tint. At 1, soot from plants 4x (a forest burst comes up black), the ground's hue pushed 1.5x, and steam over water lasting longer.
- New, `smoke_underlight`: the fireball and the fires on the ground light the cloud's underside, in palette steps. At 1, the underside glow lasts 3x the fireball's life.
- New, `smoke_stem`: the afterwinds draw the stem up into the cap after a nuclear burst. At 0, the real draw. At 1, a stem fed into a flattened cap, so 100 kt and up reads as a mushroom inside its 60 s.

### Challenge
Keep the opacity Benjamin wanted, and draw the density through light: each block's tone comes from the mass of smoke between it and the sky (the light slot is already worked out every fourth frame). A thick cloud then has a bright, lumpy top, a dark belly and visible folds where the fluid has curled. That gives back the "alive" variation of 9 Dec without going thin, and it all comes out of the fluid itself, as his 10 Dec ruling on knots requires. Today the light slot changes almost nothing you can see.

### What I'd need to see
- A 1 kt cloud at 2 m/px, filmed before and after a 100 kt goes off 1 to 2 km away. One grid per cluster coarsens the small cloud: does its detail survive?
- The same forest burst and bare-ground burst filmed side by side.
- 1 Mt filmed at 10 m/px.
- spectacle 0 against 1 for `smoke_shove`.

### Confidence
Medium. It rests on the frames and pixel samples above and on the draw shader's diff. I measured from the full-size frames. I haven't watched any of this in motion.
