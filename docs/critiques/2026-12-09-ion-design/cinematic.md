## Cinematic critic: the ion cannon (design proposal)

**Verdict:** rework. The proposal is a correct drilling simulation with no beats. It has no hit in the first second, it burrows at one steady rate, and the aftermath is just a fade. It also takes kinetic's downrange splash and antimatter's palette, so the weapon doesn't look like itself yet.

**Grade:** real physics, never built. Physics settles the energy, how fast it bores and what melts. I lead on the device: how it arrives, how it fires (steady or pulsed), how it shuts off and how it fails. On the lever, I lead on everything above 0.

### Findings
1. [blocking] **No impact beat.** The only arrival is "comes on after a short lead" (proposal.md:20-21), and section 7 says "steady, not a blast" (proposal.md:62-63). Nothing lands in the first second. The device needs its own anticipation and hit:
   - **Anticipation:** the air channel pre-ionises as a faint stepped column of blocks, about 1 s.
   - **Hit:** the beam front drops from sky to ground in a few frames. At first contact the open surface flashes to vapour and throws up a crown, and a ring of dust skirts out (the `Skirt` beat, explosion-rules.md:349).
   - **Settle:** only after the crown does the steady drilling start.
2. [major] **The splash leans the wrong way, which is kinetic's identity.** "The splash leaning downrange" (proposal.md:59) is the kinetic strike's `lean` (src/units/kinetic.rs:33, 184-187, 948). A beam carries almost no momentum: 1 TW / c is about 3 kN. So the vapour leaves along the shaft's own axis, back up toward the beam, and climbs the beam's own column. That is the look only this weapon can have, and it reads at any zoom.
3. [major] **The plume is undersold, and it is the body that reads.** 1 TW for 60 s is 60 TJ, about 14 kt of heat, let out as a steady 1 TW thermal. That is a pyrocumulus-class column kilometres high, the size of a nuclear stem. The proposal gives it "a glowing cloud" (proposal.md:72). At the viewing zoom a 4 m shaft is about one pixel. The tall vapour column climbing the beam is the "one body" the player sees (art-style.md §7), so draw it with `look::cloud` and a stem, scaled to the energy delivered so far.
4. [major] **The sweep and the steam are dropped from the toybox's own row.** The toybox lists "Sweeping: cuts a trench, with sprays of molten rock either side", "Steam" and "crackling glow at its foot" (destructive-toybox.md:76). The proposal's settings (P, w, T, angle) mostly give the same shaft bigger or deeper. A sweep is the one setting that gives a really different look: a glass-lined trench walking across the slice. Steam is the best mid-burrow event: when the beam reaches an aquifer or ice layer, a geyser gouts out of the mouth. That gives the aftermath events, not only things fading out (§7, "Consequence").
5. [major] **Steady drilling has no rhythm.** Boring at P / (E_v A) (proposal.md:30-31) is a flat line. Real keyhole drilling pulses: the vapour plug shields the beam, then blows out, then the beam bites again. The toybox already lists "duty cycle" as an upgrade (destructive-toybox.md:76). Make pulsed fire a setting: each pulse a thump, a flash at the foot and a gout out of the mouth. It is far more watchable on the fiftieth viewing.
6. [major] **Shut-off and payoff are a fade.** "The lining glows, then cools" (proposal.md:63) is all there is. Give the end its own beats:
   - **Pinch-off:** the beam is cut from the top down.
   - **Last belch:** the unpowered vapour plug gives one last gout out of the mouth.
   - **Melt drains:** the wall melt runs down into a glowing pool at the bottom and freezes into an obsidian plug.
   - **Glass rain:** beads fall as a dark glass sand that darkens the ground for hundreds of metres. That scar reads zoomed out, which a 2 m lining can't.

   Cut through soft or layered ground, the shaft shows a glass tube that changes colour with each layer, like a giant fulgurite. Show that off: it is the trophy.
7. [major] **Palette.** "ION or PLASMA-like" (proposal.md:72): PLASMA is antimatter's violet (look.rs:74; explosion-rules.md:255). The beam needs its own `ION` palette, roughly white, ice-blue, cyan, deep blue and slate. The "crackle" should be short branching arcs of blocks at least 2 blocks thick, never thin lines (art-style.md §1). How they are drawn is art's call.
8. [minor] **Shallow angles: say what happens.** At 10° the shaft runs just under the surface. Its thin roof should unroof into an open glass-lined gouge, uprange-lit. Today the proposal says only "elongated scar" (proposal.md:59).
9. [minor] [defers to science] **Lining thickness and cooling time.** A conduction melt layer is millimetres to centimetres thick, and a 2 m glass layer stays hot for weeks, not "seconds". Both are fine as visual accuracy, but put them on the lever honestly.

### The lever: parts to name (real, then movie)
- `ion_beam`: beam and sheath width and brightness, 1.0 to 2.5.
- `ion_precharge`: the anticipation column's length in seconds, 0.3 to 2.5 s.
- `ion_contact`: the first-contact crown and dust ring, 0.2 to 3.0. At 1 it ripples out several hundred metres.
- `ion_plume`: the vapour column's height and width, 1.0 to 1.8.
- `ion_spray`: melt droplets and rooster tails out of the mouth, 0.5 to 4.0 (sim).
- `ion_arcs`: crackle arcs at the foot and down the sheath, 0 to 12 a second.
- `ion_rumble`: shake while it's on, 0.2 to 2.0.
- `ion_glassrain`: how far the bead fall spreads, 1.0 to 2.0 (sim).
- `slow_motion` should also cover the contact frame.

### Challenge
Build the cannon as **a pulsed hammer-drill whose vapour climbs its own beam**. Each pulse is a small blast beat: a flash at the foot, a gout up the shaft, a ring of glass rain, then a slower settle back. The pulses stack into a growing cloud that rides the beam, and the duty cycle picks between a "chug" at low rates and a continuous "roar". This gives rhythm, an identity no other kind has, and an upgrade the toybox already lists. It costs the same physics, energy per pulse, so conservation is untouched.

### What I'd need to see
- The default P, w and T, and the viewing zoom in metres per pixel: does the shaft read at all?
- Films at 90°, 45° and 10°, plus one through a water or ice layer and one sweep. Lever 0, 0.35 and 1 for each.

### Confidence
Medium. This is a design-stage review with no footage. The energy and momentum sums (60 TJ, 3 kN) are mine and simple. How the rhythm and plume findings play out can only be settled on film.
