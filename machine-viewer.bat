@echo off
rem The machine viewer: the swarm's generated machines (cutters, haulers) drawn with the game's own code.
rem Opens a page in your browser that refreshes by itself. Change a number in data\machines.toml,
rem save it, and the pictures are drawn again within a second or two. Close this window to stop.
cd /d "%~dp0game"
echo Building the machine viewer (the first time takes a minute)...
cargo build --release --ignore-rust-version --bin machineview
if errorlevel 1 (
  pause
  exit /b
)
if not exist "%~dp0out\machines" mkdir "%~dp0out\machines"
copy /y "%~dp0tools\art\machine-viewer.html" "%~dp0out\machines\view.html" > nul
start "" "%~dp0out\machines\view.html"
echo Watching data\machines.toml. Leave this window open; close it to stop.
"%~dp0game\target\release\machineview.exe" --watch
