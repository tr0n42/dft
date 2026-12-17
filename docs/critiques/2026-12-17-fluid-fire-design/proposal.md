# Fire as a fluid: one medium for smoke and flame (design proposal, 17 Dec 2026)

Benjamin, 17 Dec 2026: "now would be a good time to design fire as a fluid system in the game in
general, allowing it to be used in explosion types, etc. we have placeholder fire as particles but
I blieve it can be integrated with the fluid system like smoke to be unified from an FX
standpoint. then we can apply it to the accumulator as well as the harvesters and other
explosions".

## Where things stand (facts)

- The smoke module (game/src/smoke/, shaders/smoke.wgsl, smoke_draw.wgsl) is one GPU fluid on up
  to six world-anchored 512-cell grids (cells 0.5 m to 512 m by a ladder), each cell carrying
  wind, dust, soot, steam, heat (as a density deficit δ = 1 − T_air/T), age, tint, grain and a
  ground mask. Its step: sources and forces (buoyancy, lapse rate, entrainment, radiative cooling
  above 1000 K), MacCormack advection, vorticity confinement, a multigrid pressure solve, flux
  carry, grain, a sky-light pass and lights in smoke. About 0.31 ms a frame on the card for
  1 kt to 1 Mt, 0.02 ms to draw, 0.28 ms on the processor (HANDOFF.md:3832-3896).
- It has no fire: no fuel, no burning. Heat from a source is a cap (`max`), never added. Hot gas
  is tinted with FIRE's dull end only where there is smoke mass (pure heat draws nothing), and
  every light in the smoke is tinted ION.
- Every flame on screen is painted on the processor, apart from the fluid: blasts' fireballs
  (`look::cloud`, about 2 ms a frame for 10 Mt close), bursts, jets' hot feet, the buried
  cavity's gas, vents' feet, flung fire and embers, the fissure's burning cracks, the kinetic
  trail's puffs, the ion's blobs, the furnace's tongues and chimney flame, the Accumulator's
  entry sheath and streaks, units' thruster plumes, cutters' death sparks. Each pours soot, dust
  and heat into the fluid beside what it paints.
- The simulation burns things: the sandbox's combustion (data/burning.toml: ignite, flame
  temperature, rate; oxygen or an oxidizer) burns plants and the like away, and the screen gets
  their places in 8 m patches (`HeatGrid.fires`), drawn today as a 900 K soot source and nothing
  else.
- Standing rulings: nothing painted in fire's blocks over or beside the fluid (taste, 10 Dec,
  restated after the smoke module); one painter per kind; the fireball's hand-over to the fluid
  "still reads as the fireball breaking up over a grey ball" (open since 12 Dec); hot gas was to
  feed the world's lights (accepted 11 Dec, never built).

## The proposal

**One medium.** Flame is a state of the fluid's own gas: the same cells, wind, grids, claims and
drawing, with two new quantities carried like soot:

- **fuel** (kg/m³): gas that can burn: a charge's detonation products (rich in CO and H2, which
  burn in air as the fireball's afterburn), pyrolysis gas off burning plants and swarm matter,
  the furnace's flue gas, a cutter's vaporised chips;
- **burn** (0 to 1): how much of a cell is burning this step (from the reaction), kept for the
  drawing and the lights;

and heat changed from a cap to energy: sources and the reaction **add** heat (with the cap kept
for the old callers that set a temperature).

