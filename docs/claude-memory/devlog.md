---
name: devlog
description: "Benjamin wants a running \"dev log\" site (one artifact, a page per milestone) kept up to date throughout development"
metadata:
  node_type: memory
  type: project
  originSessionId: 072c871c-2a81-4f93-ab5c-da80cf8cb0a6
  modified: 2026-12-08T16:12:36.341Z
---

Since 8 Dec 2026 Benjamin wants a series of "dev log" web pages chronicling the game's development:
screenshots, problems, solutions, research, references, and insight into the trajectory. One page per
milestone; each links to the next once the milestone feels complete. Keep it going throughout development.

Source lives in `devlog/` in the repo (index.html, one HTML per milestone, img/ as compressed JPGs), published
as one multi-file Artifact. The newest page is "in progress": add to it as work lands (after each fix
session, with before/after shots from out/), and when a milestone closes, start the next page and link it.

**Why:** he wants the story told as it happens, not reconstructed later (the first pages were rebuilt from
HANDOFF.md and git history after a restart lost the session).
**How to apply:** at the end of a work stretch, update the current devlog page and republish to the same URL
at https://claude.ai/artifact/MdeFLZ2W8w6SGGDpuSsDwL (publish devlog/index.html with root devlog/ and every page, css, js and img in files; open it for him after publishing). Related: [[production-mockup]].
