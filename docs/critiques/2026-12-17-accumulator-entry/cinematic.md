## Cinematic critic: the Accumulator's entry (package, impact, waking, snake legs)

**Verdict:** rework. The unfurl is a real beat, but the two moments that sell the entry both fall flat. The 14 s fall shows a still picture, and the impact swaps a falling package for a standing machine in one frame, with nothing hiding the swap.

**Grade:** Invented device. Science leads on the crater and the ground; I lead on what the device does: its fall, how the shell fails, its waking, its timing and the camera. Drawing is art's call.

### Findings
1. [blocking] **The fall doesn't move.**
   - The camera stays locked on the package, so for 14 s it sits at the same spot in the frame against stars (sheet-fall-impact.png, 4.0 to 13.5 s). Nothing passes it.
   - The ground only appears 0.3 s before the hit: it is off-screen at 13.650 and the shield touches at 13.983 (out/critic-tmp/cinematic-accumulator-entry/impact.png).
   - The pose uses `alt*(1-(0.35s+0.65s²))` over 14 s from 4 km (energy_art.rs:951), which ends at about 470 m/s drawn. Locked to the camera, even that can't be seen.
   - His "flaccid" complaint (17 Dec) is now about the camera, not the curve.
   - Fix: give the fall 4-6 s on screen, not 14. Either cut to the ground target, or let the camera lag so the package crosses the frame. The ground has to be in shot for at least the last 2 s.
2. [blocking] **The impact is a cut, not a hit.**
   - Between 13.983 and 14.050 the glowing package becomes the bare machine standing on a finished floor.
   - What is drawn for about 96 kt: a pale flash dome and a grey cloud some 300 m wide. There is no fireball, no ejecta thrown sideways (extending the ion ruling of 9 Dec) and no shake that I can see.
   - The shield's "60 glowing plates" are 1-3 blocks each (energy_art.rs:1765), so 1-3 px at 0.9 m/px. I found one, at 14.38-14.58 s.
   - Fix: hide the swap. Dust and fire should cover the machine for 1.5-2 s (the hide-behind-the-fireball cheat), with the plates as 12-20 visible slabs of 4-8 m that tumble, glow and land with dust.
3. [major] **No crater can be read, so it can't be seen crawling out of one.**
   - At 16.0 s the skyline barely dips. The pit reads as a lit lens of strata, an X-ray window.
   - The same lens appears with no crater in it, right of frame at 40 s and 75 s (walk40-75.png).
   - At 24.8 s it is already standing at surface height.
   - Between 40 and 74.9 s, ground features hold their screen position within about 10 m, so it doesn't walk off in the film. The ending beat ("crawls out ... begins its walking") is missing.
4. [major] **The waking beats are smaller than a pixel.**
   - The shudder is 0.35 m (energy_art.rs:961) and the heave 0.8 m (:956): under 1 px at 0.9 m/px.
   - In the "crash down" (crash.png, 21.0 to 21.6 s), the legs lower over 0.6 s while the body doesn't drop, and I see no dust burst and no shake. That is the same flaccid problem he named, moved to a new beat.
   - Fix: the legs slam in about 0.15 s, the body drops 3-5 m and rebounds, dust comes from all four feet, and the shake part fires.
5. [major] **It lights up inside a flat grey wall.**
   - From 25 to 50 s, impact smoke fills most of the frame (sheet-wake.png). The unlit-to-lit reveal has no dark to read against.
   - Its lamps light none of the smoke round it, so the brightest thing on screen is the smoke itself.
   - Fix: let the machine's light catch the dust round it, so the cloud glows from inside as each block comes on.
6. [minor] **The fall's smoke is two strings of identical beads.**
   - Two fixed emit points (energy_art.rs:1730-1733) give two even columns of round puffs (sheet-fall, 7.5 to 13.5 s).
   - That is a shape whose formula you can read off the screen (14 Dec ruling).
   - Fix: emit from random points along the whole rim and shed the puffs into the wake unevenly.
7. [minor] **Repetition.** It is 36 s from release to walking, and 14 s of that is the dead fall. On the tenth landing a player will want the fall short and the hit loud (9 Dec, judge on repeat viewing).

What works: the unfurl in close-up (legs droop, rise into a V, splay, arch onto the rims, 16 to 24 s) is a creature waking, and the best beat here.

**Spectacle lever (new parts):**
- `acc_trail`: the fall's streak and smoke. At 1, a burning wake of 1-2 km that stays in the sky about 20 s.
- `acc_plates`: the number, size and speed of the shell's plates. At 1, 20 burning slabs of 8 m that tumble and leave debris.
- `acc_wake`: the size of the leg-crash drop, the heave and the shudder. At 1, a 5 m drop, 4 m heaves and a 3 m shudder.
- `acc_hide`: how long dust covers it after the hit. At 1, 3 s, the legs reaching out of the cloud first.
- The kinetic hit should also drive the existing `shake`, `flash`, `slow_motion` and `bursts` parts. Whether it does now is not shown.

### Challenge
**Shoot it from the ground.**
- At about -5 s, the camera settles on the landing site, which is already marked (the spotter's pulsing mark is in the game).
- A point of light appears at the top of the frame. It grows into the glowing shell, its wake drawn across the sky, coming fast because the ground is in shot.
- The hit fills the frame and the dust swallows everything.
- Then, staying in his order, the legs reach out of the cloud one by one, crash down and lift it, and the lights come on with the cloud glowing from inside.

This gives anticipation, a hit and a reveal (the menace-builds ruling, 9 Dec), and it costs less than 14 s of tracking.

### What I'd need to see
- A film with the ground in shot for the last 3 s of the fall.
- The kinetic strike's own fireball, ejecta and shake, filmed alone.
- The crater's surface profile before and after the hit.
- The walk from 36 to 150 s.
- The shell's plates at 0.4 m/px.

### Confidence
Medium-high. It rests on frame-by-frame crops, the code's numbers and two whole frames 35 s apart. The crater finding is medium: the lens's meaning isn't stated anywhere I can check.

### Questions for the director
1. How should a fresh pit read in this cross-section: open to sky and smoke with a raised rim, or as the lit lens? Which one makes "crawls out of its crater" legible?
2. What is the shell's signature way of failing: shattered slabs, petals peeling open like a seed pod, or a burning ring sliding off down its legs?
