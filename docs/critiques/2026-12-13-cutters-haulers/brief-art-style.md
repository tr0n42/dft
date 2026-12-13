Subject: The swarm's machine art as already built: an analysis of the style, as the reference for cutters, haulers and the procedural machines (study)

How real it is: "Invented device ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44). Art decides how it is drawn at every grade.

What is asked (quoted, not summarised):
> "remember that grimy Noita-style art we worked with before. I think it
> carried into the mockup. the art critic needs to analyze the current art
> style for the sapper and the sawrm-based stuff that we beuilt a
> proceduralengine for"
(Benjamin, 13 Dec 2026, during the review of cutters and haulers)

> "Drill: nuclear (built with uranium), needs no fuel, animated in the grimy
> pixelated style." (docs/design/ground-units.md:57-58, 25 Nov)

The task: study the machine art already made and write down its style
precisely enough that new machines (cutters, haulers, and every other class
when generated procedurally) can be held to it. Name the traits you can
measure (block size against the world's 1 m grain, palette values and their
spread, per-block noise, how lights, glows and vents are drawn, outlines or
none, how parts join, how machines move), with the pixel or code evidence for
each. Then say, trait by trait, where the game's cutters and haulers as built
(docs/critiques/2026-12-13-cutters-haulers/brief.md, its evidence and code)
and the proposal (docs/critiques/2026-12-13-cutters-haulers/proposal.md)
match or miss it.

Code:
- The mockup with the procedural engine: mockups/swarm-foundry.html. The
  block and colour helpers are at 349-410 (`hash`, `armour`, `light`,
  `strut`, `darkg`, `hullR`, `rust`, `pulse`, `block`, `cell`) and the light
  pass (`emit`, `lightPass`) at 405-450. Parts are at 477-560 (`Part`, `put`,
  `bake`, `drawPart`, `lamps`, `antenna`, `dish`, `pipe`, `grille`, `fins`),
  the bio helpers at 962-1027 (`sinew`, `bone`, `stairs`, `cableSag`, `rib`,
  `eyes`, `drawTendril`), `weld` at 1044, the works at 1128-1360 and the
  grafts at 1666-1800. The generators: `makeStorageShip` 710,
  `makeRefinery` 2230, `makeFabricator` 2677, `makeReplicator` 4655. The
  units: `drawCutter` 3582, `drawHauler` 3594, scenes from 3644
  (`sceneSapper` 3755, `sceneTripod` 3927, `sceneHeatSink` 4490).
- mockups/sapper-proving-ground.html (the sapper's own mockup);
  mockups/ground-units-v2.html (units v2, 25-26 Nov).
- The game: game/src/units.rs (sapper from 227, tunneler and its grimy cone
  at 33-75 and 542-550, heat sink, forester and abductor tripods from 854,
  the spotter from 1664), game/src/storage.rs (`design`, the game's own
  storage ship generator, from 99), game/src/drones.rs (cutters and haulers).

Evidence (full-size pictures):
- The mockup rendered in a browser (Edge, headless, 1600 x 1000; the mockup
  draws its cells at its own scale, about 6-8 px a 1 m block in the
  close-ups and 2-3 px in the overviews; the bars along the top and bottom
  are the page's interface): out/units/mockup/refineries.png (nine planets,
  one small refinery each, labelled with the planet and its parts),
  refinery-close-1.png and refinery-close-5.png (one each, close),
  ships.png and ships-close-2.png (storage ships), fabricators.png and
  fabricators-close-4.png, replicators.png and replicators-close-1.png,
  units.png (the ground units page: cutters, hauler, tunneler, sapper,
  abductor, forester, heat sink, and two "after" scenes) and close-ups
  units-close-1, -2, -4, -5 and -6.png. The pictures are stills of animated
  pages, taken about 8 s after load.
- out/units/mockup/sapper-proving-ground.png (sappers dropping, top) and
  out/units/mockup/ground-units-v2.png.
- The game: out/units/sapper.png and sapper-frames/ (0.5 m a pixel; a 10 kt
  sapper on the Dev planet), out/units/forester.png and forester-frames/
  (0.5 m a pixel), and the cutter and hauler films listed in
  docs/critiques/2026-12-13-cutters-haulers/brief.md (out/units/asteroid,
  out/units/devplanet). Correction to that brief: those films ran at 2x
  game speed, the snaps at game seconds 301-366, frames 0.15 s of real
  time apart being about 0.3 game s apart.

Scope: the style itself (written down as rules with evidence), then the gaps
for cutters, haulers and the proposal.
