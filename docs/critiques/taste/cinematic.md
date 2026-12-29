# Benjamin's taste: cinematic

Read before every review. Newer entries outrank older ones where they
differ; his words outrank your own defaults. Cite an entry (date) when it
decides a finding. If an entry seems to conflict with a written rule or
with another entry, say so in your review rather than choosing silently.

## Rulings

- **26 Nov 2026, the sapper.** "lateral thrusters... more animated like a
  maniacal suicide bot... a sickly green glow from the unstable material in
  it, lighting and sparks and radiation... when it begins its explosion
  sequence, have it heat up, melt down, then detonate." *Lesson:* units
  have character and a build-up; a weapon's end is a sequence, not a
  switch.
- **3 Dec 2026.** He judges blasts by watching them frame by frame; ground
  that moved in steps read as wrong. *Lesson:* judge motion frame by frame.
- **9 Dec 2026.** "We only need VISUAL accuracy, not sim accuracy... the
  user would never really know what was supposed to happen in the chaos.
  this is about destruction and mass conservation and not necessarily
  about pinpoint accuracy." *Lesson:* what the player sees and the sense of
  destruction outrank invisible precision; mass is never faked.
- **9 Dec 2026.** On dust rising past the drawn sky: "I'd just have it fade
  out over time as it floats into space. The spectacle of orbit is the
  swarm and I don't need clouds of dust interfering right now." *Lesson:*
  the swarm owns the orbital view; effects mustn't compete with it there.
- **9 Dec 2026, the spotter drone.** It should have "an intimidating look
  and function as well as an animated eye that is surveying the ground and
  looking at various things"; it is "mostly just a visual pointer of
  something that's about to happen". *Lesson:* units that announce a blow
  build anticipation; menace is part of the spectacle.
- **9 Dec 2026, the ion cannon.** "the smoke plume looks like a a weather
  balloon, and definitely is not cinematic enough. I believe the smoke
  should be bifurcated or at least have more outward ejection on the sides
  as well as lots of material blasting out from the area itself that is
  being affected. What doesn't get blasted out, gets melted and turned to
  glass." *Lesson:* a weapon working on the ground should visibly throw
  material out sideways as well as up; a single rising column is too
  tame.
- **9 Dec 2026, the ion cannon.** "I'm imagining the ion Canon as an
  alternate digging mechanism in the long run so we want to give it more
  of a cinematic quality because we'll be seeing it a lot." *Lesson:*
  anything the player will watch over and over needs variety and a
  satisfying rhythm, so that it stays good on the hundredth viewing; weigh
  repetition, not only the first view.
- **9 Dec 2026, the ion cannon's levers.** "we need controls to make the
  beam, thicker and more intense, and the last varying length of time. I
  think those are the effective levers of the [ion cannon]." *Lesson:* he
  thinks of a weapon through a few strong controls (size, intensity,
  duration); check that each one visibly changes the show.
- **9 Dec 2026, the ion cannon's smoke** (looking at the forked plume:
  a column and two side lobes, lit blue by the beam). "Make the smoke from the ion beam far more chaotic. My thought is that a lot of material would be caught up in the smoke, disrupting it, and making it go in all kinds of directions. It would contrast nicely against a very ordered beam of energy to help demonstrate the chaos that It can unleash."
  *Lesson:* contrast sells power: an ordered, precise weapon should unleash visibly disordered results. Smoke and debris from a blast go every which way, carrying material; tidy, symmetric plumes are a finding.
- **9 Dec 2026, the ion cannon's fluid plume** (shown side by side with the earlier puff version). "That fluid smoke system is fantastic. Can we retrofit it into other explosions?"
  *Lesson:* fluid smoke that moves, curls and is torn by debris sells the chaos he wants; it is the house style for smoke going forward.
