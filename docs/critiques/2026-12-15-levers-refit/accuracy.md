## Accuracy critic: machine levers, the hauler's unit sheet, refits in place

**Verdict:** pass with changes. The catalogue is a sound skeleton. But agility has nothing in the simulation to act on, the refit makes and grows machines from no matter, and a tier-4 hauler no longer fits between its neighbours.

**Grade:** invented device (docs/destructive-toybox.md:44). Spectacle leads on the device (what it is, how it flies, how it looks). I lead on conservation, which holds at every grade, on the kind agreeing with itself, and on shortcuts a player can see through (common.md). Device physics is marked as deferred.

### Findings
1. [major] **Agility cuts a share of the trip that doesn't exist.** The trip time is `way/v` with no acceleration in it (src/units/hauler.rs:165-176). The drawing eases with smoothstep across the whole flight (hauler.rs:73-81), so every second of a trip is spent speeding up or slowing down. Smoothstep reaches 1.5 v at its peak, with a peak acceleration of 6d/T². For the flat 340 m trip that is 28 m/s² today. At speed tier 4 it is 168 m/s², or 17 g. `trip_cap` (hauler.rs:175) is worse: a 10 km way takes 12.75 s, an average of 784 m/s and 38 g. No finite acceleration fits that, so agility can't mean anything against it. **Fix:** t = d/v + v/a when d ≥ v²/a, else 2√(d/a). Agility multiplies a, and the drawn path uses the same trapezoid. With a fixed at 28 m/s², the times for 340 m are:
   - speed tiers 0 to 4, agility 0: 9.9, 8.6, 7.7, 7.1, 6.9 s
   - speed tier 4, agility 3: 5.1 s

   Speed tier 4 alone gives 1.43x, not 2.44x. Choose between `trip_cap` and agility.
2. [major] **The refit adds matter from nowhere.** Proposal §3 never says what a refit is made of. A tier-4 hold is 169 cells instead of 34, and the hauler goes from 13-19 m wide to 23-26 m (machines.rs:1235-1245), yet `mass_cost` stays 2,000 kg. The added parts should come from stock, the way `pay_hauler` builds a hauler (hauler.rs:181-206), and the couriers carry them down (20 t each, storage.rs:52, so 8 is plenty). The parts taken off go back up. If a hauler dies during a refit, by lava (hauler.rs:299) or a sapper, the refit's parts and any couriers caught spill out with its cargo.
3. [major] **Flight energy is free, and the levers multiply it up to 30x.** `upkeep()` has no hauler term (src/swarm.rs:4490-4500), and `hauler_work` charges nothing for a trip. Peak kinetic energy of a full hauler on today's profile is ½·5e6·60² = 9 GJ, and the same again is spent braking. At cargo 4 and speed 4 it is 2.7e11 J, 65 t of TNT. On dev-planet-earth-g, lifting 5,000 t by 340 m takes 1.7e10 J. Charge each trip in proportion to load × (g·h + v²), or say on the record that propulsion is exempt.
4. [major] **Tier-4 haulers overlap at their docks.** Drop-off points sit 24 m apart middle to middle (`dock_gap_m`, data/economy.toml:83). A tier-4 hull is 23-26 m wide before its flank vanes, which grow with every agility tier. Solid machines would pass through each other. Derive the gap from the widest design in use.
5. [major] **Eight couriers can't hide the model changing.** A courier is about 1.6 m across (storage.rs:936-955), so eight cover about 20 m². A base hauler's face is about 150 m² (13% covered), and a tier-4 one about 400 m² (5%). The swap will be seen at any zoom where a hauler is more than a few pixels. Either use about 60 couriers for a base hauler and about 160 for a tier-4 one, or build the new parts on block by block as each courier lands. That also shows the matter arriving.
6. [minor] **The queue can be outlived.** Each refit holds a slot for about 12 s of courier descent at 28 m/s plus 20 s of work. Four slots then give about 450 refits an hour, against a hauler life of 3,600 s (economy.toml:74). A fleet over about 450 haulers never finishes a tier. Say three things: that new haulers are built at the current tiers, that haulers near the end of their life are skipped, and whether a hauler that fills mid-refit waits or leaves (`load_min_s` = 5).
7. [minor] **Wrong claims in the data, and two documents that disagree.**
   - data/levers.toml:63-64 marks agility `status = "live"` with `sim = "new"`.
   - Hauler cargo and speed are marked live (read per unit). Cargo is read swarm-wide (hauler.rs:88). The "cargo pods" upgrade it multiplies isn't in economy.toml, so only `perk_cargo` acts on it. Hauler speed is never upgraded, because `up("flight speed")` reaches only cutters (src/units/cutter.rs:149).
   - The drawn hold uses the base capacity (game/src/sim.rs:1148), so with a perk the one-cell-per-150-t rule is already broken.
   - unit-pipeline.md:135-137 keeps tiers as drawing-only state, while proposal §3 puts them in the simulation per unit. The proposal is the consistent one, because the hold drawn must match the load (taste file, 14 Dec), so update the pipeline doc.
8. [minor] [defers to spectacle] **The parts show the wrong things.** Bigger or more vents means more thrust, which is acceleration (agility). Top speed in vacuum is set by exhaust velocity and propellant, so it belongs to flame length or colour. Vanes steer nothing on an airless body such as Rubble; side thrusters would. A full tier-4 hold is 5x the mass, so the same vents give a fifth of the acceleration.

### Challenge
Give each hauler one equation of motion: a = thrust / (dry mass + load), a top speed v from the speed lever, and t = d/v + v/a. All three levers then become one coupled system with real diminishing returns:
- speed pays only up to √(a·d);
- agility is needed before speed pays further;
- a bigger hold climbs slower when full and comes back faster when empty.

That is an upgrade tree physics gives you for free. It is one closed form, so it costs nothing to run, and the drawn trapezoid matches the simulation's time at every frame.

### What I'd need to see
- The fleet sizes in a late game, to settle finding 6.
- A workbench view of a tier-4 hauler next to its neighbour 24 m away.
- A slow-motion tape of a refit at 0.4 and 1.5 m a pixel.

### Confidence
High on the sums and the code citations. Medium on the courier coverage, since I measured from the sprite code, not a film. One note: the dev planet is 5 km in radius (data/bodies/dev-planet.toml:20), not 30 km.
