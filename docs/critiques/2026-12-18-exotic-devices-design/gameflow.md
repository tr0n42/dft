## Game-flow critic: the Accumulator's exotic devices (fusion, antimatter, black hole)

**Leverage:** rich. Benjamin's own framing ("the swarm didn't take the time to master these exotic technologies") makes **mastery** a progression axis that runs through all three devices and through every later unit that reuses their themes.

**Theme:** The black hole proposals are all consumption: the groove, drinking smoke, growing as it eats. Antimatter's showers, chain zaps and scares are destruction only, and some of it lands on our own cutters: zapped mass is a dead counter (src/swarm.rs:848). Fusion flares are the same until they feed something. The fix is the same for all three: whatever a device harms, the swarm eats. Silence: a hole that bends light round itself is the monster in the dark made literal.

### Levers found
1. **Containment** (in-run; Accumulator > each device; one type, many tiers, per 15 Dec). Fusion: warden drones 3/5/7/9, from today's fixed `n_arch = 5` (game/src/acc_devices.rs:1056). Antimatter: the field's facets drawn at `zap_m`, so zap discipline shows as the field pulling in. Black hole: talons 4/6/8. Each tier first **lowers** harm, then **aims** it: tier 1 fewer cutter deaths, tier 3 flares land on bare rock (loose ground for cutters), tier 5 they land on signals and defenders. One ladder takes destruction to consumption to silence.
2. **Flare pressure** (fusion; in-run). Flare odds scale with burn rate over containment. Fusion has no hazard fields today (data/economy.toml:300-303). You see the star swell and flare more when it is overfed.
3. **Accretion** (black hole; in-run). Held mass drives `pull_m` and `ground_m` (data/economy.toml:324-326) as mass^⅓. Disk, lens ring and reach all grow through the run. Tiers count eaten mass ×1/×2/×4 toward growth. This is a snowball you can watch.
4. **Bite** (black hole; in-run, after Event horizon reach). Today it eats only loose cells (src/units/accumulator.rs:494). Ladder: loose, then soft solid (soil, regolith), then rock, then groove width 4/8/16 m. The proposed groove becomes a real sim lever, not a drawing.
5. **Showers into scree** (antimatter; in-run). The number of streaks is the number of glassed cells per strike that shatter to loose ground on the next stamp. More strike yield per tier means more for the cutters.
6. **Air leak** (antimatter; tied to the planet). Air sparkles cost charge on worlds with air. "Vacuum seal" tiers cut the leak, so runs differ by body.
7. **Eclipse period** (antimatter). The binary orbits faster as burn rate rises, so the Throat tiers show on the heart.

### Wouldn't it be cool if...
- **In-run:** Containment and Throat sit in the same branch, so a priority pick on the Accumulator buys either power or safety, never both at once.
- **Meta:** *Recapture.* A hole Accumulator in a herd drinks the furnace's real exhaust (`acc_exhaust_kg`, src/swarm.rs:842-844, "leaves to space") at 10/25/50%. Smoke drinking then pays.
- **Meta:** *Lens survey.* At launch the hole's lens shows the next body's make-up and Heart class, so "choose the next destination" (docs/design/game-design-plan.md:46) becomes an informed choice.
- **Meta:** *Wardens.* Cutters near the end of their life retire as containment drones. Fewer miners, safer reactor.
- **Lottery:** +20% Accretion. *Solar wind* (new behaviour): fusion flares strip the air above into its hopper (H, He, N), so it eats the sky. *Heirloom singularity* (game changer): the hole carries its mass from run to run and lands bigger each time, until it can eat an asteroid. *Unmastered* (game changer): every cutter a device kills is rebuilt from its own mass, so harm costs nothing and destruction becomes replication.

### Hooks missing now
1. [major] **Device effects are an either/or bound to the Accumulator.** `zap` if `zap_m > 0`, else pull (src/units/accumulator.rs:461-462), read from the heart's position (:419). Fusion flares need a third kind. Containment's aiming needs a target filter. Benjamin's "we will be using these themes again" needs the effects on other units. Keep instead: a list of hazard rows per emitter (kind, reach, cadence, yield, charge cost, targets: cutters, loose ground, rubble, signals), and any unit can be an emitter. This extends the ledger's "Hybrid hearts" (docs/design/upgrade-ideas.md:62).
2. [minor] **Scares and fusion escapes run off the clock.** They are drawn from `drum_event` (game/src/acc_devices.rs:1054), and the proposal gives scares "no sim effect" (proposal.md:22). Drawn-only, their rate can never be a mastery lever. Make them sim events with a rate in the device row, even at zero effect, next to `AccEventKind` (src/units/accumulator.rs:126-137).
3. [minor] **Eaten mass is swarm-wide** (`acc_eaten_kg`, src/swarm.rs:847). "Grows as it eats" and Heirloom need held mass on each Accumulator, saved, and read by the sim, not only by the drawing.
4. [minor] **The groove beyond loose cells** has no sim parameter (src/units/accumulator.rs:494). Add a `bite` row so the drawn groove never shows more than the sim eats.
5. [minor] **Smoke is GPU-only.** Tie the sink to `acc_exhaust_kg` so drinking can pay later.
6. [minor] **Chain zaps** need a `zap_chain` count and a target filter (hook 1). Otherwise they only multiply our own losses (`acc_zapped_kg`, a dead counter).

### Combos and trade-offs
- **Throat × Containment:** more burn means more flares. This is the core trade-off for a priority pick.
- **Cutter pick × hazards:** more cutters crowd the heart, so more get zapped or swallowed. Containment's aiming stops the Cutter branch from starving itself.
- **Antimatter strikes × Bite** (hybrid hearts): strikes make the loose ground the hole eats. Add Gait and the three multiply.
- **Accretion × Event horizon reach** compound and could eat the cutter fleet. Keep the `eat_gap_s` cap (src/units/accumulator.rs:464) as the brake.
- **The held hole's mass and the Singularity seed's "seed mass"** (docs/destructive-toybox.md:89) should be one number: the hole you grow is the seed you drop.

### Confidence
Medium. It rests on reading the device sim (src/units/accumulator.rs:400-568), its data (data/economy.toml:290-329), the draw module's header and fusion code, and the ledger. I watched no films, and none of the numbers above has been tested for balance.
