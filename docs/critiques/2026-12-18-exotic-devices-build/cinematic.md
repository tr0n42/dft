## Cinematic critic: the Accumulator's exotic devices and the five startups (build round 1)

**Verdict:** rework. Each device's headline moment either lands on nothing (fusion's lash), happens every 3 s for no reason (antimatter's touch), or looks the same as another moment (the black hole's birth beam and its jets).

**Grade:** invented device. I lead on what each device does: how it strains, how it fails, how it starts up. Science owns the craters and the cutters burned. Art owns the blocks and palettes.

### Findings
1. [major] **The lash, fusion's one big event, now hits nothing.**
   - The sim aims it at a point at least 24 m above the mean foot level: heart_up_m 64 minus lash_m 40 × |cos side| (src/units/accumulator.rs:499).
   - The drawn rope ends exactly at that point (game/src/acc_devices.rs:1127, 1251). On flat ground it stops in mid-air.
   - The viewer aims it at the ground (game/src/bin/machineview.rs:1101). That breaks the 17 Dec rule that the viewer and the game animate alike.
   - The lever stretches its length (lev[1], up to 2× at the movie end), so the rope overshoots the aim point and goes into the rock.
   - The cutters it burns are never drawn: the Lash event's `n` is read nowhere in game/src. They just vanish.
   - There is no scorch, photogram or sunburnt track (grep finds none; E13-E15 are unbuilt). Direction 2's trails were half of what Benjamin picked.
   - The films (t2 s1 frames 97-116) show the older lash touching ground, and even there it is a thin pink stick with no splash.
   - **Fix:** aim it at the ground. Where it touches, throw ground cells out sideways and scorch the cells (extending the 9 Dec ion ruling). Each burned cutter flicks FIRE and falls. The lever should scale its thickness, head and splash, not its length.
2. [major] **Antimatter's stars pass through each other every 3 s.**
   - Its orbit is x = ±cos(th)·sep on one line (acc_devices.rs:1474-1477), so over a 2-minute walk "a pair that wants to touch" overlaps about 40 times with no consequence (t3 s1 frames 20 and 25: one blob).
   - The seed's split at startup (34.9 s) looks the same as the ordinary overlap at 37.1 s, so the startup's payoff is spent.
   - The calm drift is a sine (1472), which is periodic and so breaks E8.
   - **Fix:** hold the stars apart and let the gap wander with the keepers' pushes. Let them overlap only in a scare, and as the strike's warning.
3. [major] **The black hole's birth beam and its meal jets are the same thing on screen, and its collapse goes outward.**
   - Both are a 3-block white/ION line through the hull (1797-1803 against 1977-1984).
   - The first meal fires about 2 s after birth (t4 s0 frames 232-242), so it reads as the orbital beam coming back.
   - The collapse "flash" is a disc growing from 2 to 14 blocks (1765-1774), about 10 px inside the talons at frame 216. It reads as a small pop, not a fall over the edge.
4. [major] **Fission's Cherenkov glow comes out white, not blue.**
   - The code swaps each CRIT step for the same ION step, but ION 0 is (1,1,1) and ION 1 is (0.85,0.93,1) (energy_art.rs:47).
   - In the film the eye goes pale mint-white (t1 s0 frames 216-224). Benjamin asked for Cherenkov by name, and it reads as electric blue.
   - **Fix:** use ION 2-3 for the body of the glow, white only in each rod step's flash, and put blue light on the cradle's underside.
5. [major] **The leash, the core of direction 1, can't be read at play zoom.**
   - Keepers are about 3×2 px at 1.1 m a pixel, bone against grey smoke. In startup-fusion frames 34.9-39.4 I can't count them, and the pushes are 2-4 px.
   - Only 1-2 keepers burn out per lash. They fall 72 m in 4 s (1315), through the ground under a 64 m heart.
   - Their FIRE specks are laid at a fixed point 20 m along the lash (1368-1372), not where they fell.
   - **Fix:** the strain has to show in the energy itself (see Questions). Raise the burnout to 3-5 keepers at the movie end.
6. [minor] **The black hole's growth is drawing memory** (Mem.grown, 1727-1734). Events are kept only 12 s (accumulator.rs:144), so meals eaten off screen are lost and a reload resets it. That breaks the 15 Dec ruling that work under way must look under way when it comes into view. The growth is this device's payoff, so the sim should hold the eaten mass.
7. [minor] **Smaller faults:**
   - Fusion's first flare loop fires on a seed star 2-5 m across, larger than the star itself (it is gated on r_star > 0.5, not on grow; 33.8 s frame).
   - The hedgehog spikes all re-roll on one 0.7 s clock (2005): a visible shared beat.
   - The furnace's ignition is not shown: it is still dark at 39.9 s (t0 s0 frame 279), and it is a 1.6 s fade (energy_art.rs:2222). It should be a whoomph out of the mouth and a puff of soot from the stacks.
8. [minor] **Two suns.** Antimatter's white stack plume dwarfs its stars (t3 s1 frames 138-260). In designs-1mpp, fusion's iris is still more saturated than the star (chroma 107 against 74), though dimmer (L 158 against 203).

**The lever:**
- `acc_annihilation` toward 1: today's strike flash is 4-8 m, small for a 10 t blast.
- New `acc_lash`: real 0.6, movie 2.5. Rope width, head size, ground splash and keepers burned.
- New `acc_birth`: real 0.5, movie 2.5. The orbital beam's width (3 to 9 blocks) and how long it holds, the implosion's reach, the fusion lasers' spark, and the Cherenkov light's radius.
- New `acc_strain`: how hard containment visibly fights. Bristles, the energy's bulge, how often the scare comes.

### Challenge
Give the black hole a **dark flash**. Every other weapon in the toybox peaks in white; this one's climax should be the loss of light.
- **Birth:** the beam swells, then for 0.4 s smoke and dust within 100 m are pulled inward, and every light within 120 m drops to a third with the cells one step darker. Then the disk lights from the hole outward.
- **Each meal:** a smaller dip.

It is cheap (lights and a one-step tint), readable at 8 m a pixel, and short enough to stay good on the fiftieth viewing. It also separates the birth from the jets for good.

### What I'd need to see
- A film of the current build with the sim lash, on flat ground.
- An antimatter strike and a zap (none in 1,200 walking frames).
- A black hole meal with a cutter swallowed and its horizon smear, at 0.5 m a pixel.
- The furnace lighting.
- All of them at lever 0 and at 1.

### Confidence
Medium. The code findings (1, 3, 4, 6) are high. The films predate the sim lash, and they're JPEGs at about 1.1 m a pixel, which makes the keeper findings less sure.

### Questions for the director
1. How should the containment's strain show at 1 m a pixel: the energy bulging toward its slack side, bigger and fewer keepers, or stepped tethers that thicken?
2. How do we draw the black hole's dark flash in blocks without it reading as a void disc (New 24)?
3. Should the jets take the disk's FIRE colours and come in knots, so they never echo the orbital beam?
4. With the edge-on orbit gone, what replaces antimatter's eclipse blink as its far read?
