# Art style: the rules everything on screen follows

The game's look, gathered in one place (8 Dec 2026). Benjamin set these rules
over November and December. Before this page they were spread across
conversations and `docs/explosion-rules.md` §2. That section holds the
detailed rules for effects; this page is the whole of the style.

## 1. Blocks, not brushstrokes (Benjamin, 10 Nov)

- **Everything is made of hard-edged 1 m blocks on the world's grid**, as the
  ground is. Zoomed out, a block is a pixel's worth of whole metres
  (`look::block_m`), never coarser than keeps one thing's detail matched to
  the ground's ("jarring against the detail built into the world itself",
  3 Dec).
- **No smooth circles, no clean gradients, no soft discs, no outline
  circles, no thin vector lines, no rotated shapes that aren't on the
  grid.** Benjamin: smooth circles and clean gradients "conflict with the
  chunky look of everything else".
- Light bloom, explosions, smoke, lasers, beams and liquids are all blocks:
  stepped brightness bands, dithered edges, rings of blocks. No visible
  seams between blocks.
- Colour comes in steps down a **named palette** (game/src/look.rs: `FIRE`,
  `PLASMA`, `ION`, `DUST`, `FUME`, `STEAM`, `SOOT`: an explosive's cooled
  smoke, FIRE's two smoke steps and those between them), dithered a step either way per block,
  as the ground's rock is. Opacity comes in quarters. Pure white only for
  the hottest instant.
- Generated machines, ships and facilities are one contiguous piece:
  blocks joined edge to edge, no floating or diagonal-only bits.
- **One exception: cutters** (Benjamin, 13 Dec 2026: "draw them on a
  different scale than the blocks. I think this would be the only unit type
  we violate the art rule for given how many we need to have and how small I
  meant for them to be in the first place"). A cutter is about a metre,
  built of quarter-metre cells (machines.rs `CUTTER_CELL_M`), still hard
  edged on the pixel grid, in the machine palette. Every other machine is in
  the ground's grain.
- **Smoke inside a cloud** blends smoothly (Benjamin, 12 Dec: "the
  striation within the cloud look very artificial"): opacity and shade are
  not stepped there. Its edges still break up in blocks.

## 2. One lighting engine

- All light goes through the shared light pass (`fx::emit`): emitters add
  light to a grid light map, applied in stepped bands. Light is strong on
  solid blocks and a faint dithered haze in open space.
- **Light never shines through rock.** What is behind ground is dark.
- The reference for the engine is the mockup's `emit` / `lightPass`
  (mockups/swarm-foundry.html).

## 3. Biomechanical machines (Benjamin, 10 Nov: a standing mandate)

Every swarm machine blends industrial with biomechanical, aiming for the
Matrix's machines:

- a rounded carapace of overlapping plates, exposed ribs and spine
  processes, vertebrae as connectors;
- dark sinew cables sagging in loops, swaying tendrils, clusters of sensor
  eyes, horn-like stacks;
- insect-like jointed legs, rounded vessels; ships with a head (eyes) and a
  segmented tail.

Sinew is cold dark metal, bone is pale metal, and lights stay the swarm's
colour. **No long straight rigid bars** (he had a storage ship's deck gantry
removed). The mockup's bio helpers (`sinew`, `bone`, `cableSag`, `rib`,
`eyes`, `drawTendril` in mockups/swarm-foundry.html) are the reference.

## 4. Effects belong to the world (Benjamin, 3 and 4 Dec)

- **Effects read the world's real cells and take the ground's real shape
  that frame.** Gas and plasma fill every open gap. He rejected crater art
  drawn to a set shape ("an animated GIF pasted on top") and plumes that
  don't follow the terrain.
- **Ground moves smoothly, every frame.** One shared system
  (game/src/live.rs, fed by the world's move journal) animates every
  deformation between simulation ticks, for every explosion and every
  terrain change. Anything that moves in steps reads as wrong: he judges
  explosions frame by frame.
- **One explosion, not parts.** The pieces of a blast must read as one
  event, not a stack of separate effects.
- **Nothing pops, nothing blinks.** Things grow and fade; they don't
  appear or vanish from one frame to the next.
- Slow churn, never spin. Fast in, slow out. Lit from above.
- One painter per kind of thing. Smoke and dust clouds: the fluid smoke
  (`plume::draw` on the one fluid core, fluid.rs; Benjamin chose it, 9 Dec),
  `look::cloud` until each kind is retrofitted; fireballs `look::cloud`. A
  new effect reuses the shared painters and palettes, not its own.

Detail: docs/explosion-rules.md §2 (look rules) and §3 (beats).

## 5. The world's look

- Each body draws its materials in a colour harmony round a base hue from
  its seed (src/palette.rs; "glamour"). Only the look changes with it,
  never the material. Layers stay readable.
- The ground is drawn as a cross-section: the screen is a slice through the
  planet, so rock under the surface, and what happens in it, is seen.
- Mockups (claude.ai, and `mockups/` in the repo) set the target look for
  anything not yet built.

## 6. How real it looks: the spectacle lever

How far an effect goes toward a movie's look is a lever (docs/spectacle-lever.md):
0 a real blast, 1 a movie's, 0.35 today's default. Style rules hold at every
lever. The lever changes how big, bright, long and plentiful things are,
never whether they are made of blocks.

## 7. Readable chaos (9 Dec 2026)

Benjamin, 9 Dec: "We only need VISUAL accuracy, not sim accuracy... this is
about destruction and mass conservation and not necessarily about pinpoint
accuracy." What a player can read in the chaos is what counts. From VFX
practice (the League of Legends VFX style guide; Groundzero's "readable
chaos" passes; Vlambeer's "Art of Screenshake"):

- **Blockout first:** each beat's value, scale, silhouette and timing read
  before its detail. A beat that doesn't read as a shape at the viewing
  zoom isn't there.
- **One focus:** one focal point at a time; the brightest values kept for
  the blast's core, everything around it a step or more darker.
- **One body:** what moves together reads as one mass at the viewing zoom
  (a slide, a column, a cloud), not as speckle shimmering in place.
- **Follow-through:** secondary motion (dust rolling out, debris settling,
  a slope letting go) is not cut short.
- **Consequence:** what stays after (the scar, the smoke, the dust, slopes
  failing) lasts long enough to read, and the aftermath holds events, not
  only things fading out.
- **Stages:** damage reads as it builds: cracks, then breaking, then
  falling.
