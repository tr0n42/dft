# Proposal: the mother swarm redrawn as a living statistical swarm (13 Dec 2026)

Benjamin, 13 Dec 2026: "redesign the mother swarm to fall in line with the
established art style. it should also use those statistical mechanics the
flocks themselves use along with some varied behavior within the mother
swarm." The same day, on cutters: "ravenous insects, locusts would be the
closest thing, but we want some elegance and artistry in their formations
and flight patterns. terrifying elegance with some primal hunger"; and on
shortcuts: "I'd like to look for shortcuts that the human eye cannot
discern."

## What there is now (game/src/swarmview.rs)
- A band along an arc high over the body (src/swarm.rs `Mother`: centre,
  reach, radius; thickness from the stockpile it holds at 50 kg a square
  metre). Its middle line wanders and its thickness swells with slow waves.
- Three layers of square specks (far, middle, near): each speck a hashed
  position across the band, drifting back and forth on a sine; sizes 0.65 /
  1.0 / 1.35 of 1.6 m, opacities 0.55 / 0.8 / 0.9 (any value, not quarters),
  a greenish grey with a hint of the lights' colour.
- Currents: streams of dots zipping along the band in loops, fading in and
  out over 7 s lives (continuous opacity), with four-dot trails.
- Storage ships, haulers, the factory and the stockpile sit inside it.
- It knows nothing of the swarm's numbers: how many drones rest in it, are
  built, drop to flocks or come back.

## The proposal
1. **Numbers from the simulation, drawn statistically.** The mother swarm is
   the swarm's reservoir: cutters resting in the pool, cutters just built,
   haulers idle, couriers. The simulation sends counts (resting, built a
   second, dropping a second, hauler unloads); the band's density and
   behaviour follow them. A busy swarm (everyone out working) is thin and
   calm; an idle one (a big pool, nowhere to work) boils.
2. **Drawn as the swarm's own machines, in the art style.**
   - Close in, its members are cutters drawn with the generated designs
     (machines.rs, quarter-metre cells, hard edges, the machine palette,
     eyes in the lights' colour) and, deeper in, darker versions of them.
   - Further out, marks on the pixel grid in the machine palette's steps
     (no opacity but quarters; depth by palette step, not by alpha).
   - No continuous fades: currents and members enter and leave behind
     storage ships, in the dense core, or past the band's ends.
3. **Varied behaviour (pure functions of seed and time, as slots are):**
   - **Murmuration groups:** the band is made of sub-swarms of 50-500 that
     drift along the arc, stretch, split and merge, with density waves
     rolling through them (starling-like); each group a seeded path.
   - **Hunting currents:** ribbons that tear along the band and dive in
     loops, faster and more of them as the pool grows (hunger).
   - **Feeding columns:** streams down to flocks when cutters drop (the
     simulation's drops, statistically) and up from haulers when they
     unload, linking the swarm to the work below.
   - **Growth edges:** where the swarm grows, its ends swarm forward,
     denser and quicker.
   - **Restlessness:** the band's turbulence and speed follow how many rest
     (idle hunger) against how many work.
4. **Cost:** members and groups evaluated only in view, on all cores, capped
   by pixels (as the specks are now: 0.2 ms a frame whole-planet after
   today's change).
