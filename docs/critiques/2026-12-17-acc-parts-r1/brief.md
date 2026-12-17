Subject: The Accumulator's parts engine, first build (game/src/acc_parts.rs) (build review, round 1)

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
(direction.md, choice.md).

Code: commits 437f105 and c949bc0; files game/src/acc_parts.rs (the engine), game/src/energy_art.rs (its call, the hull
finish, the lobes' ranges), game/src/acc_devices.rs (the black hole's photon ring), data/machines.toml [accumulator]
(ranges), game/src/bin/machineview.rs (`--acc-designs`).

Evidence (all in out/critic-tmp/2026-12-17-acc-parts-r1/):
- designs-0.5mpp.png, designs-1mpp.png, designs-2mpp.png, designs-4mpp.png: the five devices (rows: furnace, fission,
  fusion, antimatter, black hole) by six designs (columns, design seeds 0-5 of body seed 77001), standing, drawn by the
  game's own drawing code in the machine viewer, at 0.5, 1, 2 and 4 m a pixel. Time 0 of their motion (a still), lamps
  lit, device running.
- game-tier<N>-t+<time>.png: the game itself, 1280x720 at 0.5 m a pixel, one design (the game's one Accumulator) of
  each device walking, game time 88.0, 88.8 and 89.6 s (it landed at 14 s, woke by about 35 s). Body: the dev planet at
  25 km radius, with air. Spectacle lever at its default.
- (The view is a cross-section: a slice through the planet. Sky at the top.)

Scope: the parts engine's output: the mounts, the shared library, each device's parts, the conduits and their media, the
cell windows, seed variety, the hull finishes, the widened chassis ranges; whether the bi-lobe silhouette and its cleft
still read. Not under review: the legs, the walk, the landing, fire.
