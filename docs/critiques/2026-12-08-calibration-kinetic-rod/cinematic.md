## Cinematic critic: Kinetic strike, tungsten rod from orbit

**Verdict:** rework. A 54 Mt hit from orbit has no moment of contact. The weapon's one unique beat, the rod boring in, lasts a frame or two. The blast goes off at the edge of the frame. After that it plays as a buried charge with a smoke line in the sky.

### Findings
1. [blocking] **The first second doesn't land.** In kin-rod-shallow.png, frames 0.02 s and 0.1 s show nothing at the entry. Only 0.5% of the near field (x 0–330, y 120–300, outside the trail) changes between them. The only new thing is a lone white square about 10 m across, 140 m down the path at 0.02 s: the rod's head (game/src/kinetic.rs:121-128). Kinetic takes the buried path, so its flash is 0 (game/src/drones.rs:1154-1161). The toybox promises "above 12 km/s it vaporises into a glowing fireball" (docs/destructive-toybox.md:49). This rod hits at 15 km/s, yet no fireball shows at the entry from 0.02 to 0.8 s. Needed: a flash at the entry and a back-jet. The rod "blasted back out of the hole" (src/units/kinetic.rs:16) should be a fountain of FIRE-palette blocks up the entry line, not about 60 grey specks at 0.8 s.
2. [major] **The payoff happens off-frame, away from the mark.** The rod is 18.8 m wide and 376 m long (2e9 kg / 19,300 kg/m3 at 20:1). It goes in about 1,000 m (376 × √(19300/2700)), which is about 910 m downrange: 607 px at 1.5 m/px. The entry is at x ≈ 320, so the blast centre is near x ≈ −290, off the frame. At 0.8 s the glowing channel runs off the bottom-left corner. In the wide films the blast's cloud sits on the left edge (rod-earth 40/80 s). The player aims at one spot and the boom comes almost a kilometre away. Needed: frame the strike so the entry and the stop point both show, and show the coming channel during the lead.
3. [major] **Identity: after the bore it's a recolour.** From 2 s on it's the buried recipe: dome, cavity gas, mushroom. Kinetic's only change is `smoke` 0.35 (game/src/cine.rs:179). The dome at 2–5 s reads as one flat mustard wall about 240 m wide, with crenellated column gaps and the strata washed out (frame 5 s, x 0–160). It should read as rock lifting: layers visible, lit only at cracks and underside.
4. [major] **The scar reads as mountains, not a crater.** In rod-earth at 10 s there are two rubble needles about 450 m tall and 50 m wide (x ≈ 145, y ≈ 172→285 at 4 m/px). At 80 s they are two peaks about 190 m above the plain (x ≈ 137 and 220), with the trough floor at plain level. There's no bowl, rim or rays. One good thing: the strata right of the scar bend up hard and sell the "pushing out".
5. [major] **No ejecta curtain.** The rod-earth and rod-noair frames at 20, 40 and 80 s are 98.5% identical (pixels differing by more than 30). Gravity changes nothing visible, and no thrown rock reads in the Earth film from 10 s on. An impact's signature, the cone of rock sweeping out and raining down, is missing.
6. [minor] **Cut-out cloud edge.** At 10 s and 20 s (kin-rod-shallow, right side) the cloud ends in a clean straight edge, then a smooth arc, with a flat grey fill. It reads as a cardboard dome and breaks the no-smooth-shapes rule.
7. [minor] **The aftermath falls apart.** At 40–80 s it's two cotton puffs, detached, with no column. Nothing ties them to the ground or to the strike's lean.

### Spectacle lever
Kinetic has no parts of its own (src/spectacle.rs:58-87). At 0.35 `slow_motion` is 1.0, so the bore is never slowed. Proposed parts:
- `bore_slow`: game speed while the rod bores. Real 1.0, movie 0.1, so the real 0.14 s becomes 1.4 s of white head racing through the layers.
- `entry_flash`: the contact flash, as a burst of blocks at the entry. Real: a small brief flash (impact flashes are real). Movie: 3× the radius with a short white-out.
- `back_jet`: how many incandescent blocks spray back up the entry line, and how fast. Real 1, movie 3.
- `channel_glow`: how wide the channel glows and how long it cools down the palette. Real 1, movie 2.5. The cross-section view makes this unique: a glowing line through the strata.
- `trail_life`: how long the sky streak lasts (TRAIL_S 4 s). Real 1, movie 3.
- `lead_s`: the approach. KINETIC_LEAD_S is 1.5 s, and on a 1 km view the rod is on screen about 0.1 s. Movie: a longer mark, with the sky lighting ahead of the head.

### Challenge
Build it as a two-hit rhythm, the weapon's real story. Hit one is at the mark: flash, back-jet, the ground at the entry jumping. Then a held breath of about a second (slowed): the white head runs the glowing channel through the cross-section, and the eye follows it. Hit two comes a kilometre downrange: the dome swells and bursts. No other weapon hits twice in two places with a visible fuse between. It turns the off-frame problem (finding 2) into the show, and it gives the strike an identity that a buried charge can't copy.

### What I'd need to see
- The same strike with the camera fitting both entry and stop point, at 0.0, 0.02, 0.05, 0.1, 0.2, 0.5 s.
- The approach, 2 s before contact to contact.
- The strike at lever 1.
- A ball and a steep (70°) rod, for variety.
- A frame before impact in the wide view, to measure the scar against.

### Confidence
Medium-high on findings 1–3 and 5: they rest on pixel measurements and the cited code. Medium on finding 4, since there's no before frame.
