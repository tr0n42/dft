@echo off
rem The Dark Forest Theory, cruising (Benjamin, 31 Dec 2026: "a "self play" AI that lets the
rem player just cruise and enjoy watching the game happen while the CPU plays the game itself").
rem The whole game loop, as play.bat, with every AI module on:
rem   the run tree: the swarm sets its own priorities (AUTO ON, top right of the tree page, Tab);
rem   at home: the swarm buys at the Forge and picks its prey (AUTO ON, top right of the city).
rem Click either AUTO to take that choice back; a click on the tree's branches takes it back too.
rem Same book as play.bat (saves\master-swarm.toml).
set DFT_CRUISE=1
cd /d "%~dp0game"
cargo run --release -- --size 1280x720 --campaign %*
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
