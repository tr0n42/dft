# Response to the build critics: the Accumulator's devices and legs (17 Dec 2026)

The director answered both critics' questions (docs/art-direction/2026-12-17-accumulator-devices/answers.md); its revised choices were built in a9823ed. Simulation changes in bd63163.

## Accuracy

1. Strikes release unstored energy: **accepted** (bd63163). Each strike takes its yield's energy and a third more from the charge (`cost = kt * 4.184e6 MJ * per_mj * 1.5`, about 15,700 E); with too little charge there is no strike. tests/accumulator_devices.rs: 3 strikes in 10 min at raised rates, where there were 33.
2. Crater twice the stated size, can dig under an inner plinth: **accepted** (bd63163). `flare_m` 25 -> 12 m, so the crater's edge (radius 6.6 m) stays inside 18.6 m, clear of the inner plinths from 27 m; the comment now says about 13 m across and 3 m deep.
3. A mote can't reach the ground through air: **rejected for now, left for Benjamin.** The mote is carried by the device's own field (an invented device: spectacle leads on the device), and Benjamin asked for the ground to be blasted as it walks. The mote's fall is now drawn at a constant speed (64 m in its second), not eased (a9823ed). An air-burst variant on bodies with air is an option for him.
4. A zapped cutter vanishes from the books: **accepted** (bd63163). A zap takes 250 E from the charge, its load spills where it was (`slot_take(.., spill)`), and the cutter's own mass is booked as vaporised (`acc_zapped_kg`, saved).
5. Drips at Earth's gravity everywhere: **accepted** (bd63163, a9823ed). `AccView.g` carries the body's real surface pull; drips fall at it (on the 2 km asteroid they hang and drift, let go after 3 min).
6. Two contradicting energy rates: **tried, then rejected; a disagreement for Benjamin.** Fed through the hopper at the device's `any` (40,000 E/kg), the couriers keep the hopper full and the hole ate about one cell every 100 s (tests/accumulator_devices.rs: 0 cells in 15 min), so the appetite Benjamin asked for could not be seen. Eaten matter goes straight into the buffer at `eat_e_per_kg` = 2 (most of it falling in cold), as before; data/economy.toml says so.
7. Hole drawn 9 m below where the simulation acts: **rejected.** At t13 of the viewer's scheduled meal the hole was lowered 10 m (the meal); at rest it is at 64 m. The meal is now a state of its own (a9823ed).
8. The hole's mass: **accepted as wording**: data/economy.toml says the fields do the pulling, not its gravity.
9. Flames in vacuum: **accepted** (a9823ed): on airless bodies the ladle's flames jet out short and die rather than lick up.

## Cinematic

1. Nothing on the spectacle lever: **accepted** (a9823ed): `acc_drips`, `acc_arches`, `acc_annihilation`, `acc_swallow`, `acc_stamp` in src/spectacle.rs, read by acc_devices.rs each frame. The 0.1 kt strike at the lever's movie end is not taken (each strike's energy comes from the charge).
2. The strike falls flat: **accepted** (a9823ed): a filled PLASMA sphere 4-8 m across (times the lever), white only in its first frames, rings of steps 1-3 outward, fading over 0.6 s; the crater and ejecta are the simulation's real blast (in the game only).
3. Meal and jets on a 30 s clock: **accepted** (bd63163, a9823ed): appetite is a smooth sum of what it ate; the meal starts when it eats hard, never within 180 s of the last, lowers 10 m over 2 s, holds, rises over 3 s; jets once, 2 s in.
4. The pull can't be seen: **accepted** (a9823ed): about 20 specks a cell (times the lever) up a twisting column, turning to fire near the hole.
5. The slip jitters every frame: **accepted** (bd63163): its way is hashed on the footfall's number.
6. Containment reads as a gunsight: **accepted**, the director's 31r (a9823ed): four unmirrored talons, field only at tips and in cusp arcs, gapped over the disk.
7. Inner knees below the hips: **accepted**, the director's 40r (a9823ed): thigh 24, shin 104, the knee 6 m over the hip. The 12 m lift and the stamp's dust: **deferred** to a taped stride.
8. The fusion crown arch a thin rope: **accepted** (a9823ed): drawn by length, 2 blocks across, apex 10 m over the crowns.
9. legs-stride.png from the old build: **accepted**: re-rendered for the next round.
Challenge (footfall as the drum): **accepted** (bd63163 for the strike; a9823ed for the pour, the excursion's slam and the arch's escape).

## Art

1. Fusion arch dotted: **accepted** (a9823ed, `band`: sampled by length, thick across the curve).
2. Outline circles: **accepted** (a9823ed): the gimbal's ribs 2 blocks thick through hubs; the black hole's ring gone.
3. Fission heart floats: **accepted** (a9823ed): rods into the cocoon through grommets, two chains; the gimbal welded by a neck.
4. Ground marks ignore the real ground: **accepted** (a9823ed): the game reads the world's mirror for the top solid cell under each mark; the pool seeks its level column by column; drawn over the ground's own top cells. (The viewer, with no world, uses its flat ground.)
5. Palettes drifted: **accepted** (a9823ed): CRIT and HALO in look.rs (a test keeps acc_devices.rs's copies the same), look's SOOT, STEAM and DUST, no `mix`/`scale` colours, the empty melt a FIRE 5 crust. The swarm's lamp colour stays the lamp's (as every unit's).
6. No dither: **accepted** (a9823ed): `dith` per block in every `stf`.
7. Steady pure white: **accepted** (a9823ed): white only as a strike is let out and on A out of eclipse.
8. Blinks: **accepted**, the director's 51 (a9823ed): stepped stutters, eased falters, a twitch that holds. A true strobe is left to Benjamin.
9. Legs slimmer than asked: **partly**: the inner legs raised; the outer widths are choice 39's numbers (the measure at mid-shin is the 7.5 m waist). Toes over the ground: **deferred**.
10. The light's flat disc: **accepted** (a9823ed): hearts' lights reach 60 m. If the disc is the shared light pass's, that is for every unit: **deferred**.

## Performance

1. No numbers: **deferred** to a measured run (next stretch; the five launchers make it easy).
2. Recordings not replayable: **accepted** (bd63163): recordings carry the launcher's economy changes (`economy acc_tier 4`), applied by `build_planet`.
3. Drawn off screen: **accepted** (bd63163): culled in drones.rs.
4. Rubble query over the planet: **accepted** (bd63163): `Bodies::adrift_near` judges by place first.
5. Skin per cell per frame: **partly** (a9823ed): lobe rows looked up by index, bands by binary search, fission's `last_event` out of the skin; baking deferred until measured.
6. Strike blast cost: **deferred** to the measured run.
7. `slots_near` list lookup: **accepted** (bd63163).
8. Pending strike not hashed: **accepted** (bd63163).

## Game flow (hooks)

1. Zap discards mass: **accepted** (bd63163, `zap_e`, spill, `acc_zapped_kg`).
2. Per-device levels in the view: **deferred** (with the upgrade trees).
3. Levers rows: **deferred**.
4. Rubble per second hard-coded: **accepted** (`eat_rubble_s`).
5. Cell size from the first Accumulator: **deferred**.
6. A "fed" happening: **deferred**.
7. Overflow counted: **deferred**.
Ideas copied to docs/design/upgrade-ideas.md.
