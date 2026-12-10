## Cinematic critic: the spotter drone (build)

**Verdict:** rework. The drone flies in and lases the spot, but the drone is "mostly just a visual pointer", and its pointing doesn't work: the mark on the ground can't be seen at play zoom, it tells the player nothing about when the hit comes, and the surveying eye hardly moves.

**Grade:** an invented device (a made-up machine, toybox:29). So I lead on what it does: its behaviour, timing, beats and the mark. Art decides how it is drawn (toybox:47).

### Findings
1. [blocking] **The mark isn't circles, can't be seen at play zoom, and doesn't count down.**
   - In a cross-section, a ring on the surface becomes two bands running apart along the grass line. The code draws them 13 m long and 2 cells deep (units.rs:1806-1840).
   - At 0.3 m a pixel they show as a faint green smear (my crop out/critic-tmp/cinematic-spotter/rings-crop.png, from rings-frames -2.6 to 0 s).
   - At 0.8 m a pixel (wide-frames -2.2, -1.5, -1.0, -0.5; crop wide-spot.png) they are 1-2 px of green that looks like the grass. Only the 5-cell pulsing spot (about 4 px) is visible.
   - The drone hovers 555 m out and 345 m up (units.rs:1689-1692), so the laser comes in at about 32° and grazes the slope. The uphill band runs along the laser and merges with it.
   - The tempo is fixed (RING_EVERY_S 0.28, units.rs:1658), so the mark says nothing about *when*. The kinetic strike's old mark already sped up towards the hit (kinetic.rs:67), so the new mark is a step back.
   - **Fix:** fill the bands down into the cut face below the spot (half-discs tinting the rock's own cells: the "alpha mask" he asked for). Start the period near 0.5 s and shorten it to about 0.12 s at the hit, with the last ring collapsing onto the spot at t=0. Make the rings reach at least the blow's own radius.
2. [major] **The eye doesn't survey.**
   - The places it looks at are within ±1.5 reach of the spot (units.rs:1724-1734). From where the drone hovers they all sit in a cone of about 25° down and to the left, so the iris stays pinned to the left of the socket (clamps at units.rs:1744).
   - In my crop leave-eye.png (close-leave 20.1 to 23.2 s) the iris moves by one 2 m block.
   - It surveys only for 1.5 s before lasing (mostly off-frame) and in the 3 s linger. At 0.8 m a pixel the iris is 3-4 px.
   - This misses his 9 Dec ask: "looking at various things".
   - **Fix:**
     - Send the gaze across the whole scene: trees, the sky, the swarm.
     - Let the iris travel the full socket.
     - Show the gaze as a dim patch of lit ground cells that hops to where it looks. That reads at play zoom, and its snap onto the spot becomes the lock-on beat.
3. [major] **Nothing on screen after the press, and no lock-on.**
   - The ion beam is called at -5 s, but the drone starts at -4 s from 600 m up (units.rs:1700) and first shows at -2.9 s. Wide-frames -4.2 to -3.0 are empty (my crop arrive-strip.png).
   - It fires the laser at -2.5 s while still dropping at about 180 m/s (arrive-close.png: 120 px per 0.1 s at 0.15 m a pixel), with no braking and no settle.
   - **Fix:** the drone is on screen within 0.2 s of the press. Then:
     - a hard brake with an overshoot and a 0.3 s settle;
     - 0.6 s of survey;
     - a lock: the iris shrinks to a slit and the eye flares, then the laser snaps on.
   - This extends the 9 Dec ruling that menace builds anticipation.
4. [major] **Not intimidating, and it flies like a lift.**
   - In close-zoom.png it reads as a diving helmet with a green keyhole: a cute one-eyed critter.
   - The tendrils are four straight columns swaying on a sine (units.rs:1749-1756). They don't react to the dive, and the hull never banks or tilts.
   - At play zoom it is a 32 px dark speck, about the size of a tree (26 m at 0.8 m a pixel).
   - The sapper ruling (26 Nov) wants character. Ideas, for art to draw: a hooded brow, a slit iris when it locks, tendrils trailing in the dive and whipping on the brake, a tilt into each move.
5. [minor] **The laser stays on through the whole 20 s beam** (ion.rs:212, t_end = end). In s1 at 4-16 s the green line runs into the plume and pulls the eye from the beam (art-style §7, one focus). Give it an end beat: hold to +0.5 s, then cut as a handoff. Keep it on only for sweeps, where it leads the beam.
6. [minor] **The kinetic strike gets two marks:** the red blinking diamond (kinetic.rs:64-80) plus the spotter's rings. That's from the code; no film shows it. Keep one mark, in the player's colour.
7. [minor] **The lead time adds up with repetition.** The ion cannon is ruled a digging tool (9 Dec), and every call has 5 s of lead before it fires. A spotter already on station (lingering) should take the next call without flying in and lock in about 0.5 s.

**Lever parts (proposed):**
- `spotter_size`: the drone 1.0 to 1.8x.
- `spotter_mark`: the mark's reach, depth into the face and brightness, 1.0 to 2.5x.
- `spotter_lockon`: none at real. At movie, an eye flare, a laser snap with a burst of the player's colour at the spot, and a 2-frame tremor.
- `spotter_buffet`: the blast rocks the drone. At real, a slight tilt. At movie, a hard rock and recovery with the tendrils streaming. This sells how close it is and the blow's size.

### Challenge
Paint the target *into the cross-section*: shrinking half-rings tint the rock under the spot, and the outermost one is the blow's real reach. For a kinetic strike the crater is worked out during the lead (explosion-rules.md:200-207), so it can be the true crater's outline. The player would read where, how big and when at a glance. It gives him the circles he asked for, and the scar afterwards matches what was promised: a promise and then its payoff.

### What I'd need to see
- A kinetic strike with its spotter.
- A typical play zoom (about 2-4 m a pixel).
- Two calls close together (do the drones overlap?).
- A target behind a ridge (nothing stops the laser at rock: paint.rs:67).
- Lever 1.

### Confidence
Medium-high. It rests on the code and on my measured crops (in out/critic-tmp/cinematic-spotter/). Nothing on kinetic is filmed.
