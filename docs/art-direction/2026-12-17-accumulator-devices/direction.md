## Art director: the Accumulator's five devices and its legs

**The obvious version:** five devices drawn by default are one machine with a coloured light swapped in: orange for fire, green for nuclear, a purple donut for fusion, a sparkly ball for antimatter, a black disk with a ring for the black hole, plus a puff of smoke of the right colour. That is almost exactly the current work. In walk-now-tier0..4.png the body, collar, legs, eyes, pods, rhythm of motion and median value (63 of 255 in every tier) are identical. The five differ only in a 36 m heart's shape and tint, the mouth's tint and the stack. The obvious legs on a tall body are a spider's: long thin segments spreading far past the body. That is the current work too.

**Defaults spotted:**
- **Habit 3 (technology shown in thin pipes / tiers told by tint):**
  - At 8 m a pixel (tests-now.png, column 3), every tier is a grey blob over two lit dots. Fission (tier 1) and antimatter (tier 3) are both a white dot.
  - Fusion (2) and antimatter (3) both use PLASMA violet in the mouth.
  - Only the stacks change the silhouette, and they are 4-6 px tall at that zoom.
- **Habit 8 (a symmetric glyph):** the fusion heart is a plain ring round a ball (tier2, heart), and the black-hole ring, though lopsided, sits alone with nothing acting on it.
- **New, 14: the spider on a table.**
  - In walk-now-tier0.png the feet are planted at about ±120 m (px 100 and 580 at 0.5 m/px), round a body 84 m wide. That gives a stance of 254 m, so the machine is wider than it is tall (252 m). That breaks his "definitely taller than it is wide" (16 Dec).
  - The knees sit at collar height and out, the shins run 45° down and out: a spider.
  - In accumulator-walk.png frame 3, the right outer leg reaches its full length and straightens into one bar (energy_art.rs:904 clamps reach at thigh+shin-0.5), which is habit 2.
  - Do instead: columns under the mass, a stance at most twice the body's width, and a knee that never straightens.
- **New, 15: the chain of tiles.** Leg segments are drawn as square tiles with a dark seam every few metres across the segment (energy_art.rs:926). They read as a chain or a centipede, not as armour. Do instead: long sheath plates of 14-18 m, overlapping, each with a lit lip, and a greave on the shin.
- **New, 16: the tinted swap.** Upgrades that change one organ's colour and nothing else: the same rhythm, the same skin, the same world effect. Do instead: each device changes the heart, the core, the crown, the skin, the rhythm, the trace it leaves on the ground, and has one rare event of its own.

**Readability at game size** (tests.py on the five pictures; out/critic-tmp/director-devices/tests-now.png; mock in legs-mock.png and legs-mock-tests.png):
- **Silhouette:**
  - Today: fill 22-23% of its box at every tier, the legs taking most of the outline. The five silhouettes differ only in the stack.
  - With the column legs below (legs-mock.png): 162 × 252 m, fill 41%. At 8 m a pixel it reads as a tower on four columns with a lantern between them: a building walking, not a spider.
- **Shrink (8 m a pixel):** the heart is the only thing that tells the tiers apart, and two pairs collide on colour. Each device needs one far read that is not a tint: a shape of light or a motion. These are listed per device below as "From orbit".
- **Three colours:** the heart and the mouth alone take the top class at every tier, which is right (habit 4 holds). The lobes' grey takes the whole middle, with nothing per device. The skin changes below give each tier its own middle.

