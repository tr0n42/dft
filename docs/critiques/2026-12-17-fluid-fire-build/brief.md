Subject: Fire as a fluid, stage 1 (the medium), and the Accumulator's fire on it (build)

How real it is: the fluid fire medium serves all kinds; the uses filmed here are the Accumulator's (an
"Invented device" by docs/destructive-toybox.md "How real each kind is": "the swarm's machines
(cutters, haulers and every other bot: made-up machines mining real ground; 13 Dec)": "Science for the
chemistry and the ground. Spectacle for the device") and its kinetic landing ("kinetic strike": Real).
At every grade art decides how it is drawn.

What it is meant to do (quoted, not summarised):
> "now would be a good time to design fire as a fluid system in the game in general, allowing it to be
> used in explosion types, etc. we have placeholder fire as particles but I blieve it can be integrated
> with the fluid system like smoke to be unified from an FX standpoint. then we can apply it to the
> accumulator as well as the harvesters and other explosions"
(Benjamin, 17 Dec)
> "The conventional burner should be a grimy, dripping flaming mess."
(Benjamin, 17 Dec, on the furnace Accumulator)
> "It'll fall from orbit, making the heat shield hot and incandescent. When it lands, hit the ground with
> an appropriate kinetic impact (already modeled), blasting away material and disintegrating the heat
> plate enclosure."
(Benjamin, 17 Dec, on the Accumulator's delivery)
The design as revised after the design-stage review: docs/design/fluid-fire.md, the section "Revised
after the review (17 Dec 2026)". The direction: docs/art-direction/2026-12-17-fluid-fire/direction.md.

Code: git diff ec7be98..2c7eb8c (one commit, 2c7eb8c); files: game/src/shaders/smoke.wgsl (fuel and its
rate carried, burning, cooling), game/src/shaders/smoke_draw.wgsl (the drawing of fire),
game/src/shaders/smoke_remap.wgsl, game/src/smoke/mod.rs, game/src/smoke/gpu.rs, game/src/smoke/pour.rs
(`fire`), game/src/energy_art.rs (FirePuff; the furnace's stack flames, the entry's wake, the impact
fireball), game/src/accumulator.rs (pouring them), src/units/kinetic.rs (the impact crater's flow
stepped every few ticks by its size).

Evidence (all in out/critic-tmp/2026-12-17-fluid-fire-build/):
- entry.gif: the furnace Accumulator's landing, game time 12.5 to 23.5 s, real speed, 15 frames a
  second, 640 wide (the film is 1280 x 720 at 0.9 m a pixel, so the GIF is at 1.8 m a pixel).
  Time zero is the game's start; the package falls from 28 km at 2 km/s and hits the ground at about
  14.0 s. entry-sheet.png: 12 frames, 13.2 to 23.5 s, each at 640 wide (1.8 m a pixel).
  entry-index.csv: every frame's game time and how long it took to make (frame_ms).
- furnace-flames.gif: the same machine walking, game time 88 to 96 s, real speed, 15 frames a second,
  640 wide; the view at 0.6 m a pixel (the GIF 1.2 m a pixel). Its furnace burns once fed (from about
  85 s). furnace-sheet.png: 8 frames, 88 to 96 s, 640 wide each.
- frames/: full-size 1280 x 720 frames: t+000013.483 (falling), 014.217, 014.483 (the hit), 015.017,
  015.683, 017.017, 019.483 (all at 0.9 m a pixel); t+000088.983, 090.983, 092.983, 094.983 (furnace
  flames, 0.6 m a pixel).
- Body: the dev planet at 25 km radius (pull about 0.024 m/s2), with air. Spectacle lever at its
  default (0.35). Landing: a package of about 800 t at 2 km/s, density 300 kg/m3, its mass chosen for a
  280 m transient crater. Device tier 0 (the furnace).
- Fire sources as poured (game/src/energy_art.rs): the wake, 4 a frame along the frame's path, 20 m
  across, fuel 0.006 kg/m3, burn rate 2.5 /s, 1,900 K over the air, soot 0.0008 kg/m3; the impact
  fireball, 5 sources for 0.5 s round the ground's top over its foot, 50 m across, fuel 0.015, burn
  1.5 /s, 2,600 to 3,200 K over the air, dust 0.01, moving out along the ground at 90 m/s; the stacks,
  2 to 3.5 m across, fuel 0.015 to 0.06, burn 4 /s, 900 K over the air, rising 9 to 14 m/s.
- Frame times (frame_ms, this machine: RTX 3080): before the hit 17 ms; 14 to 15 s about 31 ms
  (one frame 216 ms at the hit); 15 to 24 s 27 to 34 ms; with the fire switched off
  (fire_pour_k=0) the same. The smoke module's own GPU time (DFT_SMOKETIME): at most 6.7 ms a frame.
  The simulation's crater flow: 0.15 s a game second (it was 1.2 before it was stepped by its size).
- (The view is a cross-section: a slice through the planet, so the rock under the surface line is
  drawn. Sky is at the top.)

Scope: new and under review: the fluid fire medium (fuel, burning, the flame-temperature hold, the
quench of cooled fuel, soot cooling) and its drawing (the two states, steps, seams, plates); its first
uses (the entry's wake, the impact fireball, the furnace's stack flames); the crater flow's stepping.
Not under review: the Accumulator's body, legs and devices; the smoke module apart from fire.
