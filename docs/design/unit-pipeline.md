# Special units: the development cycle, the parts pool, cooking on the fly, and the workbench

Draft for Benjamin's approval, 15 Dec 2026. What he asked:

> "I'd like to implement every special unit in a cycle of development: a
> basic prompt, interpreted by you to determine the base functionality and
> look. then once I approve the general look, we need to build onto a pool
> of procedural parts and add variety to the model as well as adapting
> certain shapes and pieces based off of future upgrade functinality. For
> example, the hauler hold and thrusters are things that will eventually be
> upgraded and their model will need to be adjusted on their next trip up to
> the swarm after the upgrade is unlocked. We need to be able to cook unit
> graphics on the fly to accomodate this. We also need to rapidly iterate
> both models and animations in a lightweight environment (the viewer,
> probably) so we aren't iterating for looks in a game world that takes
> longer to build. There needs to be a clear design path between the way it
> looks and the way it functions. Test beds for rapid iteration need to be on
> standby so we can go quickly and not run through hundreds of tests every
> time we want to change the gait of a walker or something."

Units in scope: the hauler and the five specialists (sapper, tunneler,
heat-sink bot, forester, abductor), and any added later. Cutters keep their
own generator.

## 1. What others do (research)

- **Parts with typed connectors.** Generated ships and carriers are usually
  assembled from a library of parts, each with labelled connection points
  saying what may attach there; the generator only follows the labels, so
  new variety comes from adding parts, not code (Stellar Squadron's
  procedural carriers). Mirrored halves keep a result coherent.
- **Uniformity amid variety.** Detail scattered freely reads as noise; it has
  to follow the hull's structure and a budget (Kinnear and Kaplan, 2010, on
  distributing detail over procedural spaceship hulls).
