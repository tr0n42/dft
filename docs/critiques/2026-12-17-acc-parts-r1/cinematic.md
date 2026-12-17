## Cinematic critic: the Accumulator's parts engine, first build (round 1)

**Verdict:** pass with changes. The stills work: at 4 m a pixel each device reads at a glance by its hue and its window. But the engine is a set of loops that never set each other off, so the "connected systems" don't connect. The black hole's flows also run backwards.

**Grade:** invented device. So I lead on what the device does: its motion, its chain, its token. How it is drawn I leave to art. Lever 0 isn't in play.

What works: the firebox, grate, iris and bubble-chamber windows are now the focal point (designs-4mpp.png, every row). The vat level and ladder rungs show the charge.

### Findings
1. [major] **No chain of causes.** Every part runs on its own clock:
   - HotBlast cough, 6.5 s (acc_parts.rs:454)
   - valve, 7 s (:801)
   - stoves, 40-60 s (:950)
   - skip, 20 s (:966)
   - carousel, 9 s (:1006)
   - sling, 3-6 s (:1095)
   - Penning, 1.2 s (:1168)

   Only the ladder spark (:830) and half of the valve listen to the stamp. When the skip tips, the firebox doesn't flare and the stacks don't cough. Benjamin's ask (17 Dec, "connected systems ... rube Goldberg") and the director's cascade (direction.md:137) both need A to visibly cause B. As built it is wallpaper: on the 50th viewing it is a ticking clock with no moment in it (taste, 9 Dec: repetition needs rhythm). Fix: one conductor event launches the token, and each part fires when the token or its pulse arrives. The delay is route length over flow speed, and the whole chain runs in 1.5-3 s.
2. [major] **The black hole gives out instead of eating.**
   - The window's ribs are chevrons pointing up, and they climb at 2 m/s (:942-943; motion.png top row: the peaks are at the centre).
   - The front trunk carries Infall with `back` set (:340). But med_at already runs Infall backwards (:502), and the double negation sends the lumps up the cleft, away from the hole.
   - The infall runs at a constant 8 m/s; the 2→20 m/s speed-up was never built.
   - The sling's slug (:1097) never reaches the hole, never splits, and never lights the catcher.

   His device is appetite (taste, 17 Dec: "pull ... into it"). Fix: ribs bowed with their centres lowest, falling and speeding up toward the bottom; drop `back` on Infall routes; and the slug splits at the heart, half falling dull red, half flying up into the catcher.
3. [major] **The tokens are missing or too small to read.**
   - The skip, the only real token, is a 6 × 4 block car on 75% of furnace seeds (:253, :970). At 2 m a pixel that is 3 × 2 px. I couldn't find it in game-tier0 (not shown).
   - Fission has no pellet part at all.
   - The black hole's slug is 2 blocks, seen for 0.15 of each period.

   The director's "one big, readable token" (direction.md:34) is the show's star; as built it is an extra. It should be at least 10 × 8 m, on every seed, on a track that reads at 4 m a pixel.
4. [minor] **The flows blink instead of flowing.** The glass windows are 3 blocks every 10-16 m (:389, :403). The fusion bead (16 m spacing, 30 m/s, :481) sits in a window for about 0.05 s, 3 frames: a blink, with no direction. The hot blast at 6 m/s takes about 2 s between windows, too slow to link. To read as flow, a feature should show in consecutive windows 0.15-0.4 s apart. Either make the trunk windows 6 blocks, or tune each medium's speed to its window spacing.
5. [minor] **The same doorframe on every device.** The header, the two trunks at core+4 and the bridge (:338-341, :369-371) close the V of sky into a rectangle. It sits at the same place on 60% of seeds and on every fusion design (designs-2mpp, all five rows). The crown's silhouette is the first read, and Benjamin asked for it "less rectangular" (16 Dec). Let the bridge arc or step, and let the trunks' x come from the seed.
6. [minor] **Wake is a switch, not a sequence.** `running` turns every medium on at once (energy_art.rs:1299). The priming the director proposed (fill from the heart outward, one stall, then catch) is the machine's one-time entrance. The sapper ruling (26 Nov): an ending or a start is a sequence, not a switch.

**Spectacle lever.** None of the engine is on it (spectacle.rs:186-203). Proposed parts:
- `acc_flow`: at 1, windows every 6 m, beads two palette steps brighter, flow speed ×1.5.
- `acc_cascade`: at 0, a cascade only on charge events; at 1, on every stamp. The firebox throws sparks out of its window, the stacks cough a puff into the fluid smoke, the black hole's window ribs snap inward.
- `acc_token`: the token's size, ×1 to ×1.6.

### Challenge
**Make the footfall the conductor.** The walker is slow, and each stamp already carries weight. Move the token one stage per stamp: picked up, lifted, carried over the bridge, dropped. On the chain's last step (4-6 stamps, seed-dependent) comes the payoff: the window flares, the ladder erects, the pods flash, the stacks cough. This brings the walk and the machine into one rhythm. It also gives anticipation the player can count ("two more steps"), payoffs spaced over time, and variety from each seed's chain length and order. It costs nothing, since since_stamp is already in Ctx. It extends his 9 Dec ruling on rhythm under repetition and his spotter ruling on anticipation.

### What I'd need to see
- A tape of each device at 1 m a pixel: 30 s at 1×, plus 6 s at 0.25× around a stamp.
- A furnace seed with the skip, filmed through one tip.
- The black hole at 0.25×, to confirm which way the flows run.

### Confidence
Medium. The timing and direction findings come from the code and agree with motion.png. My judgement of the motion itself rests on three stills 0.8 s apart and no film.

### Questions for the director
1. What is fission's token, and what size should each token be to read at 2 m a pixel? Should it travel on an exposed track the eye can follow?
2. The black hole: should every conduit on it run toward the hole, with only the catcher line running out? And should the window's ribs be drawn as bows with their centres lowest?

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\acc_parts.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\energy_art.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-acc-parts-r1\motion.png, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-acc-parts-r1\z00.png, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-acc-parts-r1\z41.png
