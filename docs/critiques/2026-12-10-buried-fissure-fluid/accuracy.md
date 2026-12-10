## Accuracy critic: buried-charge and fissure dust as fluid smoke

**Verdict:** rework. The fluid approach is sound, but the dust has no weight and is always buoyant. Cold ground dust climbs steadily and never comes down, and a conventional charge's gas is given a nuclear charge's heat.

**Grade:** The buried conventional charge is **real**, so science leads at spectacle 0. Only `smoke_life`, `smoke_wind` and `smoke_stir` may move it, and none of them allows dust that rises when it should fall. The fissure is an **invented device**: science leads on its ground (real rock dust) and on its gas, and I defer to spectacle on the device itself. Taste file checked: 9 Dec (visual accuracy, and mass kept), 10 Dec (slow churn inside a cloud). None of the findings below conflicts with those rulings.

### Findings

1. **[blocking] The dust has no weight, and every pour is warm.** `dustplume.rs:109` passes `settle = 0.0` to `feed`, so `plume.rs:641` sets the weight to 3.5 × 0 = 0. Every pour also carries heat: 0.15 by default (`dustplume.rs:51`), and 1.2 for the vent (`drones.rs:2059`), the crater boil (`cine.rs:719`) and the dart's hole (`fissure.rs:585`). With that heat, `plume.rs:674` lifts it at about 13 × 0.15 ≈ 2 m/s², or 15.6 m/s² when hot. Neither the vent nor the boil checks `vn.nuclear`, so the conventional charge's gas gets the nuclear heat.
   - Measured on the buried run (`bur-1-gif-frames`, 1.5 m/px, ground over the charge at y≈573): the cloud top is at 57 m at 2 s, 92 m at 4 s, 120 m at 8 s, 142 m at 12 s and 156 m at 15 s. It never sinks. The painted run reached 144 m at 2 s and had settled to 96 m by 12 s.
   - Measured on the fissure (`fis-1-frames`, 0.6 m/px, ground y≈572): cold crack dust is at 49 m at 5.2 s, 82 m at 10 s and 101 m at 14 s, a steady climb of about 4.5 m/s.
   - What should happen: ground dust thrown up by spall and by the cracks is at air temperature and laden with rock, so it is heavier than air. Its coarse part falls back within seconds; grains of 0.2 to 1 mm settle at about 1 to 5 m/s. Only the fine part stays up and drifts on the wind. A shallow cratering shot's column is fastest at the start and then falls back into the base surge (Glasstone and Dolan 1977, ch. II, underground bursts; the game's own `docs/explosion-rules.md:378-385`).
   - Fix: set `settle` to about 1. Give spall, skirt and crack dust heat 0. Give a conventional charge's vent gas about 0.2 to 0.3, and keep 1.2 for nuclear only.

2. **[major] The cloud's height is fixed by constants, not by the yield.** With heat 1.2, drag 0.9 and `COOL_S` 9 s, the buoyant climb is about 13 × 1.2 / 0.9 × 9 ≈ 156 m. That is exactly the 156 m measured, and it would be the same at 10 kt or 10 Mt. Only the vent's push (w/0.9 m extra, with w = size/t_burst) grows with yield. The eddy size (60 m) and billow size (40 m) are also fixed (`dustplume.rs:110-112`). All of these should scale with the blast.

3. **[major] The cloud is deleted in mid-air on a timer that is not on the lever.** `AFTER_S = 18` and `fade` (`dustplume.rs:22`, `:113`) wipe out what is left in 3.6 s. Measured: the column top is still 90 m up at 21 s and gone at 24 s. The painted cloud lasted to 32-40 s. The surface cloud's life is scaled by `smoke_life` (`cine.rs:177-188`); this one is not. Real dust leaves in two ways: the coarse part settles (finding 1) and the fine part drifts downwind and thins. It never vanishes where it hangs. The fissure's dust bank is gone the same way between 14 s (100 m up) and 20 s. Fix: put the life on `smoke_life` and let `disperse` thin it; drop the fade to zero.

4. **[major] The base surge stops at an invisible box.** In both runs a flat-bottomed slab of surge dust ends in a straight vertical cut about 225 m from the blast. Its tip floats about 52 m over a slope of about 20°: at 27 s its underside is at y≈595 over ground at y≈630. A density current would run down that slope. The surge grid is a box (`flow.rs:91-92`: −0.35 r below, ±1.15 r to the sides), and `fluid.rs:57` reads anything outside it as nothing, so dust crossing the box edge is deleted. With surge reach = 4 crater radii, a crater about 39 m in radius gives 1.15 r ≈ 225 m, which matches the cut. Confidence is medium, since this rests on an inferred crater radius. The fluid drawing's hard edge (cut below 0.14, opacity in quarter steps) makes the cut a sharp line. Fix: grow the box down the slope, or hold the dust at its edge instead of deleting it.

5. **[minor] Light now passes through rock.** `plume.rs:1481` makes a solid cell dim light like smoke of density 1: kx = 10/240 per cell, so one cell of rock passes 96%, 60 m of rock passes 66%, and it takes about 25 cells (150 m) to halve it. Rock is opaque. The tree that caused the change should be handled as a plant canopy that lets through roughly 10 to 30% of the light, with rock kept at zero. Not shown in the films.

### Challenge
Use the settling the plume already has instead of a fade. Pour two parts: a coarse load (`settle` ≈ 1, falling at a few m/s) and a fine one (settling slowly, carried on `smoke_wind`). Set heat by kind: nuclear hot, conventional warm, ground dust cold. The column would then shoot up, slump and spread out as a surge, and leave a haze drifting downwind. That is the real sequence of a cratering shot, and it scales with yield through the pours' own speeds. The fade, the 18 s timer and the rising cold dust would all go, and the change is a few numbers, not new code.

### What I'd need to see
- The fluid sheet's frames from 4 s to 40 s (`out/crit7/bur-fluid-frames/shot-004.00.png` and later) are 1×1 blank images. I used the GIF run instead.
- A buried shot at 10 Mt with the fluid on, to check finding 2.
- An overlay of the surge grid's box, to confirm finding 4.
- A frame of dust under an overhang, for finding 5.

### Confidence
High on findings 1 and 3: the code and the measured heights agree. Medium on 2, which comes from the formula and was measured at one yield only. Medium on 4, which is inferred from the box's geometry. Low on 5, which is not seen on screen.