- **9 Dec 2026, choosing the fluid plume (B) over the puff painter (A).** "I like B for its subtle changes in density making it appear way more volume metric and alive than the A-frames. Treating smoke like a fluid with real gasses seems to be a great system if we can make it perform well."
  *Lesson:* smoke that feels alive (density shifting inside it, moving like a gas) beats a bigger or busier but static-looking one.
- **9 Dec 2026, signing off the ion cannon** (after fourteen critic rounds). "Okay, add blending to the pulses and we are good."
  *Lesson:* a pulsed weapon's beats should flow into one another (a smooth swell and ebb, output spread over the beat), not step; rhythm without hard edges.
- **10 Dec 2026, the blast's fluid cloud** (looking at the 1 kt cloud with its knots: round lumps of smoke drawn as bodies of their own over the fluid, for a cauliflower cap). "I don't like those puffs of smoke coming off the muschroom cloud. it kind of usurps the fluid concept of the smoke." "looks like there's sprites drawn over the fluid sim and it's ugly." Shown the cloud with no knots (a smooth thumb, thick or thin), he chose pure fluid, with its churn made in the fluid itself.
  *Lesson:* nothing drawn over the fluid as a separate body: any lump, billow or texture must come out of the fluid itself. A detail layer that reads as a sprite breaks the whole idea, however much texture it adds.
