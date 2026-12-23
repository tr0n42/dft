@echo off
rem The home base, straight away, to look at it (Benjamin, 23 Dec 2026).
rem With a playthrough under way (saves\master-swarm.toml), its city; with none yet, a SAMPLE BOOK
rem of three made-up runs (never saved), so every work and page has something to show.
rem Hover a work, click it; Esc goes back. Sending a body from the Survey array here plays it as
rem play.bat does (with the sample book, nothing is saved).
cd /d "%~dp0game"
cargo run --release -- --size 1280x720 --home %*
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
