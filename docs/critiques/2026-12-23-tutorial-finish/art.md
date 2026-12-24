## Art critic: tutorial 0, how the swarm builds and how the run ends

**Verdict:** rework. When the ships are broken down they fade out where they sit, outside the swarm, and nothing carries them anywhere. The cargo ships fly in stacked rows outside the ring. The departure isn't shown.

**Grade:** fiction (the swarm's economy and machines). Spectacle leads on what happens. I lead on how it's drawn: the machine vocabulary, placement, motion and palettes. The economy and director numbers matter to me only for what they put on screen. There is no art direction for cargo ships or the tutorial's exit in docs/art-direction/ (the 2026-12-20 ship folders cover energy ships). No standing style choice applies.

Scale: I estimated about 2.3 m a pixel. The asteroid is about 440 px across in whole.png at 513 s (220 px in the half-size tile). The ring's middle sits about 230 px from its centre in f1606.png (centre about 640,358).

### Findings
1. [blocking] **Breakdown takes the ships apart with no crew and sends nothing anywhere.** In zoom3.png the ship turns into a loose scatter of specks and is gone by 1852 s. At 1846 s my pixel count of what is left is about 64 screen px of the swarm's mint light colour, 30 of rust and 160 of grey. The light is spread over the whole hull, not on an edge. Nothing moves toward the ring. The code agrees with the film:
   - Blocks are dropped from the hull's picture, in an order from the middle outward with 0.4 of noise (game/src/storage.rs:508-518, 910-936).
   - The builders and carriers are drawn only until the ship is formed (`age >= f.gone_s()`, storage.rs:1010). The breakdown has no drones and no couriers.
   - The energy barges do the same, "in a scattered order" (eships.rs:1934-1940).

   This breaks Benjamin's rule that nothing comes from nowhere or vanishes without a destination (21 Dec, docs/claude-memory/courier-lifecycle-rule.md). It also breaks his own words for this exit, that the materials are "added to the swarm". The scattered flare reads as static (12 Dec: block-by-block dither "looks like static"). It should be the build run backwards: the builders' sleeve comes back, and couriers lift each block, in its own colour, from the edge inward and fly it into the band. The band should visibly take the 1.85 Mt in. Right now the ring is unchanged from 1837 to 1876 s (end.png).

2. [major] **Cargo ships sit outside the swarm in stacked rows.** In f1606.png the ships are about 50, 75 and 120 px beyond the ring's outer edge, roughly 115-275 m. The header's claim that each "sits inside the swarm, behind its nearer layers" (storage.rs:26) is false on this body. The cause is the lane rule:
   - Lanes stack outward from -0.7 of the band's height, each the height of its tallest ship plus an 8 m gap (storage.rs:794-804).
   - Each lane holds 45% of the arc (storage.rs:533). On a ring about 3.3 km round that is roughly 11 ships of about 125 m, so 26-33 ships make three lanes or more.

   In finish6.png at 1820-1830 s, three hulls ride side by side in parallel lanes. That is a ladder, and Benjamin rejected rows and ladders and any readable geometry in the swarm (14 Dec, twice). I am extending his 23 Dec ruling that structures sit inside the swarm and not beside it: the hulls must stay within the band's thickness, staggered, never side by side.

3. [major] **Too many hulls to read.** With 26 ships at the peak and 33 at the breakdown, the ships are what fills the end of the run. The sweep's cargo-x4 rows give 7 ships for the same haul (sweep.csv). For drawing, I prefer the fewest hulls: c5-s15, or c5-s15-max4000, which also brings haulers built down from 231 to 53-54 and drops the 180 recycled. With those numbers the band can hold every ship, and 7 breakdowns can each be watched.

4. [minor, outside scope if this is a blast] **The core burst is thin lines.** At 1820 s (finish6.png, top right; my crop at 3x) the burst is radial streaks 1 px wide and 8-15 px long. That breaks art-style.md §1 and explosion-rules §2.1 ("no thin lines"). If this is the shared blast-spark painter, ignore it here.

### Challenge
Cargo storage should grow the way the energy ships already do: a few hulls that get longer by adding hold segments (eships.rs:1934, "the newest segment budding"), not by adding new ships. That gives the two kinds of ship one look, and the count stays low whatever the economy is set to. A long ship fits along the band without a second lane. And breaking down three long hulls, segment by segment, as streams of couriers fly into the ring, makes a far better finale than 33 ships fading out in space.

### What I'd need to see
- Tape from 1876 to 1896 s at 0.5 s steps. The ring is whole at 1876 s and gone by 1895 s, and no arc shows in either departure frame (end.png). The drawn swarm follows the sim with a 0.4 s lag when it leaves (swarmview.rs:536), so it could pop.
- A tape of one ship being broken down at 0.25 m a pixel, so it can be judged frame by frame.
- A hauler being recycled. It isn't shown.

### Confidence
Medium-high on findings 1 and 2, where the film and the code agree. Medium on the distances, which are estimates from composites. Low on the departure, which isn't shown.

### Questions for the director
1. How should a cargo ship be deconstructed? (a) The build run backwards: the sleeve wheels round the ship while carriers fly blocks into the band. (b) Couriers wrap the hull and peel it, like the 15 Dec in-place upgrades. (c) The ship sinks into the band and its blocks scatter among the swarm's drones. Which, and in what order of blocks?
2. Where should cargo ships sit on a 1 km body, where the band is only about 50 m thick? Inside it, thicker than the band itself, or above it like the energy ships? And should cargo holds bud in segments like the energy ships, instead of the swarm adding hulls?
3. What should the departure arc look like: how long it is, how thick, how fast it forms, and which way it leaves the frame?
