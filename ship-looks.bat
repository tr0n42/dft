@echo off
rem Draws the energy storage ships in all eleven looks (the machine viewer) and opens the picture.
rem Four a row, in this order: plain replete, hercules, goliath, stag; oil beetle, honeypot ant,
rem tortoise, bombardier; trilobite, ironclad, firefly. Each holds all five cells:
rem combustible (orange, top), fission (green), fusion (pink), antimatter (violet), singularity (dark, blue rim).
rem In the game: F1 > tuning > ship_kit (0 mixed, 1-10 one insect, 11 plain).
cd /d "%~dp0game"
echo Building the machine viewer...
cargo build --release --ignore-rust-version --bin machineview
echo Drawing the ships...
target\release\machineview.exe --ships "%~dp0out\ship-looks.png" --mpp 0.4
start "" "%~dp0out\ship-looks.png"
