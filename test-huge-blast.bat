@echo off
rem Test blasts up to 1 Gt (29 Nov), on the Dev planet made 30 km across so
rem the biggest fit (fog of war off). The same panel as test-big-blast.bat
rem at the bottom right: drag the slider for the yield (10 kt to 1 Gt, or
rem type "500 mt", "1 gt"), pick buried, on the ground or in the air, and
rem the kind of charge, and press DETONATE. It counts down from five while
rem the view flies to a spot within 1 km, and the charge goes off there.
rem The view is as far out as the ground is moved cell by cell (2 m a
rem pixel); scroll further out to see a 1 Gt blast whole (out there it is
rem worked out more roughly). The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet --radius-km 30 --no-fog --view 0,30100,2.0 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
