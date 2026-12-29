## Cinematic critic: a small start and remote sites (design proposal)

**Verdict:** pass with changes. Starting small is right for the first hour. But the proposal pins down sizes and timings and never says what the player sees. The core, which is the payoff of every early run, still has no moment on screen.

**Grade:** game design, not a weapon. The bodies are real kinds of rock and the swarm is fiction. So science leads on what the bodies are (size, pull, boulders). I lead on how the runs, their endings and the sites play to the eye. Art draws all of it. I leave the meta order and the efficiency numbers to the game-flow critic (common.md).

### Findings
1. [blocking] **The core taken has no beat.**
   - Today the core is ordinary cells, counted as harvested when none is left solid (src/units/prize.rs). Its only sign is a "TAKEN" window (game/src/runtree.rs:84-95).
   - The director's etched face and nugget lift (F8, F10 in docs/art-direction/2026-12-23-tutorial-finish/answers.md) were never built: there is no glint or nugget code in game/src.
   - With 6-8 pebble runs in the first hour (proposal:76), this is the moment the player sees most often.
   - "A core of a few metres" (proposal:58) is about 20 px when the body and swarm fill the frame (about 150 m over 1080 px).
   - Fix: make F8 and F10 part of the pebble work, and give the first core 6-8 m (40-55 px).
2. [major] **The ladder is the same ball, bigger.**
   - "Rubble asteroids from 50 m to about 400 m" (proposal:54-55, 71-72) gives five rungs that look alike. That is my variety rule broken, and it extends the 9 Dec ruling on repetition.
   - The campaign already has five kinds (data/campaign.toml:148-215). Give each rung its own kind and shape: a cracked shard, a contact binary (as Itokawa), a spinning top (as Bennu), a comet piece.
   - Physics backs this: bodies under about 200 m often spin too fast to be rubble piles (Pravec & Harris 2000, Icarus 148:12). A 50 m first meal is more honestly a cracked monolith.
3. [major] **Nothing on a pebble says "tiny".**
   - Boulders are 0.044 of the radius (campaign.toml:154), which is 1.1 m on a 50 m body: one-block speckle (art-style §7, "one body").
   - Set a floor of 4-8 m. DART's images of Dimorphos (about 150 m across) show boulders well over 5 m.
   - Loose rock falls at the game's 3 m/s² (data/materials.toml:376), so cut gravel drops back as it would on a world. That throws away the honest cue the proposal itself gives (escape speed 3 cm/s, line 59): chips hanging and drifting, with cutters chasing them (locust hunger, 13 Dec). [the pull defers to science; that it shows is mine]
4. [major] **The mother swarm will probably close into a ring around the pebble.**
   - Its start length is 300-400 m (tutorial-0.toml:79, economy.toml:24), against a circle of about 280 m at hover height.
   - swarm.rs:1991 caps its spread at π each way, so it wraps the whole body.
   - A ring round a disc is the readable formula he rejected (14 Dec ring, 15 Dec "paramecium"). It should be a lopsided cloud, clearly bigger than its meal.
   - That flip in sizes is free storytelling: the swarm dwarfs its prey on run 1, and the prey dwarfs the swarm by the 1 km rung. Not shown; needs a film.
5. [major] **The arrival and ending take too much of a short run.**
   - Today's ending is about 50 s (F12), with recall up to 180 s (tutorial-0.toml:44). Add the arrival and an 8 s trip each way.
   - On a 3-5 min run (proposal:63) that is 30-40% of what the player watches, repeated every run.
   - Fix: on a pebble, keep the arrival under 10 s and the ending under 20 s, and give each body kind its own ending (see Challenge).
6. [major] **Remote sites can't be seen.**
   - The proposal gives a list and a mark on the star map (proposal:110-112). Idle income should be a picture.
   - On the map: a growing bite out of the body, the remnant glimmering at its edge, and a thread of shipments heading home. This extends 14 Dec: show the swarm working, not icons.
   - Looking in should show a site already under way (15 Dec), staged cheaply: the generated body, minus the share eaten as a scar front, with cutters as a glow (the 13 Dec cheat).
   - How it could be seen through: a scar that changes shape between visits. Fix its seed.
7. [minor] **Leaving a remnant needs its own departure.**
   - Today's exit breaks down every ship (units/exit.rs). Here the arc should peel off as ropes (14 Dec), and the last frame should show the body still being eaten under a thinner crust. Eaten or parked should read at a glance.
   - Coming back after time offline should be a 5-10 s convoy docking (a stand-in), not a card of numbers.
8. [minor] **The hauler unlock has to change the picture.**
   - Run 1 is ropes of cutters climbing to the swarm. That is reasoned travel, so the 14 Dec "seems wrong" doesn't apply.
   - Run 2 should be a hauler on the rock with its crowd milling round it. The proposal sells it only as efficiency (proposal:67-70).

**Lever parts I propose:**
- `core_lift` (drawn). At 0, no hold-back: the core goes like any cargo. At today's look, F10's 6 s whirlpool. At 1, a 1.5 s held ring of cutters, then a 9 s lift with three times the inward sparks.
- `pebble_hang` (drawn). Chips drifting round a small body: 1.0 at real, 3.0 at movie.
- `crack_open` (sim). How fast the split pieces part: about 0.05 m/s at real, 0.5 m/s at movie.
- `dock_beat` (drawn). How much the home band swells when a shipment lands: 30% today, 60% at movie.

### Challenge
**Crack the seed.** End every pebble run by breaking the body open along its kind's weakness:
- a shard splits on its cracks;
- a contact binary parts at its neck;
- a rubble pile slumps into a drifting cloud;
- a comet vents.

The core is exposed, then lifted. This gives every rung of the first hour its own set piece. It shows the stages of art-style §7 (cracks, breaking, falling) and sells microgravity. It leaves a payoff that differs by kind: pieces drifting apart that the swarm sweeps up or leaves as the debris on the star map. Mass is conserved, because every piece is real.

### What I'd need to see
- Films of a 50 m pebble at its frame zoom: the mother swarm's shape, cutter ropes, the core's size in px.
- A rung's run timed with its arrival and ending.
- A mock of a site on the star map.

### Confidence
Medium. It rests on the code and data I read. Nothing is filmed yet.

### Questions for the director
1. How does the swarm over a body smaller than itself hold a shape that isn't a ring?
2. The core lift and the Shepherd's towed sphere: what keeps the two apart as signatures?
3. A remote site on the 3D star map in blocks: bite, glimmer, shipment thread. What is readable at the map's scale?
