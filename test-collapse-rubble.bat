@echo off
rem The physics moving ground in bulk, nothing going off (29 Nov): 32 game
rem seconds in, the ground under the middle of the view is hollowed out (a
rem cavity 2 km wide and 300 m tall, 400 m down) and everything over it is
rem made loose rubble, which falls in. Since the afternoon of 29 Nov it
rem pours: every column comes down at once as one strip, smoothly, its rock
rem beds kept, and lands; the tops splash off and run down the heap. The Dev
rem planet at 20 km, fog of war off. The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet --radius-km 20 --no-fog --view 0,19900,2.0 --test-collapse 2000,300,400
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
