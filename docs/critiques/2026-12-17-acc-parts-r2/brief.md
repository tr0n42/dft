Subject: The Accumulator's parts engine, second build (game/src/acc_parts.rs) (build review, round 2)

How real it is: "Invented device" (docs/destructive-toybox.md, "How real each kind is": the swarm's machines: "Science
for the chemistry and the ground. Spectacle for the device"). At every grade art decides how it is drawn.

What it is meant to do (quoted, not summarised):
> "I want more variation between the different models and reactors. I think I want different technology coursing
> through each of them to further delineate them from one another. I think the internal piping and mechanisms can remain
> the same between seeds, but I think that the external parts need to have both a shared library and pieces that are
> unique to each reactor type. Again, I think that this accumulator drone should be a visual centerpiece in the early
> game before many of them get created. That means it is more important to establish A good procedural generation
> engine that we can then take to other units in the game." (Benjamin, 17 Dec)
> "Don't be afraid to use some science fiction in your parts generation engine. This all doesn't have to be truly
> functional, but it would be nice if there was some kind of linkage between these devices, even if they are hidden
> behind other chassis components. The objective for me is to make connected systems that may look more like a rube
> Goldberg machine, but are visually compelling and seem at least somewhat plausible" (Benjamin, 17 Dec)
> "Remember that the bass shape and hole of the unit needs to remain more or less identifiable in the bilo
> construction." (Benjamin, 17 Dec)
The direction this was built from, chosen by Benjamin ("Circuit + token"): docs/art-direction/2026-12-17-acc-variety/
(direction.md, choice.md, answers-r1.md: the director's answers to questions raised in an earlier review).

The chassis: data/machines.toml [accumulator] (lobes 40-48 m wide, 96-118 high; the lobes part from 0.45 of the front
lobe's height, 34 m more each side at the top; the stance 220 m), changed today on Benjamin's words: "You can make the
lobes bigger if you are hurting for physical space. I'm okay making that part even more pronounced even if you have to
widen the leg base a little" (17 Dec).

Code: commits 4be2134 to 749ce6e; files game/src/acc_parts.rs (the engine), game/src/energy_art.rs (its call, lights),
game/src/acc_devices.rs (the devices; fusion's crown arch removed), src/spectacle.rs (lever parts acc_flow, acc_cascade,
acc_token), game/src/accumulator.rs.

Evidence (all in out/critic-r2/):
- designs-0.5mpp.png, designs-1mpp.png, designs-2mpp.png, designs-4mpp.png: the five devices (rows: furnace, fission, fusion, antimatter,
  black hole) by six designs (columns, design seeds 0-5 of body seed 77001), standing, drawn by the game's own drawing
  code in the machine viewer, at 0.5, 2 and 4 m a pixel. A still at time 0 of their motion, lamps lit, device running.
- tier<N>/: the game itself, frames 1280x720 at 0.5 m a pixel, one design of each device (N = 0 furnace, 1 fission,
  2 fusion, 3 antimatter, 4 black hole) walking, game time 95 to 125 s, a frame every 0.1 game s (file names carry the
  game time). It landed at about 14 s and woke by about 35 s. five-at-118s.png: the five side by side at 118 s,
  cropped to the machine (400 x 440 of each frame). Body: the dev planet at 25 km radius, with air. Spectacle
  lever at its default. tier<N>.gif: 105 to 125 s of the same frames at 10 a
  second, cropped to the machine (x 440-840, y 40-480 of the frame), shown at 400 wide.
- (The view is a cross-section: a slice through the planet. Sky at the top.)
- How its motion is timed (from the code, game/src/acc_parts.rs `draw`): a "stamp" each time the machine has walked a
  further 15 m; a token moves one stage along its rail per stamp; the stamp that brings it to the last stage is the
  "payoff".

Scope: the parts engine's output: the mounts, the shared library, each device's parts, the conduits and their media, the
token and its rail, the cell windows, seed variety, the hull finishes, the far view at 4 m a pixel, lights from the
parts; whether the bi-lobe silhouette and the V of sky between its lobes still read. Not under review: the legs, the
walk, the landing, fire and smoke.
