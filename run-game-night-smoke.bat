@echo off
rem Starts the game with smoke at night values (smoke_night=1: the art director's "Wright's Night", 18 Dec):
rem smoke a dark body over the night sky with a lit top, only fire, blasts and lights making it bright.
rem The furnace Accumulator on the test planet, for plenty of smoke and fire; the camera on it once it lands.
rem To compare with today's grey, run run-game-accumulator-furnace.bat, or in any game press F1, open tuning,
rem type "night" in the find box and drag the smoke_night slider (0 today, 1 full night).
set DFT_TUNE=smoke_night=1
set DFT_ACC_TIER=0
set DFT_LOOK_ACC=1
set DFT_TOP_START=1
call "%~dp0run-game.bat" --body dev-planet --radius-km 25
