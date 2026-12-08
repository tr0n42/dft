@echo off
rem Sapper test (7 Dec): the Dev planet made 30 km in radius so big charges
rem fit, fog of war off, looking at a wooded hill. Bottom left, the "Watch a
rem unit" panel: set "Sapper yield" (drag it, or click the number and type
rem "50 kt", "2 mt"; 1 kt to 100 Mt), move the view over the ground you want
rem blown up, and press Sapper. One drops in over the middle of the screen
rem and the camera follows it: it lands, crawls or drills down to its
rem yield's depth (46 m times the cube root of the kt: 99 m at 10 kt, 460 m
rem at 1 Mt; less if it hits water), arms (its light blinking faster) and
rem goes off. Bigger charges take longer to drill: 1-8 change the game
rem speed. Drag the view to let go of it. Press Sapper again for another.
rem The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet --radius-km 30 --no-fog --view -2500,30330,1.0 --units sapper
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
