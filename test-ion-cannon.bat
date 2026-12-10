@echo off
rem The ion cannon (9 Dec), on the Dev planet made 30 km in radius, with
rem Earth's pull. A panel at the bottom right: set Kind to "Ion cannon",
rem then set its Intensity (100 GW to 1 PW), Thickness (1 to 100 m), Duration
rem (1 s to 5 minutes), its angle (90 is
rem straight down; the arrows pick which way it leans), its pulses (how often
rem and how much of each it is on; 100% is steady), and a sweep (moving
rem along the ground as it fires, cutting a trench). Press DETONATE (or B):
rem the air lights up for a second along its path, the beam drops from the
rem sky, bores into the ground and lines its shaft with the rock's glass
rem (obsidian, tachylite, silica glass: point at it to see which), and what
rem it takes out comes back up the shaft and rains down as glass beads. Its
rem smoke rises in puffs, and the beam shines blue through it like a
rem flashlight through smoke.
rem A spotter drone dives in first (the beam comes 5 s after DETONATE),
rem searches the ground, locks on and points a laser at the spot, rings
rem racing out along the ground faster and faster until the beam lands;
rem then it watches, backs away from the plume and leaves. It wears the
rem swarm's colour: F8 opens the colour wheel.
rem Scroll to zoom (zoom out to see the beam come down from the sky and the
rem plume rise). The first build is slow.
cd /d "%~dp0game"
cargo run --release -- --body dev-planet-earth-g --radius-km 30 --no-fog --view -2500,30250,1.0 --blast-panel
if errorlevel 1 (
  echo.
  echo If the build failed asking for a newer Rust, run:  rustup update stable
  pause
)
