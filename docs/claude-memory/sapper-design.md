---
name: sapper-design
description: "Benjamin's sapper definition (25 Nov 2026) — depth tied to yield, made to order behind the cutters, few big booms, far blasts pure math, blasts kill cutters"
metadata:
  node_type: memory
  type: project
  originSessionId: cce45300-e42d-407e-9c4f-6e5ec05da882
  modified: 2026-11-27T18:52:18.851Z
---

Agreed with Benjamin 25 Nov 2026 (class-by-class definition pass before implementing; refines [[ground-units]]):
- Burial depth comes from the charge's yield: deep enough that the blast loosens a big chunk of ground above it into debris cutters just scoop up. Behaviour is keyed to yield so upgrades can scale it later.
- Ejecta/plumes are visual flair; only mass totals must be exact.
- The director orders sappers at its own discretion when cutters hit harder terrain: always built and sent where most effective, more when need rises, but never frequent. Fewer, bigger booms over many small ones; measure the performance cost.
- Sappers FOLLOW the swarm, made to order. Tunnelers are the vanguard.
- Off screen: pure math (stretch becomes loose rubble), no plumes when not visible. See [[offscreen-shortcuts]].
- Blasts kill cutters; haulers take damage and can die. The director never pulls flocks back before a blast.
- Sappers may use tunnelers' shafts but must never catch a tunneler in a blast; they can dig sideways to steer clear. See [[tunneler-design]].
- Plume size scales with yield, so big ones show at far zoom, but skip drawing if only a few pixels.
- Look (26 Nov): a maniacal suicide bot. Lateral thrusters, never still, a sickly green glow from its unstable charge (green light, sparks, radiation specks). Armed, it heats up, melts down, then detonates; the countdown was lengthened to about 5 s to show it. Blast glow must fade fast and scale with the view.

- Blast (26 Nov): 10 kt, buried at 80% of the yield's natural depth so more flies. The ground over it is thrown out as a crater (an even fan, top layer first), and the shock cracks the rock round it into blocks; he wants it to look physical (top layer ejected, cracking well outside ground zero). He wants to know how big a blast the screen can take (55-60 fps) for later upgrades.
- Ejecta (27 Nov, overnight, NOT yet his decision): the honest slow blanket looked like smoke hanging for minutes on weak-gravity worlds, so the fast fan he approved earlier was kept, gentler at the rim (EJECTA_RIM_SHARE 0.45). Ask him which he wants; don't switch it without asking. Plan steps 1, 2, 4, 5 done; step 3 (zones as shapes) deliberately skipped as not worth the risk (bit tiles instead). See HANDOFF "Last session's report".
- Movement (26 Nov): hovers above the ground while moving sideways looking for its spot, then bores down a shaft as wide as its hull, then goes off.

**Why:** a performant baseline first; yield as the single lever to tune and enhance over time.
**How to apply:** when implementing sappers, derive depth, radius, damage and plume size from yield; trigger on measured cutter slowdown with a rate limit.
