---
name: acc-perf-next
description: After the exotic devices, a couple of hours making the Accumulator cheap per frame (many will walk around as complex scenery)
metadata:
  type: project
---
Benjamin, 18 Dec 2026: "Once you are done with that [the exotic devices], spend a couple hours making the accumulator perform well. We will have a number of these walking around so we have to make them cheap to maintain per frame because they are pretty much complex scenery."

**Why:** many Accumulators at once; today one costs ~2.7 ms of main thread a frame (DFT_DRAWPROF accsplit: legs ~1.6, chassis ~0.7, parts ~0.2, device ~0.1; baseline runs in out/perf-exotic/).
**How to apply:** measure first (real-speed runs, several Accumulators); then cache/bake (chassis colours baked, model in the background, legs cheaper, level of detail far off, off-screen skip). Related: [[perf-workflow]], [[perf-submilestone]].
