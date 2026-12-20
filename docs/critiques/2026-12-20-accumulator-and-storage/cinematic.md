## Cinematic critic: the Accumulator after 20 Dec, and the energy storage ships proposal

**Verdict:** pass with changes. The flame and the legs have improved. But the default shot doesn't show the feet, which carry half of his asks, and the machine shows nothing of the power economy it is now meant to stand for.

**Grade:** invented device, so I lead on what the device does (its beats, its working, its states). I defer to science on the ground and the chemistry, and to art on the blocks and the palette.

### Findings
1. [major] **The feet aren't in the shot.** In "Watching the Accumulator" (walk-frames/t+000004, t+000013; every walk-sheet panel) the camera holds on the body. The planted feet sit below the bottom edge and only the lifted foot ever shows. Three of his six asks are about feet: claws, resting on rubble, planted legs that hold still. The default view hides all three, and the 18 Dec "stamp shows the weight" beat with them. Fix: aim the watch camera at the middle of the line from the stack tops to the mean foot, or zoom it to fit both. The machine is a tower walking (16 Dec), so frame the whole tower.
2. [major] **The claw reads as a flat skid, not a claw.** I cropped acc-walk-anim frame 4 at 3x (cinematic-acc/anim3feet.png). At 0.6 m a pixel the planted pad plus talons is about 43 px wide and 3 px tall: about 26 x 2 m under a leg end about 6 m thick. The knuckle arch is `tl*0.3` = 2.7 m (energy_art.rs:2124). The talon is 2.4 m wide at the root and 0.5 m at the tip (:2134), so beyond about 1 m a pixel it shrinks to one block. "Larger claws" (20 Dec) isn't met at the zoom it is watched at. Make the arch at least 0.5 of the talon's length and the root at least 4 m, with the tips' bite visible.
3. [major] **The machine doesn't show the economy it now represents.** Through every walk frame the HUD reads a negative delta (-238 to -118 E/s) and a reserve of 2-47 of 50k. At 600 s it is still 9/50k (ships-wide-600s.jpg). Yet the firebox and belly glow the same in every frame. Benjamin's own framing (20 Dec) is "the accumulator is just a visual representation of what's happening in the overall power economy". So make it say so. When the swarm is starved (delta below 0, reserve near empty), the heart should strain at full white, the stacks belch nonstop and the couriers rush. When the reserve is full it should visibly bank: heart dimmed, stacks smoke only, couriers hovering. Today `burning` (accumulator.rs:899) is only on or off. At the cap it may switch each second (it burns "as far as the reserve has room"). Not shown; see below.
4. [minor] **The flame is better, but it still floats.** The stack crops (cinematic-acc/stack-crops.png, top row now, bottom row before): the fireball is gone and the stacks show. In 4 of the 10 "now" frames, though, the flame is a lone curl 10-30 m above the mouths, cut off from them, and only one of the three stacks is lit at a time. A working fire is fed from the mouth (20 Dec lesson). Pour the fire nearer the mouth, and light all the mouths, each at its own flicker.
5. [minor] **The ships are invisible where they live.** At 6 m a pixel a 64 m ship is about 11 px inside a grey speckle band (wide-crop.png). I couldn't find one. The only readable link is the courier thread, which is good. Full, the ship is a flat field of noisy green (ship-crop.png) with no level to it [defers to art].

### Challenge
**Make the footing visible as a beat, and feed it into the fire.** The sim already chooses rock over moving rubble (`acc_secure`). Stage that choice. The searching foot touches down, its talons splay and test, and loose rubble trickles from under them. If the ground is loose, the foot lifts and moves on; if it is firm, the talons clench. Then the stamp lands, and the firebox jolts and the stacks cough one belch of flame and soot. One gesture then sells weight (18 Dec), caution (20 Dec), and the Furnace as the grimy, dripping, flaming mess he asked for (17 Dec), with the rhythm of the walk. It has to survive the hundredth viewing (9 Dec), so vary the probe: one tap, two taps, a reject. Fiction-wise the device is ours, so this can be the default and needn't wait for the lever.

**On the lever:**
- `spectacle_stack_belch`: at 0, a belch only when fuel lands. At 1, every stamp and every courier delivery belches at 3x fuel, with a flame tongue twice as long and a dark ring of soot.
- `spectacle_foot_probe`: at 0, the foot plants straight away. At 1, a 0.8 s splay, test and clench, with twice the rubble trickle.
- `spectacle_ship_swell`: at 1, the membrane of a ship pulses and bulges for each cell that arrives.

**The proposal:** I support procedural ships of varying capacity. 28 near-identical builds in 20 minutes is a hum. Fewer, bigger ships make each build an event, and the biggest become a landmark you can see from orbit (15 Dec). They must keep the class's identity at every size (13 Dec): the membrane that glows and swells is the signature, never a tinted mass barge. The storage cap needs a visible "full" state (finding 3). Otherwise the cap is only a number.

### What I'd need to see
- A 60 fps film of the legs at 0.35 and at 2 m a pixel. A median of 408 pixels flickering per frame is half of before, not gone.
- The tutorial body with the reserve at its cap, filmed for 60 s, to check whether `burning` flickers.
- A walk on rubble with the feet in frame.
- A ship build and a fill seen at 1-2 m a pixel inside the mother swarm.
- The testbed's drop and landing.

### Confidence
Medium. It rests on stills one per second or slower, and on crops I measured. Motion and the shimmer aren't shown.

### Questions for the director
1. What does a banked or starving Accumulator look like in blocks: heart light, stack state, courier behaviour?
2. How should a ship's charge read at 2-6 m a pixel inside the grey swarm band, so the ships can be found at all?
3. For the procedural energy ships, which parts stay fixed (membrane, plates) and which vary with capacity, so they never read as mass ships?

Crops: C:\users\tron\Downloads\DFT\out\critic-tmp\cinematic-acc\ (anim3feet.png, stack-crops.png, flame-a.jpg, flame-b.jpg, ship-crop.png, wide-crop.png).
