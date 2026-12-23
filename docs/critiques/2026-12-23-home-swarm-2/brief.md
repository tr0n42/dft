Subject: the home base's swarm reworked, the Hoard page and the Gateway's star map (build)

How real it is: fiction. Game menus drawn as scenes: the master swarm with five complexes, a
codex page, a map of the local star sector.

What it is meant to do (quoted, not summarised): Benjamin, 23 Dec 2026, after the previous round:
"run some more stylization on the home base. we're much better. However, I know we can do better,
especially with as disjointed and disproportional things look. also, these structures need to
exist within the main swarm. Make the main swarm reactive to the mouse and run away with it so when
we mouse towards a faeutre within the swarm, the swarm reveals it fully. make the swarm have more
activity. Some adjustments to the menus: The stockyard needs to be much like the periodic table
and codex, documenting our total atomic material and our total unprocessed other materials as
well as parts returned from the swarm. Do a once over of the planet selection screen. make it a
crude 3d galaxy map with planet selection a la the Spore new game selection screen. ALso, increase
the resolution of the thumbnails and make them rotate in 2d. the amount of information can be
isolated to one window after mousing over the potential target in the galaxy map. Since we will
start small and go larger, I suggest we limit the initial distance to 100ly and zoom the galaxy
(hopefully the same one you already genrated as a background) to the local star sector. Later
missions will expand this view. The time it takes to get there is cosmetic so even if we're
travelling 10000ly it won't be a problem later on."
The style choices for the home base: docs/art-direction/2026-12-23-home-base/ (choice.md,
answers.md).

Code: commits 128b811 and 6f93bb9; files: game/src/homeworld.rs (the scene), game/src/starmap.rs
(new: the map), game/src/homepages.rs (the Hoard page; the thumbnail slice), game/src/home.rs,
game/src/galaxy.rs (the galaxy model opened to the map), src/master.rs, src/units/exit.rs,
src/targets.rs, data/campaign.toml (machines and parts brought home; offers to 100 LY). The design
doc: docs/design/home-base.md, "The screens".

Evidence (in docs/critiques/2026-12-23-home-swarm-2/; 1920 x 1080 screenshots; a sample book of
three made-up runs, 5.39 MT held):
- home-0.png, home-1.png, home-2.png: the home base 1.5 s apart, no pointer over it. One swarm
  (about 1,440 m by up to 760 m; the run's drone painter, drones at twice their run size, 11,000
  to 17,000 by mass held), the five complexes inside it: Hoard top left, Gateway top middle,
  Stellar Forge top right, Archive bottom left, Evolutionary Accelerator bottom right. Squads of
  40 drones cross between complexes. The sky is the home galaxy panorama, darkened.
- home-pointer-gateway.png: the pointer (not drawn in the screenshot) at the Gateway; the swarm
  clears a 120 m circle round the pointer and pushes out of the hovered complex's box.
- home-pointer-archive.png: the same with the pointer at the Archive.
- hoard.png: the Hoard page.
- map-zoom-0.png, map-zoom-1.2.png, map-zoom-2.2.png, map-zoom-3.png: the Gateway page at 0, 1.2,
  2.2 and 3 s after it opens (the zoom takes 3 s). The galaxy is 60,000 stars sampled from the
  model the sky is painted from; the sector is 900 stars within 130 LY, rings at 25, 50 and 100 LY
  in the galactic plane, home, and the three targets on stems down to the plane.
- map-window.png: the map with a target picked: its window (a 256-cell slice of the body turning
  in 2D at 0.25 rad/s, then the survey's facts) and the SEND bar.
- Frame cost of the home base (this PC): 5.8 to 6.2 ms a frame, about 30,000 moving blocks.

Scope: the home base's look and motion as far as stills show it, the Hoard page and the Gateway
map.
