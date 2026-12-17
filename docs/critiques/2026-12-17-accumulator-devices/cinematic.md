## Cinematic critic: the Accumulator's five devices and its legs

**Verdict:** pass with changes. The five devices are now five different machines, but the moments Benjamin asked for are too small to see or fire on clocks that break them. Those moments are antimatter "blasting part of the ground", and the black hole "pull[ing]... hapless cutters... loose material".

**Grade:** invented device. That puts me in charge of what each device does and how its moments play out. Science keeps the ground and the books, and art decides how things are drawn.

What works: the five devices read apart at the sheets' 1 m a pixel. There is a ladle, a cracked cocoon with an eye, a pink torus held by drones, a caged binary star and a lensed hole. The rare events are well spaced for an idle game (90 to 360 s).

### Findings
1. [major] **Nothing is on the spectacle lever.** The art director named the lever parts `spectacle_acc_drips/_arches/_annihilation/_swallow` (direction.md:78), and CLAUDE.md says "New weapons name their parts on it." A grep finds those names only in direction.md, and acc_devices.rs has no `spectacle` or `tune::screen` calls at all. My lever parts are under Challenge.
2. [major] **The antimatter ground strike falls flat.** The flash is a hollow ring of 3 to 5 blocks that lasts 0.15 s, followed by six sparkle blocks (acc_devices.rs:1116-1128). The direction asked for a filled PLASMA sphere 6-10 m across (direction.md:166). On my crop of antimatter-frames t12.05 (out/critic-tmp/cinematic-accdev/am-strike.png) the strike is a violet diamond outline about 4 m across. At t13 nothing is left but one speck. A 6 m crater under a machine about 250 m tall is the size of its toe. The viewer doesn't run the simulation's blast, so the crater and ejecta are not shown anywhere. Per Benjamin's 9 Dec ruling, ground hit by a weapon should throw material out sideways.
3. [major] **The black hole's meal and jets run on a 30 s wall clock, not on what it eats.**
   - `lower = 10*smooth(min((t%30)/2,1))` (line 1220). When feeding starts partway through a 30 s cycle, the hole jumps 10 m down in one frame. It jumps back when feeding stops, and again each time the cycle wraps.
   - The jets fire only if feeding happens to overlap seconds 2-3.5 of the cycle (line 1293). In the game they will be rare and random.
   - The direction's trigger for the meal (standing over a crater or a debris pile, direction.md:197) isn't built.
4. [major] **The black hole's pull can't be seen.** The rising ground is one 1-block speck per eaten cell (lines 1315-1329). On blackhole-close-t13 there are four orange dots, not the "twisting column" the direction asked for. Appetite is the show (17 Dec lesson). Shortcut: draw cosmetic dust streaming in (say 20 specks per eaten cell, on a spiral) and keep the mass books as they are. This would be seen through only if the ground visibly loses more than the stream shows, so test it at 0.5 m a pixel.
5. [major] **The footfall slip jitters every frame.** The direction of the slip comes from `h(t.to_bits() >> 24, …)` (line 1218). For t between 64 and 128 s that input changes about every 2.4e-7 s, so the hole jumps ±2 blocks left and right at random every frame for 0.6 s. The director's single beat ("it got loose, then it is caught", direction.md:240) becomes a buzz. Hash on the footfall's own number instead.
6. [minor] **The black hole's containment reads as a gunsight.** A thin, unbroken ION circle, four diagonal claws and a vertical stalk line make a crosshair (blackhole-close-t13; game-blackhole-150s). Break the circle up (see question 1).
7. [minor] **Leg rulings conflict, and the stride is hard to read.**
   - Choice 40 puts the inner knees below the hips. Benjamin's 17 Dec lesson calls "knees dropping below the hips... weak and spidery". The inner thighs still make an X across the body (all sheets).
   - The 12 m foot lift is hard to see on frames t8-t16 of the sheets.
   - The stamp's dust doesn't show at t20.2.
8. [minor] **The fusion stack's arch is a thin rope.** It is a 1-block smooth curve, sagging (fusion-close-t13; game-fusion-150s), not the 2-block arch the direction asked for. It reads as a cable, not plasma. **[defers to art]**
9. [minor] **legs-stride.png doesn't match the current build.** It shows the old furnace (a glowing box and three straight stacks), not the ladle, so it isn't current evidence for the stride or for parity.

### Challenge
**Make the footfall the drum.** The stride is the Accumulator's one beat the player learns: a foot hangs for 0.8 s, then stamps, every 20 s. Right now each device's big moment runs on its own hash clock (`last_event`), so it lands at random against the stride. Tie each one to the stamp:
- antimatter's 1 s warning becomes the hanging foot, and the strike lands on the stamp;
- the furnace's pour starts on a stamp, with the ladle sloshing;
- the fission excursion's rods slam on a stamp;
- the fusion arch escapes on a stamp;
- the black hole slips on a stamp (already partly built).

That gives anticipation, hit and aftermath every time, and the pattern stays readable on the fiftieth viewing. The simulation's strike can still be decided a second ahead.

**Lever parts.** Where a part has two numbers, the first is the direction's (or today's code) and the second is at 1.
- **`_annihilation`:** strike flash sphere 6 → 20 m, filled; ejecta thrown sideways; blast yield 0.01 → 0.1 kt (a crater about 15 m); ambient annihilations 1-3 → 6 a second.
- **`_swallow`:** dust stream × 10; a cutter's spiral 1.5 → 3 turns; jets 60 → 150 m.
- **`_drips`:** pour stream 4 → 8 m; pool 20 → 40 m.
- **`_arches`:** the escape's whip 30 → 60 m, with a flash on the ground.
- **New, `spectacle_acc_stamp`:** a plinth dust roll of 6-12 → 30 blocks each way, and a smoke shove at each footfall.

### What I'd need to see
- The game, taped at 0.45 m a pixel, through one antimatter strike (crater and ejecta) and one black-hole meal with cutters nearby.
- A taped stride from the current build.
- Whether the furnace's drips, splats and pools (kept in the game's `Mem`) are still there after a scroll away and back (15 Dec ruling).

### Confidence
Medium. Findings 3 and 5 are from reading the code. Findings 2, 4 and 6 are measured on the viewer frames. Nothing in the game shows an event happening.

### Questions for the director
1. How should the black hole's containment look so it doesn't read as a crosshair? For example: arcs only where the pulse is, uneven stepped loops with gaps, bigger claws.
2. The inner legs' knees below the hips (choice 40) against Benjamin's 17 Dec "knees dropping below the hips". Keep them, or raise the inner knees?
