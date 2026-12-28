# Response to the unit-set reviews (28 Dec 2026)

Every finding from the five reviews, answered: **accepted** (what changed, the commit), **rejected**
(why), or **deferred** (to whom or to what later work, and where it is written down). The director's
answers to the art and cinematic critics' questions are in
docs/art-direction/2026-12-28-unit-set/answers.md; most of the look changes below were built from them.

The fixes came in two rounds: mine on the platform and the Tiller (00d3c57, 8c2e5a3, 239b5dc,
3f39fa3, ca60d30), then four builders in parallel, one per group of units, each answering every
finding on its own units (merged by hand: see each section).

## Shared findings

### Accuracy A: thrown rock lands somewhere else off screen
**Accepted** (8c2e5a3). Off screen, `rig_throw` lands the clump where its arc ends (closed form from
speed, angle and the fall), not at `ground_below` of the launch point. The ground no longer depends
on the camera.

### Accuracy B: every rig's rock falls at about Earth's pull, off the lever
**Accepted** (8c2e5a3). The extra pull is now the spectacle part `rig_fall` (RigFall): none at the
lever's real end, 9.8 m/s² at the movie end. At 0 the rock takes the body's own pull and hangs.

### Accuracy C: the rigs' levers aren't on the spectacle lever
**Accepted** (8c2e5a3, ca60d30). `tiller_throw`, `eater_pour` and `maw_spew` are parts in
src/spectacle.rs, read through it, so the master setting moves them; they and `rig_fall` are rows
in docs/spectacle-lever.md. The fix round added `siphon_draw` and `helios_glint` (see their
sections). `spectacle_fracker` and `dowse_wave`: see the Fracker and Dowser sections.

### Accuracy D and the challenge: breaking rock is free except for the Maw; one ledger
**Accepted** (8c2e5a3, and each unit's section). One price on the platform: `rig_break_cost` (the
cutters' rate by hardness, per tonne), `rig_lift_cost` (g·h per tonne) and `rig_pay` (takes it from
the store or stalls the rig). The Tiller pays through it; the fix round moved the other units onto
it. Explosive and light are booked by the units that use them (the Fracker's charge, the Helios
sails), not yet through one function.

### Cinematic challenge: Overclocked told by how the work goes wrong, not one sticker
**Accepted.** The director's answer (answers.md, OC-A): each unit's failure is the primary OC
signal. Each unit's section says what its OC does wrong now.

### Art blocking 1, major 2 and challenge: the white graft, the purple TEMPER splash
**Accepted** (8c2e5a3 first: held under white and banded by area; then 239b5dc replaced it). The
Overclocked mark is now "the infection" from the art critic's own challenge and the director's
answer: VAT veins along the hull's seams to its working part (6-12% of its blocks), a small sunk
knot (3×3, 2×2 on small units), TEMPER only as heat streaks beside the veins, never pure white
(light at most 0.6), a light running down the veins to the tool on a surge, the veins creeping out
at the takeover (game/src/rigs.rs `draw_infection`). Every rig and every built unit's OC mark uses
it. **The VAT palette and this tier language are new style choices and wait for Benjamin's eye;
they are not in style-choices.md yet.**

### Art major 3: rig dust as a flat box with a straight top
**Accepted** per unit (the Fracker's smoke, the Dowser's slam dust, the Siphon's air: see their
sections).

### Art minor 4: colours outside the palettes
**Accepted** per unit where the builders touched them (see their sections).

### Cinematic set-wide: the galaxy core behind every take
**Deferred.** The sky scrolls with the view, so a take can't frame it out by moving the camera. A
film switch to dim the sky is later work (HANDOFF.md, under the unit set).

## Tiller (mine: 8c2e5a3, 239b5dc, 3f39fa3)

- **Accuracy 1, spoil arcs in 2 s and lands at its claws off screen: accepted**, by shared A and B.
- **Accuracy 2, crunching is free: accepted** (8c2e5a3). It pays `rig_break_cost` per tonne
  through `rig_pay`.
- **Accuracy 3, loosened rock doesn't swell: deferred.** A cell holds a mass, not a volume, so
  swell needs the ground to grow cells above a tilled layer and take them back as it settles. That
  belongs to the shared ground model (terrain deformation), not one unit; written in
  docs/design/upgrade-ideas.md under the Tiller.
