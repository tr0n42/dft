@echo off
rem The performance stress bench (the 10-11 Dec performance sub-milestone):
rem sixteen scenes of massive change, one after another, each at real
rem speed in a small window in the top right corner (behind your other
rem windows; you can keep working): blasts from 1 kt to 10 Mt, salvos, three
rem ion beams, a fissure, 10 Mt seen close in, and a working swarm under
rem 1 Mt and 10 Mt. About 40 minutes. Each scene prints a line as it
rem finishes; at the end, a table of each scene before the work (10 Dec)
rem and now. Claude reads the same numbers from perf\stress2.csv.
rem   "fps low": the slowest second's frame rate (the screen caps it at 60).
rem   "whole frames": each frame as shown, the game's work, the drawing
rem   thread and the graphics card together; over 20 ms, a frame shown
rem   twice; over 33 ms, a visible hitch. "main p95": the game's own work
rem   in its slowest frames, ms (16.7 is the budget for 60 a second).
rem   "over": seconds with the game's own work over budget (not whole
rem   frames).
setlocal
cd /d "%~dp0game"
cargo build --release --ignore-rust-version
if errorlevel 1 (
  echo The build failed.
  pause
  exit /b 1
)
cd /d "%~dp0"
python tools\perf\stress.py --tag benjamin
echo.
echo Before the work (10 Dec) and now:
set PYTHONIOENCODING=utf-8
python tools\perf\table.py baseline3 benjamin --text
pause
