## Cinematic critic: the spotter drone (build 2)

**Verdict:** rework. The drone itself is mostly there, but the mark's countdown gets quieter as the hit nears, which is the wrong way round. The surveying eye Benjamin asked for barely shows before the blow, and at play zoom almost none of the menace can be read.

**Grade:** this isn't a blast kind. It's a made-up machine (docs/destructive-toybox.md:29), which I treat as an invented device. So I lead on what the device does: its beats, timing, motion and the mark's rhythm. Art leads on how it is drawn.

What works: the laser and the rod's trail converge on the spot (kinetic frames -0.3 to 0.1), and that is a strong image. The lock flare with the slit pupil reads in close-up (close-arrive -1.8 and -1.7). The air-shock jolt lands at +1.1 to +1.5 s, about ±7 px at 1 m/px, measured from the hull's centroid.

### Findings
1. [blocking] **The ring tempo slows toward the hit, and the last half-second is empty.** Births are counted back from `t_hit - life` (units.rs:1993-2002), so no ring is born in the last 0.8 s. The 0.12 s period floor is never reached. Working it through gives three rings in total, born at -1.49, -1.11 and -0.80 s, with periods of 0.38 then 0.31 s. In rings-frames, -0.17 and -0.03 are the quietest frames of the whole lock, with one shrinking ring and then nothing. Benjamin asked for "a higher tempo". The fix: birth rings forward from the lock so the period shrinks to about 0.08 s at the hit. Each ring's life should be about 2.5 periods so fast rings don't overlap into mush. That gives 8 to 10 rings, and the last one closes as the blow lands.
2. [major] **The rings close in, but he said "rapidly expanding circles".** This was swapped without his ruling. Closing in is a good countdown, but it's his call: film both for him, or keep the closing countdown and add an expanding ping from the spot on every beat.
3. [major] **Before the blow, the eye surveys for only 0.65 s.** It watches from -2.55 s (`SPOT_IN_S + SPOT_SETTLE_S`) and locks at -1.9 s. In the eye crops (out/critic-tmp/cinematic-spotter2/eye-sheet.png) the iris stays in the right half of the socket the whole time. It only roams later, in the linger (close-linger sheet, 23.0 to 23.6 s), after the anticipation is over. The patch of light where it looks can't be seen. Against the -4.2 s frame, the wide frames -2.5 to -2.0 change in fewer than 210 pixels, the same as at -2.5 before the patch's light is even counted. Fix: survey during the dive and the settle as well, and show the gaze on the world as a patch of ground blocks tinted like the rings (see Challenge).
4. [major] **The menace doesn't read at play zoom.** At 1 m/px the drone is 27 by 24 px of dark grey on purple. Its bright values are the 5-px iris and two telltales, and at 2 m/px (two.png) it's a speck. This extends the 9 Dec ruling that announcers build anticipation: the lock should be a beat a player sees. Proposal: the eye's dark-red veins ignite as it locks, and the eye lights its own brow and pincers through the one light pass. Add an eye-opening on arrival too, carapace lids parting over the socket, matching the 26 Nov sapper ruling that units have a build-up.
5. [minor] **The arrival has no beat.** It starts at about 490 m/s (3 × 180 m / 1.1 s), faster than sound, and then just stops with a 6 m overshoot. A blocky vapour ring, shed as it brakes, would be both plausible and loud.
6. [minor] **Nothing happens at the moment of the hit.** The eye stays locked and the laser stays on. The first reaction is the jolt at +1.1 s, and the ion beam gets no jolt at all (`blast: false`). Add a "confirm" beat at t=0: the telltales flash and the pupil snaps wide.
7. [minor] **It leaves without a beat.** It rises 500 m straight up with no turn and no glance back (close-linger 23.6 to 24.0 s). A last look at the scar before it goes would carry the follow-through.
8. [minor, defers to art] **The laser is a 1-px line at 1 and 2 m/px.** It reads, but faintly.

### Spectacle lever
Nothing on the spotter is on the lever yet (src/spectacle.rs has no spotter parts). These parts are proposed; at 0 each is today's look or less:
- `spotter_mark`: at 1, rings at 1.5× their radius, ground bands three blocks thick, and the period floor at 0.06 s.
- `spotter_gaze`: at 1, the gaze patch is a bright block-lit patch that sweeps between targets.
- `spotter_arrival`: at 1, the vapour ring as it brakes and a deeper dive (about 400 m).
- `spotter_laser`: at 1, three blocks wide with a hot core.
- `spotter_flinch`: the shock jolt, 8 m today, 20 m with a tumble and a recovery at 1.

### Challenge
**One clock for everything.** Ring births, laser blinks, telltale pulses and iris pulses should all beat together on one accelerating clock, and the blow should land on the downbeat. For the ion cannon, slow the countdown's final interval to the beam's own pulse period (0.8 s here), so the beam carries on the rhythm the spotter started. The player learns the countdown and feels the drop coming, which is what stays good on the hundredth viewing (9 Dec ruling: blended, flowing beats).

### What I'd need to see
- A film at 30 fps of the final 0.6 s once the tempo is fixed.
- The drone at play zoom with the lock flare at 2 m/px.
- A salvo of 3 or more calls, to see whether the drones crowd each other.
- An ion sweep, where the laser leads the beam.

### Confidence
Medium-high. The tempo and survey-window findings come from the code and the frames together. The ground-patch result rests on a pixel-difference measurement. The judgement on menace is taste.

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-spotter2\ (eye-sheet.png, rings-sheet.png, wide-drone.png, jolt-sheet.png).
