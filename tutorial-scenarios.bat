@echo off
rem Plays every scenario of tutorial 0 headless (data\scenarios\tutorial-0.toml): each weight
rem plan on three versions of the asteroid, and says how long each took to harvest the core.
rem The report also goes to out\tutorial-scenarios.txt. Takes a minute or two; nothing pops up.
cd /d "%~dp0"
if not exist out mkdir out
powershell -NoProfile -Command "cargo run --release --bin tutorial -- --all --seeds 3 --limit-min 80 2>&1 | Tee-Object -FilePath out\tutorial-scenarios.txt"
pause
