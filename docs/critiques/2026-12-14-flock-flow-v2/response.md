# Flock flow v2: answers to the design reviews (14 Dec 2026)

Reviews: accuracy (rework), cinematic, art, performance (pass with changes).
Built the same day (commits 5d2e0cc, 16ea52a and after). What changed from the
proposal because of them is marked **changed**.

Benjamin, watching the first build the same afternoon: "I definitely saw a
circular formation of cutters shrink to nothing and disappear entirely, then
expand back out. It'll help you to analyze the motion of the 'squids' from The
Matrix to determine the type of motion I'm looking for." That ruling settled
several of the findings below (taste/cinematic.md, taste/art.md).

## What all four said

- **The offset `d` must work at every zoom** (cinematic 1 blocking, accuracy 1
  blocking, art 2). **Accepted, changed.** Every drawn slot keeps its tracer
  at every zoom; nothing is dropped under 2 pixels. Measured: jumps at 0.6 m a
  pixel and wider went from 6,005 (slots, old drawing) to under 600 in a run
  3.5 times as long.
- **A slot coming into the sample or the window must appear where it is, not
  out of a hauler** (accuracy 1, cinematic 7, art 2). **Accepted, changed.**
  The simulation now says when a slot leaves a flock and how
  (`Sim::take_slot_moves`: to another flock, recycled, lost). Nothing is
  inferred from the window.
