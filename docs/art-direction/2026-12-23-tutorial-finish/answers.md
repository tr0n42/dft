# The art director's answers to the critics' questions (23 Dec 2026), word for word

The questions are at the end of docs/critiques/2026-12-23-tutorial-finish/art.md and cinematic.md.

## Art director: tutorial 0's cargo ships and the run's end

**The obvious version:** Ships fly in rows round the ring and fade out where they sit. The core is cut like any other rock. The ring shrinks to a short stub and slides straight out. Nearly all of today's work is this version:
- The breakdown drops blocks in place, edge first, with 0.4 noise (game/src/storage.rs:913-946, 508-518).
- No sleeve is drawn after `gone_s` (storage.rs:1013).
- The core is drawn as plain ground in the iron-nickel colour.
- The departure arc is `arc = 0.15` and climbs straight out (src/units/exit.rs:292-303; data/scenarios/tutorial-0.toml:43).

**Defaults spotted:**
- **Habit 5, a level shown as random speckle:** the breakdown at 1846 s in zoom3.png is progress drawn as speckle.
- **Habit 4, one mid-grey:** I cut a ship and the band next to it to three colours (out/critic-tmp/director-tutfinish/q3_shipband.png). The whole hull falls into one flat colour, and its red holds merge into the same colour as the band and the Milky Way. That is the flat grey Benjamin rejected on 20 Dec.
- **New, the dissolve:** a thing removed by dropping random blocks where it sits, its matter going nowhere. Instead, take it from its ends inward and carry the matter to where it goes.
- **New, the prize in the ground's colours:** the core is drawn as one more material, so the goal looks like rubble.
- **New, the stub exit:** a small, even arc moving straight out under a UI panel.

**Readability at game size** (f1606.png, about 2.3 m a pixel):
- **The band:** a radial profile puts its bright core between 220 and 238 px from the centre, about 20 px (about 45 m). It is about 40-48% filled there, against 7-20% for the sky beside it.
- **The ships:** about 55 x 18 px (about 125 x 40 m). That is as thick as the band, so a ship can sit inside it only if it lies along it.
- **The core:** I drew today's grey core and my six rungs at 14 px over real rubble from the frame (cores_x8.png, cores_q3.png, cores_half_x8.png, all in out/critic-tmp/director-tutfinish/).
  - At three colours, every face, today's included, falls into the same top colour as the lit rubble, so value alone doesn't win.
  - At half size (7 px), copper, gold and nickel still tell apart by hue. Iron, silver and platinum merge unless the rind differs, so the rind is the tell.

