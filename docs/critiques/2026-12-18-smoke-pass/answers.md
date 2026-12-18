## Art director: the smoke module's long haul (answers to the critics)

**The obvious version:** grey cotton that is lit from above at daylight values whatever the sky, with a soft orange disc at the foot of each fire, and old smoke that leaves by turning translucent as a whole. Most of today's build is still this:
- **Value:** burn_g at 15 s has smoke at luminance 60-92 against a night sky of 9-20.
- **Fire's light:** warmth (R−B ≥ 10) reaches only 12-18 m above the flames, in a soft halo.
- **How old smoke leaves:** in soak6 at 312-318 s, old clouds turn see-through as single blobs. The body wind did kill the ceiling (soak6 at 250 s is nearly clear), but I see no banners in the stills.

**Defaults spotted:** three new ones, added to `C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\art-direction\habits.md` as 24-26:
- **24, smoke at the machine's value.** In soak6 at 175 s the Accumulator's legs have a median of 60 and the smoke behind them 56-65.
- **25, daylit cotton at night.** burn_g at 15 s, as above.
- **26, the ghost fade.** soak6, 312-318 s.

Habit 4 (one mid-grey everywhere) also applies.

**Readability at game size** (Python; files in out/art-refs/smoke-longhaul/):
- **burn_g at 15 s, cut to three colours:** the colours are sky 26, ground 6 and smoke 82. The flames fall into the smoke's colour and disappear. Shrunk 8x, the fire is a dotted line at the foot of a grey ball, and the brightest coarse cell is an ember on the slope, not the fire.
- **soak6 at 175 s, cut to three colours:** 93% of the Accumulator's leg pixels take the smoke's colour. The early game's centrepiece vanishes into its own smoke.
- **My mock** (fire-now-vs-mock.png, fire-tests.png): night values, with the warmth worked out from distance and column by column. It's crude: its vertical streaks and the warm left rim are faults of the mock, not of the proposal. Cut to three colours, the cloud becomes the lit warm body and its top merges with the sky. So the top needs a sky-lit rim to keep its outline.

