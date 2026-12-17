## Game-flow critic: fluid fire (design proposal)

**Leverage:** some. It is mostly a drawing system, and as drawn its fuel and burn live only in the game's GPU fluid, so no upgrade can read them. What it offers is a way to show upgrades. The sandbox's burning (src/sandbox.rs:1265-1319) is where the real levers are, and the proposal barely touches it.

**Theme:** this proposal is destruction and nothing else. When something burns in the sim it is "booked as vented" (data/burning.toml:9; src/world.rs:1739-1742 moves it from aloft to vented). The swarm loses that mass: a forest that burns is food it doesn't get to eat. Fire is on theme only if it ends up as consumption (ash, heat or energy taken in) or as silence (fires that are put out, smoke that stays hidden). The proposal's own chemistry already contains one silence lever: "a rich flame smokes, a lean one does not" (docs/design/fluid-fire.md:54). A clean flame is a quiet flame.

### Levers found
1. **Furnace cleanliness** (in-run; Accumulator > furnace). The fuel-to-oxygen mix in the furnace's `flame` source. At the start the flame burns rich: low orange tongues and a black chimney. Each tier makes it leaner, so there is less soot, a whiter-yellow flame, then a clean flame with almost no smoke. This is the efficiency ladder Benjamin described on 15 Dec ("churning and burning ... more efficient as we go"), and it would be visible through real chemistry, not a paint swap. Tiers: soot ×1, ×0.5, ×0.2, ×0.05. It builds on `burn_kg_per_s` (data/economy.toml:272).
2. **Thruster plume** (in-run; Hauler > Thrusters). Once plumes are `flame` sources (fluid-fire.md:100-101), each Thrusters tier raises `fuel_rate` and `vel`, so the plume gets longer and hotter and goes from yellow to white. Together with the logged "speed costs power" idea, the player can see the power draw.
3. **Cutting sparks** (in-run; Cutter > cut_speed). The number and heat of the hot chips that flash (stage 5). A higher tier throws a thicker spray of sparks, so a stronger cutter can be told apart from across the field.
4. **Blast afterburn** (in-run or meta; Sapper > yield). The fuel in the `fireball` helper (fluid-fire.md:76). A "thermobaric" charge carries more fuel and less oxidiser, so the fireball is bigger and lasts longer for the same kt. In the sim this could mean wider ignition of things that burn.
5. **Glow palette** (lottery or meta). The carried palette share (fluid-fire.md:65-67) gives an exotic fire colour for free. PLASMA furnace fire is a sign that a device tier has been fitted.
6. **Heat signature** (meta and lottery; the silence lever). `stats.burning` (src/sandbox.rs:104, 1285) is a deterministic count, kept in the sim, of the cells burning now. It is the game's first natural measure of how loud the swarm is.

### Wouldn't it be cool if...
- **In-run:** **Ash Rakes** (Forester > logistics). A share of the mass of each burned cell falls as ash, which foresters and cutters collect. Tiers: 0%, 20%, 40%, 60% of burnt mass recovered. The ash shows on screen as grey ground left behind where the forest stood. Burning a forest then becomes a fast, lossy harvest that competes with careful clawing.
- **Meta:** **The Firebreather**, a unit (or a heatsink mode) that drinks fire. It walks to the burning patches (`HeatGrid.fires`, game/src/sim.rs:578), pulls their heat into its radiators as energy, and the flames go dark around it. This adds a producer to the energy economy in the world (Benjamin's 15 Dec ruling) and makes fire both food and silence. A second meta node, **Controlled burn**, lets sappers set fires on purpose: a priority choice between burning fast and losing mass, or grazing slowly and keeping it.
- **Lottery:**
  - Small: +15% heat of combustion for the furnace.
  - New behaviour: **Smoke as cover**. Soot over the swarm hides it from civilisations (with escalation from M8). This needs a soot reading in the sim, not on the GPU.
  - Game changer: **Starve the sky**. The swarm's fires use up the planet's oxygen (`planet.spec.oxygen`, today a constant read at src/sandbox.rs:1270). As a world burns, its air thins: fires die out, civilisations suffocate, the world goes quiet. That is the dark forest done with chemistry.
  - Second game changer: **Cold flame**. Every swarm fire burns without light: the dark palette, no lights in the world (stage 1's readback), no heat signature. The monster that can't be seen.

### Hooks missing now
1. [major] **What actually happens stays in the sim.** The open choice at fluid-fire.md:115 should be settled now. The GPU fluid is game-side, reads back every six frames, and is not on the replay path (CLAUDE.md: anything machine-dependent must go through `Sim::paced`). If a fluid flame ever lights a plant, every lever above becomes non-deterministic. Keep ignition and burning in the sandbox, and let the fluid only draw what the sandbox decides. Every upgrade I list depends on this.
2. [major] **Burnt mass has nowhere to go but `vented`** (src/sandbox.rs:1309-1313, src/world.rs:1739). Split it into ash left on the ground plus gas, using a share in data/burning.toml (per material, 0 today). The ledger would gain a `burned` row. Ash Rakes, the Firebreather's accounting and "Starve the sky" all need it. It is cheap now and costly once saves and tests depend on the ledger.
3. [minor] **Source settings per unit and tier.** Give `smoke::Source`'s `fuel` and `energy` and the helpers' `fuel_rate` (fluid-fire.md:72-80) inputs taken from the unit's tier (levers.toml rows), not constants in the painter. Otherwise an upgrade can't change how the flame looks.
4. [minor] **Glow palette as a data row, not a three-way enum.** That way exotic lottery fires (PLASMA furnace, "cold flame") are a row in a data file.
5. [minor] **Keep spectacle parts apart from upgrade levers.** `fire_size`, `fire_life` and `fire_glow` (fluid-fire.md:114) are art dials. If an upgrade rides on them, the tier vanishes when Benjamin moves the lever. Upgrades should change the source's physics inputs. The spectacle lever then scales what they produce.
6. [minor] **A "fire" happening in the sim** (ignited, put out, burned out), so the camera, the stats and "on fire" effects can react.

### Combos and trade-offs
- **Sappers × the Accumulator.** Blasts light coal seams (burning.toml:12, explosions are a source of ignition), and the burning seam vents the coal the furnace wants (the logged "Grazing" idea). A Sapper priority pick on a coal world burns the Accumulator's food. That is a real trade-off.
- **Forester × Ash Rakes × fire.** Burning a forest is fast, but without rakes it loses everything. A Forester priority pick (claws) competes with an Ash pick: slow and whole against fast and lossy.
- **Furnace cleanliness × silence.** The furnace's chimney becomes a signal you can see. Once civilisations escalate, cleanliness turns from a look into a defence. It pairs with the existing "silence ladder" and "Dark hull" ideas.
- **Thruster plume × the energy draw.** Bigger plumes mean bigger draw, and energy reduction in the same branch pays it back.

### Confidence
Medium. My reading of the code (sandbox burning, the ledger's vented row, `stats.burning`, the game-side `HeatGrid.fires`) is high confidence. The proposal is a design with no code yet, so the hooks rest on what it says it will add. Whether civilisations will read a heat or soot signature depends on M8, which isn't designed.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\design\fluid-fire.md, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\sandbox.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\world.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\data\burning.toml, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\sim.rs
