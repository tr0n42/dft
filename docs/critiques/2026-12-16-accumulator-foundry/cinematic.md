## Cinematic critic: the Accumulator and the energy storage ships (Cathedral Foundry pass)

**Verdict:** pass with changes. The stills are strong: the five devices are five silhouettes, and the heart stays the brightest point even at 2 m a pixel. But the moving parts that were meant to be the show (footfall, censer, feeding, moult) don't land, and the soot is flat cut-out paper.

**Grade:** invented device. So I lead on what the device does (its beats, its gait, how it shows work), the chemistry and ground stay with science, and how it is drawn is art's call.

### Findings
1. [major] **The footfall has no hit.** A stride takes 20 s (`step_m/4 / walk_mps` = 9/0.45, src/units/accumulator.rs:469). The hull drops 2 m over 0.12 of that, which is 2.4 s, and then rises over 7 s (energy_art.rs:692-695). That is a 0.8 m/s sink, which reads as floating. It is 3 px at 0.6 m a pixel and 1 px at 2. Between film-0001 and film-0059, the difference image of the hull is black. Make it a 4-6 m drop in 0.5 s or less whatever the stride's length (settle in seconds, not as a share), a small rebound, then the hold. Add dust thrown out sideways (extending the 9 Dec ion ruling: material goes out sideways, not up in a tame puff) and a darkened footprint. Today there is a puff of size 14 (energy_art.rs:1001) and no mark.
2. [major] **The heart sways; it doesn't swing like a censer.** Its swing is one 0.12 rad sine spread over the whole 20 s stride (:698). In the viewer it moves 4.7 m peak to peak (8 px at 0.6 m a pixel, acc-tier0-0.6mpp-32frames). In the game it drifts at most 3 px over 6 s (film-0001..0059, the bright-pixel centroid). Nothing kicks it at the plant, and nothing flares at the bottom of its arc: its brightness is beat × fill only (:872-878). Drive it as a damped pendulum kicked at each footfall. Its own period for about 29 m of hang is about 11 s at Earth gravity; it should decay over 3-4 swings (follow-through) and brighten at each low point. This is a cheap closed-form function of the time since the last plant.
3. [major] **The stack smoke is flat paper.** At film-0045 the soot reads RGB 87.6 with a spread of only 2.5 inside it. It is lighter than the hull (80), hard-edged, and broken into separate islands (crop out/critic-tmp/cinematic-acc/smoke45.png). This goes against the 9 Dec choice of the fluid with "subtle changes in density", and furnace SOOT should be the darkest smoke in the game, not mid-grey. The belch, tier 0's one strong beat, reads as a pale blob.
4. [major] **Feeding has no consequence.** Courier trips are drawn, but fuel arriving changes only the hold's fill (:924-931). It grazes 60-180 s at a stop (data/economy.toml:263), which is most of its screen time, and in that time the heart breathes on its own clock. Build the director's chain: a batch enters the maw, a pulse steps block by block down a sinew to the heart, the heart flares and the stacks cough. That turns its idle into a rhythm the player causes.
5. [major] **The device change is an instant swap.** The game picks its model by `a.tier` (:733), and AccView has no refit state. The viewer's refit draws the new heart from frame 0 (machineview.rs:613) and reads `accumulator.reactor_hang`, which is no longer in [accumulator] (`heart_hang`) (:569). So the moult (cracked shell, the bright core held for one beat, the towers growing) doesn't exist. It is this machine's rarest and best payoff.
6. [minor] [defers to art] **The underlight doesn't read.** At film-0090 (0.25 m a pixel), the belly strip next to the heart is 55/58/57, darker and cooler than the hull's middle (76/81/80). The Censer's forge-lit menace is missing.
7. [minor] **A second bright thing beside the heart.** The steam and dust beside the heart reaches luminance 221 at film-0105, equal to the heart. Two focal points.
8. [minor] **Export is lamps, not pods.** The pods are fixed lamps lit from the bottom up (:932-939). Nothing swells or splits off, and a ship's fill is only eased over 2 s, with no gulp when a delivery arrives.

### Spectacle lever (new parts, real → movie)
- `acc_footfall`: 1 → 3. The drop (5 m in 0.4 s at 1), dust thrown out sideways at 3 times the reach, shake in view at 0.6 m a pixel or closer, and a crack ring round the foot.
- `acc_censer`: 1 → 2.5. Swing amplitude and the flare at the bottom of the arc.
- `acc_heart_light`: 1 → 2. Reach and strength of the belly light and of the light pool it casts on the ground.
- `acc_feed_pulse`: 0 → 2. The size of each feeding flare, and at 1 a shudder through the stacks.
- `acc_belch`: 1 → 3. How often tier 0 belches black and how big.
- `ship_gulp`: 0 → 1.5. The plates spread past their mark and settle back on each delivery.

### Challenge
Put it on **one clock**. Today the heart's beat (`beat`), the stride sine, the belch timer (`now/20`) and the trips all run separately, so their peaks never coincide and nothing lands. Make the stride the bar and the beat the note. While it stands, the heart draws in and the stacks go quiet. On the lift, the heart swings back and the tendons pull tight. On the plant, the hull hits, dust goes out sideways, the heart swings through and flares, and the stacks belch. Then the heart's swing dies away over several swings and the dust rolls out. While grazing, the conductor becomes the fuel batches. Fifty viewings stay good because every flare has a visible cause, and the variety comes from terrain, fuel and device, not noise.

### What I'd need to see
- Taped at real speed at 0.6 and 2 m a pixel: one full stride, from 3 s before the plant to 12 s after.
- A grazing minute with fuel arriving.
- A device change in the game.
- A ship taking a delivery.
- The planet seen whole (6-20 m a pixel), to test "visible from orbit".

(The frames read 3:42.2-3:59.0, not the 3:45-3:59 the brief gives.)

### Confidence
Medium-high on findings 1-5, which rest on the code and on measurements of the frames. Medium on the feel of the timing, because the 14 s film doesn't contain a whole stride.

### Questions for the director
1. At the bottom of the censer's arc, how should the flare look in blocks: a pool of light on the ground under it, stepped in blocks, a ring of brighter vent blocks, or both? And how big is it at 2 m a pixel?
2. The footprint: how dark should the mark in the ground's own blocks be, what shape (pier and claws?), and how long should it stay before it fades back?
3. The moult's held beat (cracked shell, bright core): what shape should it read as at 2 m a pixel so it is plainly a different event from a feeding flare?