- **Cinematic 1, filmed too close: accepted.** Refilmed wider (see the page's clip and its scale).
- **Cinematic 2, its spectacle part off the lever: accepted** (shared C).
- **Cinematic 3, OC takes no visible risk in 8 s: accepted.** The OC take is long enough to hold
  surges, and the infection's surge light runs to the claws as it hurls.
- **Art major, the claws read as a grille of teeth: accepted** (3f39fa3). One shovel each, the far
  one 3 blocks back, uneven tips, no slot row or tooth comb.
- **Art major, whole-block jumps: accepted** (3f39fa3). The claws move on an arc in sub-block
  steps.
- **Art minor, floats over its own pit: accepted** (3f39fa3). Its legs reach down into its trench.

## Express couriers, Siphon, Helios flock (builder, merged from 30022f5)

### Express
- **Accuracy 1, lift undercharged on big bodies: accepted.** Per tonne it pays
  `rig_lift_cost(1 t, climb) / express_lift_eff` (0.8), with `express_e_per_t` kept as a floor;
  THROAT pays three times that; all through `rig_pay`. No change on the tutorial asteroid.
- **Cinematic 1 and art major, two-way traffic doesn't read: accepted** (director's answer 2).
  Down: dark darts with an always-lit 2-block lamp in the swarm's colour, winding fast down a funnel
  30 m to 8 m wide. Up: lamps off, a 2×2 ore block lit from above, half the speed, about twice as
  dense. At 0.3 m/px the down stream is green lamp pixels and the up stream ore-coloured pixels.
- **Cinematic 2 and art minor, THROAT: accepted.** The VAT outline is gone; the funnel's last turns
  pack into a dark mouth 30 m across (40 m on a surge). Cutters within 15-26 m bend in, crumple in
  sparks and tumble up the throat (4 in the 30 s OC take).
- **Cinematic 3, the queue melting: accepted, reads only weakly.** The log shows the served flock's
  queue going from 30 waiting to 0 in about 10 s; on screen the jam is a cloud high by a dock, so
  the melt reads modestly.
- **Gameflow 10, OC lost the Elite's cargo-ship climb: accepted** (00d3c57).

### Siphon
- **Accuracy 1, air from nothing: accepted.** The body's air is finite (4πR²·ρ0·H), what is drawn
  off is booked in `units.air_taken_kg`, and the siphon leaves when it is gone (about 8e10 kg on the
  dev planet: it never runs out there).
- **Accuracy 2, suction lift limit: accepted.** A pump bulb at the stylet squeezes with each bulge;
  lifting to the root and the couriers' climb are paid at g·h.
- **Cinematic 1, the sea doesn't answer: accepted.** The sim drinks a drawdown cone
  (`siphon_cone`); the screen draws the dimple, inflow streaks and spray at the tip. The tank is now
  600 t (was 240), unloading 10 s; it fills in about 50 s and the abdomen swells by up to 8 blocks.
- **Cinematic 2 and art major, air reads as a smoke blob: accepted.** About 26 converging haze
  streaks per grille run in toward it; a little real smoke is poured far out.
- **Art minor, single-line legs: accepted.** 2-block thighs, a knuckle at the knee, a pad at the
  foot.
- **OC (LUNG): accepted.** The infection replaces the graft; on a surge 40 wind streaks run in
  along the ground, dust is torn up and flung cutters are drawn in (reach 45 m, tears ground to
  hardness 6). **Still weak:** no cutters were within 45 m of the filmed shore, so only the wind and
  dust show.

### Helios flock
- **Accuracy 1, sunlight 4× too high: accepted.** σT⁴ of the day temperature: 459 W/m² on the dev
  planet.
- **Accuracy 2, a kite makes 150× what it catches: accepted.** Honest 32 m sails, 358 m² each, 30%
  conversion, drawn at that size. **60 kites now make 0.65 E/s on the dev planet, against about 32
  before: a large balance change, Benjamin's call** (grow the flock through MIRRORS, or accept it as
  a small earner on bright worlds).
- **Accuracy 3, BURNING GLASS and the Elite from nowhere: accepted.** The Elite banks the day's
  catch in each kite's cell and delivers it through the night. BURNING GLASS no longer copies the
  furnace: 90% of the light caught falls on a focus that breaks rock at the cutters' price per tonne,
  paid by the light (about 4-5 t/s), and the kites make no charge meanwhile. **This departs from the
  roster ("doubles the furnace"); docs/design/unit-roster.md is updated to match.**
- **Cinematic 1, unreadable: accepted** (director's answer 3). Sails edge-on to the star, a field
  of parallel slashes; the flock a ragged bending lens 4× wider than tall, clear of the swarm's top;
  flash waves rolling end to end at 3-10 s gaps.
- **Cinematic 2, art major, BURNING GLASS harms nothing / white core: accepted** (director's answer
  5). The focus walks the ground 40-120 m off, at least 40 m from any Accumulator; the beam stops at
  the first solid cell, a 2-block FIRE[2]/[3] body with FIRE[0] only in the 2×2 spot, easing as it
  sweeps; ground under it melts, glasses in 3-5 s and scorches round. On a surge it lurches across
  the cutters' lanes and burns up to 6 cutters a surge-second (TAMING scales it; 36 burned in the
  day-2 take).
