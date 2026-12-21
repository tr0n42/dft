## Art critic: energy storage ships, the redesign (Isopod Tanker)

**Verdict:** rework. The materials are a real step toward the Noita look, but the ship is not one welded piece, its parts outshine its energy, and it falls apart in the turn.

**Grade:** invented device, so I decide how the ship is drawn (blocks, palettes, light, motion) at every grade. What the cells do and the fluid's rules are out of scope. I checked the work against the director's direction.md choices 1-12 and style choice E6. There is no choice.md, so Benjamin has not picked this direction.

What works: at 0.5-2 m a pixel the scalloped back, the steel crests, the brass frames and the rust read as real materials. The ships at 6 m a pixel measure a mean chroma of 58, against the target of 18.

### Findings
1. [blocking] **The ship is not one welded piece.** On n02a.png, a flood fill of the non-space pixels finds pieces cut off from the hull: the belly bulb (x 459-498, y 465-499), the next belly part (624-658, 455-499) and a tail fin rod (1269-1318, 330-334). On n05.png I count about 30 loose pieces of 20-41 blocks along the belly rows of the 11 kits. Causes in the code:
   - The hanger filament stops at w = -2 (eships.rs:858-860).
   - Each part then leans back a block for every 3 down (eships.rs:787), away from its hanger.
   - Round parts leave their top rows empty.
   - The Fins' stem is drawn only on even rows (parts.rs, `K::Fins => x == 0 && y % 2 == 0`), so the fins are 1-block rods that don't touch.
   - Fix: weld each part to a socket on the keel, make the filament end in the part's top block, and flood-fill test every design.
2. [major] **The parts outshine the energy, against E6** ("windows and parts at least a step under"). `C::Glow` (eships.rs:2459-2471) lights library bulbs at ION 1 when the singularity is present, a step brighter than the fluid's own lit rim (ION 2). For the other kinds it uses `lit(k)`, the same step as the fluid, not one under. The belly bulb on n02a is a resting 8x7-block disc of (217,237,255). answers.md choice 1 allows pale steps only as 1-block lines. The fix is `under(k)`/`body(k)`, and ION 3 at most.
3. [major] **The turn shows a hollow lattice.** On turn-4.25.png every ship is a stack of separate arcs with space showing through its middle. The flood fill finds 10 or more pieces in each column of the sheet. The cylinder roll (eships.rs, `rolling`) wraps the profile round its axis, and the new gaps between crests and under the belly become holes. The turn code is unchanged, but the new body breaks it. Fill each column's cross-section solid between its lowest and highest block.
4. [major] **Ageing pops, and every ship ages at the same moment.** The age level is a step function (eships.rs:531-541) and keys the cache (1255), so a ship repaints in one frame at 20, 60 and 900 s. Every shell except the newest takes its age from the ship's birth (1557-1558), so ships born together all gain their chips in the same frame. This breaks "nothing pops" and Benjamin's 20 Dec ruling that a moving shape keeps its blocks' colours. Separately, the Replete's livery is PRIMER, so on that kit ages 1 and 2 look the same (age-1.png against age-2.png) and its growth can't be seen (direction, "Recommendation").
5. [major] **Below the arches the hull is a box.** Every window has the same top and bottom rows (`win_top`, `belly`; eships.rs:597-598), and the keel is flat. The plates' overlapping lips stop at `win_top` (eships.rs:731), so the shell joints never run down the flank as an isopod's do. On n05 the lower 55% of every kit is one rectangle. At 6 m a pixel (n6) the ships are rounded bars, the director's own habit 1.
6. [minor] **The 6 m three-colour test fails** (choice 12). I cut n6.png to three colours with k-means (best of 20 seeds). The result is space (11,12,15), dark hull (94,69,49) and light hull (172,126,90). The window's light band does not survive.
7. [minor] **Some parts are hollow outlines.** The Receiver and the Hatch come out as 1-block hollow squares (n02a: on the belly near x 950, on the crown near 790,160), and in game.png the far flank shows brass hooks. The library hand-off guesses the parts' insides (`inside`, parts.rs). These read as icons, not machinery.
8. [minor] **Colours outside the palettes:**
   - `mix(cc, sc, 0.5)` at age 2 (eships.rs:1059), and the Tortoise's `mix` (eships.rs:518).
   - Literal colours: `[0.2,0.2,0.2]` (eships.rs:1107) and `[0.86,0.82,0.72]` (eships.rs:2838).
   - The liveries are literals, not named palettes.
   - The new palettes live in parts.rs, not look.rs as choice 7 says.
9. [minor] **Dark liveries sink into space.** Below the machines' shadow floor (luminance 31, machines.rs:135) on n05: 27% of the Trilobite's pixels, 25% of the Firefly's and 22% of the Goliath's. The windows' dark tops add to those shares.
10. [minor] **A checkerboard haze in the game.** In game.png (crop 620-700 x 300-350) there is a regular checker of 3 m cells round the ship, luminance 32 against 37-50. It is probably the light pass. A checker is exactly the readable geometry Benjamin rejects.

### Challenge
Wrap the tergites down the flanks. Let each shell's overlapping edge run the full height to its underside point, and let each window follow its shell's arch: deeper under the crest, shallower at the dip, with the level running through all of them. One change would fix finding 5, give the isopod read from the plates rather than from the crest line alone, and give the cylinder turn a solid ring at every joint (finding 3). A straight brass band of windows is a tanker. A row of arched plates, each holding a pocket of light, is a creature.

### What I'd need to see
- The turn taped at 60 fps with the new body.
- A tape at game times 20, 60 and 900 s with several ships in view.
- The belly parts trailing during accelerations (choice 11).
- The game at 2 and 6 m a pixel.
- Whether the checkerboard haze also appears round other emitters.

### Confidence
High on findings 1, 2 and 4: I measured them and found their cause in the code. Medium on 3 and 5, which rest on stills and on what the direction meant.

### Questions for the director
1. Should the windows follow each shell's arch, with the plate overlaps running down the flank to the underside point, or does the straight band stay (finding 5; n05.png)?
2. Belly parts: should they weld to a socket on the keel, or hang by a visible sagging filament that ends in the part? Which reads as one piece at 2 m a pixel (n2.png)?
3. The Replete's livery is its own primer. What should it be, so that new shells show?
4. How should a shell's age arrive: a block-by-block reveal over seconds, couriers painting it, or paint running down from the crest? And should ships of the same age be staggered?

Files: evidence in C:\users\tron\Downloads\DFT\out\critic-tmp\2026-12-21-ship-redesign\. My crops are in C:\users\tron\Downloads\DFT\out\critic-tmp\art-ship-redesign\ (belly.png, tail.png, crown.png, t4.png, g1.png, g1c.png, g2.png, g2r.png, ages.png, trilo.png).
