@echo off
rem The small start (29 Dec 2026): a 50 m pebble, generated, eaten by cutters alone.
rem No haulers, no cargo ship, no furnace, no upgrades: the cutters fly their own loads up to
rem the mother swarm, which sits over where it arrived and grows no wider than 40 m.
rem The run ends when the core is harvested (about 5 minutes).
rem Its economy is data\scenarios\pebble.toml; the pebbles are data\campaign.toml [pebble].
rem Another pebble: change "--pebble 1" below to "--pebble 1:3" (the fourth of rung 1), or a
rem bigger rung: "--pebble 2" (about 100 m) or "--pebble 3" (about 150 m).
rem Controls as run-game.bat: drag to pan, the wheel zooms, Space pauses, 1-8 pick a speed.
cd /d "%~dp0game"
cargo run --release -- --size 1280x720 --pebble 1 %*
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