**The reaction** (in `forces`, per cell): where fuel, heat over its ignition, and an oxidizer
meet (the air's oxygen share, `planet.spec.oxygen`, by its density; or oxidizer carried in the
source for charges), fuel burns at a rate limited by mixing (eddy dissipation: the turbulence
the vorticity already gives) and by the oxygen. Burning adds heat (the fuel's heat of combustion
in the game's units), soot (more when oxygen-starved: a rich flame smokes, a lean one does not)
and steam, and its expansion goes into the existing EXPAND source, so a fireball swells and
rolls by the pressure solve, not by a drawn radius. In vacuum nothing burns: hot gas expands and
radiates, as the module already does there.

**Cooling and glow.** Radiation cools hot gas at all temperatures by T⁴ (not only above
1000 K), so flame tips go out on their own. The drawing gives hot gas its own light, whether or
not it carries smoke: emission from temperature, black-body-like, onto **FIRE's steps** (white
over about 3000 K, yellow, orange, red, the dark smoke steps as it cools), hard steps dithered
by the carried grain as everything is, and its alpha from the burn and the heat (a flame is
visible gas; hot clear air is not). Soot near flame is lit from inside by it (the long-promised
`cloud_inner_fire`). Each charge kind's glow palette rides with its gas as a carried share (FIRE
for chemical and nuclear, PLASMA for antimatter, ION for the ion's plasma), so a grid can hold
two kinds' fire at once.

**Lighting the world.** The coarse 64×64 map the module already reads back every six frames
gains the hottest burning cell per coarse cell; those become `fx::emit` lights in their own
colour (the 11 Dec promise), and lights in smoke take their colour from their source (fire
orange, ion blue) instead of always ION.

**Sources.** `smoke::Source` gains `fuel`, an additive `energy` (J) beside the old `heat`, and
`glow` (which palette). New helpers in pour.rs, each with a named spectacle part:
- `fireball(at, kt, kind)`: a charge's hot products and fuel, sized by the yield (today's
  Glasstone sizes), replacing `look::cloud`;
- `flame(at, r, fuel_rate, vel)`: a steady flame (the furnace's tongues, a burning plant, a
  jet's foot, a chimney's spit, the entry's sheath and wake);
- `burst(at, fuel, energy)`: a short puff (a cutter's death, a burst, flung fire's trail).

Fragments thrown by a blast stay solid things (flung fire, embers, the entry's plates); a hot
one sheds a thin `flame` trail into the fluid behind it instead of being drawn as fire.

**Fine fire.** Small flames (the furnace's tongues, a cutter) need cells of 0.5 to 1 m, which
today only the cutters' wisps claim (`claim_wisps`); a flame claims fine room the same way, kept
briefly. Blasts stay on 2 m cells and coarser, as now.

## Retrofit order (each a build stage of its own, filmed and reviewed)

1. **The medium**: the two quantities, additive energy, the reaction, T⁴ cooling, the emission
   drawing, the light readback and coloured lights. A test bench: a burning patch, a 1 kt
   conventional fireball, a jet, in air and in vacuum; the module's step timed before and after.
2. **Fireballs**: conventional, nuclear (no fuel to burn: its hot products glow and cool, so the
   hand-over to the mushroom is the same gas all along), antimatter (PLASMA glow), bursts,
   jets' feet, vents' feet, the cavity's gas; `look::cloud` retired for fire.
3. **Burning ground**: the sandbox's burning cells pour fuel and heat; forests burn as flame.
4. **The Accumulator**: the furnace (tongues, flue, grate, chimney spit, the pour's flames), the
   entry (sheath, wake, the impact's fireball hiding the swap from package to machine).
5. **Cutters and units**: a cutter's cut throwing hot chips that flash, a death as a burst,
   thruster plumes as flame.
6. **The rest**: the fissure's cracks, the kinetic trail, the ion's blobs.

## What it costs (to be measured in stage 1)

Two more carried quantities (about 8% more memory a grid; today about 55 MB each, at most six),
a reaction in the existing per-cell pass, a heavier drawing pass (an emission term), a few more
floats in the coarse map's readback. The painted fireballs, bursts and flames it replaces cost
about 2 ms a frame of processor time at 10 Mt close.

## Open choices

- How far flame goes on the lever: the real end burns as chemistry says; the movie end bigger,
  longer, brighter (parts: `fire_size`, `fire_life`, `fire_glow`).
- Whether flame in air should drive the simulation (setting plants alight from a fluid flame),
  or stay drawing only and keep the sandbox's own ignition.
