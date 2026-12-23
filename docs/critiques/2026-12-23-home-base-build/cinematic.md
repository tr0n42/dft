## Cinematic critic: the home base and the game loop (build)

**Verdict:** rework. The two moments Benjamin named, the pulse and "joins the master swarm", don't come across: one is hidden and the other isn't shown at all. The trip's middle 5.6 s is a still picture, and the city is a still image with a few moving dots on it.

**Grade:** fiction, so spectacle leads on what happens (the pulse, the trip, the homecoming, the city's life). Science keeps conservation: the masses on screen should match the book. Art decides how all of it is drawn.

### Findings
1. [blocking] **The swarm never joins the master swarm, and no starter swarm buds off.** Going home, the arc just shrinks to nothing (`shrink`, travel.rs:181) while the city dissolves in as random noise (home.rs:722-747). Nothing merges into the band, the band doesn't thicken, no stratum is poured and no drum is lowered. The trip out starts with the same dissolve over the city, so nothing leaves the band either. trip-6 and trip-7 differ by only 408 px (couriers and smoke), so the city doesn't react to the return at all. H9 says new works "appear during the arrival beat", but there is no arrival beat. **Fix:** the arc flies in as a rope, pours into the band, and the bulge spreads along it. The haul falls into a new hoard stratum and the drum lowers. Add whatever the run paid for during this beat, so the player sees what their 35 minutes bought.
2. [major] **The pulse is hidden.** It plays at 0-0.45 s (travel.rs:179) while the sky is still dissolving in (`come_in` runs to 0.6 s, travel.rs:140). It lights about 60 blocks on an arc 64 blocks wide (travel.rs:178) on a black screen. The planet just eaten isn't in the shot, so its scar plays no part in the run's ending. Taste 26 Nov: an ending "is a sequence, not a switch".
3. [major] **The hold is a still picture.** Between trip-0, trip-2 and trip-4 (2.0 s to 4.4 s), zero pixels change in rows 180-460; only the board and the bead move. At constant beta that is correct physics, so it is the right picture at lever 0, but it plays like a loading screen and will be seen fifty times or more (9 Dec ruling on repetition). The board makes it worse. `ease_board` (travel.rs:104) gets through 93% of the days by 4.2 s, so the last 2.6 s crawls from day 245 to day 247. T4 asked for it to slow only over the last second.
4. [major] **Every trip home looks the same.** The heading is fixed per playthrough (travel.rs:147) and the arc is the same size whatever came home (travel.rs:178). The haul, the body and the distance change nothing on screen. **Fix:** colour the arc's blocks with the haul's materials and size it by log haul, and take the heading from where the body sits in the galaxy.
5. [major] **The master swarm is a static, evenly speckled ribbon.** The band is drawn once into the cached city picture (home.rs:236-252). This goes against 13, 14 and 15 Dec: a living crowd in sentinel motion, loose and uneven. **Shortcut:** a few hundred particles in ropes over the cached band, plus its rows scrolled at three speeds. At this zoom the eye can't tell this from simulating every drone. It shows through only if the ropes repeat on a visible period.
6. [major] **The landing on the new body breaks continuity.** In out-9 the body is a lit grey ball about 130 px across. In out-10 it is a black disc 390 px across, the frame's mean luminance jumps from 11.7 to 34.5, and the run's panels open over the bottom left. The first frame of a new meal looks like a different object.
7. [minor] **The couriers move like lifts.** 14 blocks ride a triangle wave straight up and down on fixed columns (home.rs:626-635), with periods of 9-16 s, so they repeat in plain sight. Extending 14 Dec ("swirling whirlpool"; machines go to their work): give them ropes from the band to a named work.
8. [minor] **The forge smoke is sprite puffs.** It is drawn as squares that grow (home.rs:649-657). Taste 10 Dec: fluid is the house style. [defers to art]
9. [minor] **Text overlaps:** "ROCK 4.87 MT" over BRECCIA and "PULSED" over CHONDRITE (hoard.png), and SHATTERED over LOOSE (survey-1.png).

### The spectacle lever
None of these files name a part (grep for `spectacle` finds nothing), so the movie end looks the same as lever 0. Parts to add:
- **pulse_burst**: at 0, today's drop of blocks. At 1, one white frame, a PLASMA ring of blocks across 60% of the screen, the shed mass flung back as glowing scrap for 1.5 s, and `slow_motion` 0.35 on the first 0.4 s.
- **pulse_shown**: travel.rs:188 lights 2.2 times the share actually burnt. Make that the part: 1.0 at real, 2.5 at movie.
- **aberration**: at 1, the knot squeezed 1.5x tighter and twice as bright, with a breath on each flap.
- **trip_drift**: 0 is still, which is true at constant speed. At 1, dust and near stars stream past the arc at three depths and the arc's ropes ripple.
- **homecoming**: at 0, the merge from finding 1 at its true size. At 1, a ripple runs the band end to end, the process windows flare in sequence down the filaments, and the haul pours as a 2 s cascade.
- **forge_blow** (the director's idea): at 1, the converter tips, the city is lit orange for 2 s, and the screen shakes.

### Challenge
**Stage the pulse in the world, not on the trip screen.** The run's last shot should be the arc climbing over the body it ate, with the scar in frame and lit by the world renderer. The arc's glints go out one by one as the energy runs to zero, which is the anticipation. Then the pulse goes off using the blast machinery that already exists (flash, shake, fx particles, all on the lever). The shed mass rains back onto the body, which keeps conservation. The trip's sky crushes into the knot starting from the pulse's ring, so the ring does the wipe instead of noise. The run gets a finale, the scar becomes the payoff, and the cut between the two screens disappears.

### What I'd need to see
- A tape of the pulse at 0.25x over its first 0.6 s.
- The out trip's last second into the first 3 s of play, frame by frame.
- Two trips home from different bodies, side by side.
- The city across two visits, before and after a run, to check that old works stay where they were.

### Confidence
Medium-high. It rests on frame diffs, sizes and luminance measured on the evidence, and on the code paths cited above. There are no films of the pulse itself or of the city's motion over time.

### Questions for the director
1. How does the arrival arc enter the band as a rope of separate machines (cellular, 13 Dec), and how does the added mass travel along the band as a blocky bulge?
2. What blocky form should the pulse take at a sixth of the screen's width: a ring, a rear cone of shed scrap, or both? Which PLASMA steps, so it doesn't fight the knot?
3. Should the homeward arc wear the haul's colours, and if so, how much of it before it stops reading as the swarm?
