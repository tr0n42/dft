## Art director: the Accumulator and the energy storage ships (answers after the Cathedral Foundry build)

**The obvious version:** I named it in direction.md: a box on straight legs with pipe chimneys and a striped ball hung under it. The build has moved away from it on massing and on the stacks for devices 0-1. Three parts of that obvious version are still there:
- the "fish" heart, a round ball with a tail lobe, which shows on every device in the sheet and in the refit;
- table legs: vertical shins under the belly;
- one mid-grey with no darks. In the three-colour test (below) the roof never separates from the hull.

**Defaults spotted (new, for habits.md):**
7. **The organ with a fish tail.** A side pod or tail lobe hangs on every heart (acc-sheet-0.6mpp.png, all columns). On the black hole it turns ring-plus-bar into the letters "IO".
8. **A symmetric glyph for the exotic.** A plain ring stands for "black hole", so it reads as type, not as a thing.
9. **A level shown as stripes.** The full ship (ship-0.15mpp-24frames, frame-23) is even green bands between even dark bands: a wasp, not a swollen store.
10. **The robot dog.** Knees at hull height, thigh and shin about equal, slim feet (var1). It reads as an animal, which goes against "more mechanical than biological" (15 Dec).

**Readability at game size** (Python, the game's turn, shrunk to 2 m a pixel; out/critic-tmp/director-accfoundry/):
- **Silhouette** (sil2_2mpp.png): the build is a splayed spider with two table posts under the belly. var1 and my legH frame the heart in a V of inner legs, the strongest negative shape of any version.
- **Three colours** (three_colour_2mpp.png): on all five devices the heart falls into the same value class as the hull. The roof is not darker than the hull face. The value plan (choice 6) is not in the picture at all.
- **Massing:** the front step is about 5 px at 2 m a pixel, so it hardly reads. Deepening it to mid_h 0.66 and front height 46-50 makes the front a tower (legH_mass_row.png).

### Three directions
Unchanged; Benjamin picked the blend for a trial. These answers refine it.

### Recommendation
Keep Cathedral Foundry with the Censer's heart. The build showed three things wrong in my own choices:
- the legs taper the wrong way;
- the drop was set too small;
- the light has no way to land on machine blocks.

I revise choices 4, 5, 6, 7, 10 and 11, and add 12.

### Style choices (revised and new only)
4. **Legs: a buttress and a pier (revised).**
   - Proportions: thigh about equal to shin (thigh/shin 0.85-0.95), and a pier 0.4-0.5 of the shin.
   - Width: widest at the hip (16 m), narrowest at the ankle (6 m). The pier widens to a plinth foot at least twice the ankle's width (16 m).
   - Knee: the outer legs' knees sit at or above the roof line and outboard of their hip. The inner legs lean in toward the heart and frame it.
   - Rhythm: bone swellings every 12 m or less, 3 m wider than the leg.
   - Value: legs one value step darker than the hull face. Far legs two steps darker.
   - Shown as `--set accumulator.thigh=66,shin=72,pier=32,thigh_w=16,knee_w=12,shin_w=6,pier_w=8,foot_w=16,swell_every=11,swell=3,joint_r=7` (legH/).
   - Why revised: my "taper to the foot" made stilts. Weight belongs at the ground, the way a column has a plinth.
1a. **Massing (tightened).** Front at least 46 m. Middle at most 0.66 of the front. At 2 m a pixel the front step is at least 7 px.
5. **Gait (revised).** The hull drops 4-5 m in 0.5 s or less, rebounds by at most 15%, then holds at least 1 s. The heart is a damped pendulum kicked at each plant. (The current exe's drop 4.5 and settle_s 0.45 already meet this.)
6. **Value plan (revised).** In a three-colour cut at 2 m a pixel, all three must hold:
   - the heart alone is the top class;
   - the roof is the bottom class above space;
   - the hull face is the middle.
7. **Hearts (revised).**
   - No side pod or tail on any device.
   - On every device the lit blocks cover at least 50% of the heart's silhouette.
   - The heart's median luminance is at least 60 above the hull's.
10. **Ships (revised).** See answer A5.
11. **Smoke (tightened).** Tier-0 soot is darker than the hull's median and has a lit top rim one step lighter. The plume is never lighter than the hull.
12. **New: nothing switches at once.** Every heart, vent or palette change moves block by block in a dither order: in 0.2 s or less, out over at least 1 s. That includes the device change.

### Ideas for the cinematic critic
I back its "one clock" challenge in full. It is the censer idea done properly: the stride is the bar and the heart is the note. My answers to its three questions are below.

### Answers to the critics

**Art Q1: strider knee (var1) or buttress? What ratio?**
Neither as it stands: the blend in choice 4.
- var1 got the important thing right: inner legs leaning in to frame the heart.
- But var1's slim feet read as a robot dog (default 10).
- My first pass (legE, pier 40, short thigh) left two vertical table posts.
- legH keeps var1's arch and V and stands each leg on a pier with a plinth. Thigh:shin 0.92, pier 0.44 of the shin.
- Reference: https://en.wikipedia.org/wiki/Flying_buttress. Take the arch landing on a separate, heavier pier.
- Pictures: legHI.png, legH_mass_row.png.

**Art Q2: should the light show as the belly's own blocks stepping toward the palette? How far?**
Yes, that is what the picture must show. But not as a per-unit recolour.
- Why it fails today: fx.rs treats only world ground as solid (`solid_at`, fx.rs:758). Machines count as open air, so they get the 0.16 haze, not the 0.62 light on solid blocks (fx.rs:36).
- The fix that keeps "one lighting engine": give the light pass the machine's drawn blocks as solid that frame. Then the heart, every blast and every beam light machines the same way.
- A hand-made recolour inside energy_art.rs would be a second lighting engine. That needs **[needs Benjamin]** if anyone wants it, even as a stopgap.
- Reach, measured from the heart's centre:
  - within 30 m: two bands;
  - 30-50 m: one band;
  - beyond 55 m: nothing.
- That reaches the belly's bottom rows and the inner faces of the legs to about knee-pier height. It never reaches the roof, so the roof stays darkest.

**Art Q3: how much of the fusion and antimatter hearts should be lit?**
At least half the silhouette, per choice 7.
- **Fusion:** the PLASMA core at least 70% of the heart's width. Bone cage bars at most 2 blocks wide, covering at most 25% of the core.
- **Antimatter:** two or three shells cracked open toward the camera like a split seed pod. The core shows through gaps at least 3 blocks wide, and the shells' inner edges are lit one band.
- Both pass when the heart is the top class in the three-colour test.

**Art Q4: what replaces the black hole's "IO"?**
An eye taken from Luminet's 1979 simulated image (https://upload.wikimedia.org/wikipedia/commons/2/26/BH-JPL-A%26A1979.jpg, Astron. Astrophys. 75:228; copy in out/art-refs/accumulator/luminet1979.jpg). Take the lopsided disk, much brighter on one side, round a black hole shaped like an eye, all drawn in dots: dither, made for blocks.
- **Disk:** a flat band about 3:1, 4-6 blocks thick, ragged at the outer edge.
- **Brightness:** the approaching side two or more palette steps brighter than the far side. That lopsidedness is what kills the symmetric glyph.
- **Hole:** a black disc, the darkest thing on the machine.
- **Lensed arc:** a 1-2 block arc of the disk's light over the top of the hole.
- **No side bar.** The disk's hot edge is the heart's lightest value.

**Art Q5: should the ships have a segmented tail? Overlapping plates?**
No separate tail. The honeypot abdomen is the segmented tail (art-style §3), and Benjamin disliked tails added to haulers (15 Dec). The ship tapers to it instead:
- **Rear plates:** the last two plates shrink to a tip of 2-3 blocks.
- **Empty:** plates overlap 1-2 blocks, with a lit Light-metal lip on top and a 1-block Dark shadow row under each lip.
- **Full:** the replete photo (https://commons.wikimedia.org/wiki/File:Myrmecocystus_mexicanus_side.jpg) shows a teardrop, fattest in its rear third, mostly membrane, the plates tiny islands. So at full:
  - the plates cover at most 30% of the side;
  - the membrane glows one palette;
  - a 2-3 block highlight cluster sits high on the swell.
- **Readability:** the light rim from choice 10 still applies. The critic measured L22 against space at 18-20, and the target is at least 20 levels above space.

**Cinematic Q1: the flare at the bottom of the arc: ground pool or brighter vents? How big?**
Both, but the ground carries it.
- **Ground pool:** a band pool through fx::emit. Ground is solid, so it works today. Centred under the heart, it slides with the swing.
- **At the flare:**
  - **Ground:** within 35 m of the pool's centre, the ground brightens one band. That is about 35 px across at 2 m a pixel.
  - **Vents:** the heart's vents step up two palette steps in dither order (choice 12).
  - **Cradle:** the cradle's bone ring lights one band.
- No sprite and no ring shape: the ground itself lit (9 Dec).
- Reference: Botafumeiro (https://en.wikipedia.org/wiki/Botafumeiro). It is brightest and fastest at the bottom.

**Cinematic Q2: the footprint: how dark, what shape, how long?**
The view is a cross-section, so a print seen from above can't be shown. Draw the undertrack instead: compressed layers bowed down in a lens under the foot. References: Graversen, Milàn & Loope 2007, https://www.journals.uchicago.edu/doi/10.1086/521608 (layers folded about 20 cm under a theropod track), and https://www.nhm.ac.uk/discover/dinosaur-footprints.html.
- **Colour:** the ground's own material, two palette steps darker. Never black.
- **Shape:** a lens 18-20 m wide (the foot plus 2 m each side), 3 blocks deep at the centre, 1 at the ends. Three 1-block claw pricks 2 blocks deeper at the leading edge.
- **Time:** held for one stride (about 20 s), then faded one step at a time in dither order over 40 s. So 3-4 marks trail behind it, the consequence beat (art-style §7).
- **Optional dent:** a real 1-2 m dent with a 1-block lip would be terrain change. That belongs to the accuracy critic, so mark it **[defers to science]**.

**Cinematic Q3: the moult's held beat at 2 m a pixel, plainly not a feeding flare?**
A feeding flare is the same shape getting brighter for under 1.5 s. Make the moult differ in four ways (reference, a cicada's split and pale new body: https://en.wikipedia.org/wiki/Ecdysis):
1. **Darkness first.** The heart goes dark over 1 s, the only time it ever does. The stacks fall silent, the walk stops and the censer hangs dead still.
2. **The shell breaks in stages.** First 1-block bright cracks, then 3-4 chunks (3-5 px each at 2 m a pixel) fall to the ground as debris.
3. **The held core.** A bare core about 60% of the heart's size, 8-9 px, at pure white: the hottest instant allowed. Held 1.5-2 s. The ground pool changes to the new device's colour.
4. **Regrowth.** The new shell grows block by block over 3-4 s, and only then do the new stacks finish.

The refit today swaps in one frame and draws the wrong heart (art finding 5; machineview.rs:569 still reads `reactor_hang`), so all of this is new work.

**Where findings fight the direction:**
- The art challenge's recolour fights "one lighting engine". Go with machine blocks counted as solid in the light pass (Q2).
- Nothing else fights it: both critics' main findings are the direction not yet delivered.

### Confidence
Medium-high on the legs and massing: viewer variations at game size, with silhouette and three-colour tests. Medium on the light-pass route: I read fx.rs but didn't test machine blocks as solid. Medium on the ships and the moult: they rest on references, and nothing has been drawn yet.

**Pictures:** out/critic-tmp/director-accfoundry/ (legHI.png, legH_mass_row.png, sil2_2mpp.png, col2_2mpp.png, three_colour_2mpp.png, legEFG.png, legBCD.png). **References:** out/art-refs/accumulator/.
