## Accuracy critic: the unit set (12 new units, three tiers)

**Verdict:** rework. Matter or energy comes from nowhere in four units (Fracker, Helios, Siphon, Shepherd). Rock thrown by every rig lands somewhere different when it is off screen. And the rigs' spectacle levers aren't connected to the spectacle lever.

**Grade:** invented device (the Eater's wormhole is science fiction). So I rule on the ground, the chemistry and the energy and mass budgets, and leave the machines themselves to spectacle. For the Eater I keep only conservation and the kind's own consistency.

Units used below: 1 E = 4 MJ (data/economy.toml:328, `per_mj = 0.25`). A cutter breaks rock for 0.1 E/s × 13 s / 3.5 t = 0.37 E/t at hardness 3 (economy.toml:33-38), which is 0.41 kWh/t and agrees with the roster's "about 1 kWh/t". The dev planet at 30 km pulls about (4/3)πGρR ≈ 0.025 m/s².

### Problems shared by several units (ranked as findings)

A. [major] **Thrown rock lands somewhere else off screen.** `rig_throw` passes `Flight { fall: 9.8 }` (src/units/rigs.rs:432). When the launch cell isn't shown, `throw_flight` calls `land_flown` (src/bodies.rs:1412-1416), which for `fall > 0` piles the clump at `ground_below` of the launch point (bodies.rs:321-323). The game sets that area to the screen plus 128 m, and to nothing when zoomed out past 2 m a pixel (game/src/main.rs:869-875). So:
- The Tiller's 15-25 m over-the-shoulder throw lands at its claws when off screen.
- The Fracker's bore spoil starts 1.5 m above the open shaft (rig_fracker.rs:174-175), so `ground_below` finds the shaft floor: off screen the bore refills with its own spoil, and there is no apron round its mouth.

Mass is kept, but the ground ends up different depending on where the camera is. That breaks the 14 Dec ruling ("outcomes must not depend on where the camera is"), and a player who pans back later can see it. Fix: off screen, land each clump where its arc would end (closed form: range = v² sin2θ / g_eff).

B. [major] **Every rig's thrown rock falls at about Earth's pull, and that isn't on the lever.** The extra pull of 9.8 m/s² is added on top of the body's own (bodies.rs:1523-1527).
- On the dev planet a 20 m toss really needs v = sqrt(20 × 0.025) ≈ 0.7 m/s and hangs about 40 s. The game throws at about 14 m/s and the rock is down in about 2 s.
- On `dev-planet-earth-g` the pull is 9.81 + 9.8 = 19.6 m/s², so the body meant for comparing with real footage halves every rig's range: the Tiller's 15-25 m becomes 7.5-12.5 m.

At spectacle 0, use the body's real pull and throw slower for the same range (the rock then hangs). If quick falls are wanted, put the extra pull on the lever.

C. [major] **The rigs' levers aren't wired to the spectacle lever.**
- `spectacle_tiller`, `spectacle_eater` and `maw_spew` are raw multipliers read with `tune.get(..., 1.0)` (rig_tiller.rs:94, rig_eater.rs:137, rig_maw.rs:163), not through src/spectacle.rs:272. The master `spectacle` setting doesn't move them, so lever 0 doesn't mean real for these parts.
- None of the three is in the parts table of docs/spectacle-lever.md.
- `spectacle_fracker` and `dowse_wave` (unit-roster.md:130, 218) aren't read anywhere in src/ or game/src/.

D. [major] **Breaking rock is free for every rig except the Maw.** The roster says it costs "per tonne whoever does it" (unit-roster.md:227-228), but only the Maw is charged (rig_maw.rs:375-386). Tiller, Fracker, Phage, Dowser, Eater and Shepherd spend no energy (they never call spend_energy).
- Tiller: 14 cells/s ≈ 38 t/s, about 14-58 E/s at hardness 3-6.
- Phage: 30 cells/s ≈ 80 t/s, about 30-310 E/s (hardness up to 8: 3.9 E/t).

### Tiller
1. [major] Spoil arcs in about 2 s on a body where it should hang about 40 s (B), and lands at its claws when off screen (A).
2. [major] Crunching is free (D).
3. [minor] Loosened rock doesn't swell. Broken rock takes about 1.3-1.5 times its solid volume, so a 4 m tilled layer should stand roughly 1.2-2 m proud. `rig_loosen` only changes the cell's look. Cheap stand-in that keeps the mass: throw more of it into heaps on the surface.

### Fracker
1. [blocking] **The charge comes from nowhere.** `fissure_lay` sets kt = (reach/42)³ (fissure.rs:762). At reach 40 m that is 0.86 kt (3.6 TJ) per field. Nothing is taken from the stockpile or the energy store: rig_fracker.rs has no stock or energy call, and the "courier rope" bringing new tentacles is only drawn. Book the explosive's mass and energy for each field.
2. [major] **The yield is about 1000 times too big for churning, and the machine stands on its own blast.**
   - Spread over 6 × 40 m, the charge is about 3.6 t per metre of tentacle. By line-charge scaling (crater half-width ≈ 0.36 √w m, calibrated to about 40 m kt^-1/3 for Sedan-type point craters), that throws a trench about 40 m wide at about 10 m depth. The tentacles sit at 9 m (rig_fracker.rs:113), near the depth that throws the most. That is a thrown crater, not "heaves and slumps".
   - Churning without throwing is what quarry blasting does: about 0.3-0.6 kg of explosive per m³, roughly a tonne for the band in the game's 1 m slice.
   - The machine then stands 7 m from the bore mouth (rig_fracker.rs:209), right over the field. Have it walk out past reach + band before it fires.
3. [major] **Rock is "lost as gas" that a chemical charge can't make.** `fissure_open` vents every cell along the tentacles (fissure.rs:1183-1198): at least 240 cells (FISSURE_WIDE clamps the width to 1 m), about 650 t a field. Vaporising silicate takes about 15-18 MJ/kg, so 650 t needs about 2.5 kt even at 100% efficiency, and chemical blasts vaporise next to nothing. Rule 3 (explosion-rules.md:31) allows "vented as gas" only for gas that really forms. Keep those cells as crushed rock or compacted walls. The bore refilling off screen is under A.

### Express couriers
1. [major] **Lifting is undercharged on big bodies.**
   - Normal pays a flat 0.05 E/t (0.2 MJ/t). Lifting to a mother swarm 150 m up at 9.81 m/s² costs g·h = 1.47 MJ/t, about 0.37 E/t: seven times more.
   - THROAT pays 0.15 × max(gh/1000, 1) E/t (rig_express.rs:189). That comes to 0.22 E/t, 60% of the lift, against the roster's "at least the lift's energy" (unit-roster.md:158).
   - Fix: per_t = max(0.05, 0.25·g·h/1000/η) with η ≤ 1, and THROAT ×3 on top of that. On the tutorial asteroid (g ≈ 1e-4) nothing changes.

Booking through `transit` is right.

### Dowser
1. [minor] **Reach grows linearly** (30 m a slam, rig_dowser.rs:170). Stacking N strikes raises signal over noise as √N, while loss grows exponentially with distance, so reach should grow roughly as r0 + k·ln N: each strike reveals a bit more, but less each time.
2. [minor] **Liquids are scored as the slowest ground** (rig_dowser.rs:206). Water carries P-waves well (1.5 km/s, low loss; marine surveys work through it). Molten rock stops S-waves and weakens P-waves. Score water about like hardness 5 and magma low.
3. [minor, defers to design] **Seismic surveys show structure, not composition.** They find layer boundaries, voids and liquids, but the chart reveals which ore is there.

### Tender
1. [minor] **Wear and age are mended with energy alone** (rig_tender.rs:95-113). Replacing worn parts needs material: take a small amount of mass from the stockpile per second of life mended. Its refuelling from the store is booked correctly.

### Siphon
1. [blocking] **Air is created from nothing.** `siphon_credit_air` adds the kilograms to the stock and to `mass` (rig_siphon.rs:318-331) without taking them off anything. That is 2 t/s Normal and 20-50 t/s for LUNG on surges. Give each body a finite air mass (about 4πR²·P/g) and draw it down. The composition shares are right (CO₂ is 0.27 carbon, 0.73 oxygen by mass).
2. [minor] **Suction can't lift water more than about 10 m at Earth's pull** (P/ρg = 1e5 / (1000 × 9.81) = 10.2 m), and the code reaches 60 m below a root 9 m up (rig_siphon.rs:47, 237). Draw a pump at the tip. This doesn't bind on the small bodies.

### Helios flock
1. [blocking] **Sunlight is overstated four times.** `day_k` is the temperature with the Sun straight overhead (spec.rs:686), but the code compares it with 279 K, the average temperature of a fast-spinning body at 1 AU (rig_helios.rs:64-65). Straight overhead at 1 AU is 394 K ((1361/σ)^¼), so the error is (394/279)⁴ = 4.0×.
   - Dev planet (day_k 300): the code gives 1820 W/m²; σT⁴ ≈ 459 W/m².
   - The roster's "180 K is about 2.4 AU and 240 W/m²" is really about 4.8 AU and 60 W/m².
   - Use flux = σT_day⁴/(1−albedo).
2. [blocking] **A kite makes about 150 times what it can catch.** `helios_kite_e` = 0.4 E/s at 1 AU is 1.6 MW per kite. The kites are drawn about 5 m across (15-20 px at 0.3 m/px, out/units/helios-normal.png): about 25 m² catches 34 kW at most, about 10 kW at 30% conversion. Either the kites are sails about 60 m across (3,900 m² at 30%), or the yield is about 0.003 E/s per kite.
3. [blocking] **BURNING GLASS and the Elite make energy from nowhere.**
   - BURNING GLASS adds the Accumulator's whole output whatever the light (rig_helios.rs:179). Its `sun > 0.05` test checks only the star's height, not the flux, so it works the same at 86 AU. A mirror can add at most the light it catches.
   - The Elite makes 35% of daylight output in shadow (rig_helios.rs:72). Its cell has to be charged from daytime surplus.

### Maw
Its breaking cost is sound: the cutters' rate, about 0.4-2.7 kWh/t.
1. [minor] **Lifting spoil up the conveyor costs nothing, and loose ground is free.** On Earth-size worlds, its own target: 60 cells/s × 2.7 t × 9.81 × 56 m ≈ 89 MW ≈ 22 E/s. It also re-handles the spoil it drops back onto the strip, since the boom tip is 200 m behind the blade.
2. [minor] **The bench faces and the 18 m end wall are cut vertical.** In loose or powdery layers they should relax to 30-40°. The films don't show whether they slump.

### Necromancer
No findings. I checked mass (a scrap cell's 100 kg is one cutter, and the ledger's aloft and deposited are both debited, rig_necromancer.rs:137-140) and energy (0.6 × 50 E per raise, taken from the store).

### Phage
1. [major] Its 80 t/s of cutting is free (D).
2. [minor] **The pit's walls are vertical at the rim** in soil and sediment (out/critic/unit-set/phage-normal.png, frames 188 and 439). Loose layers stand at 30-40°. It isn't shown whether they slump after it walks on.

### Shepherd
1. [major] **The ball comes up through solid rock.** Its top touches the surface, so the rock beside its upper half is never cut. Only half the ring cells within 57° of the top are loosened (rig_shepherd.rs:100-107). In 2D that is about 2 × (49 − 38.5) ≈ 21 cells (about 57 t) the ball passes through: compare frames 125 and 156 (out/critic-tmp/accuracy-unitset/shep.png). This breaks the 14 Dec ruling ("nothing flies through solid ground"). Cut straight-sided kerfs from the equator up to the surface and take the wedges too.
2. [major] **The kerf's melting energy isn't paid.** Melting a 1 m ring takes about 47 cells × 2.7 t × 1.6 MJ/kg ≈ 2×10¹¹ J ≈ 51,000 E in 8 s (25 GW). A real laser kerf is millimetres to centimetres wide: at 1 cm it costs about 500 E. Do as the ion cannon does: pay for a thin skin (SKIN_PAID_M, 5 mm) and draw it thicker on the lever.
3. [minor] **The tow is free.** Escaping the body costs g·R per kg: about 75 E for the 415 t ball on the dev planet, but about 6×10⁶ E on an Earth-size world.

### Eater of Worlds
1. [major, the kind's own consistency] **The wormhole raises matter about 150 m for free** (in at 80 m deep, out 70 m up). At Earth's pull and about 260 t/s that is roughly 96 E/s. Express pays g·h for the same climb, so the Eater should too.
2. [minor] **The mound's feeding flank is too steep.** On out/units/eater-exit.png, about 50°: from (375,330) to (460,230) px at 0.45 m/px, 38 m across and 45 m up. Loose rock rests at 30-40°. The other flank is 39°. Medium confidence, since the waterfall lands on that side.

### Challenge
Charge the costs in one place on the platform. Each rig's step would report what it did: kg broken by hardness, kg lifted and how high, kg of explosive used, light caught. One function in rigs.rs would then charge energy and mass at fixed physical rates. Today each file sets its own price, and that is why the Maw pays and the Phage doesn't, Express pays for its lift and the Eater doesn't, and the Fracker and Helios make things from nothing. With one ledger, a new unit can't skip the books, and changing a rate rebalances every rig at once.

### What I'd need to see
- The Fracker filmed with the view panned away for its whole bore (state 3) and back again: is the bore open, and is there spoil round its mouth?
- The Shepherd's lift at 0.05 m/px, slowed 4x.
- The Tiller on dev-planet-earth-g, to measure its throw (I expect 7-12 m).
- A DFT_RIGDBG log of the Helios on the dev planet (its E/s against the swarm's delta).
- The Maw's strip end and the Phage's pit 60 s after each leaves.

### Confidence
High on A-D, the Helios flux and yield, the Siphon's air, the Express formula, the Fracker's missing charge and the Shepherd's geometry: all read from code, with the sums shown. Medium on the Fracker's line-charge scaling (order of magnitude), on 1 E = 4 MJ holding outside burning, and on the mound's slope.
