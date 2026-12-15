# Haulers, round two: options (design proposal, 15 Dec 2026)

## What Benjamin asked

> "okay, haulers next. THey're so chunky they're almost unrecognizable when
> viewed up close. if we review the first iteration of the storage ships (not
> the procedurally generated ones) looked good for a "grimy pixelized" look at
> scale. Do a full run on the haulers next with the critics and let's get some
> options going. remember that we built the procgen viewer for rapid review."
> (Benjamin, 15 Dec 2026)

"The first iteration of the storage ships" is the storage drones' own
generator and painter, `game/src/storage.rs` (`design`, `paint`), unchanged
since the first import: dark plated boxes, 60 to 370 m long, of 1 m blocks,
each block's shade varied by a hash, a block at the bottom of a part a step
darker, seams of plating, the hold's ore packed behind a cage of struts in
bays, telltale lamps down the front and along the top, vents along the belly,
side pods or corner clamps, towers with a mast. The haulers today come from the
generated-machine engine of 13 Dec (`game/src/machines.rs`, `hauler_design`).

## The hauler today

`hauler_design`: about 22 to 28 blocks long and 8 to 10 high, in 1 m blocks
(the ground's grain; only cutters are finer, at 0.25 m, art-style.md §1). A
hold of `hauler_hold_cells` cells (the cutters' load at the swarm's
compression) behind a rim of strut and light plates; a head of 2 to 4 blocks
with 1 to 4 eye blocks and a horn of three bone blocks; 2 to 4 tail segments
two blocks long, tapering; two vents and a sagging cable under the belly; six
tentacles from sockets (the middle two long), drawn by `draw_hauler`; two
lamps. Turned in 16 steps (22.5 degrees), each step baked onto the grid.
Hovers `hauler_reach_down` over the ground; the fleet keeps docked haulers
`dock_gap_m` = 24 m apart ("a hauler's length clear between two",
data/economy.toml:83). At 0.1 m a pixel a block is 10 pixels: the panel in
out/critic-haulers/haulers-0.1mpp-now.png.

## Options

All keep: generated variants per body seed (identity organs plus free
organs), the cold-metal palette, per-block grime, no outlines, lights through
the light pass, one piece, 16 baked turns, the hold showing what it carries.

**A. Bigger, same grain ("storage-ship scale").** Keep 1 m blocks but build
the hauler about twice as long and high (roughly 45 to 60 m by 16 to 20 m),
so its organs get several blocks each: a hull of plates with seams and a
bottom-edge shadow as `storage.rs` paints them, the hold as ore behind a strut
cage in bays, telltale rows, belly vents, a head with a jaw line and eye
cluster, a jointed tail of vertebrae, tentacles of more segments. The art rule
stands unchanged. Costs: more blocks a hauler (about 4x); the screen would
draw them bigger than the simulation's spacing assumes (dock gap 24 m), unless
that number grows too (a gameplay number: Benjamin's call).

**B. Half-metre cells, same size.** Keep the hauler about 25 m long but draw
it in 0.5 m cells (a second exception to "everything in the ground's grain",
after cutters), its design regenerated at twice the cells a side so plates,
seams, rivets, eye sockets and vertebrae have room. Folded to whole-metre
blocks zoomed out, as cutters fold. Costs: about 4x the cells; a second
exception to the art rule (Benjamin's call).

**C. Quarter-metre cells, same size (the cutters' grain).** As B at 0.25 m:
the most detail (16x the cells of today), the same grain as the cutters it
serves. Costs: the most cells; closest to the cutters' look, so the two may
read as one family or blur together.

**D. Grain by zoom (detail when close).** 1 m blocks at every zoom where a
block is 4 pixels or fewer; closer than that, the same design drawn from a
finer layer (0.5 m) of plates, seams and rivets laid on the same silhouette.
Nothing moves when the layer changes: resolution only. Costs: two layers to
keep in step; a change of look on zooming.

## How the options would be reviewed

Each option as numbers in data/machines.toml (`hauler.cell_m`, `hauler.scale`
and the organ counts), drawn by the machine viewer (`machineview`, `--set`)
at 0.05, 0.1, 0.2, 0.4 and 1.5 m a pixel beside the storage ships and the
cutters, hovering, flying and turning.
