---
name: ui-font-voice
description: Game UI uses its own DFT Block font and terse game-voice copy; no AI-sounding sentences
metadata:
  type: feedback
---

Benjamin, 22 Dec 2026, on the upgrade tree page: "instead of the descriptions of effects, make them mouseable in a similar blocky font along with changing the titles to said block font. I don't want it to look like AI wrote this. I want a dedicated font theme."

**Why:** full-sentence explanatory text on screen reads as machine-written and breaks the game's look; he wants a coherent visual identity.

**How to apply:**
- All game text in DFT Block (data/blockfont.txt is the single source; tools/blockfont_ttf.py builds the TTFs). Since 23 Dec it is set in the soft cut (corners cut, diagonals bridged) and sized to the window: Benjamin said "it's way too blocky right now" and asked for sizes "shifting them dynamically based on window size". Panels are 14 pt at 1080 high, clamped 12-22 (blockfont `fit`). Never draw text as chunky blocks. New glyphs go in the txt, then rerun the script.
- Copy is short game-voice status lines: names, numbers, verbs ("SHARE 43%", "RECALL 61 T IN", "+25% cut speed"), no explanatory sentences on screen.
- Details go on hover cards, not printed beside nodes.
- Related: [[no-clip-art]], [[chunky-art-rule]].
