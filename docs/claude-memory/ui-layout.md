---
name: ui-layout
description: 29 Dec: in-run UI streamlined; debug panels only behind a bug icon (bottom right, F1); material hover card only while Ctrl is held
metadata:
  type: feedback
---

Benjamin, 29 Dec 2026: "rearrange all the UI elements to provide a more streamlined UX in general. Debug panels should only show up after clicking a small bug-shaped icon in the bottom right corner of the screen." And: "change the mouse over info display for material to only show when I hit and hold Ctrl."

**Why:** the run screen was cluttered with test tools (Watch a unit, Record, the dev panel) beside the player's own readouts.

**How to apply:**
- Player HUD only: clock and speed top left; Swarm matter and Energy top right; run tree (or the core card on a run with no tree) bottom left; the core-taken card top right under the readouts. One margin (`dev::MARGIN`, 10 px) everywhere.
- Every debug panel (dev/F1, Watch a unit with Record, lights wheel, test blast) checks `crate::dev::debug()`; the bug icon (game/src/dev.rs `bug`) and F1 open them. New test tools go behind it too, never on the player's screen.
- The eyedropper card (material under the mouse) shows only while Ctrl is held, at once.
- Related: [[ui-font-voice]].
