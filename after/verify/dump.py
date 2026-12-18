"""Dumps inputs and outputs of the pure functions of the Python scripts, for after/src/verify.rs to reproduce.
Run from the repository root:   PYTHONIOENCODING=utf-8 python after/verify/dump.py <trace> <outdir> [samples per config]
It does not edit the scripts: it executes their text (like conv.py does), with two recording wrappers and two
text patches, listed below, that make necro_model.py's two order-dependent choices deterministic:
  P1  next((c for c in early if c in LAND_NAMES), None)      ->  the first land in sorted (name) order
  P2  min over the tutors of `early` with equal cost          ->  the first by name
Nothing else is changed. The per-sample functions are the bodies of `sample` and of necro_model's game loop with the
random draw (shuffle / pop) replaced by given lists."""
import sys, os, re, json, random, collections
trace, outdir = sys.argv[1], sys.argv[2]
NS = int(sys.argv[3]) if len(sys.argv) > 3 else 6000
os.makedirs(outdir, exist_ok=True)
SRC = open('research/15_review/convert_review.py', encoding='utf-8').read()
SPLIT = '\npos = [p for p in map(position, games) if p]'
HEAD = SRC.split(SPLIT)[0]
NECRO = open('research/14_card_scan/necro_model.py', encoding='utf-8').read()
STANDIN = "Peer into the Abyss=Demonic Consultation;Yawgmoth's Will=Tainted Pact"
ENVKEYS = ['EXTRA', 'STRICT', 'NO_INTENT', 'OPAL', 'GRASP', 'LOOP', 'STANDIN', 'KEEP']

class Names:
    def __init__(s): s.l = []; s.d = {}
    def ix(s, n):
        if n == '': return -1
        if n not in s.d: s.d[n] = len(s.l); s.l.append(n)
        return s.d[n]
    def many(s, it): return [s.ix(x) for x in it]
    def sset(s, it): return sorted(s.ix(x) for x in it)

def setenv(env):
    for k in ENVKEYS: os.environ.pop(k, None)
    os.environ.update(env)

def load(env, n_arg):
    setenv(env)
    ns = {'__name__': 'dump', '__file__': 'research/15_review/convert_review.py'}
    sys.argv = ['x', str(n_arg), trace, 'none']
    exec(HEAD, ns)
    return ns

def cfgdict(env):
    return {'extra': [x for x in env.get('EXTRA', '').split(';') if x], 'strict': env.get('STRICT', '') != '', 'no_intent': env.get('NO_INTENT', '') != '',
            'opal': env.get('OPAL', '') != '', 'grasp': int(env.get('GRASP', '0') or 0), 'loop': env.get('LOOP', '') not in ('', '0'), 'standin': env.get('STANDIN', '')}

def install(ns, rec, N, caps, rr):
    om, ow, owi = ns['mana'], ns['ways'], ns['wins']
    def mana(pool, land_drop, lands_out, led, start=0):
        r = om(pool, land_drop, lands_out, led, start)
        if len(rec['mana']) < caps and rr.random() < 0.4:
            rec['mana'].append(dict(pool=N.sset(pool), ld=bool(land_drop), lo=lands_out, led=bool(led), start=start, art=ns['ART_BF'][0], out=list(r)))
        return r
    def ways(piece, pool, lib, tops, stage1, used, breach_out, gy=()):
        r = ow(piece, pool, lib, tops, stage1, used, breach_out, gy)
        if len(rec['ways']) < caps and rr.random() < 0.08:
            rec['ways'].append(dict(piece=N.ix(piece), pool=N.sset(pool), lib=N.sset(lib), tops=tops, stage1=N.sset(stage1), used=N.many(used), bo=bool(breach_out), gy=N.sset(gy),
                                    out=[[c, N.many(u), t, ch] for c, u, t, ch in r]))
        return r
    def wins(pool, stage1, lib, land_drop, lands_out, tops, oracle, start=0, gy=()):
        r = owi(pool, stage1, lib, land_drop, lands_out, tops, oracle, start, gy)
        if len(rec['wins']) < caps and rr.random() < 0.7:
            rec['wins'].append(dict(pool=N.sset(pool), stage1=N.sset(stage1), lib=N.sset(lib), ld=bool(land_drop), lo=lands_out, tops=tops, oracle=bool(oracle), start=start, gy=N.sset(gy),
                                    art=ns['ART_BF'][0], out=[r[0], bool(r[1])]))
        return r
    ns['mana'], ns['ways'], ns['wins'] = mana, ways, wins

