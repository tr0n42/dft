"""The unit set's review page (Benjamin, 28 Dec: "building a mockup page of the entire unit set ...
ensure their demo animations are recorded from actual gameplay ... list avilable upgrades to every
unit, build the elite and OC variants").

    python tools/unitpage.py            -> out/unitpage/index.html + media/ + font

Each unit's clips come from out/units/<clip>-<tier>.webp (tools/film/rigfilm.sh, unitfilm.sh: the
game itself, filmed frame-locked), re-encoded smaller for the page. Its upgrades are its run-tree
branch in data/meta-tree.toml (the nodes that follow it), its unlock place the hull line there.
"""
import html, json, os, shutil, tomllib
from PIL import Image, ImageSequence

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'out', 'unitpage')
CLIPS = os.path.join(ROOT, 'out', 'units')

# The units in the order they unlock (docs/design/unit-roster.md, "Where they unlock"), then the
# lottery's. `tree`: its node in data/meta-tree.toml; `clip`: its clips' name in out/units/;
# `run`: run-tree nodes by hand where the tree has no branch under the unit itself.
UNITS = [
    dict(id='cutter', name='Cutter', tree='mk-cutters', clip='cutter', place='From the start',
         does='The swarm itself: small grey drones eating any ground, statistical flocks over every working face.',
         says='"They behave like bees or ants." (10 Nov)',
         run=['cutting-power', 'matter-compression', 'cutter-flight', 'lean-frames', 'long-life', 'cutter-carapace', 'cutter-reach', 'cutter-thrift'],
         elite='Mk refit: flies and cuts 30% faster.',
         oc=('GORGER', 'Digests as it cuts and carries three times as much. Gorged cutters glow through their bellies; now and then one bursts, its load scattered as rubble.')),
    dict(id='hauler', name='Hauler', tree='hauler-thrusters', clip='hauler', place='From the start today; the first unit unlocked once the small start is built (hull 1 of 15)',
         does='Carries the flocks\' loads up to the mother swarm.',
         says='"The game\'s 12x9 hull with a small hold and tentacle legs: keep." (10 Nov)',
         run=['hauler-thrusters', 'hauler-hold', 'lean-drives', 'quick-clamps', 'hauler-carapace', 'hauler-parts', 'logistics', 'feeding-arms'],
         elite='Refit drives and hold: 30% faster, 25% more per trip.',
         oc=('BLOAT', 'Overfills to twice its hold and drips rubble from it on the way up, onto the cutters under it.')),
    dict(levers='reach under the surface (4 m), crunch rate (14 cells/s), hardest rock (6; Elite 8), throw distance', id='tiller', name='Tiller', tree='tiller', clip='tiller', place='Hull 1 of 14', extras=[('normal-wide', 'Wide')],
         does='Roams the surface for hard ground and crunches it to loose rubble the cutters scoop, throwing clumps over its shoulder: the main scouring agent.',
         says='"I prefer it actually dig and toss material around like a creature instead of a precision instrument." (28 Dec)',
         elite='Seam-follower: takes hardness 7-8, reaches half again as deep; the snout under its claws.',
         oc=('RAMPAGE', 'Crunches on the Accelerator\'s surges and throws its spoil two to three times as far, into the cutters there.')),
    dict(id='sapper', name='Sapper', tree='sapper', clip='sapper', place='Hull 2 of 14',
         does='Made to order where cutters stall: crawls down the cracks with a charge and goes off, leaving loose rock.',
         says='"Bigger booms are more fun." (25 Nov)',
         elite='Half again the yield: wider loosening a charge.',
         oc=('CHAIN', 'A charge sets off its buried neighbours: two smaller blasts either side after it. More cutters die.')),
    dict(levers='tentacle reach (40 m), tentacles (6), depth (20 m), burrow speed (2.5 m/s), hardest rock (4), churn band (3.5 m)', id='fracker', name='Fracker', tree='fracker', clip='fracker', place='Hull 3 of 14', extras=[('normal-cycle', 'Whole cycle')],
         does='Burrows like a sapper, spreads explosive tentacles sideways under a field, climbs back out and fires them like the fissure charge: the ground churns along every tentacle.',
         says='"It buried itself much like the sapper, extends its tentacles acorss a field, then emerges back to the surface, detonating the tentacles." (28 Dec)',
         elite='Bores 1.6x deeper behind a hardened nose that hard rock doesn\'t slow, two more tentacles, churns rock up to hardness 6.',
         oc=('CREEP', 'For three minutes after each field, slow slump waves roll outward along the old tentacle lines, crunching the ground at their front and burying the cutters there.')),
    dict(levers='loads a second (12), hot spots served (2), shift speed (20 m/s), reach (140 m), climb speed (24 m/s), lift energy', id='express', name='Express couriers', tree='express', clip='express', place='Hull 4 of 14', extras=[('normal-queue', 'The queue')],
         does='Where cutters wait longest for a hauler, a stream of couriers pours down from the mother swarm, takes their loads and carries them up: haulage spikes evened.',
         says='"It\'s purpose is to help even our demand spikes for haulage." (28 Dec)',
         elite='Also counts the cutters about to come home to a flock with no hauler, serves one more spot, and climbs a shorter way to a cargo ship.',
         oc=('THROAT', 'The funnel fuses into a dark mouth: three times the loads, four times the climb, but on a surge it inhales the cutters near it and on a stall it retches part of what it carries back onto the ground.')),
    dict(id='accumulator', name='Accumulator', tree='accumulator', clip='accumulator', place='Hull 5 of 14',
         does='The walking reactor: lands first and burns rock for the swarm\'s power, its devices from the furnace to the black hole.',
         says='"Solves the early energy crisis as the swarm expands." (23 Dec)',
         elite='A surer, faster stride: 30% quicker to new ground.',
         oc=('GLUTTON', 'Feeds from the ground under its feet for energy, glazing it to glass the cutters cut slowly; the cutters there die in the heat.')),
    dict(id='tunneler', name='Tunneler', tree='tunneler', clip='tunneler', place='Hull 6 of 14',
         does='The vanguard: bores to the richest rock through the fog, breaks hard strata, caps magma, and goes off at its end.',
         says='"Makes digging efficient, gets through harder material." (23 Dec)',
         elite='A second drill ring: half again the drilling power.',
         oc=('HYDRA', 'Its shaft splits and every split shakes it down: rings of rock round its head loosened, cutters near it buried.')),
    dict(levers='first reach (70 m), reach growing with the log of strikes (115 m), range (320 m), cells loosened a strike (8), strike rate', id='dowser', name='Dowser', tree='dowser', clip='dowser', place='Hull 7 of 14', extras=[('normal-sweep', 'Wide')],
         does='Seismic surveying: each strike of its anvil head lifts the fog a little further in a half circle below it, and loosens the ground near it a little.',
         says='"Revealing a bit more every time it strikes." (28 Dec)',
         elite='Reaches half again as far, and hears a Heart or core within three times its range: a listening plate, the Heart pulsing back.',
         oc=('ECHO', 'Now and then, likelier the longer since the last, one slam\'s wave reaches 2.5 km; every slam kills the cutters near it.')),
    dict(id='heatsink', name='Heat sink', tree='heat-sink', clip='heatsink', place='Hull 8 of 14',
         does='Hovers over magma and freezes it to mineable stone with slow cooling tentacles, venting steam.',
         says='"Cools small pools fully; freezes a tunneler-wide passage through deep magma." (25 Nov)',
         elite='Twice the fins: freezes twice as fast, reaches further, outlasts idle spells.',
         oc=('LEECH', 'Turns the magma\'s heat into energy, up to Carnot\'s limit; steam bursts round it kill cutters.')),
    dict(levers='mending (3 s a second), cooling (25%), energy ration (1500 E), reach (70 m), hauler mending, parts (28 g of refined stock a cutter-second mended)', id='tender', name='Tender', tree='tender', clip='tender', place='Hull 9 of 14',
         does='A field nurse over a flock: tiny repair mites hop to the cutters and weld and refuel them with short lasers, draining the flock\'s wear and heat.',
         says='"It has tiny repair drones that fix and refuel cutters with small lasers." (28 Dec)',
         elite='Mends the flock\'s haulers too: a big clamp raised on its back.',
         oc=('SURGEON', 'On surges its mites graft scrap onto a cohort, which tears the ground loose round it; every few seconds grafts fail and cutters fall in showers of sparks.')),
    dict(levers='search range (600 m), proboscis reach (34 m) and depth (60 m), drink rate (12 cells/s), tank (600 t), air drawn (2 t/s, from the body\'s own air)', id='siphon', name='Siphon', tree='siphon', clip='siphon', place='Hull 10 of 14', extras=[('normal-sea', 'Sea')],
         does='Drinks liquids and gas: a proboscis into a sea or the air, the swarm taking what it drinks, the floor beneath laid bare.',
         says='"The siphon should probably sit after the heat sink but before the walkers." (23 Dec)',
         elite='Two proboscises, and it keeps drinking while its couriers carry the load up.',
         oc=('LUNG', 'On surges its gills draw the air in hard: the wind flings clumps of loose ground and kills the cutters near it.')),
    dict(levers='kites (60), sail span (32 m), conversion (30%), night cell, height over the swarm (12 m), light thrown on the focus (90%)', id='helios', name='Helios flock', tree='helios', clip='helios', place='Hull 11 of 14',
         does='A ragged lens of mirror sails over the swarm, turned edge-on to the star, flashing in waves: extra energy on worlds near a bright star, a small earner elsewhere.',
         says='"A supplementary energy generation unit useful on planets with high solar energy." (28 Dec)',
         elite='Each sail banks the day\'s catch in a cell and pays it out through the night.',
         oc=('BURNING GLASS', 'The mirrors throw their light on one focus that walks the ground, melting it to glass and breaking rock loose for the cutters; on surges it lurches across the cutters\' lanes and burns them.')),
    dict(id='forester', name='Forester', tree='forester', clip='forester', place='Hull 12 of 14',
         does='A tall tripod that clears plant life ahead of the cutters: bladed claws, a burning laser, spreading fire.',
         says='"Mostly for fun." (25 Nov)',
         elite='Faster strides and shears, half again the bag.',
         oc=('WILDFIRE', 'Its burns come three times as often and the fire jumps to the cutters near it.')),
    dict(id='abductor', name='Abductor', tree='abductor', clip='abductor', place='Hull 13 of 14',
         does='The forester\'s twin for fauna: snatches animals, shoots back at defences, bursts the rest to biomass.',
         says='"When life fights back with defences or runs away." (23 Dec)',
         elite='A carapace over its legs: twice as hard to bring down, faster in the chase.',
         oc=('THRALL', 'Each catch is rebuilt as a short-lived digging cohort round it, which wanders into the swarm\'s traffic.')),
    dict(levers='layer depth (3 m), push speed (6 m/s), strip length (300 m), bench (10 m), passes (6), cells broken a second (60)', id='maw', name='Maw', tree='maw', clip='maw', place='Hull 14 of 14', extras=[('normal-passes', 'Passes')],
         does='A bulldozer the size of a district scraping whole layers of ground off in one direction, whatever they are made of.',
         says='"It\'s closer to a bulldozer that uses it\'s incredible power to scrape up layers of material in a single direction." (28 Dec)',
         elite='Layers 1.7x as deep for four fifths of the energy; ripper tines under the blade.',
         oc=('GORGE', 'A second blade under the first: two layers at once, and an overhang that falls on anything beneath.')),
    dict(levers='reach (160 m), weld time (1.2 s), energy a raise (0.6 of a new cutter)', id='necromancer', name='Necromancer', tree='necromancer', clip='necromancer', place='Lottery only', lottery=True,
         does='A very fast ship raising the swarm\'s wrecks as cutters, as long as there is energy.',
         says='"It\'s a super fast ship that just goes around resurrecting rapidly as long as there\'s energy to do so." (23 Dec)'),
    dict(levers='pit radius (16 m), dig rate (30 cells/s), walk between pits (14 m)', id='phage', name='Phage', tree='phage', clip='phage', place='Lottery only', lottery=True,
         does='A hive machine breeds far better cutters, digs out a round pit, calls them back in, and walks on.',
         says='"A localized flock that is driven by a large machine that generates specialized cutters." (28 Dec)'),
    dict(levers='sphere radius (7 m), cut time (8 s)', id='shepherd', name='Shepherd', tree='shepherd', clip='shepherd', place='Lottery only', lottery=True, extras=[('normal-hole', 'The hole')],
         does='Single use: cuts a solid sphere out of the ground with lasers and tows it straight home, credited one for one.',
         says='"Cashing in the material 1 for 1 back home." (28 Dec)'),
    dict(levers='speed (4 m/s), length (700 m), depth (80 m)', id='eater', name='The Eater of Worlds', tree='eater-of-worlds', clip='eater', place='Lottery only', lottery=True, extras=[('normal-link', 'Both ends'), ('exit', 'Exit')],
         does='A giant worm boring through the planet with a wormhole in its mouth; what it eats pours out of the exit as a mound for the cutters.',
         says='"Falling out of the wormhole exit and creating a mound of material." (28 Dec)'),
]

