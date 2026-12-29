# Benjamin's taste: art

Read before every review. Newer entries outrank older ones where they
differ; his words outrank your own defaults. Cite an entry (date) when it
decides a finding. If an entry and a written rule (docs/art-style.md)
disagree, say so in your review rather than choosing silently.

## Rulings

- **10 Nov 2026.** Smooth circles and clean gradients "conflict with the
  chunky look of everything else." Lights, smoke, lasers and liquids are
  made of blocks. *Lesson:* blocks always, at every effect. (Folded into
  docs/art-style.md.)
- **10 Nov 2026.** "adjust your elements in general to have a more
  biomechanical appearance instead of purely industrial... we'll keep this
  mandate for future machines." He had a storage ship's straight gantry
  removed. *Lesson:* every machine biomechanical; long rigid bars are a
  finding. (Folded into the art critic's definition.)
- **4 Dec 2026.** He rejected crater art drawn to a set shape ("an animated
  GIF pasted on top"), plumes that don't follow the terrain, and light
  shining through rock. *Lesson:* effects take the world's real shape that
  frame. (Folded into docs/art-style.md.)
- **4 Dec 2026.** Things changing size or rotating by small amounts between
  frames read as "blinking", "sprites that rotate by small amounts".
  *Lesson:* nothing pops or shimmers between frames.
- **9 Dec 2026, the spotter drone's mark.** "rapidly expanding circles in a
  higher tempo to indicate the point of impact kind of like the [reticle]
  that you have now just more animated and a little bit bigger, possibly
  using an Alpha mask to highlight the ground instead of a dedicated
  sprite." *Lesson:* a marker on the ground is the ground itself lit or
  tinted, not a sprite laid over it.
- **9 Dec 2026, the ion cannon's light through its smoke.** Shown a second,
  wider ION-palette column drawn where the beam crossed its smoke: "It
  makes it look like the beam is two different width. Find a way to
  illuminate the smoke without it looking like a fatter version of the beam
  itself and scale it with the actual beam [width]." *Lesson:* light on a
  medium (smoke, dust, water) is shown by the medium's own blocks changing,
  never by a second copy of the light source's shape; its reach scales
  with the source's size.
- **9 Dec 2026, the ion cannon's plume.** "the smoke plume looks like a a
  weather balloon" (one smooth teardrop of smoke rising from the mouth).
  *Lesson:* a plume that reads as one simple rounded shape is a finding;
  big smoke needs lobes, forks and ragged structure. (Shared with the
  cinematic critic.)
- **9 Dec 2026, the ion cannon's smoke** (looking at the forked plume:
  a column and two side lobes, lit blue by the beam). "Make the smoke from the ion beam far more chaotic. My thought is that a lot of material would be caught up in the smoke, disrupting it, and making it go in all kinds of directions. It would contrast nicely against a very ordered beam of energy to help demonstrate the chaos that It can unleash."
  *Lesson:* smoke laden with debris is drawn as broken, churning, many-directional masses with debris in it, not smooth regular forms; let the order of the thing that made it (a beam) stand against the disorder of what it made.
- **9 Dec 2026, the ion cannon's fluid plume** (shown side by side with the earlier puff version). "That fluid smoke system is fantastic. Can we retrofit it into other explosions?"
  *Lesson:* smoke that moves as a fluid (carried by its own wind, curling, torn by debris, its texture travelling with it) is the look he wants for smoke; prefer it over shapes painted on.
- **9 Dec 2026, choosing the fluid plume (B) over the puff painter (A).** "I like B for its subtle changes in density making it appear way more volume metric and alive than the A-frames. Treating smoke like a fluid with real gasses seems to be a great system if we can make it perform well."
  *Lesson:* subtle variation in density inside the smoke is what makes it read as volume and alive; prefer density-driven shading over flat fills or painted shapes. Performance matters: it must run well.
- **9 Dec 2026, the ion beam** (looking at 20 and 60 m beams drawn as a chain of puffs). "Last thing I'd suggest is that the beam itself be contiguous. Thicker beams look like blobs"
  *Lesson:* a beam (or any ordered energy) is one continuous body with straight, steady edges; never a string of round puffs. Its order is the contrast with the chaos round it.
- **10 Dec 2026, the blast's fluid cloud** (looking at the 1 kt cloud with its knots: round lumps of smoke drawn as bodies of their own over the fluid, for a cauliflower cap). "I don't like those puffs of smoke coming off the muschroom cloud. it kind of usurps the fluid concept of the smoke." "looks like there's sprites drawn over the fluid sim and it's ugly." Shown the cloud with no knots (a smooth thumb, thick or thin), he chose pure fluid, with its churn made in the fluid itself.
  *Lesson:* nothing drawn over the fluid as a separate body: any lump, billow or texture must come out of the fluid itself. A detail layer that reads as a sprite breaks the whole idea, however much texture it adds.
- **10 Dec 2026, the pure-fluid blast cloud** (watching it at real speed, its cap rolling round Hill's vortex at full strength plus a churn at 0.6 of its rise speed). "the smoke movement is way too fast within the cloud." The roll inside was slowed to 0.4 of Hill's and the churn to 0.15 of its rise speed; its rise and drift kept.
  *Lesson:* motion inside a big cloud should read slow and heavy; churn you can watch spin round in a few seconds reads as small and fast, whatever the physics gives. A game rule over the physics here.
- **12 Dec 2026, the smoke module's clouds** (test-smoke-module.bat, 1 kt blasts on the wooded hill). "the smoke looks a bit too transparent in all cases. I think you need to consider where the detonation occurred to color the cloud and alter its opacity to imply what kind of material may be mixed up into it."
  *Lesson:* clouds should read as solid bodies, not washes; their colour and how opaque they are should come from what the blast dug up (the ground's own materials), so a cloud tells you where it came from.
- **12 Dec 2026, the smoke module's fade.** "after a period of dissipation, the cloud's fade out is erratic and looks zoomed in ... Make smoke last at most 60 seconds. ensure it fades out evenly on a decaying scale, meaning it's visible fully then fades off evenly and rapidly."
  *Lesson:* a cloud ends as a whole: fully there, then gone quickly and evenly, never thinning at its edges first into blotches. A game rule over the physics (real clouds stand for minutes).

- **12 Dec 2026, evening, a 3 Mt cloud in the new smoke module.** "I'm watching a 3mt explosion fill in what looks like an invisible box, where it's filling to the top left corner of said invsible box." (It was drawn one flat, fully opaque tan, its sky light and shade lost to a clipped colour step, so only its outline changed as it grew.)
  *Lesson:* a big cloud drawn as a flat silhouette reads as a container being filled, not a body of smoke. Its inside must show light and shade (lit top, darker body) at every size.
- **12 Dec 2026, night, the smoke's dither.** "I see that the smoke can be mottled particulate. we need to blend it better because it looks like static."
  *Lesson:* dither that changes block by block at pixel size reads as TV static, not smoke. Steps between shades and opacities must come in patches several blocks across that move with the smoke.
- **12 Dec 2026, night, smoke along the ground.** "what's this speckling at ground level?" (a band of smoke drawn behind the ground's tiles, under their lavender haze, speckled where it changed over to the smoke drawn in front).
  *Lesson:* smoke must meet the ground cleanly at the ground's own blocks; no band of differently tinted smoke along the surface, and no speckled seam where two ways of drawing meet.
- **12 Dec 2026, night, the smoke's colours** (dust in the ground's colours, soot brown-black). "let's make the smoke desaturated. the colors are too bold and it looks like candy. I like the variation in density and color, but it probably just needs to be grayscale with maybe the smallest hint of color."
  *Lesson:* smoke is near-grey: keep its variation in density, light and shade and in how light or dark it is, but only a trace of hue (about an eighth). Saturated smoke reads as candy. This overrides the earlier "colour from the ground blasted" in hue; the ground still sets how light or dark and how opaque.
- **12 Dec 2026, night, banding inside clouds.** "okay now work on blending the layers. the striation within the cloud look very artificial." (Opacity in quarters and six shades, each a hard contour across the cloud.)
  *Lesson:* inside a cloud, opacity and shade blend smoothly; visible contour steps read as artificial. Hard-edged world blocks stay, but the stepped-palette rule does not apply to smoke's shading. Texture must come from the smoke's own moving grain, smooth, not from bands.
- **12 Dec 2026, night, smoke frame to frame.** "im seeing pulses where the smoke changes texture. work on blending and preventing pop in, pulsating textures, and patchiness. run through multiple types of explosions and observe the frame to frame. ... the physics are pretty good but we need to get it looking better inside."
  *Lesson:* judge smoke in motion, frame by frame, not from stills: nothing inside a cloud may pulse, pop or switch texture in patches as it moves (texture phases cross-faded, never swapped; shading updated every frame). A still that looks right can still flicker.
- **13 Dec 2026, cutters and haulers.** "they should be mostly settled, I just want them to fall into visual parity with the game as it stands. furthermore, I think we need to make sure that EVERY bot type can be procedurally generated while maintaining identity based on our functional and art vibes." Then: "remember that grimy Noita-style art we worked with before. I think it carried into the mockup. the art critic needs to analyze the current art style for the sapper and the sawrm-based stuff that we beuilt a proceduralengine for"
  *Lesson:* the machine style to hold to is the grimy, Noita-like pixel look of the mockup's procedural machines (swarm-foundry: refineries, storage ships, fabricators, replicators) and the sapper. The older cutters and haulers are judged against that, not the reverse. Variety must come from generation, and each class must stay recognisable by what it does.
- **13 Dec 2026, the generated cutters at 4-5 m in 1 m blocks.** "look at the cutters again. I think you can maintain the complexity of them if you draw them on a different scale than the blocks. I think this would be the only unit type we violate the art rule for given how many we need to have and how small I meant for them to be in the first place."
  *Lesson:* cutters alone may be drawn finer than the ground's grain (about a metre, quarter-metre cells), keeping their detail; they are meant to be small and numerous. Everything else stays at the ground's grain. (Written into docs/art-style.md §1.)
- **13 Dec 2026, after cutters moved between flocks were shown by stand-ins and couriers instead of flown.** Earlier the same day: "since it's so rare that we are scrutinizing the flock elements (and instead enjoying them as a whole), I think you could emulate a machine move by building sprites that aren't entities but closer to couriers ... No human can track all the cutters so shortcuts like this could save cycles." Then: "if you look at SimCity 1-4's statistical modeling of visual objects, I have no problem with simulating things with loose accuracy as long at the visuals are compelling enough to mask the shortcuts. The accuracy critic still needs to evaluate the result but the other critics can suggest cheats like this to enhance the pretty factor while still having the same outcome without the cycles dedicated to per-meter or per-drone accuracy. We've been doing this the whole time and I'd like to look for shortcuts that the human eye cannot discern."
  *Lesson:* propose visual cheats (stand-ins, statistical crowds, staged effects) where they look as good or better at the zoom seen; the art rules still hold for what is drawn.
- **13 Dec 2026, how cutters should behave.** "cutters should behave like ravenous insects, locusts would be the closest thing, but we want some elegance and artistry in their formations and flight patterns. terrifying elegance with some primal hunger mixed in. We did some of this earlier in flock movements and formations along with cutters competing for ground and space."
  *Lesson:* cutters move as a locust swarm: hungry, competing for ground and space (the shoves), surging onto a face, yet with elegant, artful formations and flight lines. Neither a tidy queue nor random noise: terrifying elegance with primal hunger.
- **13 Dec 2026, the mother swarm.** "redesign the mother swarm to fall in line with the established art style. it should also use those statistical mechanics the flocks themselves use along with some varied behavior within the mother swarm."
  *Lesson:* the mother swarm is part of the swarm, drawn in the same machine style and driven by the swarm's own numbers, with varied behaviour inside it, not a uniform speckled ribbon.
- **13 Dec 2026, the mother swarm's feeding.** On the cinematic critic's tendril idea: "I'm skeptical of the tendrils because the mother swarm isn't a single entity but more like a cellular structure. are the tendrils going to be groups of couriers or other machines?"
  *Lesson:* the mother swarm is cellular: no limbs or single-body motion. Anything reaching from it is many separate machines peeling off and flowing as a loose stream.
- **14 Dec 2026, the cutters' motion as it stood.** "review fluid motion mechanics across zoom levels and across all events for the cutters. analyze them and realize that it looks like a patchwork model that isn't smooth, with entire groups of cutters teleporting, swarms moving positions suddenly, and zooming in and out causing the cutters to re-initialize and appear to do the same thing again ... a beautiful and terrifying fluid motion with mathematical elegance but biomechanical flair."
  *Lesson:* how the swarm is drawn may change with zoom only in resolution: the same cutters in the same places doing the same thing. A change of drawing method that moves, drops or restarts them is a fault ("Nothing pops" holds across zoom as across time).
- **14 Dec 2026, watching flock flow v2's first build.** "I definitely saw a circular formation of cutters shrink to nothing and disappear entirely, then expand back out. It'll help you to analyze the motion of the \"squids\" from The Matrix to determine the type of motion I'm looking for."
  *Lesson:* machines read as squid-like: bodies lead, tendrils trail and reach; a formation moves as one sinuous body. A formation shrinking into a point and re-expanding reads as a glitch: nothing is hidden inside a hauler that the eye saw outside it a moment before.
- **14 Dec 2026, the cutters waiting at a hauler drawn as a serpent on a three-lobed ring.** "a three lobed shape that appears too programmatic. can the waiting machines swarm around the hauler's location randomly like the sentinels do?"
  *Lesson:* no readable geometry in a crowd: rings, lobes, lattices and even spacing all read as programmatic (the same eye that rejects round shapes and smooth gradients).
- **14 Dec 2026, the mother swarm.** "adjust the mother swarm to conform to the Matrix-style drones ... a combination of all kinds of drones, including simple ones that serve no purpose other than to look cool swirling around in the mother swarm."
  *Lesson:* the mother swarm is drawn as drones (machines in the machine style, several kinds), not as a texture of density; decoration-only drones are allowed.
- **14 Dec 2026, the swarm at far zoom (it was one grey square a flock).** "How would you choose to represent these flocks in far zoom or full planet zoom? I want something fancier than icons but I can't really think of what"; then, on the proposal (a crust of swarm metal on the worked ground, each flock glimmering like a city from orbit, haulers as beads on threads to the mother swarm): "give the graphical representation a shot. do your more complex one but also integrate an icon system as well that jives with the current art standard. We'll let the player switch between an 'info' view and a 'pretty' view later. default to the pretty view you're building."
  *Lesson:* far out, the swarm is shown by its numbers as part of the world (crust, light, threads), not by markers laid over it; an information view of block-built marks in the machine palette exists beside it, off by default.
- **14 Dec 2026, a 50 kt sapper on the Rubble asteroid (no air), 0.1 to 1 m a pixel.** "There's a bowl of yellowish smoke that comes up that isn't our liquid smoke and I don't think it should even be there."
  *Lesson:* nothing painted in fire's blocks over or beside the fluid smoke: what a blast lets out of the ground is the fluid's alone (it was the painted gas under the rising dome and in the open crater; the earlier ruling of 10 Dec, "sprites drawn over the fluid sim", again).
- **14 Dec 2026, cutters coming down from the mother swarm.** "descend in a swirling whirlpool pattern."
  *Lesson:* the swarm's streams are drawn as winding strands (three arms round a funnel), never as rows or ladders: taped, the first try came down in rungs.
- **15 Dec 2026, the cutters' digging smoke (puffs some 8 m across).** "make the puffs of smoke from cutter digging a smaller, closer to the size of the cutter itself. I'm imaginin thin little wisps versus the larger ones we have now."
  *Lesson:* a unit's own work smoke is scaled to the unit: wisps about its size, thin, not clouds; size an effect to what makes it.
- **15 Dec 2026, the mother swarm seen whole (a thin even band round the planet, its edges densest).** "the mother swarm is too dense on the outsides so it looks like a giant paramecium. it should look like a loose swarm and probaly needs to be thicker by default with more variations in thickness instead of a thin film over the whole planet. the mother swarm will look like a sky city at some point so its general shape needs to be more amorphous and varying in density."
  *Lesson:* a swarm's outline must not read as a membrane: density falls off at its edges, never peaks there; its body is thick and uneven (amorphous, varying in thickness and density along its length), not an even film; leave room for it to become a sky city.
- **15 Dec 2026, the generated haulers (1 m blocks, about 25 m long) at close zoom.** "THey're so chunky they're almost unrecognizable when viewed up close. if we review the first iteration of the storage ships (not the procedurally generated ones) looked good for a "grimy pixelized" look at scale."
  *Lesson:* a machine must stay recognisable up close; too few blocks for its organs reads as a blob. The storage ships' painted look (dark plated hull, per-block grain, shadowed lower edges, cargo behind a strut cage) is a reference he likes for the grimy pixel look at scale.
- **15 Dec 2026, the hauler options (a tail of vertebrae on every design).** "I don't like the tails being put onto the haulers. let's make them "face-on" because most of our creations will be from the front. I'd like to add some rotational generation as well so the sprites can turn a bit and face up to 45 degress away from the camera."
  *Lesson:* haulers have no tails; machines are designed to be seen from the front (face-on), turning toward or away from the camera by up to 45 degrees, not drawn as side-on profiles.
- **15 Dec 2026, upgrades on units.** "instead of a return trip, have couriers descend, envelop a unit, and upgrade it in situ. Queue these upgrades to happen over time and within sim budget. flight speed and agility are the levers for the thrusters."
  *Lesson:* an upgrade reaches each unit where it works, carried by couriers that wrap it while they change it, one unit after another over time, not all at once; a hauler's thrusters show its flight speed and agility.
- **16 Dec 2026, the Accumulator after the Foundry build.** "I'd like for it to be a more vertical setup to it.  closer to what Alien's atmosphere processor looks like from the outside with it's bi-lobe look and a cenrtal recessed core works, but with heavy but stylized (less chunky) legs in more of a circular central \"collar' with it's reactor hanging below and well off the ground.  It's kind of dragging on the ground now. definitely taller than it is wide and a little less rectangular while mixing organic shapes with angular rigidity." He was looking at the Cathedral Foundry build (a long stepped hull on buttress legs, the heart slung under it) and sent a still of the atmosphere processor from Aliens (1986): a dark, tall, rounded mass with a stepped upper tier, red lights, a lit recess at its base. *Lesson:* for the Accumulator, a vertical silhouette (taller than wide), less rectangular, organic shapes against angular rigidity; legs heavy but stylised, "less chunky"; the heart well off the ground (a heart near the ground reads as dragging).

## Verdicts on the art critic

- **9 Dec 2026.** After the art critic's rework of the ion smoke light
  (docs/critiques/2026-12-09-ion-smoke-light/art.md), Benjamin had already
  rejected the same version on the same ground ("two different width"):
  the critic and he agreed.
- **9 Dec 2026.** Shown the fluid plume with knots (commit 076b2d9) beside the earlier puff painter, after the art critic had called the fluid version "rework" for nine rounds, he called it "fantastic" and asked to retrofit it to other explosions: he went past the critic's verdict. The critic's challenge that led there (round six: "carry the smoke as a fluid") was the right one.
- **10 Dec 2026.** The knots' billows on the blast's fluid cloud (round five, docs/critiques/2026-12-10-conv-fluid-5: "150 smaller knots", each block shaded by its knot) answered this critic's call for a cauliflower cap; Benjamin called the result "sprites drawn over the fluid sim" and had the knots taken out. Texture asked for must come from the fluid, not a layer over it.
- **13 Dec 2026.** After the round in docs/critiques/2026-12-12-smoke-inside (this critic: rework; open items the ion cloud flat inside, terraces in the 3 Mt, the fireball's hand-over over a grey ball), Benjamin, having tried it: "okay, we're looking good.  I'd say this pass for smoke is done." He passed what this critic called rework; the open items did not stop him.
- **13 Dec 2026.** The art critic (review and style study, docs/critiques/2026-12-13-cutters-haulers) called the 1 m cutter with one-third-metre cells a blocking break of the grain rule and wanted cutters at 1 m blocks; Benjamin, after seeing them at 4-5 m: "draw them on a different scale than the blocks ... the only unit type we violate the art rule for". He overruled the critic on the cutters' scale, not on hard edges.

## 15 Dec 2026: the energy units' first drawing

Benjamin, on the Accumulator and the energy storage ships as first drawn (a grey domed shell with orange slits between ribs, thin straight legs, three pipe stacks; plain hulls with green cells): "We definitely need graphics passes on the energy units though. they look awful."

**Lesson.** A big machine drawn as plain panels and rods reads as awful, however correct its parts. The bar is the biomechanical mandate, carried out fully.

**Workflow.** "the unit viewer needs the ability to animate the units as well. all of them will have movable parts." Every unit is reviewed animated in the machine viewer.

## 15 Dec 2026: the Accumulator, a 3D strider

Benjamin, after the second pass (a domed creature): "we are making a little bit of progress. the accumulator needs to be a 3d model like everything else. and it should sit visually somwhere between the walking mausoleum from Elden Ring and the Factory Strider from Helldivers 2. More mechanical than biological but still using biomechanical organs. I envision the heart being the reactor hanging below the strider and the upper part being the mechanisms, receiving and export bays, smokestacks (which should change based on the tech being used), and other procedural elements."

**Lessons.**
- Every machine is a 3D block model.
- Big working machines lean mechanical: plated hulls, decks, bays, stacks. Biomechanical organs (sinew, bone, the reactor-heart) stay in them.
- A unit's tech shows in its silhouette (stacks by tier).
- The two named machines are the feel (a walking building, a factory on legs), not a shape to copy.

## 17 Dec 2026: the Accumulator's devices and legs

Benjamin, after the vertical Accumulator: "the accumulator redesign is much better. Two things. the legs look bad and animate poorly in the viewer. is that true of the game? If so, there needs to be animation parity between the two. second, the power production methods need to be way more unique and entertaining along with upper level internals unique to each. The conventional burner should be a grimy, dripping flaming mess. Fission needs to take cues from the sapper. Fusion needs to be slick and toroidal with plasma and magnetized plasma arches being cintained by tiny drones. antimatter needs to be an exotic looking pair of mini-stars, with annihilations occuring randomly around it, even blasting part of the ground as it walks and rarely zapping and annihilating cutters that get too close. The black hole version needs to be a naked black hole hald together by magnetic containment fields. it should pull particulate matter and stuff into it, including hapless cutters and smoke and nearby loose material (all of which get converted to energy)."

**Lessons.**
- The bi-lobe vertical form is right (a verdict on the 16 Dec direction).
- Long legs drawn as thin chains of blocks with knees dropping below the hips read as weak and spidery: bad.
- A tier is a different machine, not a tint: each device its own heart, its own upper-body internals, its own effects on the world.
- Devices act on the world and the swarm (ground blasted, cutters lost, smoke and loose matter swallowed): danger and appetite are part of the show.
- The viewer and the game animate alike (parity is a rule).

## 17 Dec 2026 (later): the Accumulator's legs, a harvestman's

Benjamin, after the first run of the standalone viewer with the director's column legs: "find an aethetically pleasing way to make each segment indepentent on the legs so the movement is [not] so stiff and unnatural, like fits and jerks. establish a wider stance, closer to a daddy longlegs. move the viewer to an actual sim of a planet instead of a mockup window ... I don't think it's worth the effort to make mockup animation windows."

**Lessons.**
- Verdict on the director's legs: the narrow columns (feet at 72 and 36 m) are overruled. A wide, harvestman stance: long thin legs, knees riding high, feet far out.
- Rigid limbs moving as one piece through phased steps read as fits and jerks. Each segment moves on its own (trailing, leading, settling), along smooth paths.
- Motion is judged on the real simulation, not on a mock-up animation.

## 17 Dec 2026 (evening): the Accumulator's snake legs, thicker

Benjamin, asked by the art critic whether the snake legs keep 9 m tapering to 2 m or take the director's 11/7.5/13 m: "I think the legs should be thicker and taper less. maybe 15 tapering to 9m".

**Lessons.**
- Long harvestman legs, but heavy: thick (15 m at the hip), with little taper (9 m at the foot). Thin hose-like legs read as weak.

### 17 Dec 2026: the Accumulator's five devices side by side (all-tiers.png), against the factories mockup

Benjamin: "I want more variation between the different models and reactors. I think I want different technology
coursing through each of them to further delineate them from one another. I think the internal piping and mechanisms
can remain the same between seeds, but I think that the external parts need to have both a shared library and pieces
that are unique to each reactor type ... this accumulator drone should be a visual centerpiece in the early game ...
look at how varied and colorful those [factories mockup] are compared to some of the more or less bland look of the
accumulator chassis". Then: "Don't be afraid to use some science fiction in your parts generation engine. This all
doesn't have to be truly functional, but it would be nice if there was some kind of linkage between these devices, even
if they are hidden behind other chassis components. The objective for me is to make connected systems that may look
more like a rube Goldberg machine, but are visually compelling and seem at least somewhat plausible".

**Lessons.**
- A grey chassis with only a coloured band per device reads as bland: each device needs its own visible technology
  (what flows through it, its colour, where it shows) and external parts unique to it, over a shared parts library.
- The swarm foundry mockup's colour and variety (glowing windows in several colours, many distinct works) is the bar.
- Connected systems over isolated parts: every device's parts linked (pipes, cables, conduits), even where hidden
  behind chassis parts; Rube Goldberg is welcome if it is compelling and somewhat plausible. Science fiction is fine.
- Internal piping and mechanisms may be shared across seeds; the variety lives outside.

### 17 Dec, the Accumulator's lobes (the parts engine, between rounds 1 and 2)
Benjamin, while the parts were being fitted to the lobes: "Remember that the bass shape and hole of the unit needs to
remain more or less identifiable in the bilo construction." Then: "You can make the lobes bigger if you are hurting for
physical space. I'm okay making that part even more pronounced even if you have to widen the leg base a little".

**Lessons.**
- The bi-lobe silhouette and the hole (the V of sky between the lobes) are the unit's identity: parts must never fill or
  frame the V, and must not blur the two lobes into one mass.
- Where parts crowd the chassis, the answer is a bigger, more pronounced chassis (wider stance if needed), not smaller or
  fewer parts.

### 18 Dec, the Accumulator's exotic devices
Benjamin, after watching the five devices on his phone: "I think the black hole and antimatter mechanisms needs to be
more futuristic and dramatic ... I love the idea of the black hole sucking up mass as a side effect." Then: "my vision
for fusion was more of a star in containment with flares popping up randomly and tiny drone using magnetic containment
emitters to keep it in check. Kind of like the swarm didn't take the time to master these exotic technologies but can
use them to the detriment of surroundings and cutters around the reactors ... we will be using these themes again".

**Lesson.** The exotic devices (fusion, antimatter, black hole) are a family reused on later units: barely tamed, held by visible crude effort (drones, emitters), leaking harm to nearby cutters and ground. Fusion is a contained star with random flares and drones with magnetic emitters, not a polished torus.

### 18 Dec, the devices' startups
Benjamin: "the bellies that get dropped down need a startup sequence for each type. It's kind of strange seeing a prebuilt black hole lowering from the machine ... The fission reactor should have a startup complete with chernokov radiation. The artificial star should be made with lasers and plasma. The antimatter motes should be split apart from one seed mote. And the black hole should be a mini neutron star taken over the edge by a pure energy beam from orbit."

**Lesson.** A power source is never shown arriving finished: it is made or lit on the spot, in a sequence that shows how it works.

### 18 Dec, the bristles and keepers
Benjamin, asked to approve fewer, bolder bristles (E4r): "I can't even see the bristles so just go with whatever you
think. If you are talking about the helper drones, I don't think it matters all that much".

**Lesson.** Small details under the machine (bristles, the keeper drones) are not seen at play zoom and he does not weigh them: do not hold work up for them or ask him about them; spend the effort where the player looks (the energy itself, what it does to the world).

### 18 Dec, the black hole's containment, its jets, and the furnace's face
Benjamin, looking at the films: "the containment vessel for the black hole is strange. it looks like a claw game. make it
look a little less like a simple machine." Then: "the jet on the bottom needs to always hit the ground and I think the
jets need to be more than just a graphic"; "it needs some fx much like fluid smoke"; "the jets need to be a straight line
at the poles of the black hole. I know we break phsycis a lot but we can't just anchor the jet to the ground directly
beneath." Then: "fix the furnace. it looks like a face and it's terrifying."

**Lessons.**
- No machine part may read as a face: no two lit ports side by side over a centred barred opening; break symmetry,
  offset doors, stagger gauges, no rows of upright bars (teeth).
- Containment must not read as a simple grabbing machine (claw, tongs): organic, uneven, more than one kind of part.
- An effect that strikes something must look caused and physical: beams leave along their source's axis, reach what
  they hit, and act on the world (fluid, ground), never a picture anchored to a convenient point.

### 18 Dec 2026: the Accumulator's legs
Benjamin: "the feet work like an elephant trunk and turns at steep angles"; deploying, turned one segment at a time,
"they don't curve smoothly annd they end up looking like a bracket"; "they can even be stored inside the body and
extend outward almost straight up so they dont' intersect the ground, then curl downward"; "Feel free to "extend" the
legs by adding segments dynamically (like an extendable hose)".

**Lessons.**
- A leg is one smooth curve with no sharp turn near its end; a lifted lower leg follows its shin's line.
- Folding and unfolding bends the whole leg evenly like a hose, never joint by joint.

### 18 Dec 2026: smoke over the long haul
Benjamin, scrolling the game: "I'm seeing more of that "smoke stops at invisible walls" thing while scrolling around.
Smoke also seems to apply different resolutions even at the same zoom level."

**Lessons.**
- Smoke never ends at a straight line the eye can find: a grid's edge, a box, a seam must not show where anyone looks.
- At one zoom, all smoke reads at one grain: a cloud's detail must not jump between places or over time.

### 20 Dec 2026: the Accumulator's legs and feet, and the Furnace's flame
Benjamin, watching the Accumulator walk: "as they move slightly, they appear to flash and shimmer as the textures seem
to change several times a frame." Then: "add more bend to thm in general. they seem to only really have one joint and
over 70 percent of the leg looks straight. The legs should work like independent snakelike appendages but attempting to
maintain the current stnce while trying to seek out a new foothold. the feet themselves should be larger claws whose
toes also rest evenly on the surface in wherever would be most secure." Then: "the legs should not unulate if anchored
to the ground, only the leg seeking a new foothold. other legs can flex and tilt, but not slither about." On a clip of
the Furnace's stack flame: "it obscures the smokestacks, looks like a fireball, and blends poorly with the smoke."

**Lessons.**
- A moving shape keeps its blocks' colours: a small move must not reshuffle which colour a cell shows.
- Long limbs curve along their whole length, not at one joint; a limb that holds weight is still (it flexes), only a
  limb that is searching moves along its length.
- Feet grip: claws, their toes on the ground where it is level and firm.
- A flame at a vent stays small and tied to its vent, never hides the part it comes from, and turns into its smoke.

### 20 Dec, energy storage as one creature
Benjamin, shown the director's three directions for procedural energy storage ships (Replete Comb recommended, Volta's
Pile, the Siphonophore): "i like 3 actually. why don't we make an exppandable creature that acts as the status for our
current power situation, engorged when storage is full and anemic when empty. all power-based couriers emanate from
it's hatcheries. give power several types of density, which will also be an upgrade path. each is a color and
lighting based on it's origin following each tech level of the accumulator. I'd imagine it floating above the swarm."

**Lessons.**
- Energy's colour and light come from its source: each Accumulator tier has its own, and stored power shows which.
- The store's body shows how full it is by its whole shape (engorged against anemic), not by a lamp level.

### 20 Dec, the energy creature picked
Benjamin, picking among the director's takes on the energy creature: "I like the colony. let's make it about 75 percent
mechanical and 25 percent bio. correct on the ring following the swarm's growth. accumulators shouldn't be traversing
the whole planet earlier than the swarm arrives on the other pole. if we complete these two rings, then the mass side
and energy sides of the economy get a visual representation. Right respect to the umbilicals, since we're going to have
so much of it (gaps are acceptable here, too), we chould design a system much like normal ships to allow us procedural
generation of all connective objects."

**Lesson.** Biomechanical units are about 75% machine and 25% living tissue. Long connective structures (umbilicals, tethers) are generated procedurally like ships, and may have gaps; a ring is fine when it grows with the swarm and closes only when the swarm does.

Benjamin, the same day: "the bio/bot split is a loose guideline."

**Lesson.** The 75/25 machine-to-flesh split is a feel to aim for, not a number to measure work against.

### 20 Dec, the colony prototype
Benjamin, watching the first colony prototype (rigid housings in a line, sacs under them, armoured tube umbilicals):
"I'm watching you prototype and I think you need to reconsider the connective segments. they're pretty rigid and I
believe you need to have sacs with distribution nodes on the end with procgen filaments between the sacs and other
functional equipment like nests and distribution centers."

**Lesson.** Connective structure is flexible: procedurally generated filaments that sag and flex between parts, never rigid girders or straight armoured tubes. The colony is a network: sacs with distribution nodes at their ends, nests, distribution centres.

### 20 Dec, energy storage as ships over the swarm
Benjamin, on the energy colony: "I'm not sure about the colony concept. let's go back to energy storage ships but
instead of being in the swarm they cruise above it." On their fluid: "make them look increasingly energetic up the
density scale ... it can just casually slosh back and forth as necessary to be pretty. density layers stack on one
another logically like oil and water."

**Lesson.** Storage reads as ships above the swarm; the cell kinds must step up in energy visibly, densest at the
bottom; slosh is for beauty, not exactness.

### 20 Dec, night: grey and flat is not the look
Benjamin, on the rebuilt energy storage ships: "Also the ships don't need a head and thorax.  They should be almost entirely mechanical with a silhouette of an insect-like shape.  If you attach appendages they should be mostly like the ones for other ships, drawing from that common library of parts we were supposed to be building, along with a series of procedural attachments for this specific machine type.  Also, they're just kind of gray and that flat art style betrays that Noita look we have been pursuing.  The art director needs more bias towards that"

**Lesson.** A machine that reads as grey flat panels fails the style even if every value is on the cold metal
ladder: the target is the grimy Noita-like pixel look (material texture per pixel, grime, rust and wear, colour in
the materials, light picking out surfaces). No heads, thoraxes, eyes or antennae on storage ships (this overrides
art-style.md §3's "ships with a head (eyes) and a segmented tail" for them). Parts should come from the shared
library first.

### 23 Dec: the home base is a swarm, not a city on a rock
Benjamin, on the first home base (a CPU picture: a home rock in section, kiln works, a converter egg, a band overhead): "a good first attempt. The home base needs to be a swarm itself. right now it looks like a beehive on a planet. it doesn't fit any of the color schemes or art schemes of the machines we've built so far ... I'd imagine a swarm, much like the one we have over a planet, but bigger and more complex using the procgen tools we built for orbital production structures as a basis for five main entries." Also, on the text: "it's way too blocky right now."

**Lesson.** A new scene is built from the machines already in the game (the swarm's drones, the storage barges, the energy-ship beetles, the shared parts), in their colour schemes, not from a new hand-painted vocabulary, however well it follows a written direction. No ground under the master swarm: it is a swarm in space. Text sized to the window and not drawn as chunky blocks.

### 23 Dec (later): the complexes live inside the swarm, at one scale
Benjamin, on the swarm home base after its first critic round (complexes around the swarm, joined by streams): "we're much better. However, I know we can do better, especially with as disjointed and disproportional things look. also, these structures need to exist within the main swarm." On the Hoard page: "much like the periodic table and codex". On the target thumbnails: "increase the resolution of the thumbnails and make them rotate in 2d."

**Lesson.** A scene made of several structures must read as one body: the structures sit inside the swarm, not beside it on tethers, and at a shared scale (no complex visibly bigger or smaller in its parts than its neighbours). Pictures of bodies on menus are not coarse placeholders: give them real resolution. A page about matter takes a recognisable scientific form (the periodic table) over an abstract diagram.

### 23 Dec (evening): bodies shown as themselves; one galaxy everywhere
Benjamin, on the Gateway's map: "great job on the galaxy." On the turning slice thumbnail: "the thumbnail looks partially hollow. we should generate the actual planet then zoom out to make the thumbnail. can we alter the genrator to create a surface map of the same planet? then turn it into a sphere and rotate it?" Then: "add some nebular and other macro-level stuff to the galaxy. adapt the actual background galaxy in game to work with the one you've generated." On the Hoard: "have another tab for a material catalog instead of just a list of a few things. look to the current in game catalog for inspiration".

**Lesson.** A picture of a thing comes from the thing's own generator, never a stand-in, and must never read as hollow or broken: missing data is drawn as visibly "unknown", not as holes. Places shown in two views (the sky and a map) are one model, so they agree. Catalogue pages follow the game's existing catalogue form.

### 28 Dec, the Tiller: a creature, not an instrument
Benjamin, on the Tiller (a surface unit crunching hard ground to rubble): "I prefer it actually dig and toss material
around like a creature instead of a precision instrument."

**Lesson.** A digging machine moves like an animal: no neat furrows or straight passes; the ground it works is
visibly churned and thrown, not machined.

### 28 Dec, the Tender's repair drones
Benjamin, approving the Tender (a field nurse for cutters): "Almost exaclty as described.  it has tiny repair drones that
fix and refuel cutters with small lasers."

**Lesson.** Support units show their work with small craft doing it in sight (tiny drones, short laser work), not
an aura or a number.

## 29 Dec 2026: a clean run screen

Benjamin, looking at the in-run screen (the clock and Record button, Watch a unit, the run tree, the readouts):

> "rearrange all the UI elements to provide a more streamlined UX in general. Debug panels should only show up after
> clicking a small bug-shaped icon in the bottom right corner of the screen."

> "change the mouse over info display for material to only show when I hit and hold Ctrl."

**Lessons.**
- The player's screen carries only the player's readouts and choices; test tools hide behind the bug icon.
- Hover readouts that fire on their own are clutter: they come on a held key.

## 29 Dec 2026: the early flock, a still swarm, and a calmer sky

Benjamin, watching the small start (a 50 m pebble, cutters only):

> "adjust flock beehavior on these early levels. the flock creates this donut shaped group of cutters sitting ABOVE the
> swarm. Instead, integrate them with the swarm so they look like they're coming to and from it. also, make the swarm
> sit stationary where it arrives. Finally, remove some of the heavy dithering on the background. it's a bit too
> pixellated."

> "also, adjust the brightness based on distance with the background. it all look like it's uniform"

**Lessons.**
- Waiting cutters belong inside the swarm they serve; a separate milling cloud beside it reads as a second, wrong swarm.
- A swarm that holds its place reads as a base; one that drifts down as the body is eaten does not (on the small start).
- The sky's ordered dither was too strong: background dither should break up banding, not show as a pattern.
- The background needs depth: brightness falling off with distance (faint far stars and nebulae, few bright near ones),
  the whole sky a little under the foreground.

## 29 Dec 2026: deep-sky objects with real shapes

Benjamin, on the sky behind the pebble:

> "add more variation to the nebulae and large objects in the galaxy. everything kinda looks like polka dots on the
> galatcis band. use some real qorld imagery to get the right vibe but in hubble false color for DSOs."

**Lessons.**
- Round soft discs read as polka dots: every deep-sky object gets the shape its real kind has (torn lobed emission
  with dark rimmed pillars, combed reflection wisps, dust lanes, filament shells, ring/hourglass planetaries, knot-like
  globulars, spiral/edge-on/elliptical galaxies), sized honestly (most too small to be more than a point).
- DSOs in the Hubble palette: oxygen teal at the hot core, hydrogen gold, sulphur rust at the edges.

## 29 Dec 2026: detail and colour by distance; each object its own band

Benjamin, on the new deep-sky objects ("not bad"):

> "reduce the detail inside far away nebulae. the striation should only be for very close ones. also, fade away from
> the hubble false color into more traditional full spectrum light as the objects increase in distance from us. the
> issue that I'm seeing is that they all kind of look the same so I want some way of making varied objects despite
> them not looking truly realistic. almost as if the viewer could see in bandwidths that humans can't."

**Lessons.**
- Inner structure (streaks, pillars, filaments) is for near objects only; far ones are smooth.
- False colour is a near-field treatment; with distance colour fades to what the eye would see.
- Variety beats realism in the sky: near objects each seen in their own invisible band (Hubble, two-line, near and mid
  infrared, X-ray, ultraviolet, radio), so no two look alike.

## 29 Dec 2026: rock cut free keeps its look

Benjamin, watching a pebble's chunks drift off:

> "loose and floating matter takes up a strongly different look than matter still attached to a planet. I know
> there's a reason behind that, but I think we need to keep some of the fidelity of the previously attached material,
> especially if it's a larger chunk. This is very evident on smaller bodies where a chunk flies off and loses all its
> shading"

**Lessons.**
- Ground in the air must read as the same ground: same colour, same cell-to-cell grain, same texture close in.
- (It was a bug: the air's texture step never ran. Check flying rock against standing rock in any review.)

## 29 Dec 2026: readouts as bars

Benjamin, on the swarm's readouts (two collapsible windows of numbers, top right):

> "represent mass accumulated as a growing bar as opposed to a number. represent energy as a bar with it's origin at
> the center and represent a deficiency or excess as the bar moves up and down that bar. Also show the total mass
> collected and energey stored next to each bar with deatils of the economy when you mouse over the appropriate
> sections."

**Lessons.**
- Readouts read at a glance as bars; the number sits beside, the breakdown on hover, the full table on a click.
- Energy is read as balance (surplus up, deficit down from a centre line), not as a store; MW for flows, GJ for stores.
- (Same day, after seeing them stacked top right: "make the bars line the top of the screen like they do in Total
  Annihilation": the readouts are a full-width strip along the top, clock at its left, each bar with its numbers.)
- (Same day: "I like the segmented bar idea for mass. instead of the state in which the matter is being hoarded or
  transported, divide the bar into the top few elements present in the swarm or swarm storage." The matter bar's
  sections are the swarm's top five elements, then the rest, then what is built into the swarm; where it is moved to
  the hover card. And: "let me click the time multiplier to raise it by left clicking or set it back to 1x by right
  clicking.")
