## Cinematic critic: tutorial 0, how the swarm builds and how the run ends

**Verdict:** rework. The run reads well. The ending does not: the prize is never seen, the fleet breakdown plays to an empty screen, and the swarm leaves behind a UI panel.

**Grade:** fiction. Spectacle leads on what happens, within conservation (mass back, the haul kept). Art decides how it is drawn. The economy numbers are judged here only for what they put on screen.

What works: whole.png reads the meal clearly. The black disc shrinks to a sliver over twelve frames.

### Findings
1. [blocking] **The prize never shows, and its harvest looks like an explosion.** The core is 20 m in radius, about 15 px at about 2.6 m/px (the 1 km disc is about 380 px at 513 s). In finish.gif frames 0-22 (1795-1810 s) the centre is a grey jumble with no iron body you can pick out (my crop: out/critic-tmp/cinematic-tut0/core_close.png). The game has no harvest beat: prize.rs:81 only calls `exit_begin`, and "prize" turns up in game code only in runtree.rs and treepage.rs. The one big beat is the yellow shower from 1813.8 to 1826 s. I could not trace its cause. It radiates outward, so it reads as the core being destroyed, not taken. The minute from 91% to 100% (1758-1812 s) is free time for anticipation and is wasted. Fix: draw the core in its rung's material, glinting through the last rubble from 90% on. On the last cell, a winding funnel of cutters lifts it into the ring (the 14 Dec whirlpool ruling, run in reverse), with sparks drawn in toward it rather than flung out.
2. [major] **The breakdown is a counter over an empty sky.** About six ships are visible at 1836 s. From 1845.8 s the screen shows none, yet SHIPS LEFT reads 30, then 16 (1859.8 s), then 2 (1873.8 s) (gif_scrap frames). The ships you can see wink out block by block where they sit (zoom3; storage.rs:900-935), and nothing flies to the swarm. The build has a sleeve of drones and carriers (storage.rs:19-21); the breakdown drops them. That breaks the spirit of "nothing from nowhere". Fix: call the fleet into view first, then unbuild each ship with the same sleeve in reverse, carriers streaming its blocks into the ring.
3. [major] **The haul doesn't show.** At 1875.8 s the swarm is the same thin speckled band as at 1029 s, though it now holds 1.85 Mt. Extending the 20 Dec ruling (power shown as fat or starved) and the 15 Dec ruling (mass shown in motion): the ring should thicken and take on the ore's colours as each ship folds into it, then ease out heavily when it leaves.
4. [major] **The departure is hidden.** The arc forms at the top of the ring, under the DEPARTURE panel. At 1895.4 s it is a faint smear at the panel's lower edge (crop top_1.png), and at 1915 s it is gone. `arc = 0.15` rad either side at roughly a 160 px ring radius makes an arc of about 50 px: too small to read as the swarm leaving. `out_m = 5000` carries it off a frame about 3.3 km wide within seconds. The circle closing into an arc (1878-1895 s) appears in no still, so I can't judge it. Fix: move the panel clear of the arc, use an arc of 0.5 rad or more, and hold a beat before the climb.
5. [major] **Too long for something seen every run.** It is 102 s from the core taken (1813 s) to gone (1915 s), in three phases run one after another, and about 30 s of that shows nothing. The 9 Dec ruling: what repeats must stay good on the fiftieth viewing. Aim for about 45 s: breakdown overlapping recall, departure about 20 s.
6. [major] **The cargo ships sit outside the swarm, as clutter.** In f1606 the ring's outer radius is about 250 px, and the ships sit 297, 318 and 366 px from its centre, against storage.rs:26 ("sits inside the swarm"). Lanes stack outward as the ship count grows (storage.rs:790-803). Twenty-six hulls of about 150 m around a 1 km rock read as debris. Fix: cargo-x4 (7 ships). Better still, extending the director's "a segment grows" (docs/art-direction/2026-12-20-ship-redesign/direction.md:141) to cargo: a few hulls in one lane that lengthen as the meal grows.
7. [minor] **Numbers, for the screen.** Prefer c5-s15: it keeps the 9,487 cutter peak (the locust mass is the show at this zoom) with 54 haulers, 7 ships and 35.9 min. Bigger hauler loads also mean heavier easing (15 Dec). The cap and growth sets (max4000, growth) shrink the swarm. Let the idle cutters feed the swarm's hunger (the "Hunger" boil in swarmview.rs): a starving ring boiling while the last rock goes is ready-made anticipation.

**Lever parts to add:**
- `core_glint`: 0 none; 1 the core pulses through the rubble from 90%, with `slow_motion` on the last cell.
- `swarm_engorge`: 0 ring unchanged; 1 ring twice as thick and ore-tinted.
- `scrap_carriers`: 0 blocks wink out; 1 every block flown in as a carrier.
- `depart_follow`: 0 fixed camera; 1 the camera pulls back and follows the arc for about 3 s.

Push the existing `swarm_boil` toward 1 during the core's last minute.

### Challenge
Make the end one gesture, not three panels. The last cell goes, the core is lifted into the ring, and the ring closes round it. The ships fold inward, peeled into ropes that stream into it, while it contracts and thickens. The arc then leaves with the core at its head, its colour showing the rung. One focus throughout (art-style §7), and about 45 s. It also gets variety from each run's core and swarm size, which matters for an ending seen every run.

### What I'd need to see
- A tape of 1876-1900 s at 4 fps (the circle closing to an arc).
- The cause of the 1813.8 s burst.
- The core alone at 1 m/px from 90% to 100%.
- A frame where every one of the 33 ships is on screen.

### Confidence
Medium. It rests on the stills, the finish GIF (which ends at 1880 s, before the departure) and the code above. Measurements are ±10 px.

### Questions for the director
1. How should a 15 px core look in blocks so it reads as a prize, with each rung on the ladder telling apart?
2. What is the signature motion of the swarm folding a ship into itself: the build sleeve run in reverse, or the hull peeling into ropes?
