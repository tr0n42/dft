## Art director: the Accumulator's parts engine, answers after round 2

I looked at five-at-118s.png and far5.png. The bigger lobes help: the bi-lobe outline and the V read in the game at 0.65 m a pixel. Two problems remain:
- **Far out, the circuit is a lit "U".** At 4 m a pixel the circuit draws a lit U round the cell, which is the goalpost again.
- **The token goes nowhere.** It climbs the rail and stops beside the antenna, about 60 m from the window it sets off, with nothing to receive it.

Both have one fix, which I'm making a standing rule for this unit. **R3, the maw is the receiver on every device:**
- The rail ends at the maw, at the foot of the V.
- The core is the path the delivery takes down.
- The window is where the payoff shows.
- Far out, the window and a lit spine up the core carry the machine, so the circuit's trunks can go quiet.

### Answers to the critics

**Cinematic 1, what receives the token.** The rail climbs the front lobe's outer flank, crosses its shoulder below the crown, and comes down the cleft-side edge to a receiver at the maw. Each receiver is at most 12 × 10 m and stands at most 6 m proud of the lobe (R2). It fills only the foot of the V (R1). At the receiver the token is used up. Its empty carrier carries on behind the front lobe (a flange where it goes in) and comes out at the rail's foot as the next token. The track is one loop, and nothing rewinds. Each device:
- **Furnace: a bell-and-cup charging top**, as real blast furnaces had. The skip tips into the cup, and its coal flares to FIRE 4 on the tip, so the token is brightest at its own moment. The bell drops 2 blocks. The lumps fall down the core at 6 m/s, and the firebox flares where they land.
- **Fission: the carousel, moved to the maw.** It takes the cask and turns one chamber. A rod lowers down the core in two steps (hoist, pause, lower), and the aperture opens.
- **Fusion: an injector breech.** It clamps the canister, frost falls from it, and a HALO 1 bead fires down the pinch thread at 20 m/s into the torus. The iris flares.
- **Antimatter: a catching trap.** The bottle docks and opens, and its mote drops cage by cage down the trap column (0.2 s index, then hold). The stars flash.
- **Black hole: the sling's breech.** The core becomes the barrel: 6-8 ring coils down the core. The sling and the catcher are on every black-hole seed.
  - The slug is 4 × 4 blocks of the ground's own colours.
  - It fires down through the collar slot. The falling half stretches from 1 to 6 blocks in dull red. The other half is a FIRE 1 streak with a 6-block trail running up the catcher line.

**Cinematic 2 / Art 1, the far view (3 m a pixel and out).**
- The header and both trunks fold to the hull: no lit glass. The glass is drawn at the hull's grey, one step lighter where it would be lit.
- What stays lit: the window, plus a 1 px spine of the medium up the core from the window to the maw at the medium's step 3. The spine is dimmer than the window, which keeps steps 1-2. That is the lit recess of the atmosphere processor (16 Dec): a lantern with a wick, not a U.
- Each device adds its one signature shape:
  - furnace: the fire at the stack mouths, and the stripe of the stove that is on blast;
  - fission: the tower's plume;
  - fusion: the beamline, an arch with open sky under it;
  - antimatter: the horseshoe's lit magnet blocks;
  - black hole: no spine. A dark core over the crescent of the disk, the one device that darkens toward its centre.
- **Near steps (2 m a pixel and closer), trunk glass:** furnace FIRE 3, fission CRIT 2, fusion HALO 2, antimatter PLASMA 2. The black hole's infall shows the ground's colours on ION 4 glass. Its out-line is FIRE 3 glass carrying FIRE 1 streaks, not ION: field is ION, energy is FIRE.

**Art 2, the beamline.** No rings. One continuous HALO 2 body, 2 blocks thick, with HALO 1 beads running along it (the 9 Dec beam ruling). Bone saddle clamps hold it from above only:
- 3 blocks long and 2 high, every 8-10 m, in alternating sizes;
- never wrapped round the beam;
- the drones grip two of the clamps.

The sky under the arch stays sky, with no dark fill. At 2 m a pixel: a pink line about 1 px thick with pale knots on top.

