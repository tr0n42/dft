# Response: the Accumulator's variety and its parts engine (17 Dec 2026)

Benjamin picked the director's recommendation, the Circuit with each device's token (choice.md). Built as
game/src/acc_parts.rs (first pass): a build sheet (seed, device, part levels), mounts on the chassis (A the cell window,
B and F the outer flanks, D the crown, E the V of sky, G face panels, H the header, I the pod column), a shared library
(pump bulb, vat, gas globe, valve wheel, gauges, fins, hatch, capacitor ladder) and each device's own parts (furnace:
firebox window with copper tuyeres, hot-blast stoves swapping, a skip on its rail; fission: square-hole grate with pump
bulbs, steam-generator capsules, pressurizer, fuel carousel; fusion: iris porthole, neutral-beam injectors or a coldbox,
a beamline of ring magnets; antimatter: bubble-chamber window, trap train, calorimeter slabs, the decelerator horseshoe;
black hole: dark glass with bowing ION ribs, a Penrose sling, a catcher horn), a router laying sunk conduits (Dark
border, Sinew body, bone clamps, knuckles at turns, sight glass) and each device's media in the glass (furnace hot blast
surging on the cough and top gas; fission beads at random; fusion's stream; antimatter's indexing bottles and fading
heat; the black hole's infall and out-slugs; the lamp colour to the ladder). Still blocks baked once per design.

## Art
1. One chassis: **accepted** (parts on mounts per device and seed). The seed test (six seeds of one device) is to do.
2. Colour as outlines: **accepted**: the lit plate lips gone (fusion, antimatter); colour only in glass, windows, parts.
3. The cell a box: **accepted**: each device's window.
4. Long rigid bars: **accepted for the new conduits** (clamps at most every 12 m, knuckles); fission's rods' collars are
   to do.
5. Photon ring: **accepted, to do** (the director: a broken FIRE 1 arc).
6. Fusion arch: **partly**: the beamline of ring magnets over the V; the arch itself still to thicken.
7. Hold fuel colour: **to do** (the media take a fuel colour; the ground's is not passed yet).

## Cinematic
1. The cell hides the device: **accepted** (windows). 2. Tint swap: accepted (as art 2). 3. Six designs one machine:
accepted, the seed test to do. 4. Identity at the bottom: accepted (parts on the flanks, the window, the conduits up the
body). 5. `acc_drips` now sparks: **to do** (rename). Lever parts `acc_flow`, `acc_spill`: to do. Tokens: the skip is
built; the others are drawn as their media's motion for now (bottles, slugs, beads); a token's full chain (the cascade
on the stamp) is to do.

## Performance
1. The 50 ms build: **accepted**: only the drawn turn is baked (a4c3f8c); building in the background is to do.
2. Recolouring every cell: **accepted for the new parts** (baked); the chassis and legs still per frame: to do.
3. The legs' overdraw: to do. 4. Per-frame repeats: to do. 5. Parts as smoke sources: **accepted**: parts name no Vent
blocks; smoke and fire come only from the stacks' mouths. 6. Vertex volume: to do.

## Game flow
Hooks 1 (a build sheet as the generator's input and cache key: **accepted**, `Sheet`), 2 (stable slots: **accepted** in
form: mounts fixed per design; levels not wired yet), 3 (parts tagged by device: **accepted**, the recipe per device),
4 (the heart ignores the seed: to do), 5 (ranges for device stacks: to do). Ideas: to docs/design/upgrade-ideas.md.
