@echo off
rem The galaxy viewer: the game's own sky, seen from anywhere in the galaxy.
rem Drag with the left mouse button to look round (it wraps all the way round), the wheel zooms.
rem Right-click to be put somewhere else: on the map (bottom right) exactly where you click,
rem anywhere else at a random place in the disc. A new sky takes about a second to make.
rem It opens in a window of its own; close that window and the viewer stops by itself.
cd /d "%~dp0game"
echo Building the galaxy viewer (the first time takes a few minutes)...
cargo build --release --ignore-rust-version --bin galaxyview
if errorlevel 1 (
  echo.
  echo The build failed. If a galaxy viewer window is still open, close it and run this again.
  pause
  exit /b
)
start "" "%~dp0game\target\release\galaxyview.exe"
