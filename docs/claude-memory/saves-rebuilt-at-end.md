---
name: saves-rebuilt-at-end
description: "Don't keep save files backward compatible during development; saving gets rebuilt at the end"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 8c84ccf7-6877-402d-8e71-adfbed0290db
  modified: 2026-12-15T15:00:19.803Z
---

Benjamin, 15 Dec 2026: "You can rebuild saving at the end of development. no use in wasting tokens making it compatible iteration after iteration."

**Why:** keeping old save versions loading (version gates, old-layout writers, the old-save test) cost effort on every format change for no player benefit yet.

**How to apply:** when the save format changes, just bump and write the new layout; don't add version gates for the old one or fix the old-version tests beyond what's needed to keep the suite green (deleting an obsolete compatibility test is fine). Saves must still round-trip within one version (determinism/replays depend on that).
