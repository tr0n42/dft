## Cinematic critic: Fire as a fluid, stage 1, and the Accumulator's fire on it (build)

**Verdict:** rework. The landing is the headline moment and it falls flat. The package turns into the machine between two frames, with no flash and no burst. The fireball is a tidy dome, and the machine is drawn cleanly on top of it. The furnace's flame is a ball stuck on a stick, not a "grimy, dripping flaming mess".

**Grade:** the Accumulator is an invented device, so I lead on its furnace. The kinetic landing is real, so my spectacle there goes on the lever, above 0. How fire is drawn (seams, plates) is art's call.

### Findings
1. [blocking] **The hit has no moment.** In entry.gif, at 13.95 s the package is still about 200 m up. By 14.02 s the machine is already standing in the column and the dome is fully formed. There is no flash frame and no shell splitting. The director's petals and seams (direction.md:116-121) don't appear. The fireball was meant to hide the swap (energy_art.rs diff, "it hides the package becoming the machine"), but it doesn't: the machine is drawn whole over the dome at 14.483 and 15.017. The 214 ms frame lands exactly on the hit (entry-index.csv, 14.017), so the player gets a hitch where the payoff should be. **Fix:** a lit first frame (light on the ground's blocks and on the column's underside), then seams opening, then the dome engulfing the machine for at least 0.3 s.
2. [major] **The wake is a pipe.** At 14.217 it is a straight column of even width, about 95 px (85 m), from the ground to the top of the frame. It has symmetric "ears" at y≈215 on both sides, and it is marbled the same way all the way up. The pours have no velocity (`vel: (0.0, 0.0)`) and a fixed radius, so nothing sheds off it, nothing tapers and nothing tears. As a fixed formula it breaks the rule against shapes you can read the formula off (14 Dec). Then at 14.3-14.9 s the fire goes out along the whole length at once, like a switch. **Fix:** shed from alternating shoulders with sideways velocity (the director's two uneven ropes), let it widen with age, and make the burn-out travel along the trail.
3. [major] **A symmetric dome that doesn't roll.** The 5 sources sit at mirrored offsets (0, ±0.3, ±0.55). The dome's edges run from about 500 to 850 px at 14.48 s and 495 to 860 px at 15.02 s. That is almost no spread, although the sources pour out at 90 m/s. It is gone by 16.0 s, about 2 s in all. On top of the 9 Dec ruling (tidy, symmetric results are a finding), this is the thing Benjamin asked to fix on 17 Dec, material thrown "side to side". **Fix:** give the lobes uneven strengths, and send a low base surge out along the ground for 300 m or more.
4. [major] **The aftermath is a grey weather balloon.** At 15.7 to 23.5 s the fire's products are flat light grey with almost no change in density inside. The big mushroom rising from the wake outclasses the hit itself. That is the 9 Dec "weather balloon" ruling, and it misses the 9 Dec lesson that smoke must look alive. The wake carries only 0.0008 of soot, so a burning trail leaves pale smoke. Kuwait-style black is the house reference (direction.md:31). The soot near the fire isn't lit warm either (choice 15): there is no warm underside at 15.017.
5. [major] **The furnace flame is a lollipop.** In stack.png and stack-seq.png, one ball of soot about 50 m across (0.6 m a pixel) sits on a 2-3.5 m mouth. It holds its outline for a whole second, and its inner seams swirl in place. There is no tongue at the mouth, nothing rising off it as a column, and no burning drips. The other stacks wear small orange caps. It doesn't deliver "grimy, dripping" (17 Dec), and the 17 Dec ruling says a tier must be its own machine with its own effects. **What it should be:**
   - a ragged tongue 2-3 times the mouth's width that puffs off at about 0.6 Hz (choice 11) into a black column;
   - burning drips (small falling fire pours, each leaving a short trail) running down the hull from the stack lips and the grate;
   - a belch that breaks off as a rolling gout.
6. [minor] **No scar can be read.** In my ground crops (out/critic-tmp/cinematic-fluidfire/ground-*.png) the surface line hardly changes, apart from a low hump. A 280 m crater should be about 310 px across at 0.9 m a pixel. Either it isn't there or the unlit ground hides it. I can't say which, so this is minor.
7. [minor] **Nothing is on the lever.** None of the new fire sources reads `spectacle`. Proposed parts, with what each does at 1:
   - `fire_size` / `fire_life` (the director's names): 2x the fireball's size, 3x its life;
   - `wake_fire`: a trail twice as long, splitting into two ropes;
   - `impact_surge`: the base surge out to 3x the crater's radius;
   - `second_breath`: the seams flare again at 0.4 s;
   - `furnace_gouts`: belches 3x as big, with flaming drips 5x as many.

### Challenge
**Make the shock climbing the column the signature.** There is already a white band that runs up the burning wake (14.28 to 14.48 s). It is the only moment in the film that makes you sit up. Stage it instead of leaving it as an accident:
- The impact's shock races up the trail of fire and tears it outward into two flaring lobes as it passes.
- The flame dies behind the front, not all at once.
- Players then read the hit twice: below as a fireball, and above as the sky's scar snapping open.

It turns an anticipation the player has watched for 14 s into a payoff, it holds up over repetition, and it is cheap: one travelling velocity kick in the fluid.

### What I'd need to see
- The landing at 0.25x speed, 13.9-14.6 s.
- The crater lit, or with the ground's layers drawn, at 25 s.
- The furnace at 0.25 m a pixel during a belch.
- Lever 0 and lever 1 side by side.
- The landing in vacuum.

### Confidence
Medium-high. My crops (out/critic-tmp/cinematic-fluidfire/: hit-sheet.png, stack.png, stack-seq.png, ground-*.png) show the motion faults plainly. The crater finding is low confidence.

### Questions for the director
1. When the fire in the wake goes out, how should it die: a front travelling down the trail, seams thinning to embers along its length, or torn apart by the impact's shock?
2. The furnace's stack flame burns against a sky already full of grey smoke. How does a soot column stay readable as the stack's own when the backdrop is soot?
