## Accuracy critic: performance bedrock, the build (5e67962..HEAD)

**Verdict:** pass with changes. The biggest gain for accuracy is timing. At baseline, 10 Mt lost 17.5 s of game time in a 58 s window, so its events ran at about 70% speed; 10 Mt close lost 16.9 s. Both now lose 0.0 to 0.05 s (perf/stress2.csv). But the fluid clouds' own clocks can now lag and stretch with nothing measuring them, and the films show physics faults the build neither caused nor caught.

**Grade:** none of its own; each scene keeps its kind's grade. Nuclear is **real**, so science leads at lever 0. The ion cannon is **real physics, never built**. The fissure is an **invented device**, so I lead on its ground and flung rock. The films are at lever 0.35, so I judge parts against the lever's contract.

**What I checked and found sound:** the `strays_near` skip is exact. Above `surface_radius` the generator gives vacuum (src/planet.rs:763-765), the margin is flora::REACH 120 m + 4, and the cells in a leaf come from its stored state. The scan for each column's top can run in parallel because the loop after it changes only the look and the loose sets (src/units/sapper.rs:3725-3758). Merging the `Falling` stretches, the light band table and the wall slices (same 0.5 s and 0.1 s cadence) are all equivalent. Smoke poured into a plume while it is being stepped waits in `INBOX` and is not lost (game/src/plume.rs:1124-1127, 1153-1155).

### Findings
1. [major] **The clocks of the fluid clouds are unmeasured, and they now drift with the PC's load.**
   - A plume stepped off the frame may trail the blast by up to 1 s; past that the extra time is dropped (plume.rs:1147).
   - When behind, it takes steps up to 0.15 s long instead of 0.05 s (plume.rs:1252). How fast the cloud rises therefore depends on how busy the job pool is.
   - The surge still drops anything past 0.5 s (flow.rs:428), a limit the plume has already moved beyond.
   - The bench's `behind` column measures the simulation only.

   Fix: log max(now − p.t) and max(now − f.t) each second and add them as bench columns. Give flow.rs the plume's 1 s catch-up. Then show that the cloud-top height at 20 s is the same with the job pool loaded as with it idle.
2. [major, not attributed] **Grey dust domes inside a 10 Mt fireball.**
   - Frames 3.00 to 10.00 (10mt-close-frames) show two cool-grey domes about 320 m wide at 3 s, grown to about 500 m by 8 to 10 s, centred about ±200 m from ground zero, in the middle of a white fireball.
   - By the code's own scaling (0.042·kt^0.44, drones.rs:2181-2188), t_max ≈ 2.4 s, so at 3 s the fireball is at its brightest. Dust inside it is incandescent or hidden. It is not grey.
   - flow.rs:650 hides surge dust within 0.8 r of the fireball, and drones.rs:2031-2034 records this same "two grey blobs, like eyes" look as fixed on 8 Dec.

   Suspects: the plume being fed dust in the fireball, or the surge's picture painted off the frame with a stale `ball`.
3. [major, existed before this build] **At today's lever the fireball glows for a quarter of its real time.**
   - In the film the glow ends between 12 and 13 s. I measured the mean grey of rows 0 to 250 at 182 at 12 s and 117 at 13 s; the share of warm pixels falls from 0.10 to 0.
   - The code's own real figure is 25 × 0.042 × 10000^0.44 ≈ 60 s. At lever 0.35, k = 1, so `fireball_life` returns today's min(3+6tf, 14) = 14 s (drones.rs:2177, 2190-2191).
   - Raising the lever from 0 to 0.35 therefore *shortens* the glow. That breaks the lever's contract that parts above 0 only get bigger and longer.

   Fix: for this part, set today's anchor to max(today, real).
4. [major, not attributed] **Rock needles stand at ground zero of a 10 Mt blast.**
   - Rock spires 60 to 160 m tall and 10 to 20 m wide stand 80 to 300 m from ground zero (full-size frames x≈535-560 and 715-730). They are already there at 3.00 and unchanged at 24.00.
   - Real craters this size are hundreds of metres to kilometres wide: Ivy Mike (10.4 Mt surface burst, coral) left one about 1.9 km wide and 50 m deep. Scaling Jangle S (1.2 kt, 27 m across) by W^(1/3.4) gives about 390 m. Nothing stands 100 m from ground zero.
   - As rubble, the spires are far steeper than its 30 to 40° angle of repose. `strays_near` drops only lone cells, never columns.
5. [minor, existed before this build?] **Fissure embers rise faster than ballistics allows, then hang.**
   - At 5.00 there is only a small burst at the ground. At 5.20 about 150 glowing pieces span 60 to 290 m above the ground (y 95-460 at 0.6 m/px, ground at y≈575): at least 1.4 km/s.
   - At 5.40 they sit at the same heights (top at y≈98), and by 5.60 they are gone.
   - Stopping within 0.2 s takes about 7,000 m/s² of deceleration. That is rock hanging in the air.
6. [minor] **The timing column can't resolve 10%.** `achieved` divides game time, which moves in 0.1 s ticks, by real time. The readings of 0.885 to 0.90 in 8 of 17 snapshot scenes cannot tell one tick short from an 11% slow-motion nobody asked for. Report it over a 5 s window, or interpolate.
7. [minor, defers to art] **Smoke steps along still straight lines.** The 10 Mt cloud brightens by about 10 grey levels across lines fixed in the world: row 179/180 (about 360 m above the view centre) from 14 to 20 s, and column 979/980, which moves to 809/810 from 20 s on. The smoke flows across them without bending. Two fluids drawn over each other, or a clipped grid, would do this.
8. [minor] **The brief's "three ion beams called at once" is wrong.** main.rs:46-47 says each further `--test-blast` goes off 5 s after the last, 400 m along. The film shows one beam at 2 s and two beams 200 px (400 m) apart at 7 s; the third is never in it.

### Challenge
Step every fluid cloud on a fixed 0.05 s game step that is never lengthened and never skipped. When it falls behind, show it late, and log how late as a bench column. The fluids are where this build moved work off the frame, so they are where it can break "in order". A fixed step makes rise speeds independent of the PC, keeps the clouds comparable with footage on dev-planet-earth-g, and turns any lateness into a number rather than a shape change. Today's adaptive dt and the 1 s / 0.5 s drops trade accuracy for frames silently.

### What I'd need to see
- The baseline (5e67962) 10 Mt close frames, to attribute findings 2, 4 and 7.
- A frame just before the blast, to measure the crater.
- Fissure frames at 1/60 s from 4.9 to 5.6 s.
- The lag of the plume and surge each second in the 10 Mt and 300k-swarm scenes.
- The 3-ion film run through 10 to 20 s.

### Confidence
Medium. The checks of the code are high. The film measurements are by pixel at the stated scales, without a frame from before the blast. Whether findings 2, 4, 5 and 7 are new to this build is unknown.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\flow.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\units\sapper.rs. My crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-perf\ (spires.png, fis_seq.png, fis014.00.png).
