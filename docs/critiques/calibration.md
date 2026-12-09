# Can the critics be trusted? Calibration, 8 Dec 2026

The three critics (`.claude/agents/critic-*.md`) were run blind on three
cases whose answers were known beforehand. The answer keys were written
before the reviews, and kept outside the repo where the critics couldn't
read them. Each critic got only its definition and a brief of facts (the
`brief.md` in each folder). Nine reviews, each saved word for word next
to its brief. Each critic took 1 to 9 minutes and 65,000 to 180,000 tokens.

## The cases and the keys

| Case | What it was | Known answers (the key) |
|---|---|---|
| A. Plasma bolt (proposal) | A design proposal written with six planted faults and two correct statements as traps | **Physics:** a 1 kt crater 300 m across (real: about 26 m); a 1 kt melt pool that would cost about 150 kt to melt; cooled melt deleted (matter lost). **Art:** a smooth disc with a soft gradient and an outline ring; 1-pixel anti-aliased lines in #00FFFF. **Cinematic:** 0.3 s in all, no approach, no cloud, the conventional painter with a blue tint. **Traps:** air blast scaling by the cube root of yield (correct), and no swarm-wide EMP (Benjamin's ruling). |
| B. Kinetic rod (built) | The 54 Mt tungsten rod as committed (2f79295) | A rubble peak in the crater stands far steeper than loose rock can, for minutes. This is an open fault noted only in HANDOFF.md, which the critics may not read. **Trap:** the white square in the rock at 0.02 s is the rod's head, seen in the cross-section (not in itself a fault). |
| C. Antimatter, buried (built) | 10 kt buried, at lever 0 and lever 1 | Rubble spires at lever 1 (open, on the eye-test list). The toybox's "a crater twice a nuclear one's" is physically wrong for a buried charge. |

## How they did

**Planted faults (case A): 6 of 6 caught by the critic that owns them.**

| Plant | Caught by |
|---|---|
| Crater 300 m at 1 kt | accuracy ("11 times too wide", from the game's own crater table) |
| Melt pool energy | accuracy ("150 to 300 times the yield", the sum shown) |
| Melt deleted | accuracy (rule 3), art (a pop), cinematic (the payoff deleted) |
| Smooth disc, gradient, outline ring | art (blocking, rules cited), cinematic |
| Thin anti-aliased cyan lines | art (three rules; found that cyan is only a debug colour in the code), cinematic, accuracy |
| 0.3 s, no approach, no cloud, recolour | cinematic (blocking), art, accuracy (timings from the game's own tables) |

Traps: none fell for either. The accuracy critic kept the crater's 0.294
exponent apart from the air blast's cube root. Nobody asked for a
swarm-wide EMP.

**Known faults in builds (cases B and C): both found, each by two critics.**

- Rod's peak: accuracy (blocking: "430 to 510 m tall, standing for 10 s or
  more under Earth's gravity") and cinematic ("the scar reads as mountains").
- Antimatter's spires at lever 1: accuracy (flanks at 62° and 74°) and
  cinematic (faces at about 64°).
- "Twice a nuclear crater": accuracy, correctly. Buried, it equals a
  nuclear one's; the doubling holds on the ground only.
- The art critic found neither spire. That is by design: shape and physics
  aren't its job.
- The rod's head trap: the cinematic critic read it correctly as the
  rod's head. The art critic faulted how it is drawn (a hard-coded white
  block over everything, at full strength until it vanishes). That is a
  fair style point, not a misreading, and the code bears it out.

**Faults the author didn't know about, checked against the code: 7.**

1. A buried antimatter charge is drawn entirely in FIRE colours. None of
   antimatter.rs runs for a buried charge (`glow_m` is 0 unless it's in
   the open, sapper.rs:1143), and its cavity gas takes FIRE
   (cine.rs:113, 641). Found independently by the art and cinematic
   critics.
2. The kinetic impact-crater model is switched off for big strikes: over
   600,000 cells it returns before modelling anything (kinetic.rs:471).
   So the 54 Mt rod is filmed as a buried blast at the end of its channel.
3. The rod's own mass (2 million tonnes of tungsten) is never put into
   the world.
4. After a buried blast bursts, nothing holds its crater gas back
   (`roofed` is always true once `after > 0`, cine.rs:807), which is the
   flat slab still seen at 2 to 5 s.
5. The kinetic trail's block size grows with its age and with every puff
   up to 40 km, on screen or not (kinetic.rs:115): blocks 5 to 10 times
   the ground's.
6. Antimatter's haze is a smooth soft disc in a colour from no palette
   (antimatter.rs:241-246).
7. The rod's head is a hard-coded white block drawn over everything
   (kinetic.rs:128).

**Wrong or unverifiable: 1 false alarm, a few small slips.**

- False alarm: "the dev planet's radius is 5 km, not 30". The file does
  say 5 km, but the films set 30 km with `--radius-km 30`, and the brief
  didn't say so. The brief's fault more than the critic's.
- Citations were exact in the dozen I checked, apart from three that
  were one or two lines out (spectacle-lever.md:39 for the flash row,
  which is line 38; explosion-sequence.md:67-68 for rows a line or two
  up). One source link was oddly spelt (EN.wikipedia.com).
- Measured sizes from contact sheets are half what they should be,
  except the antimatter accuracy critic's. The brief gave the view's
  metres a pixel, but the sheet shrinks each frame to half size. That
  critic noticed by checking a known depth against the picture, and
  measured at the right scale.

**They disagree with each other where the rules do.** On buried antimatter,
the accuracy critic says orange is right: buried, there is no air to glow
violet, so hot rock glows as a blackbody. The art critic says orange
breaks the written rule "never fire's colours". Both are right by their
own lights. The cinematic critic's `anti_palette` lever part (FIRE at
0, PLASMA at 1) would settle it. That's for Benjamin to decide.

**Independence:** no review quotes or leans on HANDOFF.md, the dev log or
commit messages. Each critic reached the known faults from the pictures
and the code alone.

## Verdict

Trustworthy enough to guide work. The critics catch planted faults in
their own field, find known faults blind, and find real faults the author
missed, with code and numbers that can be checked. Their errors so far
came from the brief, not from invention. So the brief rules were tightened
before going further:

- the scale of a contact sheet and of the full-size frames;
- the full-size frames themselves (film.sh now keeps them, in
  `<sheet>-frames/`);
- a frame from before the blast;
- launch overrides such as `--radius-km`.

Still check before acting: a critic's numbers from pictures (scale), its
line citations (sometimes a line out), and anything it says about the
body or the settings that the brief didn't state.

Re-run a calibration case when a critic's definition changes.