### Three directions
1. **Wright's Night** (recommended): smoke takes its value from the sky it is under. At night it is a dark body that hides the stars, has a silver rim on top, and is warm only where fire or a blast lights it.
   - Reference: Wright, *Vesuvius in Eruption* (https://www.tate.org.uk/art/artworks/wright-vesuvius-in-eruption-with-a-view-over-the-islands-in-the-bay-of-naples-t05846). I measured it: the smoke banner is 47 against a sky of 36 (+11), its upper lip is moonlit, and the glow near the source is 159. Take a dark banner, warmth only near its source, and light on the top edge.
2. **Fanning Banners:** quiet smoke stops rising, spreads into thin layers at its height and is drawn out by the wind's shear.
   - Reference: stack plume types (https://atmos.northernvermont.edu/classes/met130/notes/chapter18/plumes1.html; https://ebooks.inflibnet.ac.in/esp08/chapter/9-plume-behaviour/). Take "fanning": in stable night air a plume spreads sideways with little vertical mixing.
3. **Star-Eaters** (the strange one): at night, old smoke is drawn only as the stars it hides plus a 1-2 block lit rim. A banner would read as a moving hole in the starfield.
   - Unforgettable, but it fails "solid bodies" (12 Dec). Keep it as the end of a banner's life, not its whole life.

### Recommendation
Build 1 with 2 as the way smoke leaves, and 3 only for the last seconds. This is one value plan: sky darkest, smoke body just above it, machines a clear step above that, fire the only bright thing. It makes fire the focus (art-style §7), brings the Accumulator back in front of its smoke, and turns the end of a cloud into an event. It changes a look Benjamin passed on 13 Dec, so **Benjamin picks**: put it behind a tune `smoke_night` (0 = today, 1 = full) and show him burn_g and the soak at both settings.

### Answers to the critics
**Art 1. What should a cloud on 4-8 m cells look like at 1 m blocks?**
- **Neither ws0 nor ws3.** ws0 is flat inside with an edge like cut paper; ws3 is lichen. The target is the fine cloud's own grain (soak5-t045, the right-hand cloud): lumps 6-15 m across inside, edge lumps 2-4 blocks, every lump made by the fluid.
- **The build:** both critics' challenge, which I endorse.
  - A detail density field at block size, over the view's box only, carried by the coarse grid's wind.
  - Stirred by the turbulence the coarse grid can't resolve (Kim, Thürey, James and Gross, "Wavelet Turbulence for Fluid Simulation", SIGGRAPH 2008).
  - Seeded from the coarse density when it first comes into sight (the 15 Dec "resume from").
  - Relaxed toward the coarse density with a 4 s time constant, so the totals match.
  - Drawn wherever cells are coarser than a block, cross-faded over 0.5 s when grids hand over.
- **Until then:** keep the warp off. A flat inside is a lesser fault than slivers.
- **Pass/fail:** at 1 m a pixel, two clouds on different grids in one frame have interior p5-p95 spans within 30% of each other; no 1-px slivers; nothing pops when the zoom crosses 1.0 m a pixel.
- Not recommended: Guerrilla's erosion of a coarse shape (https://www.advances.realtimerendering.com/s2015/The%20Real-time%20Volumetric%20Cloudscapes%20of%20Horizon%20-%20Zero%20Dawn%20-%20ARTR.pdf). It is a layer over the fluid (10 Dec).

**Art 2. How far should a forest fire's light reach, and should it follow the gas?** Yes, follow the gas. Drop the 8 point lights.
- **How:** run the sky-light pass mirrored, as an upward sweep through each grid. Seed it with every cell holding burning fuel plus the top cells of burning ground (lava and the furnace's flame cells too, which fixes cinematic finding 5). Each row is the row below spread over a 3-tap [0.25, 0.5, 0.25] and multiplied by exp(−τ) of the row's smoke. Lobes then shadow the lobes above them, and the light takes the smoke's own form: never a disc (9 Dec).
- **Up the smoke:**
  - FIRE 4 mixed in at up to 50%, only within 8-10 m of the flame tips.
  - FIRE 5 mixed in at up to 35%, up to where τ reaches 1.5, capped at a third of the column's height or 40 m (about 65 px at 0.6 m a pixel).
  - Never brighter than the flames' own seams.
  - Brightness eased over 0.3 s, puffing at 1.5/√D Hz (0.5 Hz on an 8 m patch).
- **On the ground:** the top 2 cells, out to 3 times the flame's height beyond the burning edge (about 12 m here), in FIRE 4 then FIRE 5. In burn_g the rock under the fire is still at value 3, so this isn't showing yet.

**Art 3. Fires in buried pockets: lit walls, or hidden?** Draw them; the cross-section is the premise (§5). But only flame in open air:
- **No open neighbour (a solid burning cell):** it smoulders. One block of FIRE 5 dithered with SOOT, no tongue, no light beyond the cell.
- **An open pocket at least 3x3 cells:**
  - Flames, with the walls lit 1-2 cells deep and never further into rock.
  - Smoke fills the pocket from its roof down.
  - The fire dims to FIRE 5 embers over 5-10 s (no air), which stay 20-60 s.
  - If the pocket reaches the surface, a thin wisp vents at the opening. Reference: the Centralia vent (https://en.wikipedia.org/wiki/File:Smoke_hole.png): a buried fire shows as smoke at its vents.
- **Check burn_g first:** the blocks at (426-436, 295-304) float in black with no outline of a pocket. A mask of open cells settles whether they are smoulder or flame.

**Art 4 and cinematic 2. Held smoke, and how old smoke leaves.**
- **Banners that tear, darker with a lit top. Never a low haze band** (12 Dec seam ruling; 9 Dec "don't need clouds of dust interfering"), and not just thinner (that is habit 26).
- **Rules:**
  - Quiet smoke (its busy hold over) has its vertical velocity eased to 0 over 20 s (`smoke_settle_s` 20), so the wind's shear draws it out.
  - Within 60 s of going quiet, its width is at least 3 times its height.
  - The 240 m eddies tear holes in it.
  - It thins from its upwind end and its holes.
  - The 12 Dec even fade takes the rest over its last 10 s.
- **When smoke covers half the view (a 3 Mt):** it becomes 2-3 layers at different heights, each with its own lit top, with sky between them at least a fifth of a layer's thickness. Never one sheet.

**Cinematic 1. What value against a night sky?** Dark, set by the sky's own value S (0-255, the sky drawn behind it):
- **Values:**
  - Body: S+8 to S+25 (28-45 on today's sky of 20).
  - Sky-lit top rim: up to S+35, at least 2 blocks thick.
  - Underside: at least S+6.
  - Opacity unchanged (solid bodies, 12 Dec), so the stars are hidden.
- **Blend with brighter skies:** factor k = clamp((S−20)/50, 0, 1) blends to today's values on skies of 70 and up.
- **Unchanged:** the hint of hue (1/8) and the ground's light or dark (top of the band for pale dust, bottom for soot).
- **Lights come last, applied after the scaling:** fire, blasts and the ion beam are what make smoke bright.
- **Pass/fail:** the Accumulator's metal (about 60) is at least 15 off the smoke's body, and cut to three colours the flames don't share the smoke's colour.

### What to build first
1. **`smoke_night`.** One term in smoke_draw.wgsl before the lights. It sets the value plan the other answers are tuned against, brings the Accumulator back and makes fire the focus. For Benjamin to pick.
2. **The upward light sweep** (art 2), including lava and the furnace.
3. **Settling and banners** (art 4 / cinematic 2).
4. **The rule for pockets** (art 3).
5. **The detail field** (art 1). It is the biggest build. Night values shrink the coarse grids' flat look (less span to show it in) but don't fix it, so Benjamin's "different resolutions" complaint stays open until this lands.

### Ideas for the cinematic critic
- **The cloud goes out.** A night blast's cloud glows from its fireball, then as the fire dies it goes dark from the top down and becomes a black shape eating the stars, with a silver rim.
- **The furnace as a lantern.** The Accumulator walks under the underside of its own stack smoke, lit from below.
- **The breach.** Cutters open a pocket full of smoke and fire: a black puff and one tongue of flame out of the hole, on the lever.
- **The forest front.** Swarm machines silhouetted against a warm underside, the cinematic critic's `fire_soot` wall overhead.

### Confidence
Medium. The value measurements and the three-colour losses are firm. The night values come from Wright and a crude mock, not the game: test `smoke_night` on burn_g and the soak at 0.6, 1 and 4 m a pixel. The banners and the detail field are unfilmed proposals.