### Three directions
1. **The Breakers' Yard.** Ships come apart the way they are cut up at Alang: from bow and stern toward the middle in big blocks, with a hot cut edge. A sleeve of drones wheels round each ship, the build run backwards.
   - References: [Alang Ship Breaking Yard](https://en.wikipedia.org/wiki/Alang_Ship_Breaking_Yard), for stripping the inside before the steel is cut. [Maersk on Alang](https://www.maersk.com/news/articles/2017/01/03/responsible-ship-recycling-in-alang-is-possible), for blocks lifted from bow and stern by crane.
   - What it changes: the hull shrinks as one piece and never scatters.
2. **The Ant Column.** Fire ants take large prey apart above ground and carry the pieces to the mound. Here each ship is unmade into ropes of carriers that pour into the band, and the band swells where they land.
   - Reference: [fire ants taking prey and mounds apart](https://meetings-archive.aps.org/mar/2017/l5/3/).
   - What it changes: the haul is seen going into the swarm.
3. **The Reliquary (the strange one).** Every ship folds into one dense pod caged round the core, and the departing arc carries that single object home at its head. That is unforgettable, but it changes Benjamin's "added to the swarm" into "packed beside it": **[needs Benjamin]**.

### Recommendation
Blend 1 and 2: **cut and carried.** Direction 1 gives the hull a readable whole shape at every moment (art-style §7, one body). Direction 2 gives the gesture and the destination, and keeps Benjamin's two rules: ropes in flight are where order belongs (14 Dec), and nothing vanishes without a landing (21 Dec).

### Style choices
- **F1. Where the ships sit.** Every cargo hull lies along the band, its middle within ±10% of the band's thickness from the band's middle line, in one lane only.
  - Its height is at most 0.8 of the band's thickness (about 36 m on tutorial 0).
  - Neighbours are at least one hull length apart, and no two hulls overlap in angle.
  - The band's near layer is drawn over the hull, as it is now.
- **F2. Capacity goes into length.** More hold makes a hull longer, never taller than F1 allows. A hull is at most 1/20 of the ring's circumference (about 165 m here); past that a new hull is started. The target after that: hold bays budding at the stern, the way the energy ships grow (eships.rs `GROW_S`).
- **F3. Breakdown order.**
  - First 25% of the time: the holds empty from the top down. Ore cells turn to the empty colour (12,14,13) as pods leave.
  - Next 65%: the hull is taken from both ends inward. Each block's order key is |x|/(w/2) + 0.12·noise, largest first.
  - Last 10%: the middle 6-8 blocks of the keel leave together as one knot of carriers.
  - Check: at 50%, the hull is one connected piece at least 45% of its old length, with no stray block more than 1 block from it.
- **F4. The cut edge.**
  - The 1-2 blocks at each cut end step FIRE 3, 4, 5, then go, over 0.6 s before they lift.
  - Each cut drops 1-3 one-block FIRE sparks a second, falling toward the body.
  - The mint flare of the swarm's light stays for building only, so making and unmaking read differently.
- **F5. The sleeve.** Use the build's sleeve (`builders::draw_site`) with its clock started at the breakdown. The sleeve gathers in 1.2 s, and cutting starts once it is there. It goes back into the band 3 s after the last block (`after_s` 3).
- **F6. The carriers.**
  - Each cut end sends 6-12 carriers a second, each holding a block in its own colour.
  - Each flies a bowed path to a landing spot in the band 40-120 m beyond the hull's end. The spot drifts ±10 m every 1-2 s, so the two streams read as ropes, not lines.
  - Each lands behind the band (`behind: true`).
  - Check: in any frame mid-breakdown, two curving ropes join the hull's ends to the band.
- **F7. The haul shows** (later, not cheap).
  - The band thickens by up to 30% over the 60 m where a rope lands, and the swell spreads along the ring at no more than 20 m/s.
  - Afterwards, 1 drone in 4 carries a 1-block pod in the top three materials' colours. The pods stay within +10 of the drones' value (home base, A3).
- **F8. The core, the etched slice.** In a cross-section game the core is literally a cut face, so draw it the way an etched iron meteorite looks: bright, plated, with a crust.
  - The face is at value 185 or more, the brightest thing on screen that isn't lit.
  - It is split into plates of two values in bands at 60° and 120°, each plate at least 3 blocks.
  - The rind is a crescent 2 blocks thick on the side away from the light, 1 block elsewhere, and missing (polished) on the upper-left third.
  - The glint is one block at value 250, also given to the light pass as a small emitter (radius 3 blocks, quarter strength). It jumps to a new plate every 1.5-4 s at random and appears from 90% harvested.
  - The rungs:

| Rung | Face (light / dark plate) | Rind | Inner mark |
|---|---|---|---|
| Iron | blued steel (196,200,206) / (150,156,166) | rust (122,60,34) | one 2x2 troilite nodule (92,74,40) |
| Nickel | brighter (214,222,214), no plates (an ataxite) | green bunsenite (70,120,74) | none |
| Copper | (214,128,88) | verdigris (64,150,128), 2 blocks thick in patches | a 1-block dendrite |
| Silver | (226,228,234) | black tarnish (24,22,26) | a curl of wire at 250 |
| Gold | (236,190,70) | none: the only clean edge | a white quartz vein |
| Platinum | dark steel (value about 160) | none | three tin-white sperrylite specks |

  - References: [an etched Widmanstätten slice](https://commons.wikimedia.org/wiki/File:Widmanstatten_patterns_2.jpg), for the plates, the crust and the round troilite nodule. [AMNH on iron crystals](https://www.amnh.org/exhibitions/permanent/meteorites/building-planets/iron-crystals), finer patterns with more nickel, which gives the nickel rung no plates. [Dendritic copper](https://www.minerals.net/Image/4/50/Copper.aspx). [Wire silver](https://www.mindat.org/article.php/3512/Silver).
- **F9. Glamour.** Core cells keep their rung's colours on every body, outside the body's glamour hue (art-style §5). **[needs Benjamin]**
- **F10. The harvest.**
  - Haulers carrying core metal show a 1-block pod in the rung's face colour.
  - The last 15% of the core's cells (about 7 px) stay drawn as one nugget. When the sim marks the core harvested, a whirlpool of cutters lifts it into the band over 6 s, starting slow (it is heavy).
  - Sparks are drawn inward, as one-block FIRE 3-5 specks. Nothing radiates out and nothing is a streak (the 1817 s shower fails both).
  - The totals don't change; the accuracy critic should still check that the nugget lingering for a few seconds can't be seen through.
- **F11. The departure arc.**
  - Size: ±0.6 rad (about 640 m, 280 px at 2.3 m a pixel, about 22% of the frame; home-base A3's log scale gives the same for 1.85 Mt).
  - Shape: 160 m thick at the head, tapering to 40 m at the tips, the tips fraying in clumps of 4-8 blocks. About 85% filled: the band's 40% packed down, so roughly the same drones.
  - Lopsided: the leading half is thicker.
  - Forming, 5 s, easing out: the far side flows along the orbit both ways in 3-5 ropes, never across the body.
  - Hold, 2 s: a ripple of lamps runs from head to tail.
  - Climb, 13 s: the arc starts slow. Its middle slides 0.5 rad prograde as it rises, so it spirals out rather than going straight.
  - The core rides at the head, the brightest thing in the arc.
  - It leaves the frame away from the panels, along the bearing home from the shared galaxy model (23 Dec: one model everywhere). Against that sky it is a dark silhouette, which is travel.rs T2's first frame.
- **F12. Timing:** the whole ending in 50 s or less: the lift 6 s, the recall overlapping it, ships started 3 s apart, the departure 20 s.

### Ideas for the cinematic critic
- The breakdown starts with the ships farthest from where the arc will form and works round the ring toward it, so the eye is led there.
- First beat: at 90%, a single glint in the rubble.
- The hold before the climb: the arc packs itself dense and goes quiet, then the ripple of lamps.
- Last frame: dark rubble drifting where the body was, empty sky, then the trip.

### Answers to the critics
**Art 1 (how to take a ship apart):** (a) with the carriers in ropes, in the block order of F3-F6. (b), peeling, turns into speckle at 2.3 m a pixel (12 Dec, "static"). (c), sinking, hides the event, though F1 already puts the hull in the band.
- Cheap now:
  - The ends-inward order and a FIRE edge in storage.rs:913-946.
  - Call `draw_site` for ships being broken down, skipping the `gone_s` guard.
  - Push `Courier`s into `st.couriers` as blocks come off.
  - The same order in eships.rs:1937.

**Art 2 (where cargo ships sit, and budding):** Inside the band, as long barges (F1, F2), not above it.
- Hold segments are the right target but not cheap.
- Cheap now: always lane 0 at the middle line (storage.rs:526-540, 795-810), plus a cap on hold height in `design()`.
- The cap is needed with cargo-x4. `design` grows both sides by the square root of capacity, so 240 kt hulls come out about 31-48 m tall against a band of about 45 m.

**Art 3 (the departure arc):** F11.
- Cheap now: `arc = 0.6` and `depart_s = 20` in the data, and the prograde slide in `exit_mother`. The slide is a sim change, so it is recorded and replays shift.
- Small: thicker while leaving, in swarmview's target thickness.
- Moderate: the bearing home.

**Cinematic 1 (a 15 px core that reads as a prize):** F8-F10. It needs a new small painter over the cells still solid (moderate), plus F9.

**Cinematic 2 (the signature motion):** The hull shortens from both ends, each end trailing a rope of carriers into the band. The sleeve is texture; the two ropes are the gesture.

### Confidence
Medium-high on the breakdown and the placement: the film, the code and Benjamin's rulings agree. Medium on the core's colours: only mocked over one patch of rubble. Low on the arc: its forming isn't in any film; a tape of 1876-1900 s would settle it.
