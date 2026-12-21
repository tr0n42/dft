## Accuracy critic: energy storage ships, five cell kinds as layered fluid, insect cosmetics

**Verdict:** pass with changes. The store's books balance. What is drawn breaks inertia on half the ships, and the fluid loses volume when the tank is full.

**Grade:** invented device. I lead on conservation and on the physics any liquid obeys: inertia, volume, and one gravity per tank. Spectacle leads on the device itself: the 2x density rule, the order of the layers by energy density, and what the fluid is.

What checks out. `settle` (src/cells.rs:115-148) conserves energy: whatever won't fit is booked to `grid.waste`. The test numbers reconcile:
- 242,020/5,000 + 218,228/10,000 = 70.23 segments of about 71.
- Shares 0.682 and 0.307 match those volumes.
- Room 0.77 segments × 10,000 + 460,247 = 467,980, the cap reported.

An old save converts at 5 × 80 t = 400 t for 25,000 E, the same as before. The outlet is on the top (eships.rs:617), which fits spending the lightest layer first. The fluid settles toward the planet (game-close t136 crop: the meniscus faces away from the swarm).

### Findings
1. [major] **Slosh and pitch are backwards for ships heading toward smaller angles.** The bow is always raster +u: `sx = -face` (eships.rs:885), used both by `to_w` and by `paint` (eships.rs:1004).
   - The surface's target tilt is `eq = -f.acc/0.08*0.02` (eships.rs:875). `f.acc` has the world's sign and is never multiplied by `facing`. So a ship flying the other way piles its fluid at the bow when it speeds up, and at the stern when it brakes.
   - The lean `(-fl.acc*0.25)*face` (eships.rs:901) is the reverse mistake. The rotation is applied in the world, so a ship speeding up rotates the same way whichever way it faces: nose-up one way, nose-down the other.
   - Fix: `eq = -f.acc*f.facing/0.08*0.02 + kick`, and lean ∝ `f.acc` with no `face`.
   - Size: a 2% slope is about 1.2 m over a 120 m tank, 2-3 px at 0.5 m a pixel. That shows close up whenever a ship brakes before a turn.

2. [major] **A full tank opens a gap at its ceiling, and the drawn surface loses volume.**
   - In `column()` (eships.rs:1167-1181) the surface may swing ±0.25h. The swing up is then clipped at the ceiling (`z.clamp(0, h)`) but the swing down is not.
   - When the store is full, the low end shows empty glass in a closed, full tank, and the high end cannot rise to make up for it. At the turn kick of 0.04 on a 169 m ship, that is about 3.4 m, roughly 14% of the window, at the end column.
   - When singularity is present, every layer including the free surface is dished by 2 blocks (eships.rs:1157, 1174), with nothing rising elsewhere to keep the volume.
   - The director's choice 8 itself says a full tank sloshes only at its interfaces (direction.md:52).
   - Fix: limit the amplitude to the room above and below the mean level, and add no swing to the surface when fill ≈ 1. Keep the dish's mean at zero, and drop it from the free surface.

3. [minor] **Two gravities in one tank.**
   - The period, 8 s × √(L/200 m) (eships.rs:872, direction.md:50, which says it comes "from internal-wave physics"), implies the following. Take ω² = (πg/L)·tanh(πh/L) with tank L = 101-137 m and depth h = 14-20 m. The drawn periods of 5.7-6.6 s imply g ≈ 80-115 m/s².
   - The static tilt, a slope of 0.25·a, implies g = 4 m/s².
   - The idle wave (eships.rs:1164) runs at 8 s × 1.3^j with no length factor, so a third period runs in the same tank.
   - At Earth's g these tanks slosh at 17-23 s. On the dev planet (5 km radius, data/bodies/dev-planet.toml:20, so g ≈ 0.004 m/s²) they would take more than 800 s.
   - Benjamin's 10 Dec ruling ("motion inside a big cloud should read slow and heavy") points the same way: a 6 s slosh reads as a tank about 30 m long.
   - [defers to spectacle on the value, not on the mismatch]

4. [minor] **The "density multiplier" changes fluid already packed.** `used()` divides each kind's held energy by the current multiplier (cells.rs:96-98). Buying the upgrade shrinks fission and the kinds above it in place: the layers drop and room appears from nothing. That contradicts the store's own rule that packed fluid "stays the kind it was packed as" (cells.rs:21-22). Energy is conserved; the volume is not. For contrast, "cell density" adds only +412 E of cap at the moment it is bought (255,000 to 255,412 at 1200 s in the test) and converts at the rate power is spent. The pair is inconsistent; one rule should cover both.

5. [minor] **The fluid has no mass on the books.** Each segment books 80 t of hull (economy.toml `seg_mass`), about 11 kg/m² of shell. The liquid drawn filling a window about 25 m tall would weigh kilotonnes if it were matter. To keep §1 rule 3 (matter is never made or lost), state in cells.rs that the medium is massless (energy suspended, as in Benjamin's "total sci-fi"), or book a fill mass with each segment.

6. [minor, defers to art] **The ironclad kit hides the level.** Its window is plated over with a slit (kits-0.5mpp.png row 3, the second ship). In the game it shows the same zigzag at 50k/50k (game-close t120, lower ship) as at 32k/50k (t136). That contradicts style choice 5: every ship shows the same fill.

### Challenge
Give the tank one effective gravity, g_eff (a "keeper field"; choose its size once for spectacle), and work out the rest from it in the ship's own frame:
- the period, from ω² = (πg_eff/L)·tanh(πh/L);
- the static slope, a/g_eff;
- each interface's period, longer by √(ρ/Δρ).

Draw the slosh as the sum of standing-wave modes, which add no volume, and limit their amplitude rather than clipping them. Then findings 1-3 cannot come back, a turn reads heavy, and the fill a player sees is always the store's.

### What I'd need to see
- A tape at 0.3 m a pixel, 0.25x, of one ship speeding up and braking in each direction.
- A full store through a turn, with singularity present.
- Before and after buying "density multiplier".

### Confidence
- High on findings 1, 2 and 4: read from the code and checked by the sums.
- Medium on finding 3's magnitudes: tank depths are estimated from the design's proportions.
- I did not measure the slosh's sign in the films: at 2% it is under my measuring error in these frames.

Files: C:\users\tron\Downloads\DFT\game\src\eships.rs, C:\users\tron\Downloads\DFT\src\cells.rs, C:\users\tron\Downloads\DFT\docs\art-direction\2026-12-20-energy-ships\direction.md. Crops: C:\users\tron\Downloads\DFT\out\critic-tmp\accuracy-eships\
