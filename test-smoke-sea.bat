@echo off
rem The smoke module on the sea (12 Dec): one simulated air for all smoke, on the
rem graphics card, that every blast, blast front, plume and flying drone
rem acts on. This window has it switched on; every other game keeps the old
rem smoke. On the Dev planet made 30 km in radius, with Earth's pull.
rem A panel at the bottom right: pick a Kind, "On the ground", set its Yield
rem (drag it, or click the number and type "1 kt", "10 kt", "1 Mt") and press
rem DETONATE (or B). It counts down from five and goes off on the ground
rem under the middle of the screen. Set off a second one a few hundred metres
rem away while the first one's cloud stands: its blast front shoves the first
rem cloud away, and the two clouds join into one. Scroll out to watch a
rem cloud rise.
rem 12 Dec: this one is on the body's sea (west of the usual hill): a blast
rem there makes a white steam cloud.
rem The first build is slow.
cd /d "%~dp0game"
set DFT_TUNE=fluid_smoke=1,smoke_v2=1
cargo run --release -- --body dev-planet-earth-g --radius-km 30 --no-fog --view -8270,28840,2.0 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
