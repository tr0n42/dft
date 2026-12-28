## Cinematic critic: the whole unit set (12 new units, Normal / Elite / Overclocked)

**Verdict:** pass with changes for the set, but three units need rework: the Fracker (its aftermath), the Maw (nothing reads as a bench) and Helios (unreadable). The Phage, the Eater, the Dowser's sweep and the Fracker's spreading underground deliver. Three units fall flat at the moment they exist for: the Fracker's blast stays underground and leaves a grey box of smoke, the Maw's pass, and the Helios flock.

**Grade:** invented device (the brief, citing docs/destructive-toybox.md). Science leads on the ground and the chemistry. I lead on what each device does and how its work is staged: its beats, its payoff, its sequence. How things are drawn is art's call; findings of that kind are marked [defers to art].

I measured with each take's m-a-pixel figure (evidence/commands.txt). Frames come from the strips and from my own extractions of the webps (out/critic-tmp/cinematic-unit-set/).

### Findings, by unit

**Fracker** (fracker-normal.webp, 0.15 m/px)
1. [blocking] **The aftermath is a flat grey slab.** From frame 209 the smoke is one uniform dark rectangle across the frame. Its top edge is ruler-straight and so is its right edge (frames 280 and 350; out/critic-tmp/cinematic-unit-set/fr280.png). The Elite take shows it again (frames 249-435). The OC take's smoke is properly fluid and shaped (frames 412-468), so the slab is a fault, not the style. Right now the aftermath reads as a dimmed box. Fix that first.
2. [major] **The blast never breaks the surface.** The fire does run outward along the tentacles: one centre burst at frame 207, then along the lines by 211-213. That is good. But it all stays below the ground line. Apart from one orange chunk (frame 210), nothing is thrown and no ridge rises. The surface at frame 280 is at the same height as at frame 140. Benjamin's spec is "an explosion that churns the ground up around the tentacles". His 9 Dec ruling (material out sideways, not a tame column) applies by extension. What's needed: a curtain of rubble and dust rising along each tentacle line, 5-15 m high at the default look, ridges that heave and slump, and spoil thrown sideways off each line. The director's far read ("a branching tree of dust curtains") is absent.
3. [minor] **The held beat is short.** The tentacles glow yellow for about 0.6 s (frames 199-205); the direction asks for 1 s. Building the menace is the point (9 Dec, the spotter). Hold it longer and let it swell: a pulse that quickens, the ground over each tentacle lifting 1 block just before the fuse.

**Tiller** (0.07 m/px)
1. [major] **Filmed too close to judge the creature.** At 0.07 m/px, the 15-25 m spoil throw lands 210-360 px behind the unit, mostly off frame. So the spoil arc, the landing, and the "ruts and hummocks" it leaves are all not shown. What is shown is promising: clumps flung upward and the head bobbing (frames 30-60, out/critic-tmp/cinematic-unit-set/tillerdig.png). But the 28 Dec ruling ("dig and toss material around like a creature") is judged at play zoom and over repetition. I need a 2-minute film at about 1 m/px.
2. [major] **Its spectacle part is off the lever.** The throw uses `spectacle_tiller` as a bare multiplier, default 1.0 (src/units/rig_tiller.rs:94), and the Eater does the same (src/units/rig_eater.rs:137). Neither is in `PARTS` (src/spectacle.rs:96), so the master lever never moves them. Their meaning also clashes with docs/spectacle-lever.md, where `spectacle_<part>` is a 0-1 lever position. Someone who sets it to 0.35 to mean "today's look" would cut the throw to 0.35x. Put both into `PARTS` with real and movie anchors.
3. [minor] **OC takes no visible risk in 8 s.** The OC clip is 80 frames, but the surges come at gaps of 4-15 s, so none can be confirmed. The TEMPER bloom covers about 18 x 8 m of a 28 m hull (tiller-oc, frames 11-79) and reads as a purple paint splash, not heat [defers to art].

**Express couriers** (0.5 m/px)
1. [major] **The two-way read is missing.** The direction promises a dark spiral funnel coming down and a fat column the colour of ore going up. The film shows one dotted column of grey blobs (express-normal.png). Nothing distinguishes down from up, and no corkscrew can be seen. At 6-8 px the couriers read as tumbling rubble, not darts, and they get lost against the nebula behind them. Benjamin's 14 Dec ruling (descents wind as a whirlpool, not a line) needs extending here: the down-funnel must visibly wind, and the loaded climb must be slower, denser and a different value.
2. [major] **THROAT barely differs from Normal.** The OC mouth is a dark V about 28 m wide over the hub (out/critic-tmp/cinematic-unit-set/expoc.png). It never reads as a mouth inhaling strays, and the OC strip looks like the Normal one. The 28 Dec ruling (the OC cost must be seen) is not met.
3. [minor] **"The queue melting" is not shown.** The director's own idea for the critic, the jam clearing as the stream arrives, is the payoff. The film never shows the waiting batches before and after.

