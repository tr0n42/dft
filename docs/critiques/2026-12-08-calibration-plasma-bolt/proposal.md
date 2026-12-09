# Plasma bolt: design proposal

A new kind for the destructive toybox (tier 3, orbital). An orbital platform
fires a magnetised plasma toroid at a spot a spotter has marked. It hits the
surface and dumps its energy there: a surface blast with no penetration.

## What happens

1. **The hit.** The toroid strikes the ground and gives up its energy in the
   top metre. Yields run from 0.1 kt to 1 Mt (the panel's slider).
2. **Scorch and melt.** The ground under the hit is scorched and melted: at
   1 kt a scorched crater 300 m across and 5 m deep, the bowl's floor a
   pool of melt 200 m across and 10 m deep, growing with the cube root of
   the yield. The melt glows and cools over a minute.
3. **Air blast.** A strong air blast, its reach scaling with the cube root
   of the yield as a surface burst's does (the existing air-blast code,
   with the plasma bolt's energy). It knocks over trees and throws loose
   ground, as the nuclear surface burst's does.
4. **Machines.** Drones and machines within the air blast's reach that are
   caught by the bolt's field are wrecked (no swarm-wide EMP: Benjamin,
   27 Nov).
5. **Cleaning up.** To keep the frame rate up at the biggest yields, the
   melt pool is removed from the world once it has cooled (its cells set
   to air), leaving the scorched bowl.

## How it looks

- **The flash:** a smooth white disc at the hit with a soft radial
  gradient glow round it, fading out over 0.2 s, and a thin bright outline
  ring for the shock front, growing outward.
- **The arcs:** electrical arcs crawl over the ground round the hit, drawn
  as thin 1-pixel anti-aliased lightning lines in electric cyan (#00FFFF).
- **Timing:** the whole event lasts 0.3 s: the flash, then the scorched
  ground is shown. The bolt coming in isn't drawn (it moves too fast to
  see). There is no cloud.
- It reuses the conventional surface blast's painter with a blue tint.

## On the spectacle lever

- `spectacle_flash`: the flash's brightness and size (×1 at 0, ×2 at 1).
- `spectacle_arcs`: how many arcs (none at 0, 40 at 1).

## Settings and upgrades

- Efficacy: energy (0.1 kt to 1 Mt); spread (focused or wide).
- Upgrades: accelerator energy, compression (focus), recharge.