def gris_config(name, env, nsamples):
    ns = load(env, 1)
    N = Names(); rec = {'mana': [], 'ways': [], 'wins': [], 'samples': [], 'necro': []}
    rr = random.Random(11); install(ns, rec, N, 6000, rr)
    # sample_det: the body of sample() with the draw given
    m = re.search(r'def sample\(.*?(?=\npos = )', SRC, re.S) or re.search(r'def sample\(.*', SRC, re.S)
    code = SRC[SRC.index('def sample('):]
    code = code.split(SPLIT)[0] if SPLIT in code else code[:code.index('\npos = ')]
    a = code.index("    left = {k: list(v)"); b = code.index("    loss = ")
    code = code[:a] + "    lib, hand, out = list(FIX[0]), list(FIX[1]), list(FIX[2])\n" + code[b:]
    assert "    random.shuffle(lib)\n" in code
    code = code.replace("    random.shuffle(lib)\n", "", 1).replace('def sample(', 'def sample_det(', 1)
    exec(code, ns)
    pos = [p for p in map(ns['position'], ns['games']) if p]
    KIND = ns['KIND']; r = random.Random(5)
    for i in range(nsamples):
        p = r.choice(pos)
        left = {k: list(v) for k, v in KIND.items()}
        for v in left.values(): r.shuffle(v)
        take = lambda ks: [left[k].pop() for k in ks if left.get(k)]
        lib = take(p['lib']); hand = take(p['hand'])
        out = [left[k].pop() if left.get(k) else '' for k in p['bf']]
        r.shuffle(lib)
        cap = r.choice([5, 5, 5, 4, 3, 2]); oracle = r.random() < 0.85
        ns['FIX'] = (lib, hand, out)
        res = ns['sample_det'](p, cap, oracle)
        rec['samples'].append(dict(p={k: p[k] for k in ('left', 'fetches', 'turn', 'land_drop', 'played', 'vamp', 'seal', 'reanimate', 'bf')}, lib=N.many(lib), hand=N.many(hand), out=N.many(out),
                                   cap=cap, oracle=oracle, res=[res[0], bool(res[1]), res[2]]))
    rec['cfg'] = cfgdict(env); rec['names'] = N.l
    json.dump(rec, open(os.path.join(outdir, 'dump_%s.json' % name), 'w'))
    print(name, {k: len(v) for k, v in rec.items() if isinstance(v, list)})

