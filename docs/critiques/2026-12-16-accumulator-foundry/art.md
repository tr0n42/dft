## Art critic: the Accumulator and the energy storage ships, redrawn (build stage)

**Verdict:** rework. The massing and the stacks for the furnace and fission devices moved toward the direction. But the main point of the direction, a censer heart that lights a dark machine from below, doesn't show on screen. The legs still read as a table, and three of the five hearts aren't the lightest thing on the machine.

**Grade:** invented device. So spectacle leads on the device and art decides how it's drawn: blocks, palettes, light and motion. I judge against art-style.md, explosion-rules §2 and the direction's style choices 1-11 (choice.md, 16 Dec). docs/art-direction/style-choices.md holds no standing choices yet.

### Findings
1. [major] **The shins are long rigid bars (10 Nov mandate; choice 4).** In viewer tier0 0.25 frame-00 the front-right shin runs from its knee (y240) to its ankle (y680): 110 m, leaning only 3°, and 32-40 px (8-10 m) wide the whole way down. The rear shins are the same, standing almost vertical. The 2 m swellings every 18 m meet the wording of choice 4, but they don't break up the bar. It doesn't taper from the hip either. The silhouette is still the director's "table with chimneys". At 2 m/px (film-0125) the legs are thin dotted rods. I tried `--set accumulator.thigh=72,shin=78,thigh_w=16,knee_w=11,shin_w=5,swell_every=12,swell=3` (out/critic-tmp/art-accfoundry/var1/accumulator.png). It bends every leg and the machine reads as a walking beast instead of furniture.
2. [major] **The heart lights the empty air, not the belly (choice 6).** On film-0080 the hull's blocks next to the heart average RGB (64,68,66), and the ones far from it (62,65,65). There is no warm tint. The light pushed at energy_art.rs:965-969 shows only as a brown haze in the open air (L 32 against space at 15, film-0010). That is the reverse of art-style §2, which wants light strong on solid blocks and only a faint haze in open space. In the viewer the belly's bottom edge is the darkest band (L 43-57).
3. [major] **The tier 2-4 hearts aren't the lightest value (choices 6 and 7).** I measured the median heart luminance on each device's viewer frame-00, against the hull's 81: fission 170, fusion 74, antimatter 61 (only 26 m² of it above 120), black hole 52, with a 1-block rim. The fusion and antimatter hearts read as grey hardware with a speck of light in it. In the sheet, the black-hole heart plus its side bar spells "IO".
4. [major] **The fission heart is the "obvious version" the direction named.** acc-refit frames 6-8 show a round striped ball with a tail lobe: the director's "fish". In the refit strip the furnace heart has that same shape, recoloured yellow, not the barred firebox from the sheet.
5. [major] **The heart pops between frames (4 Dec; explosion-rules §2.11).** The whole heart jumps one palette step at once on the beat. Its mean colour goes (240,175,66) to (240,214,128) over frames 99-100, then back in one frame (109 to 110). In the refit it turns from FIRE to ION in one frame (7 to 8), with no crack and no held beat. It should switch block by block in a dither order over several frames, fast in and slow out.
6. [major] **In the game the tendons can't be seen, so the heart floats (choice 7).** The tendons are drawn in Sinew.lit(0.5,-1) (energy_art.rs:897-907), dark on dark. In film-0010 and film-0080 nothing joins the orange box to the hull.
7. [major] **The stack smoke is a flat silhouette (12 Dec, the "invisible box").** film-0080: the plume is one grey, RGB 85-93 throughout, with smooth edges and no lit top or dark body. In frames 62-110 it is large one moment and nearly gone the next. The near-white foot dust (L 197, film-0098) carries hard black X-shaped tears.
8. [minor] **The hull is plain panels (15 Dec, "they look awful").** It is mid-grey plate with vertical seams and nothing biomechanical on its face. The legs are the same value as the hull (L 81 against 81), so they don't separate from it. The stacks sit mid-deck, not as corner towers. The furnace chimneys are straight, not tapered.
9. [minor] **Ships.** An empty ship's body measures L 22 against space at 18-20 in film-0145; it shows only through its grey bands. It is an even ellipse with evenly spaced bands and no segmented tail (art-style §3, line 199). The bands sit side by side rather than overlapping, with no lip shadow.
10. [minor] **Code.** energy_art.rs:46-48 copies FIRE, ION and PLASMA instead of using look.rs's palettes, so the two can drift apart. Two colours are hard-coded: the fuel at :921 and the stack light [255,150,70] at :991. The heart's mix(Dark, glow, 0.55+0.45·fill) at :885 gives colours that are on no palette when charge is low. Smoke and dust do go through smoke::stack_full and smoke::foot_dust, and the lights through fx::emit (drones.rs:1915). Those are right.

### Challenge
Make the heart light the machine by recolouring its own blocks. Belly and inner-leg blocks within reach of the heart would step one or two shades toward the device's palette, chosen block by block in a dither order and pulsing with the beat. That extends the 9 Dec ruling: light on a medium shows as the medium's own blocks changing. It works whether or not the light pass reaches the machine's blocks. It also delivers the value plan at every zoom, which the "table" fixes alone can't do.

### What I'd need to see
- A tape at 0.6 and 2 m/px of fusion, antimatter and black-hole Accumulators in the game.
- A ship in the game at full charge.
- A night frame showing whether the heart's light reaches the ground.
- The game's walk cycle at 1x, frame by frame, to check the hold and settle.

### Confidence
Medium-high. It rests on pixel measurements of the game and viewer frames, one viewer variation, and the code at the lines cited. I couldn't check whether fx::emit lights machine blocks at all.

### Questions for the director
1. Legs: do you want the strider-like backward knee in var1/accumulator.png, or the arched buttress your direction described? Which shin-to-thigh ratio?
2. Should the heart's light show as the belly's own blocks stepping toward the device's palette, as in the Challenge? How far up the legs should it reach?
3. Fusion and antimatter hearts: how much of the heart's area should the lit core fill (half?), so it stays the lightest mass?
4. Black-hole heart: what replaces the 1-block ring and side bar that read as "IO"? A thick ragged rim, or a lit cradle?
5. Ships: a segmented tail as art-style §3 asks, or does the honeypot abdomen stand without one? Should the plates overlap visibly with a shadowed lip?
