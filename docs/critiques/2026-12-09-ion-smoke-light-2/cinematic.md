## Cinematic critic: ion cannon plume, mouth ejecta, beam-lit smoke (build)

**Verdict:** rework. The "fatter beam" problem is fixed, but only because the smoke now hardly lights at all. The plume is still one cauliflower that floats away at the end, and the mouth throws almost nothing you can see.

**Grade:** real physics, never built. Physics settles the energy, the vaporised mass and the buoyant rise. I lead where physics leaves it open: the device, the beam and the sheath. Everything above lever 0 is mine through the lever: how hard the mouth throws, how wide the plume forks, how the beam lights the smoke. How the light is drawn is art's call.

### Findings
1. **[blocking] Benjamin's "flashlight through smoke" isn't there.** I measured the blue band with a script on the full frames at 18 s (blue minus red > 45). In each pair below, the first number is the beam in clear air above the plume (rows 40 and 90) and the second is the band inside the smoke (rows 250 to 400). w3: 7-8 px against 6-8 px. w6: 7 px against 3-9 px. w20: 24-28 px against 18-22 px. w60: 69-72 px against 54-78 px. So the lit band is the beam's own width, and the smoke itself doesn't glow. At w6 (out/critic-tmp/cine-ionlit2/w20-010-mouth.png and w3-010) the beam crosses the billows like a wire through cotton. At w60 (w60-010-plume.png) the blue speckle inside the smoke matches the ionised sheath in clear air above it, so it reads as the beam carrying on rather than the smoke catching its light. The code's falloff of 2.5 widths (game/src/look.rs:460) gets cut to nothing by the `thick` factor (look.rs:461). Instead: the light should follow the smoke's own forms, not a band around the beam. Make it the inside faces of the billows that face the beam, a block or two deep along each billow's edge, fading over the plume's radius rather than over beam widths. That way it looks the same at 3 m and 60 m, and it can never read as a second, fatter beam. Make it flare on each 0.8 s pulse, because the throb is the "flashlight". Also make the beam in clear air a step dimmer than where it crosses smoke, so the smoke is the brightest thing on the beam.
2. **[blocking] At the end the plume is a balloon.** At 30 s (w3/w6/w20/w60, sheet frame 4) the plume has come loose: its base is about 60-80 px (120-160 m) above the mouth, with two rounded lobes hanging under a tall column. Frankly, at w20 (shot-030.00.png) the silhouette is crude. Nothing ties it to the mouth, and the stem is gone the moment the beam stops. Instead: keep a ragged, thinning stem from the mouth for 5-10 s after shut-off, and flatten the plume's bottom into a lumpy skirt, not two round balls.
3. **[major] The fork only shows at 60 m.** At w60 at 10 s there's a clear V, a lobe on each side and a gap where the beam is. At w3 and w6 it's a single blob, and their sheets are almost pixel-identical (the plume's size depends only on the pulse's energy, game/src/ion.rs:342-343). The side lobes leave at `vs*(1.8..3.0)`, about 30-50 m/s (ion.rs:355), merge within seconds, and still rise at 0.7-0.9 of the middle's buoyancy. Instead: lobes at 0.4-0.5 buoyancy and 1.5 times the throw, so the fork holds for 15 s or more at any width.
4. **[major] The mouth's ejecta can't be seen.** At 4 s (w6-004-mouth.png) the crown is a scatter of 1 px pink and grey dots up to about 200 m, fainter than the stars. There are no visible arcs of molten rock coming down either side. The crown's speeds are `JET_MPS*(0.15..0.6)` = 45-180 m/s (src/units/ion.rs:431). Instead: throw fewer, bigger blobs of 2-4 blocks that glow orange (palette steps) and arc onto the slopes, where they land as glass spots. That's the "melted and turned to glass" beat Benjamin described.
5. **[major] At 60 m the beam doesn't look like it drills.** At 18 s the beam ends in a white puff on a white-lit slope (w60-018-mouth.png), and at 30 s there's only an orange lava smear with no hole (w60-030-mouth.png). At w20 the scar is a dark slot about 10 px (20 m) wide, which works. At 60 m the strongest-looking beam leaves the weakest scar.
6. **[minor] The ion parts are missing from the lever's doc.** src/spectacle.rs:104-114 has six ion anchors, but docs/spectacle-lever.md has no ion rows.

### Lever proposals (what each does at 1)
- `ion_spray`: raise its movie end from 1.5 to 3. At 1, glowing blobs arc 300-500 m out and land as glass splashes.
- `ion_plume`: raise its movie end from 1.8 to 2.5, and have it widen the fork, not only the size.
- New **`ion_light`**: how far the light reaches into the billows (0 at lever 0, which is physics; up to the whole plume's radius at 1) and how hard it flares each pulse.
- New **`ion_fork`**: the side lobes' throw and how flat they stay. At 1, a plume split in two like a Y with a lit gap between the lobes.
- New **`ion_afterglow`**: after shut-off, the shaft's mouth glows white, fading orange and then red, and puffs a weak vapour stem for about 10 s.

### Challenge
Drop the train of separate thermals for a **fountain that collapses**. Feed one continuous stem from the mouth while the beam is on. At about 60-70 % of its height, its top turns over and curtains back down on both sides as two skirts sliding down the slopes, which is how a vent-driven column collapses. That forks the plume naturally at any width. It keeps the plume tied to the mouth, so it can't float off as a balloon. The beam lighting the stem from inside gives the flashlight for free. And every pulse shows as a bulge climbing the stem, a rhythm that stays readable on the fiftieth viewing.

### What I'd need to see
- A film at 10 fps from 1 to 4 s, to judge the pulse rhythm and the contact hit (stills can't show either).
- The same shot on flat ground, because the slope here hides the uphill side's runners.
- The beam at 40° and in a sweep.
- Lever at 0 and at 1.

### Confidence
Medium-high on the lighting (measured), the balloon end and the ejecta (seen at 2 m a pixel). Low on rhythm: not shown.

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cine-ionlit2\
