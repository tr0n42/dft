## Cinematic critic: Antimatter charges, buried and on the ground

**Verdict:** rework. The surface shot's first 0.8 s is the best opening in the toybox. But the buried shot has no headline moment, looks like a buried nuke at both lever ends, and both shots give up after about 3 s.

**Grade:** Real physics, never built. Science leads on energy, crater size and what glows and why: underground, rock vapour glows by its temperature, so orange is defensible at lever 0. Spectacle leads on the device (the failing trap) and on everything above lever 0. Art decides how it is drawn.

### Findings
1. [blocking] **The buried charge has no first moment.** At lever 0, 0.02 s shows nothing at all. At 0.1 s there is one flat orange rectangle, about 15 × 12 m, at the charge (b0-000.10 crop at 0.6 m a pixel). At lever 1 it is worse: at 0.02 s only a beige outline ring about 78 m across, and at 0.1 s nothing whatever. docs/explosion-sequence.md:872-873 promises "a white-violet flash", and drones.rs:1155-1161 sets the flash to 0 for any buried charge. Fix: wire `buried_glow` (spectacle-lever.md:73 already names it: real 0, movie 1.5) as a burst of lilac-white blocks filling the cavity's open cells for 0 to 0.15 s, with violet light reaching the 3 m skin of the nearest rock faces, plus a hard thump of shake.
2. [major] **Buried antimatter is a buried nuke.** cine.rs:113 and :133 give antimatter the same `hot` value as nuclear, which draws in `FIRE` (cine.rs:479, :641) with orange light [255,190,110] (cine.rs:487). The 2 s and 5 s frames at both levers are orange fire, and at lever 1 there are orange curtains and flames. The orange lava flow already on the hillside blurs it further. Orange at lever 0 defers to science, but at lever 1 nothing violet survives. New part **`plasma_tint`**: no change up to 0.35; above it, Cavity, Jets and the crater's fill blend from `FIRE` to `PLASMA` and the light turns lilac, fully `PLASMA` at 1.
3. [major] **The anticipation beat never plays.** The trap failing (antimatter.rs:268-324) is the only part where the device leads, and it is dead code. `PRELUDE` is never set to `Some` anywhere in game/src; blast.rs:182 only clears it. The -0.5 s frames show nothing at the charge. Wire it to every antimatter charge, including the swarm's. It also needs redrawing: today it is a smooth `disc` and a 2-pixel `line` rim (:301, :306), which breaks the art rules [defers to art].
4. [major] **The aftermath is dead from 3 s.** On the surface, the core rises away and is gone by 5 s. Antimatter gets no Mushroom and no condensation shell (cine.rs:165, :189). The NO2 haze is a smooth disc at 0.16 alpha (antimatter.rs:239-246) and cannot be seen in the 5, 10 or 20 s frames. What remains is two near-twin tan puffs, about 230 m and 270 m wide (at 2 m a pixel) with their tops within 5 pixels of each other, either side of an empty ground zero. That reads as two events, against the "one explosion, never a mirror image" rule (explosion-rules.md:293-301). The 5 to 20 s frames at lever 1 are the same as at lever 0: the movie end adds nothing after 2 s, and antimatter.rs:79 caps the glow's life at today's 3 s even at 1.
5. [major] **The scar does not read as a crater.** Surface 100 kt, 20 s: the hilltop is lowered about 30 to 40 m into a jagged sawtooth, with a rubble spire about 90 m tall some 110 m from ground zero. Buried 10 kt, 20 s: two rubble horns (about 36 m tall at lever 0, about 70 m at lever 1) either side of a V notch, and a tree crown floating in the sky at lever 1. There is no bowl, no rim and nothing marks ground zero. The crater's size defers to science (it is promised at twice a nuclear one's); that you can't see it is the readability failure.
6. [minor] **What lever 1 adds looks cheap, and the lightning isn't on the lever.** The needles are a starburst of 1-pixel streaks that reads as a lens flare (s1 at 0.1 s), and the buried shock ring is an outline circle [art]. The lightning (antimatter.rs:100), the camera speckle and the ground's skin don't move with the lever.
7. [major] **Parts for the lever:**
   - **`glow_life`**: split it from `fireball_life` and drop the `.min(1.0)` cap, so it reaches 2x (6 s) at 1, with a slower shrink-in.
   - **`lightning`**: at 1, 2.5x the bolts, lasting the whole glow, each strike kicking a burst of dust blocks off the ground at its foot.
   - **`haze`**: real 1, movie 3. A rust-brown band of blocks over the site at up to about 0.45 alpha.
   - **`ion_column`** (new): at 1, the rising core leaves a column of violet blocks fading to brown for 20 s, so the middle stays marked. Nothing at 0.
   - **`plasma_tint`** and **`buried_glow`**: as in findings 2 and 1.

Already good: the surface frames from 0.02 to 0.8 s. The whole frame washes lilac, then a ragged violet glow with lightning striking up into it; that is unmistakable. The core rising away at 2 s is a good exit beat. It just has nothing to hand over to.

### Challenge
Make the **scar** carry the identity, with a part **`scar_glass`**. In an idle game the player sees craters a thousand times more often than blasts, and the scar is the one thing every depth, yield and lever position shares. Today an antimatter crater, buried or on the ground, can't be told from any other kind's. At 0 it would show whatever science says flash-melted rock looks like. At 1 the crater's lining glows lilac-white glass, cooling over about 60 s through violet to a deep plum, cell by cell with rule 11's dithered fade. It is blocky by nature, because it is just a tint on the ground's own cells. It would also fix the buried shot's identity at every lever above today's without fighting the science over what glows. And a planet pitted with plum-glassed bowls would tell a story the player could read from orbit.

### What I'd need to see
- A film with the prelude wired.
- The anti-air-100kt film (review.sh:33 makes it, but it wasn't given).
- Buried at 1 kt and 1 Mt, to judge whether the yield gives looks that are really different.
- A buried nuclear 10 kt film at the same depth and view, to show the two side by side.
- Tail sheets (30 to 160 s) for both antimatter shots; none were given.
- Frames at 0.05 s and 0.2 s for the buried shot.

### Confidence
Medium-high. It rests on the full-size frames (cropped and measured) and on code I read directly. I didn't identify what draws the twin puffs, and I couldn't judge the order of the buried blast's first 0.3 s between sampled frames.
