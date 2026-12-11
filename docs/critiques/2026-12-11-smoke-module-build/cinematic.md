## Cinematic critic: the smoke module (build)

**Verdict:** rework. The thing Benjamin asked for, smoke that visibly reacts to shocks, can't be seen at the default lever. Blast clouds no longer rise into a shape.

**Grade:** nuclear, conventional, buried and kinetic charges are **real**, so science leads at lever 0 and my spectacle goes on the lever above 0. The ion cannon is **real physics, never built** (docs/destructive-toybox.md:43), so I lead on its smoke's look where physics leaves it open. Art decides how it is drawn. What works: the ion plume's chaos at 6 to 12 s (tendrils, smoke thrown out sideways, ion.png). It extends his 9 Dec rulings well.

### Findings
1. [blocking] **Conventional clouds don't rise.** At lever 0 a 1 kt charge leaves a puff about 117 x 100 m (45 x 40 px at 2.6 m/px, two-1kt-lever0-frames/shot-003.00). It is gone at 10 s and a faint wisp at 20 s. The 10 kt charge at 5 s is a smear about 200 x 75 m lying on the ground (10kt-frames-frames/shot-005.00, crop). Neither has a cap or a stem. explosion-rules.md §4 (lines 394-402) promises "a cap of smoke that rises on ... on a stem", and Benjamin chose the rising pure-fluid cloud on 10 Dec. My likely cause: smoke.wgsl:201-207 mixes at α·|v|/r_loc, where |v| is the whole air speed (wind plus the blast wind) and r_loc is 0.25 × the height above the ground. Close to the ground that strips the heat and the smoke within a second or two. Mix on the rise speed relative to the air around it, and take r_loc from the source's size near the ground.
2. [major] **The shock hitting a cloud doesn't read at 0.35.** smoke_shove is 1 at both 0 and 0.35, and the lever-0 film shows nothing you can read. At lever 1 the first cloud is combed into parallel horizontal fingers (crop of lever1 shot-003.00) and blown out of the frame by 10 s, leaving the blast site empty (shot-010.00). The front is a set radial shift that doesn't go through the pressure solve (smoke.wgsl:483-506): smoke slides out and back as one block and keeps no lasting churn. The stage-2 film the design promised (a 10 kt charge beside a standing plume) isn't in the evidence.
3. [major] **Sources show as perfect discs.** The ion at 2 s is an evenly filled disc about 800 m across (400 px, ion-frames/shot-002.00). The 1 Mt at 5 and 10 s is a smooth dome about 4 km across over its fireball (my crops of 1mt shot-005, shot-010). That is a drawn circle, which his 10 Dec "sprites" ruling forbids in spirit. Feed a source as many puffs with a ragged edge, and let the air shape the outline.
4. [major] **The 1 Mt has lost its identity.** From 30 to 120 s it is a flat-topped grey "tooth" about 3 km tall, evenly speckled, with no cap, no stem, no glow and no drift (1mt.png). The most famous silhouette in the toybox doesn't read.
5. [major] **The smoke looks flat inside.** The ion smoke is one brown tone with marble-like swirls (crop of ion shot-030.00). There's no lit top or dark underside, so it doesn't feel like volume (his 9 Dec ruling, "subtle changes in density"). How it is drawn is art's call; that it reads dead is mine.
6. [major] **Steady pace isn't secured.** Steps are whole 1/60 s (mod.rs:466-476), and nothing in smoke_draw.wgsl carries the smoke on between steps, though the design promises it at any screen rate. When more than 1 s is owed, the time is dropped (mod.rs:477-480), which is a jump. That is exactly his 11 Dec complaint. In the 10 kt film, the pixels changed between frames 1/60 s apart range from 34 to 119. The smoke is too small in that film to say more.
7. [major] **Staircase at the ground.** In swarm-1mt at 20 and 40 s the smoke's lower edge steps in rectangles 120 to 400 m wide, with sky-coloured boxes inside the ground. I can't tell whether this comes from the smoke's coarse ground mask or from the ground's own drawing. Either way it is the ugliest thing in the set.
8. [minor] **The ion's aftermath swallows the screen.** By 30 to 40 s it is an opaque brown sheet the width of the view. He will watch this digging tool constantly (9 Dec), and the shaft is no longer the focus.
9. [minor] **Fallout reads as static.** Sparse dark blotches at the top of swarm-1mt shot-020.00 (art-style §7, "one body").

### Lever (above 0)
- smoke_shove at 6 throws clouds out of the frame. Cap the distance a cloud is moved and spend the movie end on the parts below.
- New parts:
  - `shock_curl`: swirl left in standing smoke where a front crosses it. Real: the physical amount. Movie: 5x.
  - `suck_back`: the negative phase pulling the cloud back in and up into a column. Movie: 3x.
  - `smoke_heft`: buoyancy for conventional clouds. Movie: 2x, to get a real mushroom.
  - `cloud_glow`: the fireball lighting its smoke from inside. Movie: lasting 3x as long.

### Challenge
When a shock crosses an edge between hot smoke and cold air, it leaves spin behind (baroclinic vorticity, ∇p×∇ρ; Richtmyer-Meshkov). Putting that spin into the fluid at cloud edges as the front crosses them, instead of the set radial shift, would make a hit cloud curl into rolls and keep churning after the shock has passed. That is real at lever 0, scalable on the lever, and the lasting reaction he asked for.

### What I'd need to see
- At 0.35: a 10 kt charge beside a standing plume.
- 1 kt and 10 kt at 0.35 out to 60 s, framed on the cloud.
- A flock flying through a cloud (the swarm film shows no drones).
- The 10 kt pace film on a 144 Hz screen with a big cloud in frame.
- swarm-1mt with smoke_v2 off, to find where the staircase comes from.

### Confidence
Medium. The frames are clear. The causes I name (entrainment, the shift-only front, no carrying on between steps) come from reading code, not from tests.