- **Stats on one axis, looks on another.** Games with ship parts keep
  cosmetic parts stat-free and put performance on tiers, so players (and
  generators) can vary looks freely while what a part does shows in a fixed,
  readable way (Starfield, Galactic Civilizations III, Star Atlas's tiers).
- **Pre-rendered 3D as sprites.** Rendering 3D models to sprites ahead of time
  pays the cost once and draws fast after (Dead Cells; Amid Evil's weapons;
  tools like spritec). Ours bakes at run time from generated block models,
  which no tool does for us, but the same rule holds: bake once, draw cheap.
- **Procedural walking.** Legged creatures and mechs are usually animated by
  rules, not keyframes: a gait cycle deciding which feet lift when (never two
  neighbours at once), foot targets found by casting down onto the ground,
  and a two-bone analytic IK solve per leg (exact, unlike iterative solvers),
  the body bobbing over the planted feet (Johansen's locomotion thesis;
  Bruderlin's KLAW; common practice in UE Control Rig and Roblox write-ups).

## 2. The cycle every unit goes through

**Stage 0: the prompt.** Benjamin describes the unit in a sentence or two.
I write its **unit sheet** (section 3): what it does in the simulation, the
numbers it has, the organs that show each, its identity (what must survive
every variant), and which numbers upgrades will change. The design-stage
critics review the sheet.

**Stage 1: the base look.** One hand-tuned block model of it (the "hero"),
built from parts, in the workbench (section 5): turned, at every zoom, in
its pose and its main motions. Benjamin approves the general look here,
before any variety. Nothing goes in the game yet.

**Stage 2: the parts pool and variety.** The hero is cut into parts with
sockets. Each part gets variants (its own seeded shapes, and members of the
shared parts library weighted by the planet's matter). Identity organs are
fixed in kind; free organs vary. A variety budget per unit says how far
variants may go (size, symmetry, number of free organs). The workbench shows
a grid of variants per seed, and a part can be locked while others reroll.

**Stage 3: function shapes the parts.** Every upgradable number is tied to a
part and its tiers (section 4). The workbench has a slider for each, so a
tier can be seen before it exists in the economy.

**Stage 4: motion.** Each moving part gets a rig with its numbers in the
unit's file (gait, sway, beat, reach, flame), previewed and tuned live in the
workbench's test beds.

**Stage 5: in the game.** Wired in, filmed on the tape, the build-stage
critics, Benjamin's eye test. Most iteration should be over before this.

## 3. The unit sheet: one file links look to function

`data/units/<unit>.toml`, read by both the generator and the workbench (and
quoted in docs), so the design path between how it looks and what it does is
written down once:

```toml
[unit]
name = "hauler"
does = "carries the cutters' loads up to the mother swarm"

[identity]                 # every variant has these
organs = ["hold", "head", "eyes", "vents", "arms"]

[[function]]               # a number the simulation has, and what shows it
stat = "cargo"             # economy.toml / an upgrade that multiplies it
part = "hold"
shows = "window size: one cell per 150 t, more bays per tier"
tiers = [1.0, 1.5, 2.25, 3.4]

[[function]]
stat = "thrust"
part = "vents"
shows = "vent count and size, flame length"
tiers = [1.0, 1.5, 2.25]

[[part]]
name = "hold"
socket = "front.centre"
variants = ["bays", "drum", "cage"]

[rig.arms]
count = 4
beat_hz = 0.27
```

Each function row says which stat it reads (the economy's number), which
part shows it, how, and at which values the part changes. Parts not listed
under a function are free (looks only).

## 4. Upgrades change the model, refitted in place

- **A design is a function of** the unit kind, the body's seed, the variant
  number and the **tier of each function**: `design(kind, seed, variant,
  tiers)`. The cache keys on all four.
- **When an upgrade is bought**, the tiers change and the new designs are
  cooked on a worker thread (a face-on hauler takes 6-16 ms a design now; 12
  designs side by side, about 20 ms), never in a frame.
- **Superseded (Benjamin, 15 Dec): refits happen in place, not on the trip
  up.** "instead of a return trip, have couriers descend, envelop a unit, and
  upgrade it in situ. Queue these upgrades to happen over time and within sim
  budget." So the tiers live in the simulation, on each unit:
  - each hauler carries its own tiers (cargo, flight speed, agility) and the
    hold, top speed and acceleration they give (src/units/hauler.rs);
  - buying an upgrade raises the swarm's tiers; new haulers are built at them;
    working haulers are refitted where they are, a few at once (at least 4,
    one per 20 haulers), each paid for in mass and energy;
  - a refit is timed in simulation ticks (start, couriers arrive, done),
    saved and mixed into the state hash, and the game draws to those times;
  - a hauler that fills mid-refit lifts at once, the refit finished (a refit
    never holds back a lift).
- **The refit is drawn as building** (the art critic's challenge, 15 Dec):
  the generator keeps a hauler's layout across tiers (a cargo tier adds a
  rounded pod outside the flanks, a speed tier longer flames, an agility tier
  vents and finned side jets), so a refit is a list of blocks to add and take
  off. Couriers (one painter, `draw_courier`) come down in a winding strand,
  one per changed block, up to 90; each block goes on in its own seeded turn,
  glowing in the swarm's light and cooling, and its courier goes back up.
  Couriers are drawing stand-ins; the simulation only keeps the times.
- New designs are cooked off the frame (one thread per tier set, a design at
  a time; the slowest, every tier at its top, 26 ms) and the hauler is drawn
  at its old tiers until they are ready.
- The lever catalogue is data/levers.toml, every unit's levers in one place.

## 5. The workbench: the viewer grows into it

The 3D previewer (machine-viewer.bat) becomes the place every unit is built
and tuned:

- **Unit picker** (hauler, sapper, tunneler, heat sink, forester, abductor),
  seed, variant, and the block model turned with the mouse, its sprite sheet
  under it (as today).
- **Variety grid:** twelve variants of a seed side by side; lock a part, reroll
  the rest.
- **Tier sliders:** one per function row, to see a hold or vents at any tier.
- **Motion panel:** play, pause, step a frame, slow motion, scrub; the rig's
  numbers read from the unit's file on every change (save in Notepad, see it
  move).
- **Test beds (scenes), each a click and a .bat:** a walker on a ground
  profile with slopes, steps and a gap; a hauler docking while cutters come
  in, then lifting off and turning; a tunneler in its shaft; a sapper
  planting; any unit at a planet's flank (drawn upright to the body). Each
  scene runs in the workbench alone, deterministic, at any speed, and can save
  a strip of frames or a GIF for the critics.
- **Quick checks, seconds not minutes:** a small test set for the workbench
  only (every variant one piece at every picture, identity organs present,
  hold whole, silhouettes of variants different at 4 px, bake time per
  design), run on each change of a unit's file or generator. The full suite
  stays for simulation changes, as now.

## 6. Order of work

1. **The workbench's base:** the unit file (section 3) for the hauler; parts
   with sockets on the block model; tier inputs; the motion panel; the dock,
   lift-off and flank scenes; the quick checks.
2. **The hauler as the pilot** through stages 2-4: hold and vents tied to
   cargo and thrust tiers, variants, refits in place by couriers in the game (done 15 Dec).
3. **Each specialist** through stages 0-1 from Benjamin's prompt, then 2-4:
   the forester and abductor (walkers) bring the walking rig and the walker
   scene; the tunneler its shaft scene; the sapper and heat-sink bot theirs.

## 7. Questions for Benjamin

- Approve the cycle and the hauler as the pilot?
- Which hauler numbers should show beyond hold and thrusters (speed, arm
  reach, lifespan)?
- The refit: a visible glow in the mother swarm when a unit swaps to its new
  model, or silent?
- Thrust isn't an upgrade yet (flight speed is): tie the vents to flight
  speed, or add a thrust upgrade?

## Sources

- Stellar Squadron, "Procedural carriers": https://www.indiedb.com/games/stellar-squadron/features/procedural-carriers
- Kinnear and Kaplan, procedural spaceship detail (2010): https://cs.uwaterloo.ca/~csk/publications/Papers/kinnear_kaplan_2010.pdf
- Shamus Young, "Procgen Spaceship": https://www.shamusyoung.com/twentysidedtale/?p=47440
- Galactic Civilizations III, ship parts (cosmetic parts with no effect): https://wiki.galciv.com/index.php/Ship_Parts
- Starfield ship parts and modules: https://ggrecon.com/guides/starfield-ships-parts-modules-types
- Star Atlas component tiers: https://medium.com/star-atlas/star-atlas-3rd-generation-ship-configuration-system-9c067d2e681
- Elliot Bentine, "Pixelizing 3D objects": https://medium.com/@elliotbentine/pixelizing-3d-objects-b55ec33328f1
- spritec (3D to sprites; notes Dead Cells): https://github.com/ProtoArt/spritec
- Amid Evil, crafting 3D weapons into 2D sprites: https://www.unrealengine.com/en-US/tech-blog/amid-evil-crafting-3d-weapons-into-2d-sprites
- Rune Skovbo Johansen, locomotion thesis: https://runevision.com/thesis/rune_skovbo_johansen_thesis.pdf
- Bruderlin, KLAW walking system: https://www.cs.princeton.edu/courses/archive/spr01/cs598b/papers/bruderlin89.pdf
- PIKA, procedural IK animation: https://people.engr.tamu.edu/sueda/courses/CSCE450/2025S/projects/David_Herring/index.html
- Roblox IK procedural foot planting (two-bone solver note): https://devforum.roblox.com/t/r6-ikpf-inverse-kinematics-procedural-footplanting/1472311/13
