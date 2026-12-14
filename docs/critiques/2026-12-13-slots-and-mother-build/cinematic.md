## Cinematic critic: cutters as slots (stages 2-5) and the mother swarm's second pass

**Verdict:** rework. The mother swarm's flinch now lands on time and comes back in a satisfying way. But slot cutters that live through a blast are never thrown, so the moment a blast hits the working swarm falls flat. The sortie waves also blur into a steady conveyor, so the locust look the stage was built for doesn't show.

**Grade:** invented device. Science leads on the ground and the mass books. I lead on the machines themselves: how the swarm works, reacts, dies and heals. How it's drawn is art's call.

### Findings
1. [blocking] **Slots that survive a blast are never thrown.** In src/units/sapper.rs:9189-9211 slots on a trip (kind 4) and slots in a cloud (kind 5) are only rolled for a wreck. Flown cutters (kind 0, line 9185) and haulers (line 9219) also get `push(...)`. No slot is ever pushed, and the screen only throws ids that have a push (game/src/drones.rs:1028). What you see in work.png: at +0.5 s, +1 s and +2 s a tidy single file of cutters flies straight into the fireball about 10 m from the 1 t charge, untouched (my crop: out/critic-tmp/cinematic-slots/shot-000.50-stream.png). Design-v2 stage 4 promised "thrown dead with the survivors". **Fix:** send the same Push for kinds 4 and 5 and draw slots through `blown`.
2. [major] **The sortie waves read as a conveyor belt.** A wave lifts every 3-7 s and is strung out over 1.6 s (src/units/slots.rs:29-31). But one trip takes about 20 s: roughly 60 m each way at 20 m/s, plus a 13 s cut (data/economy.toml:35-37). So three to six waves are in the air at once. In work.png the stream from hauler to face is equally full in all nine frames from 0.5 to 10 s. I'm extending the 13 Dec locust ruling and the 9 Dec "seen a lot needs rhythm" ruling here: the beat has to be longer than a round trip.
3. [major] **The face is a row of beads, not a feeding frenzy.** Each slot hovers alone on its own reserved cell, evenly spaced along the surface (out/units/arms/snap-4.png; work2/snap-4.png). Shoves only happen every 12-18 s per flock (drones.rs:2874). The ruling asks for cutters "competing for ground and space".
4. [major] **The flinch dissolves into dust instead of breaking into pieces.** At 2.5 s in flinch.png the band is about 95 m further out and has spread from about 22 m thick to about 150 m (1.5 m a pixel). It is an even speckle; one gap shows only at 4 s (crop: out/critic-tmp/cinematic-slots/flinch-zoom.png). Two causes in game/src/swarmview.rs: each cell gets its own scatter of ±0.15×push (lines 480-482), and the pieces are 6-150 m long (line 452), wider than the band. Cut the per-cell scatter to about 0.03 and size pieces at 3-5× the band's half thickness, so solid clumps fly apart with clear sky between them. That is Benjamin's "break apart … not just stretch".
5. [major] **No new lever parts.** The response accepted spectacle_feed, _death, _heat_glow, _sortie and _fling "as the stages land". Stages 2-4 landed, but only swarm_flinch and swarm_boil are on the lever (git diff of src/spectacle.rs).
6. [major] **The losses in an immolation don't read.** I couldn't find storage breaking up or the stockpile raining down in any frame of immolate.png. At 1.5 m a pixel a fallen 1 m cell is two-thirds of a pixel. The loss also doesn't last: swarm matter goes 253 → 162 kt by 3 s and is back to 254 kt by 45 s. The band disappears from view at 12 s and is back thicker than before by 25-45 s, so the "thinning a bit" Benjamin asked for never shows.
7. [minor] **The flinch hits its cap at today's lever.** The throw is `(0.15*reach).clamp(15,300)` (swarmview.rs:460), and reach = 2·air_m·lever. Whenever air_m is over 1 km (which a 10 kt blast very likely passes; I didn't measure it), pushing swarm_flinch toward 1 adds reach but no extra throw. Scale the 300 m cap with the lever.
8. [minor] **A death is just a vanish and sparks.** drones.rs: 10 sparks and a small light, then the slot is gone. The beat that was promised (eye stutters, it drops, it becomes scrap where it lands) wasn't built. No film shows a slot dying close up.

### Lever parts I propose (what each does at 1)
- **slot_fling:** survivors thrown 3× the real push, tumbling with flickering eyes, then a swirl back. With it, the dive back into the crater at +3 s (blast.png) becomes a real beat: scatter, hesitate, flood back in.
- **sortie_surge:** the whole flock lifts on one beat every 25-40 s, with quiet gaps between waves; totals kept.
- **slot_death:** eye stutter, a 2-3 block smoke trail, a tumble and a flash where it lands.
- **swarm_scar:** the burnt stretch of the band drawn charred (dark blocks, the odd fire cell winking out), healing in from its edges over up to 60 s, whatever the books say.
- **stock_rain:** at far zoom, falling stockpile drawn as 2×2-block chunks with dust trails; the mass is unchanged.

### Challenge
**Stage the face, not the slot.** Leave the cells reserved as they are. Draw each hovering slot from its flock's queue at the face: piled 2-3 deep where cells are being freed, darting between neighbours, now and then one knocked out, all on game time and settled by the slot's own cut times, so what gets cut is the same. It costs nothing in the simulation, and the player watches the face hundreds of times. Where it can be seen through: at 0.1 m a pixel a slot drawn away from its cell when its chips fly. So aim the chips at the drawn slot's bite.

### What I'd need to see
- blast.png again once slots are thrown.
- A 30 s strip of a flock at 0.1 m a pixel, one frame a second, to see the waves.
- immolate.png from 6 to 30 s at 1 s steps, plus the game's printed line (tonnes fallen).
- flinch.png and blast.png at spectacle 1.
- A slot death at 0.05 m a pixel.

### Confidence
Medium-high. Findings 1, 2 and 5 rest on code and agree with the frames. Finding 6 is low: the fall may be there below pixel size.
