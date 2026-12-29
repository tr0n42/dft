# Response to the small-start reviews (28 Dec 2026, design stage)

Four critics (accuracy, cinematic, game flow, performance) on proposal.md. Nothing is built, so
"accepted" here means the design changes as written; the build answers them again with films and
numbers. Questions only Benjamin can settle are at the end.

## The remote site is played, not estimated (accuracy and performance challenges)
**Accepted.** Both critics found the closed form wrong in the same places: it would ship
material the body no longer holds (accuracy 5), measure in the run's slowest window (game flow
hook 3, accuracy 4-5), ignore the remnant's power (accuracy 3) and the shrinking face. Instead:
when a body is parked, the remnant is played to the end headless, on one low-priority thread
that never touches the rayon pools, during the trip home and the home base. The result is a
schedule of shipments by material over game time, stored in the master book; sites, offline
progress and the home base only read it. Mass, fuel, cutter turnover, room and the face are
right by the sim's own books. Bodies too big to play through in about 30 s are played at a
coarse step (performance's fallback). The parking itself is a recorded input (performance 4).

## Site rules
- **The gate is share eaten, not the core** (accuracy 4, game flow hook 4): cutters eat from the
  outside in, so after the core a tenth of the body is left. The core becomes the site's finale,
  paid as samples, never a Heart (SITE CORE stays). **Benjamin's call, recommended** (question 2).
- **No made-up transit loss** (accuracy 2, game flow lever 5): each shipment pays the existing pulse,
  `pulse_share(ly)`, booked as "pulsed". LONG HAUL is dropped; PULSE LENS, PULSE ORDER and TIGHT PULSE
  serve sites as they serve the trip home.
- **The remnant takes its power with it** (accuracy 3): a furnace ship stays, its fuel and the hulls'
  upkeep come out of the site's own intake (the headless play books it).
- **REMNANT SHARE** is recast (accuracy 5): not "the same rate with fewer machines" but which machines
  stay, set by priority weights (game flow's SITE DOCTRINE). The rate is what the remnant really does.
- **Each site is a list entry with its own time stamp, on play seconds** (game flow hook 5), and when
  a site ends its remnant comes home as mass (nothing vanishes).
- **Offline income is booked as one lump at load, with one cargo ship drawn arriving** (performance 4)
  and a short convoy docking (cinematic 7).

## Pebble numbers on the game's books
- **Mass** (accuracy 1, game flow hook 7): the game books a 1 m slice, so a 50 m pebble holds about
  4.7 kt, not 120-165 kt, and a 3 m iron core about 220 t (worth about 2 today). **Accepted:** the
  first nodes are priced in what a pebble yields (about 4.4 kt net, a fixed count of core samples), set
  with the tutorial tool, not guessed.
- **Energy** (accuracy 9): the starter cache is 30k, not 50k, and three cutter levels cost 38k. The
  store is sized so the core is always reached (game flow: no soft-lock), and EARLY LAUNCH moves up to
  the second or third unlock.
- **Gravity** (accuracy 7, performance 3): the proposal's 1e-5 m/s² is the real figure; how the game
  treats thrown rock on a pebble (the drop code's real pull against loose falls' 3 m/s²) is checked in
  the build, with performance's low-gravity drop bench before any blasting unit reaches a pebble.
- **Timing** (accuracy 6, game flow hook 6): 3-5 min holds only with soft iron and a short exit; the
  tutorial tool measures every rung, and the time estimate is refitted for pebbles.

## The first run's machinery
- **Cutters can't deliver without haulers today** (performance 2, game flow lever 1): a new delivery
  path in the slot model, the mother swarm as the flock's drop-off (one event a trip). Not the flown
  cutters. This changes the sim's results: the reference and replay tests are re-blessed on purpose.
- **The mother swarm's height is chosen, and grows with the body** (game flow lever 1, accuracy 6): the
  hauler unlock's gain rests on it.
- **A real choice in run 1** (game flow hook 2): a second branch from the start, **Swarm** (Descent:
  the mother swarm hovers lower, which pays on a pebble), beside Cutters; per-line weights later.
- **Unlocking a unit and a branch through meta** (game flow hook 1): an on/off per unit and per run
  branch in the overlay, hiding a locked branch. Built before HAULERS can be unlock #1.
- **The hauler trap** (game flow): today every best plan leaves the hauler branch at 0. Fixed before
  haulers are the first unlock, or the first new branch is a dead one.
- **No cargo ship first** (game flow hook 6): an arrival for the cutters-only start.

## What it looks like
- **The core taken gets its beat** (cinematic 1, blocking): the director's etched face and nugget lift
  (F8, F10, docs/art-direction/2026-12-23-tutorial-finish/answers.md) are built with the pebbles, the
  first core 6-8 m across (40-55 px at the pebble's zoom). New lever part `core_lift`.
- **Every rung its own kind** (cinematic 2, accuracy 8): a cracked monolith first (bodies under about
  150 m are mostly monoliths, Pravec & Harris 2000), then a contact binary, a spinning top, a comet
  piece; boulders scaled to about a tenth of the diameter at most, with a floor so a pebble reads as
  tiny (cinematic 3). The "core" of a monolith is a metal boulder.
- **Crack the seed** (cinematic challenge): **deferred to the director** with the design pass: each
  pebble run ending by breaking the body along its kind's weakness, the core bared and lifted. Strong;
  its cost against "keep the ending under 20 s" is the director's and the build's to weigh.
- **The mother swarm not a ring round the pebble** (cinematic 4, performance 1): a question for the
  director (a swarm bigger than its meal); its drawing cost at the pebble's forced close zoom is
  measured first (motherprof at 0.15 m a pixel, band in and out of view).
- **Short arrivals and endings on pebbles** (cinematic 5): arrival under 10 s, ending under 20 s.
- **Sites seen, not listed** (cinematic 6): on the star map a growing bite, the remnant's glimmer and a
  thread of shipments; a site looked into is staged cheaply from its schedule. A question for the
  director at the map's scale.
- **Leaving a remnant has its own departure** (cinematic 7) and **run 2 looks different** (cinematic
  8): the hauler on the rock with its crowd.
- **New lever parts** from the cinematic critic (`core_lift`, `pebble_hang`, `crack_open`,
  `dock_beat`): taken as proposals, set when built.

## Performance, measured before claims
- The pebble's forced close zoom (finding 1), the low-gravity drops (3) and three to four times as many
  run transitions an hour (5) are each measured in the build, as the critic lists.

## The ideas
In docs/design/upgrade-ideas.md, status "idea": Descent, Remnant brood, OUTPOSTS, the offline window,
FUEL STORES, SITE DOCTRINE, GARRISON, HEART WATCH, Spore drift and the rest.

## Benjamin's rulings (28 Dec 2026, his answers word for word)

1. First body: **"Replace it"**. The 50 m pebble is the new start; the 1 km rock comes later on the
   ladder.
2. Site gate: **"After a share eaten"**. Leave once a share of the body is eaten; the core is the
   site's finale.
3. Offline: "I agree with a meta upgrade concept, but I think we should wrap it into a ship hole
   called the freighter. It is used when we return to the swarm and jumps material to the master
   swarm through a wormhole. That way, it doesn't take thousands of years to return home. This
   enables a partial passive income on other planets. Upgrades to this would be maximum number of
   concurrent planets being harvested, size of the freighter, speed of the freighter, and whether or
   not we can retrieve hearts from the core"
4. Haulers: **"Head of the hull line"**. hauler > tiller > sapper > ... > maw (15 hulls).

What follows from 3:
- **THE FREIGHTER** is a ship hull (a meta unlock, the heart of RETURN TO SWARM). A site's shipments
  are freighters jumping the material home through a wormhole, so a site far away pays now, not after
  the light-years of a pulse. It is how sites earn, offline included (the cap is the freighter's).
- Its upgrades (the OUTPOSTS branch becomes the freighter's): **concurrent sites** (how many planets
  are harvested at once), **freighter size** (how much a jump carries), **freighter speed** (how
  often it jumps), and **HEARTS** (whether a site's finale can bring a Heart home; this overrides
  "never a Heart" for sites, by Benjamin's ruling).
- The pulse cost of shipments (accuracy 2) becomes the freighter's own: a wormhole jump has its price
  in energy or mass booked at the site, never matter lost. The Eater of Worlds already carries the
  game's wormhole look; the freighter's is a design question for the director.

## For Benjamin (asked 28 Dec, answered above)
1. Does the 50 m start replace today's tutorial 0, with the 1 km asteroid later on the ladder?
2. Gate RETURN TO SWARM on a share of the body eaten, with the core as the site's finale (recommended
   by two critics), or only after the core?
3. Offline progress: yes, capped and raised by meta nodes, or only while the game is open?
4. Haulers at the head of the HULLS line, or their own first node before it?
