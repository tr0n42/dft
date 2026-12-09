## Accuracy critic: Nuclear charges, on the ground and in the air

**Verdict:** rework. The crater, thermal and overpressure numbers hold up. But at lever 0 the cloud stops far too low, turns to soot, and the blast front and early fireball run on the wrong clocks.

**Grade:** Real. So at spectacle 0 science leads on sizes, timings, heights and what the cloud is made of. Art decides how it is drawn. Exaggeration belongs on the lever, above 0.

### Findings

1. [major] **The cloud tops out about 3x too low on this body.** cine.rs:184 caps the climb at `max(3 × atmosphere_m, 4 × ball)`, and dev-planet-earth-g.toml:31 gives 600 m. With the code's own sums at lever 0 for 10 kt: ball is 177 m, the start rate is (1800 − 21)/54 ≈ 33 m/s, and the cloud levels off at h0 + rate·tau ≈ 1.8 km. Glasstone and Dolan 1977 §2.17 give a 10 kt cloud top of 19,000 ft (5.8 km). The sim also takes every body's air as Earth's 101 kPa (sapper.rs:681). At 9.81 m/s² that air has a scale height of RT/Mg ≈ 8.4 km, not 600 m. So the blast and the cloud are computed in two different atmospheres. Separately, `mushroom_top` (cine.rs:239) gives 12 km at 1 Mt, where G&D Table 2.12 has the cloud at 12 miles (19 km) by 3.8 min. Fix: take the ceiling from the air the blast uses, not from the drawn sky.

2. [major] **Black soot at lever 0.** At 2 s the 10 kt fireball is wrapped in near-black billows (nuc-surface-10kt-frames/shot-002.00.png). At 5 s the 100 kt air burst, 300 m up with nothing to burn, is a black and red ball (nuc-air-100kt-frames/shot-005.00.png). The cause is that the fireball and cap both use the FIRE palette (look.rs:61–70), which cools to [0.27, 0.22, 0.2] and [0.38, 0.36, 0.35]. In reality the fireball cools to reddish-brown (nitrogen oxides) and then a white cloud of condensed water (G&D §2.08). Only the stem's ground dust should be brown. The black smoke share is still unwired on the lever (spectacle-lever.md, item 3), yet it already shows at lever 0.

3. [major] **The air-blast front runs at a fixed 340 m/s.** `t_at` (sapper.rs:1914) gives `d / SOUND_MPS`. Yet the code's own Kinney-Graham fit gives about 446 kPa at 300 m from 10 kt. By Rankine-Hugoniot, the same relation `wind_mps` uses, that front moves at about 740 m/s, and over 1,000 m/s nearer in. Adding it up step by step, the front reaches 300 m at about 0.21 s, against the sim's 0.88 s, and about 620 m at 0.8 s. The film puts the condensation shell about 310 m out at 0.8 s. There is a knock-on effect for the 100 kt air burst. The sim's fireball, 461 m radius growing as (t/1.9)^0.4, reaches the ground 300 m below at 0.65 s, but the shock only arrives at 0.88 s. So the ground is glazed and plants vaporised before the blast hits, and in reality the shock always leads.

4. [major] **The early fireball is about half its real size.** Growth follows (t/T)^0.4 with T = (W/20)^0.4 s (drones.rs:1940; sapper.rs:808). The 100 kt air burst at 0.02 s is drawn 95 m in radius (air002 frame: 127 px at 1.5 m a pixel). Taylor's blast law gives 1.03(E/ρ)^{1/5}t^{2/5} ≈ 175 m, which matches Trinity's measured ≈130 m at 25 ms. Fix: R = min(Taylor radius, Rmax), with twice the energy for a surface burst. A 10 kt surface fireball is then full size by about 50 ms.

5. [minor] **The fireball constants are about 1.2x too big, and the sim's fireball no longer matches the drawn one.** G&D §2.05 gives 5,700 ft across at 1 Mt, so 55 W^0.4 m in radius for an air burst and about 72 W^0.4 m on the ground. The code uses 67 and 88 (sapper.rs:805–806). At lever 0 the drawing multiplies by 0.8, which gives 177 m and happens to match. But the sim still vaporises and glazes out to 221 m, beyond the drawn ball. The 0.8 anchor's stated reason is about high explosive, not nuclear. Fix: set the constants to 55 and 72 and give nuclear a real anchor of 1.0.

6. [minor] **The docs are wrong and out of date.** explosion-rules.md:400 says the cloud thins out "over half a minute or more", and line 404 says "thinned out by about 30 s". In reality the cloud is still rising for minutes and lasts tens of minutes. The code has already moved on to 163 s at 10 kt (cine.rs:178), which is still short.

**What I checked and found right:**
- Thermal peak 0.042 W^0.44 matches G&D.
- 2.79 W/D² cal/cm² is 35% of the yield spread over a sphere.
- Kinney-Graham with half the yield and 1.8x reflection gives 34 kPa at 4.4 km for 1 Mt on the ground, which matches G&D.
- OPEN_CRATER 13 and 6 × W^0.294 matches the Sugar shot (1.2 kt, 27 m across by 6.4 m deep).
- The 10 kt bowl measures about 10–13 m deep and about 70 m wide (gz_cmp crop, before and after).

### Challenge
Replace the hand-set rise (0.12 × radius per second, a time constant and a ceiling) with a buoyant thermal rising through the body's own stratified air. Its buoyancy comes from the heat left after the thermal pulse, B = gQ/(ρc_pT). For 10 kt, Q ≈ 2e13 J gives B ≈ 5.6e8 m⁴/s². With N ≈ 0.01 s⁻¹, the stabilising height is about 3(B/N²)^{1/4} ≈ 4.6 km (G&D: 5.8 km). The settling time is a few times 1/N, so minutes. Height then scales as W^{1/4} on its own, the rise speed comes out right, and energy is budgeted. On a body with genuinely thin air the cloud tops out low for a real reason, not a drawing cap.

### What I'd need to see
- A 10 kt film at about 5 m a pixel, from 0 to 300 s. At 0.6 m a pixel only 87 m of sky shows above ground zero. In the 5 s frame there is no cap at all over ground zero, where the code puts its lower half. Is it drawn?
- `DFT_BLAST_LOG` times for the front at 300 m and 600 m.
- A 1 Mt film with a before frame, to measure its crater.

### Confidence
Medium-high. Findings 1, 3 and 4 rest on the code's own sums plus G&D and Taylor's law. Finding 2 rests on the frames. The finding I'm least sure of is the exact fireball coefficient in finding 5, since I couldn't open G&D's own formula.

Sources: [Glasstone and Dolan 1977 (archive.org text)](https://archive.org/stream/effectsofnuclear1977unit/effectsofnuclear1977unit_djvu.txt), [DTRA copy](https://www.dtra.mil/Portals/125/Documents/NTPR/newDocs/NTREReport/Glasstone%201977%20-%20The%20Effects%20of%20Nuclear%20Weapons.pdf).

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-nuclear\.
