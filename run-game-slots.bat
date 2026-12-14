@echo off
rem Starts the game with the statistical cutters ("slots") in place of the
rem cutters flown one by one: flocks send their cutters out in waves, they heat
rem up, burn fuel, wear out and die as numbers kept per flock, and new ones drop
rem from the mother swarm. Everything else is as run-game.bat (same controls).
rem Since 14 Dec they move by flock flow: one motion at every zoom, streams
rem as ropes, a coil round each hauler, no teleporting. The default game
rem (run-game.bat) still has the old cutters and their jumps.
rem Compare it with run-game.bat; when you're happy, slots can become the default.
cd /d "%~dp0game"
set DFT_SLOT_CUTTERS=1
cargo run --release -- --size 1280x720 %*
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
