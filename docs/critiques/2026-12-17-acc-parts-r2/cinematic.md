## Cinematic critic: the Accumulator's parts engine, round 2

**Verdict:** rework. Keep the stills; rework the motion chain. The windows are strong focal points at 0.5-2 m a pixel (the furnace's firebox, the fusion iris), and in game the V and the two lobes still read. But the payoff, the headline beat, barely registers, and the token never delivers to anything.

**Grade:** invented device. Spectacle leads on what the device does: the chain, the token and the payoff. Art decides the blocks and palettes, and science only keeps the device plausible.

(Scale note: in the tier frames the lobes measure 65-70 px for lobes 40-48 m wide, so the frames are nearer 0.65 m a pixel than 0.5. I measure relative to the lobes.)

### Findings
1. [blocking] **The payoff falls flat and comes rarely.**
   - **How much it changes:** I counted the saturated lit pixels in each window over 113-125 s. Fusion's iris rises 56% for about 1.4 s (2480 to 3872 px, at 118.6 s). The furnace rises 14% and the black hole 11%. Fission and antimatter stay within noise. The mean brightness of the machine's centre never rises more than 4%.
   - **How often:** in tier2 the token stepped at 105.2 s and at 117.7 s and was still in between. That is about 12.5 s a stage, so a payoff comes every (chain+1) stamps, roughly 62-87 s.
   - **It is one flash, not a cascade:** the window, the lights and the stacks all key off the same `since_payoff < 1.2` (acc_parts.rs:1019, 1065, 1074, 1109, 1156, 1594), and only the ladder comes 0.4 s later (1000). The director asked for a chain over 1.5-3 s.
   - **No world effect for three devices:** only the furnace's stacks react (energy_art.rs:1416). Fusion, antimatter and the black hole touch nothing outside the hull at their payoff.
2. [major] **The token goes nowhere.**
   - The rail ends at the front lobe's tip (acc_parts.rs:299-307). In pay2.png at 118.6 s the token sits beside the antenna, about 60 m from the window it sets off, and no part receives it.
   - At the next stamp it slides back down the whole rail in 1.5 s (line 1183, from n to 0). That reads as a rewind.
   - The furnace's skip drops its lit coal on arrival (1206-1209), so it is at its dimmest at its own moment.
   - Fix: end each rail at a receiver over the maw or cleft, and let the token be used up there (tipped, lowered, injected, flashed or fired). A fresh token then rises from the pod hopper.
3. [major] **The five tokens are one box in five colours.** All are 8-10 blocks by 8-11, each with a lit band, and all move with the same easing (1182-1255). Give each its own medium's rhythm as it steps:
   - furnace: a jolt that spills a lump;
   - fission: a hoist's pause, then a lowering;
   - fusion: a zip;
   - antimatter: a 0.2 s index, then a hold;
   - black hole: a creep that speeds up.
4. [major] **The furnace goes out like a light switch.**
   - Between 118.917 and 119.017 s the firebox, the stoves, every sight glass and every peep go dark in a single frame (strip0cut.png).
   - Cause: `burning` follows the hopper and the buffer (src/units/accumulator.rs:685), and `med_at` returns dark the moment it stops running (acc_parts.rs:601).
   - This will happen often: every time the hopper empties or the buffer fills. It breaks the 26 Nov ruling (an end is a sequence, not a switch) and the director's drain idea.
   - Fix: bank it down over about 3 s. The fire line sinks, the conduits drain from their far ends back to the heart (priming in reverse), and a last soot cough comes out.
5. [major] **The black hole's money shot is four 1 m blocks.**
   - The falling half is 2 blocks in FIRE 5, the darkest step, and the escaping half is 2 blocks (1615-1622). The sling's slug is 1×2 (1410).
   - The escaping half exists only if the seed picked a Catcher, and the shot only with a Sling (picks at 271-291). By my rough estimate about a quarter of the seeds have both.
   - Fix: a slug of at least 4×4 blocks. The falling half stretches from 1 to 6 blocks as it nears the hole, and the escaping half is a FIRE 1 streak with a trail. Make the sling and catcher part of every black hole seed.
6. [major] **At 4 m a pixel the old goalpost is back, as a lit U.**
   - On four of five devices the folded trunks and the header make the same glowing U (far5.png). It is the strongest shape on the body.
   - On fusion the beamline closes it into a frame round the V, which breaks R1 at that zoom.
   - Antimatter's U is yellow and lilac, and the black hole's yellow and tan: neither is the device's own hue.
   - The black hole's window breaks up into specks (against answers-r1:37), and fission's window disappears behind the grey rods.
   - Fix: let the window carry the far view and dim the trunks. Read the core as a lit recess (16 Dec, the atmosphere-processor reference).
7. [minor] **The six seeds of a device read as one machine repainted** (six4.png). What changes is the tint, the rear lobe's top and one flank part half behind the legs. Put the seed's variety into the big moving things: the rail's route and the receiver.
8. [minor, defers to art] **Three windows are formulas you can read off the screen:** fission's grate, antimatter's 10-block grid and the black hole's evenly spaced chevrons. I'm extending the 14 Dec ruling against visible formulas here.

**On the lever:** `acc_cascade` only makes the flare last longer, and `acc_token` only makes the box bigger. Neither changes what happens. I propose three new parts:
- **`acc_wave`:** the payoff runs as a pulse through every sight glass in order of circuit distance from the rail's end. At 0 only the window flares; at 1 every glass flares to step 0 over 2.5 s. It is one scalar per frame, using the glass distances the router already has.
- **`acc_vent`:** each device throws something sideways into the world (extending 9 Dec):
  - furnace: slag and sparks out of the maw;
  - fission: a relief-valve steam jet;
  - fusion: a burst of falling frost;
  - antimatter: a calorimeter flash that lights the ground;
  - black hole: every light on the machine dims toward the hole for 0.3 s.
  At 1, one payoff in four is a double "big one", for repetition.
- **`acc_recoil`:** the hull kicks 1 block at today's setting and 3 at 1, and the heart's pendulum is kicked.

### Challenge
Turn the 75-second climb into a relay, so every footfall is a link in the chain. Several parts already act on the stamp, but on their own: the valve (970), the carousel (1290), the horseshoe (1386) and the Penning trap (1479). Route the rail past them and make stage k the arrival at part k, which then acts. The 12.5 s stamp becomes a visible cause and effect every time, and the payoff is its last link, landing on a footfall. That is the Rube Goldberg machine Benjamin asked for, at no new cost.

### What I'd need to see
- A tape at 0.25× of each device's last stage step and payoff (±3 s).
- A black hole seed with both a Sling and a Catcher.
- The furnace going out and relighting, and at a full buffer, to check whether `burning` flickers.
- The priming at wake.
- The payoff at lever 0 and at lever 1.

### Confidence
Medium. The payoff interval rests on two token steps on one device. The brightness figures are crude pixel counts. The code paths are certain.

### Questions for the director
1. On each device, what receives the token where its rail ends, within R1 and R2, so that the payoff starts where the token stops?
2. At 4 m a pixel, what should carry each device instead of the trunks' U?
3. How should the furnace banking down look in blocks?

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-acc-parts-r2\ (pay0.png, pay2.png, strip0cut.png, far5.png, six4.png, tok2.png).
