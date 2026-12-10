## Cinematic critic: conventional charge's rising cloud as a fluid (trial)

**Verdict:** pass with changes. The fluid cap looks better than the painted one: it is bigger, it rolls over, it is lopsided and it looks alive. But from 8 s on it reads as a brown balloon floating away from a pale candle flame, not as one explosion, and every shot goes through the same shapes.

**Grade:** Real. Science leads at spectacle 0 (whether the cloud is black or brown, how high it rises). I judge how well it reads, its rhythm and its variety at 0.35, and my spectacle ideas go on the lever above 0.

### Findings
1. [major] **Two bodies, not one.** From 8 s the cap hangs free. Under it a pale dust cone stops short of the cap: a gap of 45 px (90 m) at 14 s, and wider later (conv1kt-l-frames/shot-014.00.png; cap underside at y≈355, cone tip at y≈400). The painted version's stem tied the cloud to the crater, so it read at a glance as "a blast happened here" (conv1kt-a, 8 to 32 s). That breaks art-style §7 ("one body") and explosion-rules.md:293 ("one explosion, not parts"). Something has to join the cap to the ground while the cap is still fed (see the Challenge).
2. [major] **It stands out by colour only, not by brightness.** At 14 s the cap's top band has a brightness (luma) of 86 and the sky beside it 87. The lobe bottoms are 62. The dust cone is 125 against 122 for the sky near the ground (sampled from shot-014.00). Lighting from above brings the cap's top up to the sky's own brightness, so its top edge melts into the sky. Only the purple-versus-brown difference separates them. The painted cap was darker (10th percentile 59). At 0.35, the lit top should stay at least one palette step darker than the sky.
3. [major] **A box with a flat lid over the crater, 1.5 to 6 s.** A pale bucket sits over the crater, about 50 px (100 m) wide, with a dead-straight horizontal top edge right under the rising ball (out/critic-tmp/cinematic-convfluid2/base.png, from fluid2 frames 1.5 to 6 s). It breaks look rule 1, and rule 12 says nothing is drawn to a set shape. It may come from the crater-fill beat rather than the plume, but it is the first thing under the cap. The top should be ragged and boil up into the stem.
4. [major] **The same shapes every time.** At 100 t (conv100t-i) and at 1 kt (conv1kt-l) the cloud goes through the same steps: a ball, then an upside-down U (an arch), then two round balls drifting apart. The only thing that changes from shot to shot is which side is the strong one (cine.rs:1171). Benjamin will see this charge many times (ruling of 9 Dec: "we'll be seeing it a lot"). Extending his 9 Dec "weather balloon" ruling, the ending (two smooth brown spheres, 32 to 45 s) looks like a pair of balloons. Vary these per shot: how many lobes break out (1 to 3), a wind lean, how strong the roll is. Let the pair tear into ragged sheets instead of closing into balls.
5. [major] **Nothing thrown sideways.** cine.rs:1104-1110 pours six rock-laden knots out sideways, but none of them show in any frame from 1.5 to 8 s. At ground level the aftermath is a symmetric candle-flame of dust standing still from 10 to 40 s. Extending the 9 Dec ion ruling (material thrown out sideways, not one tame column): the lateral knots need enough mass and life to be seen rolling along the ground.
6. [minor] **The inside barely moves.** Across 0.5 s of the 30 fps clip, the inside of the cap changes by a mean of 1.6/255. Its brightness spread is 6.9, against 8.1 in the dust cone. The edge moves; the middle is close to flat brown. He chose B for its "subtle changes in density" (9 Dec), and here they are faint.
7. [minor] **The ending happens off screen.** In a frame that shows the crater, the cap leaves the top of the screen by about 26 s, so its split and fade are never seen (conv1kt-fluid2, 26 to 50 s). Its height is science's call [defers to science].

What works: the arch rolling over looks like a real thermal, and at about 340 m across next to 20 m trees, the scale reads.

### Lever (above 0)
- `smoke_life` (exists): push it, but only once the near-ground aftermath holds interest (finding 5).
- **`smoke_black`** (to-wire list item 3): at 1, the cap close to black (brightness about 35) with its underside lit orange. That also fixes finding 2 at the movie end.
- **`smoke_fire`** (new): at 1, fire knots stay rolling inside the lower lobes for 6 to 8 s, lighting the cap's underside. Today it is about 2.5 s, set through `fireball_life` (cine.rs:1096).
- **`smoke_roll`** (new): the speed of the rolling pair (cine.rs:1159, 0.6 × rise speed). Real 1.0, movie 2.0, so the cap visibly turns over from one second to the next.
- **`dirt_rain`** (new): rock-laden streamers falling from the cap. Real 1, movie 3 (both count and load).

### Challenge
**Hang dirt rain from the cap instead of drawing a stem up to it.** In a surface burst, ground material lifted into the cloud falls back out of it as dark, ragged curtains. Let the knots carrying rock drop out of the lobes as falling streamers, each with a puff where it lands. That one change joins the cap to the crater (finding 1) and throws matter sideways and down (finding 5). It also differs every shot, because the curtains are shed by the fluid (finding 4), and it keeps something happening near the ground after the cap has gone (finding 7). It is real at 0 and gets bigger on the lever (`dirt_rain`).

### What I'd need to see
- The fluid cloud at lever 0 and at lever 1, 1 kt.
- Three seeds at the same yield, side by side.
- 10 kt, and a buried charge.
- A framing tall enough to show the whole life, to 70 s.
- A grayscale copy of frame 14 s, to confirm finding 2 by eye.

### Confidence
Medium. It rests on measured frames and pixel samples. Motion is judged from the 4 fps clip and 3 s at 30 fps. I have nothing at other lever settings or seeds.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-convfluid2\ (base.png, gifsheet.png, cap20.png, fps30.png).
