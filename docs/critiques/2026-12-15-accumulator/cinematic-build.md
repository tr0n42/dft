## Cinematic critic: the Accumulator and the energy storage ships (build, first graphics pass)

**Verdict:** rework. As drawn it reads as a 20 m beetle, not a 200 m giant. Its body never moves, the top device tier looks switched off, and the energy ships read as lit office blocks.

**Grade:** invented device. I lead on the device: its body, gait, organs, arrival and how it reads. Fuel chemistry defers to science, and palettes and drawing defer to art.

**Evidence gap:** every in-game frame in out/accumulator-review/game/ is a 1 by 1 pixel image. The fluid smoke, the ground glow, the views at 2 m a pixel and from orbit, and the ships in the swarm are all **not shown**. My findings below come from the machine-viewer strips, from box-downsampling those strips, and from the code.

### Findings
1. [blocking] **Scale and gait sell a bug.** The legs are 7→4.5→3 m wide (energy_art.rs:338-339), 1/30 to 1/60 of the body's length; an elephant's are about 1/8. Each stride is 10 m (economy.toml:256), 5% of its length, with a 5 m lift (energy_art.rs:249). Across all 8 frames of acc-walk-0.5mpp the body's top and bottom rows sit at the same pixels (150 and 329), and it moves only ±2 px (1 m) fore and aft: no heave, no roll. Change to:
   - pillar legs 18-25 m thick, with 30 m foot pads;
   - thigh and shin about 35 m each, and a 40-50 m stride;
   - the body sinking 2-3 m toward the planted diagonal and rising again;
   - at each plant, a dust ring the width of a flock, a one-block shudder in the ground, and a plate ripple running back along the shell (follow-through; extends the 15 Dec ruling that motion shows mass).
2. [blocking] **Tier 4 (black hole) looks dead.** The rib gaps go `Metal::Dark` (energy_art.rs:369). The heart is a black window with one orange bar (399-404), 12×10 px at 0.5 m a pixel, about 6% of the body's length; at 2 m a pixel it is about 3 px. The best upgrade is the dullest picture in the set. Every heart is a postage stamp, and the silhouette never changes. Per tier:
   - **fission:** a dorsal vent pouring steam (`Source.steam` exists but `stack` sets it to 0, pour.rs:187);
   - **fusion:** the heart grows into a 30 m blister, with a 2 s pinch that swells, and the rib glow swelling with it;
   - **antimatter:** single white blocks that flash and then fade through the PLASMA steps over 3-4 frames;
   - **black hole:** light in the rib gaps marching inward toward the heart, a bright stepped band three times wider, and stepped polar jets on the lever.

   The fusion blink is also a hard step (`sin>0.6`, energy_art.rs:397), and so is the antimatter sparkle at 6 Hz (398). Both break the 9 Dec ruling: "add blending to the pulses".
3. [major] **The body has no life.** It is one static sprite (accumulator.rs:56-59), and it grazes for 60-180 s at each goal (economy.toml:262). Standing still is mostly what the player watches, on every viewing (9 Dec, repetition).
   - Add a breath every 6-8 s: the shell rises a block and settles, and the stacks exhale on it.
   - Make the head a separate piece that sways, and dips with its maw open (dark rows 7→12) as each fuel courier arrives.
   - The eyes are two single blocks: give them a slow scan, as the spotter's eye has (9 Dec, menace).
4. [major] **The furnace reads as a row of tubes.** There are ten gaps, each 2 blocks wide, every 15 m (energy_art.rs:118-135), all filled to one flat level (q0.png). That is a formula you can read off the screen (14 Dec). Change to:
   - gaps of uneven width (1-4 blocks) and spacing;
   - a fire surface that churns and runs hottest under the heart;
   - a gulp: a wave of fire running from the maw to the rear over 3 s on each delivery, so the cause leads straight to its effect;
   - pools of light on the legs and ground under the gap clusters.
