## Accuracy critic: the exotic devices and the five startups (build review, round 1)

**Verdict:** rework. At spectacle 0 the fusion lash is drawn shorter than the line along which it kills cutters. Its harm costs no energy and starts before the star exists. Several drawn things depend on where the camera is or show rock that isn't there.

**Grade:** invented device. I lead on the ground, on the energy and mass budgets, and on the simulation's rules (lash, zaps, eating). The devices' looks go to spectacle and art.

### Findings
1. [blocking] **The lash is drawn short of its kill line at spectacle 0.** The drawn reach is the simulation's reach times `lev[1]`, which is AccArches, whose real-end anchor is 0.6 (acc_devices.rs:1251; spectacle.rs:197).
   - For a 40 m lash the drawn tip is 14 + 0.6 × 26 ≈ 30 m from the heart.
   - The simulation's last kill disc covers 36-44 m (accumulator.rs:474-486). Cutters die 6-14 m past the visible tip.
   - Fix: give the lash its own part, at 1.0 at the real end. The lever may only lengthen it.

2. [major] **The lash's harm is free and comes early.** It vaporises up to 3 cutters and takes nothing from the charge (accumulator.rs:481). Antimatter pays 250 E for each zap (accumulator.rs:518), about 1 GJ per 100 kg cutter.
   - It fires whether or not the reactor is burning.
   - It can fire from the moment of landing. Nothing waits for `wake_s` (accumulator.rs:658, 786), but the drawn lash needs the grown star (acc_devices.rs:1125). That gives about an 11% chance per landing (22 s / 200 s) of cutters vanishing with no lash drawn.
   - Zaps and the black hole's eating have the same missing wait.
   - Fix: require and take 3 × zap_e, and act only after landed + wake_s.

3. [major] **The lash kills unevenly along its line and never reaches the ground.**
   - Three 4 m discs at 0.35, 0.65 and 1.0 of the line cover only 10-18, 22-30 and 36-44 m. Along the drawn 14-40 m, 10 m is safe: a cutter at 33 m on the line survives.
   - Its target sits at ground + 64 − 40·|cos| m, which is 24-36 m above the standing ground. The data comment "toward the ground beside it" (economy.toml:306) is false, and the E13 ground scorch can never happen.
   - Fix: test distance to the line segment, not to three points.

4. [major] **The exotic devices are drawn at full heat whether or not they burn** (energy_art.rs:1135, `if a.tier > 0 { (1.0, -1.0) }`).
   - Fusion can burn 50 kg/s × 2,000 E/kg = 100,000 E/s, but its cells leave at 1,000 E/s at most (5,000 E every 5 s). So it burns about 1% of the time, and not at all when the ships are full. The star blazes regardless.
   - The antimatter stars swell on the startup clock (acc_devices.rs:1469-1475) while the charge, which is the stored antimatter, starts at 0.
   - Fix: drive the star from the eased burn, as the furnace does, and the antimatter stars from the charge.

5. [major] **Antimatter and black-hole Accumulators can never send a cell up.** A cell is cell_e × cell_mul = 100,000 E, but the charge is capped at buffer_e = 20,000 (accumulator.rs:712, 734, 607, 776). All their energy goes into their own strikes and zaps or is lost. This was there before this range, but it is these devices' energy budget. Please confirm with a test.

6. [major] **The black hole's growth depends on the camera.** It is a count kept by the drawing, not by the simulation (acc_devices.rs:1727-1734): a cutter counts 5, a cell 1, whatever their mass (a 100 kg body against a 2-5 t cell).
   - The count resets on load or after an hour unseen (:451).
   - The simulation keeps events only 12 s (accumulator.rs:144), so meals eaten off screen are lost.
   - This breaks the 14 Dec ruling that outcomes must not depend on where the camera is. Fix: grow it from kg eaten per Accumulator, booked in the simulation.

7. [major] **The hedgehog draws rock that isn't there.** It puts 1-3 DUST blocks above the ground's top every 3-5 m across 60 m, all the time and over bedrock too (it uses `ground_under`, not loose cells; acc_devices.rs:1994-2013). That is roughly 20-40 m³ drawn in air, with nothing taken from below. Fix: raise only cells the simulation marks loose, and leave their own places empty.

8. [major] **Burnt-out keepers fall at a hard-coded 9 m/s² and fall into the rock** (acc_devices.rs:1315).
   - The dev planet is 5 km in radius (dev-planet.toml:20). Its pull is 4/3·π·G·ρ·R ≈ 3.8e-3 m/s² at ρ = 2,700 kg/m³, so the fall is about 2,400 times too fast.
   - There is no ground check. From about 44 m up the keeper reaches the ground at 3.1 s and is drawn 28 m into the rock by 4 s.
   - Its burnt speck appears somewhere else: 20 m along the lash (:1368), not where it fell.
   - This breaks the 14 Dec ruling that nothing passes through solid ground.

9. [minor] **Fission's Cherenkov runs backwards** (acc_devices.rs:798).
   - Cherenkov light scales with power, so it should be brightest at working power, not fade to green.
   - It dips 30% inside each step of pulling the rods out. Pulling rods out gives a jump, then a further rise; only putting them in gives a dip.
   - Cherenkov light also needs a transparent medium. The threshold is about 0.26 MeV in water and about 21 MeV in air, so show it as coming from water inside the eye. [The working green defers to spectacle.]

10. [minor] **The black hole's beams don't add up.**
    - The downward jet ends in empty space 20 m above the ground (acc_devices.rs:1975). A beam can't stop with nothing in its way: either it marks the ground or it isn't there.
    - The neutron star: a 7 m ball at neutron-star density is about 7e19 kg, with a Schwarzschild radius of 1e-7 m. A 12 m shadow needs about 1.5e27 kg. [Defers to spectacle.] The orbital beam should still cost the swarm energy.

11. [minor] **The smoke arms only push while on screen** (`pour_movers`, game/src/accumulator.rs) and nothing removes smoke at the hole. Smoke piles up instead of "ending on the disk", and the air depends on the camera (11 Dec ruling).

What I checked and found sound:
- The ram's-horn tracks curl tighter along the tail and in opposite senses, as an electron-positron pair losing energy in a magnetic field does.
- The horizon smear slows and reddens, which is the right direction.
- Pink is right for hydrogen plasma. Keep the star reading as a thin plasma. As a solid ~6,000 K surface 28 m across it would radiate σT⁴·4πr² ≈ 1.8e11 W, about 2.9 MW/m² on ground 70 m below, which would melt the rock.

### Challenge
The real harm a fusion reactor does is neutron radiation: steady, falling off as 1/r², and present only while it burns. The lash is invented. A dose field would be more honest:
- Cutters' lifespan drains in proportion to burn power / (4πr²), instead of the hard 20 m edge at 3× that E13 proposes.
- Harm follows the energy actually made, so an idle star is harmless and the budget closes.
- It costs one multiplier per flock.
- Their reddening lamps show it.

Keep the lash as the rare visible spike, paid for from the charge.

### What I'd need to see
- A test that an antimatter Accumulator ever ships a cell (finding 5).
- Simulation heart against drawn heart over a walk, in metres. If the drawn heart swings away, the 4 m kill discs miss the drawn lash.
- A film of the first 22 s after landing with cutters near, logging Lash, Zap and Eat events.
- A black-hole film taken off screen and back, with the hole's size logged.

### Confidence
Medium-high on 1-8, which come from reading the code and doing the sums. I could not run the game. Medium on 5 until a test confirms it.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\acc_devices.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\units\accumulator.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\energy_art.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\spectacle.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\data\economy.toml
