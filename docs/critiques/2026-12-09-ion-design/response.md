# Response to the ion cannon design reviews (9 Dec 2026)

Grade: real physics, never built. Science leads on energy, what melts, what
glass forms and how the shaft vents; the cinematic critic on the device (how
it arrives, fires and stops); the art critic on how all of it is drawn.

## The design as built (revised)

**Energy (accuracy 1, 6, 7, 8 — accepted).** Of the beam's power P, a share
η (the device's, default 0.9) reaches the ground; the rest heats the air
channel (drawn as the glowing column; a crack of thunder at switch-on).
Intensity I = ηP / (π w²/4). Below 10 MW/m² it can't boil the rock: the face
only melts to glass. Above, rock is taken out at f_v·E_v + (1−f_v)·E_melt a
kg (f_v = 0.3 vaporised, E_v ≈ 8 MJ/kg, E_melt ≈ 1.6 MJ/kg); ice and water
at about 3 MJ/kg, all to steam. The lining is paid for out of the same
energy: one cell thick at lever 0, thicker on the lever (`ion_lining`). Its
6 s glow is the game's MELT_COOL_S convention (accuracy 2).

**Where it goes (accuracy 3, 4 — accepted; cinematic 2 — accepted).** The
jet leaves along the shaft's own axis, back up the beam, not downrange. The
melt share flies as droplets that land round the mouth as beads of the
rock's glass. The vapour share, on a body with air, condenses and comes down
as fine glass beads too; on an airless body it escapes (booked as vented),
as the game's escape rule has it. Water and ice leave as steam (vented), a
geyser out of the mouth (cinematic 4).

**Too strong (accuracy 5 — accepted in part).** Above about 0.75 TW/m² the
vapour's pressure beats the rock: each pulse also spalls the shaft's walls,
thrown out with the jet. The full vented-pipe pressure model (the accuracy
challenge) is deferred.

**The device (cinematic 1, 5, 6 — accepted).** A precharge column for about
1 s; the beam's front drops from the sky to the ground in a few frames; first
contact flashes the surface to a crown and a ring of dust. It fires in
pulses (a duty cycle setting: period and share on; continuous at 1), each a
flash at the foot and a gout up the shaft. At the end the beam is pinched
off from the top, one last gout, the lining cools, glass beads rain.
Sweeping (cinematic 4): a sweep speed along the ground cuts a trench.

**Drawing (art — accepted).** A named ION palette (blue throughout, never
violet); the beam drawn as the kinetic trail is (a chain of puffs on the
world's grain, clipped by the ground), at least 3 blocks wide, white only at
its foot, at most three-quarters opaque in the air, crackling per block,
eased in and out by `envelope`. The shaft's light comes from its molten
lining and an emitter over the mouth. The glass twins are drawn through the
one GLASS look, as every weapon's glass is (art 2).

**Glass names (accuracy 9 — accepted in part).** Near-pure silica (sand,
quartzite) becomes silica glass (lechatelierite); granitic rock obsidian;
basaltic rock tachylite; carbonates get no glass (their cells vent, CO2).
Same density as the rock is the game's convention.

## Deferred

The vented-pipe pressure model; a melt pool draining to the bottom and
freezing as a plug (cinematic 6); MELT stepping down FIRE as it cools (art 3,
a change to every weapon); the melt light cap (art 4); shallow-angle roofs
caving in (cinematic 8); the lever parts beyond `ion_lining`, `ion_beam`,
`ion_plume`.
