---
name: test-window-corner
description: "Test game windows stay OFF SCREEN (--corner --background; since 21 Dec the corner only with DFT_TEST_ON_SCREEN=1); never over Benjamin's work"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 6d27b490-4ca0-4e30-96e8-803d499aae6a
  modified: 2026-12-17T20:42:04.322Z
---

**21 Dec 2026 update:** Benjamin: "run the game offscreen. your window is popping up over my full screen application" (he was on Claude Code's desktop; the corner window is always-on-top). `--corner` now keeps the window at -32000,-32000 for good; the corner placement below happens only with DFT_TEST_ON_SCREEN=1, which needs his OK. Check err.txt says "test window: off screen".

Launch the game for Claude's own test runs with `--corner --background` (tape.sh, film.sh, gif.sh do). Since 17 Dec 2026 (`to_corner`, `host_desktop_reached` in game/src/main.rs): shown off screen, unfocused, no taskbar; moved to the virtual desktop of the Claude Code window; snapped to that window's top-right corner only once Windows confirms it is there. Never confirmed → stays off screen.

**Why:** Benjamin works on a different virtual desktop while Claude tests; Claude Code has its own dedicated desktop. 17 Dec: "it needs to be snapped to the top right corner over top of the claude code window and on it's dedicated desktop screen. I'm working on a different desktop and it's just coming up on top of my work over and over" (after "STOP" and "It's interfering with my work"). He wants this fixed before any other work.

**How to apply:** before any test run after touching window or launch code, run `dark-forest.exe --where-host` (no window opens) through the same wrapper (`sh -c 'timeout 20 ...'`) and check it names Claude Code's window and "on the desktop in view: false" while he's elsewhere. After a run, check err.txt for "test window: on Claude Code's desktop, in its top right corner". Pitfalls: through `timeout` the process walk reached Explorer's "Program Manager" (skip Progman/WorkerW/tray classes); a failed desktop query must never count as success; off screen the window may draw black first frames; restyling the window from inside its frame hangs it; uncharted views need --no-fog. Related: [[perf-workflow]].
