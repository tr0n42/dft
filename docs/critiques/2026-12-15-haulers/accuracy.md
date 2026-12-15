## Accuracy critic: haulers, round two (design proposal)

**Verdict:** pass with changes. Options B, C and D can all be kept physically consistent if the hold stays drawn at 150 t a cubic metre. Option A clashes with the sim's spacing and with the storage ships. Any option that copies storage.rs's cage would draw less ore than the hauler holds.

**Grade:** invented device. That puts me in charge of the matter in the hold, the ground and the kind's own consistency (its size against what the sim books for it, and against its storage-ship siblings at the same compression). The device's look and propulsion belong to spectacle, and art decides the drawing.

### Findings
1. [major] **The hold has to keep its area at every cell size.** `hauler_hold_cells` (game/src/machines.rs:744) divides the load by `KG_PER_HOLD_CELL` = 150,000 kg (machines.rs:129), which is per 1 m cell. It takes no cell size, and the test pins the hold count to that number (machines.rs:1092). If B or C sets `hauler.cell_m` and leaves this alone, a 5,000 t hold shrinks from 34 m² to 8.5 m² at 0.5 m cells, or 2.1 m² at 0.25 m. It would then be drawn at 600 or 2,400 t/m³, 4 or 16 times the density of the storage ships. Instead: cells = capacity / (150,000 × cell_m²), which gives 136 cells at 0.5 m and 534 at 0.25 m. Same 33–34 m², same density as the storage ships.

2. [major] **Don't copy storage.rs's cage onto ore.** storage.rs:138–152 lays ore over the whole hold, then paints struts on top of it (every bay column, plus the top and bottom rows). I counted ore pixels in storage-ships-0.25mpp.png (16 px to the block):

   | Holds | Ore drawn | Shown |
   |---|---|---|
   | 20,000 t | 76 m² (11,400 t) | 57% |
   | 80,000 t | 380 m² (57,000 t) | 71% |
   | 320,000 t | 1,562 m² (234,300 t) | 73% |
   | 1,280,000 t | 6,624 m² (993,600 t) | 78% |

   So storage.rs's own claim (storage.rs:4, one cubic metre of hold per 150 t) is broken by its own painter. The proposal (proposal.md:45) says to draw the hold "as storage.rs paints them". For the hauler, the cage must be extra cells between or around the hold, never on it. Today's hauler already does this: its cage is only the top row's spare places (machines.rs:774). Separately, storage.rs should grow its hold by the strut cells.

3. [major] **Option A doesn't fit the spacing the sim assumes or the storage-ship scale.**
   - **Today's lengths:** from machines.rs:762–857, a hauler is hw + hd + 3 + 3·segs = 18 to 28 m long. Measured bounding boxes at 0.1 m a pixel are 18–26 m wide and 19–23 m tall with tentacles. proposal.md:23 says 22–28, and the comment on drones.rs:522 says 14–22; both are wrong.
   - **Spacing already fails today:** `dock_gap_m` = 24 m (economy.toml:83) claims "a hauler's length clear between two", but leaves +6 to −4 m clear. The draw-time push `HAULER_GAP_M` = 14 m (drones.rs:536) lets two hulls overlap by up to 14 m. At 45–60 m, A overlaps 21–36 m at docks. Those are solid bodies drawn through each other, which goes against Benjamin's 14 Dec ruling: what is drawn must be where the sim has it.
   - **Ground clearance:** `hover_clear_m` hard-codes 4.5 m as half the height (drones.rs:532). A's 16–20 m hull pushes its tentacles into the ground unless the clearance comes from the design.
   - **Scale against the storage ships:** a 5,000 t hauler 45–60 m long is longer than the 29 m storage ship holding 20,000 t (measured). If A keeps a 34 m² hold, the hold is about 4% of a roughly 900 m² silhouette. If it fills the bigger hull, it shows 4 times the load. Either way the family stops being consistent.
   - **Fix:** if A is chosen, derive dock gap, push gap, culling width (`HAULER_W` = 24, drones.rs:523, already shorter than a 28 m hauler, so it pops at screen edges) and hover clearance from the design's real size.

4. [minor] **Option D: the fill level must match across layers.** "Nothing moves when the layer changes" (proposal.md:66) also has to hold for the ore. Half full with hw = 6: the 1 m layer fills 17 of 34 cells, a level of 2.83 m. The 0.5 m layer fills 68 of 136, a level of 2.67 m, and its part-filled row sits in different places. The fix is to drive the fine layer from the coarse one: a filled 1 m cell fills its four 0.5 m cells, and the colours map the same way.

5. [minor, defers to spectacle] **The vents fire backwards relative to need.** They are dark while hovering at work and lit only while moving or settling (drones.rs:1780). Holding 5,002 t up needs the most lift, all the time.
   - On dev-planet-earth-g that is 49 MN from two 1 m vents: about 25 MN/m², roughly 14 times a Raptor (about 2.3 MN from a 1.3 m exit).
   - On the dev planet (radius 5,000 m; my estimate g ≈ 0.004 m/s², from rock density, not from running `real_surface_gravity`) it is only about 20 kN.
   - The flame is a fixed 2–3 blocks whether the hold is empty or full (a 2,500× change in weight).
   - Pick one story and draw it. Either the lift-vanes (8 in economy.toml:714) carry the weight and the vents point aft, or the vents burn at hover with length scaled to load × g.

### Challenge
Choose C, and tie the cell to the cutter's load. At 0.25 m and 150 t/m³, one hold cell holds 9,375 kg, which is 0.94 of a cutter's 10,000 kg hold (economy.toml:41). Set the cell so one hand-over fills exactly one cell (10 t per 0.0625 m², 160 t/m³, a 7% change to the swarm's compression), and each cutter's arrival lights one cell in the hold. A 5,000 t hauler is then exactly 500 cells (31 m², the same size as today), so no gap or clearance changes. The haulers' grain matches the cutters' (Benjamin's 13 Dec exception). And the drawn hold becomes an exact count of the cutters' trips, which no other option gives. Storage ships keep 1 m cells at the same density, so the family's rule is still one density per area.

### What I'd need to see
- `machineview` sheets for B and C after the hold-count fix, with a hold-area count per design (expect 33–34 m²).
- Two docked haulers side by side at 0.1 m a pixel under A's numbers, at the real `dock_gap_m` and `HAULER_GAP_M`.
- `real_surface_gravity()` for dev-planet and dev-planet-earth-g, to firm up finding 5.

### Confidence
High on findings 1–3 and 5's code facts: they come from code reads plus pixel counts of the given pictures (storage pixels counted in Python). In the viewer's placeholder palette some ore cells read grey, so I couldn't count the haulers' 34 cells from the picture; the count rests on the test at machines.rs:1092. Medium on the gravity estimate in finding 5.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\machines.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\storage.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\data\economy.toml, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-haulers\ (crops).
