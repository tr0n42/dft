## Cinematic critic: conventional charge's rising cloud as fluid smoke (trial, `fluid_smoke`)

**Verdict:** pass with changes. The fluid cloud is more alive and has more mass than the painted one, and it gives a better mushroom at 9 to 11 s. But for its last 27 s or more it is a symmetric brown ball floating free of the ground, which is the "weather balloon" Benjamin has already ruled against.

**Grade:** Real. Science leads at lever 0, so what I ask for below goes on the lever above 0. Size and stem life at lever 0 belong to science.

What works: from 9 to 11 s (conv1kt-fluid-frames) a dark, churning cap sits on a sooty stem. That is the strongest mushroom image in either version.

### Findings
1. [major] **The cloud is mirror-symmetric and reads as a moon or a weather balloon.** From 14 s on, the cap is a smooth dome with two matching lobes hanging under it (conv1kt-d 22, 32 and 45 s; the 100 t film looks the same at 22 s). I measured left-right symmetry by overlapping the cap with its own mirror image (IoU, 1.0 = identical). The fluid scores 0.90, 0.89, 0.88 and 0.93 at 16, 24, 32 and 40 s. The painted cap scores 0.69, 0.69, 0.65 and 0.37. The cause is in the code: the rolling pair is pushed with the same strength on both sides (game/src/cine.rs:1128-1138, `for sg in [-1.0, 1.0]`). The only thing that breaks the symmetry is one knot thrown off the rim every 0.4 s, and that stops at half the cloud's life (cine.rs:1161-1167). Benjamin's 9 Dec ion rulings ("weather balloon... not cinematic enough"; tidy, symmetric plumes are a finding) settle this. Instead, make the two sides of the pair unequal, different for each shot, and keep tearing knots off the rim for the cloud's whole life.
2. [major] **No stem from about 13 s, so nothing shows where it came from.** By my measurement the cloud's lowest point jumps from y 467 at 12 s to y 372 at 14 s, and the stem has faded out by 16 s (fl_9-16). From then on a ball hangs in the sky with no link to the crater. The painted stem reaches the ground through 40 s (pa_28-40). Art-style §7 asks for "Consequence" and for the aftermath to "hold events", and this one holds none. How long an explosive's stem really lasts (cine.rs:1145, `2*rise_s+8`) is science's call. Above 0, though, the stem should stay to tie the cloud to the scar (see the lever below).
3. [major] **It doesn't thin in what the films show, and it may vanish all at once at the end.** In the fluid film the cloud's area grows every frame, from 11,470 px at 8 s to 25,223 px at 40 s, and its mean brightness stays between 61 and 65. Nothing breaks up from the edge, and at 40 to 45 s a solid ball touches the top of the frame. The painted cloud's area peaks at 32 s and has halved by 40 s. In the code the fluid path skips the beat's `alpha`/`envelope`, and once `tt > life` (about 53 s at 1 kt, cine.rs:178) the beat `continue`s before `plume::draw` (cine.rs:1014). Anything still opaque then disappears in one frame, against look rule 11 ("nothing pops"). The films end before that point, so this is not shown.
4. [major] **One tame column; nothing thrown sideways.** From 4 to 8 s the cloud is an egg, then a thumb, standing on the pale skirt like an egg in a cup (fl_4-6, fl_6-8). Nothing leaves it sideways. I'm extending the 9 Dec ion ruling (material thrown out sideways, not one tame column) to blasts here.
5. [minor] **Same shape at every yield.** At 22 s the 100 t cloud (225 m across) and the 1 kt cloud (380 m) are the same dome with the same two lobes. Only the size changes.
6. [minor, defers to art] **The texture rearranges rather than flows.** The cloud is made of big flat tan patches, which look like camouflage or a moon's seas in stills. Over 1 s the pattern doesn't line up with itself at any upward shift from 0 to 19 px (the difference stays about 25 everywhere), so it doesn't ride the roll. The rolling pair you built in can't be read on screen. A 4 fps film can't tell boiling from flicker.
7. [minor, defers to science] **Bigger than the painted cap:** at 20 s the fluid is 356 m wide and the painted cap 234 m.

### The lever (at 1)
- **`smoke_tear`** (new): knots torn off the rim, from 2.5 a second to about 6, flung at 1.5 times the rise speed carrying rock (`load` > 0). They fall back and run along the ground, as the ion plume's do.
- **`cap_fire`** (new; today it rides on `fireball_life`): pockets of orange fire rolling inside the black cap for about 6 s, showing through holes in the soot. This is film's petrol fireball rolling up into black smoke.
- **`stem_life`** (new): at 1 the stem lasts the cloud's whole life and thickens, so the cloud stays tied to the crater.
- **Black smoke share**: already on the list of parts to wire (#3). Today the soot palette switches on or off at `smoke > 0.66` and should slide instead.
- **`smoke_life`**: it already moves the cloud's life, but on the fluid path it does nothing until the abrupt end in finding 3. Hook it to how fast the cloud thins.

### Challenge
**Let the blast's own ejecta tear its cloud.** `plume::feed` already takes `stirs`, the moving chunks that push and tear the ion plume, but here it is passed `&[]` (cine.rs:1169). If the sim's flung rock and big pieces stir this cloud, every shot breaks it differently, by its real throw. That fixes the symmetry (1), throws material sideways (4) and gives each yield and angle its own variety (5) without inventing any shapes, and it holds up on the fiftieth viewing. Wire the strength of the stirring to the lever.

### What I'd need to see
- The 1 kt fluid run filmed to 60 s, past `life`, to check for a pop.
- A 30 fps clip from 20 to 24 s, to tell boiling from flicker.
- Two shots with different seeds, to judge the variety.
- Confirmation of the yield: the panel reads "Sapper yield 10 kt" in every frame.

### Confidence
Medium-high on the symmetry, the stem and the lack of fade: these are measured from the frames and match the code. Low on the texture, because of the 4 fps films.

Crops and contact sheets: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-conv-fluid\
