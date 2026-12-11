## Cinematic critic: the smoke module (design proposal)

**Verdict:** pass with changes. One world fluid that everything pushes is the right foundation: it makes every new strike play against the smoke the last ones left, so the fiftieth strike looks different from the first. As written, though, the headline interaction would probably not show on screen, and section 6 undoes a standing ruling.

**Grade:** mixed. For nuclear, conventional, buried and kinetic smoke (real kinds), science leads at lever 0 and my spectacle goes on the lever. For the ion and fissure smoke (fiction), I lead on what the smoke does. How it is drawn is art's call.

### Findings
1. [blocking] **The shock pulses and the source velocities will be projected away.** §4 makes the air incompressible (pressure projection), and §5 gives the shock "pulse" as a ring pushing outward. An outward ring of velocity is almost pure divergence, and that is exactly what the projection removes. The present core works the same way (game/src/fluid.rs:252-257). So the smoke would stay "unaffected" by the next blast, which is the thing Benjamin asked for (11 Dec). Fix: the pressure solve aims for a set divergence (∇·u = s). Pulses and expanding sources write s; they do not write velocity. This is the same principle as a pyro solver's expansion field. Also, `AirFront` (src/units/sapper.rs:712) holds arrival times only, with no overpressure history. The negative phase, the "suck-back" that pulls smoke back, needs that history added.
2. [blocking] **§6 brings back the speed Benjamin rejected.** On 10 Dec he said "the smoke movement is way too fast within the cloud". The roll was cut to 0.4 of Hill's and the churn to 0.15, as "a game rule over the physics". §6 removes both and lets buoyancy set the turnover (√(g′L)), which is the physics speed again. Fine cells make it worse: small eddies turn over faster (t ~ L^(2/3)), and quick small eddies make a cloud read as small. The fix (extending the 10 Dec ruling): damp the fine level's motion relative to the coarser level's flow, which the clipmap gives for free. The cloud then rises and drifts at physics speed while its inside moves slowly and heavily. Put this on the lever as `smoke_heft`.
3. [major] **The fine detail follows the camera, not the action.** At 2 m a pixel the view is about 2.56 km wide, and the inner level covers 1 km of it. That leaves roughly 60% of a close 10 Mt scene (glow2, all frames full of cloud) at 16 m cells, 8 px each. Read at the screen's 1 m blocks, that is soft smudge. That breaks look rule 2 (docs/explosion-rules.md:241-252): churn down to about three blocks across. Centre the inner level on the focus (the newest blast or the spotter's mark), or make it 512².
4. [major] **"Cell sizes follow the zoom in powers of two" will make the smoke pop.** Each zoom step resamples the whole field, so the detail jumps. That breaks rule 13, "steady while it changes" (explosion-rules.md:333-338). Fix the levels' cell sizes in the world (for example 4/16/64/256/1024 m), simulate the ones that matter at this zoom, and blend between levels when drawing.
5. [major] **The carried grain smears into streaks.** The proposal keeps the present carried texture coordinate (§2). In out/perf/mt1-frames/shot-025.00.png (crop: out/critic-tmp/cinematic-smoke/mt25z.png), the 1 Mt cloud (about 5.4 km wide: 272 px at 20 m/px) is covered in vertical streaks up to about 150 px (3 km) long. It reads as wood grain or drapery, not gas, and it shows none of the "subtle changes in density" Benjamin chose on 9 Dec. The coordinates need a reset: two phases, each reset on its own cycle, cross-faded, as flow maps do it.
6. [major] **One fluid could make every smoke look alike.** If the smoke kinds differ only in palette and weight, every weapon's cloud is a recolour. Make the kinds behave differently. Steam should evaporate as it mixes and cools (it vanishes at its edges). Soot should hang. Dust should fall out of a cloud's underside in streamers. The ion's vapour should condense into bright flecks near the beam. The streamers also give the aftermath events to watch, not just fading (art-style.md §7, "Consequence").
7. [minor] **The order of work proves the wrong thing first.** Step 1 moves the ion plume, which is already signed off (9 Dec, "fantastic"), so the first film can show nothing new and risks breaking a look he loves. Make the first film two 1 kt blasts 300 m and 2 s apart, with the second shock punching through the first cloud.

### The lever (the proposal names no parts; it should)
- **`smoke_shove`**: how hard a shock and its suck-back move smoke. Real is 1: at a few kPa the air moves metres, which is almost invisible. Movie is about 6: the cloud is torn aside, then drawn back.
- **`shock_crease`**: the shock drawn as a band where it compresses the smoke. Real is about 1.03 times the density, which is invisible. Movie is about 2.5 times: a darker band runs through the old cloud. The shock is then seen only through the smoke, which is the reveal in the second blast.
- **`mover_wake`**: how wide a passing body's wake is, as a multiple of its size. Real 1, movie 4: a flock tunnels through a cloud, and the tunnel closes slowly. It is a swarm moment that repeats well.
- **`fallout`**: how strong the dust streamers under a cap are. Real as the dust's falling speed gives it, movie 3.
- **`smoke_heft`**: see finding 2. Real is the physics' own motion, movie is slower. It is a game rule at today's 0.35, so it may belong off the lever.
- Also move `smoke_life` further toward the movie end: smoke that lingers is what later blasts have to interact with.

### Challenge
Make the interaction between blasts the feature, not something that comes along with it. Keep a sparse field of what is left (cooled smoke and dust over the last minutes) at coarse scale, so it is always there. Then every new strike's shock is seen through the smoke as it crosses it (the crease), shoves it, and sucks it back. In an idle game where the same weapon fires hundreds of times, that is what makes each strike look different. The single-world-grid design allows it, but the proposal never says so.

### What I'd need to see
- Two blasts 2 s apart, filmed with the switch on, at lever 0 and at lever 1.
- A flock flying through a cloud.
- A cloud at 10, 30 and 60 s with the reset grain.
- A zoom sweep filmed frame by frame.

### Confidence
Medium-high. The projection finding is standard fluid behaviour (confidence high). The finding on the speed inside clouds rests on the 10 Dec ruling. The pictures support findings 3 and 5. Nothing here has been built, so how it looks is still to be shown.
