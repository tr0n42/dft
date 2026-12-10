## Cinematic critic: the ion cannon's smoke, ejecta and beam light (7b079a1)

**Verdict:** rework. The default 6 m beam still ends as one tidy pillar with the beam down its middle, and the widest beam opens with a literal round balloon. These are the two looks Benjamin ruled against on 9 Dec. The fluid is alive, but the chaos it was asked for doesn't survive past about 12 s.

**Grade:** real physics, never built. Science leads on the energy, the bore and what glows. I lead on how the plume, the light and the switch-off look and behave where physics leaves them open, and on the lever above 0.

### Findings
1. [blocking] **The default beam ends as a tidy column.** In w6-frames/shot-018 and 022 the plume is one body, 80–150 px (160–300 m) wide and close to the same width over 360 px (720 m) of height. I measured the silhouette at every 60 px of height. The beam is centred in it, there are no side lobes, and no runners show along the ground. At 22 s the foot (90–104 px) is narrower than the head (150 px): a pinched spindle. The 3–5 jets, the heavy share and the runners in `pulse_out` (game/src/ion.rs:260-312) all get averaged into this one body. The 20 m beam is almost mirror-symmetric (a molar with two even shoulders, gif/r11-w20-frames 9.8–11.8). The 9 Dec rulings ("far more chaotic… all kinds of directions"; "tidy, symmetric plumes are a finding") decide this, and the 6 m beam is the one players see most.
2. [major] **The 60 m beam opens as a weather balloon.** In w60-frames/shot-004 a smooth, round disc about 340 px (680 m) across sits over the mouth, with an even edge all the way round. Likely cause: each source is poured in as a smoothstep disc (plume.rs:207-211), and at this width the first pulse is huge. Fix: pour the first pulses in as 3–5 offset, lopsided lumps, each with a ragged edge. The half of this that is an art rule (no discs) is [defers to art].
3. [major] **At 6 and 20 m the light in the smoke reads as a fatter beam.** Its reach is 4 beam widths (plume.rs:514) and it spreads by a four-neighbour maximum (560-572). The result is an even blue band round the beam (critic-tmp crop of w20 at 14.6 s), plus a cross-bar near the top at 9.0 s and 13.8–15.0 s that makes a crucifix. The rest of the smoke stays flat tan: luminance inside it is 111±7.5, the same at every height (w20 at 22 s). Light from a flashlight in smoke shows as rays and shadows, not a halo. Thick knots should throw dark block-stepped rays outward, and the billows facing the beam should catch light. This works best at 60 m (shot-010), where the light spreads into the lobes.
4. [major] **The aftermath has no events.** From 21.0 to 26.0 s (r11-w6-end) the column stands nearly unchanged. The shaft is black from 21.0 s on (crops 21.0–23.0), with no glowing lining, even though there is afterglow code (ion.rs:700-725). At 2 m a pixel a glow one cell thick is one pixel per side. The 2.5× last exhale is not readable. The 26 Nov ruling says an end is a sequence; this one is a switch.
5. [minor] **The pulse is in the light, not the smoke.** Over 9–15 s the lit area swings 5,000 → 7,500–9,000 px every 0.8 s and the mouth brightens about 7%. Meanwhile the smoke area grows smoothly from 15k to 44k px, with no step at any pulse. Each pulse should throw a visible gout.
6. [minor] **The widths give two looks, not three.** At 18–22 s the 6 m and 20 m beams both make a tall column, the 20 m one just wider. Only 60 m (a low, ragged, lit surge) looks like its own thing.
7. [minor] **The ejecta at 6 m reads as confetti.** In shot-018 the flung pieces are 1–3 px specks. The 60 m chunks near the mouth (shot-010) do read as "material blasting out".

What works: the bolt at w6 14 s is the moment that makes you sit up.

### Lever (spectacle above 0)
- `ion_arcs`: push toward movie (3.0). Lightning is the best beat.
- New `ion_scatter`: how far the beam's light reaches in widths (real 4, movie 12), and how dark the knots' shadow rays are (real 0.5, movie 1).
- New `ion_tear`: how hard the jets and the shove throw the plume aside (real 1, movie 3). At 1 the plume splits into separate bodies with sky between them.
- New `ion_surge`: the runners' reach and life (real 1, movie 3). At 1, dust banks roll 10 widths out along the ground. This extends the 9 Dec ruling on throwing material sideways.
- New `ion_afterglow`: how thick the cooling lining is drawn and how long it glows (real 1 cell for 7 s, movie 4 cells for 20 s). Drawing only.
- New `ion_discharge`: bolts as the beam cuts out, when the charged plume dumps to the ground either side (real 0, movie 5 within 0.5 s). This gives the end its beat.

### Challenge
**Let the beam bore a clear channel through its own smoke (thermal blooming).** A beam this hot heats the air in its path, and that air expands and shoves the smoke aside. Pour in an outward velocity along the beam's line, about one beam width either side, so the plume parts round it. One change then answers three asks:
- It splits the plume into two bodies, the "bifurcated" look he first asked for.
- A ruler-straight beam in a clear gap, with smoke roiling on both sides, is exactly his "ordered beam against chaos".
- The gap's walls face the beam, so they catch its light and fall to dark further in. That is the flashlight look, without a halo round the beam.

Today the beam runs inside the smoke and gets lost in it. A channel would make it the column's spine, readable at every width.

### What I'd need to see
- The first 3 s at each width, to judge the first touch (all frames start at 4 s).
- The 60 m beam at 18 and 22 s (not shown).
- The 6 m switch-off at 1.0 m a pixel, to see the afterglow and the last exhale.
- A bolt count over a 20 s run.

### Confidence
Medium-high. Silhouettes and luminance were measured on full-size frames. The cause of the disc is a reading of the code, at medium confidence.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\ion.rs, crops in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion5\
