@echo off
rem The machine viewer: every machine's block model you can turn with the mouse, its sprite
rem sheet, and its animation playing live (the Accumulator walked by the game's own rules), with
rem a recorder that saves a smooth GIF (out\viewer-recordings). It opens in a window of its own;
rem close that window and the viewer stops by itself.
rem Regenerate rereads data\machines.toml (change a number in Notepad, save, press Regenerate).
cd /d "%~dp0game"
echo Building the machine viewer and the game (the first time takes a few minutes)...
cargo build --release --ignore-rust-version --bin machineview --bin dark-forest
if errorlevel 1 (
  echo.
  echo The build failed. If a machine viewer window is still open, close it and run this again.
  pause
  exit /b
)
start "" "%~dp0game\target\release\machineview.exe" --app
