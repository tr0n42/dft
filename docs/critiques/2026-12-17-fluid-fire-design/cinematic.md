## Cinematic critic: fire as a fluid (design proposal)

**Verdict:** pass with changes. Putting fire in the same gas as the smoke is the right move, and it is the only real fix for the 12 Dec hand-over problem: the fireball "breaking up over a grey ball" goes away when flame and smoke are one gas. But the proposal never says how the first second will land. It drops the lever's existing fire parts without saying what replaces them. And it gives every fire the same chemistry with nothing to tell one kind's fire from another's.

**Grade:** the blasts are **real**, so chemistry rules at lever 0 and I lead only on the lever, above 0. The furnace, the entry sheath, the thrusters and the cutters are an **invented device**, so I lead on what their fire does. How it is drawn is art's call.

### Findings
1. [major] **The fireball must start formed, not grow.** The proposal says the fireball "swells and rolls by the pressure solve, not by a drawn radius" (proposal.md:55-56), but also that it is "sized by the yield" (:76-77). A fluid pushed out from a point swells softly. The rules say fast in, slow out (explosion-rules.md:261), and the heat peak comes at 0.0417 W^0.44 s (:395): 42 ms at 1 kt, two or three frames. Today's painted ball is at full size by t+0.30 s (devlog/img/m7-conv.jpg). Fix: in its first frame, fill the Glasstone radius with hot, fuel-rich gas already moving outward, and let the fluid take over from there (the roll, the rise, the break-up). No eye can see that shortcut. The place to look for one is frame by frame at 0.25x over the first 0.3 s.
2. [major] **The lights would come late and flicker.** The coarse map is read back every six frames (smoke/mod.rs:690-700), so a fire's light can arrive up to 100 ms after the fire and changes in 10 Hz steps. If each light follows "the hottest cell" (proposal.md:69-71), it jumps from cell to cell. The 13 Dec ruling says a reaction is never later than its cause. Keep the flash and the blast's own light tied to the event. Use the read-back lights only for fire that lingers: weight each one by the burning energy in its coarse cell and ease it between reads.
3. [major] **The lever loses its grip on fire.** The wired parts fireball_size, fireball_life, flung_fire, embers, bursts and light (spectacle-lever.md:36-43, 50) all move painters this proposal retires. Its three replacements (`fire_size`, `fire_life`, `fire_glow`, :113-114) have no anchors and no mapping to the old parts. Without that, moving the master lever after stage 2 stops moving fire. My proposals, as real to movie:
   - `fire_fuel` (takes over fireball_size): extra fuel per kt, 1 to 4. At 1 it is the movie's petrol fireball, rolling.
   - `fire_life` (takes over fireball_life): divides the mixing rate, 1 to 0.3, so the burn lasts three times longer.
   - `fire_roll`: vorticity in burning cells, 1 to 2.5. The fireball turns itself inside out, with flame folding through its soot.
   - `fire_soot`: soot per kg burnt, from the chemistry up to 2x. This wires item 3 of the parts still to wire (the black smoke share).
   - `fire_colour`: the emission temperature at movie shifted toward yellow-white (item 10, colour).
   - `fire_trails` (takes over flung_fire and embers): the share of thrown pieces that trail flame, from only the burning ones up to every hot piece.
   - `bursts` stays as it is, its bursts now made as fluid `burst` puffs.
4. [major] **Every fire looks alike.** One reaction plus three helpers (:76-80) will give one orange blob for every source. Each kind needs a signature set by its source numbers:
   - conventional: rich and sooty, flame showing orange through a black skin;
   - nuclear: no soot, a white sphere that dims as it lifts (a cap still glowing red at 45 s was a fault: m7-nuc-surface.jpg);
   - antimatter: clean PLASMA;
   - the entry sheath: a hard cap ahead and a wake streaming behind it, shaped by its speed, not by buoyancy;
   - the furnace (I lead here): lazy, greasy tongues.

   Add a "puff" to `flame`: fuel pulsed at the real puffing frequency of flames, f ≈ 1.5/√D Hz (Cetegen & Ahmed, Combust. Flame 93, 1993). With a random phase, the tongues break off and climb instead of standing as a steady cone. The director's furnace tongues lasting 0.3-0.8 s (accumulator-devices/direction.md:97) fit this. A rhythm from real flames keeps the furnace alive on the hundredth viewing (taste, 9 Dec, the ion cannon).
5. [major] **Small flames lose to the six-grid cap.** Past six grids, the two nearest merge onto a coarser grid and it stops being fine (`fine[i] &= fb`, smoke/mod.rs:337-357). Then the furnace's 2-6 block tongues fall to 1-3 cells (mush) in the middle of the show, whenever a blast or a flock comes near. And "kept briefly" (:86) would make flames restart when scrolled into view (15 Dec ruling). Fix: a flame stays claimed as long as it is in view. Coarser cells should make it coarser, never make it vanish. A flame coming into view should start already burning, from a seeded steady state.
6. [minor] **[defers to art] Stepped flame inside smooth smoke.** Hard FIRE steps by temperature, across a field that spreads smoothly, draw contour bands. That is the striation he rejected on 12 Dec (art-style.md:36-38). It may also read as a layer over the fluid (10 Dec ruling). What matters for the spectacle is that flame reads as part of the cloud's body.
7. [minor] **Open choice 2: should fluid flame set the ground alight?** Yes, in effect: ground left burning after a blast gives an aftermath with events in it (art-style.md §7, Consequence). It can't come from the graphics card, though (lessons-from-smoke.md lesson 9). Let the simulation light it, from the fireball's heat reach, and let the fluid only draw it.

### Challenge
Let the source set the timing of the heat and let the fluid decide where it burns. Each source carries a burn curve, written from the kind's timeline in explosion-rules §4: how much energy it gives out and when. The fuel field only marks where burning can happen, and the local rate is the curve times the local mixing. You keep what the reaction gives the eye (flame at the mixing edges, licking through soot) and the timing stays written. Rhythm and identity come from the curve, the lever gets direct handles (life is the curve's length), and stage 1 doesn't have to tune chemistry to get a good beat.

### What I'd need to see
- Stage 1's test bench filmed on the tape: 0.25x over the first 0.3 s of the 1 kt fireball, then 1x over 30 s.
- The same at lever 0, 0.35 and 1.
- The furnace next to a 1 kt blast with three flocks working, to see the grids merge.
- The light at the flash, frame by frame.

### Confidence
Medium. This is a design with no film. I rest on the smoke module's code, the lever's table and the rulings cited.

### Questions for the director
1. Where flame meets smoke, are its steps hard FIRE blocks, or does it blend like the inside of the smoke, with steps only at its broken edge?
2. Can the furnace's tongues (2-6 blocks, 0.3-0.8 s) become fluid tongues that puff and break off, giving up that exact block grammar?
3. What is the entry sheath's signature as a fluid: a hard cap with a torn wake, or a shell that peels off in sheets?
