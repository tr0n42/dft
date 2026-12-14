@echo off
rem Starts the game with the old cutters, each flown as a drone of its own,
rem in place of the statistical cutters that are now the game's own
rem (run-game.bat). For comparing the two. Everything else is the same.
cd /d "%~dp0game"
set DFT_SLOT_CUTTERS=0
cargo run --release -- --size 1280x720 %*
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
