Subject: the energy colony, the swarm's power store drawn as one creature (build, first version)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science**
for the chemistry and the ground. **Spectacle** for the device" (docs/destructive-toybox.md:44). It is a picture
only: the sim keeps power as one delta and one store (Benjamin, 20 Dec: "the general rule for power is that it's a
delta and storage so we don't need to track every power cell movement. you're right that it's picture only.").

What it is meant to do (quoted):
> "why don't we make an exppandable creature that acts as the status for our current power situation, engorged when
> storage is full and anemic when empty. all power-based couriers emanate from it's hatcheries. give power several
> types of density, which will also be an upgrade path. each is a color and lighting based on it's origin following
> each tech level of the accumulator. I'd imagine it floating above the swarm. [...] should it have a colony of
> intermediate and fast children that deliver power to remote places, connected by orbital umbilicals so the whole
> thing grows as another biomechanical feature along with the swarm?" (Benjamin, 20 Dec)

> "I like the colony. let's make it about 75 percent mechanical and 25 percent bio. correct on the ring following the
> swarm's growth. accumulators shouldn't be traversing the whole planet earlier than the swarm arrives on the other
> pole. [...] we chould design a system much like normal ships to allow us procedural generation of all connective
> objects." (Benjamin, 20 Dec; later: "the bio/bot split is a loose guideline.")

> "I'm watching you prototype and I think you need to reconsider the connective segments. they're pretty rigid and I
> believe you need to have sacs with distribution nodes on the end with procgen filaments between the sacs and other
> functional equipment like nests and distribution centers." (Benjamin, 20 Dec, on the first prototype)

Art direction: docs/art-direction/2026-12-20-energy-creature/ (brief.md, direction.md, choice.md). Design-stage
reviews: docs/critiques/2026-12-20-energy-creature/.

Code: git show 2466e73 and the commit after it; files: game/src/colony.rs (all of it: `sac_pic`, `centre_pic`,
`nest_pic`, `filament`, `draw_filament`, `cluster`, `draw_cluster`, `draw`), game/src/drones.rs (the call, search
`colony::draw`), game/src/camera.rs (DFT_LOOK_COLONY, a filming view). DFT_COLONY_FILL=0..1 draws the picture at that
fill for filming; the sim is untouched by it.

Not built yet: power couriers coming out of the nests; runners; the store's cap from Accumulator tiers (density).

Evidence (out/critic-tmp/2026-12-20-energy-colony/):
- 600s-frames/: 24 frames, one every 0.5 s of game time from 10:00.0 to 10:11.5 (the game clock is in the lower
  left), 1280 x 720, 0.8 m a pixel, the view 150 m above the mother swarm's altitude over its middle; the real store,
  which the interface reads at the top right (Energy -27 E/s, 37 of 50,000 E in the first frame); 2 sacs (the store's
  ship count). 600s-sheet.png: frames 1, 5, 13 and 24 of them, each shrunk to 640 x 360 (1.6 m a pixel).
- fill1-150s.jpg and fill03-150s.jpg: game time 2:30, 0.6 m a pixel, 120 m above the swarm's altitude, drawn with
  DFT_COLONY_FILL=1 (full) and 0.3; 2 sacs.
- wide-fill06-150s.jpg: game time 2:30, 3 m a pixel, the view at the swarm's altitude, DFT_COLONY_FILL=0.6. The dark
  mass at the top is the asteroid; the grey-green dust is the swarm; the colony is below it (farther from the body);
  a relay over the Accumulator is at the right end of the umbilical.
- Body: Rubble, an asteroid about 2 km across, its default run (the tutorial). One Furnace Accumulator (tier 0).
- (The view is a cross-section: a slice through the body. Here the body is at the top of the frame and space below.)

Scope: everything in game/src/colony.rs.
