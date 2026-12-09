## Art critic: the ion cannon's chaotic smoke, ejecta and beam light (05744af)

**Verdict:** rework. The plume is now irregular, but the chaos comes from noise in the texture, not from moving masses. The smoke is drawn twice as coarse as the ground and the 10 kt cloud, and the beam's light shows as round lanterns rather than a beam crossing smoke.

**Grade:** Real physics, never built. Science and spectacle split what is there between them. Art leads at every grade on how it is drawn: blocks, grain, palettes, light and motion. Everything below is that kind of finding.

### Findings

1. [major] **The smoke reads as static, not as masses.** Zoomed in, the w20 plume at 18 s (crop: out/critic-tmp/art-ionchaos/w20_18_edge.png, w20_18_glow.png) is salt and pepper: blocks of dark brown, mid grey and light grey mixed at random, with sky showing through single blocks. You can't see any billow, and the light-top / dark-underside banding (explosion-rules §2.6) is gone.
   - **Measured:** I counted runs of same-coloured pixels along each row inside the smoke. For w6, w20 and w60 at 22 s, 4,180 to 4,580 of roughly 5,000 to 5,800 runs are 1 or 2 pixels (one block). The 10 kt cap at 20 s (out/smokecheck/now-frames/shot-020.00.png) has an even spread of runs from 1 to 8 or more pixels, so it holds together as lumps.
   - **Cause:** up to 900 overlapping thermals, each with `rag: 0.8`, `holes ×1.6` and alpha 0.85 dithered in quarters (game/src/ion.rs:352-354). Stacking many independent hole patterns averages out to noise.
   - **Rules:** this fails art-style.md §7 "One body" ("not as speckle shimmering in place"). It also misses the 9 Dec taste lesson, which asks for "broken, churning, many-directional masses", meaning the disorder should be in the masses, not in the grain.
   - **Fix:** turn holes and rag down per thermal, and get the chaos from where the masses go and how they shear and tear apart. Or add the thermals' densities into one field and paint that once, so overlapping smoke turns into a single solid body with shading.

2. [major] **The smoke is twice the ground's grain, and doesn't match the parts beside it.** At 2.0 m a pixel the ground is 1-pixel blocks (crop ground.png: 2 m). The ion smoke's blocks are 2 pixels (4 m) at every width, because `blocks: 90_000` is spread over the whole plume's reach (`grain_r: h.grain`, ion.rs:360-361). The code comment says "The ground's grain"; the frames show it isn't. The 10 kt cap in the same view is 1-pixel, and so is the inside of the blobs (w60_blobs.png), so one blast shows two grains side by side. This breaks explosion-rules §2.2 and art-style §1. Fix: raise the block budget, or set each thermal's grain from its own size. Aim for 1 pixel at this zoom, matching the 10 kt cloud.

3. [major] **The beam's light in the smoke shows as round lanterns, not a beam through smoke.**
   - **What happens:** each thermal near the beam emits a disc of light of radius 1.1·rr at its own middle (ion.rs:334). In w6 at 18 s (w6_glow.png) the result is an oval glow about 100 m across. Its centre sits about 10 pixels to the right of the 3-pixel beam, and it steps down evenly from the middle outward, which reads as a stepped soft disc. In w60 at 10 s (w60_10.png) the beam runs through a gap in the smoke, with a lit orb on each lobe either side of it.
   - **Ruling:** I'm extending the 9 Dec ruling (light shown by the medium's own blocks, never as a copy of the source's shape): a disc set by the emitter's shape is the same mistake in another form.
   - **Width:** the lit area is 106, 148 and 296 m across for beams of 6, 20 and 60 m (pale blue pixels, 5th to 95th percentile). That is 18 beam widths at w6 but 5 at w60, so it doesn't follow the ruling that reach scales with the source.
   - **Colour:** the brightest lit blocks are mint, not ION blue: (162,184,183) and (151,184,183), with green equal to blue, against ION's green-below-blue. These are 7 to 12% of the lit pixels. The likely cause is the FIRE light from the blobs and the mouth mixing with ION light in the light field.
   - **Fix:** place several small emitters along the beam's line, limited to the dense cells of smoke the beam actually crosses, with radius about 2 to 3 beam widths.

4. [minor] **Molten blobs vanish in one frame when they land.** ion.rs:381 removes a blob, which is fully opaque, the moment it reaches the ground, with only 3 sparks. It leaves nothing behind where it hit, because the sim's glass lands somewhere else. That breaks "Nothing pops" (art-style §4). Fix: fade the blob over 0.3 to 0.5 s into a dark-red cooling block on the ground cell (applying the "ground marks drawn as the ground" ruling), or hand it off to the sim's droplets. Not shown in the stills, so I'm judging from the code.

5. [minor] **The blob trails are dotted lines.** One puff is left every 0.8 s (ion.rs:388), so trails show as evenly spaced arcs of separate small clumps (w20 at 22 s, crop w20_trails.png). They read as scattered sprites, and the even spacing is order, against the chaos asked for. Fix: puffs that stretch along the path and overlap their neighbours, at random intervals.

6. [checked, no finding] **The shared painter's change on the 10 kt blast.** At 20 s and 40 s fewer than 460 pixels differ, all from the sky drifting. In the fireball box at 1 s and 5 s the mean colour moves by 1 to 4 levels, within what one run differs from the next. Fireballs are left out of the light catch (`cool`, look.rs:466). The code reuses `look::cloud`, the palettes and `fx::emit`, and the sparks' colours now come from palettes. I found no hard-coded colours.

### Challenge
Paint the ion plume as one density field rather than up to 900 separate clouds. Add each thermal's churned density, already stretched along its own wander, into one grid. Then threshold it, apply palette and top-lit shading, and paint it once through `look::paint_rows`. The chaos then lives in the field's torn silhouette and in the separate masses moving apart, and every block is at the ground's grain. Smoke caught by the beam can then be lit wherever that field is dense along the beam's line. That fixes findings 1 to 3 together, and the result looks like the 10 kt cloud's family while still churning.

### What I'd need to see
- A 24 fps sequence of w20 from 8 to 12 s and from 20 to 24 s, to judge the churn's speed, whether blocks shimmer, blobs landing, and the lighting fading out at switch-off.
- w6 at 0.5 m a pixel, to check the grain when zoomed in.

### Confidence
Medium-high. The grain and colour come from pixel measurements; the lantern shape is plain in crops at three widths. Motion is not shown, so finding 4 rests on code alone.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\ion.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\look.rs, crops in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ionchaos\