- **10 Dec 2026, the pure-fluid blast cloud** (watching it at real speed, its cap rolling round Hill's vortex at full strength plus a churn at 0.6 of its rise speed). "the smoke movement is way too fast within the cloud." The roll inside was slowed to 0.4 of Hill's and the churn to 0.15 of its rise speed; its rise and drift kept.
  *Lesson:* motion inside a big cloud should read slow and heavy; churn you can watch spin round in a few seconds reads as small and fast, whatever the physics gives. A game rule over the physics here.
- **11 Dec 2026, the fluid smoke after the performance work** (blast clouds and plumes drawn on the graphics card). "the fluid smoke definitely looks like it's moving in fast forward and it even slows down or speeds up. I think your fluid sim isn't running at the same speeds at all times. Also, smoke needs to be affected by shocks and blasts. smoke churning next to another explosion is unaffected. ... even units that fly through it should place some form of force upon it. I'd like it to be fully simulated and interact with everything that can act upon it."
  *Lesson:* smoke must move at one steady, believable pace, never visibly speeding up or slowing, and never too fast for its size; and it must react to what happens round it (another blast's shock, a drone flying through). Smoke that ignores a neighbouring explosion breaks the scene.
- **12 Dec 2026, the smoke module, a second blast near a standing cloud** (test-smoke-module.bat). "the reactivity of the smoke cloud when another explosion occurs is vastly delayed and muted." After the front was made to leave what it crosses pushed out, scaled up on the lever: "the interactions are pretty much exactly what I'd envisioned."
  *Lesson:* a blast front must visibly shove standing smoke the moment it crosses it; a real front's few metres reads as nothing. The push belongs on the lever (smoke_shove), set well above real at today's look.
- **12 Dec 2026, smoke's 60 s life** (asked whether the 1 Mt, which ends before its cap forms, should keep it). "60s was kind of arbitrary because leftover smoke hung in the air far too long. perhaps it should begin fading when it's been relatively inactive for a while, dynamically." And: "remove all old smoke and replace it with the new entirely."
  *Lesson:* smoke's life follows what the cloud is doing: a cloud still rising or stirred by blasts stays; one gone quiet fades soon after. A fixed clock is a finding either way (cut short while busy, hanging on when still). One smoke system for the whole game.

- **12 Dec 2026, evening, smoke life by activity.** "i'm deifnitely still seeing sudden disappearing smoke" (a 3 Mt cloud faded at about a minute while still climbing).
  *Lesson:* a cloud must never fade while it is visibly still rising; the bigger the blast, the longer its cloud is alive.
- **12 Dec 2026, night, the ion cannon in the new smoke.** "also, re-implement lightning where applicable and it's associated lighting" (the lightning in the beam's smoke, and the smoke lit by it and by the beam, had been lost when the old plume was removed).
  *Lesson:* lightning in the ion beam's smoke and the light it and the beam throw into the smoke are part of the weapon's show; keep them whenever the smoke changes.
- **13 Dec 2026, cutters and haulers.** "EVERY bot type can be procedurally generated while maintaining identity based on our functional and art vibes."
  *Lesson:* generated variety must never blur what a machine is for: each class keeps an identity that reads from its function.
- **13 Dec 2026, after cutters moved between flocks were shown by stand-ins and couriers instead of flown.** Earlier the same day: "since it's so rare that we are scrutinizing the flock elements (and instead enjoying them as a whole), I think you could emulate a machine move by building sprites that aren't entities but closer to couriers ... No human can track all the cutters so shortcuts like this could save cycles." Then: "if you look at SimCity 1-4's statistical modeling of visual objects, I have no problem with simulating things with loose accuracy as long at the visuals are compelling enough to mask the shortcuts. The accuracy critic still needs to evaluate the result but the other critics can suggest cheats like this to enhance the pretty factor while still having the same outcome without the cycles dedicated to per-meter or per-drone accuracy. We've been doing this the whole time and I'd like to look for shortcuts that the human eye cannot discern."
  *Lesson:* propose staged or statistical stand-ins that make the swarm and its work read better than literal simulation would; Benjamin enjoys the flock as a whole, not each member.
- **13 Dec 2026, cutters as statistics.** "the scale of the game could benefit from cutters acting as visual representations of statistical systems while interacting with game physics only when it's applicable. I'm thinking back to a devlog from Kingmakers ... where soldiers are just graphical representations of a simulation but become real when eligible to interact with the player or some other system ... we need a way to make them beautiful, appearing to be efficient, and their full lifecycles dispalyed but with a little more of that cheating mechanism we just implemented for flock transferrence."
  *Lesson:* for the most numerous units, prefer a statistical model with staged visuals over per-unit simulation, as long as what is shown (full lifecycles, deaths, overheating, hand-overs) stays believable and the outcome the same; units become real only when something can touch them.
- **13 Dec 2026, how cutters should behave.** "cutters should behave like ravenous insects, locusts would be the closest thing, but we want some elegance and artistry in their formations and flight patterns. terrifying elegance with some primal hunger mixed in. We did some of this earlier in flock movements and formations along with cutters competing for ground and space."
  *Lesson:* cutters move as a locust swarm: hungry, competing for ground and space (the shoves), surging onto a face, yet with elegant, artful formations and flight lines. Neither a tidy queue nor random noise: terrifying elegance with primal hunger.
- **13 Dec 2026, the mother swarm.** "redesign the mother swarm to fall in line with the established art style. it should also use those statistical mechanics the flocks themselves use along with some varied behavior within the mother swarm."
  *Lesson:* the mother swarm is part of the swarm, drawn in the same machine style and driven by the swarm's own numbers, with varied behaviour inside it, not a uniform speckled ribbon.
- **13 Dec 2026, the mother swarm's feeding.** On the cinematic critic's tendril idea: "I'm skeptical of the tendrils because the mother swarm isn't a single entity but more like a cellular structure. are the tendrils going to be groups of couriers or other machines?"
  *Lesson:* the mother swarm is cellular: no limbs or single-body motion. Anything reaching from it is many separate machines peeling off and flowing as a loose stream.
- **13 Dec 2026, the mother swarm in a blast.** "ensure that flinch and other reactions can temporarily break apart the swarm instead of just stretch it. it can coalesce back together a bit later"; "I'm seeing the swarm react AFTER a blast front hits them, about a half second afterwards"; "the flinch is moving faster than the blast front. it should flinch outwards with the blast front moving past it, imparting energy"; "if a blast or something else engulfs the mother swarm too much, it can get immolated and lose part of itself ... matter-carrying ships ... destroyed, fall apart, and distribute it's material on the ground below. The swarm should then recoalesce, thinning itself a bit to re-establish coverage."
  *Lesson:* a reaction is timed to the cause as drawn (the front touching it), never faster than the cause, and breaks things into pieces that come back, not a stretch; real harm costs real matter, and what it held lands on the ground.
- **14 Dec 2026, the cutters' motion as it stood (four ways of drawing by zoom, flown cutters and slots).** "review fluid motion mechanics across zoom levels and across all events for the cutters. analyze them and realize that it looks like a patchwork model that isn't smooth, with entire groups of cutters teleporting, swarms moving positions suddenly, and zooming in and out causing the cutters to re-initialize and appear to do the same thing again ... a beautiful and terrifying fluid motion with mathematical elegance but biomechanical flair."
  *Lesson:* a swarm's motion must be one continuous thing: no group teleporting, no flock jumping, nothing restarting when the camera zooms. Smoothness across zoom and events comes before any flourish; the look to reach is fluid, beautiful and terrifying, mathematical in its lines and biomechanical in its gestures.
- **14 Dec 2026, watching flock flow v2's first build (a waiting cloud handed to another flock, shown diving into one hauler and bursting out of another).** "I definitely saw a circular formation of cutters shrink to nothing and disappear entirely, then expand back out. It'll help you to analyze the motion of the \"squids\" from The Matrix to determine the type of motion I'm looking for."
  *Lesson:* the reference for the swarm's motion is the Matrix's sentinels: one dense rope whose bends travel down it (every machine follows the one ahead), individuals corkscrewing round it, ropes splitting off and rejoining, a waiting mass coiling round its centre, tentacles trailing and reaching. A group that implodes to a point and bursts out again is a fault even when no single machine jumps: hand-overs between flocks must be flown, as ropes.
- **14 Dec 2026, flock flow v2: cutters given to a far flock shown climbing to the mother swarm.** "why are batches of cutters flying upwards toward the mother swarm from their hauler? Seems wrong."
  *Lesson:* machines go where their work is, by the way a watcher would expect: along the ground to the next flock. A device that keeps the picture continuous but sends them somewhere with no reason reads as wrong.
- **14 Dec 2026, the cutters waiting at a hauler drawn as a serpent on a three-lobed ring.** "I'm seeing that the cutters are exhibiting a three lobed shape that appears too programmatic. can the waiting machines swarm around the hauler's location randomly like the sentinels do?"
  *Lesson:* a formation whose formula can be read off the screen (lobes, rings, regular spacing, a lattice) is a fault. Waiting machines mill: each on its own path, no shared shape. Order belongs to the ropes in flight, not to a crowd at rest.
- **14 Dec 2026, on how the cutters are drawn.** "are the cutters being drawn as a particle system? I'm looking for cheap but entertaining, so I figured that was a good way to do it: modeling a simulation as a particle system."
  *Lesson:* cheap but entertaining is the brief for the swarm: a particle system driven by the simulation's numbers, not machines simulated one by one.
- **14 Dec 2026, the mother swarm.** "adjust the mother swarm to conform to the Matrix-style drones. Note that they don't have to be cutters. They can be a combination of all kinds of drones, including simple ones that serve no purpose other than to look cool swirling around in the mother swarm."
  *Lesson:* the mother swarm is a mass of visible drones in sentinel motion, of every kind; drones that exist only to look good are welcome there.
- **14 Dec 2026, the waiting cutters after the lobed ring was replaced (a fault in the random numbers gave every cutter the same pace and angle).** "there is what appears to be a bar of cutters slowly rotating around a hauler. I am guessing that's your best attempt at a random swirling around the hauler like I'd asked for."
  *Lesson:* he reads a regular shape as a failed attempt, not as a bug: check any "random" motion in a film for a shape before showing it (a test now holds the waiting swarm to every eighth of the circle and both senses).
- **14 Dec 2026, the swarm at far zoom (it was one grey square a flock).** "How would you choose to represent these flocks in far zoom or full planet zoom? I want something fancier than icons but I can't really think of what"; then, on the proposal (a crust of swarm metal on the worked ground, each flock glimmering like a city from orbit, haulers as beads on threads to the mother swarm): "give the graphical representation a shot. do your more complex one but also integrate an icon system as well that jives with the current art standard. We'll let the player switch between an 'info' view and a 'pretty' view later. default to the pretty view you're building."
  *Lesson:* the planet seen whole should show the swarm at work (a spreading glow, traffic rising to the mother swarm), not a row of icons; information is a second view the player can ask for.
- **14 Dec 2026, a 50 kt sapper on the Rubble asteroid, the swarm working round it.** "machines don't interact with it like they should and the smoke stays for a lot longer than it should."
  *Lesson:* machines flying through smoke must visibly move it, whichever cutter model is on; a cloud that outstays its blast reads as a fault, not as atmosphere.
- **14 Dec 2026, cutters coming down from the mother swarm (they came in straight lines).** "when cutters descend from the swarm, have them descend in a swirling whirlpool pattern."
  *Lesson:* a stream of machines joining the ground from the sky is a show of its own: a funnel that winds, not a line.
- **14 Dec 2026, cutters waiting at a hauler inside a blast's smoke.** "waiting cutters aren't disturbing smoke. they should cause chaos within a smoke field." Then, with the churn in: "i love the way smoke interacts with cutters."
  *Lesson:* a crowd of machines in smoke tears it about, more than their true drag would; he liked it at `swarm_churn` 1.5 to 2.5.
- **14 Dec 2026, cutters cutting, and haulers in smoke.** "can we randomly generate puffs of smoke as cutters break through material, causing sparks? We already have the FX for it, but we need to add some smoke on occasion. Also, haulers are not interacting with smoke, everything should be interacting with it."
  *Lesson:* work makes smoke now and then where it makes sparks; every machine that moves through smoke moves it, none exempt.
- **15 Dec 2026, the cutters' digging smoke when the view changes.** "they disappear entirely and start fresh when I zoom out then back in. we'll need some kind of 'resume from' state for smoke that we can plce into simulation playback to imitate smoke already in progress when the zoom could otherwise see it. it doens't need to be exact, just something so it doesn't look like the cutters start drilling when I zoom in. it also exhibits the same behavior when I scroll around."
  *Lesson:* anything already under way must look under way the moment it comes into view (zoom or scroll): resumed in progress, approximately, never restarting from nothing; restarts on a camera move are a fault.
- **15 Dec 2026, the mother swarm seen whole.** "too dense on the outsides so it looks like a giant paramecium ... it should look like a loose swarm ... the mother swarm will look like a sky city at some point so its general shape needs to be more amorphous and varying in density."
  *Lesson:* the mother swarm should read as a living crowd and, later, a place: loose, thick and uneven, not a creature-like outline.
- **15 Dec 2026, upgrades on units.** "instead of a return trip, have couriers descend, envelop a unit, and upgrade it in situ. Queue these upgrades to happen over time and within sim budget. flight speed and agility are the levers for the thrusters."
  *Lesson:* an upgrade reaches each unit where it works, carried by couriers that wrap it while they change it, one unit after another over time, not all at once; a hauler's thrusters show its flight speed and agility.
- **16 Dec 2026, the Accumulator after the Foundry build.** "I'd like for it to be a more vertical setup to it.  closer to what Alien's atmosphere processor looks like from the outside with it's bi-lobe look and a cenrtal recessed core works, but with heavy but stylized (less chunky) legs in more of a circular central \"collar' with it's reactor hanging below and well off the ground.  It's kind of dragging on the ground now. definitely taller than it is wide and a little less rectangular while mixing organic shapes with angular rigidity." He was looking at the Cathedral Foundry build (a long stepped hull on buttress legs, the heart slung under it) and sent a still of the atmosphere processor from Aliens (1986): a dark, tall, rounded mass with a stepped upper tier, red lights, a lit recess at its base. *Lesson:* the Accumulator's presence comes from height: a tall tower walking, its heart hanging high; a heart near the ground reads as dragging, not menace.

## Verdicts on the cinematic critic
- **9 Dec 2026.** He called the fluid plume (commit 076b2d9) "fantastic" after the cinematic critic's round-nine "rework": he went past the verdict. The critic's knots-as-heartbeat challenge (round eight) was part of what he liked.
- **10 Dec 2026.** The knots' billows on the blast's fluid cloud (round five, docs/critiques/2026-12-10-conv-fluid-5: "150 smaller knots", each block shaded by its knot) answered this critic's call for a cauliflower cap; Benjamin called the result "sprites drawn over the fluid sim" and had the knots taken out. Texture asked for must come from the fluid, not a layer over it.
- **13 Dec 2026.** After the round in docs/critiques/2026-12-12-smoke-inside (this critic: pass with changes; open items the ion cloud flat inside, terraces in the 3 Mt, the fireball's hand-over over a grey ball), Benjamin, having tried it: "okay, we're looking good.  I'd say this pass for smoke is done." The open items did not stop him.

## 15 Dec 2026: mass shown in how machines move

Benjamin: "i'd like the acceleration and deceleration to imply mass, so the bigger they get the more unwieldy they are."

**Lesson.** A machine's easing in and out should show its size and its load. A bigger, fuller hauler starts and stops more slowly. The trip time doesn't change, only how the trip is drawn.

## 15 Dec 2026: the Accumulator

Benjamin, specifying the swarm's energy converter:

> "a drone called an "Accumulator" that sits low to the ground on four legs and slowly migrates across the surface of a planet ... It meanders around, a lot like the giant turtle walkers from Elden Ring."

> "the accumulator should be pretty massive and visible from orbit in some form, even if it's a few pixels."

**Lessons.**
- Huge, slow, meandering walkers are welcome.
- A machine's size should read at every zoom, from orbit too. (The art critic adds: honestly, not as a marker.)
- The feel is the reference, not the design: invent the creature, never copy another game's.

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

### 17 Dec 2026: the Accumulator as the early game's centerpiece

Benjamin: "this accumulator drone should be a visual centerpiece in the early game before many of them get created";
"make connected systems that may look more like a rube Goldberg machine, but are visually compelling and seem at least
somewhat plausible".

**Lessons.**
- One Accumulator on screen early carries the show: it must reward a close look (things moving through visible,
  linked systems), not just a silhouette.

### 18 Dec, the Accumulator's exotic devices
Benjamin, after watching the five devices on his phone: "I think the black hole and antimatter mechanisms needs to be
more futuristic and dramatic ... I love the idea of the black hole sucking up mass as a side effect." Then: "my vision
for fusion was more of a star in containment with flares popping up randomly and tiny drone using magnetic containment
emitters to keep it in check. Kind of like the swarm didn't take the time to master these exotic technologies but can
use them to the detriment of surroundings and cutters around the reactors ... we will be using these themes again".

**Lesson.** Exotic power is dramatic because it is barely under control: random flares, the black hole visibly sucking up mass round it, harm to cutters near the reactor. He asked for "more futuristic and dramatic" black hole and antimatter.

### 18 Dec, the devices' startups
Benjamin: "the bellies that get dropped down need a startup sequence for each type. It's kind of strange seeing a prebuilt black hole lowering from the machine ... The fission reactor should have a startup complete with chernokov radiation. The artificial star should be made with lasers and plasma. The antimatter motes should be split apart from one seed mote. And the black hole should be a mini neutron star taken over the edge by a pure energy beam from orbit."

**Lesson.** A power source is never shown arriving finished: it is made or lit on the spot, in a sequence that shows how it works.

### 18 Dec, the black hole's jets
Benjamin: "I like the idea of the jets being the source of power for the black hole. let the bay catch the upper jet
and be the stream of particles that runs the generators. Then the bottom jet should scorch the ground beneath, sometime
dislodging and sometimes drilling holes. vary the intensity of the jets as a function of how much matter was pulled
into it recently." Then: "the jets need to be more than just a graphic"; "it needs some fx much like fluid smoke".

**Lessons.**
- A device's spectacle should be its working: what it does (feeds the generators, works the ground) is the show, and
  its strength should follow what the simulation is doing.

### 18 Dec 2026: the Accumulator's walk and its landing
Benjamin, watching it walk: "the feet work like an elephant trunk and turns at steep angles. I'd prefer the legs rise
higher, seek their foothold, and stomp down onto the ground, blasting material away and showing the weight of the bot."
On the first stamp (a small blast at each foot): "we don't need shock fronts per footfall. just ejected material."
On its landing: "on deployment the accumulator seems to teleport down a bit into it's deplyment position. rectify that
with it's landing animation so it doesn't shift before waking up."

**Lessons.**
- A giant walker's weight is shown by the step: high lift, a pause to find footing, a hard stamp that moves ground.
- Small repeated actions throw material, not blasts: shock fronts are for real explosions.
- No body jumps between frames: a correction from the simulation is played as motion (a fall, a settle).

### 18 Dec 2026: smoke as the constant show
Benjamin: "Smoke is going to be a constant aspect of ever changing entertainment for us so it's important it works
well"; "make it work better with fire"; "check some long haul observation of smoke".

**Lessons.**
- Judge smoke over minutes of ordinary play, not only the seconds after a blast: piling up, thinning, drifting.
- Fire and smoke are one show: smoke over a fire should show the fire (its glow, its flames feeding it).

### 20 Dec 2026: the Accumulator's legs, feet and flame
Benjamin: the legs "should work like independent snakelike appendages but attempting to maintain the current stnce
while trying to seek out a new foothold"; "the legs should not unulate if anchored to the ground, only the leg seeking
a new foothold"; the feet "should sit atop loose rubble and try not to attach to it if there's a chance of it moving."
On the Furnace's stack flame: "it obscures the smokestacks, looks like a fireball, and blends poorly with the smoke."

**Lessons.**
- A walker sells weight by what holds still: planted limbs are anchored, the searching limb is the one alive.
- A machine's exhaust flame reads as its own working fire, not as an explosion.

### 20 Dec, energy storage as one creature
Benjamin, shown the director's three directions for procedural energy storage ships (Replete Comb recommended, Volta's
Pile, the Siphonophore): "i like 3 actually. why don't we make an exppandable creature that acts as the status for our
current power situation, engorged when storage is full and anemic when empty. all power-based couriers emanate from
it's hatcheries. give power several types of density, which will also be an upgrade path. each is a color and
lighting based on it's origin following each tech level of the accumulator. I'd imagine it floating above the swarm."

**Lesson.** The power situation should be readable as a creature's condition from far off: fat and glowing, or starved.

### 20 Dec, the energy creature picked
Benjamin, picking among the director's takes on the energy creature: "I like the colony. let's make it about 75 percent
mechanical and 25 percent bio. correct on the ring following the swarm's growth. accumulators shouldn't be traversing
the whole planet earlier than the swarm arrives on the other pole. if we complete these two rings, then the mass side
and energy sides of the economy get a visual representation. Right respect to the umbilicals, since we're going to have
so much of it (gaps are acceptable here, too), we chould design a system much like normal ships to allow us procedural
generation of all connective objects."

**Lesson.** The two economies each get a ring that grows with the swarm: completing one is a visible milestone (mass and energy).

## 23 Dec 2026: the home base answers the pointer; the map flies in
Benjamin, on the swarm home base: "Make the main swarm reactive to the mouse and run away with it so when we mouse towards a faeutre within the swarm, the swarm reveals it fully. make the swarm have more activity." On target selection: "make it a crude 3d galaxy map with planet selection a la the Spore new game selection screen ... the amount of information can be isolated to one window after mousing over the potential target ... zoom the galaxy (hopefully the same one you already genrated as a background) to the local star sector. Later missions will expand this view."

**Lesson.** Menus are scenes the player touches: the swarm should respond to the pointer (part, flee, reveal) and be busy even when idle. Choosing a target is a flight through space (galaxy to sector, Spore's selection screen as the reference), with the details held back to one window on hover rather than cards side by side. The view grows with progress, so the first sector is small.

### 28 Dec, OC units are erratic (verdict on the cinematic critic)
Benjamin, on the roster's third tier, after the cinematic critic's finding that every lottery-only tier needs a danger
the player can see within a minute (docs/critiques/2026-12-28-unit-roster/cinematic.md, finding 4): "the verbage for
higher tier units will be Normal, Elite, and Overclocked. OC Units behave erratically as you outlined."

**Lesson.** Agreed with the critic: an Overclocked unit's cost is seen, not a hidden number. Erratic behaviour near it is the point of the tier.

### 28 Dec, the Fracker: bury, spread, emerge, fire
Benjamin, renaming the proposed harrow (a crawler dragging ripper tines): "call it the Fracker. It works a lot like the
fuel air bomb we have implemented. It buried itself much like the sapper, extends its tentacles acorss a field, then
emerges back to the surface, detonating the tentacles to create an explosion that churns the ground up around the
tentacles."

**Lesson.** He wants a unit's work to have a sequence with a payoff: it disappears, something spreads unseen, it comes
back out, and the ground goes up along lines across a whole field. A quiet, steady effect (tines raking) lost to a blast.

### 28 Dec, the Tiller digs like a creature
Benjamin, on the Tiller (a surface unit crunching hard ground to rubble): "I prefer it actually dig and toss material
around like a creature instead of a precision instrument."

**Lesson.** Earth-moving units dig and throw with appetite (spoil flying, lurching, worrying at a spot), not tidy passes.

### 28 Dec, set pieces: the Shepherd's sphere, the Eater's wormhole
Benjamin, on the lottery-only units: the Shepherd "uses specialty lasers to cut a solid sphere of material out of the
ground, then attaches a towing beam to it and flies directly back to the master swarm"; the Eater of Worlds is "a
giant worm ... with a wormhole entrance at its mouth ... spits it back out at a wormhole exit ... falling out of the
wormhole exit and creating a mound of material."

**Lesson.** Lottery-only units earn their rarity with a shape the player remembers: a sphere carried off whole, a worm
whose meal rains out of a hole in the sky into a mound.

## 29 Dec 2026: a sky that turns

Benjamin, after the galaxy viewer showed the sky was richer than the fixed window behind a run let on:

> "I thought the galaxy map was worse than it was because it was locked to a boring when looking at a planet.
> instead, let's slowly rotate the galaxy background as the run progresses. the rate of which should be a little
> faster for smaller objects than larger ones. Start the background's POV at the most interesting part of it based on
> where we are and slowly rotate from there, make the axis of rotation have some randomness but generally follow the
> galactic disc"

**Lessons.**
- A still background hides what it holds; slow motion behind the action shows it off.
- Open on the best of what there is (the most interesting part of the sky), never a fixed default.
- Motion scales with the meal: a little faster on small bodies.

## 29 Dec 2026: a departure that morphs, not pulses

Benjamin, watching the swarm leave a pebble:

> "on departure, the swarm pulses outward several times before leaving. why is it doing that? why can't it just slowly
> morph it it's departure shape?"

**Lessons.**
- Motion the simulation steps once a second must be drawn continuously (by the same rule, on the game's clock), never
  chased: chasing reads as pulses.
- A departure is one slow morph: drawn in to its arc, then away; no swelling on the way.