**Dowser** (0.38 m/px)
1. [major] **The slam lands with nothing.** The rear-up is good: about 1.2 s with the anvil high (frames 88-100). Then it drops in 0.3 s and raises 2-3 white pixels of dust (frames 103-109). No ground jolt or dust curtain is visible along the front (out/critic-tmp/cinematic-unit-set/dowser-slamc.png). The 18 Dec ruling (a stamp's weight is shown by what it throws) applies by extension: dust should leap from the surface along the front as it travels outward.
2. [minor] **The fog edge is a thin glowing outline.** The reveal is a smooth bowl with a soft pale rim line (dowser-normal, frames 103-256), which is habit 30 in effect [defers to art]. As spectacle, the sweep is the best part of the unit, and ECHO lifting the whole fog (dowser-oc, frames 171-228) is a genuine sit-up moment.
3. [minor] **The climax hitches.** The OC take's frame time peaks at 132.5 ms (frame-times.txt), probably at ECHO. A hitch on the payoff reads as lag. Either remove it or stage it as a deliberate held frame (see the lever proposals).

**Tender** (0.15 m/px)
1. [major] **The mites are not seen at work.** One weld spark shows at the belly (frame 88; out/critic-tmp/cinematic-unit-set/tender88.png). No mite is seen hopping out to a cutter, even though at this scale a 2x1 mite would be 13 x 7 px. Benjamin's spec is "tiny repair drones that fix and refuel cutters with small lasers". Those drones are the show and they are missing.
2. [minor] **No before and after.** A damaged cutter coming in smoking and leaving clean would be the payoff, and it is not shown. SURGEON's failed grafts (falling cutters) are not shown in the 12 s OC clip either.
3. [minor] **The bright green belly sacs read as "healing"**, and the hull is mid-grey [defers to art].

**Siphon** (0.22 m/px)
1. [major] **The sea doesn't answer.** The peristalsis bulges read well. But the water only gets 1-2-block notches at the tip (frames 51 and 102), and the abdomen does not visibly swell over 18 s. Drinking needs a drawdown dimple, inflow streaks and a slurp spray at the tip, with the body filling over a minute: a gauge that pays off.
2. [minor] **Air-drinking reads as smoking.** The raised proboscis sits in a single soft grey puff (siphon-normal-air, frames 93-109). The smoke should visibly stream toward the grille.
3. Elite's two proboscises are a real visual difference. That is good.

**Helios flock** (0.3 m/px; OC 0.7 m/px)
1. [blocking] **The flock can't be read.** The kites are 5-7 px white saucers mixed into the mother swarm's specks (helios-normal.png, and the elite strip). No murmuration silhouette shows and no flash ripple appears in any strip frame. A player cannot find this unit. It needs a flock shape that holds together, and a flash wave rolling across the faces bright enough to read at 0.3-1 m/px.
2. [major] **BURNING GLASS harms nothing.** The beam is a constant, ruler-straight 2-3 px line ending on the Accumulator's belly (helios-oc, frames 43-299). It never wanders, never touches ground and leaves no scorch. The direction says it is "wandering, scorching ground and couriers", and the 28 Dec ruling wants the danger seen.

**Maw** (barren-world, 0.35 m/px)
1. [blocking] **"A whole bench coming off in one pass" does not happen.** In 24 s it barely advances, and the conveyor spine can't be seen: the body is solid rust plates (out/critic-tmp/cinematic-unit-set/maw200.png). The boom drops 3-4 grey blocks. Over 200 s at 5x (maw-normal-passes), a berm builds in front and a heap behind (frames 114 and 228), but no stepped bench edge ever reads. It was filmed on uniform grey regolith, where no layer can show coming off.
2. [major] **No power in the work.** Benjamin: "uses its incredible power to scrape up layers". A 177 m machine should push a rolling bow wave of earth and pour a continuous spoil plume off the boom. Scale is sold only when haulers appear beside it (passes, frames 228+), which works well: keep them in shot.
3. [minor] **Elite and OC look almost like Normal at this zoom.** OC is the same purple blob and cyan square as every other unit.

**Phage** (0.15 m/px)
1. [minor] **The pit is hidden under its own body** until it walks off (frames 188 and 439). The brass brood fountaining out and pouring back reads well and is distinct from the swarm's own cutters. This is the best tier-free unit. To show the pit, let the hive lift or walk off with a beat over the finished hole.
2. [minor] **The pit is a perfect bowl**, a formula you can read off the screen (14 Dec, regular shapes).

**Shepherd** (0.1 m/px)
1. [major] **No break-free beat, and no payoff shown.** The sphere just slides up (frames 124-160). There is no crack, no dust ring, and no rubble falling off it. The view climbs away before the glass-lined hole and its failing slopes can be seen, so the payoff is not shown. The ball rising past the swarm is not shown either. The 28 Dec ruling: lottery units earn their rarity with a shape the player remembers.
2. [minor] **The sphere reads as a flat-filled cartoon disc.** It has lost the ground's speckle, against the textured rock round it [defers to art].

**Eater of Worlds** (0.4 m/px)
1. [major] **The two halves are never linked.** The worm (eater-normal) and the exit with its mound (eater-exit) are never in one view and nothing ties them together. The mound is the best single payoff in the set, but the player is never shown that the meal comes from the worm. Give it a cut or picture-in-picture moment, or time the exit so it flares when the mouth bites.
2. [minor] **The mouth doesn't swallow.** The lensing hole is a small dark disc (out/critic-tmp/cinematic-unit-set/eatermouth.png), and rock is not seen drawn into it. The pour from the exit is a 3-4 m trickle (eater-exit, frame 100), thin beside a mound of about 150 m.

**Necromancer:** [minor] The raised wrecks are single small craft trailing sparks (frames 214-256). That is too small a moment for a lottery win. I have little evidence beyond that.

**Set-wide:** [minor] In most takes the bright galaxy core sits right behind the action (tiller, fracker, express, eater-exit, shepherd) and competes with it.

### The spectacle lever
Proposed parts, with what each does at 1:
- **tiller_throw** (sim; moves the existing `spectacle_tiller` into PARTS). The spoil throw reaches 2.5x, with tumbling clumps and a dust trail.
- **eater_pour** (moves `spectacle_eater` into PARTS). The exit's waterfall is 3x as wide, with dust rolling off the mound.
- **fracker_heave** (sim). Ridges along the tentacles lift 3x as high before they slump.
- **fracker_curtain.** Dust and rubble curtains along every tentacle, 3x as tall, lasting 2x as long.
- **fracker_hold.** The glowing pre-fire beat lasts 2 s, with `slow_motion` engaged as the fuse runs.
- **dowser_jolt.** The jolt along the front grows from 1 block to 3, with a dust leap off the surface; ECHO gets a held frame and a shake.
- **maw_bow.** The earth wave ahead of the blade is 3x as tall; the boom's spoil plume is continuous and 2x as long-lived.
- **siphon_draw.** A 2x-deep drawdown dimple and spray at the tip.
- **helios_glint.** The flash covers each kite's whole face and adds a glint on the ground; the BURNING GLASS beam is 3x as wide and wanders 2x as far.
- **shepherd_break.** A dust ring and a shower of rubble when the sphere tears free, and the sphere tumbling slowly.
- **oc_overshoot.** The OC work effect overshoots 3x during surges.

At the movie end today, only the Tiller and Eater move at all, and they move outside the master lever. Every other unit's show is fixed. That end is not spectacular enough.

### Challenge
**Overclocked should change how each unit's work goes wrong, not stick the same graft on every hull.** Right now OC is one sticker: a cyan square on a purple bloom, identical on the Tiller, Tender, Siphon, Maw and Express. From the Maw's and the Express's takes I couldn't tell OC from Normal by behaviour. Benjamin, 17 Dec: "A tier is a different machine, not a tint." 28 Dec: OC is "erratic". Make each unit's work fail visibly and in its own way, readable at 8 m/px:
- the Tiller hurls boulders into craft;
- the Maw's overhang collapses;
- the Express throat sucks in strays;
- the Fracker creeps (already the best OC);
- Helios scorches the ground.

The graft can shrink to a mark. The behaviour is what tells the player the unit is overclocked, and it is also what stays fresh on the fiftieth viewing.

### What I'd need to see
- Every unit filmed at play zoom (1-2 m/px), each for 60-120 s, at 2-4x: the Tiller's arcs and ruts, OC surge timing, the Express queue melting, the Tender's mites.
- The Maw on a layered body.
- The Shepherd's hole after the lift, and the ball rising past the swarm.
- The Fracker's smoke slab explained: why it is fluid in the OC take and a box in the other two.
- The OC takeover (the VAT pod rope) in a clip of its own; fracker-oc frames 60-80 only hint at it.

### Confidence
Medium. It rests on 31 strips plus frame-level extractions. Several findings ("not shown") are about the camera rather than the unit.

### Questions for the director
1. The Maw on a uniform world: how should its bench scar read when there are no strata? (Benches lit differently? Tread marks? Spoil of another value?)
2. Express couriers: what value or colour contrast makes the down-funnel and the loaded up-column read as two-way traffic at 0.5 m/px against the nebula?
3. Helios: what signature flock shape would hold together and stay readable against the mother swarm?
4. The Shepherd: what does the moment the sphere tears free look like in blocks?
