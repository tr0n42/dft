## Accuracy critic: the spotter drone (build 4)

**Verdict:** pass with changes. The hover sits above the ejecta and the shock timing is right. But the kinetic mark runs out to about twice the radius of the crater the sim digs, and by the end of the ion beam the drone sits inside the plume.

**Grade:** not in the table; a made-up drone, so I treat it like an invented device. Science leads on what the drone says about the blow: the mark's radius, the shock, where the ejecta and plume reach, and the order of events. Spectacle leads on how the drone itself flies. Art leads on how it is drawn (the rings, the visible laser).

What I checked and found sound:
- **Hover above the ejecta.** A ballistic arc falls below its launch line. Spray launched at up to 70° can't reach a hover at 72°, and a 45–55° impact curtain can't reach 60–65°.
- **Kinetic shock arrival.** For 1 kt at a 379 m slant, Kinney–Graham gives 0.50–0.58 s. The code gives 0.54 s (`slant/700`).
- **The shove.** Its first speed (3 m × e/0.15 ≈ 54 m/s) is below the 100–150 m/s wind behind the shock.
- **The laser** stops in thick smoke.
- **Order of events.** The rod first shows at 0.0 s, after the lasing starts.

### Findings
1. [major] **The kinetic mark is about twice the radius of the crater the sim digs.**
   - The mark is `77·kt^0.29` (game/src/kinetic.rs:40), which is the gravity-regime crater only.
   - The sim takes the smaller of the gravity and strength craters (src/units/kinetic.rs:354-370). For the default 1 kt tungsten rod at 10 km/s and 45°, my sums with its own constants give: soil, 59 m transient (rim about 37 m out); granite, 27 m (rim about 17 m out).
   - Film: the rings reach about 76 m left of the spot (green-pixel extent, kinetic-frames −0.5 to 0.0 s, 1 m a pixel). The disturbed ground at +3.0 s spans x≈582–650, about 68 m across, so a radius of about 34 m.
   - Even within the gravity regime, the exponent is wrong. At a fixed speed Collins gives D ∝ E^0.26, not E^0.29, which puts 1 Mt about 23% too wide. The formula also ignores speed, angle (sin^1/3), g and the ground's strength.
   - Fix: have the sim pass `1.25 × transient.dt / 2` in `Incoming` and draw the mark from that.
2. [major] **The ion drone ends up inside the plume.**
   - close-linger 20.0–24.6 s: smoke covers the drone, and sky shows only on its far side.
   - The code claims it sits "outside the cap of the rising plume (about 14 degrees off the beam)" (game/src/ion.rs:218-221). The drone is 18° off the axis (166 m out, 512 m up), so the game's plume at that height is at least 18° wide on each side.
   - A real turbulent plume stem spreads at about 0.1–0.16·z (Morton, Taylor and Turner 1956), a half-angle of about 6–12°. At 512 m that is 50–80 m, well short of 166 m.
   - Since 70° is the floor, the drone fits only if the plume is narrower than 20°, so the plume is what needs fixing. Or measure the plume's density at the hover and step sideways.
3. [major, not filmed] **Air effects on airless bodies.**
   - The braking puff (units.rs, "the air it pushed puffs out") and the air-shock jolt (units.rs:1828-1848) don't check for air. `SpotTarget` carries no air flag, though `Incoming.air` exists.
   - In vacuum there is no air shock. If anything, the impact vapour would knock the drone at about 0.1 s, not 0.5 s.
4. [minor] **The new back-off climbs along the same ray** (units.rs:1852-1858, added after these films). Moving +120 m up and +60 m aside over 20 s keeps the drone about 20° off the axis, so it stays inside a cone-shaped plume. Only moving sideways gets it out.
5. [minor] **The rod's own sonic boom is missing.**
   - The default rod is 0.82 m wide, 84 t, at 10 km/s. Its drag leaves about 3×10⁷ J/m in the air. That works like a line charge whose blast scale is √(E/p₀) ≈ 17 m.
   - At the drone's 131 m from the path, that gives roughly 10–30 kPa at about +0.3 s, a crack before the impact blast at about +0.5 s.
   - Real footage of fast impacts and rockets shows that double report. Medium confidence.
6. [minor] **The lead time is out of step.** The brief says KINETIC_LEAD_S is 4 s; the code has 5.0 (game/src/blast.rs:45). Both `targets` functions hard-code `t_from = t_hit − 5.0` instead of reading the constant, so changing the lead would break the arrival.
7. [minor, defers to spectacle] **The dive is supersonic with no shock.** It comes on screen at about 490 m/s (Mach 1.4) and brakes at up to about 90 g, from the `(1−t/1.1)³` drop. A real machine doing that would leave a shock cone and a boom.
8. Outside scope, one line: the sim's strength crater uses m/ρ_projectile. Holsapple (1993) defines π_V = ρ_target·V/m. With tungsten into soil that understates the volume about 15× and the diameter about 2.5×.

### Challenge
Take the drone's numbers from the sim, not from separate rules of thumb. The sim already computes the transient crater, how fast and steep the ejecta go, whether there is air, and the plume. If it handed the spotter one envelope (rim radius, steepest ejecta angle, plume width at a given height, shock arrival or none), the mark and the hover would follow the blow on every body, yield, speed and angle. Findings 1–3 all come from the drone using its own rules of thumb while the blast follows another.

### What I'd need to see
- A wide film (1–2 m a pixel) of the ion beam from 0 to 27 s, to tell a plume that is too wide from a drone that is too close.
- The kinetic film run until the crater has finished growing, plus the sim's "kinetic transient crater … m across" log line.
- The same strike on an airless body.

### Confidence
Findings 1 and 2: high. They rest on the code, measurements from the frames and standard scaling laws. Finding 5: medium. The ion shock speed per pulse: low, since I couldn't tell how much of the beam's energy goes into the air.
