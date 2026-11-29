@echo off
rem The physics moving ground in bulk, nothing going off (29 Nov): 32 game
rem seconds in, the ground under the middle of the view is hollowed out (a
rem cavity 2 km wide and 300 m tall, 400 m down) and everything over it is
rem made loose sand, which falls in; it pours as the rubble does (see
rem test-collapse-rubble.bat). The Dev planet at 20 km, fog of war off. The
rem first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet --radius-km 20 --no-fog --view 0,19900,2.0 --test-collapse 2000,300,400,sand
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
