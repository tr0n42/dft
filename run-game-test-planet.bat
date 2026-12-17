@echo off
rem The test planet: the dev planet (every bot at work) made large (25 km), the swarm coming in
rem over the top of the map and the camera starting there, so every unit stands upright.
rem The Accumulator lands there too (the furnace; run-game-accumulator-*.bat for the others).
rem Drag to look around, the wheel zooms, Home shows the whole planet.
set DFT_TOP_START=1
set DFT_VIEW_TOP=0.6
call "%~dp0run-game.bat" --body dev-planet --radius-km 25
