@echo off
rem Draws today's haulers and the redesign options side by side (the machine viewer) and opens the picture:
rem   today; option 1 (today's shape, the storage ships' light and dark); option 2 (the redesign,
rem   the game's default); option 3 (the redesign, organs 1.3x bigger).
rem Top of each: six designs close up (0.1 m a pixel); middle: turning; bottom: zoomed out (0.4 and 1.5).
cd /d "%~dp0game"
echo Building the machine viewer...
cargo build --release --ignore-rust-version --bin machineview
cd /d "%~dp0"
python tools\art\hauler_options.py
start "" "%~dp0out\hauler-options.png"
