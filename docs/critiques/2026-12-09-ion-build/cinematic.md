## Cinematic critic: the ion cannon (build)

**Verdict:** rework. The beam bores a clean, legible shaft, but there is no hit in the first second, the beam vanishes behind its own plume, the focus leaves the frame, and the scar is a hairline. It doesn't yet make you sit up.

**Grade:** real physics, never built. I lead on the device: how it arrives, how it pulses, how it looks and how it ends. Science holds the energy budget, the bore rate and the glass. Art decides how it's drawn.

### Findings
1. [blocking] **No impact beat.** In v90 at 0.05 s and 0.3 s there is only the faint precharge streak, then nothing at all: no flash, no crown, no dust ring (crop of v90-frames/shot-000.05 and shot-000.30, x 470-790). v40 at 0.3 s is the same. By 1 s a shaft about 20 m deep is already open, so the contact either fell between frames or was too small to see. The ion code fires sparks and a light at contact (game/src/ion.rs:71-75), but nothing triggers a shake, a screen flash or slow motion. A grep of game/src for ion events finds only drones.rs:1142/1722, and nothing goes to cine. For a 20 TW weapon, the headline moment falls flat.
2. [major] **The plume hides the beam.** The plume is drawn up the beam's own column (`back`, ion.rs:192-194), so from 1 s on the air part of the beam is a stack of orange FIRE puffs, then dust (v90 at 3, 6 and 19 s). The promised "blue-white beam with an ionised air sheath" (docs/destructive-toybox.md:76) shows only in the precharge and in the sweep film. The puffs sit about 9 m apart at about 9 m wide (ion.rs:189-195), so they read as a string of beads, not one column (art-style.md §7, "one body").
3. [major] **The focus leaves the frame.** The face passes the bottom of the frame between about 12 and 19 s (v90 sheet: at 12 s it is about 465 m down; the frame shows about 625 m at 1 m a pixel). The last third of the firing happens off screen. The camera should follow the face, or pull back as it goes deeper.
4. [major] **The scar is a hairline, and the glass doesn't read.** At 25 s the shaft is about 7-9 m wide and over 600 m long (crop v90-25shaft, 2x). It is one violet-black stripe, the same through tan, white and brown beds. The lining doesn't show against the open shaft, and you can't tell obsidian from silica glass. Benjamin asked to see "glass, obsidian, and other stuff, changing the material". At 2 m a pixel (the sheet) the shaft is 3-4 px.
5. [major] **No arc across the 20 s, and no ending.** From 3 to 19 s the only change is that the line gets longer. Switch-off is a 0.3 s pinch (PINCH_S, ion.rs:43), then a fade. There is no last gout, no slump, no glow dying.
6. [major] **Nothing nearby sells its power.** The tree about 30 m right of the mouth stands untouched through 50 s (v90). The beads land as a salt-and-pepper speckle over the hilltop (v90 at 19-50 s), not as a glassy apron or rim. There is no mouth crater at all.
7. [minor] **The variety is real for the sweep only.** v40 is v90 tilted. The sweep is truly different: a V trench, heaped beads, trees piled up, and a smoke bar along the beam's line at 40 s that reads well as "its path". At 20° that bar also reads as a missile's contrail [defers to art].
8. [minor] **The in-rock beam is a rigid white rule with orange edges** (v40 at 10-19.2 s). It's crisp, but it's a long straight bar [defers to art].

### Lever (toward 1)
- `ion_beam`: at 1, besides 2.5x the width, raise the air opacity cap from 0.75 to 1. The plume should never cover its core.
- `ion_contact`: wire a screen flash, a thump and the existing `slow_motion` part to Contact.
- New `ion_shake`: real 0.1, movie 2.5. A thump at contact and a rumble on each pulse.
- New `ion_mouth` (sim): at 1, the spall flares the top 3-4 widths into a funnel crater with a glass lip, three times the bore radius. This gives a mark you can see at any zoom.
- New `ion_heat_halo`: the rock round the face glows in FIRE blocks, out to 1 beam width at real and 5 at movie, cooling behind the face.
- New `ion_last_gout`: the switch-off breath. At 1, a geyser three times the plume's height, then a rain of glinting glass blocks.
- `ion_lining` at 4 cells: tint each bed's glass from its own rock, so the shaft reads as stripes of different glass.

### Challenge
Make the face a travelling incandescent head, not a line. It would be a melt pocket 3-5 widths across: white at its core, FIRE blocks round it, glowing through the rock as it goes down. Behind it, the shaft cools from orange to that bed's glass. At the end the pool drains to the bottom and freezes into a plug that glows and dims over 30 s. Physically it holds up: heat spreads round the face, and the design response lists the pool and plug as deferred. It fixes four findings at once. It gives one focus that reads at 2 m a pixel (a 25 m bulb is 12 px; a 6 m bore is 3), a camera target, a story over the 20 s, and an aftermath that is an event rather than a fade.

### What I'd need to see
- Frames every 0.05 s from -0.2 to 1.0 s (v90), to settle whether there is any contact beat.
- The same film at lever 1.
- The game's real viewing zoom for orbital weapons.
- A run at 2 TW and at 50 m wide, for variety.

### Confidence
Medium-high. It rests on frame crops (out/critic-tmp/cinematic-ion/v90-top.png, v40-top.png, sweep-top.png, v90-25shaft.png) and on reading game/src/ion.rs and src/units/ion.rs. The empty 0.3 s frames could be a film timing artefact, so finding 1's root cause is medium confidence.
