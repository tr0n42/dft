@echo off
rem The testbed: the test planet (the dev planet, 25 km, every bot at work), the swarm over the top of the map.
rem The "Watch a unit" panel, bottom left, summons units to watch:
rem   - Sapper, Tunneler, Heat sink, Forester, Abductor: one click makes one and the camera follows it
rem     (the sapper goes under the middle of the screen with the yield set below).
rem   - Accumulator: pick its device (Furnace, Fission, Fusion, Antimatter, Black hole), then Drop.
rem     It falls from the mother swarm over the middle of the screen and the camera watches it land.
rem     Drop as many as you like (up to 16), any mix of devices.
rem Drag or pan to let go of what the camera is following; the wheel zooms; Home shows the whole planet.
set DFT_TOP_START=1
set DFT_VIEW_TOP=0.6
call "%~dp0run-game.bat" --body dev-planet --radius-km 25
