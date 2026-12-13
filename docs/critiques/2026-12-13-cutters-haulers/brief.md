Subject: Cutters and haulers as built (build), and a proposal for generating every swarm machine procedurally (design proposal)

How real it is: "Invented device | A made-up machine doing real things (real
chemistry, real ground) | Science for the chemistry and the ground.
Spectacle for the device | ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44). At every grade art decides how it is drawn
(docs/destructive-toybox.md:47-50).

What it is meant to do (quoted, not summarised):
> "okay, let's make a pass on come gameplay additions. evaluate the cutters
> and haulers with our critics now and see what we think of their
> implementation. they should be mostly settled, I just want them to fall
> into visual parity with the game as it stands. furthermore, I think we need
> to make sure that EVERY bot type can be procedurally generated while
> maintaining identity based on our functional and art vibes."
(Benjamin, 13 Dec 2026)

> "Cutter | core, chip, 4 servos, 1 power cell, 2 struts, 1 plate, 3 cutting
> heads, 2 lift vanes | 20 s | in game" and "Hauler | core, chip, 6 servos, 2
> power cells, 12 struts, 6 plates, 8 hold modules, 8 lift vanes | 3 min | in
> game" (docs/design/swarm-production.md:49-51)

> Cutters' behaviour: HANDOFF.md:381-449 ("Cutters: level of detail and
> formations", 14 Nov, including Benjamin's words on flocking beauty and
> shoving: "show their voracity, competing despite their recklessness").
> Haulers: HANDOFF.md:450-615 ("Haulers: the fleet commander", 14 Nov).
> Machine art rules: docs/art-style.md §1-3; HANDOFF.md:347-379 ("Machine
> art: the mockup and its rules", 10 Nov).

Proposal: docs/critiques/2026-12-13-cutters-haulers/proposal.md

Code (as built; no new code for this review except a camera step used for
filming): game/src/drones.rs (`HAULER` and `TENTACLES` at 264-300, the hold
cells at 312-333, `CUTTERS` and `cutter` at 334-400, the draw at 489 on: the
cutter call at 731, the hauler mark under 8 px at 909-913, the tentacles from
981); formations and shoves at drones.rs 2108-2375. Other machines for
comparison: game/src/units.rs (sapper, tunneler, heat sink, forester,
abductor, spotter), game/src/storage.rs `design` (storage ships, generated).
Mockups: mockups/swarm-foundry.html (`drawCutter` 3582, `drawHauler` 3594,
the scenes from 3644; procedural `makeStorageShip` 710, `makeRefinery`
2230, `makeFabricator` 2677, `makeReplicator` 4655; bio helpers `sinew`,
`bone`, `cableSag`, `rib`, `eyes`, `drawTendril` 962-1027; `weld` 1044;
grafts 1666), mockups/ground-units-v2.html.

Evidence (all full-size 1280 x 720 screenshots of the game window; the view
is a cross-section, a slice through the body; the HUD box top right and the
"Watch a unit" panel bottom left are interface):
- out/units/asteroid/: the default game body (rubble-asteroid, its own small
  pull), a new game run at 5x game speed, about 150 s of real time (about
  750 game s) after the start, camera on the hub most drones call home.
  snap-2 at 1.5 m a pixel; snap-4 at 0.75; snap-6 to snap-11 at 0.4, taken
  0.15 s of real time apart (about 0.75 game s, in motion); snap-13 to
  snap-16 at 0.2, the same spacing. Haulers are the 12 x 9 machines with
  tentacles; cutters are the 3 x 3 marks; the light grey 1-block dots
  streaming between ground and haulers are cutters in flight seen at that
  zoom and loose cut cells.
- out/units/devplanet/: the same plan on the Dev planet (5 km, a living
  world, atmosphere drawn lavender, the ground's strata seen in section).
  Frame numbers and zooms as above.
- out/units/zooms/snap-2..12 and out/units/motion/: an earlier run on the
  asteroid at 10x and 1x (several frames framed on empty sky: the camera's
  target had no drones on screen yet).
- For comparison, the newer machines: out/units/forester.png (sheet, 4
  across, frames 640 wide, so 1.0 m a pixel on the sheet; full size at 0.5 m
  a pixel in out/units/forester-frames/): a forester summoned 30 game s in on
  the Dev planet made 30 km in radius, in flight (UFO mode) at 40-170 game s.
  out/units/sapper.png (frames in out/units/sapper-frames/, 0.5 m a pixel):
  a 10 kt sapper sent 2 game s in, the view on a hill, at 35-60 game s.
  Earlier films of the other machines: out/sap/, out/seq/s-ion and r4-ion
  (the ion cannon's spotter drone).
- Spectacle lever 0.35 (default). Fog of war off in the comparison films, on
  in the cutter and hauler films.

Scope: (1) the cutters' and haulers' look and motion as built, against the
game as it stands (the newer machines, the explosions, the smoke, the
world's ground); (2) the proposal: generating every swarm machine
procedurally while each class keeps its identity.
