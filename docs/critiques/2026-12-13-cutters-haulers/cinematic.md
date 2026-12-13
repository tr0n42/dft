## Cinematic critic: cutters and haulers as built, and the proposal to generate every machine procedurally

**Verdict:** rework. In the game the cutter, the machine the player watches most, reads as a grey speck. At every zoom in the evidence it is indistinguishable from the loose cells it cuts. The work itself (cutting, hand-over, lift-off) has no beat at all.

**Grade:** invented device. That puts me in charge of the device: how it looks, how it moves, how it works on screen. Science keeps the ground and the matter. How it is drawn is art's call.

### Findings
1. [blocking] **The cutter is drawn at a third of its designed size, so its design never shows.** The game draws it 1 m across, as `real_half = 0.5 / v.mpp` (game/src/drones.rs:568), with 3x3 cells of 0.33 m. The shape only appears once the cutter is 6 px or more (drones.rs:681), which needs 0.167 m a pixel. Every evidence frame is 0.2 m a pixel or coarser, so every cutter on screen is a flat 5 px square in one grey (drones.rs:240). I cropped asteroid/snap-16 at 4x (out/critic-tmp/cinematic-units/a16.png): uniform grey squares with no light and no cargo cell, identical to cut debris. In the approved mockup each cell is a 1 m `block`, so the cutter is 3 m (mockups/swarm-foundry.html:3587), and the proposal says 3-5 m. Fix: draw it at 3 m with 1 m cells. Its shape then shows from 0.5 m a pixel down, which covers snap-4 through snap-16.
2. [blocking] **Cutting has no beat.** A cell just vanishes from the face. Neither cutters nor haulers call `fx::spark`, `fx::emit` or `smoke` anywhere in drones.rs. The newer machines all do: the tunneler throws drill sparks (units.rs:308, 369), the sapper glows (units.rs:392-398, visible in sapper-frames/shot-050), the forester throws sparks (units.rs:1053). That makes the swarm the only machine in the game with no visible work. Extending the 9 Dec ion ruling (material thrown sideways, not a tame column) and the 14 Nov "voracity" brief: each cut should flick 2-4 chips of that cell's colour out sideways from the face, plus one spark.
3. [major] **The hauler has lost the mockup's thrust flame and lights.** In the mockup the vents flicker orange in flight and add light (swarm-foundry.html:3602, 3607), and the cutter's lamp adds light too (3589). In the game `V` is a fixed dark colour (drones.rs:939), and the lamps are coloured blocks that light nothing. A 12 m machine lifting off 5,000 t with no visible push has no weight. Fix: flame blocks under the vents while it lifts or travels, with an `fx::emit` under it.
4. [major] **Streams read as thin lines, not flocks.** In asteroid/snap-6 to snap-9 (my tile: out/critic-tmp/cinematic-units/motion.png), the stream from the upper-left hauler is a dotted line, one drone wide and ruler-straight, unchanged over four frames. That is a "thin line" in effect (docs/art-style rules; HANDOFF.md:357-359), and the boid weave (at most 3 m off the line) doesn't show at 0.4 m a pixel. Fix: widen the ribbon to 6-10 m with its wave visible, so a stream reads as a body of machines.
5. [major] **Haulers don't stir smoke.** Only rock in the air feeds `smoke::mover` (game/src/air.rs:219). In devplanet/snap-4 two haulers sit in a plume. Benjamin, 11 Dec: "even units that fly through it should place some form of force upon it."
6. [major] **The hand-over is invisible.** The cutter's cargo cell is below the size threshold (finding 1). The tentacles (at most 10 m, drones.rs:288) never reach the cutters waiting in their cloud, which spreads out to 30 m (HANDOFF.md:488). The core loop has no moment where cutter meets hauler. The feeding arms should reach for a cutter that arrives and take its cell, which then flashes into the hold.
7. [minor] **The hauler reads as a bucket under a crown.** At 0.4-0.75 m a pixel the six tentacles bunch into a spiky mast (crop of devplanet/snap-8). Spreading the outer arms more at rest would read as a squid.

### The proposal
Its body plans and the 4 px silhouette test are sound. Its weakness is that it spends the variety on the wrong thing. 32 cutter hull masks will be seen at 9-15 px, in streams of hundreds, many times over. By the taste file's repetition rule (9 Dec) and the sapper ruling (units have character and a build-up, 26 Nov), what keeps the swarm watchable is what each class *does*: a cutter's bite, its spray, its cargo glowing home; a hauler gulping, filling, then firing its vents. The proposal should give each class a list of **identity actions**, and for each action a named part on the lever. The "upgrades show" point (5) is the strongest item: lead with it.

**Proposed lever parts:**
- `spectacle_cut_spray`: at 0, a dust puff; at 1, 4-6 chips plus sparks thrown sideways from each cut.
- `spectacle_thrust`: at 0, a vent glow; at 1, flames 3-4 blocks long, with dust kicked off the ground below the hauler when it lifts.
- `spectacle_feed`: at 0, the cell is handed over; at 1, the arms snatch the cutter and pull it in, and the hold cell lights up.
- `spectacle_shove`: how far a shoved drone is knocked (2.2 m today, so 6 m at 1), with a spark on contact.
- `mover_wake` should cover drones and haulers too.

### Challenge
Make the cutter a creature of action before it is a creature of shape. Generate its *gait* procedurally: bite rhythm, approach angle, how hard it lunges, how much it sprays. The hull can stay at the 10 shapes. A flock whose members visibly attack the face differently says "swarm" from 50 m away, where the hull masks are invisible. Each hull costs memory and only shows close in. Each behaviour costs a few numbers and shows at every zoom.

### What I'd need to see
- A 1x film at 0.2 m a pixel of one flock for 30 s, covering the cut, the trip home, the hand-over and a shove.
- A hauler filling up and lifting off.
- The unloading at the mother swarm, which none of the frames show.
- The hauler's mark at 1.5 m a pixel, on zoom-out.

### Confidence
High on findings 1-3 and 5: they rest on code plus measured crops. Medium on 4 and 6: stills only.

Files: C:\users\tron\Downloads\DFT\game\src\drones.rs (568, 681, 240, 939), C:\users\tron\Downloads\DFT\mockups\swarm-foundry.html (3582-3608), C:\users\tron\Downloads\DFT\game\src\air.rs (219), crops in C:\users\tron\Downloads\DFT\out\critic-tmp\cinematic-units\
