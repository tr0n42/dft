@echo off
rem The machine previewer: a face-on hauler's block model you can turn with the mouse, and under it
rem the sprite sheet the game draws it with. Opens in your browser. Regenerate there rereads
rem data\machines.toml (change a number in Notepad, save, press Regenerate); New seed makes new designs.
rem Close this window to stop. (The old picture sheets: machineview.exe without --serve.)
cd /d "%~dp0game"
echo Building the machine previewer (the first time takes a minute)...
cargo build --release --ignore-rust-version --bin machineview
if errorlevel 1 (
  echo.
  echo The build failed. If a machine viewer window is still open, close it and run this again.
  pause
  exit /b
)
start "" "http://127.0.0.1:8765/"
"%~dp0game\target\release\machineview.exe" --serve
pause
