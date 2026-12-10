## Cinematic critic: conventional charge's rising cloud as a fluid (round five)

**Verdict:** rework. The cloud's density moves, which is good, but it pops twice as it fades. It is the same two-balloon heart at every yield. Nothing happens in it after about 5 s. And at lever 1 it heads towards a nuclear mushroom, not a movie explosion.

**Grade:** Real. So at spectacle 0 science leads on the shape, the life and the colour, and my spectacle goes on the lever above 0. Anything I say about lever-0 timing defers to science.

### Findings
1. [blocking] **It pops twice in its aftermath.** This breaks look rule 11 (docs/explosion-rules.md:313) and his 3 Dec ruling against things that "jarringly stop". Pixel counts on r7-1kt-frames, box x 380-1020, y 60-640:
   - **33.50 to 33.75 s:** the stem's dark core drops from 5,048 dark-brown pixels to 831 (84% gone) in one quarter-second frame. The underside of the cap drops from 18,307 to 13,316. The stem goes from brown to a pale lilac ghost in one frame.
   - **44.75 to 45.00 s:** the cap's area drops from 14,582 to 10,627 pixels (27%).
   
   My best guess at the cause is the hand-over of knots to gas (game/src/plume.rs:656-670). A handed knot is redrawn at `dust/24` times its envelope, which for stem knots is a small share of how dark it was drawn. Hand them over at the same darkness, or fade each one out over 2 s or more. Confidence in the cause: medium. The pops are measured.
2. [major] **Two balloons, and the same picture at every yield.** I'm extending his 9 Dec weather-balloon ruling. From 1.75 to 3 s the cloud is a round dark ball with a flat bottom (r7-1kt 2.25 s). After that the cap is two round lobes with a cleft between them, at 100 t (14 and 22 s, which read as a heart or buttocks), at 1 kt (8 to 40 s) and at 10 kt (45 s). Each lobe is round at full size and ragged only at the pixel scale. There are no billows in between (about 10 to 30% of a lobe's radius), which is what makes real smoke read as cauliflower. On screen the cap at 22 s is about 240, 220 and 230 px wide at 100 t, 1 kt and 10 kt, so the yield option only makes the same thing bigger.
3. [major] **No beats after about 5 s.** The second bubble (game/src/cine.rs:1204-1222, due between 8 and 23 s) can't be seen punching through the crown: I checked every second from 9 to 24 s at 1 kt. From 30 to 44 s the shape doesn't change while its area halves (45,601 to 22,361 px), so the last 40% of its life is a still picture fading.

   The laden knots thrown to the sides (cine.rs:1138) don't read at 1 kt: in the crops from 1.25 to 4.5 s nothing dark leaves the ball. They show only at 10 kt (8 to 14 s, on one side) and as one small puff at lever 1 (14 s). His 9 Dec ruling asks for material "out sideways", and this charge doesn't show it.
4. [major] **Lever 1 heads towards the wrong film.** At 45 s on r7-1kt-lever1 the cloud is a smooth, calm, symmetric dome on a fat stem: the nuclear silhouette, and calmer than at 0.35. Its fire at 4 s is a rash of red specks over a brown ball, not fire rolling up into smoke, and its colour is the same brown as at 0.35. The movie version of a conventional blast is a fuel fireball rolling into black smoke. Lever changes:
   - `smoke_lean`: raise the movie anchor from 2.0 to about 4. Today at 1 it gives about 7° of tilt (cine.rs:1271), which is gone by 38 s. Let the lean build up over the cloud's life, so the cap ends sheared over to one side.
   - New part `cloud_fire`: at 1, fire knots ride up into the ring's two cores and stay orange to black for 3 to 5 s. At 0, it is gone in tenths of a second, as today.
   - New part `cloud_black`: wire the queued "black smoke share" (docs/spectacle-lever.md:70), with oily black and orange at 1.
   - New part `cloud_shred`: at 1 the cap breaks into 2 to 4 thermals of uneven size that leapfrog one another, with debris knots punching out at 30 to 60°.
   - New part `side_throw`: the laden side knots, from 8 today to about 24 at 1, with dirt streamers behind them.
5. [major] **It costs the blast its smoothness.** The worst second at 10 kt runs at 25.0 fps with the fluid on, against 59.8 painted, and 24.5 ms of game work per frame against 10.9 (perf/fluid.csv, measured on c66276a, before the sky-lighting commit). The slowest second falls on the blast itself, every shot, in an idle game where blasts repeat. Re-measure on 233b009.
6. [minor] **The cloud judders at 20 steps a second.** In r7-1kt-30fps-frames, one frame in three changes about 85 pixels in the cloud box against about 5,500 in the others, so the motion goes 0-1-2. The cause is plume.rs:33 (`STEP_S` = 1/20 s) with no blending between steps. He accepted the same thing on the ion's plume, so this is minor.
7. [minor] **Its life barely grows with yield.** By eye the cloud is gone at about 46 s (100 t), 50 s (1 kt) and 55 s (10 kt): 1.2 times longer for 100 times the yield. **[defers to science]** at 0. On the lever, the bigger shots should earn a longer aftermath.
8. [minor] **The stem's foot reads as a hill.** From 22 to 33 s the stem's foot is a dark cone about 200 m wide with a smooth pale sheath (1 kt, 26 s). It reads as a hill on the crater rather than dust being drawn up.

### Challenge
**Let the blast's own debris tear the cloud.** The ion's plume, the one he called "fantastic", is stirred by the chunks flying through it (game/src/ion.rs:579-590). The conventional cloud is fed no stirs at all (`&[]` at game/src/cine.rs:1250), so the rock this blast throws passes through its cloud without touching it.

Pass in the sim's thrown rock (big pieces, rim ejecta) as stirs. That would:
- give the cloud its fingers, holes and torn flanks from the real crater, different every shot: variety for free;
- add mid-scale structure that a noise term can't;
- put the chaos on the lever through parts that already exist (`big_pieces`, `ejecta_speed`), so lever 1 gets messier rather than calmer;
- stay honest at lever 0, since real surface bursts do throw dust jets along their ejecta.

That is his 9 Dec lesson ("torn by debris sells the chaos") applied where it is missing.

### What I'd need to see
- A film from 30 to 50 s at 30 fps after the pop fix.
- The second bubble filmed from 8 to 24 s at 30 fps, cropped to the cap.
- A 10 kt shot from 0 to 15 s at full size, showing the side knots.
- The cost re-measured on 233b009.
- Two shots at the same yield with different seeds, to judge variety.

### Confidence
Medium-high. The pops, the sizes and the frame steps are measured from the frames. The cause of the pops and how bad the judder is in live play are inferred.

My crops and contact sheets are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-conv5\ (pop.png, h100.png, bub.png, stem.png, l1.png).
