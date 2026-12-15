## Cinematic critic: the Accumulator and the energy storage ships (design)

**Verdict:** rework. The proposal skips the walker's one headline moment (its drop at landfall). It sizes it smaller than the tripods it should dwarf. It draws none of the economy's states and names nothing on the lever.

**Grade:** invented device. I lead on the device: its body, walk, devices, arrival and how it reads. The burning's chemistry and the ground defer to science, and the drawing to art.

### Findings
1. [blocking] **No arrival.** "It starts on the ground under the mother swarm" (proposal.md:27). The free walker just exists. Landfall opens every run, and this is the run's first producer. Instead:
   - a knot of couriers lowers it, folded, from the mother swarm down a winding funnel (extending 13 Dec: the swarm is cellular, so it is many machines and no limbs; and 14 Dec: the whirlpool descent);
   - it touches down with a dust ring and unfolds (rig.rs already unfolds walkers: legs spread, the body heaves up);
   - its maw opens, the first fuel block goes in, and the furnace coughs black, then catches.
   Keep it to 10-15 s, staged after the mother swarm settles (9 Dec: orbit belongs to the swarm). It is seen every run, so keep it short.
2. [major] **Too small to be the giant.** It is 70 m long with a 25 m shell (proposal.md:36). The forester rides 50 m up with its feet 66 m apart, and the abductor rides 62 m up (game/src/units.rs:200-206). Storage drones reach 200 m (game/src/storage.rs:13). It would be the shortest big machine on the ground. From orbit, a 30 km-radius body's whole view is about 55-110 m a pixel (the fitted view times 2, game/src/camera.rs:202-205), so 70 m is under one pixel. Make it 180-220 m long, with a 60 m back and horn stacks to 100-120 m. That gives 2-4 pixels from orbit honestly, still well under the mother swarm at 400 m (data/economy.toml:79).
3. [major] **From orbit, "a dark mass" is noise** (proposal.md:41). One dark pixel on the drawn ground reads as nothing. This extends 14 Dec (the planet seen whole should show traffic rising to the mother swarm):
   - give it the far view's thread treatment (game/src/farview.rs, beads on threads): a two-way rope to the mother swarm, fuel colours going down and lit cells going up;
   - give it one glow brighter than any flock's.
   The rope says "this feeds the swarm" at a glance.
4. [major] **Its states don't read.** Starved, buffer full, ships full and debt are the economy's key states, and none is drawn. Make the body the gauge:
   - its buffer is light through its rib gaps, rising as it fills;
   - starved, its maw gapes, its stacks go cold and it slows;
   - full, it idles, glowing, its devices banked;
   - in debt, the ships' lit cells go dark one by one from the top, with a flicker.
5. [major] **Upgrades risk being less to watch.** Tier 0 is fire and soot, and "more efficient" invites a quiet clean glow. Each tier must add a stronger beat:
   - fission: a steam plume from the fluid smoke, and blue through a slot;
   - fusion: a pinch pulse in stepped PLASMA;
   - antimatter: the weapon's white-violet pellet flashes, which ties it to that weapon;
   - black hole: polar jets, plus a stepped-block ring with background cells shifted on the grid for lensing, never a smooth circle.
   With several fitted, keep one focus (docs/art-style.md §7): the newest brightest, older ones a step darker. Fit each in place, couriers wrapping it while it kneels (extending 15 Dec, in-place upgrades). That makes four shows a run.
6. [major] **No weight in the walk.** "Slow and heavy" (proposal.md:39) on rig.rs's tripod gait gives slow-motion legs at 0.3 m/s. That gait has a leg swinging for 0.3 of each stride, and the stride runs on distance (rig.rs:26-37). Instead, lift slowly and plant fast, with three feet always down. Each footfall gets a dust puff and a shudder through its plates and sinew (follow-through; 15 Dec, mass shown in motion).
7. [major] **Nothing on the lever.** I propose these parts, giving times today's value at real / movie:

   | part | what it moves | real | movie |
   |---|---|---|---|
   | `accumulator_flame` | stack flame length | 1.0 (the fuel's real flame) | 3.0 |
   | `accumulator_smoke` | exhaust volume and black share | 1.0 | 2.5 |
   | `accumulator_glow` | light through the ribs and its reach | 0.2 (real reactors show nothing through a hull) | 2.5 |
   | `accumulator_footfall` | footfall dust and close-zoom shake | 0.5 | 3.0 |
   | `accumulator_jets` | antimatter and black-hole jets | 0.3 | 3.0 |
   | `accumulator_lensing` | cells shifted round the hole | 0 | 2 |
   | `accumulator_misfires` | furnace belches, a count | 0 | 4 a minute |
   | `cell_flare` | flare as each cell docks | 0.5 | 2.5 |

   At 1 it should read as a walking forge: every stack licking fire, its rib gaps blazing.
8. [minor] **The wandering has no reason.** It gets a random goal every 1-3 minutes (proposal.md:27). Benjamin asked for meandering, so keep it. But extending 14 Dec (machines go where their work is), bias it: shadow the mother swarm's nearest point, graze toward the flocks, shy from fresh blasts.
9. [minor] **"Churning and burning" needs character.** Let the fuel set the look:
   - carbon: an orange flame and soot;
   - sulfur: a blue flame and pale fumes;
   - hydrogen: almost no flame, and steam.
   Poor fuel coughs and spits clinker out the back as slag blocks: a trail across the planet as its scar, thinning with each tier. Whether that slag's mass and an oxidiser on airless bodies hold up **[defers to science]**.
10. [minor] **The energy ships read as the mass ships.** Both are lit by swarm-light telltales (game/src/storage.rs:18, proposal.md:42), and one global fill lights every ship alike. Fill the banks slot by slot, ship by ship (one full, the next half full), with a flare as each cell docks: that is the loop's payoff. A distinct energy hue **[defers to art]**.
11. [minor] **A permanent plume ties up the one smoke grid.** Smoke has one grid sized to the room it is asked for (game/src/smoke/mod.rs). A smoke source that never stops, far from a blast, may coarsen that blast's smoke. A banner trailing it could also crowd the orbital view (9 Dec).

### Challenge
Make the devices organs inside one body, not five gadgets on its back. Draw the furnace as a belly glowing through its exposed ribs, smoke leaving by horn-like stacks (docs/art-style.md §3), and the reactor as a heart under a carapace window. The fusion ring, antimatter trap and black hole are grafted in, each glowing through its own gap. That keeps "one body" (§7) where a 70 m back crowded with a dome, torus, vessel and ring would read as clutter. Light through gaps is the blocky way to glow. The glow doubles as the buffer gauge (finding 4). The silhouette changes with each graft, so progress shows from orbit. And the creature stays the focus on the hundredth viewing because it breathes, not because a widget spins.

### What I'd need to see
- Tier-0 rates: couriers a minute down and cells up, and E/s, to know whether the rope is a stream or one courier every few minutes.
- Machine-viewer sheets at each tier and zoom.
- A tape of a full walk cycle at 1x.
- A whole-body frame on a 30 km body, to check the pixel count.

### Confidence
Medium. It rests on the proposal, the code's sizes and the taste file. No pictures exist yet.
