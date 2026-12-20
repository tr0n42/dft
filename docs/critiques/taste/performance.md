# Benjamin's taste: the performance critic

See README.md for what goes here. The performance critic was added on
10 Dec 2026 for the performance sub-milestone.

## Rulings

- **10 Dec 2026, the start of the performance sub-milestone** (after a day
  of fluid smoke on every kind of blast, the 10 kt cloud costing 21-25 ms a
  frame). "take until 9am tomorrow to work on performance. Include the
  critics on this. the idea is to use online resources, critic feedback, and
  common sense to try getting this simulation and it's visual experience so
  a point where we can perform massive changes in short periods of time with
  the effects thereof happening in order, at 60+fps, with enoug smoke and
  mirrors to allow us the headroom to do so. ... I just think we need good
  bedrock for the critics to build their ideas off of as we implement more
  elborate things."
  *Lesson:* the bar is massive change in a short time (many blasts, huge
  blasts), not a quiet scene; 60 fps or more with headroom left over;
  events keep their order; tricks that hide cost are wanted as long as they
  hold up to the eye.
- **13 Nov 2026** (on the unit benchmark). "We need performance impacts more
  than we need actual performance now." *Lesson:* measure what each thing
  costs as it is built and record the deltas; don't optimise what isn't
  measured to matter.
- **11 Dec 2026, the fluid smoke.** "the fluid smoke definitely looks like it's moving in fast forward and it even slows down or speeds up. I think your fluid sim isn't running at the same speeds at all times. Also, smoke needs to be affected by shocks and blasts. smoke churning next to another explosion is unaffected. ... even units that fly through it should place some form of force upon it. I'd like it to be fully simulated and interact with everything that can act upon it."
  *Lesson:* an effect's simulation rate must not vary with load where it shows: a fluid that catches up in bursts or holds while busy reads as speeding up and slowing down. Steady rate first, then cost.
- **13 Dec 2026, after cutters moved between flocks were shown by stand-ins and couriers instead of flown.** Earlier the same day: "since it's so rare that we are scrutinizing the flock elements (and instead enjoying them as a whole), I think you could emulate a machine move by building sprites that aren't entities but closer to couriers ... No human can track all the cutters so shortcuts like this could save cycles." Then: "if you look at SimCity 1-4's statistical modeling of visual objects, I have no problem with simulating things with loose accuracy as long at the visuals are compelling enough to mask the shortcuts. The accuracy critic still needs to evaluate the result but the other critics can suggest cheats like this to enhance the pretty factor while still having the same outcome without the cycles dedicated to per-meter or per-drone accuracy. We've been doing this the whole time and I'd like to look for shortcuts that the human eye cannot discern."
  *Lesson:* look for cheats the eye can't discern that save cycles (statistical models in place of per-metre or per-drone work), and say where each could be seen through so it can be tested there.
- **13 Dec 2026, cutters as statistics.** "the scale of the game could benefit from cutters acting as visual representations of statistical systems while interacting with game physics only when it's applicable. I'm thinking back to a devlog from Kingmakers ... where soldiers are just graphical representations of a simulation but become real when eligible to interact with the player or some other system ... we need a way to make them beautiful, appearing to be efficient, and their full lifecycles dispalyed but with a little more of that cheating mechanism we just implemented for flock transferrence."
  *Lesson:* for the most numerous units, prefer a statistical model with staged visuals over per-unit simulation, as long as what is shown (full lifecycles, deaths, overheating, hand-overs) stays believable and the outcome the same; units become real only when something can touch them.
- **14 Dec 2026, the cutters' motion as it stood.** "review fluid motion mechanics across zoom levels and across all events for the cutters. analyze them and realize that it looks like a patchwork model that isn't smooth, with entire groups of cutters teleporting, swarms moving positions suddenly, and zooming in and out causing the cutters to re-initialize and appear to do the same thing again ... a beautiful and terrifying fluid motion with mathematical elegance but biomechanical flair."
  *Lesson:* a level-of-detail scheme that changes what the simulation does where the camera looks (the focus, far trips, catching up) can be seen through at once: he zooms, and the cutters start over. Detail may follow the camera only in how finely the same state is drawn, never in what the state is.
- **14 Dec 2026, on how the cutters are drawn.** "are the cutters being drawn as a particle system? I'm looking for cheap but entertaining ... modeling a simulation as a particle system. Just checking and seeing if that's something that will help performance."
  *Lesson:* he expects the swarm's look to come from particles driven by the simulation's statistics; propose that first, and say what it costs in milliseconds.
- **15 Dec 2026, the 1 Mt blast under the mother swarm (937,572 scrap pieces falling at once).** "whenever it would be advantageous to do so, you may put higher densities of mass than would normally be allowed to within a single block or piece of debris. This will let you create fewer particles ... So if we'd generate a million pieces, make sure that the destruction is masked behind a fireaball or some other opaque graphic, reduce the fallout to a manageable number of pieces, and then drop those pieces (while overloading them with mass) so they can be picked back up."
  *Lesson:* when a piece count explodes, cut the count and pack the mass into fewer, heavier pieces, hidden behind cover; ask for this wherever one event makes hundreds of thousands of pieces.
- **15 Dec 2026, after the 1 Mt strike on the mother swarm was cut to 29.7 ms.** "for things like destruction and pieces flying and chaos, you don't have to process all of that in on frame. If the user can't predict the velocity or trajectory of an object within a chaotic system, its generation and movement can be pushed to another frame to maintain frame time. So for example, that 29.7mx is still well over one frame in processing time, which would cause a dip. you could generate these pieces over a couple of frames as I'm sure the fireball is still present and masking their generation, smoothing frame time."
  *Lesson:* a one-off cost well over a frame is a dip even if the average is fine; chaotic work the player can't predict (debris made, thrown, settled) should be queued and spread over the following frames or ticks under cover, and judged by its worst frame, not its total.

## Verdicts on the performance critic
- **11 Dec 2026.** On hearing the performance critic sits beside the other three: "love the addition of a performance critic. I was literally going to suggest that." Its build-round findings (whole frames not counted, the two-second stall) were all taken up.

(None yet.)

### 20 Dec, power is a delta and a store
Benjamin, on whether distance should matter for power on large planets (relays, umbilicals, runners): "also the general
rule for power is that it's a delta and storage so we don't need to track every power cell movement. you're right that
it's picture only."

**Lesson.** Power distribution costs nothing in the sim: only its picture (relays, umbilicals, couriers) has a cost.
