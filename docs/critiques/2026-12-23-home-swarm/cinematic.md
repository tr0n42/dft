## Cinematic critic: the home base redrawn as a swarm, and the font pass

**Verdict:** rework. The homecoming is the one moment the player sees every round, and it falls flat. The scene around it is five static dioramas on loops, with no focus.

**Grade:** fiction, so I lead on what happens (the beats, what moves, what each complex does) within conservation. Art decides how it is drawn.

### Findings
1. [blocking] **The homecoming is a squiggle from the wrong side.** In trip-into-home.png frame 3 the trip's coloured arc ends at the home swarm's right tip (about 68-86% across). Then in frame 5 the beat is a thin "~" about 120 px wide at the far left (homeworld.rs:908-921 starts it at x = -760 and moves right). It is a single file of drones 2.2 m apart with a 6 m sine wobble, and they vanish at the swarm's thin left tip (:917), not inside its body. Frame 6 shows nothing changed: the hoard gets no new barge, the swarm doesn't swell, the archive doesn't grow, and the HUD already read 5.10 MT before the beat. The haul arrives invisibly. Fix: carry the arc's own drones on from the right tip as a rope with corkscrewing followers (A1 in answers.md). Add the bulge (A1). Have one new barge leave the rope carrying the haul's colours and dock in a Hoard bay. Tick the 5.10 MT up as the barge docks.
2. [major] **The complexes are buildings, not swarm.** Four of the five stand on rigid frames or ground slabs: the Hoard's girder grid, the Gateway's gantry, and the Archive and lab slabs (homeworld.rs:559-689). They hang off the swarm on nine sagging cables (:551). That is the "beehive on a planet" read again: things parked next to a swarm. I am extending a ruling here. Benjamin, 13 Dec: the mother swarm "isn't a single entity but more like a cellular structure", so anything reaching out from it is "many separate machines ... flowing as a loose stream". Replace the cables with courier ropes. Seat each complex inside a local thickening of drones. The Gateway's milling seed swarm (:773) is the one place this already works.
3. [major] **Three complexes share one silhouette.** The Hoard's barges, the Forge's foundry (:628) and the Gateway's "next vessel" (:770) are all the same storage-barge picture. At a glance the Gateway is just a fourth Hoard bay. The ruling of 13 Dec ("maintaining identity") is broken at scene level.
4. [major] **The swarm's lanes pinch its ends into points.** The rope drones run in straight lanes at `mid + lane*half*0.8` (:465). At the tips `half` goes to 0, so every lane meets there, and home.png shows a lens with two sharp points at x≈500 and x≈1415. The lanes also wrap with `rem_euclid` (:463), so drones jump from one tip to the other. This breaks two 14 Dec rulings: shapes whose formula can be read off the screen are a fault, and nothing teleports. Wide, the swarm reads as even static, not as sentinel ropes.
5. [major] **No focus, no beats.** Only 0.88% of the frame is brighter than 120 luminance. The labs hold 23% of those bright pixels and the Forge's star 6%; the star's p99 is 159, and its stage-0 core is FIRE 3 (:703). Every motion is a fixed loop: barges ping-pong every 22-36 s, couriers loop every 6-9 s, foundry drones every 9 s, and prominences and the ring pulse repeat. By the fiftieth visit this is wallpaper (9 Dec: "we'll be seeing it a lot"). Give each complex an event on a random 8-25 s timer: a flare lashing out at the cage, a vat flashing and venting a failed specimen, a barge docking, a spire taking a strike.
6. [major] **The Forge is tame.** 18 Dec: exotic power is dramatic "because it is barely under control". Here the star is a calm ember. The siphons are 2 m dotted lines that read as laser pointers, and the "structures" Benjamin asked it to forge aren't there. It needs flares that scorch a cage plate, containment drones (his fusion brief of 18 Dec), and a hull slowly assembling in the foundry.
7. [minor] **The Archive's holograms are HUD text** (home.rs:144-157): smooth egui glyphs clipped mid-letter by a hard box ("YE", "1T"), drawn by nothing in the scene. The spires are grey stone cones. The arcs are re-rolled whole at 9 Hz (:841) as 2 m lines, so they flicker rather than strike.
8. [minor] **The lab** draws closed rings (the globes, the accelerator ellipse) on 1-3 m poles. The specimen in each vat is a speck.
9. [minor] **Font:** the soft cut reads better at 14 px (fonts.png). Tree-page labels collide ("Lean frames" / "Matter compression" / "Frugality", "Hatches 1/2" over CARGO). Whether the text scales with other window sizes: not shown.

### Spectacle lever (new parts; at 0 a quiet city, since it's fiction)
- `home_homecoming`: the bulge's amplitude and how many drones pour. At 1: twice the bulge, three times the pour, and the rest of the scene dims one step for 0.6 s as the rope lands.
- `home_flares`: how often the Forge's flares come and how far they reach. At 1: one every about 6 s, reaching 1.5 cage radii, and the plates it hits glow FIRE 2 and cool down.
- `home_events`: the rate of the ambient events across all five complexes. At 1: half the interval.

### Challenge
The Gateway should hold the real starter kit: the folded Accumulator (accumulator.rs already draws it) slung over the seed swarm and the cargo ship with its 100 kt. Then confirming a target launches exactly what lands in the run's opening (arrival.rs). Home and the run become one continuous film. It also gives the Gateway an identity no other complex has, and anticipation: the player sees the walker they are about to drop. That is the menace the spotter ruling asks for (9 Dec).

### What I'd need to see
- A tape of the homecoming at 1x from 2 s before the reveal to 6 s after.
- 60 s of the idle home, to check for repeats and jumps at the swarm's tips.
- Hover and click at 1280x720 and 2560x1440, for the font and the dimming.

### Confidence
Medium. It rests on home.png, the trip frames and the code. All motion is judged from code and stills, with no tape.

### Questions for the director
1. How does the Hoard read as a "massive stockyard" at 2 px a block: depth tiers of smaller barges behind the near bays, or stacks?
2. Should the Archive's tickers be ION block-glyphs drawn in the world, carried along the arcs between spire tips, rather than text?
3. A signature for the Gateway's launch: does the drydock open like a seed pod, or does the swarm pinch off as a drop (your "budding")?
