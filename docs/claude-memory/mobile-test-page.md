---
name: mobile-test-page
description: Phone footage-player artifact of the Accumulator; refresh ONLY when Benjamin asks (18 Dec)
metadata:
  type: reference
---
The "Accumulator test planet" artifact (slug fcd1ecaf-70c5-4773-8334-0d41060899bc, https://claude.ai/artifact/YDihpS6Zq8qB6VaX7d8xuZ) plays real taped game frames of all five devices so Benjamin can watch while mobile (17 Dec: "a test planet runnable in this window"). The game itself can't run in an artifact (sandbox blocks connections to his PC). Refresh: `sh tools/film/mobile/film.sh`, then `python tools/film/mobile/pack.py <0-4>`, copy tools/film/mobile/index.html into out/mobile-viewer/, publish in batches under 64 MiB with manifest.json last.

He asked (17 Dec) whether the game could be streamed to his phone; told him: not into the chat, but Sunshine+Moonlight or Steam Link (with Tailscale away from home) works, or a custom phone web controller later. He said "Don't do it yet". Related: [[test-window-corner]].

18 Dec 2026, Benjamin: "don't worry about phone pages. I'll ask for them as needed." **How to apply:** never refilm or republish it on my own; only on his request.
