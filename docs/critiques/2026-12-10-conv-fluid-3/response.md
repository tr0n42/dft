# Response: the conventional charge's cloud as a fluid, round three (10 Dec)

All three asked for rework. What changed after (commit after 589ca28), and what is left for Benjamin.

## Done
- **Accuracy's challenge, the thermal's own flow**: taken. The uniform frame carry is replaced by Hill's spherical vortex (`plume::Hill`, Batchelor §7.2), as wide as the cap and widening as it slows, rising at `thermal_rise`. Inside it the gas rolls round a ring; outside the flow falls off as the cube of the distance, so the ground's air stays still. The scripted rolling pair and the lobe pushers are gone. Result: a wide, flattened cap at 1 kt by 22-32 s (out/retro/conv1kt-r.png).
- **Dust carried in proportion to its load** (art 1): `1 - load²`, so it lags and drips rather than parking.
- **Shading by palette steps** (art 3): `Style::shade_steps` moves along SOOT's own steps instead of multiplying past its ends; the tone is set so lit tops reach SOOT's lighter steps. The cap now reads lighter than the sky, by value, not only by hue (cinematic 5).
- **Holes as it fades** (art's challenge): fading, a blast's cloud breaks into holes across its body by its carried texture, rather than thinning evenly and leaving its cores.
- **No dust salt in the cap** (art 4): the cap's knots are soot only.
- **Side throws** (cinematic 4): 8 laden knots at 45 degrees, larger, dark (part soot).
- **`smoke_lean`'s real anchor** (accuracy 5): 0.1, not 0, so the lever's log blend works.

## Left for Benjamin (with reasons)
- **The cloud's life at the real end** (accuracy 1, blocking): a kiloton TNT cloud stands for minutes; `smoke_life` real = 1.0 gives about 68 s. Moving the real anchor to about 6 changes every painted cloud at lever 0 too, so it is his call.
- **The rig's air** (accuracy 3): dev-planet-earth-g has 600 m of air, so the fade into space (his 9 Dec ruling) takes the cap at about 1.5 km. Giving the footage rig Earth's depth of air is his call.
- **At 100 t** the soot gathers in the ring's two cores with the stem's pale dust between them, which reads as a face (cinematic 2, art 1). At 1 kt it reads as a mushroom. Not solved.
- **The stem** at 1 kt stands under the cap but apart from it after about 20 s (art 1, cinematic 1).
- **The pressure solve** (`fluid_project`, off) and TNT's afterburn heat (accuracy 6) are noted.
- **Lever parts** (`smoke_roll`, `smoke_throw`, `dirt_rain`, `smoke_fire`, the black-smoke share): deferred.
