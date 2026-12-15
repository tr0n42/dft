# Face-on voxel haulers (design proposal, 15 Dec 2026)

## What Benjamin asked

> "I don't like the tails being put onto the haulers. let's make them
> "face-on" because most of our creations will be from the front. I'd like to
> add some rotational generation as well so the sprites can turn a bit and
> face up to 45 degress away from the camera. I'd propose a voxel-style
> rendering but I fear it'll be too costly and complex but perhaps it would be
> beneficial to add variety and add depth to our procedural generation
> options. What do you think?"

> "so we're baking the 3d objects like Donkey Kong Country, right?"

> "let's try it. go ahead and expose the viewer so I can run it too."

(Benjamin, 15 Dec 2026, after the hauler options in
docs/critiques/2026-12-15-haulers/.)

## The idea

Each hauler design is generated as a small 3D model of 1 m blocks (voxels)
instead of a flat picture, and photographed once, when the designs are made,
onto the world's 2D grid from a few angles. In play the game only picks the
picture for the angle a hauler is at: nothing 3D is drawn per frame (the way
Donkey Kong Country shipped pre-rendered 3D models as sprites).

## The model

Axes: x across the screen, y up, z toward the camera (the hauler's front).
1 m voxels, the ground's grain. About the footprint of today's hauler seen
from the front: 18-26 m wide, 10-14 m high, 8-14 m deep. No tail.

- **The face (front, +z):** a heavy brow and jaw, the eye cluster set into it
  (2 x 2, recessed a block, in a dark socket), a horn or two off the brow.
- **The hold:** a window in the front below or beside the face, showing the
  load cell by cell at today's count (`hauler_hold_cells`, one cell per
  150 t); bays split by pale ribs (extra cells, never over ore); the hold box
  runs back into the body, but only its front face is drawn.
- **The body:** a carapace of plates behind and around the face, spine
  processes along the top ridge, side flanks that show when it turns.
- **Under it:** vents, a sagging cable, four tentacle sockets at two depths
  (the arms stay live 2D drawing, swaying as today, in front of or behind the
  body by their socket's depth).
- **Lamp:** one, on the top.
- Free organs by the seed (proportions, brow and jaw shapes, horns, flank
  pods, ridge spines) for variety.

## The photographs

- **Yaw:** 0, ±15, ±30, ±45 degrees (seven pictures), turning the face
  toward the way it is flying, up to 45 degrees at full speed, held until
  well past a step (as turns are held today, `steady_angle`).
- **Tilt (in-plane):** a few small banking steps (±22.5 degrees at most), not
  the sixteen full turns side-on haulers needed.
- **Projection:** orthographic, straight on; each voxel's visible faces laid
  onto the world grid cell by cell, the nearest face winning (a depth
  buffer); then welded into one piece.
- **Shading from the shape, in the machine palette:** a front face on its
  step, a side face a step darker, a top face a step lighter (lit from
  above), lower edges in shadow; per-block grime by each voxel's own hash, so
  a block keeps its grime when the hauler turns.
- Cost: 12 designs x 7 yaws x about 5 tilts, each a few thousand voxels,
  projected once when the designs are made (milliseconds); in play, as today's
  baked turns.

## The viewer

The machine viewer (`machineview`) draws the voxel haulers at every yaw and
tilt, close up and zoomed out, beside the storage ships and cutters; a .bat
lets Benjamin run it, and a page in a browser shows its pictures, redrawn
when data/machines.toml changes.

## Not in this round

Cutters, storage ships and ground units stay as they are; the voxel engine is
tried on haulers first. Finer cells than 1 m are not proposed (Benjamin's
cutters-only exception), but the voxel size is one number if he asks.
