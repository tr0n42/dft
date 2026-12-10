## Cinematic critic: the ion cannon's smoke, ejecta and the beam's light in its smoke (a6899af)

**Verdict:** pass with changes. The fluid plume is alive, and the 60 m beam's ground surge throws material sideways the way he asked. But the "flashlight through smoke" reads as blue paint around the beam, and the show ends as one tidy column.

**Grade:** real physics, never built. Physics settles the energy, the hole and the buoyant rise. I lead where it leaves things open: how the plume, the lightning, the light and the switch-off play, and the lever's movie end. How it is drawn is art's call.

### Findings
1. [major] **The light in the smoke is a flat decal shaped like a sleeve, not light.** In plume.rs:892-898 every lit block is replaced by a fixed ION colour, so the smoke's own shading is thrown away. In out/gif/r13-w60-frames/shot-012.00.png, box x 660-760, y 260-440, 1,602 of about 1,950 blue pixels are exactly (89,140,217). The light has two values, not a gradient, and has no shadow pockets. At 6 and 20 m it hugs the beam: in w20-frames/shot-018.00.png the blue runs 25-50 px (50-100 m) wide from y 100 to 420 around a beam about 5 px wide. That is what Benjamin ruled out: "without it looking like a fatter version of the beam itself" (9 Dec). It should fall off in steps from a source, with dark gaps where thick knots block it. See Challenge.
2. [major] **The aftermath goes back to a weather balloon.** By out/gif/r13-w6-end-frames/shot-028.00.png the lobes are gone and only one upright column about 150 px (300 m) wide is left. In w60-frames/shot-022.00.png the two flanking columns have merged into one cauliflower about 400 px wide. That breaks the 9 Dec rulings on a single tame column and on tidy plumes. From 23 to 28 s almost nothing happens (art-style §7, "consequence... holds events"). The added settling never shows as a collapse in these frames.
3. [major] **Rock caught in the smoke can't be seen.** Benjamin's chaos idea was material in the smoke "making it go in all kinds of directions" (9 Dec). In the 6 and 20 m columns at 14-18 s the only things inside or leaving the plume are 3-6 px orange sparks with dotted trails. No dark chunk punches through the plume's outline dragging smoke behind it. ion.rs:831 deliberately keeps the wakes "thin, faint". Dark slabs only show in the 60 m beam's glare at the mouth.
4. [major] **The widest beam leaves the weakest scar.** In w60-frames/shot-022.00.png the mouth is a shallow notch: by eye about 40 m wide and under 20 m deep (low confidence), next to a lava patch. Compare it with the glowing, lined shaft the 6 m beam leaves. Physics may be right about depth, but the biggest show has no matching scar. For a tool that will dig again and again (9 Dec), a wide beam needs a wide glassy bowl that reads.
5. [minor] **The pulse barely reads at the default width.** Mean brightness at the mouth, frame by frame: at 60 m it swings 127→154 every 0.8 s; at 6 m only 104→116. Over 20 s nothing builds: the frames at 10, 14 and 18 s are equally intense.
6. [minor] **The lightning lingers as a worm.** A bolt is lit for 0.07 + 0.08 s, but its light in the smoke fades over LIT_FADE_S 0.45 s. In r13-w6-end-frames 20.9-21.3 a thick blue worm stays on for five or more frames and is the brightest thing on screen. A bolt should snap: one or two frames, then gone.
7. [minor] [defers to art] **Horizontal stripes at the top of the column.** r13-w6-end-frames/shot-021.00.png, x 560-760, y 0-200: flat bands 15-20 px tall stacked like tiles. They probably come from the `over` shading rounded to 0.07 steps (plume.rs:866).
8. [minor] **The 6 and 20 m beams look alike:** a tall column with a lobe to the right. The 60 m beam's split columns and ground surge are the only clearly different look.

### Spectacle lever
- Go further toward 1: `ion_arcs` (a bolt on most pulses), `ion_plume`, `ion_lining` (the glass should read at every width).
- New parts:
  - **`ion_mouth_light`** (real 1, movie 2.5): how far up the mouth's light reaches and how hard it is cut into lit and shadow wedges.
  - **`ion_rock_rain`** (real 1, movie 3): how many dark chunks the plume carries and drops after switch-off. At 1, curtains of rock fall from its underside.
  - **`ion_rooster`** (real 1, movie 3): dust tails dragged by hero chunks, 3-5 blocks wide, tearing the plume's edge.
  - **`ion_collapse`** (real 1, movie 2): after switch-off the column's base slumps into a ground-hugging surge running both ways.
  - **`ion_bowl`** (sim): how wide a wide beam's glazed bowl is.

### Challenge
Make the mouth the lantern, not the beam. Benjamin asked for light "that emits through the heavy smoke after it makes impact". Light from the beam's whole length can only make a sleeve. Light from the strike point, cast upward and outward through the plume's base, makes rays of light: blocky lit wedges with dark wedges behind each thick knot. It changes as the gas churns, flares on each pulse, and is brightest low where the smoke is thickest. It can't be mistaken for the beam, it scales with width (a bigger mouth, a wider fan), and the 0.8 s pulse becomes a heartbeat he can see.

### What I'd need to see
- Frames from 0.9 to 2.5 s every 0.05 s: the first contact (not shown).
- Frames to 40 s for the 20 and 60 m beams: does the column collapse?
- Two seeds at the same settings: does it vary from shot to shot?
- The 60 m scar after it cools, in a close view at 1 m a pixel.

### Confidence
Medium-high. It rests on pixel counts, per-frame brightness measurements and the code paths named above. The scar depth is a by-eye estimate (low).
