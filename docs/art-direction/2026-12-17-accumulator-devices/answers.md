## Art director: the Accumulator's devices and legs (answers after the build)

**The obvious version:** I named it in direction.md: one machine with a tinted heart. The build is past that now. Five different machines read at 1 m a pixel. Two default looks came back in the details, though:
- **Hardware drawn as an instrument diagram.** The black hole is ringed by a full 1-block ION circle crossed by four diagonal claws and the stalk line: a gunsight (blackhole-close-t13, x 768-940). The antimatter cage is three thin outline ellipses: an atom symbol (antimatter-close-t13, x 760-945).
- **Held things floating.** The fission cocoon and the antimatter cage hang about 2 m clear of the cradle with nothing joining them. My viewer render shows the same gap (out/critic-tmp/director-devices/answers/inner_zoom.png, above the cocoon).

**Defaults spotted (new, added to habits.md):**
17. **The reticle.** Thin full circles with radial strokes round a focal point read as a symbol, not a machine: blackhole-close-t13 and game-blackhole-150s (x 590-670). Instead, the holder grips from one side, and the field shows only in pieces, where it is working.
18. **Floating hardware.** A part separated from its carrier by open air: fission-close-t13 (y 905-914) and the antimatter cage. Instead, every machine part touches the body. Only the energy itself floats (the hole, the stars, the plasma), and something visibly reaches for it.

**Readability at game size:** these answers do not change the far reads in direction.md, choice 3, with one exception. Raising the inner knees (below) takes away the X across the body's middle. In the viewer at 0.5 m a pixel (cmp_legs.png, bottom row against top), the machine becomes a tower on four columns: two outer columns slanting out and two inner ones standing straight and framing the heart. The heart's negative space is a clean rectangle of sky, about 50 × 70 m, instead of a diamond.

### Three directions
These are unchanged: the Five Temperaments were built. The answers below refine them.

### Recommendation
Keep the Five Temperaments. Take the art critic's challenge ("whatever holds the heart grows out of the body") and the cinematic critic's ("the footfall is the drum"). Both make the machine read as one thing: one body with one heartbeat. I revise choices 13, 24, 31, 34 and 40 and add choices 48 to 55.

### Style choices (revised and new only)
13r. **Fission: the rods carry the cocoon.** The five bone rods (2 m wide) run down without a break and enter the cocoon's top 4 m. Each passes through a 3-block bone grommet at its entry, Armour one step lighter. Two 2-block bone chains also run from the cradle's corners to the cocoon's shoulders, links of 2 × 3 blocks, sagging 2 m. On the 8 s breath the rods slide in and out at the grommets, and the cocoon stays hung on them. On the twitch, the chains jerk with the cocoon. Check: no row of blocks between the cradle and the cocoon is empty.

24r. **Antimatter: a gimbal, not an atom.**
- The three hoops become bone ribs, 2 blocks thick everywhere, sampled by arc length (at most half a block per step) and thickened across the curve.
- Every hoop passes through one bone hub, a 6 × 4 m block under the cradle, welded to it. The hoops turn about that vertical axle (a gyroscope gimbal). Where a hoop passes in front of the stars it is drawn over them. Where it passes behind, it is hidden. That gives depth and breaks the symbol.
- At the bottom, the three hoops cross through a second, smaller hub (4 × 3 m). From it a 1-block PLASMA 3 drip of motes falls about every 2 s: the trap leaking.
- Star A: a PLASMA 1 core and a PLASMA 2 rim. Star B: a PLASMA 2 core and a PLASMA 3 rim. Each edge is dithered block by block. PLASMA 0 (white) appears only at the hottest instants: the 0.8 s strike warning, and a 1-block point on A for 0.2 s as A comes fully out of eclipse. This settles the art critic's finding 7 for the rule.

31r. **The black hole: a talon grip, a cusp field.**
- The ring goes. The stalk ends at the cradle and does not continue into the hole.
- Four bone talons spring from the cradle and curve down round the hole like a bird's foot round a ball. Each is 16 m long, 4 blocks wide at its root, tapering to 1, and bent in two steps.
- The talons are not mirrored. The front pair reaches past the hole's equator, the left one 4 m lower than the right. The rear pair is a step darker and stops above the equator.
- The field shows in only two places:
  - each talon tip, a 2 × 2 ION 1 block;
  - three cusp arcs, one between each pair of neighbouring tips across the bottom and sides, where the hole would fall out. Each arc is 2 blocks thick and bows inward toward the hole. A magnet's cusp field bends that way, so the arcs read as pressure, not as a circle.