TIERS = [('normal', 'Normal'), ('elite', 'Elite'), ('oc', 'Overclocked')]


def upgrades(tree, u):
    """The unit's run-tree branch: its own list, or the run nodes that follow its node (and those
    that follow them)."""
    ids = {n['id']: n for n in tree['node']}
    if 'run' in u:
        return [ids[i] for i in u['run'] if i in ids]
    out, front = [], [u['tree']]
    for _ in range(3):
        nxt = []
        for n in tree['node']:
            if n['tree'] == 'run' and any(a in front for a in n.get('after', [])) and n not in out:
                out.append(n)
                nxt.append(n['id'])
        front = nxt
    return out


def shrink(src, dst, w=400, fps=8, most_s=12.0):
    """A clip re-encoded for the page: narrower, 8 frames a second of playback, at most `most_s`
    long (a longer take plays faster). Returns how many times real speed it plays."""
    im = Image.open(src)
    frames = [(f.convert('RGB'), f.info.get('duration', 100)) for f in ImageSequence.Iterator(im)]
    real = sum(d for _, d in frames) / 1000.0
    speed = max(1.0, real / most_s)
    n = max(2, min(len(frames), round(real / speed * fps)))
    pick = [frames[round(i * (len(frames) - 1) / (n - 1))][0] for i in range(n)]
    pick = [g.resize((w, round(g.height * w / g.width)), Image.NEAREST) for g in pick]
    dur = int(1000 * real / speed / n)
    pick[0].save(dst, save_all=True, append_images=pick[1:], duration=dur, loop=0, quality=60, method=4)
    return round(speed, 1)


