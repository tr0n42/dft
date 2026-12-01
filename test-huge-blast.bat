@echo off
rem Test blasts up to 10 Gt (1 Dec), on the Dev planet made 30 km in radius
rem so the biggest fit (fog of war off). The same panel as
rem test-big-blast.bat at the bottom right: drag the slider for the yield
rem (10 kt to 10 Gt, or type "500 mt", "1 gt", "10 gt"), pick buried, on the
rem ground or in the air, and the kind of charge, and press DETONATE. It
rem counts down from five (longer past 1 Gt: ten at 10 Gt; its crater is
rem worked out during the countdown, so it goes off on time) while the
rem view flies to a spot within 1 km and
rem zooms out to suit the yield, and the charge goes off there. Up to 100 Mt
rem the view stays at 2 m a pixel, where ground moves cell by cell; past
rem that it zooms further out, where ground moves in blocks about a pixel
rem across (thrown, falling, caving in), so a 1 Gt or 10 Gt blast can be
rem watched whole. Scroll in or out at any time. The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet --radius-km 30 --no-fog --view 0,30100,2.0 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