- The 1.5 s pulse is a 4-block ION 0 bright run travelling tip to tip along the arcs. The rest of each arc is ION 3 with gaps of 2-4 blocks where the arc crosses the disk, so the disk reads through.
- Check: no closed curve anywhere round the hole, and no straight line through it.

34r. **The meal runs on what it eats.** A meal starts only when the eaten mass in the last 2 s is over a threshold (a crater, a debris pile, a swallowed cutter), and never within 180 s of the last meal. It is a state with its own clock, never `t % 30`:
- The lowering eases over 2 s from the meal's start.
- It holds while the eating rate stays over the threshold, with at least 3 s held.
- It rises over 3 s after the meal ends.
- The jets fire once per meal, 2 s after it starts, for 1.5 s.

40r. **Inner legs: columns, knees above the hips.** This replaces choice 40. Benjamin, 17 Dec: "knees dropping below the hips ... weak and spidery".
- The thigh is 24 m and the shin 104 m (`thigh_in = 24, shin_in = 104`, viewer --set). The knee sits at about (±35, 104), 6 m above the hip, and the shin drops nearly vertically to the foot at ±36.
- The inner bastion shrinks to 10 m, pointing out. It must not overlap the outer thigh's bastion.
- Rendered: out/critic-tmp/director-devices/answers/cmp_legs.png (top: the build; bottom: this) and inner/accumulator-walk.png.
- The outer legs stay as they are, knees above the hips. They read as a harvestman only because they are thin (finding 9). Build them to the widths in choice 39 (11 / 7.5 / 13 m).

48. **Footfall is the drum.** Each device's big moment lands on a stamp, the moment the foot touches down.
- Antimatter strike: the 0.8 s warning is the foot's hang, and the hit is the stamp. The simulation picks the first stamp after its timer runs out and decides the strike at the start of the hang. Standing still, the strike keeps its own clock, with the same 0.8 s warning.
- Fission: the excursion's 4 s heat starts 4 s before a stamp, and the first rod slams on the stamp.
- Furnace: the ladle starts to tip on a stamp. Its slosh is 3 blocks that frame.
- Fusion: the escaping arch whips on a stamp.
- Black hole: the slip happens on a stamp, as it does now. Its direction comes from a hash of the footfall's number, held for the whole 0.6 s (this fixes the jitter, cinematic finding 5).
- The rarity numbers stay as they are.

49. **The antimatter strike, built as direction.md choice 26 asked.**
- The flash is a filled PLASMA sphere 6-10 m across: PLASMA 0 for 2 frames, then rings of 1-2-3 from the centre out, dithered. It grows over 0.15 s and fades over 0.6 s, fast in and slow out.
- The crater and ejecta come from the simulation's real blast, through live.rs.
- The violet sparkles go on the real crater floor (choice 50).

50. **Ground marks follow the real ground** (art question 4). For each column, find the top solid cell from the terrain itself, not from `ground_r`.
- **Splats and fallout:** tint the ground's own top 1-2 cells, the way the 9 Dec spotter mark does. A splat 3-5 blocks wide tints 3-5 columns, each at its own surface. It cools from FIRE 2 through 4 and 5 to SOOT and then holds as crust, as in choice 6.
- **The pour pool:** a liquid finds its level. It fills the lowest columns under the pour first, up to one flat top, 1-2 blocks over the highest column it covers. It is drawn as FIRE blocks resting on each column's own surface. On a bump it parts round the bump. In a hollow it is deep. It crusts from the edge in. This is a cosmetic film, with no simulated matter added.
- **Crater sparkles:** on the crater's floor cells after the blast, read every frame as the ground settles.
- Scroll away and back, and every mark is still there (15 Dec, `Mem`).

51. **No hard on/off** (art question 3). A malfunction stutters; it never blinks to black.
- **Field flicker:** the cusp arcs step ION 1, 3, 5 and back, each step held at least 0.05 s, at about 6 Hz, on irregular intervals hashed from the footfall, for 0.3 s. Never fully off. Timed on game time, never on the frame.
- **Drone lamp falter:** the lamp dims from its colour to machine Dark and back, at 4 Hz for 0.5 s, eased.
- **Fission twitch:** a move, not a blink. The cocoon steps 1 block and holds at least 0.1 s each way. Keep it.
- **The binary's double blink:** an eclipse, eased by the overlap. Keep it.
- If Benjamin wants a true strobe for the field (blinking out to nothing), that breaks "Nothing pops, nothing blinks" (art-style.md §4). **[needs Benjamin]**

