## Art director: energy storage ships, redesign

**The obvious version:** the obvious design is a cartoon bug: a head with an eye, a humped pronotum, three stick legs with knees, antennae and a horn, then a long tube of tank behind, all in one mid-grey. Nearly all of the current work is that version. In the filled-black silhouette (out/critic-tmp/director-ship-redesign/sil.png), all eleven kits are the same shape: a head bump, a hump, a comb of stick legs and a straight-topped sausage. Only the horns differ. The insect is told by anatomy, which Benjamin ruled out on 20 Dec at night ("don't need a head and thorax ... silhouette of an insect-like shape").

**Defaults spotted:**
- **Habit 1, a box on legs.** The abdomen's top line is dead flat on every kit (k05.png, all rows). Growing a segment only makes the sausage longer.
- **Habit 4, one mid-grey everywhere.** I measured the first ship's hull in k05.png (crop 250-540 x 70-100). Its luminance is 75 with a spread (std) of 22, and its mean chroma is 4. For comparison, a lit stone pillar in Noita's Steam screenshot measures luminance 98, spread 37, mean chroma 25, and its top 10% of blocks reach chroma 53. That gap is the "gray and flat" he named.
- **Habit 14, stick legs.** Legs with knees and thin shins (c1.png).
- **New habit 27, "Insect by anatomy."** Eyes, antennae, mandibles and stick legs stuck onto a hull to say "bug". Instead, the insect lives in the outline: overlapping plates, a sawtooth underside, a shield at the front and a fan at the back.
- **New habit 28, "Clean paint."** A material drawn as one colour with grain but no history: no seams, chips, streaks, tide marks or second material. Instead, every surface carries at least two materials and a story of age (Noita's moss over stone).

**Readability at game size:**
- **Silhouette:** the kits are not told apart. Every one reads as a bug, but only through head and legs, which are now banned.
- **Blur:** at 6 m a pixel (k6.png) each ship becomes a grey bar with an orange-and-blue stripe. The stripe carries all the colour (chroma 32 there, nearly all of it fluid).
- **Three colours:** the cut came out as space, a second near-black, and grey hull (q3.png). The fluid window disappears entirely into the hull colour.
- **My mock of the recommendation:** I drew a rough 1-block mock (mock_sheet.png in the same folder). Paint alone lifts the hull's chroma at 6 m a pixel to 29-45, and the overlapping plates read at 1 and 2 m a pixel. The plates' notches vanish at 6 m a pixel unless the dip between crests is at least 6 blocks. The window still falls out of a three-colour cut unless the far view draws it lit. Style choices 4 and 12 fix both.

### Three directions
1. **Isopod Tanker.** A painted, rusting tanker made of overlapping arched tank shells, one per segment, with the outline of a giant isopod:
   - a scalloped back, with each shell's trailing edge lapping over the next;
   - a pointed plate hanging below each shell, giving a sawtooth underside;
   - a low shield at the front and a fan at the back;
   - no head anywhere.

   The shared parts library hangs under the belly in a row, which reads as legs at 2-6 m a pixel. References:
   - https://en.wikipedia.org/wiki/Bathynomus_giganteus (photo downloaded): from the side the head hides under the first plate. The insect read comes from the overlapping plates and the sawtooth underside alone.
   - https://en.wikipedia.org/wiki/LNG_carrier (photo downloaded): a row of domed tanks on one hull, a pipe run over the top, and paint that is green above and red below the waterline.
   - Ian McQue's flying hulks, https://reactormag.com/concept-artists-weatherbeaten-ships-ply-oceans-of-air/: patched, painted and rusted ships in the air, rust reds against greys with pops of yellow.
   - Noita, https://store.steampowered.com/app/881100/Noita/ (screenshot measured above): each material is a texture with seams, a lit top lip, and a second material growing over it.

   This replaces the anatomy. The fluid window becomes one window per shell, framed in brass.
2. **Gasholder Weevil.** Each segment is a telescoping gas holder. The rings rise as the store fills and sink as it empties, so the back line itself is the gauge, under a shield-bug outline. Reference: https://en.wikipedia.org/wiki/Gas_holder (the lifting bell, the rings and the stair cage). This is the most literal "engorged and anaemic", but the guide cages are long rigid bars, which the 10 Nov mandate forbids, and stacked rings read as stripes (habit 9).
3. **The Diving Bell** (the strange one). A slim black keel shaped like a water beetle carries the whole store under its belly as one naked, quivering drop of layered fluid, gripped by library clamps. Each new segment lengthens the keel, adds a clamp pair and stretches the drop. References:
   - https://en.wikipedia.org/wiki/Diving_bell_spider: a creature that holds its store as a bubble in its legs.
   - https://en.wikipedia.org/wiki/Glomeris_marginata: a shiny keel of hard plates.

   It would be unforgettable: a sky of black keels each clutching a glowing drop. But it throws away the hull, which is the swelling gauge, and the store as a naked, barely held mass collides with the exotic family's look.

### Recommendation
**Isopod Tanker**, with one idea taken from the Gasholder: each shell's crown lifts 0-3 blocks with the fill.
- It meets all four of Benjamin's points: no head or thorax, an insect outline, mostly machine, and parts from the shared library.
- Paint, rust, brass and oil answer "gray and flat" with real materials rather than a tint.
- Growth is pure insertion: the front and back are sized by height, not length, so a ship grows longer and stays itself.
- A new segment arrives in red-oxide primer, so growth can be read at 2 m a pixel.

### Style choices
1. **Parts, front to back:** a front shield, then N tank shells (2-9), then a tail fan.
   - Shell length is the segment length, 18-32 m by seed. Neighbouring shells differ by at least 1 block.
   - Hull height H = clamp(1.5 × segment length, 26, 52) blocks, fixed for the ship's life.
   - The front shield is 0.7-0.9 H long and the tail fan 0.45-0.6 H. Neither changes as the ship grows.
   - Delete heads, eyes, antennae, horns, mandibles, stick legs, the thorax, wing-case striae and eye sheen (`F_SHEEN`).
2. **The back line:**
   - Each shell's top is an arch peaking 35-45% of the way along.
   - Its trailing edge drops 3 blocks and overlaps the next shell's front by 3-5 blocks. The overlap is drawn over the next shell, with a 1-block lit lip and a 1-block shadow under it.
   - The dip between crests is 6-9 blocks.
   - The tallest crest is on shell 2 or 3 (by seed), and the last two shells step down 2-4 blocks each, so front and back are never mirrored.
   - The crown rises 0-3 blocks with the fill.
3. **The underside:** each shell has one pointed plate at its lower back corner, hanging 4-8 blocks below the keel and pointing backward. Neighbours differ by at least 1 block.
4. **The front shield:**
   - Its top is at 0.65-0.75 H, at least 6 blocks below the first crest.
   - Its chin rakes up 20-30°.
   - Three types by kit: wedge, shovel (flat and low) or cowl (rounded, with an intake grille of 1-block dark slots 2 apart).
   - Its face is quiet: livery and at most 2 seams. The detail rests here.
5. **The tail fan:**
   - Its top falls from 0.6 H to 0.25 H.
   - Its bottom edge flares 3-6 blocks below the keel.
   - It carries two library `Fins` as tail fins and 1-2 library vents, each with a small flame (`VENT_FLAME`) tied to its vent.
6. **Windows:** one per shell, over the lower 55% of the shell, between the plate band above and the belly grime band (the lowest 12%) below.
   - Frame: 2 blocks of BRASS 2, with a BRASS 0 top lip.
   - The level runs on through every window. The fluid rules of answers.md (choices 1-5, 17, 20-24) stand.
   - Joints between shells are 2-3 blocks of sinew bellows (Metal::Sinew, alternate rows lit and dark at uneven heights), with the existing spiracles.
7. **New named palettes** (sRGB, lit to grime), added to look.rs:
   - RUST: 168,86,42 / 140,66,34 / 104,48,28 / 70,36,24
   - STEEL (bare): 176,174,166 / 140,138,132 / 104,102,98
   - BRASS: 204,164,84 / 160,122,58 / 112,84,42 / 72,54,32
   - VERDI (verdigris, on brass): 110,170,146 / 76,126,108 / 50,88,76
   - OIL: 30,26,28 / 20,18,22, plus a sheen of 84,70,110
   - PRIMER: 176,84,58 / 150,62,42 / 112,46,34 / 74,34,28
   - TEMPER (heat tint, nearest the heat first): 196,170,100 / 166,110,60 / 120,70,120 / 64,84,150
8. **Liveries are the kits, after real insect colours:**

   | Kit | Livery (main step) | Front | Tail | Back line |
   |---|---|---|---|---|
   | Replete | PRIMER | wedge | fan | scalloped |
   | Hercules | olive 150,138,74, spots 40,36,30 | cowl | fan | elytra: one smooth shell over the front 60% with a split line, the rest scalloped |
   | Goliath | black 42,38,34 with bone 196,186,160 stripes along the crown | shovel | fan | scalloped |
   | Stag | chestnut 120,58,34; two large library `Clamp`s folded under the front | wedge | blunt | scalloped |
   | Oil | blue-black 46,48,72, violet lips 96,84,140 | cowl | blunt | swollen: crest dip 8-9 |
   | Honeypot | amber 176,120,40 | cowl | fan | scalloped |
   | Tortoise | gold 190,156,70, lit 230,200,110 | wedge | fan | scalloped |
   | Bombardier | orange 196,96,40 front and tail, blue-black 36,44,70 shells | wedge | spike | scalloped |
   | Trilobite | black 36,32,30, orange 200,110,46 underside points | shovel | spike | flat and wide, underside points 7-8 |
   | Ironclad | bare 70,68,64, with the heaviest rust (35%) | shovel | blunt | scalloped |
   | Firefly | black 34,32,36, pink-red front 190,80,80 | cowl | fan | scalloped |

   Each livery takes lit, main, shade and grime steps at ×1.2, ×1, ×0.75 and ×0.5. The livery's lit step stays under luminance 190, so the fluid stays the one focus (E6).
   - Tortoise: under 1/3 full, it steps toward red-orange 190,80,40 (the real beetle reddens when stressed).
   - Firefly: its tail fan has a 4-6 block lantern in the swarm's colour.
9. **Surface, keyed to the ship's own blocks and baked once,** so nothing reshuffles in motion (art, 20 Dec):
   - **Plates:** 6-10 by 4-7 blocks in staggered courses, seams at grime step, each plate's top row one step lighter. Each crest's top row is STEEL 1.
   - **Rivets** at 1 m a pixel or closer: a lit dot every 3 blocks along the seams.
   - **Chips:** 3-8 per shell, 2-6 blocks, STEEL centre with a 1-block RUST ring.
   - **Rust streaks:** from seam crossings, window bottoms and fittings. 1-2 blocks wide, 4-16 long, RUST 1 to 3 going down, 30% ending in a bead.
   - **Big wear** (must read at 2 m a pixel): a ragged belly tide band (grime mixed with RUST 3 and OIL, top edge ±2 blocks). Each crest worn to bare steel or rust over 30-50% of its length, 3-5 blocks deep.
   - **Oil:** one streak 6-14 long under every `Valve` and `PumpBulb`, with a sheen block every 6.
   - **Temper:** hull blocks beside the fusion, antimatter and singularity bands take TEMPER steps (straw nearest), 2-6 blocks deep, in place of the old scorch (E7).
   - **Targets** on the hull at 0.5 m a pixel, windows and parts excluded: luminance spread at least 25, mean chroma at least 18, top 10% chroma at least 40, at least 4 material families on every ship.
10. **Age:** each shell keeps its build time in game seconds and is baked at four levels:
    - 0: STEEL;
    - 1: PRIMER, from 20 s;
    - 2: fresh livery, from 60 s, with no chips;
    - 3: weathered, from 900 s, to full counts.

    The design cache is keyed on these levels (at most two new designs a frame still holds).
11. **Parts placement (the recipe):**
    - **Belly:** exactly one hanging part per shell, between the underside points: `Clamp`, `Receiver` (the courier dock and belly valve: on shell 1 and at least one in every 3 shells), `PumpBulb`, `Valve` or a small `Vat`.
      - Each is 5-9 wide and hangs 6-14 blocks, leaning back 1 block for every 3 down (stepped, never rotated). Lengths shrink toward the tail and neighbours differ by at least 2.
      - Each is linked to its window's floor by a library `sag` filament carrying the densest kind.
      - They trail 0.3-0.6 s behind accelerations and turns.
    - **Crown:** 1.0-1.4 parts per shell from `Globe`, `Valve`, `Gauges`, `Vent`, `Hatch` and `Mast` (at most one Mast in 3 shells, 10-18 tall, with a lamp in the swarm's colour). Never two bare crests in a row.
      - All crown parts are joined by one dorsal `conduit`, 3 wide, with a knuckle at each joint. Its sight glass shows the top layer's colour.
      - Exotic layers add E2 keeper cleats on the flank at their own height.
12. **At each zoom:**
    - **0.5-1 m a pixel:** everything.
    - **2 m a pixel:** drop rivets and 1-block chips; keep the big wear, the streaks of 6 blocks or more, and the parts.
    - **6 m a pixel:** the livery as the body (averaged chroma at least 18); a 1-px STEEL top line; the crest notches; the underside points and belly parts as a row of 1-px dark teeth; and the window drawn as its lit far read, at least 1 px of the densest present layer's lit step. Cut to three colours, the result must be space, livery and light band.
13. **How the parts are split:**
    - **The shared library,** moved out of acc_parts.rs into a new game/src/parts.rs for every machine:
      - the medium type (`Med`);
      - the router (`conduit`, `sag`);
      - the shared parts: `PumpBulb`, `Vat`, `Globe`, `Valve`, `Gauges`, `Fins`, `Hatch`, `Ladder` and `Receiver`, plus new ones: `Clamp` (a 3-piece folded grab arm with a claw), `Vent` (the haulers' thrust nozzle), `Mast` (stepped and tapered, with a lamp), `Telltale` (a lamp on a bracket) and `Cleat` (a keeper perch);
      - a facing (up, down or side) so any part can hang;
      - the materials module: the palettes of choice 7 and the surface treatment of choice 9 as functions any painter calls. The Accumulator gets the materials too.
    - **The ship's own attachments,** in eships.rs:
      - the tank shell with its window, the underside point, the front shield (three types), the tail fan (three types) and the sinew joint;
      - the crown lift, the dorsal spout (the spend valve), the intake mouth;
      - the age bake, the liveries, and the energy-kind marks (soot drips, fission's seep and the rest).
    - acc_parts.rs keeps the Accumulator's body plan, recipe and device parts.

### Ideas for the cinematic critic
- **A segment grows:** the tail fan unlatches and slides back over 3 s. A sleeve of couriers lays the new shell in glowing blocks (as storage.rs does). It comes out bare steel and then primer. Fluid pours in through the joint, and every ship's level dips together.
- **A new ship:** the keel is laid as a dark spine, the shells arch over it one by one, the front shield goes on last, and the livery is painted down from the crests.
- **A delivery:** a belly `Receiver` opens, the cell is drawn up, and a pulse of its kind rises from the window floor to its own layer.
- **Spending:** the dorsal spout opens and a slug of the top layer's colour races forward along the conduit's glass.
- **Full:** the crowns lift, the joints stretch and the spiracles breathe vapour.
- **Empty:** the ship rides low and slow, its lamps drop to one in three, and the Tortoise reddens.
- **A rare beat:** near an antimatter or singularity band, a rivet pops and falls as a 1-block bright fleck, while the temper tint creeps up over minutes.

### Confidence
Medium. It rests on:
- the measured chroma gap against Noita;
- the mock's tests at three zooms;
- direct use of Benjamin's 20 Dec words.

It is lower on two points:
- The new palettes and the move of the materials to all machines are game-wide: **[needs Benjamin]** before the Accumulator and the haulers adopt them. Tonight they apply to the ships only.
- Whether the beetle-shell back line on the Hercules counts as "insect silhouette" or "anatomy" to him is untested.

Files:
- The silhouette and three-colour tests: C:\users\tron\Downloads\DFT\out\critic-tmp\director-ship-redesign\sil.png and q3.png
- The mock at three zooms: C:\users\tron\Downloads\DFT\out\critic-tmp\director-ship-redesign\mock_sheet.png
- The references: C:\users\tron\Downloads\DFT\out\art-refs\ship-redesign\
- The mock script: C:\Users\tron\AppData\Local\Temp\claude\s\728335364066\scratchpad\mock.py
