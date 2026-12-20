## Accuracy critic: the energy colony (first build)

**Verdict:** pass with changes. The main sacs track the store correctly, but the relay sacs show power the store doesn't hold, and the umbilicals arch away from the planet with nothing holding them up.

**Grade:** invented device, and picture only (taste, 20 Dec: "power is a delta and a store"). So I lead only on two things: what the picture says about the store (the outcome must match, per common.md on shortcuts), and how the body's own gravity acts on things that hang. The device's anatomy, its timing and its look are spectacle's and art's call. Two findings below are marked where they defer.

### Findings

1. **[major] Relay sacs show stored power that isn't in the store.**
   - Your rule (colony.rs:17-18): "Capacity is how many there are; fill is how swollen they are." The main cluster follows it: `held = reserve / (cap/n)` (586-587), oldest sac filling first (531). fill03 and fill1 show exactly that.
   - But each Accumulator's relay is filled from its burn, not from the store (638-639): `f = (0.25+0.75·burn).min(fill_all.max(burn))`, with 2 sacs when burn > 0.5. Take the 600 s frames (37 of 50,000 E, so fill 0.0007) with the Furnace burning hard: the relay draws two full sacs while the mother's two hang empty.
   - The extra relays (660) each draw one more sac at `fill_all`, which counts the store a second time. None of these sacs is in `n`.
   - Sum for the 30 km dev planet, swarm over half of it: an arc of about 95 km at `RELAY_GAP_M` 4 km gives about 20 relays of 44 m sacs. Drawn area ∝ len², so 20 × 44² ≈ 38,700 against the mother's 2 × 92² ≈ 16,900. More than two thirds of the swelling on screen would be phantom.
   - That breaks "anemic when empty" wherever a relay is in view.
   - Fix: a relay shows its rate by its pulses, glow and centre core. Its sacs should be some of the store's `n`, hung away from the mother (or none), so the drawn volume always adds up to the store.

2. **[major] The umbilicals arch away from the planet with no support.**
   - When the chord dips into the band, the code gives negative slack (685-690): `slack = -(need/span)`. That bends the filament up to `need` metres away from the planet.
   - A flexible strand under gravity is in tension and can only sag toward the body. Holding a static upward bow takes a member in compression, which is the rigid segment Benjamin threw out (brief:21-23).
   - It also contradicts the creature's own rule that filaments sag "toward the planet" (colony.rs:23, and the test at 722).
   - The comment cites my design review, but that review said the opposite: "Its tension pulls it toward the planet, not away … say what holds them up" (docs/critiques/2026-12-20-energy-creature/accuracy.md:11).
   - Fix: keep the sag and raise the pair's hubs until the sagging chord clears. Midspan clearance = hub height − L²/8r − sag. On the 30 km body at L = 4 km, L²/8r ≈ 64 m. Where that can't be met, bud a relay at midspan.
   - Not shown whether this ever triggers in the evidence.

3. **[major] Pulse direction comes from angle order, not from source.**
   - Beads run toward the lower-angle centre when `made >= spent`, and the other way otherwise (595, 695-696). So on one side of the mother, power runs from the mother into an Accumulator during inflow.
   - Also, whenever the net rate is negative (−27 E/s in every 600 s frame), the Accumulator's own umbilical reverses. Yet a burning Accumulator only ever supplies.
   - The beads alias at 0.5 s steps (they are at x ≈ 1090, 950, 920, 1070 px in frames 1-4), so I couldn't measure the direction from film. This finding is from the code.
   - Fix: on a relay's umbilical, flow runs relay to mother whenever it burns. Show the sign of the delta at the mother cluster (sacs filling or draining, the nests' pores).

4. **[minor] The sacs sit well off plumb, and they sway the same on every body.**
   - Measured in 600s frame 1: the band is tilted about 17° (230,10 to 1280,330 px). Sac A points at −11° and sac B at +49° from screen vertical, so they hang 28° and 32° off the body's plumb.
   - A weight on a flexible filament holding that lean needs a side push of tan θ, about 0.53 to 0.65 of its weight. The code allows up to 1.3 rad (489), which needs 3.6× its weight.
   - Sway is 0.05 rad with a 20 s period (533), the same on every body. A free 60 m pendulum on Rubble (g ≈ 4/3·πGρR ≈ 5.6×10⁻⁴ m/s², taking ρ = 2,000 kg/m³ and R = 1 km) swings in about 34 min; on dev-planet-earth-g, about 15.5 s.
   - Invisible on Rubble, wrong-looking at 1 g. [defers to spectacle]: thrusters could hold the lean, but then say so in the picture.

5. **[minor] The sacs' light makes a visible halo in vacuum.**
   - fill1 crop: a dithered disc about 170 px (about 100 m) around the sacs hides stars, so the light both shows in empty space and dims the sky behind it.
   - With no air there is nothing to scatter light. It should land only on drones and filaments (`fx::emit`, colony.rs:553). [defers to art]

6. **[minor] A budding sac holds power before it is drawn.** A new sac counts in `n` at once, but it isn't drawn while grow < 0.5 (6 s, 541) and its filament is still extending. For those seconds part of the store sits in an invisible sac.

What I checked and found sound: the main sacs' fill order and gauge (fill03 at 0.3 shows one sac at 0.6 and one slack, which is right). The ring closes only when `whole`. Nothing is gated on reactors running (taste, 20 Dec).

### Challenge
Give the colony one budget rule: the sum of all drawn sac fills = reserve / seg_e. Treat relays as places where the mother's own sacs hang, not as extra tanks. Show Accumulator output only as flow: pulses, the centre's core and the nests. Then the creature can be read as a fuel gauge from any zoom and any place, and findings 1, 3 and 6 go away together. Pair it with sag-only umbilicals whose hubs are raised to clear the band (finding 2), and the whole thing stays one consistent hanging, gravity-loaded machine.

### What I'd need to see
- 600 s at fill 0 with the Accumulator relay in frame and the Furnace burning (finding 1).
- The tape at 1/20 s steps along one umbilical, at both positive and negative net rates (finding 3).
- A closed ring on dev-planet-earth-g at about 6 m a pixel, with a debug print of every pair's `need` (finding 2).

### Confidence
Medium-high. Findings 1-3 and 6 rest on code paths I traced line by line plus my sums. The off-plumb angles and the halo were measured from single frames. Whether the arch ever fires was not shown.
