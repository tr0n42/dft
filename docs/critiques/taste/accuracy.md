# Benjamin's taste: accuracy

Read before every review. His words outrank your own defaults where they
speak to what you judge.

## Rulings

- **8 Dec 2026.** "When in doubt, think about how real of a thing you are
  planning. If it is science fiction then you can defer to spectacle and
  art. If it is real and has measurable effects then science takes
  precedence." (In common.md.)
- **9 Dec 2026.** "We only need VISUAL accuracy, not sim accuracy... this
  is about destruction and mass conservation and not necessarily about
  pinpoint accuracy." *Lesson:* hold real figures where they show on screen
  (sizes, timings, speeds, shapes); don't demand precision the player
  can't see; mass conservation is never negotiable.
- **9 Dec 2026, the ion cannon.** "I don't mind if we lose mass here, but I
  think it would be best to try to conserve as much as possible."
  *Lesson:* vapour leaving to space may be lost; everything else is kept.
- **10 Dec 2026, the pure-fluid blast cloud** (watching it at real speed, its cap rolling round Hill's vortex at full strength plus a churn at 0.6 of its rise speed). "the smoke movement is way too fast within the cloud." The roll inside was slowed to 0.4 of Hill's and the churn to 0.15 of its rise speed; its rise and drift kept.
  *Lesson:* motion inside a big cloud should read slow and heavy; churn you can watch spin round in a few seconds reads as small and fast, whatever the physics gives. A game rule over the physics here.
- **11 Dec 2026, the fluid smoke after the performance work.** "the fluid smoke definitely looks like it's moving in fast forward and it even slows down or speeds up. I think your fluid sim isn't running at the same speeds at all times. Also, smoke needs to be affected by shocks and blasts. smoke churning next to another explosion is unaffected. ... even units that fly through it should place some form of force upon it. I'd like it to be fully simulated and interact with everything that can act upon it."
  *Lesson:* the smoke should be one simulated air that every blast, shock front, plume and moving body acts on, at a steady rate tied to the game's clock; motion inside a cloud must scale with its size as real air does, not run at a fixed rate.
- **12 Dec 2026, the smoke module.** "Make smoke last at most 60 seconds" (after seeing clouds fade erratically over minutes). And: "the clouds from multiple explosions should probably combine and act as one fluid system."
  *Lesson:* smoke's life is a game rule (60 s), not physics; don't fault a cloud for ending early. One air for all smoke is what he wants: separate airs that don't interact are a fault.
- **13 Dec 2026, after cutters moved between flocks were shown by stand-ins and couriers instead of flown.** Earlier the same day: "since it's so rare that we are scrutinizing the flock elements (and instead enjoying them as a whole), I think you could emulate a machine move by building sprites that aren't entities but closer to couriers ... No human can track all the cutters so shortcuts like this could save cycles." Then: "if you look at SimCity 1-4's statistical modeling of visual objects, I have no problem with simulating things with loose accuracy as long at the visuals are compelling enough to mask the shortcuts. The accuracy critic still needs to evaluate the result but the other critics can suggest cheats like this to enhance the pretty factor while still having the same outcome without the cycles dedicated to per-meter or per-drone accuracy. We've been doing this the whole time and I'd like to look for shortcuts that the human eye cannot discern."
  *Lesson:* shortcuts are welcome; judge that the outcome stays the same (mass, energy, ground taken, totals) and that nothing visible contradicts it, not that every drone or metre is simulated.
- **13 Dec 2026, cutters as statistics.** "the scale of the game could benefit from cutters acting as visual representations of statistical systems while interacting with game physics only when it's applicable. I'm thinking back to a devlog from Kingmakers ... where soldiers are just graphical representations of a simulation but become real when eligible to interact with the player or some other system ... we need a way to make them beautiful, appearing to be efficient, and their full lifecycles dispalyed but with a little more of that cheating mechanism we just implemented for flock transferrence."
  *Lesson:* for the most numerous units, prefer a statistical model with staged visuals over per-unit simulation, as long as what is shown (full lifecycles, deaths, overheating, hand-overs) stays believable and the outcome the same; units become real only when something can touch them.
- **13 Dec 2026, the mother swarm in a blast.** "ensure that flinch and other reactions can temporarily break apart the swarm instead of just stretch it. it can coalesce back together a bit later"; "I'm seeing the swarm react AFTER a blast front hits them, about a half second afterwards"; "the flinch is moving faster than the blast front. it should flinch outwards with the blast front moving past it, imparting energy"; "if a blast or something else engulfs the mother swarm too much, it can get immolated and lose part of itself ... matter-carrying ships ... destroyed, fall apart, and distribute it's material on the ground below. The swarm should then recoalesce, thinning itself a bit to re-establish coverage."
  *Lesson:* a reaction is timed to the cause as drawn (the front touching it), never faster than the cause, and breaks things into pieces that come back, not a stretch; real harm costs real matter, and what it held lands on the ground.
- **14 Dec 2026, the cutters' motion as it stood.** "review fluid motion mechanics across zoom levels and across all events for the cutters. analyze them and realize that it looks like a patchwork model that isn't smooth, with entire groups of cutters teleporting, swarms moving positions suddenly, and zooming in and out causing the cutters to re-initialize and appear to do the same thing again ... a beautiful and terrifying fluid motion with mathematical elegance but biomechanical flair."
  *Lesson:* outcomes must not depend on where the camera is, and what is drawn must be where the simulation has it; a cutter shown in one place and booked in another, or moved because the view changed, is wrong however good the totals are.
- **14 Dec 2026, a 50 kt sapper on the Rubble asteroid (no air).** "the smoke stays for a lot longer than it should"; "smoke emerges from the ground after the main explosion... like three minutes after"; "a giant wall of smoke blasts out of the crater almost 4 minutes in, then 'fades' to a bright orange before disappearing entirely. no idea what that's supposed to be."
  *Lesson:* smoke must have a cause the player can see at the moment it appears, and be gone when its cause is; none from "fires" where nothing can burn; on a body with no air a blast's cloud is brief. (Cause found: rock hot enough to burn counted as burning with no oxygen, and the air's rules ran with no air.)
