@echo off
rem Starts the game with the Accumulator running fusion (a toroid, plasma arches held by tiny drones), the camera on it once it lands, on the test planet (the dev planet, 25 km).
rem Pan or drag to let go of it; the wheel zooms and stays on it.
set DFT_ACC_TIER=2
set DFT_LOOK_ACC=1
set DFT_TOP_START=1
call "%~dp0run-game.bat" --body dev-planet --radius-km 25
