---
name: show-films-in-chat
description: Send Benjamin screenshots and animated GIFs in the chat while reviewing films, and put GIFs in the dev log at key moments
metadata:
  type: feedback
---

Benjamin, 9 Dec 2026: "If you can, insert some animated GIFs as well as screenshots into the chat as you review film... also implement them at appropriate times into the [dev log]."

**Why:** he follows the work from the chat and the dev log, and motion (plumes, pulses, slides) can't be judged from stills.

**How to apply:** during film reviews, SendUserFile the sheets/crops behind findings and a GIF where motion matters (tools/film/gif.sh, FPS/CROP/W env vars). In dev log entries, add a GIF figure (devlog/img/m<N>-<what>.gif, 5-8 s, under ~3 MB) for the stretches where motion is the point. Related: [[devlog]], [[critic-engine]].