### Three directions
1. **Five Temperaments.** Each device is a whole character. It owns the heart, the recessed core (the one window into the body we already have), the crown or stack, a skin treatment on the lobes, a rhythm, a trace left on the ground, and one rare event. The body's massing stays as it is, so the five read as one machine refitted, not five units. References:
   - Blast furnace tapping and slag pots on trunnions, which are tipped to pour (https://patents.google.com/patent/US463515A; https://en.wikipedia.org/wiki/Blast_furnace): take the pour, the crust and the drip.
   - The RBMK's upper biological shield, "Elena", 2000 blocks capping the fuel channels (https://en.wikipedia.org/wiki/Chernobyl_Nuclear_Power_Plant_sarcophagus): take a grid of caps on a reactor's top.
   - The MAST spherical tokamak plasma (https://commons.wikimedia.org/wiki/File:MAST_plasma_image.jpg; copy in out/art-refs/accumulator-devices/refs/mast.jpg): take a glowing bulb round a dark column, with bright X-point legs at top and bottom.
   - TRACE coronal loops (https://commons.wikimedia.org/wiki/File:Traceimage.jpg; refs/loops.jpg): take arches of plasma with a brighter foot.
   - Contact binaries (https://en.wikipedia.org/wiki/Contact_binary) and eclipsing binaries (https://en.wikipedia.org/wiki/Algol): take the stream between two stars and the double blink.
   - Luminet's 1979 black hole (https://en.wikipedia.org/wiki/Black_hole): take the lopsided disk and the lensed arc.
2. **The Industrial Palace.** The front lobe is drawn cut open in section, the game's own cross-section conceit turned on the machine, with each device's works lit inside: furnace conveyors, rod grids, coil stacks, cell racks, everything leaning toward the hole. References:
   - Fritz Kahn, *Der Mensch als Industriepalast*, 1926 (https://en.wikipedia.org/wiki/Fritz_Kahn): a body as a factory seen in section.
   - Stephen Biesty's cross-sections (https://en.wikipedia.org/wiki/Stephen_Biesty).

   What it changes: rich close up, but it spends the lobes' quiet dark mass (the rest area of habit 4) and turns a menacing tower into a dollhouse. At 8 m a pixel a cutaway is speckle.
3. **The Heart Eats the Body** (the strange one). Each tier the device visibly consumes its carrier:
   - furnace: sooted outside;
   - fission: plates sagging like the sapper's hull frozen at a tenth of its meltdown;
   - fusion: plates held apart by fields, with pink gaps;
   - antimatter: lobes with bites annihilated out of them, violet at the edges;
   - black hole: the lobes' lower halves stretched down into the hole as tidal streamers, and the light round it darkening.

   References: the Elephant's Foot of Chernobyl (https://en.wikipedia.org/wiki/Elephant%27s_Foot_(Chernobyl)) and spaghettification (https://en.wikipedia.org/wiki/Spaghettification).

   Unforgettable at tier 4, but an upgrade that looks like damage punishes the player for progress.

### Recommendation
**Direction 1, with two things taken from 3, only at the top tiers:** at tier 4 the tidal stretch of the lobes' lowest band and a light that darkens, and at tier 3 a few annihilated bites in the plate lips.
- Direction 1 answers every line of his request (17 Dec): "grimy, dripping flaming mess", "cues from the sapper", "slick and toroidal ... arches ... contained by tiny drones", "a pair of mini-stars ... blasting part of the ground ... zapping cutters", "a naked black hole ... magnetic containment ... pull ... hapless cutters and smoke".
- It keeps the vertical body he approved.
- It gives each tier a far read of its own.

**For the legs, the column-and-bastion legs in legs-mock.png:**
- They need the feet brought in from about ±120 m to ±72 m (outer) and ±36 m (inner).
- That is the sim's stance (`splay`, `length` in data/economy.toml [accumulator]), so it is the author's call. Without it no drawing fixes the spider: no leg of sane width spans 100 m sideways and looks heavy.

### Style choices

**Shared by every device.**
1. Each device owns six things, and each must differ on a picture at 2 m a pixel: the heart, the core's contents, the crown or stack, the lobes' skin, the ground trace, and one rare event.
2. Each device has one palette, and no two share one.
   - Furnace: FIRE + SOOT.
   - Fission: a new palette, CRIT: [0.92,1,0.8], [0.6,1,0.26] (SAP_GREEN), [0.4,0.78,0.18], [0.25,0.5,0.14], [0.16,0.3,0.12], [0.22,0.26,0.2].
   - Fusion: a new palette, HALO (hydrogen's pink; Tokamak Energy: "hydrogen-based plasmas typically produce a light shade of pink"): [1,1,1], [1,0.88,0.95], [1,0.66,0.86], [0.92,0.42,0.72], [0.64,0.24,0.54], [0.36,0.18,0.34].
   - Antimatter: PLASMA, named for it.
   - Black hole: FIRE for the disk, ION for the containment.

   ION leaves fission; tier 1 is green now. New palettes are named in look.rs; the art critic signs them off.
3. **From orbit (8 m a pixel)**, each device has a shape of light, not only a colour:
   - furnace: an orange dot with an orange thread of drips under it to the ground, and a black plume;
   - fission: a green dot inside a green haze 3-4 px across, and a white plume;
   - fusion: a pink bar wider than tall (the torus), with arches over it and no smoke;
   - antimatter: two white points blinking in a double rhythm, with flecks round them;
   - black hole: a dark spot with a crescent on one side, the area round it darker than the sky's haze, and smoke streaks bending into it.
4. The spectacle parts are `spectacle_acc_drips`, `_arches`, `_annihilation`, `_swallow`. They scale size, brightness and how often, never whether something is drawn in blocks.

**0, the furnace: a grimy, dripping, flaming mess.** The obvious version is a glowing box with black smoke. The bold one is a ladle.
5. **The heart: a slag ladle on trunnions.**
   - Shape: 36 m wide at its lip, tapering to 24 m at its foot, 30 m tall, hung from two bone trunnion arms (4 m wide) off the cradle.
   - Bars: 5 vertical Dark bars on its face, 3 m wide.
   - The melt: its top is open, a molten surface in FIRE 1-2 with a 2-block crust of FIRE 5 and SOOT islands.
   - Slosh: on the swing, the melt's level stays level, so it steps 1-3 blocks higher on the low side.
   - Its outside: crusted SOOT with dried drips, 1-block-wide runs of FIRE 5 hanging 2-6 m below the lip.
6. **Drips.**
   - One drip every 1.5-4 s (random) leaves the ladle's lowest point: a 1-2 block blob of FIRE 2.
   - It falls under the body's gravity (at 9.8 m/s² a 38 m fall takes 2.8 s) and stretches to 3 blocks as it falls.
   - It lands as a splat 3-5 blocks wide on the ground's surface. The splat cools FIRE 2, then 4, then 5, then SOOT over 30 s, and then stays as a dark crust for 120 s: a trail of slag behind it.
   - Each footfall shakes loose 5-12 drops at once.
7. **The rare event: the pour,** every 180-300 s, standing or walking.
   - The ladle tips 25° on its trunnions over 2 s, leaving the pendulum.
   - It pours a stream 4 m wide of FIRE 1-3 to the ground for 4-6 s.
   - The stream builds a pool 14-20 m wide and 1-2 m thick on the surface, which steams SOOT and crusts from its edge inward over 40 s.
   - The ladle rights over 3 s, and the melt drops to half before refilling over 20 s.
8. **The core: a choked flue.** Lumps of 2-3 blocks fall down the core, from the maw to the mouth, about 6 m/s. They are grey at the top, turning FIRE 4, then 3, as they pass the lower half. The mouth is a grate: 3 Dark bars with flame tongues of 2-6 blocks licking up between them at random, each lasting 0.3-0.8 s.
9. **The skin: grime.**
   - Under each plate band's lit lip, 2-5 soot streaks of 1-2 blocks by 4-10 m hang (seeded).
   - The lowest two bands' seams on each lobe glow FIRE 4-5 in 3-6 m runs that flicker (each run changes step every 0.2-0.6 s).
10. **Stacks.**
    - 2-3 chimneys, unequal (30-44 m), each leaning by stepping 1 block sideways every 6-9 m, in different directions.
    - Each has a 2-block lit FIRE ring 3 m below its mouth.
    - Thick SOOT with embers.
    - On each cough (the current beat, 6.5 s), the tallest spits a flame tongue of 6-10 m for 0.4 s.

**1, fission: the sapper's core, chained.** The obvious version is a cooling tower and a green glow. The bold one is the sapper grown to 36 m and kept a breath short of meltdown.
11. **The heart: a cracked cocoon.**
    - Shape: an ovoid of dark, heavy plates (Armour two steps darker than the lobes), 30 × 36 m.
    - Cracks: 5-7 crack lines, 1-2 blocks wide, in CRIT 1-2, branching like the sapper's.
    - The eye: a vertical aperture on its face, 4 m wide closed and 12 m open, showing a CRIT 0 core.
    - Specks: 40-80 green specks (1 block, CRIT 1-3) mill within 4-10 m of it, never orbiting in a ring.
    - Sparks: 1-3 leak from the cracks a second and fall 10-20 m.
12. **Twitch.** Every 0.8-3 s (random), the heart jerks 1 block sideways for 0.1-0.2 s. The eyes on the front lobe flick to a new spot at the same moments (the sapper's eye, units.rs `sapper`).
13. **The core: control rods.**
    - 5 bone rods, each 2 m wide, run from above the maw down the core and through the collar's slot into the heart.
    - Their tops stand out of the maw into the V of sky, by 4-14 m (staggered).
    - They rise and fall on an 8 s breath: rods up means the aperture is wide and the heart bright.
    - Each rod's top is a 3 × 3 cap (bone, a CRIT 2 seam).
14. **Rare event 1: the caps rattle,** every 60-120 s. For 2-3 s the caps hop 1-2 blocks in random order, 6-10 hops a second across the five, after the RBMK shield. The green haze doubles.
15. **Rare event 2: the excursion,** every 240-360 s.
    - Over 4 s, the heart heats from its core outward like an armed sapper: the plates go FIRE 5, then 4, then 3 from the cracks out. It shakes 2 blocks, and the aperture opens fully to CRIT 0.
    - Then the rods slam down in order, 0.12 s apart.
    - STEAM jets 8-14 m long blow sideways out of every lobe seam for 1.5 s.
    - The heart falls to FIRE 5 and greys out, then recovers to green over 10 s.
16. **Fallout.** Specks that leave the haze settle to the ground below and glint (1 block, CRIT 2), fading over 20 s: a faint green trail.
17. **The skin.** 1-block CRIT 2 glints in the lobes' seams, about 1 per 10 m of seam, twinkling at random. Stacks: the waisted cooling tower, its lip lit CRIT 3 from inside, with a STEAM plume.

**2, fusion: slick, toroidal, herded.** The obvious version is a purple donut. The bold one is a polished ring with live arches tethered by drones.
18. **The heart: a torus seen a little from below.**
    - Shape: an ellipse 40 × 16 m, its hole 16 × 5 m, so we see its underside.
    - The shell: polished. Bone/Light plates only 2-3 seams in all, and a 2-block specular stripe one step brighter along its upper rim.
    - The plasma: in HALO, it shows in a 2-3 block slot round its waist.
    - Motion: a bright knot (HALO 0, 3 blocks) circulates every 9 s, moving left along the front and right (one step dimmer) along the back.
    - Its rhythm is a steady hum, not a pulse: brightness varies ±1 step only.
19. **Arches.**
    - 4-6 arches spring from the torus's upper rim, each 8-20 m tall and 2 blocks thick. Each is a stepped half-loop of HALO 1-3, brightest at its feet (coronal loops).
    - A drone holds the top of each arch: 2 × 2 blocks of machine palette with a 1-block lamp in the swarm's colour, bobbing 0.5 m.
    - When a drone drifts (±2 m every 3-6 s), its arch follows.
20. **Rare event: the arch escapes,** every 120-180 s.
    - A drone falters: its lamp flickers for 0.5 s.
    - Its arch whips out to 30 m in 0.3 s and throws a HALO light flash on the ground.
    - Two neighbouring drones dart over (0.6 s) and haul it back into place over 1.2 s.
    - On each footfall, every arch wobbles ±2 m and settles over 2 s.
21. **The core: a magnetic bottle.**
    - Coil rings every 8 m down the core: bone ellipses 14 × 3 m.
    - A HALO pinch thread, 2 blocks wide, runs down the middle into the heart.
    - Every 4-7 s a bead (a sausage instability) swells to 5 blocks and runs down it at 20 m/s.
22. **The skin: slick.**
    - Plate bands 14-18 m apart, not 7-12; their lips lit HALO 3.
    - Running lights climb the lips at 10 m/s.
    - No grime anywhere.
23. **Stacks:** replaced by a single HALO arch spanning the V of sky, from the rear lobe's shoulder to the front lobe's crown. It is 2 blocks thick, the sky open under it, and held at its apex by 2 drones. No smoke at all.

**3, antimatter: a binary of mini-stars.** The obvious version is a sparkling ball. The bold one is an eclipsing contact binary that leaks.
24. **The heart: a binary star in an open cage.**
    - The cage: three bone hoops, 2 blocks wide and 30-36 m across, each turning (drawn as an ellipse whose minor axis cycles over 7, 11 and 13 s).
    - Star A: 7 m across, PLASMA 0-1.
    - Star B: 10 m across, PLASMA 1-2.
    - They are 16 m apart, orbiting every 5 s. We see the orbit edge on, so they slide past each other: whichever is behind is hidden where they overlap.
    - The light dips to 55% when A is behind and to 80% when B is: the double blink.
    - A stream 2-3 blocks wide, PLASMA 2, runs from B to A, trailing in the orbit's sense.
25. **Ambient annihilations.** 1-3 a second, at random points 10-60 m from the heart (also on the legs and the ground below). Each is a 1-block white point that grows to a PLASMA 2 ring 3-5 blocks across and fades within 0.4 s, fast in and slow out. It casts light only on the nearest blocks.
26. **Rare event 1: the ground strike,** every 60-120 s while walking, every 200-300 s standing.
    - The warning, 0.8 s: the stream thickens to 4 blocks, the nearer star swells 1 block, and a violet mote falls from the heart to a ground point within ±25 m of its plumb line.
    - The hit: a white flash of 2 blocks becomes a PLASMA sphere 6-10 m across in 0.15 s. It is a real blast through the shared terrain system: a crater 6 m across and 2.5 m deep at spectacle 0.35, ejecta, a DUST cloud.
    - The aftermath: violet sparkles in the crater for 3 s, and the scar stays.
27. **Rare event 2: the zap.**
    - Only cutters within 24 m of either star; at most one per 90 s, tuned so it happens about every 3-5 min in normal play.
    - A 1-block stepped arc runs from the nearer star to the cutter for 0.1 s. The cutter goes white for 2 frames and becomes a PLASMA ring 3 blocks across that grows to 5 and fades over 0.4 s, with 4-6 sparks.
    - The cutter is removed from its flock.
28. **The core: a trap column.** A ladder of 4 × 4 bone cages up the core, each holding a 1-block PLASMA point. They rise 3 m/s to the maw and on to the pods: cells being packed.
29. **The skin and the horns.**
    - The plate lips are lit PLASMA 3, and 2-4 lips per lobe have a "bite" 2-4 blocks deep, its edge PLASMA 2.
    - The horn stacks carry an arc between their tips: 1 block, stepped, PLASMA 1, lasting 0.2 s, every 2-5 s.

**4, the black hole: naked, held, hungry.** The obvious version is a black disk with a ring. The bold one is a tiny hole whose effect is huge.
30. **The hole.**
    - A black disk 12 m across, with a 1-block photon ring in FIRE 0.
    - The Luminet disk: 34 m across. Its approaching side is FIRE 0-1, its receding side FIRE 4-5, with the lensed arc of the far side over the top.
    - The disk's brightness follows what it eats; idle, it dims to FIRE 4.
    - No vessel.
31. **Containment.**
    - Four bone emitter claws, 10 m long, at the cradle's corners, pointing in.
    - From each claw, ION field arcs of 1-2 blocks run claw to claw round the hole, as stepped quarter-loops.
    - A pulse runs round the four every 1.5 s.
    - On footfall the fields flicker for 0.3 s and the hole slips 1-2 blocks off centre, then recentres: the scariest beat.
32. **The pull.**
    - The fluid smoke within 80 m has a sink at the hole and streams into it in spirals.
    - Over loose ground within 30 m below, dust and loose debris rise in a twisting column into it, the matter removed and banked as charge (mass conserved; the accuracy critic judges the books).
    - Cutters within 32 m are swallowed, at most one per 60 s (about every 2-4 min). In 3 s, the cutter:
      - is drawn out radially into a 4-cell streak;
      - has its lamp go from the swarm's colour to dull red;
      - winds in 1.5 turns;
      - ends in a flash on the disk's bright side.
33. **Eaten becomes light.** Every swallow sends a pulse up the stalk, through the collar's slot and up the core: a fall of light running upward, the inverse of feeding, ending at the pods.
34. **Rare event: the meal,** when it stands over a crater, a debris pile or a fresh blast; at most every 180 s.
    - The stalk lowers the hole by 10 m over 2 s.
    - The column thickens to 12 m and runs for 5 s, and the disk goes to FIRE 0.
    - Twin jets, ION 0-1 and 3 blocks thick, fire sideways 60 m each way for 1.5 s.
    - Then it settles.
35. **Light that darkens** (from Direction 3). A negative emitter at the hole darkens solid blocks within 60 m by one light band; the cutters' lamps dim as they near it. The light pass may need to accept negative light; if it can't, this choice waits.
36. **Lensing** (optional, it needs a render pass). Within 40 m of the hole, the frame's blocks are resampled from positions pushed outward by 14²/r m, rounded to whole blocks, and black inside 6 m. It remaps whole blocks, so the grid holds, but whether that keeps rule 1 is for the art critic.
37. **The tidal skin and the crown.** The lowest plate band of each lobe has its lower edge stepped into 4-6 down-pointing teeth of 2-4 blocks, toward the hole. The crown is dark (as built), its spikes tipped ION.

**The legs** (legs-mock.png, left standing, right with the rear foot lifted). In metres, x from the middle, y above the ground.
38. **Stance:** outer feet rest at ±72, inner at ±36. The whole envelope is then about 162 × 252 m: taller than wide.
39. **Outer legs: a thigh like a buttress, a shin like a column.**
    - Hip at (±24, 104) on the collar's ring.
    - Thigh: 47 m, rising up and out at about 40° to a knee at about (±58, 135), bowed upward 0.08. 15 m wide at the hip, 12 m at the knee.
    - Shin: 128 m from knee to ankle, within 10° of vertical at rest. An hourglass: 11 m under the knee, a waist of 7.5 m at 0.5, a greave 13 m wide at the ankle.
    - No separate pier.
40. **Inner legs: brackets round the heart.**
    - Hip at (±12, 98).
    - Thigh: 40 m, down and out to a knee at about (±50, 75), beside the heart, never in front of it.
    - Shin: 70 m, falling slightly inward to the foot.
    - Widths 0.85 of the outer legs'.
41. **Knees.** Every knee bends outward, away from the middle, on its own side for every leg in every frame (fix the side per leg; today it is chosen by the line to "up", energy_art.rs:909).
    - The legs never straighten: reach is at most 0.92 of thigh plus shin, so a knee keeps at least 20° of bend.
    - Where the sim's foot would ask more, the body leans toward it instead.
42. **Knee bastions.** Each knee carries an angular bone bastion 14-18 m long, pointing up and out, wider than the leg (the strongest thing in the silhouette after the lobes).
43. **Plates.** Sheath plates 14-18 m long, each overlapping the next with a 1-block Light lip on its upper edge; no seams across the full width more often than every 14 m.
44. **Plinths.** 18 m wide, 5 m tall, faceted, with three 3-block bone toes that bite into the ground. On a plant, 6-12 blocks of DUST roll out from each side.
45. **Values.** Legs one step darker than the lobes, far legs two. All four stay behind the hull (as now).
46. **The stride (20 s):**
    - 0-3 s, weight shift: the body slides 2 m toward the three planted feet, and the lifting leg's knee bastion rises 2 m first.
    - 3-6 s, heel-off: the plinth lifts with a DUST puff of 2-4 blocks, the foot trailing behind the knee.
    - 6-15 s, swing: the knee leads and the foot follows, highest (12 m) at about 10 s.
    - 15-19.2 s: the foot reaches over its spot and hangs 4 m above it for 0.8 s.
    - 19.2-19.65 s, the stamp: down 4 m. The body drops 4.5 m and rebounds (as built), and dust rolls from the plinth.
    - Recovery over 2.5 s.
47. **Parity.** The viewer's walk and the game's walk are the same pose function on the same numbers; a picture from each at the same time must match block for block.

### Ideas for the cinematic critic
- **The refit as a transplant:** the old heart is lowered 20 m on its stalk and goes dark. The core empties top to bottom, and the new device's core contents fill it bottom up. The new heart lights last, with its signature beat first (the furnace's first drip, fission's aperture opening, the arches lifting one drone at a time, the binary's first eclipse, the hole's first swallow of the old heart's smoke).
- **Furnace:** the pour seen as the machine walks on, leaving the pool behind to crust; the slag trail as a history of where it has been.
- **Fission:** the excursion's 4 s heat, then the rods slamming in sequence (12 clanks in 1.4 s) and every seam venting at once.
- **Fusion:** the escape, a whip of pink light on the ground and two drones hauling it back, the rescue as the beat.
- **Antimatter:** the 0.8 s warning, mote falling, then the crater. Let the player learn the warning.
- **Black hole:** on footfall, the hole slipping off centre while the fields flicker. One frame of "it got loose", then it is caught. A cutter's 3 s spiral is a tiny tragedy at 0.5 m a pixel; frame it.
- **Legs:** the knee bastions rise before each lift (anticipation), and the stamp's dust spreads both ways from the plinth.

### Confidence
Medium:
- **High** on the diagnosis. It is measured on the five pictures and the walk sheet: stance 254 m, silhouettes and median values identical across tiers, two colour collisions at 8 m a pixel, a leg at full reach in frame 3.
- **Medium** on the leg proportions. They are tested in a block mock over the real body, not in the game's code. The mock's knee bastions are thinner than choice 42 asks.
- **Lower** on the per-device numbers (frequencies, sizes), which are first guesses for films to settle.
- Choices 35 and 36 depend on the light pass and a render pass that I haven't checked.
- The stance needs the sim's numbers changed.
