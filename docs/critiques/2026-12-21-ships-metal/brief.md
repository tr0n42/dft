Subject: The energy storage ships' colours after the return to machine metal (build review: colour palette only).

How real it is: "Invented device" (the swarm's machines): art decides how it is drawn.

What it is meant to do (Benjamin, 21 Dec 2026, quoted):
> "with regard to the energy storage. we're going to abandon the bug idea. make them closer to the original storage
> ships and make them more or less mirrored across the Y axis. I hate the way they swing up, turn, and come back down.
> Let them cruise past the swarm underneath to give them more room to roam. THeir ship model should take on the same
> color scheme as the original storage ships and the haulers. I like the procedural parts but use the art critic to
> ensure a consistent color pallet."

What changed (game/src/eships.rs `design`, uncommitted on top of 84d62b5): every hull material now maps to the
machines' shared metal palette (game/src/machines.rs `Metal`: Dark, Sinew, Armour, Strut, Bone, Light, each with
shadow/as-is/lit steps from data/machines.toml) instead of the 20-21 Dec liveries, primer, rust, brass and verdigris:
plates Armour (belly a step darker), end caps Strut, seams a step darker than their plate, rivets Bone, the top row a
Light rim, lap lips Light and the shadow under them Dark, window frames Strut with a Light lip, the bellows Sinew,
the dorsal pipe Strut with Bone knuckles, library parts Strut (bright bits Light, dark Dark), a just-grown shell Bone.
The fluid in the windows, the parts' glow, valves, vents and telltales keep their own colours (unchanged). The hull is
now mirrored end to end (no insect kits by default).

References for the palette (the original storage ships, 16-20 Dec, were drawn in the same `Metal` palette with Lamp
light: their model is `ship_vox_at` in `git show 2182b16^:game/src/energy_art.rs`):
- out/critic-ships2/machines-sheet.png: the machine viewer's sheet (haulers, cutters and the rest) in the shared palette.
- out/critic-ships2/m7-hauler-tiers-refit.jpg, m7-accumulator.jpg: haulers and the Accumulator in the game.
- out/critic-ships2/m7-ships-game.jpg: the ships as they were on 20 Dec (the bug design, liveries), for contrast.

Evidence of the new ships:
- out/critic-ships2/ships-0.5mpp.png and ships-2mpp.png: the machine viewer's ship sheet at 0.5 and 2 m a pixel (each
  cell a ship of 6 segments growing to 9 from a different seed and the old kit's shape; colours as the game draws them;
  the windows hold all five kinds of fluid).
- out/critic-ships2/in-game-sheet.png: the game at 1.5 m a pixel, 50-79 s, the camera on a ship, three ships in lanes
  under the swarm's band (the planet at the top of the frame, the swarm's teal specks below the ships).

Scope: the ships' colours only: whether they sit in one palette with the haulers and the other machines, and what
breaks it. Not under review: the fluid's own colours, the shapes, the motion.
