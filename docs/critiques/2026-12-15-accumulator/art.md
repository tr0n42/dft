## Art critic: the Accumulator and the energy storage ships (design proposal)

**Verdict:** pass with changes. The plan can be built, but as written it draws two outline circles, lights five colours at once, puts a marker over the world from orbit and copies a non-biomechanical ship.

**Grade:** Invented device, so spectacle decides what the devices are, and science decides the fuel and the ground. Art decides how it is all drawn: blocks, palettes, light, motion. I don't rule on burning fuel with no air **[defers to science]**.

### Findings
1. [blocking] **The torus and the accretion ring are outline circles, and a spinning ring breaks "never spin".** The proposal (proposal.md:38) puts both on the creature's back. The written rules forbid outline circles (art-style.md:15-17) and say "slow churn, never spin" (explosion-rules.md:259). Benjamin ruled out readable geometry like rings on 14 Dec. Instead, make each device an organ in the shell, from the mandate's own list (art-style.md:57-58): horn-like stacks, rounded vessels, ribs. Show the device's light only through the gaps between ribs, falling on the ribs through `fx::emit`. That extends his 9 Dec ruling that light on a medium shows in the medium's own blocks. If the black hole's disc shows at all, draw it edge-on as a straight, steady band at least 2 blocks thick (extending his 9 Dec beam ruling). Any motion is churn inside a fixed outline, never a shape turning.
2. [major] **Five glows at once is a Christmas tree, and held white breaks the white rule.** The rules allow one focus (art-style.md:117) and pure white only at the hottest instant (art-style.md:25-26). Keep to palettes the game already has:
   - furnace: `FIRE` low steps, as in `VENT_FLAME` (machines.rs:142), with `SOOT` smoke;
   - fission: a dull red-orange heat, the colour lava already glows (lava.rs:22), not an invented blue;
   - fusion: `FIRE`, no brighter than step 1;
   - antimatter: `PLASMA`, which is antimatter's by name (look.rs:72-82);
   - black hole: a `Metal::Dark` cavity.

   Any new colour goes into look.rs as a named palette, never hard-coded in the drawing code.
3. [major] **"Never less than a few pixels" puts a marker over the world.** A whole planet shows at about 37-55 m a pixel: 20-30 km radius (barren-world.toml:9, active-planetoid.toml:8) on a window about 1,080 px high (my assumption). At that zoom the 70 m body is honestly 1-2 blocks. Blowing it up to "a few pixels" is the icon Benjamin ruled out for the pretty view on 14 Dec. Draw the body at the ground's grain. Let it read from orbit through its glow pooled on the ground, like a flock's city glow (farview.rs:15-17), and through its smoke plume. Give the info view a block-built mark in the machine palette (farview.rs:21-23).
4. [major] **The furnace smoke is drawn at the wrong scale.** The wisps are cutter-sized (smoke/mod.rs:141). The 15 Dec ruling is to size an effect to what makes it. Stacks on a 70 m furnace need a plume several metres across at the mouth, in the fluid smoke and near-grey (12 Dec). The plume is also the best thing for reading it from orbit.
5. [major] **The legs would be thin lines.** The tripods' legs are paths 1-2 blocks thick (units.rs:857-877). Under a 25 m shell they would be spindly and read as light. Make them plated limbs about 5-7 blocks at the thigh, narrowing to 3, with bone knuckles and sinew. rig.rs is three-legged (rig.rs:4-5, `GaitSpec` arrays of 3), so it needs a four-legged gait with diagonal pairs. Big things read slow and heavy (10 Dec), so scale the footfall jolt down.
6. [major] **The view and the turning aren't settled.** A side-on walker clashes with the 15 Dec face-on ruling: "most of our creations will be from the front". Turn it three-quarters, within his 45°, with the maw and eyes toward the camera and the far legs one light step darker. Don't use `steady_angle`'s sixteenth-turn steps (machines.rs:424-446): one step jumps a 35 m half-body's ends about 13 m in a single frame. Ease its tilt continuously over seconds.
7. [major] **"Like the mass storage ships" copies the wrong things.** storage.rs has full-height straight strut bays and a mast one block wide (storage.rs:141-153, 166-168), and its own hard-coded colours (storage.rs:233-250). The tripods already carry a third copy of the metal colours (units.rs:723-746). Two of his rulings pull against each other here. On 10 Nov he had a gantry removed for being rigid. On 15 Dec he liked the storage ships' painted look. I read the 15 Dec ruling as being about the painting: per-block grain, shadowed lower edges, cargo behind a cage. So copy the painting, give the ships a biomechanical body, and take colours from `Metal` only. Light the cells one by one from the bottom up, ship by ship, each glimmering at its own pace (lights.rs:65-74). A whole bank dimming together with one fill number reads as a progress bar.
8. [minor] **Couriers and fitting.**
   - The fuel streams should be winding strands (14 Dec), not a straight line into the maw.
   - The rising cells should match the far view's hauler beads.
   - Devices not yet fitted should show as closed sockets in the shell.
   - A new device should be fitted in place by couriers wrapping the creature (extending the 15 Dec upgrade ruling).

### Challenge
**One heart, not five devices.** Give the Accumulator one reactor chamber. At each tier, couriers grow it into the next device in place. The old organs stay as dark, scarred stacks and go out. This settles several findings at once:
- **Focus:** one light, so one focus (art-style.md:117) and one palette on screen.
- **Blocks:** the whole 70 m back is there for the one organ. Split five ways it gets about 12 blocks each, and on 15 Dec a 25 m hauler was already "almost unrecognizable" up close.
- **Upgrades:** each upgrade becomes a sight in itself, with no clutter of devices at the top tier.
- **History:** its record shows in its scars.

### What I'd need to see
- Machine-viewer sheets of the Accumulator at 0.1, 0.4, 1.5 and 40 m a pixel, at each tier, over ground.
- A tape of its walk over a crater edge, at 1x and at 0.25x.
- Its far view at whole-planet zoom, pretty and info.
- An energy ship next to the mass ships at 0.1 and 0.25 m a pixel.

### Confidence
Medium. It rests on the written rules and rulings cited above, and on the code and viewer output (out/critic-tmp/art-accumulator/base/). Nothing has been drawn yet, so the scale figures are worked out from the proposal's sizes.
