## Cinematic critic: settling of loose rubble (slope failure, stop rule, slide dust)

**Verdict:** pass with changes. The build reads better where it reaches: the rod's impossible overhanging hook is gone and the buried 10 kt leaves a scalloped scar instead of a hump. But the most dramatic candidate (a 300 m spire) never falls, the slides happen while the blast's own dust hides them, and the slide dust doesn't read as an event of its own.

**Grade:** shared by every kind; the kinds it touches here are mostly **real**. So science sets the angles and speeds at spectacle 0. I lead on how slides read and pace, and on what goes on the lever above 0. Drawing defers to art.

### Findings
1. [major] **The headline spire never comes down.** In out/settle/spire-close.png the spire stands at 30 to 32 s, the same as in spire-close-off.png. Crop of shot-031.00 (0.5 m/px): its left flank drops about 200 m over 60 m (about 73°), and the right flank is steeper. In the probe the steepest slope is still 87° with the change and without it, and slopes over 40° fall only from 591 to 573 m (3%, heap.txt). A rubble tower toppling 30 s after the hit is exactly the aftermath event this system exists for, and it doesn't happen. Find out why it doesn't qualify. talus.rs:114 needs the top cell to pass `talus_movable`, and :217 needs it to be in `loose` with a rubbly look, so the tower's surface may simply not be marked loose. Then film it falling.
2. [major] **The slides happen while the blast's dust hides them.** In slide-close.png (6 to 9 s) the crater lip turns into a straight slope between 6.0 and 7.0 s, but it sits under the blast's own tan cloud. In rod-20-40.png (20 to 40 s, when the air clears) the ground's outline hardly changes from frame to frame. Rhythm: 180 s of watching (TALUS_S) gives no visible event after about 10 s. A slide at sqrt(2gh) (30 m/s for a 48 m drop) is over in a few frames. Real slopes also fail late, so a late failure is fair even at 0.
3. [major] **The slide dust doesn't read as slide dust.** fx.rs:365 uses `DUST.at(0.35)`, the same pale tan as the blast cloud, which fills the frame in every rod film. Puffs are 1 block, growing to 5 (`size: block`). They are thrown up at 2 + 0.15×drop m/s and out evenly to both sides (fx.rs:201, side = ±spread/2), not "rolling out low" down the slope as the comment at :358 claims. I couldn't pick out any toe dust in slide-close or rod-20-40. Make it: dark dust taken from the colour of the rock that slid, biased downslope along the ground (`way`), kept low for its first second, then rising.
4. [major] **A flat 40 by 42 m rectangle pops up on the spire.** In spire-close-frames/shot-031.00 (and 032.00) there is an untextured pale square at about x 640 to 720, y 215 to 300. It is not in the "off" film. The slide-close crops show the same thing (shot-006.40 and 006.60, a straight-edged pale block at the lip, about x 610 to 690). It reads as a glitch, and it breaks art-style §7 "one body". Where it comes from is not shown.
5. [major] **The heap leaves no heap.** In heap.txt, a 641-cell pillar (10 by 60 m) ends at 32 s only 0 to 2 m high everywhere within ±100 m, with the change and without it. That adds up to about 45 m² of the about 600. At 31 to 34° it should rest as a cone about 19 m high and 63 m wide. A talus cone at the foot of every scar is the payoff, and here it's missing (the cause and where the mass went are not shown; confidence medium).
6. [minor] **The buried 10 kt's slab hangs over sky.** In tail-conv-buried-10kt (after), shot-160 crop, a grey slab overhangs a purple gap on the right flank from 30 to 160 s. Only loose ground fails, so solid overhangs never get their "cracks, then breaking, then falling" stage (art-style.md §7, "Stages").
7. [minor] **`slide_dust` isn't in the parts table** of docs/spectacle-lever.md. Its real anchor equals today's (1.0), so moving below 0.35 changes nothing. For the nuclear and fissure films the before and after are the same at the sheet's scale, so this build adds nothing visible to them.

### Lever proposals (by name, what each does at 1)
- `slide_dust`: push the movie anchor to 5. At 1, a low wall of dust in the slid rock's own colour that rolls 3 to 5 drops downslope before it lifts.
- `slide_delay` (new, sim): at 0, failures happen when the threshold is crossed. At 1, about half the over-steep wedges are held and released at staggered times over 10 to 120 s, so the aftermath has events.
- `slide_warning` (new): at 1, the wedge's stop line draws as a crack of dark blocks, and the wedge sags 1 to 2 cells for 0.5 to 1 s with a trickle before it lets go (anticipation, then the hit).
- `slide_rumble` (new): screen shake from mass × drop. Real end 0.3 like `shock`, movie end 2.
- `runout` (new, sim): at 1, the toe's grains run 1.5 to 2 times further along the ground, like a long-runout rock avalanche (Sturzstrom).

### Challenge
Choreograph one hero collapse per blast rather than many column skims. Pick the tallest over-steep loose mass in view and fail it as one body some seconds after the hit (stretched by `slide_delay`), when the cloud has thinned. Give it a crack, a sag, then a released wedge with a darker dust wall rolling off its toe. The physics is the same, but there is now a second "sit up" beat in the aftermath, and players will learn to wait for it.

### What I'd need to see
- The spire film carried to 60 to 120 s, with a report of why its top cells aren't failing.
- A film from 10 to 60 s with `spectacle_slide_dust` at 0, 0.35 and 1, framed on one slope's toe.
- The heap probe with heights out to ±300 m and a count of cells across all states at 32 s.
- Where the pale rectangle comes from (a film with slide dust hidden).

### Confidence
Medium. It rests on the brief's frames and crops (out/critic-tmp/cinematic-settling/), heap.txt, and talus.rs and fx.rs as read. The causes in findings 1, 4 and 5 are not shown.