- **The show runs too fast on game time at 10x and over** (cinematic 5, art 5,
  performance 8). **Accepted, changed.** Flight stays on game time (it is
  booked). The coil's turning, the corkscrew in it and the bite run on a show
  clock: game time, at most twice real time (`flock_flow::SHOW_RATE_MOST`).
  Not yet filmed at 10x. Deferred: the long-exposure trails at speed
  (cinematic's `flow_exposure`).
- **Several drop-off points** (accuracy 2, performance 3, cinematic 10).
  **Accepted, changed.** One solve from all of a flock's points; a slot using
  another point than the streamline's is leaned over to it along the whole
  flight. Booking is not by T at all (below).

## Accuracy

1. [blocking] Tracers put back "shown in one place, booked in another".
   **Accepted in part.** Containers only on simulation events, sampled slots
   appear in place, `d` at every zoom: done. Moves between flocks are now
   real trips in the simulation (a flight between the two points along the
   ground, 25 leaving a second, however far; a first version sent those over
   900 m up to the mother swarm, and Benjamin: "why are batches of cutters
   flying upwards toward the mother swarm from their hauler? Seems wrong"),
   so nothing has to be hidden. **Not done:** a 2 m cap on `d`. It
   is measured instead: slots cutting while drawn over 2 m from their place
   were 938 of about 9 million cutter-frames in the audit run (0.01%), widest
   offset 94 m (a waiting coil following its drop-off point when the point is
   re-placed, which is not a booked place). Blasts still test the
   simulation's own straight-line place (`slot_pos`), which in the open is
   the streamline; the lanes put a drawn cutter up to about 10 m off it.
   Deferred: `slot_pos` through the place function for flocks a blast
   reaches (the streamlines are already solved lazily for that).
2. [major] Arrives exactly, never faster than cruise. **Accepted, changed,
   by the critic's own challenge:** no travelling displacement waves. A
   cutter keeps one lane for its whole flight, set by when it left (the
   hose's swing), so the stream snakes while each cutter flies a near-straight
   line; departures are pulsed in the simulation (three knots a wave), so the
   knots are real. Added since (Benjamin's sentinels): a corkscrew round the
   rope, a function of distance along it (2 pi / 34 m), which adds under
   2 m/s sideways. Legs finish on the way traced when they set off (kept per
   trip). Hops: the lift is at most 0.3 of the hop's length. Drawn speed is
   measured by the audit (a jump is now over 45 m/s and 0.9 m, was 3 m at
   60 m/s which let 180 m/s through at 60 frames a second): 607 in 9.14
   million cutter-frames.
3. [major] Never touches rock is false with F floored at 0.5. **Accepted,
   changed.** F at rock is 0.2 (the critic's 0.25 or less); squares holding
   any rock are walls for the clearance. Tests: a way through a gap never
   enters rock; a way up a 12 m passage keeps within 3 m of its middle. The
   10/14 chamfer is still used for clearance only (not for the ways' lengths).
   Magma as wall: not done.
4. [major] Books unchanged cannot be true. **Accepted, by the performance
   critic's challenge:** booking is not changed at all. Flights are timed as
   before and drawn along the streamline in that time (so a flight home, which
   is booked down to the landing point and up, is drawn a little slower than
   one out: laden). Measured after the changes that do touch the simulation
   (pulsed departures, flights between flocks): slots dug 424 kt in 15 min
   against drones' 452 (94%; 13 Dec: 387 to 415).
5. [major] The cloud's losses aren't where its cutters are drawn. **Deferred.**
   The coil keeps within the same 30 m; a blast still samples a disc.
6. [minor] The audit cannot fail this design. **Accepted.** Stricter jump;
   hand-overs through haulers, flock flow's own gaps (by what the slot was
   doing), the widest offset and cutters cutting off their place are counted
   apart; long frames counted; frames up to 5 game s are held against each
   other (was 1). One run each still.
7. [minor] Starlings' waves are orientation waves; the orbits are thrust.
   Noted; the Kepler orbits are gone (below).

**Challenge (modulate at the source): adopted whole.**

## Cinematic

2. [major] Gap-closing as a straight spring over hundreds of metres.
   **Accepted, changed.** Long gaps no longer exist: moves are flights. What
   is left is a coil following its point (up to about 90 m, at 24 m/s).
3. [major] The dither blinks at today's densities. **Accepted, changed** (with
   art 1): no coverage dither. One steady mark a sampled slot, in machine
   metal with its eye. Presence by zoom and a floor of ink per flock: not
   done; at 2.5 m a pixel the ropes and the feeding fringe read in the film
   (devlog/img/m7-flow-far.gif), for Benjamin's eye.
4. [major] River dressing, no river. **Accepted.** Meander and bands dropped
   for the lane-by-departure rope; at the face: a pounce, a recoil and bites
   that run along the rock as one ripple (each cutter a beat after its
   neighbour, 11 m a wave).
6. [major] Velocity breaks at the lift. **Accepted.** A flight out gathers
   speed all the way (share of the way = share of the time to the power
   1.15) and pounces over its last quarter second; a flight home eases in.
7. [major] The audit can read zero with the complaint intact. **Accepted in
   part** (above). Not done: an audit run with a blast, a hauler swap and a
   speed change scripted.
8. [minor] Blast push is a stretch. **Deferred** (the simulation's throws are
   drawn as before).
9. [minor] Head-on lanes. **Accepted.** Out and home keep to opposite sides.
10. Above.

**Challenge (the wave as the unit: gather, lift, strike, return): adopted in
part.** Gather: cutters about to lift draw in 40% toward the hauler over
0.7 s and swing back out as they go. Lift: one rope. Strike: the bite ripple.
Return: the other side of the stream. Not done: formations picked per flock,
the face lit by cutting at wide zoom.

## Art

1. [blocking] The dither nailed to the grid. **Accepted** (cinematic 3).
2. Above.
3. [major] The planet view empties. **Accepted in part.** The flock squares
   are gone for slots; marks are 2 pixels at least. No floor per flock yet.
   Far sectors (counts) keep their marks: two looks at 5 m a pixel and over
   until the far field is rebuilt on slots.
4. [major] A second statistical painter, coarser than the ground. **Partly
   rejected for now:** marks stay 2 pixels (as the marks always were;
   `flow_mark_px` to try 1), in Strut (waiting) and Bone (flying) with the
   eye in the swarm's colour; not lit from the light field yet. The
   challenge (one painter for all swarm matter, lifted from the mother
   swarm's) is the right end and is deferred to the far field's rebuild.
5. Above.
6. [minor] Turning. **Accepted.** Headings go through `steady_angle` (a step
   kept until three quarters past it); a waiting cutter faces along the coil.
7. [minor] An orrery. **Accepted, then overtaken by Benjamin's ruling:** the
   Kepler orbits went for one serpent coiled on a three-lobed ring, which
   Benjamin threw out the same day ("a three lobed shape that appears too
   programmatic. can the waiting machines swarm around the hauler's location
   randomly like the sentinels do?"). Now each waiting cutter has its own
   looping path: three turnings of its own sizes, paces and senses laid on
   one another, the widest breathing; no shape, no shared sense.

New since the reviews (Benjamin's sentinels): each cutter trails two tendrils
of sinew (three quarter-metre cells each, `flow_tendrils`), each bend a beat
behind the one before, reaching for the rock while it cuts. Not reviewed.

## Performance

1. [blocking] `place()` in loops that visit every trip. **Accepted by not
   doing it:** the simulation's `slot_pos` is unchanged (a lerp). Nothing new
   runs per trip in a step.
2. [major] No baseline, no frame gate. **Accepted in part.** The audit no
   longer locks per cutter (batched notes) and counts long frames (1 in each
   110 s run, at start-up). Measured with `DFT_DRAWPROF=1` (one run, Rubble
   asteroid, 16,000 slots drawn): the cutters' part of the frame 2.3 ms,
   worst 5.5 (placing 1.1, painting 1.1). The first reading was 10 ms: it
   ran a task per eight flocks on two cores, placed every slot of every
   flock in reach, and every block drawn took the machine palette's lock.
   **Not done:** the slots stress scene, three runs. Owed before slots
   become the default.
3. Above.
4. [major] Field swaps under booked legs. **Accepted.** Each trip keeps the
   ways it traced.
5. [major] Sweeps at scale. **Accepted by the challenge:** streamlines are
   solved lazily on the field (`FlowField::flow`), only for flocks drawn or
   (later) under a blast. A solve 0.6 ms, a trace 10 us (test `timing`, a
   177 x 177 field with a 40 m lid). Extra memory per field: the squares'
   kinds (31 KB), and the solve where asked for.
6. [major] The game side is O(swarm). **Accepted in part.** Slots are kept by
   flock; only flocks within reach of the window are looked at, side by side
   on all cores; trips of flocks out of view are swept a few flocks a frame.
   Still O(swarm): every cloud's list is sent whole when any changes
   (`take_slot_clouds`), and each trip's stops are cloned per cut.
7. [minor] Replay and keys. **Accepted.** The place function is not called by
   the simulation; a slot's drawn id is its own number (no hash).
8. Above.

**Challenge (don't book by T; lazy, pure, cached on the Arc): adopted whole.**

## Left for Benjamin
- Whether slots (with this flow) become the default cutters; until then the
  default game still has the flown cutters and their faults.
- The coil's single turning sense against "never spin"; the marks' size and
  brightness zoomed out; the tendrils.
