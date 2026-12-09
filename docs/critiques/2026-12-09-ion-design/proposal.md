# Proposal: the ion cannon (9 Dec 2026)

## What Benjamin asked for

> "work on the ion cannon. I want to see it as something that strikes the
> earth, burrows into it, and melts the sidewalls while also vaporizing a lot
> of material. I don't mind if we lose mass here, but I think it would be
> best to try to conserve as much as possible. I like the idea of melting and
> turning into glass, obsidian, and other stuff, changing the material itself
> on the sidewalls as it burrows into a planet. I also think that we should
> allow it to come in at different angles other than straight up and down."
> (Benjamin, 9 Dec 2026)

The toybox row: docs/destructive-toybox.md, "Ion cannon" (grade: real
physics, never built).

## How it works (the simulation)

1. **Called in** on a point (as a kinetic strike is: `Sim::kinetic_call`'s
   pattern), with its settings: power P (GW, 1 GW to 10 TW), beam width w
   (m, 1 to 20), time on target T (s), angle over the level θ (10° to 90°)
   and heading (which way along the ground it leans). It comes on after a
   short lead, so the screen can show it arriving.
2. **Burrowing.** Each tick the beam's energy P·dt goes into the rock at the
   bottom of its shaft, the face across the beam's width. The cells there
   are taken out at the rate the energy can vaporise them: about
   E_v = ρ (c ΔT + L_melt + L_vap), some 10 to 14 MJ/kg of rock, 30 GJ a
   cubic metre. A beam w across bores at P / (E_v · π w² / 4) m/s (it is a
   round beam; the game shows a slice through it). 1 TW over 4 m bores about
   2.6 m/s. The shaft runs along the beam's way, at its angle.
3. **What happens to what it takes out (conserving as much as it can).**
   - Most of it (about 85%) goes up the shaft as a jet of rock vapour and
     melt droplets, glowing, out of the mouth and up; it cools as it rises
     and spreads, and comes down round the hole as beads of the rock's glass
     (loose, glassy rubble), as tektites and impact spherules do.
   - The rest (about 15%, the vapour that goes too high to come back) is
     lost, booked as vented, as Benjamin allows.
4. **The sidewalls.** A lining round the shaft, about a quarter of the
   beam's width plus a metre thick, melts as the beam passes: each cell
   there changes into the glass of the rock it was (same density, same
   makeup, so no mass is made or lost), drawn glowing (molten) and cooling
   over seconds to its glass colour. Past it, a thinner ring is cracked by
   the heat (crazed rock).
5. **Glasses.** For each rock in the material table the game makes its glass
   twin when it loads: same density and composition, glassy and dark.
   Silica-rich rock (granite, sandstone, quartzite, rhyolite...) becomes
   **obsidian** (black, glossy); basaltic and other dark rock becomes
   **tachylite** (basaltic glass, black-brown); others "fused <rock>"
   (limestone and other carbonates: their CO2 would leave, so they become
   quicklime-glass with the gas booked as vented, or are left to their own
   rule). Ice turns to water and steam. Metal ores become slag. The
   eyedropper names them.
6. **Angles.** At 90° it bores straight down; at a slant the shaft runs at
   that angle, and its mouth is an elongated scar with the splash leaning
   downrange.
7. **No shock front:** it is steady, not a blast. When the time on target
   ends the beam goes out; the shaft's lining glows, then cools.

## How it looks (the screen)

- The beam: a column of blue-white blocks from the top of the sky to the
  shaft's bottom along its way, an ionised sheath round it a few times its
  width, flickering in brightness steps (no blinking: stepped), lighting the
  ground through the one lighting engine.
- At its foot: a white-hot glow, rock vapour boiling out of the mouth as a
  glowing cloud (look::cloud, a new ION or PLASMA-like palette for the beam,
  FIRE for the hot rock vapour), droplets raining back as glass.
- The lining: molten (MELT look, glowing), cooling to the glass's colour.
- On the spectacle lever: beam brightness and sheath width, plume size,
  droplet count.

## Tests

- Mass: what is taken out = beads landed + vented (booked), the ledger
  balances.
- The shaft's depth after T s against P / (E_v π w²/4) · T.
- Lining cells are glass twins of their rock, same density.
