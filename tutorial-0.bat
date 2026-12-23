@echo off
rem Tutorial 0, the first meal: a 1 km rubble asteroid with an iron core at its middle, alone
rem (play.bat plays it as the start of the whole game loop).
rem The swarm arrives small, with a furnace ship for power (no Accumulator on a rock this
rem small), builds its first cargo ship and energy barge, and eats its way to the core.
rem The run ends when the iron core is harvested.
rem Your only choice is the weights in the Run tree panel (bottom left): where research goes.
rem Its economy is data\scenarios\tutorial-0.toml (stored lever options and weight plans there).
rem To play a stored option, e.g. the recommended weight plan, set it first:
rem    set DFT_OPTIONS=recommended
rem Controls as run-game.bat: drag to pan, the wheel zooms, Home shows the whole body,
rem Space pauses, 1-8 pick a speed.
cd /d "%~dp0game"
cargo run --release -- --size 1280x720 --body tutorial-0-1km %*
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
