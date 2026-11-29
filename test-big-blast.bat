@echo off
rem Test blasts on the Dev planet (fog of war off). A panel at the bottom
rem right: drag the slider for the yield (10 kt to 1 Gt), pick buried, on
rem the ground or in the air, nuclear or conventional, and press DETONATE.
rem It counts down from five while the view flies to a random spot within
rem 1 km that is out of sight, and the charge goes off there. Press it
rem again for another. Scroll to zoom out for the big ones (for 100 Mt and
rem up, test-huge-blast.bat has a bigger planet); dragging the
rem view during the countdown takes the camera back (the charge still
rem goes off). See docs/explosion-sequence.md. The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet --no-fog --view 0,5130,0.6 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
