# Response: the spotter drone, round two (10 Dec)

All in game/src/units.rs (`spotters`, rewritten), ion.rs and kinetic.rs `targets`.

## Art
1. **The ring is an outline half-circle in the rock** (blocking): accepted. The arc in the rock is gone. The mark is now the ground's own skin: its top four blocks tinted in the swarm's colour, each block deeper weaker (1, 3/4, 1/2, 1/4), dithered block by block. Each ring is a run of the surface skin, 8 to 20 m long, either side of the spot, racing out along the real terrain. The ground within the mark's reach is tinted faintly (0.22) while it is on. The light at the ring heads (`fx::emit`) is kept.
2. **Quarter-step jumps across the whole ring**: accepted. The opacity is continuous: each ring eases in over its first 8% and fades with the square root of its life left, and `alpha_dither` takes the continuous value.
3. **Hull rotated off the grid; soft edges**: accepted. There is no lean rotation any more: the lean is a shear of whole blocks row by row, and the jolt is a shift of position. The drone is put down on whole pixels. Its frame turns only with the planet's up, as every unit's does; whether that softens edges house-wide is left to the house (noted in HANDOFF.md).
4. **The iris doesn't read as an eye**: accepted. It is 7 by 5 in stepped rings: a bright core, a middle ring and a dark rim, all in the swarm's colour, masked to the socket. The pupil is one block while looking and a three-block slit while locked.
5. **The laser's uneven knots**: accepted. It is walked cell by cell on the ground's grid, one axis at a time toward the line, and starts under the tendrils.
6. **The double-painted band**: gone with 1.

**Challenge (the ground's skin as the mark)**: taken. That is the mark now.

## Cinematic
1. **The tempo slows toward the hit** (blocking): accepted. Rings are born back from the moment of the hit, so one is born on it. The period runs from 0.5 s at the lock to 0.08 s at the hit, and each ring lives 2.5 periods.
2. **Closing in versus "rapidly expanding"**: accepted. The rings expand from the spot, as Benjamin's words say. A closing countdown stays a choice for him (noted for him in the dev log).
3. **The eye surveys too briefly**: accepted. It looks about from 0.3 s into its dive, so for about 2 s before the lock. Where it looks, the ground's skin is tinted (8 m) and lit.
4. **Menace at play zoom**: accepted in part. The eye's veins kindle in the swarm's colour as it locks, and the iris and telltales flare. Eyelids opening on arrival are deferred.
5. **No beat on arrival** (a vapour ring): deferred to the spectacle lever (`spotter_arrival`), noted in HANDOFF.md.
6. **Nothing at the hit**: accepted. On the hit the telltales flash, the iris flares and the pupil opens, for 0.35 s.
7. **Leaves without a beat**: accepted. Its last 0.8 s on station is a look back at the spot.
8. **A thin laser**: left to art; art found it fits.

**Lever parts**: deferred, as in round one.
**Challenge (one clock; the beam continuing the beat)**: the rings, the spot's flare and the hit are on one clock now. Tying the final interval to the beam's pulse is deferred.

## Accuracy
1. **Height from the ground under the drone**: accepted. The hover is now measured from the spot's ground: radius = max(spot + d·tan(elev), ground under it + 60 m).
2. **Inside the ion's spray**: accepted. Each weapon sets its hover (`elev_deg`, `dist_m`). For the ion, 78° (above the spray's 70°), at 0.4 of the reach along the ground (at least 100 m + 2 widths). For the kinetic strike, 60°, at 1.1 reaches (at least 160 m).
3. **The shock arrives late and pushes sideways**: accepted. It arrives at the slant range ÷ 700 m/s (about 0.5 s for 1 kt at 360 m) and pushes along the line from the spot.
4. **The ion rocks nothing**: accepted. A knock on the first contact and a smaller one every pulse (`shock_m` 3 m, `pulse_s` the beam's period). The toybox doc's "no shock front" line is left for Benjamin's eye.
5. **Smoke never stops the kinetic laser**: noted. The kinetic laser goes off 0.3 s after the hit, before the dust rises, so the miss doesn't show. The plume lookup by the drone's own id is kept for beams.
6. **The fixed 4 s lead**: deferred to Benjamin (game feel), as in round one.
7. **The half-dome in rock**: gone (art 1).
8. **Mach 1.6 dive**: deferred to spectacle (`spotter_arrival`).

**Challenge (the mark as a forecast of the crater)**: partly. The kinetic rings now run out to 0.64 of the reach, about the crater's rim by the critic's own sums for 1 kt. Showing the sim's own crater, worked out during the lead, is deferred (HANDOFF.md).
