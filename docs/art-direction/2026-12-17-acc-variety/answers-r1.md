## Art director: the Accumulator's parts engine, answers after round 1

I looked at designs-0.5mpp.png and designs-2mpp.png (my crop of the first design per device is out/critic-tmp/director-acc-parts-r1/col0.png). The goalpost frame closes the V of sky into a doorway on every panel. The flank parts crowd the lobes' outline. So Benjamin's new words ("the bass shape and hole of the unit needs to remain more or less identifiable in the bilo construction") decide Art 1 below, and they add two rules:
- **R1:** at least 60% of the sky inside the V stays open on every seed. Nothing mounts on the recessed core except the device's own core contents.
- **R2:** apart from the one B outline part, no part stands more than 6 m outside a lobe's outline. The B part stays below the rear lobe's top. At 8 m a pixel, the black-filled silhouette must still be two lobes, a V and a cell.

### Answers to the critics

**Art 1, the goalpost.** Delete it. Most devices get no bridge. A device crosses the V only with its own part, once, and in the lower half of the V:
- **Furnace:** no bridge. The gas route runs hidden behind the rear lobe, with a flange where it goes in and where it comes out. It comes down the rear lobe's outer flank to the dust catcher. At 2 m a pixel the V is open, with stack smoke in it.
- **Fission:** no bridge. The V is open, with the tower's steam in it.
- **Fusion:** the beamline is its bridge, and it replaces the 1-block pink arch, which goes.
  - It is a rising arch, apex up (choice 52), from shoulder to shoulder.
  - Its apex is at least 6 m below the rear lobe's top.
  - It has 5-7 bone ring magnets of 5 × 5 blocks on a 3-block tube with a HALO 2 core, and the drones grip the two middle rings.
  - At 2 m a pixel: a pink line 1.5 px thick with 5 pale knots, inside a V that still reads as a V.
- **Antimatter:** no bridge. Its horseshoe sits on the crown, on a bone yoke (art finding 1).
- **Black hole:** on half the seeds, two 2-block sinew tethers cross low in the V and sag toward the hole, 4-6 m. At 2 m a pixel: a dark 1 px curve bowing down.
- Everywhere: no straight run across sky longer than 12 m.

**Art 2, fission's second hue.** The second hue is gold, the colour of yellowcake (the fuel itself), in a new small palette, YELLOWCAKE: [1,0.95,0.6], [0.95,0.82,0.3], [0.75,0.62,0.18], [0.5,0.4,0.14], [0.3,0.25,0.12]. It sits at a hue of about 48°, between FIRE 3 (about 25°) and CRIT 1 (about 88°). The art critic signs it off.
- It shows in four places: the fuel line, the carousel's chambers, the token's band, and the pressurizer's heater band.
- About 25% of fission's lit pixels.
- One rule for every device: where the swarm's lamp colour is within 40° of the device's primary hue, the electric sparks on that device (looms, ladder) are drawn in STEAM 0-1. The lamp colour then shows only on the eyes and pods. The lamp is the player's colour, so this has to be a rule, not a fix for green.

**Art 3, the bubble tracks.** Use open hooks, not spirals. Each track:
- runs straight in for 4-8 blocks;
- then curls through at most 270° as it tightens (radius 4 down to 1 block), the way a real electron loses energy;
- ends at least 2 blocks from its own path.

Half the events are pairs: a V of two tracks from one point, curling opposite ways (pair production), which is the signature. Each track grows along its length over 0.3 s, then steps down the palette from its oldest end over 0.6 s; it never vanishes whole. Positions are salted by the design.

**Art 4, sight glass at 4 m a pixel.** Yes. From 3 m a pixel out:
- each trunk's glass folds into one continuous lit core, one block wide, at its medium's step 2-3. That is what the glass and the pipe average to, so only the resolution changes (14 Dec rule);
- branches and capillaries go dark;
- windows smaller than 4 blocks give no glow;
- no lit speck of 1-2 px is allowed.

Each device reads there as at most three lit masses: its window, one trunk per side, and its unique part.

**Cinematic 1, fission's token and the sizes.**
- **Fission's token:** a fuel cask, a squat bone cylinder 10 × 8 m with a YELLOWCAKE band. It rides up the rail and is lowered into the carousel. The payoff: the carousel turns a chamber, the aperture opens, and the tower huffs.
- **Every token** is at least 10 × 8 m and carries a lit patch of its medium of at least 4 × 2 blocks: the brightest thing on the rail. At 2 m a pixel that is 5 × 4 px. At 4 m a pixel it is a moving spark that reads by its motion.
- **The track:** yes, exposed, and the eye follows it end to end. A 3-block Dark rail with bone ties every 4 m, at most 2 blocks proud of the front lobe (R2).
- **The tokens:**
  - furnace: a skip car with a heap of fuel in the ground's own colours;
  - fusion: a frost-white fuel canister with a HALO band;
  - antimatter: a Penning bottle;
  - black hole: a slug of ground matter in a bone cradle, loaded into the sling.

**Cinematic 2, the black hole.**
- **Conduits:** yes, every conduit runs toward the hole. Lumps in the ground's colours speed up from 2 to 20 m/s as they near it. The one exception is the catcher line, which runs out to the ladder and pods with FIRE 1 out-slugs. Matter goes down and light comes up: the gain of the Penrose process, made visible.
- **Ribs:** yes, bows with their centres lowest. Each rib sags 1 block at the top of the window and 4 at the bottom. The ribs move down, speeding up toward the bottom, and step darker into the window's dark lower edge; none pops.
- Every cable on this machine sags toward the hole.

**Other findings I side with.**
- **The parts belong in the voxel model** (the art critic's challenge, finding 2). The engine has to turn, take the finish and carry to other units, and an overlay can't.
- **Choice 4 as written:** trunks 7 blocks wide, and a knuckle or part at least every 25 m.
- **Rhythm:** the footfall as conductor, as already built, is right.
- **Priming at wake:** it stays a sequence, as the cinematic critic asks in finding 6.

### Confidence
- **Medium-high** on Art 1, Art 4 and Cinematic 2. They rest on the sheets and on rules already standing.
- **Medium** on YELLOWCAKE. It needs a 2 m a pixel check against CRIT 1 and FIRE 3 on a real frame.
- **Low** on the bubble timings. They are first guesses, to be settled by a tape at 0.25×.
