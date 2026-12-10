## Cinematic critic: the ion cannon's fluid plume, ejecta, beam light and switch-off (a066184)

**Verdict:** rework. The fluid has made the plume one soft, slowly swelling body. At 60 m it is the weather balloon again. The light reads as a blue rim plus a fatter beam, and the switch-off has no last beat.

**Grade:** Real physics, never built. Physics settles the energy, what glows and the ground. I lead where physics leaves it open: how the plume behaves on screen, its rhythm and the end sequence. Everything above lever 0 is mine. How it is drawn is art's call.

### Findings
1. [major] **The 60 m beam brings the weather balloon back.** In out/ionchaos/w60-frames/shot-010.00.png the plume is one smooth convex dome. It spans x 443-858 (830 m at 2 m a pixel) and y 230-530 (600 m), with about 190 px left of the beam and 220 px right. The blue rim runs evenly round the whole outline. The code promises "a low, rolling surge" for a wide beam (game/src/ion.rs:275-277), and this frame shows a balloon instead. That breaks the 9 Dec ruling ("looks like a weather balloon"). It only breaks up by 14-18 s, halfway through the shot.
2. [major] **The fluid blends the planned chaos into one bushy pillar.** pulse_out throws 3-5 jets "with sky between them", shoves, a heavy share and runners every pulse (ion.rs:259-305). In out/gif/fluid2-w20-frames from 9 to 15 s I found no frame with sky between bodies. The top rises about 90 px (180 m) in 6 s, roughly 30 m/s, and the outline swells instead of churning. The 0.8 s pulses show only as white flashes at the foot. The smoke itself has no beat. My suspects: SPREAD=140 m²/s and DRAG=0.14 (game/src/plume.rs:39,48) wipe out each jet before it reads. Benjamin's 9 Dec ruling ("all kinds of directions", order against chaos) isn't met in motion. Repeatability (9 Dec, "we'll be seeing it a lot") suffers too, because each shot is the same slow swell.
3. [major] **The light doesn't scale with beam width, and it lands on the wrong smoke.** At plume.rs:481 the reach is `(4w+40).max(140)`, so the 6 m and 20 m beams get the same 140 m reach. That fails Benjamin's "scale it with the actual beam width". The extinction term lights thin smoke wherever it is. In w60 shot-018 the far right lobe, about 400 m from the beam, is as blue as the smoke next to it, while the thick core is dark. The result reads as a rim halo plus a stripe one beam wide: the "fatter beam" he ruled out. A flashlight in smoke is brightest in the smoke hugging the beam, with a glow 1-3 beam widths across that fades outward and blocky shadow streaks where clumps cut it. Set reach to about 2.5w + 20 with no floor, and fade the light along the beam's height so the foot glows hardest.
4. [major] **The switch-off is a fade, not a sequence.** In out/gif/fluid2-w60-end-frames the beam above the plume is gone by 20.7 s. Inside the smoke, a flat, pale rectangle of untextured light stays until about 21.6 s, which reads as a ghost beam. From 21.1 s, white outline shapes spread at the mouth and read as contour lines, not vapour. After that the plume just turns tan and drifts. The 26 Nov ruling says "a weapon's end is a sequence". Wanted:
   - a last overloaded pulse with a flare at the foot;
   - the core, no longer fed, sagging and falling back as a dark curtain;
   - the glass mouth left as the last glowing point.
5. [minor] **White "eggs" at the foot.** In fluid2-w20 shot-015 there are smooth white ovals 60-80 m across with dark specks (around x 650-700, y 430-470). They read as eggs or eyes, not molten rock or flashes. Their source isn't clear to me.
6. [minor] **The ejecta are sparse confetti.** About 15-25 dots of 2-4 px fly out evenly in every direction, with faint trails. That isn't "lots of material blasting out" (9 Dec), and no frame shows a chunk tearing the smoke, although `stir` claims it does.
7. [minor] **Two runs with the same settings differ.** At 10 s the w20 sheet shows a lump drifting right, while the GIF run shows an upright pillar. If the seed causes this, it helps repetition, so keep it. If the build changed between the runs, say so.

The widths do change the shape: a thin tower at 6 m, a pillar at 20 m, a dome then lobes at 60 m. Keep that.

### Spectacle lever
- `ion_plume`: today it mostly sets size (ion.rs:230). Push it to 2.2 at 1.
- New `ion_churn`: at 1, SPREAD down to a third, CURL doubled, a shove every pulse. Real end: today's.
- New `ion_scatter`: the light's reach and strength. At 1, 2x reach plus blocky shadow streaks.
- New `ion_cutoff`: at 1, a last pulse at 3x, a flare and a collapsing curtain. At 0, a plain switch-off.
- New `ion_fallback`: the heavy share falling back as visible dark curtains. At 1, the dark share doubled.

### Challenge
Make the pulse the plume's heartbeat. Each 0.8 s pulse should fire one dense, dark knot of dust and rock that punches up the beam's line through the previous knots. It should flare blue as it crosses the beam, then lean off to a side the dice choose, carrying chunks with it. The smoke would show the beat, and every column would differ because the knots stack differently. The chaos would come from many distinct bodies rather than one fluid smoothing them out. It also gives the ordered beam a visible rhythm against disordered results, which is the contrast Benjamin asked for.

### What I'd need to see
- The first 0-4 s at 0.1 s steps (the first impact isn't shown).
- The w6 and w20 switch-offs.
- The scar at 40 s.
- The same w20 shot with two seeds.
- A crop at lever 1.

### Confidence
Medium-high on findings 1-4: they rest on measured frames and the code lines cited. Low on what the eggs are.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\ion.rs, crops in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ionfluid2\
