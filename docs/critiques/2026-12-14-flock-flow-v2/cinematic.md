## Cinematic critic: Flock flow v2 (design proposal)

**Verdict:** pass with changes. The streamlines and the single place function are right, but smoothness is switched off below 2 pixels, and the flourishes are sized for a river the swarm doesn't have.

**Grade:** invented device, so I lead on what the machines do (their motion, beats, reactions). I defer to science on bookings and ground, and to art on how it is drawn.

One line on what works: Fermat streamlines remove the right-angle streams seen in out/flow-audit/old/snap-2.png (a level run, then a vertical drop near x=640).

### Findings
1. [blocking as written] **Continuity stops at 2 pixels.** Layer 3: "when a cutter is under 2 pixels d is not simulated". A cutter is about 1 m (docs/art-style.md:32), so that is every zoom past 0.5 m a pixel.
   - If all of d is meant, teleports return exactly where the audit found most of them (flown cutters: 51,034 jumps at 2-4 m a pixel).
   - If only the forces are meant (then major), no cutter flinches at the zooms a blast is watched from.
   - Either way d is dropped crossing the threshold, which is a jump at a zoom step.
   - Fix: keep gap-closing and blast push for every drawn slot at every zoom; only neighbour separation and shoves go up close. (14 Dec: smoothness before flourish.)
2. [major] **Gap-closing is a straight spring.** The worst jumps are 244 m (slots) and 3,047 m (flown). At 1.5 x 20 m/s that is 8 s to 100 s of a pack sliding in parallel, through rock on a cross-section. Meanwhile blasts find the cutter elsewhere (`slot_pos`, src/units/slots.rs:802) and chips appear at cells with no cutter. It passes the audit, since 30 m/s is under JUMP_MPS 60 (game/src/flowaudit.rs:25). Fix: cap |d| at about 40 m; longer gaps go through a hauler or as a staggered wave along streamlines.
3. [major] **The dither painter blinks at today's densities.** A flock splits at 300 cutters (data/economy.toml:83). At presence 2 that is 600 m² of ink: about four 2-pixel blocks at 6 m a pixel and one at 12. Today's flock squares measure 9-10 px (old/snap-10.png, snap-12.png, run lengths). A lone cutter at 3 m a pixel covers 1/18 of a block, so per-block thresholds make it wink as it moves (art-style §4 "nothing blinks", §7 "one body"). Fix: when sparse, put the threshold on the slot (the nested sample drawn as steady marks); guarantee a minimum of ink per flock; let presence grow with zoom rather than stay constant.
4. [major] **River dressing, no river.** A wave is 1.6 s x 20 m/s = 32 m long, every 3-7 s (slots.rs:29-31), and flights are at most 160 m, or 8 s (economy.toml:35, 40). So 30 m bands and a 70 m, 9 s meander have nothing to modulate: the wave is the knot. Cutters spend 13 s a cell cutting (economy.toml:37), most of their drawn life, and the face gets one bullet: a half-metre, 3 Hz bite, sub-pixel past 0.5 m a pixel and shimmer under it.
5. [major] **One clock at speed.** Speeds run 1x to 300x (game/src/sim.rs:14); the stills were taken at 10x and the audit ran at 1x. At 10x, cruise is 11 px a frame at 0.3 m a pixel, the bite is 30 Hz and the pounce lasts 0.02 s (11 Dec: "moving in fast forward"). Fix: gestures run on screen time with a capped rate; the painter deposits coverage along each frame's travel, a long exposure in blocks.
6. [major] **Velocity breaks.** My sum for a 7-30 m ellipse gives 2-8 m/s in the waiting cloud, then 20 m/s from the first metre of a leg ("never faster than cruise", booked on T). Place is continuous, speed is not (3 Dec: he judges frame by frame). Fix: book a launch ramp, and let the dive run to about 1.3x so it accelerates onto the face.
7. [major] **The audit can read zero with the complaint intact.**
   - It has no blast, flock transfer, split, hauler swap or speed change.
   - It cannot see a restart: Layer 4's sample adds slots on zoom-in, and Layer 3 then flies each "out of the nearest hauler", which is "re-initialize" again. State that sample entry is a dither-in in place.
8. [minor] **Blast push is a stretch.** One spring back to the lane reads as elastic. Extending 13 Dec ("break apart ... coalesce back together a bit later"): scatter with a hashed 0.5-3 s stun before re-forming.
9. [minor] **Head-on lanes.** Out and home share a streamline, with lanes by hash only. A keep-side rule would make each stream a circulating loop.
10. [minor, defers to science] **Home dock against the T field.** `pick_dock` picks home by hauler presence (slots.rs:478); a min-T field over several points does not lead there.

**Lever:** only `flow_presence` has anchors. Proposed parts, each at 1:
- `flow_frenzy`: dive to 1.6x, a 2 m pounce.
- `flow_scatter`: a 3x throw, a 3 s stun.
- `flow_glow`: the face lit by cutting, twice the reach.
- `flow_exposure`: trail length in blocks at speed.

### Challenge
Make the wave the unit of spectacle, not the stream. The simulation already has a heartbeat: each flock lifts every 3-7 s. Stage it in four beats:
- **Gather:** the cloud tightens and spins up half a second before the lift (anticipation; 9 Dec, the spotter).
- **Lift:** one comet, its formation picked by hash per flock (comet, braid, fan), so the fiftieth is not the first.
- **Strike:** the volley lands together, and the bites run along the face as a travelling ripple, lit through `fx::emit`. That reads as one body at 6 m a pixel, where cutters are sub-pixel.
- **Return:** laden, glowing by `heat`, on the other lane.

Loose rubble cuts in 1 s against 13 (economy.toml:36): after a blast that is a frenzy for free. It is cheaper than meander and bands, and it delivers "primal hunger" at the zooms actually played.

### What I'd need to see
- An audit with events (blast, transfer, split, hauler swap, 1x to 10x to 1x) and a restart counter.
- A stage 2 film at 3 and 6 m a pixel, one flock of 300.
- Frames of one lift at 0.3 m a pixel, 60 fps.

### Confidence
Medium. It rests on the proposal's text, the code numbers cited, the eleven stills and two audit logs; no motion was seen. Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-flock-flow-v2\.
