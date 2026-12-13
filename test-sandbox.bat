@echo off
rem The test sandbox: every weapon, the smoke, and the ground units in one
rem place (13 Dec; replaces test-huge-blast, test-ion-cannon, test-smoke-module,
rem test-smoke-sea, test-sapper and run-dev-planet). The Dev planet made 30 km
rem in radius so the biggest blasts fit, with Earth's pull, fog of war off.
rem
rem BLASTS (panel, bottom right): pick a Kind (nuclear, conventional,
rem kinetic, fissure, antimatter, ion cannon), buried / on the ground /
rem in the air, and drag the Yield (100 t to 10 Gt, or click the number and
rem type "1 kt", "500 mt", "10 gt"). Press DETONATE (or B): it counts down and
rem goes off under the middle of the screen; the view zooms out to suit the
rem yield. Scroll in or out at any time.
rem   Ion cannon: set Intensity, Thickness, Duration, angle, pulses and
rem   sweep. A spotter drone dives in first; the beam lands 5 s after
rem   DETONATE, bores in, lines its shaft with glass, and lightning strikes
rem   through its smoke.
rem SMOKE: every blast, fire and plume pours into one simulated air. Set off
rem a second blast near a standing cloud and its front shoves the cloud.
rem Clouds take the colour of the ground blasted. The sea is about 6 km to
rem the left (A or the left arrow, or scroll out): a blast there makes
rem white steam.
rem UNITS (panel, bottom left, "Watch a unit"): Sapper (set its yield first),
rem Tunneler, Heat sink, Forester, Abductor. One is made under the middle of
rem the screen and the camera follows it; drag to let go.
rem
rem F1 > tuning: "spectacle" (0 real, 1 a movie's) and the smoke settings.
rem The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --size 1280x720 --body dev-planet-earth-g --radius-km 30 --no-fog --view -2300,30700,2.0 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
