## Cinematic critic: Flock flow (design proposal)

**Verdict:** pass with changes. The flow layer fixes the worst thing in the pictures today, the ruler-straight single-file lines. But it is all elegance and no hunger: it drops the shoves, it has nothing to say about the face, and its stirring removes the density changes that make a flock look alive.

**Grade:** invented device (docs/destructive-toybox.md:44). So I lead on what the machines do and how they move. Science keeps the books and the arrival times. How it is drawn is art's call.

**What works:** the evidence shows the problem plainly. In out/units/arms/snap-4.png the stream is a vertical file and a 45° file, which is the way's 2 m grid showing through. In work-frames/shot-010.00.png it is a straight 48 m conveyor, measured at 0.1 m a pixel. Streamlines through the middle of the open space are the right cure.

### Findings
1. [major] **The hunger is deleted.** The proposal says "formation (boids) and swirl are no longer run for slots" (proposal.md:124-125). But the shoves live in `formation`: the lunge and the knock (game/src/drones.rs:2868-2880, 3047-3076). The hover-and-dart at the cell lives in `swirl` (drones.rs:3147-3151). Design v2 kept both ("shoves kept", design-v2.md:42-43; response.md:74-77). Benjamin's ruling of 13 Dec asks for "primal hunger mixed in", "competing for ground and space". **Fix:** carry the shoves and the dart into `slot_point` as named terms (see the Challenge below).

2. [major] **Nothing happens at the face.** §7 is a polite 15 m fan-out that eases onto the exact cell. The eating, which is the centrepiece, gets no design at all. **Fix:** keep the booked times but reshape the speed inside them. Cruise at 0.85x, then stoop over the last 15-20 m at about 1.6x, overshoot 1-2 m into the face normal and snap back with the chips. Waves should roll onto the face: each new wave lands just beyond the slots already cutting, not on top of them.

3. [major] **Stirring with no divergence kills density.** §4 boasts that it makes "no clumps... no holes". Benjamin picked fluid smoke B for its "subtle changes in density" (9 Dec). Murmurations read through travelling density bands (Procaccini et al. 2011, *Animal Behaviour* 82:759, "Propagating waves in starling flocks"). I am extending that ruling to the flock. **Fix:** add an along-tube term, s_i += B·sin(k·s − ωt + φ_wave), faded at both ends. It gives bunching bands running back down the stream, and it is pure and cheap. One note on the claim itself: a displacement x + A·curl ψ only keeps area for small A. At a lever of 1 it will fold anyway.

4. [major] **The game-speed clock.** SPEEDS goes up to 300x (game/src/sim.rs:14). The proposal moves the cloud from real time to game time (proposal.md:108), and the curl noise drifts on game time. At 10x the vortex whirls ten times as fast. This is an idle game, so much of its viewing happens at speed. I am extending the steady-pace ruling of 11 Dec. **Fix:** put the decorative phases (spin, drift, bulge) on capped real time. Or, from 10x up, draw the streams as stretched block ribbons, a time-lapse look. Which way keeps the books is accuracy's call.

5. [major] **The machine wake is the wrong size.** A hauler's radius R is about 8-10 m (data/machines.toml:39-56) and cutters cruise at 20 m/s (data/economy.toml:35). With a Strouhal number of 0.2 the wavelength is U/f = 10R, about 90 m, longer than the 8R (72 m) wake. That is less than one sway, so no vortex street will show. Meanwhile 3R deflection plus the wake covers most of a 50 m leg, and every outbound wave starts in its own hauler's wake. **Fix:** give wakes only to machines a stream passes, not the one it leaves. Take St of about 0.6 as a game rule, so two or three sways fit in the wake. Keep this as the last stage: it is rarely seen.

6. [minor] **The chevron reads as geese, not locusts.** Lanes set by departure order make a V on every wave, every 3-7 s (slots.rs:29-31), and Poiseuille adds arrowheads in the gaps. **Fix:** lay the lanes out as a comet, a dense blunt head with a frayed tail, and keep the V as a rare formation. Also, W_MAX of 6 m caps every open-sky stream at 12 m, so pinching and blooming only show at the face and in tunnels. Scale the width with the wave's count, so its area follows N.

7. [minor] **The idle cloud is what mid zoom shows.** At 0.4 m a pixel (crop out/critic-tmp/cinematic-flockflow/mid-cloud.png from work-mid shot-006) the cloud is uniform 1-2 px speckle about 25 m across, which fails "one body" (art-style.md:119). The spiral arms of §6 are the most visible gain in the whole proposal. Move them into stage 1, and keep at least 2:1 density contrast across arms 5 m wide or more.

8. [minor] **The lever.** One part is too coarse, and a lever of 0 as "laminar" is not a real swarm. Parts I propose, with what each does at 1:
   - **flow_stir**: curl amplitude up to 0.5 × clearance (≤20 m), crossing folds.
   - **flow_bulge**: a wave's sideways bulge up to 30 m in the open.
   - **flow_pulse**: 3:1 density bands.
   - **flow_surge**: stoop at 2x with a 3 m overshoot.
   - **flow_shove**: a lunge every 3 s per flock (now 12-18 s), knocks of 5 m (now 2.2 m).
   - **flow_flinch**: scatters of 15 m that come back together over 3 s.
   - **flow_arms**: four arms at 4:1 contrast.

### Challenge
**Make the flow disturbable: a pure list of impulses per flock.** Each impulse is (x, t, strength, kind), booked by the sim. Each one sends a ring displacement through the stream at a finite speed, then it decays. The kinds are:
- a shove: a ripple runs back along the ribbon;
- a blast front crossing: the stream breaks, then comes back together, timed to the front as drawn (13 Dec, mother swarm);
- a death: a hole the stream closes round;
- a slide.

The function stays pure, cause and effect becomes readable, and repeats vary for free. Today, in work.png at t+2 s, the stream keeps flying into the fireball without a flinch. As a shortcut: evaluate the impulses and curl per 4 m of tube and share them across the slots. The eye can't tell at 0.3 m a pixel or further out; check it at 0.1 m a pixel.

### What I'd need to see
- A stage-1 film at 0.1 and 0.4 m a pixel, at 1x and 10x.
- A blast crossing a live stream.
- Wave counts per sortie, so finding 6's width can be checked.

### Confidence
Medium. It rests on the code, the given frames, and the measured hauler size and speed. No new behaviour exists yet to watch.
