# Response: the energy economy's bones (15 Dec)

Two critics reviewed the design: game flow and accuracy. Both pointed the same way: debt couldn't happen, income came in lumps, and builds should draw their cost over their build time as in Total Annihilation. All three are built.

## Accuracy

1. **Stall didn't balance supply and demand** — accepted, by the challenge.
   - Builds draw their energy over their build time. Each factory bay asks for its job's rate, E/s, and works only the share of the time the reserve pays for (`Grid::draw`). Hauler bays draw first.
   - The fabricator draws `fab_e_per_kg` for each kg as it works. Upkeep draws by the second.
   - `stall` is now paid ÷ asked, over these per-second consumers only. Lump purchases are left out.
   - Builders always leave a second of upkeep plus 1 E in the reserve, so they can't push it to 0 and start a brownout.
   - Not done: a brownout still halts flown and far cutters while they go on paying upkeep, and the packet still doesn't age. That predates this change, and the game's slot cutters ignore brownouts. On record.
2. **Heat sink paid by the tonne** — accepted. Energy now follows the heat taken out: `power_per_tonne` × tonnes × (T − 300 + latent heat) ÷ 1,000 (`freeze_heat_kk`). Magma at its freezing point pays about 3 E/t; a cool light melt pays far less. The efficiency (2.0) is the device's, so it's for spectacle to set.
3. **Mass back from the mother swarm processed twice** — accepted. It earns no energy now.
4. **A fixed cap with the 5× upkeep floor** — accepted. The floor is now min(5 × upkeep, half the cap) (`energy_floor`). Builds in bays no longer need their price up front at all.
5. **The cutters' cargo burn missing from the grid** — accepted. It's booked both ways: made from "cutters' cargo", spent as upkeep. The reserve doesn't move.
6. **The sapper-then-freeze loop** — deferred. A test for it ("a charge costs more than freezing its melt returns") comes with the sapper's energy pass.
- **Hash nit** — accepted. Debt and digestion are mixed in separately.
- **What it asked to see** — partly done. Test `the_energy_grid_keeps_its_books` checks every minute for 10 minutes that the reserve = start + made − spent − wasted, that it never passes its cap, and that the stall stays between 0 and 1. Test `energy_debt_slows_the_factory` forces debt and checks the stall falls. Not done: a long run without a camera, a flown brownout recovering, and heat-sink E/s by material on the lava world.

## Game flow (its ideas went to docs/design/upgrade-ideas.md)

1. **Debt can't happen** [major] — accepted: rate draws, as in accuracy 1. With them, the factory runs into debt on its own in the first minute, before the first deliveries are digested.
2. **Income in lumps** [major] — accepted. Delivered mass goes into a digestion pool and comes in over about `digest_s` (120 s) as processing. Waste over the cap now comes only from the swarm making more than it uses.
3. **One stall for every use** — deferred. Hauler bays draw first; a full priority order (triage) comes with the meta tree.
4. **Energy reduction has nothing to reduce** — deferred: a running draw per unit in the data, when units get running costs.
5. **Producers are totals** — deferred: a record per producer comes with damage to production.
6. **Smoothing the HUD's delta** — accepted. The Energy window's title shows the delta averaged over about 30 s.

## Numbers to tune (starting values)

Test `the_energy_grid_keeps_its_books`, cutters flown one by one:

| Time | Reserve | Delta |
|---|---|---|
| 60 s | about 3 E | stall 0, the factory starved |
| 120 s | 3,000 | +270 E/s |
| 240 s | 9,145 | +448 E/s |
| 300 s on | full (50,000) | wasting thousands of E/s |

So early on energy limits building, and later it's plentiful.

Also: out-of-sight cutters now dig 84% as much as cutters flown one by one (the test needs 80-135%). Before the change it was 90%: the two models meet the factory's energy limit a little differently.
