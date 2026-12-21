## Art critic: energy storage ships, five layered cell fluids, insect cosmetics (build)

**Verdict:** rework. The fluid has turned into the "pride flag" the director warned against, the tortoise kit is drawn as a hollow outline ellipse, and the ships turn by flattening like a playing card.

**Grade:** invented device. Spectacle decides what the ship and its fluids are. Art decides how they are drawn: blocks, palettes, light, motion, the biomechanical mandate, and style choices 1-9 in docs/art-direction/2026-12-20-energy-ships/direction.md.

The good parts: everything sits on the block grid (5 px blocks at 0.2 m a pixel, 2 px at 0.5). The fluid colours are the palette steps (FIRE 4/5, CRIT, HALO, PLASMA match look.rs exactly). Light goes through `fx::emit` (eships.rs:925). The Hercules horn meets choice 2 (10 blocks at the root, 4 at the tip, measured in kits-0.2mpp).

### Findings
1. **[blocking] The tortoise flange is an outline ellipse floating off the body.** eships.rs:640-650 fills only the cells where 0.72 < e <= 1, which gives a hollow ring. In kits-0.5mpp.png (crop tort.png) there is a black gap between the ring and the hull on top and underneath. That breaks two rules: "no outline circles" and "one contiguous piece" (art-style.md:15-17, 27-28). The director asked for a solid shield flange at half opacity with the head *hidden under it* (direction.md, kit 6). Here the head is drawn in front of it.
2. **[major] The layers read as a pastel rainbow: the director's "pride flag".** Column sums in kits-0.5mpp.png, plain ship, x=300: fission is 1 meniscus block plus 2 "under" blocks and **no body block at all**; fusion and antimatter are each 3 lit blocks of 4. At these thicknesses choice 4 ("No layer at rest carries more than 3 lit rows") lights almost the whole layer. Combined with the pale `under` colours (255,168,219) and (189,163,255) (eships.rs:71,73), each kind is mostly its lightest two colours. game-layers-0.6mpp/t+000000.017.jpg (crop L0z.png) shows candy stripes with patches of white. Fix: tie the lit rows to the layer's thickness (meniscus only under 6 blocks, `under` only when the body keeps at least half the layer), so the dark body steps carry the colour.
3. **[major] The energy ramp doesn't climb.** Pink and lilac read softer than the orange above them. The top of the scale, singularity, is 2 px at 0.5 m a pixel (an ION rim over one block of (8,8,13)) and disappears. Benjamin, 20 Dec: "the cell kinds must step up in energy visibly" (taste/art.md:307).
4. **[major] The turn is a flattened flip and pops at its midpoint.** eships.rs:883-885 scales the length by cos(), clamped to ±0.12, then jumps from -0.12 to +0.12. turn.png (frames 10.5-15 s) shows the ship squashing to a sliver and flipping like a card. Two rulings cover this: "every machine is a 3D block model" (15 Dec), and turns should yaw up to 45° (15 Dec haulers). It also breaks "nothing pops".
5. **[major] Flat panels, not biomechanical.** Accent plates (wing cases, the bombardier's body, the Hercules case colour) get no per-block grain: eships.rs:683 never uses `gr` for `C::Acc`. Plain kit wing cases measure luminance 81, standard deviation 0.0, against 4.9 on the plain armour. The glass is one flat (28,30,32) across the whole window. There are no ribs, no sagging sinew, no eye clusters. Legs are two straight rods each. Every hull is a flat side profile with a single row of light/shadow per edge. "Plain panels and rods reads as awful" (15 Dec). The joints across a dark window read as cage bars.
6. **[major] The exotic layers leave no mark on the hull.** Choice 9 and standing E7 (style-choices.md) call for scorch and stretched plates beside the fusion, antimatter and singularity bands, plus keeper emitters while those layers are present. Searching eships.rs for keeper or scorch finds nothing, and none of the pictures show any.
7. **[minor] The light makes a checkerboard disc in space.** One `emit` at the middle of the tank with radius 0.6×length (eships.rs:925) lights an even 5 px checker (luminance 20 against 9) all round the ship, including above the opaque back plates (L0.png). It reads as a pasted halo. The light should leave from the window side.
8. **[minor] Three kits don't read as their insect.** The stag's two mandibles, offset only 2 blocks (eships.rs:549-555), merge into one brown club with no visible tine (stag02.png). The firefly's lantern is one bone row (eships.rs:633-637) that can't be seen, and its "hood" is a rod. The bombardier's wing cases are orange, not blue-black.
9. **[minor] Colours are copied as literals and fades are smooth.** The palette values are retyped in eships.rs:65-75 instead of taken from `look::FIRE` and the others. The wall flash and mote fades use continuous `mixc` (eships.rs:1240, 1260), which makes colours between the steps.

### Challenge
Drop the flank-long sight-glass and show the fluid only through **one swollen window per segment between overlapping plates** (the honeypot replete's islands, used on every kit). Each window would be a few blocks tall, so the five kinds would show as one strong colour at the meniscus over a dark body, not five stripes. The plates would supply the carapace that finding 5 is missing. It would also deal with "specimen jar", the director's first default, which this build still is.

### What I'd need to see
- A frame-by-frame tape at 60 fps of a ship banking slowly round the planet. `Raster::new` takes a continuous angle (machines.rs:514), and stills can't show whether blocks reshuffle every frame (20 Dec ruling).
- A ship actually growing a segment.
- A courier docking.
- A singularity jet.

### Confidence
Medium-high. It rests on pixel sums from kits-0.5/0.2mpp.png and the layer frames, plus the code lines cited. Motion is judged only from frames 0.5 s apart.

### Questions for the director
1. Fluid values: should the lit cap scale with layer thickness, or should the `under` step be a darker palette step, so thin layers still show their dark body (kits-0.5mpp plain ship, x=300)?
2. How should singularity read as the *most* energetic at 0.5 m a pixel when it is a 2-block black band?
3. Turning: a 3D yaw of the block model up to 45° (like the haulers), or a different move that never shows the ship edge-on?
4. Tortoise flange: solid at half opacity with grain, or ribbed plates fanning out from the body (the beetle's real reticulated shield)?
