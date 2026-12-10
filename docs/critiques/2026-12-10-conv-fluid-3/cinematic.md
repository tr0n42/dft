## Cinematic critic: conventional charge's rising cloud as a fluid (round three)

**Verdict:** rework. The fluid makes the cloud bigger and softer, but it has lost the mushroom silhouette, it barely moves inside, and it dies as two brown balls. It reads worse than the painted cloud it is meant to replace.

**Grade:** Real, so science leads at spectacle 0 and my spectacle goes on the lever, above 0. Silhouette and motion are readability calls, so they are mine. Where a fix also touches physics, it agrees with the code's own stated physics: the cap spreads as it slows.

### Findings
1. [major] **An egg on a stick, not a mushroom.** I measured the cap's bounding box from the crops (2.6 m a pixel; 1.4 at 100 t):
   - 1 kt: 198 x 221 m at 4 s, 338 x 437 at 14 s, 408 x 481 at 22 s.
   - 100 t: 168 x 273 at 14 s, 217 x 311 at 22 s.

   So the cap is 1.1 to 1.6 times taller than it is wide for its whole showcase. The painted cap at 22 s is 285 x 150 m (0.53): a flat cauliflower, the shape everyone knows (out/retro/conv1kt-a-frames/shot-022.00.png). The fluid reads as a tree or a morel (conv1kt-n 4 to 22 s). At 100 t it is a ghost or jellyfish with two legs (conv100t-j-frames 14 s and 22 s). The code says the cap "flattens out wide at the top" (game/src/cine.rs:1036, 1185-1187), but the frames don't show it. 100 t and 1 kt are the same bell scaled, so there is no variety across yield. Wanted: a cap at most about 0.7 as tall as it is wide by 14 s, with the rim rolled visibly under.
2. [major] **It ends as two eyes.** From 47 s the cap empties out and leaves its two densest lobes (the ring's cores). At 1 kt that is two balls about 130 m across from 57 to 60 s (conv1kt-fluid3-frames 045 to 059; conv1kt-n 060). At 100 t, 45 s shows two dark balls over a pale blob: a face (conv100t-j 45 s). The aftermath is the part he watches over and over (ion ruling, 9 Dec), and it ends on an accidental face. The soot should thin evenly from the rim inward, the art rule's "breaking up from the edge into holes" (explosion-rules.md:261), not leave its cores standing.
3. [major] **Not alive.** Over 18 to 21 s at 30 fps the shape is all but rigid: a slow rise of about 10 px, with no lobe forming or rolling (conv1kt-fluid3-30fps-frames 018.00, 019.50, 020.97). The mean frame-to-frame change in the cloud is 0.4 grey levels. The inside is a smooth brown gradient. Benjamin chose the fluid for "subtle changes in density... alive" (9 Dec). One load of soot that is never fed again gives him none of that.
4. [major] **Nothing thrown sideways.** cine.rs:1107-1114 throws six rock-laden knots out low to fall back and run along the ground, and :1233-1240 drops dirt-rain streamers out of the cap. Neither can be seen in any frame from 1.5 to 8 s (ground crops of conv1kt-fluid3-frames) or later. What shows is one column, which is exactly what the 9 Dec ion ruling calls "too tame". I am extending that ruling to every blast that works on the ground.
5. [minor] **The cap reads by hue only.** At 22 s the cap's shaded side samples at RGB 64,55,51 (lum about 57) and the sky behind it at 62,56,85 (lum about 59). In greyscale the cap almost disappears, which breaks "Blockout first: value" (art-style.md §7). TNT's soot is black (spectacle-lever.md row 3), so a darker cap would also stand out more.
6. [minor] **The leftover dust takes the eye.** From 32 s the stem breaks, and a pale blob (lum about 120, twice the cap's) hangs under the cap until 53 s, then goes within about 4 s (053 to 057). It is the brightest thing in the aftermath, which breaks "one focus".
7. [minor, low confidence] **It steps at 20 a second.** Its position and blocks change only when it steps (plume.rs:177-181, :631). In the 30 fps film, 34 of 89 frame gaps show no change and 21 show a double step. That's invisible at 2.6 m a pixel, but it would be seen zoomed in. He watches frame by frame (3 Dec).

### On the lever
- `smoke_lean`: keep it. Its asymmetry shows (32 s).
- New `smoke_roll`: how hard the ring rolls the cap, and how wide it spreads. Real 1.0, movie 2.5: at 1 the rim curls visibly under and the cap spreads to about 2.5 times its height.
- New `smoke_throw`: the laden side knots, their count and speed. Real 1, movie 3: at 1, dark lumps are flung out at about 45° and slump into ground-hugging runners 1 to 2 cap widths out.
- New `dirt_rain`: the streamers. Real 1, movie 3: ragged tan curtains hanging from the cap's underside to the ground.
- Wire item 3, the black smoke share: real is TNT black; movie is black with orange-lit pockets.
- New `smoke_fire`: pockets of orange fire held inside the soot. Real 0 s, movie 6 s: blocks still glowing in the cap's heart, flickering out one by one.

### Challenge
Make the ring's roll the cloud's heartbeat. The fluid already knows it is a ring: its last frames show the two cores. Put those cores at the cap's flanks from the start, not under an egg, and pour tan rock-dust knots in through the stem so the eye can follow them: up the middle, over the crown, down the rim, tucked under, round again. That one motion gives three things:
- the classic wide mushroom silhouette;
- visible life inside the cloud on every viewing (a lump you can follow for 10 s);
- variety for free, because which side rolls faster, how many knots go round and where they break off all change by shot and by `smoke_lean`.

It is the round-eight "heartbeat" idea (knots as the plume's pulse) that Benjamin liked in the ion plume, carried over to a single blow.

### What I'd need to see
- Three 1 kt shots with different seeds, side by side at 14 s and 32 s, to judge variety.
- The same shot at spectacle 0 and at 1.
- A zoomed-in 30 fps clip (0.5 m a pixel) to settle finding 7.
- A frame at 3 s cropped wide along the ground, to confirm the side knots are really missing rather than too faint.

### Confidence
Medium-high. The silhouette, the ending and the colour values are measured from the given frames. The "not alive" finding rests on a single 3 s window. The missing side knots come from frames at 4 frames a second, so brief knots could fall between them.

Crops and measurements: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-conv3\ (late.png, 100t.png, gray.png, motion3s.png, ground.png, cap22zoom.png, painted22.png).
