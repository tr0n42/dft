@echo off
rem Starts the game with the haulers in option 3, the redesign with organs 1.3x bigger (run-game.bat shows option 2, the redesign).
set DFT_MACHINES=hauler.style=2,hauler.scale=1.3
call "%~dp0run-game.bat"
