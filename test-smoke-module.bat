@echo off
rem The new smoke module (11 Dec): one simulated air for all smoke, on the
rem graphics card, that every blast, blast front, plume and flying drone
rem acts on. Since 12 Dec it is the only smoke in the game (every game
rem has it). On the Dev planet made 30 km in radius, with Earth's pull.
rem A panel at the bottom right: pick a Kind, "On the ground", set its Yield
rem (drag it, or click the number and type "1 kt", "10 kt", "1 Mt") and press
rem DETONATE (or B). It counts down from five and goes off on the ground
rem under the middle of the screen. Set off a second one a few hundred metres
rem away while the first one's cloud stands: its blast front shoves the first
rem cloud away, and the two clouds join into one. Scroll out to watch a
rem cloud rise.
rem F1, tuning: "spectacle_smoke_shove" moves how hard blasts push smoke
rem (1 = the reaction approved on 12 Dec, 0.35 real); "spectacle" is the
rem lever (0 real, 1 a movie's).
rem 12 Dec: all blasts share one air; a cloud stays while it rises or is
rem stirred, then fades evenly about 40 s after it has gone quiet; clouds take the colour of the ground they came off; burning
rem trees smoke. test-smoke-sea.bat sets one off on the sea instead.
rem The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet-earth-g --radius-km 30 --no-fog --view -2300,30700,2.0 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