def main():
    tree = tomllib.load(open(os.path.join(ROOT, 'data', 'meta-tree.toml'), 'rb'))
    ids = {n['id']: n for n in tree['node']}
    os.makedirs(os.path.join(OUT, 'media'), exist_ok=True)
    shutil.copy(os.path.join(ROOT, 'game', 'assets', 'fonts', 'dft-block-soft.ttf'), os.path.join(OUT, 'dft-block-soft.ttf'))
    data = []
    for u in UNITS:
        node = ids.get(u['tree'], {})
        tiers = [TIERS[0]] if u.get('lottery') else TIERS
        clips = {}
        speeds = {}
        extras = [(k, t) for k, t in u.get('extras', []) if os.path.exists(os.path.join(CLIPS, f"{u['clip']}-{k}.webp"))]
        for key, _ in tiers + extras:
            src = os.path.join(CLIPS, f"{u['clip']}-{key}.webp")
            if os.path.exists(src):
                name = f"{u['id']}-{key}.webp"
                try:
                    speeds[key] = shrink(src, os.path.join(OUT, 'media', name))
                except Exception as e:
                    print('skipped', src, e)
                    continue
                clips[key] = 'media/' + name
        ups = upgrades(tree, u)
        data.append(dict(
            id=u['id'], name=u['name'], place=u['place'], stage=node.get('stage'), lottery=bool(u.get('lottery')),
            does=u['does'], says=u['says'], elite=u.get('elite'), oc=u.get('oc'), state=node.get('state', ''),
            clips=clips, speeds=speeds, extras=[[k, t] for k, t in extras if k in clips], upgrades=[dict(name=n['name'], blurb=n['blurb'], state=n['state']) for n in ups],
            levers=u.get('levers'), elite_node=ids.get('elite-' + u['tree'], {}).get('blurb')))
    page = open(os.path.join(ROOT, 'tools', 'unitpage.html'), encoding='utf-8').read()
    page = page.replace('/*DATA*/[]', json.dumps(data, ensure_ascii=False))
    open(os.path.join(OUT, 'index.html'), 'w', encoding='utf-8').write(page)
    n = sum(len(d['clips']) for d in data)
    size = sum(os.path.getsize(os.path.join(OUT, 'media', f)) for f in os.listdir(os.path.join(OUT, 'media')))
    print(f'{OUT}: {len(data)} units, {n} clips, {size // 1024} KB of media')


if __name__ == '__main__':
    main()
