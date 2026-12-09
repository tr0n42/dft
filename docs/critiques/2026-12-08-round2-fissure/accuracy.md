## Accuracy critic: Fissure charge (100 kt, as built)

**Verdict:** rework. The ground's response ignores the yield it is given. 100 kt goes into the rock and comes out as a 4 m swell and a few thousandths of a percent of motion. Rock is deleted "as gas", and the voids left behind stand under rubble roofs.

**Grade:** invented device. Science leads on the chemistry (energy density, detonation speed, gas made) and on the ground (heave, crater or none, caving, repose). Spectacle leads on the device: the dart, the drillers, a flowable explosive pumped in 2 s, the glow, the shape of the fan.

### Findings
1. [blocking] **The energy budget is off by about 1000 times, and "no crater" is not physical at this yield.**
   - At 100 kt the reach is 42·kt^⅓ = 195 m and the dart sits 19.5 m deep (fissure.rs:23, 25). The loosened volume is about 1.5e7 m³. That is a powder factor of **6.5 kg TNT/m³**, roughly ten times a cast blast (0.5 to 1 kg/m³), and cast blasts throw rock at 15 to 25 m/s.
   - In rock blasting, 3 to 15% of the energy goes into motion (Sanchidrián, Segarra and López 2007, IJRMMS 44:130). That gives this rock an average speed of 32 to 56 m/s.
   - The code computes v0 = 21 m/s, then caps the rise at 0.35 of the heave's thickness (sapper.rs:9839, HEAVE_SWELL). The result is ≤8.7 m/s and ≤3.9 m at every yield. My sum of the heave's kinetic energy: **2e10 J, about 5 t TNT, 0.005% of the yield**.
   - The top of the fan is about 20 m deep. That is the cratering regime: Buggy put 5 × 1.1 kt at 41 m and cut a trench about 260 m long, 77 m wide and 20 m deep.
   - Fix: either size the reach by powder factor so the rock is loosened in place (0.3 to 1 kg/m³ gives a reach of 78 to 117·kt^⅓ m) and put the dart deeper, or keep 42 and let the ground over the fan be thrown. In either case, take the cap off at lever 0.
2. [blocking] **Rock "lost as gas" breaks the energy budget.**
   - fissure_open (fissure.rs:909-922) vents each blown-open cell of rock.
   - A chemical explosive cannot vaporise its crack walls. One cubic metre of explosive holds about 1.6 t × 4.2 MJ/kg = 6.7 GJ. Vaporising one cubic metre of rock takes about 2.6 t × 10 to 14 MJ/kg = 26 to 36 GJ. That is four to five times more than all of the explosive's energy, before any of it goes elsewhere.
   - The ledger books rock that never left, and never books the explosive's own mass (about 1e8 kg).
   - Fix: make the crack room by displacement when the explosive is pumped in (ground jacked up by that volume, as hydraulic fracturing does). At detonation, vent the explosive's mass, not the rock's.
3. [major] **The explosive's gas never comes out.** 1e8 kg of TNT makes about 7e7 m³ of gas at standard conditions (about 0.74 m³/kg), and roughly ten times that while hot. It has to vent up through the loosened rubble. At lever 0, frames 10 s and 20 s show only the two pools' columns; nothing comes off the loosened ground.
4. [major] **Loosened rock does not bulk, so the void rises into a pocket under a roof of loose rubble.**
   - Loosening only relabels cells (fissure.rs:1039-1041). The game's own rule 2 says broken rock takes 1.35 times the room (explosion-rules.md:21-25).
   - Lever 0, 20 s, under the crest: an open pocket about 90 m wide and 5 to 25 m tall (full frame x 567 to 660, y 240 to 268). I count 2,345 sky-coloured pixels below the surface between x 560 and 680, which is about the whole blown-open room.
   - The roof is 10 to 25 m of ground, inside the loosened radius (the dart went in at the crest). Rubble cannot arch that span.
   - With bulking, the room would be used up within a few metres of each crack.
