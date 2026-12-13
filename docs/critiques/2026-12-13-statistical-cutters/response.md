# Response: cutters as a statistical flock (design stage, 13 Dec 2026)

Verdicts: accuracy, cinematic, art and performance all pass with changes.
Benjamin approved going ahead ("proceed") with his rule for the behaviour:
"cutters should behave like ravenous insects, locusts would be the closest
thing, but we want some elegance and artistry in their formations and flight
patterns. terrifying elegance with some primal hunger mixed in." The revised
design is design-v2.md (this folder).

Three critics gave the same challenge (accuracy: "addressable implicit
cutters"; art: "make each actor a pure function, not an object"; cinematic:
"make the actors' script the simulation's truth for position"). **Accepted**:
it replaces layers 2 and 3 of the proposal. A cutter is a slot (flock, i);
its stage and position at a time are a pure function in the sim crate of the
flock's trip schedule. The simulation never steps a slot; a blast, slide or
lava front works out the slots near it; the game draws the same slots.

## Performance
1. Wrong bottleneck (major): **accepted**, done first (1b9caa1): the mother
   swarm's drawing at far zoom 12 ms a frame -> 0.2, 60 fps whole-planet
   with 1.5M cutters asked; the pool round's flock opening (53-174 ms) fixed.
   Mid zoom remains held by sand and heat (open, separate from cutters).
2. The per-second lump mislabelled (major): **accepted**: split (DFT_SLOW);
   it was allocate's flock opening, not far.rs; fixed.
3. Cost still grows with cells cut (major): **accepted** as stated; the
   claim is now "per cell cut and per flock, not per cutter trip event".
4. Promotion is a step spike (major): **accepted**: nothing becomes an entity.
   Kills and throws are settled from the slots inside each distance shell
   at the front's arrival (hash-seeded); thrown ones are drawn as actors
   (game) and their scrap and spilled cargo booked by the simulation.
5. The far budget follows the machine's clock (major): **accepted**: noted
   for the build: the flock model's grain is chosen by distance from the
   view, not by measured cost; re-bless on purpose.
6. Choreography O(n^2) (minor): **gone** with slots (no search).
7. Memory gains uncounted (minor): **accepted**: to be measured (dead drones
   kept, plan slots, legs).
Challenge (measure the ceiling first): **partly**: step 1 found and fixed the
current misses; the per-cutter ceiling will be measured on the first stage
against today's model on the same plan.

## Accuracy
1. Energy pool invents deaths; fuel never leaves transit (major):
   **accepted**: fuel is a kg flow out of the flock's pool booked as vented,
   at both grains; starvation only on empty legs longer than tank / upkeep.
2. Heat needs a threshold, not a rate (major): **accepted**: a heat
   histogram per stage moved by the fixed relaxation map; deaths when a bin
   crosses the melt point; wear by age cohorts, worn-out cutters recycled at
   the hauler (no scrap), as today.
3. Blast kills by distance and arrival (major): **accepted**, with slots;
   the dead are thrown with the survivors (the 0,0 velocity fault fixed).
4. Chaining (major): **accepted**: a slot's trip is a whole trip (out, the
   cells until 90% full, home); lookahead at least the longest flight in
   view; part-cuts and lava sips kept through `progress`.
5. A dead cutter's cargo (major): **accepted**: kg pools by material per
   flock; spills from the flock's own pool; the remainder stays there.
6. Score and tests (minor): **accepted**: matter() to count every cutter;
   a closure test (mined = delivered + holds + hauler loads + spilled +
   vented).
7. Instant moves change the outcome (minor): **accepted**: a "moving" stage
   lasting distance / speed (costs nothing in a flow model); the stand-ins
   stay as its picture.
8. Contact heating makes energy (minor): **deferred**: noted for the heat
   histogram stage.

## Cinematic
1. Blast deaths by shares (major): **accepted**, slots.
2. Pools only kill (major): **accepted**: heat colours actors (a block-step
   redder, FIRE), a share retreats early with a spark; low power flickers
   eyes and slows the way home; a full hold swells the cargo cell.
3. Deaths on the spot (major): **accepted**: deaths scheduled a few seconds
   ahead on a slot passing the scrap cell; a beat (eye stutters, a spark,
   drops, becomes the cell on landing).
4. Nearest idle actor zips (major): **gone** with slots.
5. Metronome flows (major): **accepted**: sorties: a flock's slots are
   phased in waves (lift from the cloud together, swarm the face, stream
   home), totals per minute unchanged. This is where the locust behaviour
   lives (with the ribbons, formations and shoves kept).
6. Cap by zoom (minor): **accepted**: the same slots at every zoom below 5 m
   a pixel.
7. The hand-over (minor): **accepted**, cheap with slots (an arm reaches,
   the cell flashes into the hold).
Lever parts (spectacle_feed, _death, _heat_glow, _sortie, _fling):
**accepted** in principle, named as the stages land.

## Art
1. Joining and leaving pops; stand-ins pop in open air today (major):
   **accepted**: slots switch on or off only inside the hauler's body or the
   mother swarm, or in a cluster of 8+ within 3 m at 0.3 m a pixel or further
   out. Today's stand-in faults (no hauler near: sits and vanishes; couriers
   vanish in open air; drawn twice) to be fixed: stand-ins only fly into a
   hauler, couriers end in the new flock's cloud at a hauler.
2. Promotion by count contradicts the crowd (major): **accepted**, slots;
   drawn and simulated positions the same (swirl on game time).
3. Deaths and scrap won't meet (major): **accepted**, see cinematic 3.
4. Cap by zoom (minor): **accepted**.
5. Lookahead vague (minor): **accepted**, see accuracy 4; cargo colour from
   the cell bitten.
