## Accuracy critic: the ion cannon (build)

**Verdict:** pass with changes. The energy books and the bore rate hold up, but what leaves the shaft (how fast, how high, which way) is wrong at lever 0, and the lever sits on the wrong side of reality for the spray.

**Grade:** real physics, never built. So I rule on what known physics settles: energy per kg, bore rate, recoil, plume rise, wall failure. The device itself is left to spectacle: the 90% ground share, the pulsing and the beam's look.

**What passes:** E_vap of 8 MJ/kg matches forsterite (1,186 kJ/mol from 298 K to boiling, about 8.4 MJ/kg). E_melt of 1.6 MJ/kg and steam at 3 MJ/kg are sound. The bore rate checks out against the cost model. Cost per metre: core 28.3 m² × 2700 kg/m³ × 3.52 MJ/kg = 2.7e11 J, plus lining 8.1e10 J. At 18 TW average that gives about 51 m/s. I measured 220 m at 5 s, 474 m at 10 s and 827 m at 19.2 s on v40.png (2 m/px), about 45 m/s. Mass: 1.5e-5 kg of 1.1e13 kg is off.

### Findings
1. [blocking] **The spray at lever 0 is 6 to 17 times too slow.** `ion_spray` has real = 0.5 (src/spectacle.rs:106) and JET_MPS = 70 (src/units/ion.rs:44), so droplets leave at 17 to 49 m/s at lever 0. Recoil sum at 1.27e12 W/m² (on): vapour flux 0.3 × I/3.52e6 = 1.1e5 kg/m²·s, at about 1 km/s, gives p ≈ 1e8 Pa. The mixture's exit speed is then p/ṁ ≈ 300 m/s. The code's own comment says "the vapour itself leaves at km/s". Consequences:
   - At 49 m/s a droplet can climb only 122 m (v²/2g), yet ion.rs:376 places every droplet at the mouth even from 900 m down.
   - The beads land as a 5 to 8 m blanket within about 150 m of the mouth (crop out/critic-tmp/accuracy-ion/shot-050.00_60.png).
   - The 40° mouth chokes (open axis 28 m against a face at 282 m).

   Fix: real anchor about 300 m/s. Delay each droplet's arrival by depth/v.
2. [major] **The plume is 13 to 20 times too low and defies buoyancy.** game/src/ion.rs:202 sets h = 40·√(E/1e12)·k, capped at 3 km, which gives 760 m at lever 0 after 20 s. The heat flux of about 1.2e13 W (vapour latent heat plus the air channel) gives H ≈ 8.2·Q^¼ ≈ 15 km (Morton, Taylor and Turner 1956; Wilson et al. 1978). Treated instead as a 77 kt thermal, Glasstone and Dolan Fig. 2.16 gives a top near 10 km. Separately, the sweep shows a straight brown column at about 30° still lying along the beam line at 40 s (sweep-frames/shot-040.00.png), and v40 shows the same at 25 s. A momentum jet bends upright within a few hundred metres, and leftover hot gas rises vertically. For the sweep, an open trench's plume leaves along the surface normal, not back up the beam: ablation plumes follow the target normal whatever the angle of incidence.
3. [major] **The lining is charged for 1 m of melt and moves with the lever.** ion.rs:307 charges a full cell's melt, which is 23% of the energy. A real glazed skin is millimetres: √(κt) = √(1e-6 × 20) ≈ 4.5 mm. The 6 s shaft would be about 30% deeper (about 370 m, not 287 m). And because `ion_lining` is sim = true and costs energy, raising the lever makes the shaft shallower. That breaks the lever's contract, which allows only bigger or brighter. Charge the skin at its real thickness and draw the extra thickness for free.
4. [major] **Spalling leaves a floating glass skin and makes free glass.**
   - At ion.rs:337, `j.carry_j >= 0.0` is always true, so spalling runs every tick, not once per pulse.
   - It removes cells 5 to 7 m off the axis (x = r+1+d) while the lining sits at 3.5 to 4.5 m. The result is holes behind an intact glass skin: the scattered black cells beside the shaft in out/critic-tmp/accuracy-ion/shot-050.00_300.png.
   - Line 369 turns the spalled rock into glass beads without paying 1.6 MJ/kg. That energy is unbudgeted.

   Fix: spall outward from the lining, and throw the spalled pieces as rock, not glass.
5. [minor] **The mouth doesn't flare.** A jet at about 100 MPa against zero confinement at the surface would widen the mouth into a funnel, as volcanic vents do. The mouth in shot-050.00 is 8 m wide with sharp edges. I'm not confident of the size: tens of metres.
6. [minor] **The air channel.** 10% of 36 TW over a 0.4 s pulse puts about 1.4e12 J into the air, roughly 1e8 J/m if spread over 10 km. That is about 1000 times lightning's 1e5 J/m. As a line charge it reaches 1 atm overpressure at r ≈ √(E′/p₀) ≈ 38 m. The game's contact ring is 7.6 m at lever 0 (ion.rs:238). [defers to spectacle on the 10% share; the blast follows from it]
7. [minor] **Glass density and blanket thickness.**
   - Glass is given the rock's density, but lechatelierite is 2.2 against quartz's 2.65.
   - The slice keeps all of a shaft's mass in the slice, so the bead blanket is about L/w, roughly 100 times, thicker than a real shaft's would be at 200 m.

### Challenge
Replace three ad hoc constants with one vent model: JET_MPS, BLOWOUT_W_M2 and the plume-height formula. From the intensity, compute the face pressure p ≈ ṁ_v·c and the exit speed u = p/ṁ. Compare p with the lithostatic load plus the tensile strength (10 to 30 MPa) at each depth; where p is greater, the walls spall and the mouth flares. Then feed the vapour's latent heat into the game's shared buoyant-thermal cloud, the one the other weapons already use. That gives one consistent account of spray, spall, mouth and plume, and each scales correctly with power and width.

### What I'd need to see
- v90 out to 120 s with a frame tall enough to show a km-scale plume.
- The 40° shaft's open axis while the beam is firing, not only afterwards.
- A per-tick count of spalled cells against core cells.

### Confidence
Medium-high on the sums (energy, lining, plume order of magnitude, the spall code). Medium on the exit speed: ±2× depending on the vapour temperature and on the extra energy that heats the vapour past boiling, which would also lower the bore rate.

Sources: [Davies et al. 2020, silicate melting and vaporization (forsterite 1,186 kJ/mol)](https://www.osti.gov/servlets/purl/1633890); [Impact-induced vaporization (arXiv 2502.04787)](https://arxiv.org/abs/2502.04787v1).
