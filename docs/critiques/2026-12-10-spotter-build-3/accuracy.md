## Accuracy critic: the spotter drone (build)

**Verdict:** pass with changes. The geometry over the kinetic strike holds up against the sums. But the laser goes through solid foliage, the drone's hover over the ion beam sits inside where a rising plume would spread, and the shock jolt moves the drone faster than the air that pushes it.

**Grade:** an invented device delivering a strike graded real (kinetic) and one graded real physics, never built (ion). I lead on what the laser and the mark do with the world, and on what the real blasts do to the drone: shock, ejecta, plume, timing. I defer on the drone's own flight (a 550 m/s dive, braking at about 100 g), its 27 m size and its look.

**What works:** I checked these and they hold.
- **Kinetic hover:** the hover point is (160, 343) m from the spot. No 45° ejecta trajectory launched from inside the crater (radius about 62 m) can reach it.
- **Approach angle:** the drone is 20° off the rod's line, which matches the 20° safety zone in laser-designation doctrine ([JP 3-09.1](https://wayback.archive.org/web/20090322155210/http:/www.dtic.mil/doctrine/jel/new_pubs/jp3_09_1.pdf)).
- **Shock arrival:** at 378/700 = 0.54 s it agrees with the roughly 0.4 to 0.6 s that blast scaling gives.
- **Rod speed:** the rod crosses the frame between -0.3 and +0.1 s, which is right for 10 km/s.
- **Smoke:** the laser stops at thick smoke.

### Findings
1. [major] **The laser passes through a tree crown and a branch.** In rings-frames/shot--00.53.png (0.4 m a pixel, cropped at x 520-660, y 330-470), the green line runs straight over about 5 m of canopy and a branch and lights the ground behind them. units.rs:2037 stops the beam only at `solid` rock or plume density, and `clear` (units.rs:1725) tests only rock when choosing the hover. A designator needs line of sight: leaves block it. End the beam at the first plant cell with a lit spot there, and add plants to `clear` so the drone picks a side with an open line.

2. [major, not yet shown] **Over the ion beam, the drone hovers inside the cone of the rising plume.** It sits at 78° elevation, 112 m from the axis and 527 m up, so 12° off the beam (ion.rs:222). Per pulse the beam puts 0.9 × 36 TW × 0.4 s = 14 TJ (3.4 kt) into the ground, 86 kt over 20 s. That makes a strong buoyant plume.
   - A steady plume spreads as a cone of about 7° half-angle (Morton, Taylor & Turner 1956: b = 1.2αz with α ≈ 0.1).
   - Its rising cap spreads wider, radius about 0.25z, so about 14° (Scorer 1957, thermals).
   - At 527 m the cap is about 130 m across its radius, against the drone's 112 m, so the cap would pass over the drone. Benjamin asked that it stay out of "whatever blast it's calling in".
   - Steep spray is the other limit: spray thrown at 70° reaches 527 m height only about 190 m out, so the drone must stay steeper than 70°. Between the two, the clear window is 70° to 73°. **72° at d ≈ 170 m** (height about 523 m) clears both.

3. [minor] **The shock jolt is too fast, and it springs back.** units.rs:1819 sets 8 m × e^(-q/0.5) × sin(18q). That gives a peak speed of 8 × 18 = 144 m/s, and a swing back to -4.7 m toward the spot at 0.26 s.
   - By Collins, Melosh & Marcus (2005), 1 kt at 378 m gives a peak overpressure of about 45 kPa and a wind behind the shock of about 92 m/s. The drone can't move faster than that wind, so the amplitude must be 5 m or less at this frequency.
   - A blast's negative phase is weak and slow, not an equal swing back.
   - Better: A × (q/τ) × e^(1-q/τ) with τ ≈ 0.15 s and A ≈ 2-3 m, then an inward lobe of at most 0.25A.
   - The ion's knock per pulse is 1.05 m against the kinetic's 8 m. Yet each pulse, at a scaled distance of 545/3.4^(1/3) ≈ 361 m, carries as much blast as the 1 kt strike at 378 m, if its energy reaches the air. Either the pulse knocks should be comparable, or the beam's energy should visibly go elsewhere (medium-low confidence).

4. [minor] **The mark's radius doesn't match its stated source, and it scales wrongly with yield.** The comment at kinetic.rs:36 says the rings run "out to about the crater's rim, 64 m, Collins".
   - Collins' equation 21 for this rod (84 t, 2.0 m equivalent diameter, 10 km/s, 45°, ρ 19,300 into 2,500-2,750 kg/m³, g = 9.81) gives a transient crater radius of 60-62 m. The final rim is 1.25 times that, 75-77 m. So 64 m is the transient crater, not the rim.
   - The sim treats the rod as a buried charge, penetrating about 22 m. Teapot Ess (1.2 kt at 20 m depth) left a crater 91 m across, so about 46 m in radius.
   - The formula 60 + 40·kt^(1/3) carries a 60 m constant. At 1 t that makes the mark 3 times Collins' rim, and at 1 Mt only 0.63 of it.

5. [minor] **The laser starts 12-14 m below its emitter, in empty air.** units.rs:2029 starts it at `world(0.5, -21.0)`, but the emitter L is at w = -8 to -9. You can see the gap of about 118 pixels in close-arrive-frames/shot--01.00.png (0.12 m a pixel). Light has to start at its source. Start the beam at L and let the tendrils cover it where they cross.

6. [minor] **A game document is physically wrong.** docs/destructive-toybox.md:50 says an orbital strike "is on its way for seconds". From orbit it takes minutes: even a straight 10 km/s drop from 300 km takes 30 s. A 4 s lead (blast.rs:44) means the rod was 40 km out when the drone was called, so the drone can't be what called it. The pacing is fine for the screen; fix the wording.

### Challenge
Derive the mark and the hover from the crater the sim has already worked out, instead of from `reach`. Per toybox:50 and `count_s`, the crater is computed before impact. Rings drawn to that rim would always match the hole that opens. The hover distance could then be computed from that radius and the ejecta and plume cones in findings 2 and 4. That would replace three hand-set guesses (reach, mark_m, dist_m) with one number that is already correct for every yield, angle and body gravity.

### What I'd need to see
- The ion film from +2 to +25 s, wide, at 1 m a pixel, to see whether the drawn plume reaches the drone.
- The kinetic film out to about 10 s, to measure the final crater rim against the rings' 64 m.
- The rings and laser with the tree removed, or a hover over open ground.

### Confidence
Medium-high on findings 1, 3, 5 and 6 (pictures, code and standard scaling). Medium on finding 4 (it depends on the target density and on how the sim's crater turns out). Medium-low on finding 2 (plume physics, not yet on film).
