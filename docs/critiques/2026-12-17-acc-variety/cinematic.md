## Cinematic critic: the Accumulator's five devices, chassis variety and a generator for it

**Verdict:** rework. The five hearts are now five different machines. But most of the walker is the same grey tower on all five, and the most-seen part of it, the dark box in the middle, is identical in every tier. What Benjamin asked for (different technology coursing through the outside of each one) isn't there yet.

**Grade:** invented device. That puts me in charge of what the device is and does. Art decides how it's drawn, and science keeps the ground and the mass books.

### Findings
1. [blocking] **The holding cell hides the device and breaks parity.** energy_art.rs:1252-1265 draws an opaque near-black box, 42 × 42 m, at the front centre of every tier. It covers the core's lit mouth (the bottom 18 m of the core, energy_art.rs:328-336) and the black hole's tidal teeth (acc_devices.rs:419-426), which is why no teeth show in the black hole crop.
   - The machine viewer doesn't draw the box. Its six-design sheet (out/critic-tmp/cinematic-acc-variety/designs.png) shows each mouth as the brightest thing on the chassis: furnace flames, the black hole's deep blue. The game hides it (all-tiers.png).
   - So the eye's first stop is the same black rectangle five times, and the viewer and the game disagree. That breaks his parity rule (taste, 17 Dec).
   - Fix: make the cell each device's window. Give it a device-specific grate or hatch and put the core's mouth inside it, lit.
2. [major] **The outside is a tint swap on stripes.** `skin()` (acc_devices.rs:338-431) only recolours the plate-band lips and seams. The only other chassis change is the stack group on the rear shoulder (energy_art.rs:453-581), about 30-44 m on a machine roughly 250 m tall.
   - I measured the lobes and core of all-tiers.png. Lit, saturated pixels (saturation over 0.35, value over 0.35): furnace 1.1%, fission 0.8%, fusion 3.7%, antimatter 5.4%, black hole 0.9%, each in only 2 hue groups (twelfths of the colour wheel).
   - The mockup's machines (mockup-foundry-zoom.png, machine pixels only) come out at 8-21% in 6-9 hue groups.
   - That gap is the blandness he names. It is direction.md's habit 16 coming back onto the body.
3. [major] **Six designs, one machine.** The seed moves the lobe width (32-36 m), front-lobe height (88-96 m), band spacing, the maw, the mast, and 2-3 chimneys (data/machines.toml [accumulator]). In designs.png the six can't be told apart at a glance. No piece is ever added, left out or moved to another place. An engine that only nudges sizes won't carry to other units.
4. [major] **The identity sits in a 30-35 m heart at the bottom.** At 1 m a pixel (sheet3.png) the antimatter heart is a small ring, and the fusion arch is the only silhouette change on that machine.
   - Measured in arch.png, the arch is 3-4 pixels at 0.5 m a pixel, so 2 blocks, 1.5-2 m. From any real distance it is a hair. [line width defers to art]
5. [minor] **The `acc_drips` lever part now drives sparks.** It is read at acc_devices.rs:633-637, and the furnace no longer drips. Rename it, or re-anchor it on what is drawn now.

### The engine (design stage)
Take the mockup's mechanics: `claim`/`roomFor`, grafts each with its own salt, `wpick` by planet class.
- **Sockets on the chassis:** shoulder deck, lobe flanks (one panel slot per band), crown, the V of sky, the cell, collar ring, hips.
- **Two libraries.** A shared one (pods, eyes, gauges, cable bundles, antennae, the planet-weighted grafts) and one per device.
- **Rule for each device library:** at least one part that changes the outline (20 m or more), two panels with a lit window (5-15 m), and one moving part tied to the beat or the stamp. Examples:
  - furnace: bellows and coal hoppers;
  - fission: coolant loops with sight glasses and a grid of rod caps;
  - fusion: D-shaped coils standing proud of the lobes, which replace its bands;
  - antimatter: racks of trap bottles;
  - black hole: emitter pylons, with cables pulled tight toward the hole.
- **Test for seed variety:** at 1 m a pixel, can a stranger pair up six seeds?

### Spectacle lever
- `acc_arches`: at 1, the crown arch is a 5-block ribbon with a bright core.
- New `acc_flow` (see the challenge): at 0, a faint glow in the sight glasses; at 1, every conduit lit, pulses twice as long, light spilling onto the next plate.
- New `acc_spill`: how much of the device's colour washes the lobes' undersides; at 1, the lower third of each lobe is lit in the device's palette.

### Challenge
**One set of veins, five kinds of flow.** He says the internal piping can stay the same between seeds. So route one conduit network over the outside of the lobes, from the cell up to the pods and stacks, the same in every tier and exposed like the mockup's veins. Tell the device apart by how things move through it:
- furnace: glowing clots that crawl and stall;
- fission: a steady green stream with spikes;
- fusion: smooth pink pulses running round closed loops that never end;
- antimatter: single violet packets with gaps, each flashing as it arrives;
- black hole: the flow reversed, running down into the hole, the conduits darkening toward it.

Motion reads from far away, where shapes fail. It's cheap (the `pulse()` path along the duct at energy_art.rs:1139 already does it). It makes the heart feed the whole body instead of hanging under it as an ornament. And "a unit's job shown as a flow through shared plumbing" carries over to haulers and refineries.

### What I'd need to see
- PNG frames (not GIFs) at 1, 2 and 8 m a pixel. The GIFs wash out pink and green, so I couldn't judge colour at a distance.
- Six seeds at one device in the game, not the viewer.
- The cell drawn with the mouth lit.

### Confidence
- High on findings 1-3: code and measurements.
- Medium on the engine and the flows: they are proposals, nothing is rendered.

Note: my first viewer run went to its default folder, out/machines/, which is git-ignored, before I gave it `--out`. Everything else is in out/critic-tmp/cinematic-acc-variety/.

### Questions for the director
1. Should the cell show each device in cutaway, or be a hatch with a window unique to each device? Which keeps the lobes' quiet dark areas?
2. Should the veins lie on top of the band lips or be sunk into channels? Can the five flows stay apart at 2 m a pixel within the palettes?
