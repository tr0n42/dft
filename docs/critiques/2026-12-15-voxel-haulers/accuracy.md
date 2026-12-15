## Accuracy critic: face-on voxel haulers (design proposal)

**Verdict:** rework. As written, the plan only draws a hauler upright near the top of the planet, and turning it shrinks the hold it shows by about a third.

**Grade:** invented device. So I lead on the matter in the hold, which way gravity pulls on the hauler, and whether the hauler kind agrees with itself (its drawn size against the sim's spacing, its hold density against the storage ships). The device's look and propulsion go to spectacle, and how it is shaded goes to art.

### Findings
1. [blocking] **Seven yaws with ±22.5° of tilt cannot keep a hauler upright all round the planet.** The 16 turns today are not side-on banking. They stand the hauler upright to the body wherever it is: `angle = atan2(y,x) − π/2` (game/src/drones.rs:1742-1743; "upright to the body in steps", :1746). The turning row of out/hauler-options.png shows this, sweeping through 0° to 157.5°. proposal.md:52-53 drops this ("not the sixteen full turns side-on haulers needed"). Under the proposal, a hauler more than 22.5° round the planet from the camera's up gets drawn with its belly, vents and arms pointing sideways, or up at the sky. Its ore, which fills bottom row first (machines.rs:762, 1031), then sits against a side wall. That is gravity pointing the wrong way.
   - **Fix:** 7 yaws × 16 roll steps, with banking as a one-step offset in roll. That is 112 pictures a design, 1,344 for 12 designs, still a one-off job of milliseconds to seconds.
   - "Top" (proposal.md:59-61) must be the body's local up, so shade before rolling.
2. [major] **Turning the face shrinks the hold, at the very moment it is fullest.** One drawn cell must stand for 150 t (machines.rs:129, 757). A front face of width W shows only W·cos θ columns once projected.
   - My ray count: a 34-cell hold 6 wide shows 6, 6, 5 and 4 columns at 0°, 15°, 30° and 45°. At 45° that is at most 24 of 34 cells, 29% of the load missing. With 9 wide it is 6 of 9 columns.
   - Full yaw comes "at full speed" (proposal.md:51-52), which is when the hauler is lifting off or flying back full.
   - **Fix:** the ore area on screen must equal the load ÷ 150 t in every picture. See the Challenge.
3. [major] **The turns baked today already lose hold cells, and nothing tests for it.** bake_hauler floors rotated cell centres. A cell that lands on an occupied cell overwrites it (machines.rs:985), and the gaps are welded as Sinew (:990).
   - My reconstruction (hold 6 to 9 wide) keeps 29 of 34 cells at 45°, 30 to 32 of 34 at 22.5° and 67.5°, and 67 of 80 at 45° for an 80-cell hold.
   - The turn test checks only that the hauler stays one piece (machines.rs:1404-1407). It counts the hold only before turning (:1402).
   - Every one of the 1,344 pictures must keep n hold cells. Test that, and let the weld fill a gap with Hold where the gap's neighbours are Hold.
4. [major] **Its size does not match the sim's numbers (left open from round two).** Face-on, the hauler is 18–26 m wide and 8–14 m deep (proposal.md:31-32). Turned, it spans W cos θ + D sin θ, up to √(26²+14²) = 29.5 m.
   - `dock_gap_m` = 24 (economy.toml:83) and the push `HAULER_GAP_M` = 14 (drones.rs:536) let docked hulls overlap by 2 to 15 m.
   - Height: 10–14 m against a hard-coded half-height of 4.5 m (drones.rs:533). A 14 m hull drops 2.5 m lower than the hover budget allows, which puts the 12 m arm reach (machines.rs:1160) about 1.5 m into the ground, before the ±0.6 m bob.
   - Work all four numbers out from each design's real size in each picture.
5. [minor] **The depth of the hold.** Storage ships hold 150 t per cubic metre, one cell (storage.rs:4, 41-43). A hold box that "runs back into the body" (proposal.md:39) for D m would hold D times the load at that density. The rule the player can check is the ore area on screen, so keep ore off the flanks (they show at 45°) and say in data/machines.toml that the area is the rule.
6. [minor, defers to spectacle] **Bank and acceleration.** Nothing says what sets the tilt. If it tracks speed, it is wrong. A craft held up by lift leans its top toward where it is accelerating, by tan φ = a/g, leans back as it brakes, and flies level at steady speed where there is no air. On dev-planet-earth-g, 22.5° means 4 m/s². Ore tilting with the hull is fine: it is compacted, and even loose rock holds 22.5°, under the 30–40° at which it would slump.
7. [minor, defers to spectacle] **A big hull for its mass.** A hauler is 2,000 kg of parts (economy.toml:714). Spread over "a few thousand" 1 m blocks (proposal.md:63-64), that is under 1 kg/m³, less dense than air. This only shows if a wreck is drawn as its own blocks.

### Challenge
Make the hold a **vertical drum**, an upright cylinder of 1 m blocks. Seen from the side, a cylinder is the same width at every yaw: d × h. Size it so d × h = n cells, and the ore shown equals the load in all seven yaw pictures, with no special case. Photograph it like the rest; the jambs and seams can turn round it. A drum is also the natural shape for a vessel holding ore packed to 150 t/m³, since its walls are pulled evenly all the way round, like silos and pressure tanks. A box window can only be kept honest by repainting it after projection, which a player can catch at 30°–45° when the window frame foreshortens and the ore does not.

### What I'd need to see
- Hold cells counted in every one of the 1,344 baked pictures (the count wanted: n).
- Machine-viewer frames of one hauler at 0°, 90° and 180° round the body, at yaw 0 and 45°.
- Two docked haulers at `dock_gap_m` at 0.1 m a pixel, using the largest design.

### Confidence
High on finding 1 (code read and the picture) and on the geometry in findings 2 and 4. Medium on finding 3's exact counts: I rebuilt bake_hauler's flooring in Python (out/critic-tmp/accuracy-voxel-haulers/proj.py) without the exact design middle, so each count may be off by a cell or two. The fact of the loss stands.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\machines.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\storage.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\data\economy.toml, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-voxel-haulers\proj.py
