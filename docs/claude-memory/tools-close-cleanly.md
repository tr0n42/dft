---
name: tools-close-cleanly
description: Benjamin's tools open as one window that ends everything when closed: no consoles or browser pages left behind
metadata:
  type: feedback
---

A tool Benjamin runs (viewer, preview, anything with a page) opens in one window of its own, and closing that window stops it. No console window to remember, no browser tab plus a server to close separately.

**Why:** 17 Dec 2026, on the machine viewer (a console server plus a browser page): "can we just turn the viewer into a standalone exe? I keep opening the web page and forgetting to close the window." Same day: "you might want to add a screen recorder to the viewer because there's no way this is a presentable result" (his own screen recording of the live view was choppy), so viewers that show motion also record it smoothly themselves.

**How to apply:** for a page-based tool, start it with an app-mode browser window and a heartbeat that stops the server when the window closes (machineview.rs `--app` is the pattern), with no console (windows_subsystem). Anything that animates gets a frame-locked recorder that writes a GIF. Related: [[show-films-in-chat]], [[tape-time-controls]].
