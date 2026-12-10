## Cinematic critic: the spotter drone (build 3)

**Verdict:** pass with changes. Close up, the drone has character. At the wide zoom (1 m a pixel), where the strike is watched, the build-up it exists to sell doesn't read: the only beat you can see there is a laser line that doesn't change.

**Grade:** not in the grade table. It is a made-up machine, so I treat it like an invented device. I lead on what it does: its rhythm, its menace, how readable its mark is. How it is drawn is art's call. Shock timing defers to science.

What works: the hood and brow, the slit pupil at lock, the veins kindling (out/critic-tmp/cinematic-spotter3/lock2.png, -1.3 to -1.1 s), the laser ending at thick smoke, and the kinetic rod's streak running alongside the laser (kinetic-sheet, 0.1 s).

### Findings
1. [major] **The build-up doesn't read at the viewing zoom.** At 1 m a pixel:
   - **Lock-on:** it shows as a few green specks on a drone 27 px wide (my crop wide-drone.png, -1.2 s). Its flare is 7 px of pale mint.
   - **Rings:** each is a 1-4 px tint along the turf (wide-mark.png, -0.6 to 0.0 s). I measured green excess column by column in rings-frames at 0.4 m a pixel: a passing ring is only about 2-3 times the zone's tint, and the mint sits on green-topped turf.
   - **Laser:** from -1.1 to +0.4 s it holds the same 1 px line at a constant alpha (units.rs:2030). Nothing builds.

   This fails his "menace that builds anticipation" (taste, 9 Dec). The fix:
   - Make the laser pulse on every ring birth, and widen it from 1 to 3 blocks over the last 0.5 s.
   - Grow the spot from 2 to 6 blocks.
   - Give the rings at least 3 screen pixels at any zoom.
   - End with a stamp: the whole reach flashes once at the hit.
2. [major] **The last part of the speed-up strobes.** The ring period bottoms out at 0.08 s, which is 12.5 Hz (units.rs:2073). Each ring then lives 0.2 s and crosses its 133 m at an average of 665 m/s (units.rs:2086, 2093). From -0.2 to 0 s my column profiles flip between two patterns on alternate frames, so the rings shimmer in place instead of travelling (art-style §7 "one body"; ruling of 3 Dec on judging frame by frame). Floor the period at about 0.16 s and carry the rest of the build in brightness and the laser's pulse.
3. [major] **The mark gives no direction and no weapon.** The rings run out the same distance both ways (units.rs:2095), even for the 45° kinetic strike. The toybox promises that strike a lopsided crater thrown downrange (destructive-toybox.md, kinetic row, "Angle"). Ion and kinetic also run the same script (ion.rs:222, kinetic.rs:39). The fixes:
   - Run the rings about 1.0 times the reach downrange and 0.5 times uprange, scaled by the angle.
   - Kinetic: have the eye glance up the line the rod will come in on just before lock.
   - Ion: whiten the centre of the zone tint as the precharge builds.
4. [minor] **The dive has no brake beat.** It enters at about 490 m/s (3 × 180 m ÷ 1.1 s, units.rs:1642-1649) and stops dead. Its overshoot is 6 m, which is 6 px wide (wide-strip.png, -3.5 to -2.7 s: a dot sliding in). The sapper ruling of 26 Nov gives units character. At the brake, have the tendrils whip forward and puff out some displaced air blocks; during the dive, leave a short wake of fading hulls in the swarm's colour.
5. [minor] **The survey happens when nobody is looking.** Before the lock it gets about 0.65 s after settling, one or two glances. Most of its looking runs during the 20 s beam and the linger, when all eyes are on the beam. The patch where it looks (units.rs:2021: alpha 0.3, ±4 m) can't be seen at the wide zoom. Ion is called at -5 s (per the brief), so start t_from about 1 s earlier.
6. [minor] **The exit is just a lift.** It accelerates up 500 m over 2 s (units.rs:1806-1809; out/spot2/close-linger-sheet, an older build). Give it a closing beat: one last stare at the scar with the pupil narrowing, a blink of the brow, then it peels off toward the swarm.

### The spectacle lever (none of the spotter's parts are on it; a grep of units.rs and src/spectacle.rs finds none)
A real laser designator is infrared and can't be seen. I'd anchor "real" at today's look, since the pointer is a game affordance; accuracy should confirm.
- `spot_mark` (1.0 today → 3.0 at the movie end): ring height and brightness. At 1, the rings stand up as dithered walls of blocks 3 high, and the hit flashes the whole reach.
- `spot_laser` (1.0 → 3.0): laser width and how deep its pulse goes. At 1: 3 blocks wide, with sparks thrown off at the spot.
- `spot_lock` (0 → 1): at 1, a 0.1 s hitstop at the lock, and the iris's light reach tripled (fx::emit 18 → 54, units.rs:2014).
- `spot_arrival` (0 → 1): at 1, the wake and the brake burst from finding 4.
- `spot_shock` (1.0 → 4.0): how hard the blast rocks it. Today's per-pulse ion knock is about 1 m, which is invisible (units.rs:1820).

### Challenge
**Make the gaze a searchlight that narrows into the laser.** Draw the eye's look as a faint wedge of dithered blocks in the swarm's colour, alpha about 0.1, with its foot widened to ±15 m on the ground. It sweeps the ground during the survey, and at lock it collapses into the needle of the laser. That turns survey, lock and lase into one arc that reads at the wide zoom: the menace becomes visible, and the lock becomes an event you can see. The glances are already seeded per call (units.rs:1869-1879), so each call sweeps differently and the variety comes free on the fiftieth viewing. I'm extending his ion-cannon ruling of 9 Dec (contrast sells power): a wide, wandering gaze that narrows to a point is the same order-from-chaos contrast, built into the anticipation.

### What I'd need to see
- A 6-slug salvo. kinetic.rs:28-41 gives each strike its own drone, so that's six drones and six lasers. Is that a spectacle or a mess?
- The same scene on a planet without green turf, or with the swarm colour changed on the F8 wheel.
- The exit and the linger on the current build.
- The scene at whatever zoom the game opens at.

### Confidence
Medium-high on findings 1 to 3: they rest on crops and column measurements of the given frames. Medium on 4 to 6: the exit film is older than this build, and my reading of the shock knock is small-pixel.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-spotter3\ (wide-strip.png, wide-mark.png, wide-drone.png, lock2.png, handoff.png, kin-drone.png).
