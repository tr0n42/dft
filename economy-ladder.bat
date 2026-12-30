@echo off
rem The economy ladder: plays the campaign headless from the first 50 m pebble up the meta tree,
rem buying each meta upgrade in order as soon as it can, moving to a bigger body once the core
rem comes inside 25 minutes, and stopping where the climb gets stuck (bin\ladder.rs). Every run's
rem numbers print as they finish; the log is out\ladder\log.txt, the table out\ladder\runs.csv.
rem Takes about 5 to 30 minutes; it runs at low priority on two cores and nothing pops up.
cd /d "%~dp0"
if not exist out\ladder mkdir out\ladder
set RAYON_NUM_THREADS=2
powershell -NoProfile -Command "foreach ($a in @(@('cargo', 'build --release --bin ladder'), @('target\release\ladder.exe', '--runs 40 --stuck 6 --out out\ladder'))) { $p = Start-Process -FilePath $a[0] -ArgumentList $a[1] -NoNewWindow -PassThru; $p.PriorityClass = 'BelowNormal'; $p.WaitForExit() }"
pause
