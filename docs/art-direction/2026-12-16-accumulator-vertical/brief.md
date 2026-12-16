Subject: the Accumulator's body, legs and heart, made vertical (design stage: a new form; the energy storage ships are not in this round)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device" (docs/destructive-toybox.md:44).

What Benjamin asked for (16 Dec 2026, quoted, after looking at the build that followed docs/art-direction/2026-12-16-accumulator/ in the viewer):
> "I'd like for it to be a more vertical setup to it.  closer to what Alien's atmosphere processor looks like from the outside with it's bi-lobe look and a cenrtal recessed core works, but with heavy but stylized (less chunky) legs in more of a circular central "collar' with it's reactor hanging below and well off the ground.  It's kind of dragging on the ground now. definitely taller than it is wide and a little less rectangular while mixing organic shapes with angular rigidity."

With it he sent a still from the film Aliens (1986): out/art-refs/accumulator/benjamin-reference-16dec.png (601 by 332).

His earlier words on the Accumulator (15 Dec 2026), still standing: "the heart being the reactor hanging below the strider and the upper part being the mechanisms, receiving and export bays, smokestacks (which should change based on the tech being used), and other procedural elements"; "More mechanical than biological but still using biomechanical organs"; "pretty massive and visible from orbit in some form, even if it's a few pixels". The five devices: 0 furnace, 1 fission, 2 fusion, 3 antimatter, 4 black hole.

The earlier round for this unit: docs/art-direction/2026-12-16-accumulator/ (brief, direction, choice, answers) and its build reviews docs/critiques/2026-12-16-accumulator-foundry/.

Facts about how it is made and shown:
- The view is a cross-section of the planet seen from the side; the Accumulator walks along the ground line. It is a block model in 1 m blocks (game/src/energy_art.rs `acc_vox` for the body, `heart_vox` for the heart), baked face on and at turns of 15 degrees (`vox_turn`, which turns a model in whole columns, made for box-like models: a round organ gains a flank beside it, so the heart is baked face on); the game draws the body at the turn `accumulator.yaw` (-2, 30 degrees). Its legs are drawn each frame as segments between joints (`draw`), from hips the body model marks (its sockets) to the feet.
- The simulation places its four feet on the ground in a line along its walk: at 0.6 and 0.2 of its length (data/economy.toml [accumulator] length_m 200, splay 0.6) either side of its middle, so 120 m and 40 m out; it moves one foot at a time, 36 m a stride, about 20 s a stride. The art may put the hips anywhere on the body.
- Every number the drawing uses is in data/machines.toml [accumulator] (read afresh by the machine viewer), and variants (6) designs per body seed differ within its _min/_max ranges.

Evidence of the current build (out/director-accumulator-v3/): viewer/acc-sheet-0.6mpp.png (standing: rows the seven turns, -45 to 45 degrees; columns the five devices; the game draws the third row from the top), viewer/acc-tier0-0.3mpp-8frames.png (8 frames of one walk cycle, 0.3 m a pixel), game-0.4mpp.png (the game at 0.4 m a pixel, 960 by 540; the Accumulator stands on the planet's side, so the ground runs top to bottom, the planet's centre to the left). You may run the machine viewer as common.md describes, with `--set accumulator.<key>=<value>`.

Scope: the Accumulator's form: silhouette and proportions (taller than wide), the lobes and the recessed core, where the bays, stacks and maw go on a vertical body, the collar and the legs (their form, how they meet the collar, how they reach feet 40 m and 120 m out), the heart's height and how it hangs, how organic and angular shapes meet, and how it all reads at the zooms it is seen at (0.25 to 2 m a pixel, and from orbit).
