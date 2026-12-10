## Cinematic critic: the ion cannon's fluid plume, ejecta, light in smoke, switch-off (commit 2395a75)

**Verdict:** pass with changes. The 60 m beam and the switch-off now deliver. The 6 m and 20 m beams still end as a single upright column, and the plume sits there unchanged afterwards. That is the "weather balloon" again, and it shows up in the narrow, digging setup he will watch most.

**Grade:** real physics, never built. Science settles the energy, how much vapour and rock come out, and buoyant rise. Spectacle (my side) leads where physics leaves things open: how the dusty jet breaks up, the plume's shape and beats, and the end sequence. How it is drawn is art's call.

What works: the charge dump at switch-off (r12-w20-end 20.3 to 21.0 s: forked bolts striking the ground either side) is a real final beat. The 60 m plume is forked, leans and is alive from frame to frame.

### Findings
1. [major] **Narrow beams collapse into one tame column.** At 20 m, 10 s, two stems flank the beam (good). By 14 s it is one column about 160 m wide and over 940 m tall (ionchaos/w20-frames/shot-014.00, 2 m a pixel). 18 s is the same. At 6 m, 14 to 18 s, it is one spindle about 280 m wide (shot-018.00). The base at 14 s covers only x 600 to 700, about ±100 m, with no flow along the ground. The code throws 3 to 5 jets plus ground runners each pulse (game/src/ion.rs:260-310), but the fluid's updraft pulls them all into one column. This breaks his 9 Dec rulings (material out sideways, "all kinds of directions"). A narrower beam bores deeper (toybox: "narrower is deeper"), so this is the digging setup, the one he'll see "a lot" (9 Dec). Fix: side jets keep their own momentum for a few seconds, and the rock-laden share drops back and runs 300 to 500 m along the ground on each side.
2. [major] **Width barely changes the look from 6 m to 20 m.** Both widths give the same column. The 6 m one is even wider at 18 s (280 m against 160 m). Only 60 m reads differently. He judges the cannon by its levers (9 Dec), so each width needs its own look: 6 m a ragged geyser spitting side jets, 20 m forked, 60 m a rolling surge (60 m already is).
3. [major] **The aftermath is a balloon on a string.** I counted tan pixels in x 400 to 950 of r12-w20-end. From 21.5 to 25 s the plume holds at 78,000 to 81,000 px, and only drops to 73,000 by 26 s. Its base stays 180 to 218 px (360 to 430 m) wide. There is no pinch-off, no fallout and no collapse, just a rounded oval on the mouth (ionchaos w20 shot-022.00). The dust is made heavier after switch-off (ion.rs:859-861), but nothing shows by 26 s. This breaks art-style.md §7, "the aftermath holds events". It should do this instead: within 1 to 2 s the stem pinches off from the ground up, the body rises and leans into a cap, dark streaks of material rain from its underside, and a low skirt of dust slumps outward.
4. [major] **The clear channel puts sky where the brightest smoke should be.** In the w20 frame at 14 s, rows 250 and 320 show 5 to 7 px (10 to 14 m) of purple sky on each side of the 3 to 4 px beam before the lit smoke starts. It reads as a dark lane outlining the beam, which is the opposite of "a flashlight through smoke" (Benjamin, 9 Dec). The cause is plume.rs:746-756 (lo = 0.6w+m, hi = 1.6w+4m). Keep the gap, but fill it with a thin haze in ION's palest step at half opacity, so the smoke right against the beam glows hardest.
5. [minor] **The dome skin is back.** A fine, striped arc lies over the right half of the w20 column at 14 s (x 640 to 740, y 150 to 240; crop out/critic-tmp/cinematic-ion6/arc.png). A similar arc is at upper left of the w6 frame at 18 s. It reads as the skin of a balloon. It is probably the texture carried with the gas being sheared. [defers to art]
6. [minor] **The lit smoke reads as glitter at full size.** Whole blocks are swapped for ION colours (plume.rs:809-826). There is a falloff: in the w20 frame, about 60% of pixels are blue at the beam, falling to 10% at ±40 px. But at 2 m a pixel it reads as blue confetti, not lit haze. [defers to art]
7. [minor] **The pulse beat is faint.** The mean brightness at the mouth swings 156 to 186 (+19%) for 0.3 s every 0.8 s (r12-w60 frames, block x 600 to 700, y 400 to 480). Over 20 s that is a murmur, not a heartbeat.

### Spectacle lever
- **ion_plume** at 1 (1.8x) only makes the same thing bigger. Movie should mean more chaos, not more size.
- **ion_arcs:** at 1, the switch-off dump gives 6 to 8 ground strikes, and a bolt comes every pulse.
- New parts:
  - **ion_scatter:** how long side jets keep their momentum against the updraft (real 1, movie 3). At 1 the column always splits into 3 to 5 leaning bodies.
  - **ion_collapse:** the laden share that falls back and runs out along the ground (real 1, movie 2.5). At 1, a burst pulse sends runners 500 m out on each side.
  - **ion_fallout:** streaks and rock blocks raining from the cloud after switch-off (real 1, movie 3, lasting up to 10 s).
  - **ion_pulse_kick:** a flare at the mouth and a ring of dust on each on-phase (real 1, movie 2.5).

### Challenge
**Column collapse, as in volcanic eruptions.** Let how much rock the gas carries decide what each parcel of gas does, instead of side jets fighting a buoyant column. A loaded parcel too heavy to rise falls back around the beam and races out along the ground as a density current. As it drops its rock it turns buoyant and lifts off in secondary plumes ("phoenix clouds") hundreds of metres from the beam. This is real behaviour of dusty jets (Plinian column collapse, co-ignimbrite plumes), so it sits within the grade.

It gives what he asked for in one mechanism: a fork with sky in the middle, material out on both sides, chaos set against the ordered beam, and aftermath events, because phoenix plumes keep rising after switch-off. The width lever becomes the load: a narrow beam is light and rises high, a wide one is heavy and collapses. Every firing differs because collapse is unstable.

### What I'd need to see
- The first seconds, 0.8 to 4 s every 0.1 s, at 6 m and 60 m. The impact isn't shown, and the 6 m beam at 4 s is barely a puff.
- The 20 m aftermath out to 60 s, to see whether the dust that settles ever collapses.
- A firing GIF at 6 m.
- Two runs at the same settings, to judge repetition.
- One film at lever 1.

### Confidence
Medium-high on the shapes and the aftermath (measured from stills and the end GIF). Medium on motion and rhythm, which rest on the 60 m GIF alone.

Crops and contact sheets are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion6\ (arc.png, w20-off.png, w20-end.png, w60-motion.png, bolt.png).