**Art 3, the horseshoe.** Drop the mast and spire on antimatter seeds. The horseshoe becomes the crown:
- a 240° arc of 4 × 4 magnet blocks on a bone yoke, rising from the cap's rear step;
- lying on its side with its open mouth toward the V;
- motes leave the mouth and fall toward the maw, so it reads as feeding the receiver.

Nothing passes through it. The same rule for the crown globes on fission and the black hole: they sit on a bracket beside the mast, never threaded on it.

**Art 4 / Cinematic 3, going dark (banking down).** It takes 3 s, and it is priming in reverse.
- **The sight glass** goes dark in order of circuit distance from the heart, farthest first. Each window steps down two steps of its medium, then to dark, each step held at least 0.15 s.
- **The firebox:**
  - the flame's top edge sinks from about 40% of the window to the grate over 3 s while the glow steps FIRE 2, 3, 4, 5;
  - then the bed crusts to SOOT from the edges in;
  - 8-15 single-block embers in FIRE 4 stay in the grate for 20-40 s, each stepping to FIRE 5, then to SOOT, one at a time.
- **The peeps:** FIRE 2, 4, 5 over 4 s.
- **The on-blast stove's window** holds longest, because the brick stores heat: FIRE 4 to 5 over 30 s.
- **The stacks:** one last soot cough at 2.5 s.
- **Relighting:** the reverse, over 2 s, with one stall.
- **No flicker:** the drawn state needs at least 10 s on or off before it changes, so a hopper that runs dry and refills doesn't flicker. This is how it is drawn only; the sim's `burning` is unchanged.

**Art 5, the stoves.** No wider cap: B stays at 16 m. Draw one stove in front, 12-14 m wide, with the domes of one or two more standing behind the rear lobe. Only their domes show above the shoulder line, 6-10 m, at staggered heights: the row of domes in the Carrie Furnace photo, as a skyline. The stove takes the hull's grain and three-value shading (lit top, darker body, shadowed foot), so it stops being the darkest rectangle.

### The two challenges

**Art, the parts into the voxel model:** yes, now, before round 3, split two ways:
- **Voxels:** the static parts go into `acc_vox_geo` as voxels. That covers stoves, capsules, vessels, receivers, rails, conduit bodies, clamps, horseshoe and yoke. They take the hull's grain, finish and light, and turn with it up to 45°.
- **Overlay:** what changes every frame stays in the raster overlay: the media in the glass, tokens, beads, flames and window contents. It is anchored to ports that the voxel model exports, as `geo.stacks` does now.

That split is the engine's shape for every other unit: parts are voxels with ports, and media are drawn on the ports. All of findings 2 and 7 and the flat token come from the overlay. Hard-coded colours go too: the fuel and the bottle's body take the body's palette.

**Cinematic, the relay:** adopt it. The rail runs past 2-4 parts that already act on the stamp: F, a valve or governor in G, and the crown part D. Stage k is the token arriving at part k, which then acts visibly: the wheel turns, the governor's balls lift, the carousel or horseshoe indexes, the stoves swap. The last stage is the receiver at the maw (R3). From there the cascade runs within 1.5-3 s: maw, core, heart, window, then `acc_wave` through the glass by circuit distance, then the ladder, then the pods and stacks.
- **Seed variety:** the chain is 4-6 stages, and the rail's route and the parts it passes come from the seed. The receivers stay fixed per device, as its identity.
- **Each token keeps its medium's step:** furnace a jolt that spills a lump, fission a hoist and pause, fusion a zip, antimatter an index and hold, black hole a creep that speeds up.
- **The levers:** take `acc_wave`, `acc_vent` and `acc_recoil`. The payoff's flares are fast in and slow out: in over 0.15 s, out over at least 1.5 s.

### Confidence
- **Medium-high** on R3, the far view and the bank-down. They rest on far5.png, off.png and rules already standing.
- **Medium** on the receivers' sizes inside R1. The V's open share must be measured on a sheet with the parts on.
- **Medium** on the stoves behind the lobe. It needs the voxel build to judge the domes over the shoulder.