- **Art minor, white mushroom caps: accepted** (the edge-on sails).
- **Art minor, possible box of specks: accepted** (the flock is a lens now, not a block).
- **New spectacle parts:** `siphon_draw` (sim; real 1, movie 2) and `helios_glint` (screen; real 1,
  movie 2.5).

## Fracker, Dowser, Tender (builder)

_Filled in when the builder reports._

## Maw, Eater of Worlds, Shepherd, Phage, Necromancer (builder, merged from fae7136)

### Maw
- **Accuracy 1, lifting free and re-handling: accepted.** It pays the lift from each cell to the
  boom tip, and its own price function is gone (it uses `rig_break_cost`). Once the boom is over the
  strip, spoil is flung back past the strip's start, so the next pass doesn't pick it up again.
- **Accuracy 2, vertical faces: accepted.** When a pass ends, soft ground (powder, rubble,
  hardness ≤ 2) in the riser and the end wall slumps to 35° (log: "faces slump: 147 riser, 151 wall
  cells").
- **Art major, a freight wagon: accepted** (director's answer 6). Four groups of 2-4 overlapping,
  rounded, tapered plates, each with its own crown and tooth rhythm; an open trough between them with
  rubble in the ground's colour riding rearward at 6 m/s; about 57% of the spine armoured; no ribs.
- **Art major, the boom a rigid line: accepted.** A sheathed arm of 3 overlapping plates; the rams
  are 2-3 block sinew with a collar.
- **Cinematic 1, the bench doesn't happen: partly accepted; the look is deferred to Benjamin.** Long
  takes on test-sappers and barren-world show the passes, but the bench still doesn't read: the
  ground is uniform and the 200 m body covers the benches. The director's fresh-rock bench (newly cut
  rock a lighter shade until it weathers) is a ground-wide look in tiles.rs, not the Maw's alone,
  so it waits for Benjamin.
- **Cinematic 2, no power: accepted.** A bow wave ahead of the blade and a continuous plume off the
  boom, on the new part `maw_bow` (real 0.5, movie 3).
- **Cinematic 3, tiers look alike: accepted for OC** (the infection along its keel to the blade, and
  GORGE's overhang now collapses only on a surge, with falling rock, dust and a VAT glow). The Elite
  is unchanged (it is a deeper layer, not a new look). **Still weak:** at 0.35 m/px the veins read as
  thin lit lines and the collapse dust is faint.
- **Measured:** 5,923-6,482 blocks drawn a frame (DFT_RIGBLOCKS=1), not the ~8,000 read from the
  code; past 1 m a pixel the big fills lay 1 block in N.

### Eater of Worlds
- **Accuracy 1, raises matter 150 m for free: accepted.** It pays to break and to lift from mouth
  to exit, or it waits.
- **Accuracy 2, the mound's feeding flank too steep: partly accepted.** The pour spreads wider, but
  the flank still stands at about 45°, the grid's own resting angle. **Deferred** to the settling
  rules (a ground-wide change).
- **Cinematic 1, the halves never linked: accepted.** One still view holds the worm and the exit
  with its mound, and the exit flares 0.3 s after each 1.4 s bite (eater-normal-link).
- **Cinematic 2, the mouth doesn't swallow: accepted.** A bite, fresh-broken pieces drawn in from
  20 m, and a pour at least a third of the hole wide.
- **Art major, the exit's green crescent rim: accepted** (director's answer 4). OIL depth, rubble
  growing 1 to 3 blocks as it nears the opening, claws lit from inside in the rock's hue. The
  optional smeared stars were skipped.
- **Art minor, barrels and ladder rungs: accepted.** Segments of their own lengths (24-34) with
  sinew folds between and dull rings.
- **Art minor 4 (literals): accepted.** The Maw's and Eater's dust and rubble take the sim's ground
  and eaten colours. A few literals remain (the Phage's belly, BONE).

### Shepherd
- **Accuracy 1, the ball comes up through solid rock: accepted.** The kerf is a U: round the lower
  half, then straight walls from the equator to the surface; the wedges above the shoulders fall back
  into the hole.
- **Accuracy 2, the kerf's melting unpaid: accepted.** It pays a 5 mm skin (about 5.4 E a cell), or
  the arms wait.
- **Accuracy 3, the tow is free: accepted.** It pays the climb each second and the rest of g·R past
  the mother swarm, or it hangs.
- **Cinematic 1, no break-free beat: accepted** (director's answer 4). A strain second (shudder,
  beam brighter, cracks), a snap (a 2-block jump, rim dust and glints on the new part
  `shepherd_break`, real 0.2, movie 3), a tumbling climb (5-15°/s), the lip slumping three times, a
  still take held on the glass-lined hole.
- **Cinematic 2, a flat cartoon disc: accepted.** Each block of the ball keeps the rock's grain.
- **Art major, dashed beams: accepted** (director's answer 3). Contiguous 2-block beams with a
  whole-beam pulse.
- **Art minor, the kerf an outline circle: accepted.** Contacts are 2×2 ION with one bright pixel
  over 3-5 cells cooling through FIRE; the world's glass does the rest.
- **Performance 7, a 40 m ball is about 5,000 cells: deferred** (with the scaling bench).

### Phage
- **Accuracy 1, its cutting is free: accepted.** It cuts only what the store affords.
- **Accuracy 2 and cinematic 2, vertical rim and a perfect bowl: accepted.** The pit's reach varies
  in seeded lobes (0.8-1.2×) and its soft rim slumps to 35° at recall.
- **Cinematic 1, the pit hidden under the body: accepted.** Recall takes 4 s and the hive rises 8
  blocks off its pit before it walks on.
- **Art major, the pore lattice: accepted.** Clustered pores 1×1 to 3×2, scattered, a lip only on
  top; seams wander.
- **Art minor, blinking pores: accepted.** Steady light.

### Necromancer
- **Cinematic, too small a moment: partly accepted.** A bigger weld; the wreck jolts up in sparks
  and dust and unfolds. Still a small moment for a lottery win.
- **Art minor, a flat banded brick: accepted.** Domed elytra with wavy bands, pronotum, six legs,
  clubbed antennae, lights along the crest. **Still weak:** the dome reads purple-black.
- **Art minor 4, two welders that don't match: accepted.** One weld painter, `draw_weld` in
  game/src/rigs.rs, used by the Necromancer (the Tender: see its section).

## Performance

1. **[blocking] frame-times.txt misses the worst frames by construction: accepted; evidence redone**
   (see evidence/frame-times.txt for the method and numbers).
2. **[major] every rig inside the once-a-second batch: accepted** (00d3c57). The critic's own
   challenge: rigs run on a phase wheel, each stepping on its own tick of the second
   (`(tick + id·7) % ticks(1)`), called every tick before the per-second block.
3. **[major] no cost line per unit: accepted** (00d3c57). `Units.rig_prof[12]` keeps each kind's
   sim time; the numbers are in evidence/frame-times.txt.
4. **[major] per-thread drawing state duplicates effects: accepted** (00d3c57). The Dowser's fronts
   and the Fracker's waves are shared (`LazyLock<Mutex>`), not one a thread.
5. **[major] the ECHO's charting holds the sim's outbox: accepted** (00d3c57). The Dowser's views
   are cloned out first, then charted with the lock released.
6. **[minor] culling breaks the house rule: accepted** (3f39fa3). Each rig is culled by an honest
   box from what it draws: its points, mark, goal, the Dowser's wave, the way to the mother swarm.
7. **[minor] scaling untested: deferred.** Rigs are few by design (summoned, not flocked); a
   "500k cutters with N rigs" bench joins the perf workflow when rigs get an economy path (game
   flow hook 1).
8. **[minor] replay safety: accepted** (00d3c57). `rigs_hash` covers tier, the four numbers, timers
   and points.

## Game flow hooks

The ideas are in docs/design/upgrade-ideas.md (ca60d30), status "idea". The hooks:

1. **[major] no economy path for any rig: deferred** to the rig economy work (how a rig is paid
   for and made, before rigs reach a real run). HANDOFF.md, next work.
2. **[major] the levers are dev-slider reads, not progression data: deferred** to the same work: a
   `RigLevers` table in data, like `CutterLevers`. The ledger lists each kind's keys.
3. **[major] the Dowser's sight never reaches the sim: deferred.** The charting is the screen's;
   putting it in the sim's survey is part of the fog's next pass.
4. **[major] TAMING has nothing to turn down: accepted** (239b5dc). Every OC harm is scaled by
   `hazard_now`, from `<kind>_oc_hazard`.
5. **[minor] tier effects double-dip: deferred** to the RigLevers work (one place for tier
   multipliers).
6. **[minor] every rig lands over the busiest flock: deferred** to the economy path (where a rig is
   sent is how it is bought).
7. **[minor] rigs have no health: deferred** (durability, with defences).
8. **[minor] six rigs draw no energy: accepted** for breaking and lifting through `rig_pay`
   (shared D and each unit's section).
9. **[minor] use counts aren't tracked: deferred** to the economy path.
10. **[minor] the Express OC loses the Elite climb: accepted** (00d3c57).
11. **[minor] run-branch blurbs name levers with no key: deferred** to the RigLevers work.
