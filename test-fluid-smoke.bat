@echo off
rem The fluid smoke trial (10 Dec): an ordinary (TNT) blast's rising cloud
rem drawn with the ion cannon's fluid smoke instead of today's painted puffs.
rem This window has the trial switched on; every other game keeps the painted
rem cloud. On the Dev planet made 30 km in radius, with Earth's pull.
rem A panel at the bottom right: set Kind to "Conventional", pick "On the
rem ground", set its Yield (drag it, or click the number and type "100 t",
rem "1 kt", "10 kt") and press DETONATE (or B). It counts down from five and
rem goes off on the ground under the middle of the screen. Scroll out to watch the cloud rise (at 1 kt it
rem climbs about a kilometre): the soot and the ground's dust in one cloud, the
rem dust drawn up the stem and mixing into the soot, the cap rolling over as
rem it rises, then breaking into holes and fading.
rem To compare with today's look, run test-huge-blast.bat or any other game.
rem The first build is slow.
cd /d "%~dp0game"
set DFT_TUNE=fluid_smoke=1
cargo run --release -- --body dev-planet-earth-g --radius-km 30 --no-fog --view -2300,30700,2.0 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
