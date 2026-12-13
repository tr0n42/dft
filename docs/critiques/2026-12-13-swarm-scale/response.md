# Response: the day's changes held to the swarm's scale target (13 Dec 2026)

Verdict: performance, pass with changes.

1. The scale target still fails (blocking): **accepted, open**, and told to
   Benjamin as such. Not caused by the day's work, not fixed by it: far zoom
   about 48 fps with the swarm view taking 12.7 ms a frame; at mid zoom the
   simulation falls to 4-6x on "sand and heat". "At coverage" in f8ad912's
   message overstated the test: about 1.46M of the 1.5M were in the far
   count, 39-96k flown one by one. Both problems are the next performance
   work.
2. The leg_over cache never measured on and off (major): **accepted**. Both
   global caches are gone (see 3); each drone's plan can be switched off with
   DFT_NOPLAN, and the two were run on the same plan: out/units/plan-on.sum,
   plan-off.sum, plan-on-prof.txt, plan-off-prof.txt (one run each; living
   world, 1.5M asked, 10x, grow 300 s then mid, 0.5 m a pixel, near, pan).
   Pan: 59.1 fps with plans (main 12.3 ms, drones 2.7) against 44.4 without
   (main 22.0, drones 12.6); mid: drones 1.1 against 5.1 ms. Per part with
   plans (DFT_DRAWPROF): working out plans 0.9-1.5 ms a frame, cutters
   0.8-1.4. Peak memory 1.70 GiB with plans, 1.66 without. A first version
   that worked out every plan again whenever any field was rebuilt cost
   3.4-4.9 ms a frame in plans; now only plans through a rebuilt field are
   redone (checked by id, no walking), at most 6,000 a frame.
3. The caches' memory and clear-all cliff (major): **accepted**, the
   challenge taken. `Leg::plan` works out a leg's fixed parts (way into its
   field and lengths, or the over-the-top fields and cruise); the game keeps
   one per drone slot in PathIndex (`plans`), worked out on all cores when its
   leg changes, at most 30,000 a frame, latest first; a stale plan (fields
   rebuilt) is detected by the fields' ids and worked out again. No locks,
   no hashing, no float keys; memory a fixed slot (an Option<LegPlan>, about
   90 bytes) per drone ever flown. The simulation and tools call `drawn_at`,
   which plans and places at once, as before the caches.
4. GPU unmeasured; the shape counter misses block-drawn drones (major):
   **partly**. The detail meshes' blocks are now counted in `quads`. gpu_ms
   stays 0 in these runs: **open**.
5. Single runs, noise bigger than claims (major): **accepted**. The plan A/B
   is also one run each; claims are worded as such.
6. Flying cuts work per individual (major): **for Benjamin**: the honest
   cost of no teleports; options: move cutters between flocks less often, or
   let a moved cutter cut on its way.
7. Replay not shown (minor): **open**.
8. Long flights culled off screen (minor): **noted**, defers to art.
