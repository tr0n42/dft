## Cinematic critic: the ion cannon's fluid plume, ejecta, light in its smoke, switch-off

**Verdict:** pass with changes. The fluid gives the plume a body that grows by itself, and the flung chunks are a good beat. But three of Benjamin's four asks only half land: the light through the smoke, the chaos, and the sideways blast-out. The aftermath is also a dead blob.

**Grade:** real physics, never built. Physics settles the energy, the shaft and the buoyant rise, and I defer to it there. I lead on how the device shows its work: the smoke's behaviour above the lever's 0, the light, the beats and the end. The drawing itself is art's call.

### Findings
1. [major] **Still one rising body, with little thrown out sideways at the ground.** In w20 at 22 s the plume is a single beige mass, about 640 m wide by 400 m tall (x 500-820 px, y 145-440 px at 2 m a pixel), pinched to the mouth. The jets at the mouth are short yellow petals, about 190 m across (w20 shot-014, x 590-685). None of the 15 frames shows smoke running along the ground, although the lever doc says `ion_plume` has "ground runners" (docs/spectacle-lever.md:57). The earlier fork into a column and two lobes is gone. This extends the 9 Dec rulings ("outward ejection on the sides"; "a single rising column is too tame"). It should be heavy, dust-laden smoke that slumps and rolls out a few hundred metres on both sides, uneven between left and right.
2. [major] **The chaos isn't visible in motion.** From 9.0 to 9.7 s (fluid-w20-frames, my sheet out/critic-tmp/cinematic-ionfluid/w20a.png) the outline barely changes. Chunks fly through the smoke, but no frame shows a hole, wake or streamer behind one, although plume.rs:10 claims they "tear holes in it". The roughly 20 chunks are all the same grey oval with an orange core and a short tail (w20 shot-014). The same shape repeated reads as stamped, and on the hundredth viewing it's wallpaper (9 Dec, repetition). It needs at least three kinds of chunk (big tumbling slabs, sprays of fine droplets, smoking streaks), each visibly dragging smoke behind it.
3. [major] **"A flashlight through smoke" only works at 60 m.** At widths 6 and 20 the plume stays beige, with a faint blue halo about 15-20 px (30-40 m) either side of the beam (out/critic-tmp/cinematic-ionfluid/light.png). At 6 m it reads as a slightly fatter beam, which is the one thing Benjamin ruled out. The cause is that the light's reach is 4w+40 and smoke dims it over 2.5w+25 (plume.rs:454, 465), so at 6 m the light dies within about 64 m. Only w60 gives the plume a cool blue cast. The light should have a floor that doesn't shrink with width, plus blocky bands of light leaking through gaps in the smoke and dark bands behind thick clumps. The shadows the code promises aren't visible.
4. [major] **The switch-off and aftermath fall flat.** In fluid-w6-end (frames 21.0 to 26.0) the beam goes, a pale stripe lingers for about 0.2 s, and then the plume just swells into a still beige mass for five seconds. The 2.5x "last exhale" (ion.rs:573-575) doesn't show at the mouth. At 22 s the hot gas shows as glowing yellow outlines shaped like a "C" and brackets (out/critic-tmp/cinematic-ionfluid/scar.png). They read as letters, not fire. The glass lining's afterglow (ion.rs:599, 7 s) isn't visible in w20 at 22 s: the shaft is a dark purple tube about 22 m wide and 105 m deep, with one orange speck. The aftermath needs a beat: the plume lit orange from below by the glowing mouth, dust falling from its underside in curtains, and the lining glowing white, then orange, then dark, clearly.
5. [minor] **Beam width barely changes the plume at 6 m against 20 m.** At 18 s their outlines are near twins (w6.png and w20.png, 4th frames), because the plume scales by width^0.3 (ion.rs:226, 745). Width is one of his three levers (9 Dec), so each width should look different in the smoke and the mouth, not only in the beam.
6. [minor] **The lightning is small and repeats.** At 18 s it's a squiggle about 40 m long, at the same place and shape in w6 and w20, because the seeds don't change with width. The thinness defers to art. It should be bigger and less frequent: one bolt of 150 m or more every few seconds is a beat; several small ones are noise.

**Lever.** Push `ion_plume` and `ion_spray` toward 1. New parts to name, with what each does at 1:
- `ion_light`: how far the beam's light carries into the smoke. At 1 the whole plume glows blue, with bands of light and shadow.
- `ion_wake`: how hard the chunks tear the smoke. At 1 every chunk drags a streamer and punches a hole.
- `ion_fallout`: dust curtains from the plume's underside after switch-off. At 1 they're thick and last 10 s.
- `ion_bolts`: the lightning's count and size. At 1 there are big forked bolts through the plume.
- `ion_surge`: the dust rolling along the ground. At 1 it rolls out 4-5 beam-plume radii.

### Challenge
Split the plume into two kinds of smoke. The hot gas rises as now. Over it goes a heavy, debris-choked share whose dust outweighs its heat. That share slumps back onto the ground around the mouth and rolls out as a base surge, using flow.rs's existing surge, unevenly left and right. That one change gives the sideways blast-out, real chaos (the column collapses and feeds the surge), an aftermath that moves (the surge spreads and settles after switch-off), and a strong contrast with the straight beam. Each pulse could vary its heavy share, so no two shots slump alike.

### What I'd need to see
- Frames every 0.1 s from 0.9 to 2.0 s, to judge the first touch (not shown).
- A w6 end film to 35 s.
- One shot with `spectacle` set to 1, to judge the movie end.
- Two shots with different seeds, to judge repetition.

### Confidence
Medium. It rests on 15 still frames and three motion strips I measured by eye at 2 m a pixel. My automatic outline measure failed because the dust colour is too close to the sky's, so the motion judgements are visual only.

Files:
- C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs
- C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\ion.rs
- C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ionfluid\light.png
- C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ionfluid\scar.png
- C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ionfluid\w6end.png
- C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ionfluid\w20a.png
