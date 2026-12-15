@echo off
rem Starts the game with the side-on redesigned haulers (option 2; run-game.bat shows the face-on ones).
set DFT_MACHINES=hauler.style=2
call "%~dp0run-game.bat"