5. [major] **The stacks are antennae.** Their radius is 3→1 blocks (energy_art.rs:148), and the flame at their mouths is 2-3 blocks (376-379). They pour a steady 6 puffs a second (accumulator.rs:84). Make them horns 8-10 m wide at the base, chuffing with the breath and footfalls, with an occasional black belch and the lean shifting as it walks. Keep the churn inside the plume slow (10 Dec).
6. [major] **The courier loop has no payoff.**
   - Fuel is one `Dark` block (energy_art.rs:452), black on black space, so it can't be seen.
   - The cell is one block in the swarm's light, the same as the courier's own lamps.
   - Each strand is 5 couriers spaced 6% of a trip apart (434-436), a dotted line, and about 1 px each at 2 m a pixel.

   Change to:
   - fuel as a 3×3 block of ore in its element's colour;
   - cells as 2×3 blocks in an energy hue, with a spark trail (the hue **[defers to art]**);
   - separate paths down to the maw and up from the hatch, winding as a whirlpool (14 Dec);
   - couriers milling at the maw before they go in.

   Cheat: draw it as a particle rope whose density follows the trip rate.
7. [major] **The energy ships are a block of windows.** They are a grey dome in a regular grid of 2×2 cells (energy_art.rs:502-517).
   - Their dome profile copies the Accumulator's shell (477-480 against 69-72), and their lamps are the swarm's colour (energyships.rs:79), like the mass ships' telltales (storage.rs:18).
   - The cells light by swapping the image, with no flare.
   - The build is random blocks fading in over 12 s (energyships.rs:90-96). The storage drones are built by a sleeve of drones and carriers setting blocks (storage.rs:19-21).

   Give them a silhouette of their own (a ribbed spindle with a spine of capsules), a flare when each cell docks, a slow blended shimmer along the bank, a dimming from the top with a flicker when in debt, and a build by couriers.
8. [minor] **The arrival floats.** The walker comes down alone (energy_art.rs:267-273), unfolds in the air over the last quarter of its fall, and touches down with no beat. Carry it down on couriers (13 Dec, cellular), then give it a 3 m sag at touchdown, a dust ring and the furnace's first cough.
9. [minor] **Nothing is on the lever.** There are no `accumulator_*` parts in data/tune.toml or src/spectacle.rs. Parts to add, each with what it does at 1:
   - `accumulator_footfall`: dust and shudder ×3;
   - `accumulator_breath`: heave ×2;
   - `accumulator_flame`: flame ×3;
   - `accumulator_smoke`: ×2.5;
   - `accumulator_glow`: ×2.5;
   - `accumulator_heart`: window size ×2;
   - `accumulator_jets`: ×3;
   - `cell_flare`: ×2.5.

   At 1 it should read as a walking forge.
10. [minor] **The body sprite is rotated** (accumulator.rs:73) while the legs are drawn as grid blocks, so its blocks shear off the grid against them. **[defers to art]**

### Challenge
**Give it one heartbeat that drives everything.** A single phase per walker would pulse the heart, swell the ribs, puff the stacks, lift the shell, and time the footfalls and courier launches. The tier sets its tempo and character:
- tier 0: a ragged cough;
- fission: slow and steady;
- fusion: a hard pinch;
- antimatter: staccato;
- black hole: a long pull in, then a release.

It costs one number. It turns five devices into one creature (one body, one focus, §7), makes each upgrade change how it feels to watch, and keeps the 3-minute grazes alive on the hundredth viewing.

### What I'd need to see
- Real in-game frames (these are 1×1): at 2 m a pixel, from orbit on a 30 km body, and the ships in the swarm.
- A tape of a full stride at 1x showing the fluid stack smoke.
- A tier sheet at 2 m a pixel.
- A courier trip at the game's real altitude, to count how far apart the couriers are.

### Confidence
Medium. Firm on the body, gait, hearts, furnace and ships (the viewer strips and code). None on the smoke, the orbit view or the ground glow (not shown).
