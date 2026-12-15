# Response: the energy units' graphics pass (15 Dec, build stage)

Brief: brief-build.md. Reviews: art-build.md, cinematic-build.md. The game frames in that brief were 1×1: the screenshots failed in that run, and I didn't check before sending. Frames are checked for size from now on.

## Done (game/src/energy_art.rs, rewritten)
- **On the grid** (art 1, blocking): the body is drawn block by block through `Raster` onto the world's grid, never a rotated sprite. The far legs are drawn before the body and the near legs after (art 7).
- **Carapace** (art 2): scale plates in rows that follow the dome, with a lit upper lip, a dark lower lip, and few, uneven joints. A crest of bone spines leaning back. Soot under the stacks, grime toward the belly.
- **Ribs** (art 3): arched hoops sweeping up and back, tapering, spaced unevenly and closer toward the rear.
- **Furnace as the body's light** (art 4 and its challenge; cinematic 4):
  - 34 irregular slits between the plates, 1-3 blocks wide;
  - hottest at each slit's deep middle, dithered a step per block, churning slowly;
  - the warmth reaches up the flank with the buffer, eased over about 2 s (art 9: no pops);
  - the plates and ribs within two blocks of a lit slit catch its light;
  - five lights along the belly, in the tier's colour (art 6).
- **Heart** (art 5, cinematic 2): a dorsal vessel 36 m long, bulging between the plates, with cracks across it.
  - Closed at tier 0.
  - Fission: a dull red-orange heat, and steam from a vent.
  - Fusion: fire that brightens on the pinch, eased.
  - Antimatter: plasma, with a white flash now and then fading through the steps.
  - Black hole: dark cracks, a steady band across the vessel, and the slits' warmth marching in toward the heart. The gauge stays.
- **One heartbeat** (cinematic's challenge). The tier sets it: a ragged cough, slow and steady, a pinch, staccato, a long pull. It drives the breath (the body rises a block), the glow, the stacks' fire and the smoke's chuff. Now and then a black belch.
- **Size and gait** (cinematic 1, blocking).
  - Legs: thighs 13 m wide narrowing to 10, shins 9 to 7, plate bands, a bone knee knuckle, pads 11 wide.
  - Thigh and shin 30 m each.
  - A 36 m stride (data/economy.toml `step_m`), lifted 7 m.
  - The body sinks 2.5 m mid-stride.
  - Dust where a foot lands (`smoke::foot_dust`).
- **Stacks** (cinematic 5, art 9): horns 9 blocks wide at the base, curving back, with flared, sooted mouths. The fire sits deep in the mouth, rising through steps with the beat.
- **Head** (art 8, cinematic 3): lowered on four vertebrae, 30 m across. A heavy brow, nine eyes of 2×2 with a slow scan of light across them. Bone mandibles that part, the head dipping, as fuel arrives.
- **Underside** (art 7): a scalloped plate skirt and sinew loops sagging between the hips. No slab.
- **Couriers** (art 11, cinematic 6):
  - fuel as visible ore-coloured blocks; cells as 2×3 glowing blocks with a spark trail;
  - lags and lanes jittered; down to the maw and up from the hatch on lanes of their own;
  - milling at the maw before going in.
- **Arrival** (cinematic 8): a knot of couriers round it as it comes down, a 3 m sag on touchdown.
- **Ships** (art 10, cinematic 7):
  - ribbed egg-shaped sacs, darker, as the mass ships are, with clusters of cell nodules;
  - the fill line rises with a one-block wobble, eased over 1.5 s, dithered a step;
  - a prow with three eyes in the swarm's light, sinew moorings between neighbours;
  - grown from the keel up with couriers at work, drawn on the grid in the drones' pass (no sprites).

## Not yet
- **Cinematic:**
  - the plate ripple, and the ground's shudder at each footfall (1);
  - the fusion blister that swells, and the black hole's polar jets (2);
  - the gulp wave from the maw on each delivery (4);
  - a flare as each cell docks, and the ships dimming in debt (7);
  - the lever parts (9).
- **Art:**
  - the share of FIRE/PLASMA between look.rs and energy_art.rs (12);
  - the stack plume still reads as a grey slab in the fluid smoke, thinned for now (`stack_amount` 0.6, `stack_r` 1.5);
  - a three-quarter view (design round).
- **Both:** a second review round, after Benjamin's look in the viewer.
