@echo off
rem Starts the game with the haulers in option 1, today's shape with the storage ships' light and dark (run-game.bat shows the face-on haulers).
set DFT_MACHINES=hauler.style=1
call "%~dp0run-game.bat"
