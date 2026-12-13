## Art critic: Cutters as a statistical flock with staged actors (design proposal)

**Verdict:** pass with changes. The design keeps today's painters: `draw_cutter`, the chips through `fx::spark`, eye light through `fx::emit`, and no new colours. But three of its mechanisms would make things pop or contradict what is drawn: actors joining and leaving, promotion by count, and scrap placed by the simulation. As written, each of these turns a rare glitch into a constant one.

**Grade:** Invented device (docs/destructive-toybox.md:44). Science leads on the ground and the mass. Spectacle leads on the machines. I lead on how all of it is drawn at every grade. The mass books, replays and cost go to the accuracy and performance critics.

### Findings
1. [major] **Joining and leaving "as the stand-ins do" would build on code that already pops.**
   - In today's code, a stand-in with no hauler within 600 m gets `to = from`. It then sits still for 0.6 s and vanishes. The comment says it "fades"; the code never fades it (game/src/drones.rs:1266-1283).
   - Couriers vanish at `to`. That is the cutter's spot when it moved, not a hauler, so it is open air (drones.rs:1297-1301).
   - The real cutter is drawn at its new flock from the instant of the move (drones.rs:748-756). So for up to 60 s it is drawn twice: once as itself and once as a stand-in or courier.
   - The proposal makes this its general count-keeping step (proposal.md:91-93). It stops being about a thousand moves and becomes every count adjustment.
   - Fix: an actor may appear or vanish only (a) behind a hauler's body or inside the mother swarm, or (b) at 0.3 m a pixel or further out, inside a cluster of 8 or more actors within 3 m. Closer than 0.3 m a pixel a cutter is over 3 px; at 0.1 m a pixel it is 10 px and a pop shows. There it may only enter or leave through the hauler. Never in open air (art-style.md:79; taste, 4 Dec).
   - A fade in quarter steps on a 1 m hard-edged machine reads as blinking. Hide it behind something rather than fading it.
2. [major] **Promotion by count will contradict the crowd on screen at a blast.**
   - The proposal promotes "the count in each stage times the share of that stage's space the blast covers" (proposal.md:107-110). That assumes the cutters are spread evenly.
   - The drawn actors are not even: they bunch in the hauler's cloud and at the face. Take a blast on a hauler with 200 actors drawn round it. The model promotes a few, and the rest fly on through the fireball. That breaks "one explosion, not parts" (art-style.md:77).
   - Rule: every actor drawn inside the fireball or the shock is killed or thrown on screen, and the simulation's count comes from those same positions.
   - The handover also jumps. A drawn cutter is up to about 4 m off its leg from `swirl` (amp `min(4.0)`, drones.rs:2835) plus 3 m from formation (`FORM_MAX_M`, drones.rs:2607). An entity promoted at its leg position jumps up to about 7 m, which is 70 px at 0.1 m a pixel. It must start where it is drawn and hand back there.
3. [major] **A death picked "from the flock's spread" and the scrap cell won't meet.**
   - Today a wreck sets a whole 1 m drone-scrap cell down below the death point at once (src/bodies.rs:1192-1206).
   - Today's deaths already pop: the leg goes GONE and the cutter simply stops being drawn (drones.rs:984).
   - If the simulation picks the cell without reference to the actors, then either an actor zips to it, or a cell appears with nothing falling.
   - Fix: schedule deaths ahead, as cuts are. The simulation names the cell; the screen picks an actor whose path passes over it.
   - The look of a death:
     - Its eyes go out in quarter steps over about 0.5 s, using `draw_cutter`'s lamp argument, with no new colour.
     - It falls without tumbling, or turns in whole 22.5° `TURN_STEPS` slowly (small turns read as "blinking", taste 4 Dec).
     - It becomes the cell on the frame it lands.
   - A melt glows in `FIRE` with `fx::emit`, the same way the game draws hot rock, not with a new red.
4. [minor] **"Capped by how many can show at that zoom" (proposal.md:85) changes the crowd as the camera zooms.**
   - Mid zoom draws one mark per screen cell (drones.rs:906-968); close in, each cutter is drawn.
   - If the set of actors differs by zoom, streams change shape as you zoom in, which is the failure mid zoom was just fixed for. The actors must be the same set at every zoom below `ICON_MPP` (5 m a pixel).
5. [minor] **Scheduling cuts "a few seconds ahead" is too vague.**
   - The lead time must be at least the longest flight from the hauler out to the face in view. Otherwise either the chips fire on empty air, or a cell vanishes with no cutter at it.
   - Ground must only change with a visible cause (art-style.md:72). A cargo cell's colour must come from the cell bitten (`cut_col`), never from `recent_pick`.

### Challenge
**Make each actor a pure function, not an object.** Position = f(flock, slot k, game time): a fixed repeating trip whose timing comes from the flock's stage times, offset by k. Both the simulation and the game can work it out. This answers every finding above:
- The flock cuts a cell when slot k arrives, so arrivals are exact by construction, with no choreography search and no zipping.
- A blast works out exactly which slots are inside it and promotes those (finding 2).
- A death picks a slot that passes over the scrap cell (finding 3).
- Counts change by switching slots on or off only while they are inside the hauler or the cloud, so nothing pops (finding 1).
- The same slots are drawn at every zoom (finding 4).
- No state is stored per actor.

The cost: `swirl` must run on game time, not real time (drones.rs:1001 passes `real_t`), so the simulation can work out the drawn position. This is SimCity's trick taken all the way: the crowd is fixed in advance on a deterministic schedule, so it never has to be corrected to match.

### How the shortcut could be seen through
- At 0.1-0.3 m a pixel on a hauler with a thin cloud: joins and leaves.
- A blast centred on a hauler: survivors flying through the fireball.
- A wreck: scrap appearing under nothing.
- Zooming from 3 m to 0.5 m a pixel: streams changing shape.

### What I'd need to see
Once it is built:
- Films at 0.1, 0.3, 1 and 3 m a pixel of a busy face and a hauler cloud.
- Frame sequences of an actor joining, of a death landing as scrap, and of a 1 kt blast on a hauler cloud.
- A count of joins and leaves made in open air (it should be 0).
- The largest jump in drawn position at promotion and hand-back.

### Confidence
Medium. This rests on reading the proposal and today's drawing code (drones.rs, machines.rs, bodies.rs, cutter.rs). There are no pictures, because the design isn't built.