def necro_config(name, env, nsamples_per_game, patch=True):
    setenv(env)
    ns = {'__name__': 'dumpn', '__file__': 'research/14_card_scan/necro_model.py'}
    sys.argv = ['x', str(nsamples_per_game), trace, 'none']
    exec(HEAD, ns)
    N = Names(); rec = {'mana': [], 'ways': [], 'wins': [], 'samples': [], 'necro': []}
    rr = random.Random(12); install(ns, rec, N, 4000, rr)
    tail = NECRO[NECRO.index('random.seed(7)'):]
    tail = tail[:tail.index("print('%d Necropotence")]
    p1 = "next((c for c in early if c in LAND_NAMES), None)"; p2 = "for c in (HAND_TUTOR.keys() | TOP_TUTOR.keys()) if c in early"
    assert p1 in tail and p2 in tail
    if patch:
        tail = tail.replace(p1, "next((c for c in sorted(early) if c in LAND_NAMES), None)").replace(p2, "for c in sorted(HAND_TUTOR.keys() | TOP_TUTOR.keys()) if c in early")
    tail, k = re.subn(r"tot\[('[^']*')\] \+= ([^;\n]+)", r"INC(\1, \2)", tail); assert k == 5, k
    hook = "rog = 'ROG' in bf0"; assert hook in tail
    tail = tail.replace(hook, "FLUSH(); START(lib, hand, out, 'ROG' in bf0, loss, hand0, bf0, lib0); " + hook, 1)
    cur = {'inp': None, 'inc': []}
    def INC(k, v): cur['inc'].append([k, v]); ns['tot'][k] += v
    games = []; cnt = [0]
    def START(lib, hand, out, rog, loss, hand0, bf0, lib0):
        cur['inp'] = dict(lib=list(lib), hand=list(hand), out=list(out), rog=rog, loss=loss); cur['inc'] = []
        if cnt[0] % nsamples_per_game == 0: games.append(dict(hand0=list(hand0), bf0=list(bf0), lib0=list(lib0), rog=rog, loss=loss))
        cnt[0] += 1
    def FLUSH():
        if cur['inp'] is not None:
            i = cur['inp']
            rec['necro'].append(dict(keep=ORD, rog=i['rog'], loss=i['loss'], lib=N.many(i['lib']), hand=N.many(i['hand']), out=N.many(i['out']), res=cur['inc']))
            cur['inp'] = None
    ORD = os.environ.get('KEEP', 'enabler,mana,counter,piece,tutor,land').split(',')
    ns.update(INC=INC, START=START, FLUSH=FLUSH)
    import io, contextlib
    exec(tail, ns); FLUSH()
    rec['cfg'] = cfgdict(env); rec['names'] = N.l
    json.dump(rec, open(os.path.join(outdir, 'dump_%s.json' % name), 'w'))
    if name == 'necro_default': json.dump({'cfg': cfgdict(env), 'necro_games': games}, open(os.path.join(outdir, 'parse_necro.json'), 'w'))
    print(name, {k: len(v) for k, v in rec.items() if isinstance(v, list)})

REVIEW = {'EXTRA': 'Burnt Offering;Sacrifice', 'STRICT': '1', 'NO_INTENT': '1', 'OPAL': '1', 'GRASP': '1', 'STANDIN': STANDIN}
gris_config('review', REVIEW, NS)
gris_config('grasp0', {**REVIEW, 'GRASP': '0'}, NS)
gris_config('grasp2', {**REVIEW, 'GRASP': '2'}, NS)
gris_config('loop', {**REVIEW, 'LOOP': '1'}, NS)
gris_config('plain', {}, NS)
gris_config('extra_loose', {'EXTRA': 'Burnt Offering;Sacrifice;Energy Tap', 'OPAL': '1', 'GRASP': '1', 'STANDIN': STANDIN}, NS)
NECRO_ENV = {'EXTRA': '', 'OPAL': '1', 'GRASP': '1', 'STANDIN': STANDIN}
necro_config('necro_default', NECRO_ENV, 5)
necro_config('necro_keep2', {**NECRO_ENV, 'KEEP': 'land,counter,tutor,mana,enabler,piece'}, 2)
necro_config('necro_keep3', {**NECRO_ENV, 'KEEP': 'enabler,piece,mana'}, 2)
necro_config('necro_grasp0', {**NECRO_ENV, 'GRASP': '0', 'OPAL': ''}, 2)

ns = load({**REVIEW}, 1)
pos = [p for p in map(ns['position'], ns['games']) if p]
json.dump({'cfg': cfgdict(REVIEW), 'games': len(ns['games']), 'positions': [{**{k: p[k] for k in ('left', 'fetches', 'turn', 'land_drop', 'vamp', 'seal', 'reanimate', 'hand', 'bf', 'lib')}, 'first_played': min([t for t, _ in p['played']] or [p['turn']])} for p in pos]},
          open(os.path.join(outdir, 'parse_positions.json'), 'w'))
print('positions', len(pos))
