## Cinematic critic: ion cannon smoke, ejecta, beam light in smoke (bceae52)

**Verdict:** rework. The two things asked for on 9 Dec don't show. The plume is a mirror-image "butterfly" around the beam, not chaos. The "flashlight through smoke" looks like a fatter beam, which Benjamin asked us not to do.

**Grade:** real physics, never built. Physics settles the energy, the shaft and what glows. I lead on how the plume behaves and what the beam looks like inside it, and the spectacle goes on the lever.

### Findings
1. [blocking] **The plume is symmetric and ordered: the opposite of the 9 Dec ruling.** In out/critic-tmp/cinematic-ion/lit-sheet.png (lit frames 9.0 to 14.4 s, every 0.6 s) two near-mirror lobes sit either side of the beam, split by a clean vertical slot, and their silhouette barely changes over 5 s. The smoke's pixel count grows steadily from 31k to 45k (9.0 to 11.9 s) with no lurches. The cause is in the code. The jets alternate sides by index (game/src/ion.rs:256, `j % 2`) and keep fixed directions for the whole beam (`jr(j, …)` takes no pulse index). The wander is a slow 0.22 Hz drift of about 0.25 of a radius (ion.rs:351-353). Taste 9 Dec: "tidy, symmetric plumes are a finding." The 22 and 30 s frames end as one rounded blob, the "weather balloon" again.
   *Fix:* choose each pulse's jet sides at random (bias the toss per beam, not with `j % 2`). Give every 3rd to 5th pulse a violent shove: one lobe torn 2 to 3 radii sideways within about 1 s. Make the debris punch holes. A hero blob's path should cut density out of the field and leave a curling wake, so the material "disrupts" the smoke as he described.
2. [blocking] **The light in the smoke is the beam's sheath, wider.** I measured w20 at 12.0 s (shot-012.00.png, y 200-420), taking mean blue minus red against the distance from the beam's axis: +83 on the axis, +15 to +35 at 10 px (20 m), about 0 at 20 px (40 m), and plain brown smoke from 30 px on. The zoom (out/critic-tmp/cinematic-ion/lit12-zoom.png) shows a blue fringe hugging the beam. At w60 (w60-frames/shot-018.00.png) it is a blue halo round the beam. The cause: look.rs:870-876 replaces the smoke's colour with ION palette steps, so lit smoke is painted in the beam's own colours. The light is also choked fast, because `tau` sums the summed density (look.rs:824) against `depth = 2.5w+20`.
   *Fix:* tint the smoke's own mottled colours toward blue so the smoke's own values survive. Let the light reach the facing surfaces of distant clumps (wide reach, weak absorption), and use the shadow term to cast dark radial gaps (blocky "god-ray" wedges) between the clumps. That is how a flashlight reads in smoke: lit faces and dark shadows, never an aura.
3. [major] **The pulse doesn't read.** The beam's blue pixel count only swings 2950 to 4150 (about 30%) across 0.8 s pulses (lit frames 9.0 to 11.9 s). With a pulsed beam the player should feel each thump: smoke lit then dim, and a ring kicked out at the mouth on each "on".
4. [major] **The switch-off has no climax.** End frames: blue goes 6750, then 2835, then 2 between 20.5 and 20.9 s. The exhale peaks at 1194 hot pixels, about 2x the baseline, for about 0.8 s. No white pixels flash (count 11 falling to 2), and no blue lingers in the smoke even though `AFTERGLOW_S = 7`. Taste 26 Nov: "a weapon's end is a sequence, not a switch." The pinch-off should fire a last bright pulse down the beam, then a lit blue cavity glowing in the smoke for 1 to 2 s, then the heave of the exhale.
5. [major] **Width gives the same thing bigger.** At 18 s, w6 is a column, while w20 and w60 are the same butterfly at a different size. By 30 s all three are a leaning blob. Taste 9 Dec (levers): each control should visibly change the show. A narrow beam should give a fast, tall, ragged jet; a wide one a low, rolling, ground-hugging surge.
6. [minor] **The 10 kt blast is a little weaker.** At 5 s there are 173 hot pixels against 321 before (out/smokecheck). The brief says runs differ, so I can't call it a regression.

What works: w6's beam drilling about 230 px (about 460 m) down into the cross-section reads at a glance, and the ejecta fan sells the force.

### Lever
- Push toward 1: `ion_plume` (wander, from 0.25 to 0.8 of a radius at 1) and `ion_arcs` (more bolts as the plume grows).
- New parts:
  - `ion_smoke_light`: reach 1x real, 4x movie, with crisper shadow wedges at 1.
  - `ion_chaos`: how often shoves come and how hard (none at 0, every other pulse at 1).
  - `ion_exhale`: the end's flash and heave (1x real, 3x movie, with a white frame at 1).
  - `ion_pulse`: the brightness swing per pulse (from 30% to 80%).

### Challenge
Drive the chaos from the ejecta, not from noise. Every hero blob would drag a cone of smoke along its own path. The plume becomes the sum of 6 to 30 debris-dragged plumes, each torn a different way each pulse. That is Benjamin's own reasoning ("material caught up in the smoke… making it go in all kinds of directions"). It gives asymmetry for free and stays different on the hundredth viewing, because the blob dice change every pulse.

### What I'd need to see
- Every 0.1 s, 1 to 9 s: the first touch.
- A slanted or sweeping beam.
- Lever 1 against lever 0 at w20.
- Three runs from different seeds, to judge variety.

### Confidence
Medium-high. It rests on the frame measurements above and on the code at look.rs:790-876 and ion.rs:216-269, 346-356. I saw the motion only through frames sampled every 0.1 s.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion\lit-sheet.png, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion\lit12-zoom.png, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion\end-sheet.png