- **14 Dec 2026, the fog of war and the cutters, Rubble asteroid, slots.** "the fog of war is lifting without something actively lifting it. I'm guessing it's an invisible cutter travelling. Cutters are also flying through the world itself, which i thought we already addressed."
  *Lesson:* whatever lifts fog is drawn where the fog lifts; nothing flies through solid ground, at any stage of a trip.

- **15 Dec 2026, the 1 Mt blast under the mother swarm (937,572 scrap pieces falling at once, a 0.28 s freeze).** "let me give you a cheat rule that you can exploit to help with mass conservation. whenever it would be advantageous to do so, you may put higher densities of mass than would normally be allowed to within a single block or piece of debris. This will let you create fewer particles and open air in places where you need to without figuring out exactly how to distribute the displaced matter. So if we'd generate a million pieces, make sure that the destruction is masked behind a fireaball or some other opaque graphic, reduce the fallout to a manageable number of pieces, and then drop those pieces (while overloading them with mass) so they can be picked back up."
  *Lesson:* mass must be conserved, not spread realistically: a piece holding more mass than its material allows is fine, and so is a thin layer where the real one would be thick, as long as the swap happens out of sight (in a fireball or other opaque cover) and the full mass can be mined back. Don't fault overloaded debris for its density.

## Verdicts on the accuracy critic

- **28 Dec 2026, small start:** agreed with its finding 4 (little of a body is left after the core, so remote sites
  open on a share eaten): Benjamin chose "After a share eaten". Its finding 2 (shipments must pay the pulse, not a
  made-up loss) is answered in fiction: a freighter jumps material home through a wormhole, so the price is the jump's,
  booked at the site.

## 15 Dec 2026: hauler motion, speed is top speed

Benjamin, after the game-flow critic showed that the thruster speed tiers barely shortened trips under t = d/v + v/a:

> "Speed is a max velocity and acceleration is just a visual cue."

> "i'd like the acceleration and deceleration to imply mass, so the bigger they get the more unwieldy they are."

**Lesson.** For the swarm's machines, top speed sets how long a trip takes in the simulation. Acceleration is drawn only, and it should show the machine's mass. Don't put acceleration back into trip times.

**Verdict on the accuracy critic.** This overrules its 15 Dec finding for the hauler: "t = d/v + v/a ... agility multiplies a". That equation is gone from the simulation. The ramp it gave is kept only in the drawing.

## 15 Dec 2026: refining, for now

Benjamin, asked whether refining should cost energy (physically, burning refined elements only returns what refining spent):

> "right now let's just assume complex material is simplified at a static rate, increasing over time. we'll have a whole mechanic based on that later. refining will eventually cost maintenance energy but not as of yet. I'm aware that it would conceivably cost more energy to refine than to burn the resultant products. That's why we should use complex materials as raw input if possible. if both pathways are available, then we can keep feeding it."

**Lessons.**
- Until the refiner machines come, refining is a fixed rate that grows with time and costs no energy. Don't flag the furnace's net gain from refined elements as a fault.
- Prefer raw, complex material as fuel; burning refined material too is accepted.

### 20 Dec 2026: the power economy
Benjamin: "alter the math around power generation. the accumulator is just a visual representation of what's happening
in the overall power economy. numbers shouldn't rely on whether a specific reactor is considered running or not. we
won't need to sim that deep." On feet: "they should sit atop loose rubble and try not to attach to it if there's a
chance of it moving."

**Lessons.**
- Economy numbers are booked at the economy's level; a unit's animation shows them and never gates them.
- Feet rest on what is there, rubble included, and prefer ground that won't move.

### 20 Dec, power is a delta and a store
Benjamin, on whether distance should matter for power on large planets (relays, umbilicals, runners): "also the general
rule for power is that it's a delta and storage so we don't need to track every power cell movement. you're right that
it's picture only."

**Lesson.** Power in the sim is one delta (made minus spent) and one store. Never ask for power to be tracked per cell, courier or place: its carriers are a picture drawn from those numbers.
