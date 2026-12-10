## Cinematic critic: conventional charge's rising cloud as a fluid (trial, `fluid_smoke`)

**Verdict:** pass with changes. It is a clear step up from the painted cloud, but the aftermath peaks late and then vanishes in about 6 s. At every yield it settles into the same mirror-image two-lobed cap.

**Grade:** Real, so science leads at lever 0. My spectacle proposals go on the lever (0.35 and above), and the look itself is art's call.

What works: compared with the painted puff-on-a-matchstick, the cap has real mass (by eye at 22 s, 1 kt: about 600 m wide fluid against about 280 m painted). The dirt-rain skirt hanging from the cap at 32 to 40 s, like a jellyfish's, is the best image in the film.

### Findings
1. [major] **The cloud is cut off at its biggest moment.** I counted cloud pixels in r4-1kt-frames (x 380-1020, y 0-560). The count grows to its peak at 38-40 s (37,500), and the dark core keeps thickening right up to then. It is still 34,500 at 44.5 s, falls to 5,200 by 50.5 s and is gone by 52.5 s, so 85% of the cloud goes in 6 s. That is slow in and fast out, the reverse of look rule 5 (docs/explosion-rules.md:260). It also dissolves as holes across the whole cap at once rather than from the edge (crop 1kt-fade, 44-50 s). Nothing is left over the crater afterwards, so the aftermath "holds events" fails (art-style.md §7, "Consequence"). Instead the cloud should peak in mass by about 20 s and then spend 30 s or more shearing and thinning from its edges, and the stem should go first. A low haze should stay over the crater.
2. [major] **A mirror-image two-lobed cap with a cleft (reads as a pair of buttocks) at all three yields.** You can see it in r4-100t at 22 and 32 s, r4-10kt at 32 and 45 s, and r4-1kt at 22 s (crop lobes.png). Two lobes in section is a real vortex ring, but the cleft comes from an empty middle: the stem has broken away from the cap since about 14 s (1 kt 14 and 22 s; at 100 t, 22 s, a lone ball floats in the gap). That breaks "one body" (§7). The 9 Dec ion ruling counts tidy, symmetric plumes as a finding. The fix is to keep the stem feeding up the axis into the cap until late in the cloud's life, so the middle fills and it reads as one mushroom.
3. [major] **`smoke_lean` never reaches the body.** `side_k` is used only on the rim knots (game/src/cine.rs:1107, 1173). The Hill vortex (`plume::hill`, cine.rs:1203), the 90 starting knots and the 8 laden side knots (1132-1138, which alternate sides) are all symmetric. So even at lever 1 the cap stays mirrored. At 1, lean should push the vortex itself off-centre: one core stronger and higher, and its centre offset sideways by about 0.3 of its radius, so the cap rolls over to one side.
4. [major] **The stem's foot is a still, flat-filled gumdrop.** From 22 to 48 s a dark teardrop about 230 m wide sits on the crater at 1 kt and barely moves (crop 1kt-base). Its core is one flat colour (RGB 70,57,52, spread of 2 to 4 levels per channel). It reads as a mound of dirt, not living smoke, which runs against what he chose B for on 9 Dec ("subtle changes in density"). It should churn, thin and roll out along the ground as a low skirt (flow.rs).
5. [major] **Every yield has the same arc on the same clock.** At 100 t, 1 kt and 10 kt it goes ball (2-4 s), mushroom (8-14 s), two lobes (22-45 s), gone by about 50-60 s. A 10 kt cap shows nothing that a 100 t cap lacks. The sapper digs, so it will be seen hundreds of times (extending the 9 Dec repetition ruling). The arc should change with yield, for example a longer life and more side throw as yield grows.
6. [minor] **The early cloud is a round ball** at 2-4 s (1kt-early crop; r4-100t at 2 s; r4-10kt at 4 s), which is the 9 Dec "weather balloon". It needs a ragged, lopsided edge from its first frame.
7. [minor] **Weak value contrast.** At 22 s the cloud's median brightness is 74 against the sky's 88, and its lit top (93) is lighter than half the sky. It stands out by hue only, so blockout fails at a glance (§7).
8. [minor] **Game feel:** the lowest second runs at 27.9 fps against 59.7 painted (brief). A hitch while you watch your blast drags on every repeat.
9. [minor] **Clutter at the foot:** cream flecks inside the lobes (100 t at 22 and 32 s) and the crater-dust beat's pale box, still under the stem at 18-21 s (30 fps crop), read as speckle against the fluid.

### Lever proposals
- `smoke_lean`: make it act on the vortex (finding 3).
- `smoke_life` to 1.8 at 1, but spent on the slow tail of finding 1, not on a longer peak.
- New: **`smoke_black`** (black smoke share, item 3 on the to-wire list): at 1, inky black lobes with an orange-lit underside for the first 5 s.
- New: **`smoke_throw`** (laden side knots: today 8, 3x at 1, 20 to 70 degrees, each trailing falling dirt). This extends the 9 Dec "out sideways" ruling.
- New: **`smoke_roll`** (how fast the ring turns, 2.5x at 1). By my count at 18 s only about 5% of cloud pixels change per frame, so the roll can't be followed.
- New: **`dirt_rain`** (streamer length and darkness, 2.5x at 1, reaching the ground).

### Challenge
**A second bubble.** Feed one or two later, smaller, hotter thermals up the stem, seeded per shot at 8 to 15 s, so they punch up through the cap's crown. Leapfrogging vortex rings are real fluid behaviour. This gives the aftermath a second beat (§7 consequence), breaks the mirror lobes, fills the cleft, and makes every shot different on the fiftieth viewing. That is better than turning up noise. At the lever's movie end, add a third bubble and a wider punch.

### What I'd need to see
- A clean 30 fps capture. In r4-1kt-30fps, every third frame is identical in both cloud and sky, so I can't judge smoothness frame by frame.
- The same 1 kt shot at lever 0 and at lever 1.
- A buried charge with the fluid on.
- Two seeds at 1 kt side by side, to judge variety.

### Confidence
Medium-high on the arc, the symmetry and the stem, which rest on frame measurements and the code. Low on smoothness, because the film drops frames.

Crops I made are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-conv-fluid-4\ (1kt-crops.png, 1kt-early.png, 1kt-30fps-b.png, 1kt-fade.png, 1kt-base.png, lobes.png).
