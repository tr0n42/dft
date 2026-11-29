@echo off
rem Pouring up close (29 Nov): a smaller collapse (300 m wide, 60 m tall,
rem 60 m down) under the middle of the view, at about two pixels a metre, so
rem you can watch the ground pour: the loose columns fall as strips, land,
rem splash, and run down the heap like a thick liquid before they settle.
rem 32 game seconds in. The Dev planet, fog of war off. The first build is
rem slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet --no-fog --view 0,4990,0.5 --test-collapse 300,60,60
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
