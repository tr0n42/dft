# Proposal: rubble that settles in bulk, grains that stop when slow (9 Dec 2026)

## What it replaces

Loose rubble settles in `Sim::settle` (src/units/sapper.rs, from about line
4030): each queued loose cell, one at a time, moves straight down, one cell
down a diagonal, or two over and one down (`REPOSE_FAR`, about 27 degrees).
A loose column over a gap is lifted out of the grid to fall as grains
(`pour_lift_run`, src/pour.rs), which land back in the grid when they come
to rest. Zoomed out (`detail > 1`) slopes also slump in blocks
(`slump_shown`) and a top cell can slide down a slope in one go.

## Part 1: slopes of loose rubble fail in bulk (talus relaxation)

A pass over the ground's top, column by column along the surface, near
anything settling (each tick, within a budget):

- A column's top is the first ground from above. Only loose rubble moves
  (`loose` set, rubble or scorched look); unbroken rock, melt, glass and
  liquids never do, so rock walls stand.
- Between two neighbouring columns, if the higher top stands more than the
  talus height over the lower (tan of the angle of repose, about 33 to 35
  degrees, times the distance; varied a few degrees by place, a fixed noise,
  so slopes aren't one even ramp), a share of the excess moves: at most a
  quarter of it each pass (larger shares oscillate), taken off the top of
  the high column and set on the top of the low one. Over the drop of a
  steep face, it moves several columns down at once.
- Cells moved keep their material (each cell is moved, none made or lost:
  the books balance cell by cell, as now).
- On screen the moved cells are shown sliding from where they were to where
  they land (the pour's drawing of falls, `Pour::show_fall`), so a heap
  slumps as a landslide, not by teleport.
- How far a collapsing heap runs out: by the lab scaling for granular
  column collapse (Lube et al. 2004, Lajeunesse et al. 2005): run-out about
  1.2 times its height for squat heaps, about 1.6 sqrt(aspect) for tall
  ones. Used to check the result and tune the share and the passes.

Sources: thermal erosion as used in terrain tools (Unity Terrain Tools,
World Machine; a talus angle; a moved share at most 0.25 for stability,
symbios-ground; amounts to each lower neighbour by its slope, CESCG 1997).

## Part 2: grains that stop when slow

A pouring grain (src/pour.rs) that has moved less than a cell over a set
time, or is slower than a set speed while resting on ground, is set back in
the grid where it is, as loose rubble (queued to settle). As falling-sand
games do (Noita; Cortex Command and Worms-style pixel terrain: a slow
"dynamic" pixel becomes "static" where it is).

## Part 3: readability rules for the cinematic critic

Added to `.claude/agents/critic-cinematic.md` as things to check, from VFX
practice: each beat's value, scale, silhouette and timing first; one focal
point, the brightest values kept for the blast's core; secondary motion
and follow-through not cut short; what stays after (scars, smoke, dust)
lasting long enough to read as consequence; damage readable in stages.

## Not changed

The crater's planned shape, what is thrown and how it flies, the dome,
the pour of a real collapse (a fall of more than a few cells), and the
ledger.