5. [major] **Beds are dragged down in vertical fingers.** Lever 0, 20 s, full frame x 500 to 700: the tan beds are pulled 35 to 50 m down in streaks 1 to 3 m wide (the clearest at x≈567, reaching y≈420). This is each column caving straight down into a slot 1.2 m wide. In reality the slot fills from its walls, and the surface sinks in a trough with i ≈ 0.35 to 0.5 z (Peck 1969). That is the code's own FISSURE_DRAW, which is skipped while FISSURE_CAVE is on (fissure.rs:752-761).
6. [major] **The detonation speed is slowed in the simulation at every lever.** It runs at reach/0.8 s, which is 244 m/s at 100 kt (fissure.rs:39, 290). That is the speed of burning, not detonation; a real detonation runs at 6 to 8 km/s. Carving, loosening, cave-ins and pools are all timed to it. It is not on the lever. At 0 it should be real, with any visible slowdown coming from `slow_motion` or from a named part.
7. [major] **At lever 1, glowing rock stands in spires.** Frames 10 s and 20 s, full x 1046 to 1074: spires 45 to 68 m tall at 65 to 80 degrees, still standing after at least 10 s. The lever may scale size, speed or count. It may not break the angle of repose, and molten rock flows. I did not find the cause.
8. [minor] **The vent pools add energy.** The main charge goes off at the full yield (fissure.rs:691), and each pool adds another 0.005·kt on top (fissure.rs:704). The pools' explosive should come out of the main yield.
9. [minor] **Rubble rests too flat.** REPOSE_FAR = 1.0 gives 26.6 degrees (sapper.rs:279-283), while the comment at sapper.rs:4170 claims 35. The heap at lever 0, 20 s (x 428 to 498) has exact 1:2 flanks. Broken rock rests at 35 to 40 degrees. The same heap stood at 72 degrees at 10 s.
10. [minor] **A stale claim in a comment.** fissure.rs:102-105 says "99 m/s at 10 Mt, up some 60 m". The heave is capped at about 3.9 m at every yield. Without the cap, 99 m/s would rise about 500 m under 9.81 m/s², and the 60 m figure assumes the 8 g pull from SPALL_HOP_S.

### Challenge
Make "heave, loosen, slump, no crater" come out of the physics instead of out of caps. Put the dart deep enough that the shallowest explosive is below the cratering regime, and set the reach from a loosening powder factor (about 0.5 kg/m³). Give the loosened rock rule 2's bulking, and let the gas vent through it.

The result is what contained underground shots do: the ground swells and settles, gas and dust leak out across the zone, and the surface sinks into a shallow, smooth trough where the cavities collapse. That is the weapon's intended identity. It would also remove the pocket, the fingers and both blocking findings, without the HEAVE_SWELL cap, and with energy that adds up.

### What I'd need to see
- **The detonation itself.** The sheet's times run from the dart being shot, not from the detonation. Frames 0.02 to 0.8 s are before the detonation, which happens at 5.0 s, so only 0, 5 and 15 s after it are shown. I need frames 5.0 to 8.0 s every 0.1 to 0.25 s to see the detonation run, the heave and the cave-ins.
- **A tail at 30 to 160 s,** to see whether the pocket under the crest ever falls.
- **DFT_BLAST_LOG output:** the cells vented and the count of vents.
- **The same film at lever 0 with lava inside the reach,** to see whether the spires happen at 0.
- **A source for the cloud height of a 0.5 kt high-explosive surface burst.** Not settled; I found none, so I made no finding on the pools' clouds.

### Confidence
- **High** on 1, 2 and 6: they rest on the code's own constants and standard blasting figures.
- **Medium-high** on 4, 5 and 7: measured from the frames.
- **Low** on the cause of 7.

Sources: [Operation Snowball](https://en.wikipedia.com/wiki/Operation_Snowball_(test)). Searched for a cloud height; it gave none.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\src\units\fissure.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\units\sapper.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\explosion-rules.md. My crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-fissure\ (drip-020.00.png, void20.png, c2-1-20-right.png).
