@echo off
rem Starts the game with the haulers in today's design (13 Dec) (run-game.bat shows option 2, the redesign).
set DFT_MACHINES=hauler.style=0
call "%~dp0run-game.bat"