52. **The fusion arches** (art finding 1, cinematic finding 8).
- Sample every arch by arc length (at most 0.5 block per step), 2 blocks thick across the curve.
- Plasma arches rise. Each is an upward half-ellipse whose apex stands over the line between its feet by at least 0.4 of the span. Never a sag: a sag is a cable.
- Brightest at the feet (HALO 1), dimming to HALO 3 at the top, on a steady ±1 step hum.
- The V-of-sky arch: its apex is 10 m above the crowns, held there by the two drones.

53. **Palettes.**
- CRIT and HALO move into look.rs, at the values in choice 2. The art critic accepts them.
- The furnace uses look::SOOT. Grime darker than SOOT's floor is machine Dark, the body's own crust, not a new soot.
- No `mix`/`scale` colours: every block is a step of a named palette, with `d` hashed per block for the dither.
- The ladle's empty melt is FIRE 5 crust with SOOT islands, never near-black.

54. **The heart's light lands on blocks, not on sky.** The flat disc behind the ladle and the torus (art finding 10) is light drawn on empty space. A heart's light falls only on solid blocks (the legs, the lobes' undersides, the ground), out to 60 m, not 110. Sky stays sky. If the disc comes from the shared light pass, it is that pass's bug and needs fixing there, for every unit.

55. **The swallow you can see** (cinematic finding 4). This is a cosmetic stream; the mass books stay as they are.
- Each eaten cell sends about 20 one-block specks of the cell's own ground colour. They rise on a twisting column 6-12 m wide, winding 1 turn per 15 m of height, about 40 m/s near the top.
- Within 10 m of the hole they turn FIRE 3, then 1, and vanish into the disk's bright side.
- Test at 0.5 m a pixel: the ground lost must look about equal to the stream.

### Ideas for the cinematic critic
- **The drum (choice 48):** after three or four strides the player knows that the stamp is when something happens. At antimatter they flinch at every hanging foot. That anticipation costs nothing.
- **Spectacle lever:** take the cinematic critic's parts and numbers: `_annihilation`, `_swallow`, `_drips`, `_arches`, and a new `_stamp` (plinth dust 6-12 blocks at 0, 30 at 1, plus a smoke shove). The yield of 0.1 kt at 1 is the accuracy critic's call.
- **The talon grip:** on the slip, the front-left talon visibly flexes 1 block inward on the recovery, as if it caught the hole. That one block is the beat.

### Answers to the critics
**Art 1 / Cinematic 1, the containment:** a talon grip from above with three inward-bowed cusp arcs, field only at the tips and arcs (choice 31r). Not a full ring, not quarter-loops claw to claw all round. The art critic's "show the field only where it touches" is the spirit of it. The arcs stay because Benjamin asked for "magnetic containment fields", and the field needs some body.

**Art 2, welded or floating:** welded. The cocoon hangs on its rods and chains (13r). The antimatter hoops go through a hub on the cradle (24r). Only the energy floats: the hole and the stars. The black hole has no vessel, by Benjamin's "naked", but its talons reach round it, so the gap reads as gripped, not as forgotten.

**Art 3, blinking:** no hard on/off. Stepped stutters, never to black, at most about 6 Hz, on game time (51). A true strobe is **[needs Benjamin]**.

**Art 4, pool and splats:** both follow the real surface, column by column. Splats and fallout tint the ground's own cells. The pour is a level-seeking film of blocks resting on each column's surface (50).

**Cinematic 2, inner knees:** raise them. Thigh 24 m and shin 104 m put the knee 6 m above the hip, the shin a column. It is rendered in cmp_legs.png. Choice 40 was mine, and it went against his 17 Dec words. 40r replaces it.

**Other findings I side on:**
- Art 8: the art critic is right that my flicker asked for hard switches. Choice 51 replaces it.
- Cinematic 3 and 5 (the 30 s wall clock, the per-frame hash): fixed in 34r and 48.
- Cinematic 2: the strike was built as an outline. Choice 49 restates the filled sphere.
- legs-stride.png must be re-rendered from the current build before any judgement on the stride.

### Confidence
Medium-high. The inner-leg change is rendered in the real viewer on the real numbers (out/critic-tmp/director-devices/answers/). The talon grip, the gimbal and the level-seeking pool are not rendered. They need a build to judge, especially the talons at 2 m a pixel, where four 1-4 block talons may thin to nothing: if they do, widen their roots to 6 blocks.
