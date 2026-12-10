## Cinematic critic: ion cannon smoke, ejecta, light in smoke, switch-off (fed1bdb)

**Verdict:** pass with changes. The beam is now one clean, pulsing line and the three widths give three different silhouettes. But the light only tints the smoke and doesn't light it, the plume's box shows as a ruler-straight wall, a dome outline sits inside the smoke, and the switch-off is a cut rather than an ending.

**Grade:** real physics, never built. Science leads on energy, how far it bores and what glows. I lead where physics leaves things open (how the smoke churns, the rhythm, the end, the light's drama), and I put spectacle on the lever.

### Findings
1. [major] **The light tints the smoke but doesn't light it.** In w20 at 18 s, the blue-lit smoke has a mean luma of 180 against 156 for unlit smoke, only 15% brighter. Unlit smoke is already 1.8x as bright as the sky (luma 85). Pale tan smoke that is brighter than the sky gives a flashlight nothing to cut through. This matches the stated design ("keeping its own colours with a blue cast", game/src/plume.rs:20-22), and that design is the problem. Benjamin's picture (9 Dec) is "a flashlight through heavy smoke". It should be: the plume body darker (rock vapour, below sky value near the mouth), and the faces turned to the beam 2-3x the unlit value.
2. [major] **The plume's grid shows as a straight wall.** w6 at 14 s: the ground runner ends in a vertical edge at x=285, y 408-480, about 144 m of ruler-straight smoke. w20 at 18 s: the same at x=143, about 100 m. The plume lives in a fixed box (plume.rs:148-159; reach from ion.rs:941), and I found no fade at its edge. It's the most readable line in the frame. Fade the density over the box's last ~15%, or let the box grow with the runners.
3. [major] **A dome outline sits inside the smoke.** Banded, stippled arcs are drawn inside the plume. In w6 at 14 s it's an arc of about 160 m radius over the foot (crop out/critic-tmp/cinematic-ion8/rings.png). In w20 at 18 s it's a cap about 440 m wide at y 90-130. They draw the weather-balloon outline (9 Dec) inside the chaos. I suspect the carried texture coordinates of a round pour (plume.rs:112-117), but I haven't checked.
4. [major] **The silhouette is tidy and repeats.** w6 holds the same symmetric asterisk from 9 to 14.5 s: a column plus two ground lobes at about 45°. w20 is one upright column. The pulse shows on the beam (its core swells from 14 to 27 px every 0.8 s, w60 at y=100) and in the light (blue pixels 970 to 1740). The silhouette never lurches. I'm extending a ruling here: 9 Dec says tidy, symmetric plumes are a finding, and the same day says it will be watched over and over. Each pulse should throw the plume off balance to one side, so no two pulses look alike.
5. [major] **The switch-off is a cut, not a sequence.** w20: the beam is on at 20.4 s and gone by 20.6 s. One forked bolt, half a second of blue ghost, then a parallel-sided pillar about 220 m wide that barely moves (9% of plume pixels change per second from 23 to 27 s; frame 27.00). The 26 Nov ruling: an end is a sequence. The shaft's own glow gets no beat either.
6. [major] **The wide beam looks stronger but leaves less.** w60 is drawn as white-hot as w20, with a bigger bloom at its foot. Yet at 22 s it shows no visible shaft, only a smear of lava (crop scar60.png). w20 leaves a slot about 24 m wide and 112 m deep (scar.png). Science sets the hole; the look should match it: tie the core's brightness to intensity (W/m²), so the fat beam reads as a broad, softer heater and the thin one as a needle.
7. [minor] **The thrown material reads as confetti.** The hero chunks are 2-4 px specks with dotted trails, about 25 in w20 at 18 s. There's no ballistic fan of rock off the mouth (9 Dec: "lots of material blasting out"). The ground lobes are gas, not thrown rock.
8. [minor, defers to art] At 4 s in w20, dark-maroon flat patches at the foot read as stains, not molten rock (w20-4.png).

### Lever
Push these toward 1: `ion_spray` (to 1.5x, for a real fan), `ion_arcs` (I saw one bolt in 12 sampled w60 frames), `ion_plume`.

New parts, with what each does at 1:
- **`ion_scatter`**: how much brighter lit smoke is than unlit, 1.3x real to 3x movie; light reaching about 1 beam width out at 0 and about 4 at 1.
- **`ion_lastgasp`**: at 0 the beam stops and the shaft cools. At 1 the channel slams shut (smoke collapses inward in 0.5 s), 3-5 bolts ring the foot, the shaft flashes white down its length, then cools through orange to dark over 3 s.
- **`ion_lurch`**: the side bias of each pulse's knot, 0.2 to 1, so the silhouette changes every pulse.
- **`ion_veil`**: see the Challenge.

### Challenge
Make the beam the only ordered thing by letting the chaos cross it. Today the smoke parts round the beam. At w60 that leaves an empty gap more than 60 m wide, so it reads as two separate plumes and the beam never goes *through* smoke. Instead, let dense knots drift across the beam's path. A crossing knot lights up blue-white from inside (2-3x), and the core behind it dims for 0.1-0.3 s before it breaks through. That is literally the flashlight-in-smoke image. It shows order being interrupted by chaos (9 Dec) and gives each pulse its own event, which is what keeps the hundredth viewing alive. This contradicts the clear-channel idea credited to an earlier cinematic critique in the code (plume.rs:118-121). I think a channel that is only partly clear is better.

### What I'd need to see
- The hit: 0.8-3 s at 0.05 s steps, at each width. It isn't shown, so I can't judge impact.
- w60 from 19 to 30 s, to see the end at the wide setting.
- A 60 s burn, to judge repetition.
- Lever 1.0 against lever 0.35 at w20.

### Confidence
Medium-high. It rests on measured luma, edge positions, scar sizes and frame differences in the named frames. The cause of the arcs (finding 3) is a guess.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion8\ (rings.png, scar.png, scar60.png, w20-4.png, w20-end.png, w20-switch.png, w6-9to14.5.png, w60-9to14.5.png).
