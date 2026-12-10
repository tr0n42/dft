## Cinematic critic: the spotter drone (build 4)

**Verdict:** pass with changes. The arrival, the lock and the accelerating rings now make a real 5 s build-up, but the drone's eye leaves the blow at the payoff, its survey points at the wrong ground, and it gets lost in the plume before its exit.

**Grade:** not in the grade table. It is a made-up machine, so I treat it as an **invented device**: I lead on what it does (timing, gaze, how it reacts). The accuracy critic keeps the shove physics at lever 0. Art decides how it is drawn.

### Findings
1. [major] **The eye looks away at the climax.** The laser goes off at hit+0.5 s (game/src/ion.rs:217). After that the gaze goes back to random glances, and 20% of them are at the sky (game/src/units.rs:1889-1911). In the close-arrive frames from 0.6 to 1.2 s, the iris and the gaze cone point up and to the right at empty sky while the beam's eruption fills the ground below. The watcher turns its back on its own blow, and a second green line pulls the eye away from the blast (art-style §7, one focus). **Fix:** hold the gaze on the spot for at least 1.5 s after the hit. Then, for as long as the beam runs, glance only at the destruction: the head of the plume, the biggest blobs flung out, the mouth of the shaft. No sky glances and no gaze cone once the blow has landed.
2. [major] **The survey points at the wrong ground in the target's colour.** Glances range over ±4 reaches (units.rs:1911). At wide -3.8 s and -3.0 s the cone lands on the lava about 450 px (450 m) right of the spot, and in the kinetic film at -4.6 s about 300 m right. The swing between the sky and the ground is drawn as a straight line, so the cone can end in mid-air (units.rs:1925-1930): wide -4.6 s ends about 265 m above the ground. A first-time player reads "the strike goes there". **Fix:** make the search narrow in. Each glance's range shrinks with the time left, so the last two or three fall inside the reach, and the lock finishes a zeroing-in rather than breaking off a random look. Sweep the cone along the ground, never through the air.
3. [major] **Lost in the plume, then gone.** In close-linger from 20.0 to 24.0 s the hull is mostly covered by dust (hull at roughly 20-40% visible in the 22.5-24.0 s frames). Its "one last look" (22.2-23.0 s) is hidden. The exit shows for about 0.4 s (24.2-24.6 s) and then it has gone. **Fix:** have it back away from the plume as the cap spreads toward it (climb or sidestep as the plume grows). That shows the plume's scale and gives the drone character. Then make the exit its own beat: a turn, the eye dimming, then the burst away. Whether it is drawn in front of the dust is art's call.
4. [major] **The blow barely touches it.** In close-arrive (0.12 m a pixel), the hull's top edge stays at 403 px from -1.9 to 1.2 s. Its sides move 7 px (0.85 m) at 0.8-0.9 s and come back by 1.2 s. That is about 3% of a 27 m drone, and about 1 px at wide. A drone rocked by the blow is the best scale cue in the scene. Lever part below.
5. [minor] **The mark reads only up close.** At 1 m a pixel the rings are 1-2 px dashes on the skin (wide -0.6 to -0.1 s, zoomed), and only the flash across the reach at the hit reads. In this film the default green is also close to the teal foliage.
6. [minor] **Every call has the same choreography.** Each call runs exactly the same 5 s script: it drops 180 m from 90 m to one side (units.rs:1649-1650), surveys for about 2.5 s, locks for 0.3 s and lases for 1.6 s. On the fiftieth call (taste, 9 Dec, repetition), vary how it arrives: from the swarm's direction, with a different overshoot, sometimes a sweep across. Small fact: the brief says the lead is 4 s, but blast.rs:45 has `KINETIC_LEAD_S = 5.0`.
7. [minor] **The lock lasts 0.3 s** (3 frames at 10 fps). Give it a physical beat: the drone drops about 1 m from the recoil as the laser fires and its tendrils snap tight. This extends the 26 Nov sapper ruling that units have character and a build-up.

**Spectacle lever.** No spotter parts are on it yet (docs/spectacle-lever.md). I propose:
- `spot_knock`: real 1 (today's 2-3 m), movie 4. At 1 it is shoved 8-12 m with the shear at its maximum, tendrils flung, the eye squinting to a slit for 0.3 s, and an overshooting recovery.
- `spot_mark`: real 1, movie 2.5. Skin depth goes from 4 to 8 blocks, the ring run from 20 to 40 m, the light doubles, and the last ring period goes from 0.16 to 0.10 s.
- `spot_flare`: real 1, movie 2.5. The iris flash when the blow lands and the flash across the reach last 0.3 s now; at 1, 0.7 s, and the eye's light reaches twice as far.
- `spot_tremor`: see the Challenge. Real 0, movie 1.

### Challenge
**Make the ground flinch.** The mark is a tint 1-4 blocks deep, which a cross-section turns into a hairline. Instead, as each ring passes, nudge the surface's top blocks and plants up by one block on screen only, and let them settle back, with a small puff of dust at the front of the ring. As the tempo rises, the ground visibly shivers faster under the drone's attention. Motion and dust read at any zoom where a 1-block tint doesn't. The effect stays in the world (art-style §4) and does what Benjamin asked of the alpha mask ("highlight the ground"). It also turns the 9 Dec menace ruling into something the ground itself shows: the planet knows what is coming. At lever 0 it is off.

### What I'd need to see
- Both films at the zoom the player normally plays at. At 1 m a pixel the drone is only 27 px, and its intimidating look may be lost further out.
- Whether `real_t` moves in the films. Its 1.2 m bob doesn't show (the top edge stays at 403 px over 3 s).
- A salvo or kinetic rain: how many spotters, and whether they stay readable.
- A colour other than green on a planet with foliage.

### Confidence
Medium-high on findings 1-3: they are plain in the frames and the code. Medium on 4: the camera might be tracking the drone.
