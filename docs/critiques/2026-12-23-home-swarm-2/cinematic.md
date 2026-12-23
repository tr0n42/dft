## Cinematic critic: the home swarm, the Hoard page and the Gateway map (build 128b811, 6f93bb9)

**Verdict:** rework. The Forge's star works: caged, siphoned by beams, flaring. It is the focus and it reads at a glance. The rest misses what Benjamin asked for. The swarm doesn't really run from the pointer, the complexes are never hidden so there is nothing to reveal, the "activity" reads as TV static, and the map's 3 s zoom has a black second in the middle.

**Grade:** fiction (science fiction), so I lead on what happens. Art decides how it is drawn.

### Findings
1. [blocking] **Squads teleport, and one formation has lobes.** Each squad of 40 is a rigid blob: fixed offsets moved as one (homeworld.rs:1103-1106). At each cycle end it jumps from `b` to a new random `a` (lines 1097-1100), so 6 squads jump every 9-14 s. Separately, the Gateway's seed swarm sits on a ring with 3 and 5 lobes that turns (line 871). The 14 Dec rulings cover both: "no group teleporting", ropes not blobs, and the "three lobed shape that appears too programmatic". Fix: each squad starts where the last one ended and flies as a follow-the-leader rope. The seed swarm should mill with no shared shape.
2. [major] **The reveal moves only the drones, and leaves a ring.** The dark body under the drones is drawn once and never moves (homeworld.rs:628-645). Measured round the Gateway pointer (home-0 against home-pointer-gateway, radius from (965,290)):
   - 120-180 px from the pointer, bright drones drop from 10% to 0.4%, but body blocks stay at 76-85% cover;
   - at 180-230 px, drones double, 10% to 20%, into a crisp circle (an ellipse at the Archive).

   So you get a grey carpet with a neat bubble on it (14 Dec, shapes you can read the formula of). It is also a hole held to the pointer's position, with no "run away" in it. Fix: the body parts too. Each drone's push varies (1.0-1.6 of the radius) and has inertia, so they scatter and drift back over 1-2 s, leaving a ragged wake that closes behind the pointer.
3. [major] **Nothing is hidden, so the reveal has no payoff.** Complexes sit at y ±165 m (homeworld.rs:62-66), on the rim of a smooth oval with lumps of 10/6/3% (line 221). Hoard, Gateway and Forge stick out of its top edge in every still, and the middle 60% of the screen has no feature. The density of bright pixels from y 200 to 800 stays at 9-21% (x 700-1200): one even oval, the paramecium of 15 Dec. See Challenge.
4. [major] **The activity can't be read.** 70% of drones circle on their own 4-18 m loops. The 40 ropes are closed ellipses (lines 506-516) and I can't pick one out in a 2x crop (home-0, x 900-1400). The squads show as a few amber dots. Fix: fewer, denser ropes with lamps lit, running between complexes as supply lines (Hoard to Forge carrying ore, Forge to Gateway carrying drones), so motion means work.
5. [major] **The map's zoom goes black in the middle.** At 1.2 s the camera is at about 11,000 LY (log interpolation, starmap.rs:194). The sector fades in only below 4,000 LY (line 240), about 1.5 s in. map-zoom-1.2.png is black apart from a clipped dust patch with hard edges at about y 160 and x 30. Then at 2.2 s, five labels pile into a 300x250 px box. Fix: layers of star fill, one per power of ten in distance, so detail keeps arriving. Labels come in only past 95% of the zoom: home, then the rings, then each target with a tick.
6. [major] **The targets look like field stars.** Each is a 6 px square in its grade colour (starmap.rs:316), the same oranges and yellows as the field stars. Its corner ticks are 3 px and dim. You find a target by reading text (map-zoom-3.png). Fix: dim the field, make targets bigger lit block stars, and draw a dotted route from home to the hovered target. On pick, the camera eases toward the target.
7. [minor] **The tickers are cut by a hard box.** Flat text clipped by a rectangle (home.rs:146) is cut mid-glyph at both ends (home-0: ": 2427.247", "YE"). It reads as a broken panel, not a hologram. Fade the ends block by block.
8. [minor] **The Gateway is the weakest complex.** It is the one that launches the next run, but it is drawn with masts and a crane 1-2 blocks wide (gw crop). Nothing says "ready to deploy". It should fill with the starter swarm as the load grows. A launch from here on SEND is not shown.
9. [minor] **The thumbnail barely shows that it turns.** A round speckled disc at 0.25 rad/s (25 s a turn) shows almost no rotation in stills. A survey scan line sweeping across as it turns would read better.
10. [minor] **The Hoard has no payoff.** The table is static, and its colour key is unclear: Ir at 3 t is the reddest cell while Fe at 1.25 MT is pale. When you open it after a run, the cells that run filled should fill and count up.

### Challenge
**Hide the complexes, then reveal them.** Move them in (y about ±100 m) and let the swarm swell over each one, so at rest each is 50-70% veiled. Only its working light leaks through: the Forge's glow, the Archive's arcs flickering in the mass, the vats' colours. Moving toward a light parts the drones and the body like a curtain, with a wake. That is what "the swarm reveals it fully" asks for. It gives anticipation (lights that draw the eye, as the 9 Dec spotter ruling asks of menace that builds) and a payoff on every visit, and it fixes the even oval for free. Today the reveal adds only a ring around something you could already see.

### The lever
I propose three parts: `spectacle_home_flee` (at 1: drones tumble, lamps flare, the wake is twice as wide and closes over 3 s); `spectacle_home_events` (at 1: flares, strikes and failed experiments every 4-8 s instead of 8-25); `spectacle_map_swoop` (at 1: the camera banks through the arm on the way in).

### What I'd need to see
- A tape of the pointer sweeping through the swarm.
- The real hover, not the faked one: the evidence shows "HOVER A COMPLEX" in both pointer shots, so the dimming and lighting aren't shown.
- A squad's cycle filmed at 4x.
- The SEND launch.

### Confidence
Medium-high. It rests on measured stills and code, not on motion.

### Questions for the director
1. How should the swarm's dark body be drawn so it can part, and still read as one mass?
2. What does a destination star look like in blocks, next to a field star?
3. What is the Gateway's "ready to deploy" silhouette?

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-home-swarm-2\
