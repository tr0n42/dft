---
name: ui-layout
description: 29 Dec: in-run UI streamlined; debug panels only behind a bug icon (bottom right, F1); material hover card only while Ctrl is held
metadata:
  type: feedback
---

Benjamin, 29 Dec 2026: "rearrange all the UI elements to provide a more streamlined UX in general. Debug panels should only show up after clicking a small bug-shaped icon in the bottom right corner of the screen." And: "change the mouse over info display for material to only show when I hit and hold Ctrl."

**Why:** the run screen was cluttered with test tools (Watch a unit, Record, the dev panel) beside the player's own readouts.

**How to apply:**
- Player HUD only: a strip along the top of the screen like Total Annihilation's (Benjamin, 29 Dec: "make the bars line the top of the screen like they do in Total Annihilation"): clock and speed at its left, then MATTER (a bar filling toward the body's mass, sections by where the matter is) and ENERGY (balance at its middle, surplus right, deficit left, the store along its foot), numbers beside each, details on hover, full tables on a click (game/src/hud.rs); energy in MJ/GJ, power in MW (power.rs); run tree (or the core card on a run with no tree) bottom left; the core-taken card top right under the readouts. One margin (`dev::MARGIN`, 10 px) everywhere.
- Every debug panel (dev/F1, Watch a unit with Record, lights wheel, test blast) checks `crate::dev::debug()`; the bug icon (game/src/dev.rs `bug`) and F1 open them. New test tools go behind it too, never on the player's screen.
- The eyedropper card (material under the mouse) shows only while Ctrl is held, at once.
- Related: [[ui-font-voice]].
