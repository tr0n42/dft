## Cinematic critic: machine levers, the hauler's unit sheet, refits in place

**Verdict:** pass with changes. The catalogue is a sound base, and couriers coming down to a hauler is the right fiction. But as written the refit has no reveal, its eight couriers can't cover the hauler they are meant to wrap, and one of the three levers (agility) shows on a part the player will almost never see.

**Grade:** invented device. Spectacle leads on the device: how the refit plays and how each tier reads. Science keeps the hold honest (one cell per 150 t). Art decides how it is drawn.

### Findings
1. [major] **Eight couriers can't wrap a hauler, so the model swap will pop.** A courier is 2×2 cells of 0.8 m, so 1.6 m across (game/src/storage.rs:936). The tier-0 hull is 15-19 m by 6-8 m: I measured 19 blocks wide at 0.1 m a pixel in turns.png design 0 (cropped at out/critic-tmp/cinematic-levers-refit/h0.png), and computed the range from machines.rs:1235-1246. Eight couriers cover about 21 of its roughly 150 m² of face (14%), and a quarter of its outline. Because the model "changes ... while it is wrapped" (proposal.md:47), that change happens in plain view, and art-style.md:79 says nothing pops. Fix: send 35-60 couriers, drawn as particles (taste, 14 Dec: "cheap but entertaining"). They mill over the hull in a crowd that is densest on the hull, not in an orbit ring. Extending the 14 Dec three-lobe and rotating-bar rulings: any shell whose shape you can read is a fault.
2. [major] **No reveal and no payoff beat.** The proposal goes: stream down, wrap, glint, stream back up (proposal.md:43-47). That is anticipation and a hold, then nothing. The beat that matters is the hauler's first lift-off after its refit, the moment the player sees the upgrade working. Add a reveal: couriers peel off top to bottom; the new cells glow in the swarm's light and cool to metal over about 1 s; then a test beat for each lever (see the lever list). Extending the 13 Dec "full lifecycles displayed" ruling.
3. [major] **The agility vanes are almost never visible.** They sit "on its flanks, seen when it turns" (data/units/hauler.toml). A hauler faces the camera (yaw 0) while it works and during the refit. In flight its yaw follows only its motion along the surface (drones.rs:1765-1771), and the climb from 60 m to the mother swarm (economy.toml:78,82) is nearly straight up, so yaw stays near 0 then too. So agility has nothing to reveal at its own refit. Fix, in two parts. Put the vanes on the silhouette as seen face-on: fins standing out past the hull's edges, and around the vents. And show agility in motion, which reads at any zoom. Today every flight eases on a fixed smoothstep (src/units/hauler.rs:75). Give agility a sharper launch, so the hauler snaps away and settles harder, and a faster turn step (HAULER_YAW_STEP_S 0.09 s, drones.rs:142, divided by 1.3 per tier).
4. [major] **Speed and agility tiers disappear at the zoom you play at.** At 1.5 m a pixel a hauler is about 13 px wide (turns.png, last rows; out/critic-tmp/cinematic-levers-refit/far.png), so a 1 m vane or vent is under a pixel. Above about 2.4 m a pixel it becomes one block (HAULER_MARK_PX 8, drones.rs:533). Only the hold's growth survives. Per art-style.md §7, "blockout first", each tier needs a tell that works at a distance: flame length for speed (it glows, so it reads; at tier 4 the climbing flames at least as tall as the hull), and launch snap for agility.
5. [major] **High cargo tiers erase variety.** The hold's width is the larger of the seeded 6-9 and round(1.1·√n) (machines.rs:1235). I worked it out for each tier: from tier 2 every variant gets the same hold, 10×8, then 12×10, then 14×13. Upgrading makes the fleet uniform, against the 13 Dec ruling that every generated machine keep its own identity. Let the seeded width scale with the tier. At tier 3 and 4 make a real jump in shape (twin holds or saddle pods), not just the same box bigger.
6. [minor] **Tier-4 haulers overlap at the dock.** The tier-4 body is 26 m wide, more than dock_gap_m 24 (economy.toml:83). Next to each other, haulers would cut into each other's hulls.
7. [minor] **The purchase moment.** Upgrades cost 8 times the last level each (economy.toml:180-183), so buying one is rare and should land within a second. A cheat the eye can't catch: on purchase, a pulse of light runs through the mother swarm and the first streams leave at once, and haulers in view go to the head of the queue. The totals stay the same; only the order changes. A player could only see through it by watching an off-screen hauler before and after.

### The lever (the refit as designed at 0; at 1:)
- `refit_swarm`: couriers ×2.5 (about 100), a boiling cocoon.
- `refit_funnel`: the descent as a whirlpool funnel, widening and winding more toward 1 (extending the 14 Dec descent ruling).
- `refit_sparks`: welding sparks (fx::spark) ×4, matching `sparks`.
- `refit_reveal`: the new cells' glow from 0.3 s up to 2 s, and its light reaching twice as far.
- `refit_testfire` (speed): one flame burst down that kicks a ring of dust into the fluid smoke.
- `refit_flourish` (agility): a quick yaw sweep from -45 to 45 and back to 0, then a bob.
- `first_climb`: on its first lift-off after a refit, flames doubled and the air below it shoved.

### Challenge
**Make the difference the show.** Don't hide a swap: build the change in front of the player. The old and new block models differ by a known set of cells. Couriers bring those cells down as visible pale metal blocks; the mass is paid for, so carrying it is honest. Under the milling cloud they lay the new cells in, in a seeded order, each one glowing then cooling. Removed plates go back up carried by the departing couriers. At the docked yaw 0 this only needs the old and new pictures and a per-cell order to reveal them in. The column method already drops columns in a fixed seeded order, and the hold-centre is there to line the two up. The player then reads which lever was bought from where the new blocks went (hold bays, vents, fins). That follows art-style.md §7's "stages" rather than a cut. Where it could be seen through: at 0.1 m a pixel when the hold changes size, if the two pictures aren't lined up on the hold.

### What I'd need to see
- The workbench refit scene at 1x and 0.25x, at 0.1, 0.4 and 1.5 m a pixel.
- Each tier of hold, vents and vanes, face-on at yaw 0, at 1.5 m a pixel.
- A tape of a refitted hauler's first lift-off next to an old one's.
- How many haulers a mid-game swarm has, which decides how long a refit wave runs.

### Confidence
Medium. Findings 1, 3, 4 and 5 rest on code and on measurements from turns.png. Everything about how the refit plays is reasoned from the proposal; there is no film yet.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-levers-refit\h0.png, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-levers-refit\far.png
