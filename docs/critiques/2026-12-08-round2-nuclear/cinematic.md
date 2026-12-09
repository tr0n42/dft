## Cinematic critic: Nuclear charges, on the ground and in the air

**Verdict:** rework. The first 0.8 s is strong. After that the nuke never makes its mushroom on screen, its 5 to 20 s aftermath looks like the conventional charge's, and the movie end of the lever makes it less readable, not more spectacular.

**Grade:** Real. So science leads at lever 0. I lead on what goes on the lever above 0, and on readability, rhythm and identity wherever the physics leaves room. Art decides how things are drawn.

### Findings
1. [blocking] **No mushroom, and it looks like the conventional charge.** I put the nuclear and conventional 10 kt films side by side at 5 and 10 s (out/critic-tmp/cinematic-nuclear/conv-vs-nuc.png). Both show the same flat tan cloud sitting on the hill. The nuclear one is about 460 px (275 m) wide, which is narrower than the conventional one at about 530 px. On the 100 kt air burst, the cloud leaves the frame between 5 and 10 s. At 10 s all that is left is a puff about 225 m by 195 m on the hill (c2-0 shot-010.00). The missing beat is lift-off: the fireball rises at only 0.12 of its radius a second (drones.rs:1476), so after 3 s it has climbed about a third of its own radius. Glasstone and Dolan §2.12 gives a rising fireball 250 to 350 ft/s. Fix: the fireball lifts off, rolls into a ring and pulls its dust stem up under it while it is still glowing.
2. [blocking] **The movie end fills the screen and pushes the mushroom later.** At lever 1 the fireball covers the whole frame from 0.02 to 5 s in both films, with no edge, so you can't tell where it went off or how big it is. The cloud only starts at 0.6 times the fireball's life (cine.rs:170), and `fireball_life` is 3x at the movie end. My estimate puts the 100 kt cap at about 20 s at lever 1. At 10 s there is a cap drifting off the top of the frame with no stem, and at 20 s the sky is empty (c2-1 nuc-air shot-010/020). So the movie end has a weaker aftermath than lever 0. Fix: start the cloud from the real fireball's life, and keep the nuclear `fireball_size` movie anchor near 1.3, not 2.2.
3. [major] **The flash is a pale veil and the lever can't move it.** The overlay is drawn at `f * 0.55` alpha (fx.rs:246), and `f` is capped at 1.0 (drones.rs:1176). So the movie anchor of 1.6 is cut off, and lever 1's 0.02 s frame matches lever 0's: a cream fog at most 55% opaque. The flash should be the brightest moment, but here the fireball's own cream colour outshines it.
4. [major] **The scar doesn't pay off.** The code asks for a 52 m by 12 m bowl at 10 kt (sapper.rs:869-874). At 20 s the hilltop shows a notch about 33 m wide and 12 m deep next to a peak at the old crest height. It reads as a summit, not a crater (gz20.png). At 5 s there is grey rubble with two orange specks: no glowing floor, and none of the "baked rock and glass" the toybox promises (gz5.png). At 1 Mt and 160 s I couldn't find a bowl at all (mt-gz.png). At lever 1 the hill is cut into 40 m spires from 0.8 s to 20 s (spires.png), which looks like a fault in the ground, not a scar.
5. [major] **A glitch at the headline moment.** At 0.3 s, the left half of the hilltop is a flat white wedge with a hard vertical edge and a strip of pastel gradient under it (slab.png). At 0.8 s there are streaky vertical columns. This sits in the middle of the frame at the moment of impact.
6. [minor] **The shock hitting the ground does nothing.** On the 100 kt air burst at 2 s, the condensation shell shows only as two tusks, the left one partly as thin parallel streaks. Where it meets the ground, nothing is torn up and trees just past it are still standing (shell-left.png, shell-right.png). The ground being hit should be the second big beat.
7. [minor] **The cloud's colour and decay.** At 2 s (10 kt) and 5 s (100 kt) the cloud is charcoal-black over lava-orange, which reads as a fuel fire. The cap starts at heat 0.78, which is the FIRE palette's smoke step (cine.rs:1010), while docs/explosion-rules.md:401 says grey-brown. On the 1 Mt tail, 30 s shows speckle like static across the sky, and 60 to 160 s shows grey lace full of holes.

### The lever
- **Pull back:** `fireball_size` movie to about 1.3 for nuclear. Stop `fireball_life` from delaying the cloud.
- **Push further:** `condensation` movie from 1.6 to about 2.5. Make `flash` actually work: about 0.95 opacity for 2 to 3 frames, then snap off.
- **New parts:**
  - `flash_shadows`: hard blocky shadows cast away from the fireball while it flashes, with faces toward it lit white. These are real at 0; at 1 they are longer and harder.
  - `lift_off`: how fast the fireball rises and how strongly it rolls into a ring. Real per Glasstone at 0; 1.5x and a glowing ring held longer at 1.
  - `stem_draw`: dust pulled up into the stem as streaming columns of blocks. Sooner and wider at 1.
  - `collars`: bands of white blocks round the stem and cap. None at 0 unless the air is moist; 2 or 3 bands at 1.
  - `afterwind`: once the front has passed, the ground's dust is pulled back in toward the stem. Faint at 0, a strong inward rush at 1.
  - `crater_glow`: the crater floor glows, then cools to dark glassy blocks. Seconds at 0, about 30 s at 1.
  - `cap_glow`: the cap's underside lit red-orange from inside. A few seconds at 0, held at 1.

### Challenge
Make the mushroom out of the fireball itself, instead of the fireball (drones.rs) handing over to a separate `Mushroom` beat at 0.6 times its life. The handover is where the nuke loses its identity (the tan cloud at 5 s) and where the lever breaks it (finding 2). One body of blocks that rises, curls under at its base into a ring, drags its stem up and flattens into a cap gives the single most recognisable silhouette in destruction. With a real rise speed, a 10 kt cloud is a full mushroom within about 10 s, still in frame. Its churn differs every time, so it holds up on the fiftieth viewing. It also gives the lever natural parts (`lift_off`, `stem_draw`, `collars`) that grow the drama without growing the fireball past the screen.

### What I'd need to see
- 0 to 1 s at 60 fps in real time, to judge the flash, `slow_motion` and the shake. Frames are stamped in game time, so none of these can be judged from the sheets.
- The 1 Mt tail with a before frame, to confirm there is no crater.
- The 100 kt air burst at about 4 m a pixel, to see the cap after 5 s.

### Confidence
Medium-high on what the frames show, measured from the full-size frames at the brief's scales (crops are in out/critic-tmp/cinematic-nuclear/). Medium on the causes I traced in the code. Medium on the Glasstone rise speed, which I quoted from memory.
