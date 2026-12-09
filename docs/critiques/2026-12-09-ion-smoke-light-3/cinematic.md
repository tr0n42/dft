## Cinematic critic: the ion cannon's plume, mouth ejecta and light through its smoke

**Verdict:** rework. The fork answers "bifurcated" literally, but the result is three balloons in a mirror-symmetric emblem. The width lever changes almost nothing in the show except the beam. The lit smoke is still a white tube around the beam. Very little material visibly blasts out.

**Grade:** real physics, never built. Science leads on what the beam's energy settles (depth, how much melts and vaporises). I lead where physics leaves it open: the plume's shape and motion, what is thrown, the beats and the lever's movie end. How it is drawn defers to art.

### Findings
1. [blocking] **Beam width barely changes the plume.** At 18 s the plume top sits at y=129-138 px in all four films (w3, w6, w20, w60). At 30 s its width at y=350 is 353-372 px at every width. A 20-fold change in width moves the plume by under 5%. Cause: the thermal size `r0` comes from pulse energy only (game/src/ion.rs:413). Width is one of the three controls in his 9 Dec levers ruling ("thicker and more intense... length of time"), so it must change the show. Fix: let width set the lobes' spread and the plume's base width (a wide beam heaves a broad, low, rolling plume; a narrow one a tall jet). Also let it set the blob size (`n`, ion.rs:429).
2. [major] **The widest beam leaves the smallest scar.** In w60 shot-030 there is no hole at all, only a lava skin about 60 m long (crop out/critic-tmp/cinematic-ion3/scar60.png). w20 leaves a slot about 110 m deep and w6 a shaft past the frame. That narrower is deeper is physics (toybox line 76, "focus (narrower is deeper)"), but the fattest, most impressive beam then pays off with a puddle. Give a wide beam its own payoff: a broad glazed bowl, a lava lake, a wider funnel (`MOUTH_DEEP_W` could scale the flare with width at the movie end, not only depth) [depth defers to science].
3. [major] **The lit smoke reads as a fatter beam, and white, not blue.** At w3 and w6 the lit band is 24-40 m wide with straight sides (bright pixels at rows 200-300 span 605-655, against a 2 px beam). Its pixels are near grey: (218,215,214), (168,164,162). His ask was "bright blue" and "without it looking like a fatter version of the beam". The cause is that lights are placed every other step only where the beam is inside a thermal (ion.rs:379), with reach 4w+60, so the lit shape is a band that follows the beam's own line. The additive catch (look.rs:453-455) also clips to white. Instead, place the lights so they don't trace the beam. Light the thick knots that sit off the axis, fading in steps into the side lobes. Keep the hue blue by capping each channel's gain rather than adding to white. Finally, send each pulse up the column as a lit band rising, so the light moves *along* the smoke rather than outlining the beam.
4. [major] **Too little ejecta to read.** Bright orange-red pixels in the sky number 50-290 of 550,000 (0.01-0.05%) across all films and times. 4-14 blobs a pulse (ion.rs:422) of 2-4 blocks each. Extending his 9 Dec ruling ("lots of material blasting out... outward ejection on the sides"): the sideways matter is now mostly *smoke*, not material.
5. [major] **The pattern repeats identically.** Every pulse makes one middle thermal, a left and right pair, and a ground pair every other pulse (ion.rs:433-451), all symmetric. The 30 s frame is an upside-down cone with two equal balls and a spike tapering into the mouth (scar crop w20-30big.png), and it reads as a tornado touching down. Under his 9 Dec ruling about watching it a hundred times, this needs variety: lobes that differ in count and side from pulse to pulse, a lean from the slope, and an occasional bigger burst.
6. [major] **No ending beat.** `IonEventKind::End => {}` (ion.rs:145). At switch-off the beam pinches out in 0.3 s and a stem fades. Extending the 26 Nov sapper ruling (an end is a sequence, not a switch): the shaft should exhale one last ring and spray of blobs. The glass lining should then glow down its whole depth and cool over seconds, which shows the player how deep it dug. That also fixes how poorly the glass reads now (w6 shot-030 shows only a dark 1-2 px line).

### Lever proposals
- `ion_plume`: at 1, it should also widen with beam width, not only grow 1.8x.
- `ion_spray`: put the blob *count* on it (movie 4x), not only their speed.
- New `ion_smoke_light`: real 0.5, movie 3. How far the off-axis knots catch the light and how strong the rising pulse band is.
- New `ion_burst`: real 0, movie 1. Every 4-7 pulses, a double-size pulse with a big lopsided lobe and a fan of blobs.
- New `ion_afterglow`: real 1 (a few seconds), movie 5. The shaft's lining glowing to its full depth after switch-off.
- New `ion_spatter`: real 1, movie 3. The share of crown matter thrown slow enough to land within about 150 m.

### Challenge
Replace the round side lobes with a **standing ejecta curtain**: a V-shaped fan of rock blocks and molten blobs streaming out of the mouth at the crown's 20-65° (src/units/ion.rs:426-433 already throws 45% of the core that way). Dust only peels off its edges. A slow share rains back as glassy spatter that builds a rim around the mouth, growing with time on target. That answers "material blasting out" and "turned to glass" with matter, not smoke. It gives the duration lever a visible payoff and leaves a scar that builds up with each use of a digging tool. The fan's opening angle and density could also scale with width, which answers finding 1.

### What I'd need to see
Frames at 1.0, 1.2 and 1.5 s (the contact) and 21.0-23 s (switch-off). A 0.1 s strip across two pulses to judge the light's rhythm. Each width at lever 1. Several beams back to back at the same width, to judge repetition.

### Confidence
Medium-high. Based on pixel measurements of all 16 full frames (crops in out/critic-tmp/cinematic-ion3/) and the code. Motion and pulsing are judged from code, not film.
