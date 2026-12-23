@echo off
rem The Dark Forest Theory: the whole game loop (Benjamin, 23 Dec 2026).
rem The first meal (tutorial 0, the 1 km asteroid) if this is a new playthrough; then for ever:
rem   the core taken, the swarm comes home, breaks its ships down and leaves orbit;
rem   the pulse throws it to light speed (all its energy, a share of its mass) and the trip home
rem   plays in 8 seconds, the stardate counting up;
rem   the home base: the master swarm's city. Hover a work, click it:
rem     FORGE   upgrades (warp, pulse, a bigger starter swarm, a sharper survey)
rem     HOARD   every material brought home
rem     ARCHIVE the statistics of the playthrough
rem     WHEEL   the lottery (not yet)
rem     SURVEY ARRAY  three bodies to choose from: pick one, SEND, and the trip out plays,
rem             then the starter swarm arrives on it.
rem   Esc goes back from a page to the city.
rem Quit any time: at home it opens at home next time; mid-run it starts that body again (F9 loads
rem your last save of it). The book is saves\master-swarm.toml; delete it for a new playthrough.
rem In a run: Tab opens the upgrade tree, Space pauses, 1-8 pick a speed (8 is as fast as it goes).
cd /d "%~dp0game"
cargo run --release -- --size 1280x720 --campaign %*
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
