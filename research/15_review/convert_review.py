"""research/15_review copy of research/14_card_scan/convert_test.py (unchanged there). Added, behind GRASP:
  GRASP=1   Praetor's Grasp in hand can take a missing Underworld Breach or Brain Freeze from an opponent's library (any
            deck has one, by assumption) for 3 mana plus the piece's cost, with certainty, also when ours was exiled by
            Demonic Consultation / Tainted Pact. A Grasp used this way is not used for the Oracle (line B is a separate
            line anyway), and the loop's finish then needs Mnemonic Betrayal (in hand or library).
  GRASP=2   the same, but the used Grasp still counts as the finish: after the loop it is in the graveyard and
            Underworld Breach casts it again, which is how the original rule already treats a Grasp milled by the loop.
  STANDIN="A=B"  the card A of the trace (played by the simulator as a blank) is read as card B (see below)
  LOOP=1    a colour test (pessimistic): the Breach loop counts only with Lion's Eye Diamond or Lotus Petal in the
            cards, the two that Breach recasts for mana of any colour; otherwise each Brain Freeze needs new blue mana
            and the rituals make black and red.
research/13_win_rate/convert.py with three test rules, switched on by environment variables:
  EXTRA="Burnt Offering;Sacrifice"   these cards make eight mana for one with Griselbrand in play (he is sacrificed after
                                     his last draw); Culling the Weak is dropped when one of them is used
  STRICT=1      their mana is black / red and Brain Freeze needs blue: the card only counts with a blue source besides
                the mana that casts it (a second free source, Lion's Eye Diamond, or a tutor that finds the Diamond)
  NO_INTENT=1   Diabolic Intent is not used in a hand that holds one of the EXTRA cards (one Griselbrand to sacrifice)
  OPAL=1        Mox Opal is a free source when two other artifacts are in play or cost nothing
  EXTRA="Burnt Offering;Sacrifice" STRICT=1 NO_INTENT=1 OPAL=1 python research/14_card_scan/convert_test.py 5 <trace> <out.json>
Everything below is the text of convert.py.

How often does a resolved Griselbrand win the game on the spot?
  python research/13_win_rate/convert.py [samples per position]      (from the repository root)   -> convert.json
  python research/13_win_rate/convert.py 10 positions_x.txt convert_x.json     another list: its trace, and where to write (main case only)

Input: positions.txt, the trace of 6,000 simulated games of the final list with the position each attempt is made from:
  target/release/run.exe --deck research/11_resolve_search/final/list.txt --keepProt 1000 --kinds 1 --trace 6000 --seed 20261217 > research/13_win_rate/positions.txt

For every game that puts Griselbrand on the battlefield the library is rebuilt card by card (the simulator plays kinds of
cards, so which card of a kind is where is drawn at random), Griselbrand draws seven cards as often as the life total
allows, and the rules below say whether the cards in hand win this turn. Nothing here is searched by the engine: it is a
rule of thumb written out, to turn "about 90%" into a number with its assumptions in the open.

Life: 40, less 1 for each fetch land played, 2 for a shock land, 2 for each turn Ancient Tomb has been out, 1 a turn for a pain land
(3 for Tarnished Citadel), 2 for Vampiric Tutor or Imperial Seal, 8 for Reanimate. Activations: as many as leave 1 life, 5 at most.

Wins this turn when one of these can be put together and paid for:
  A  Underworld Breach and Brain Freeze, with one mana left over to start the loop (Lion's Eye Diamond counts for
     everything after Breach itself); the loop mills us, then Mnemonic Betrayal or Praetor's Grasp casts an opposing
     Thassa's Oracle
  B  Praetor's Grasp for an opposing Thassa's Oracle (2 mana more), then Demonic Consultation or Tainted Pact
A missing piece can come from a tutor: Demonic Tutor, Diabolic Intent (Griselbrand is the sacrifice), Wishclaw Talisman,
Beseech the Mirror (casts the piece for free), Tainted Pact, Demonic Consultation (fails when the card is in the top six);
Vampiric Tutor, Imperial Seal, Scheming Symmetry, Mystical Tutor and Personal Tutor put a card on top, so they must be
found before the last activation, with a free mana source to cast them; Entomb finds Brain Freeze once Breach is out, and
a Demonic Tutor spent on Breach is cast again from the graveyard for it.
Mana: what the attempt left in the pool (every permanent is tapped for it), then Lotus Petal, Chrome Mox, Mox Diamond with
a land, Mox Amber, the land drop if it is unused, and every ritual and rock that nets mana. Colours are not checked.
With no mana at all, a Lion's Eye Diamond found early is cracked in response to the next activation (the cards held so far
are discarded; with Breach they can still be cast) and the three mana start the turn.

Three outcomes: wins this turn; "stuck" (the pieces are there or can be tutored, but there is no mana to start: he passes
the turn with Griselbrand and the best seven cards); "short" (the pieces are not there)."""
import re, sys, json, random, collections, os
HERE = os.path.dirname(os.path.abspath(__file__))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 20
POSITIONS = sys.argv[2] if len(sys.argv) > 2 else os.path.join(HERE, 'positions.txt')
OUT = sys.argv[3] if len(sys.argv) > 3 else os.path.join(HERE, 'convert.json')
random.seed(20261217)
EXTRA = [x for x in os.environ.get('EXTRA', '').split(';') if x]
STRICT = os.environ.get('STRICT', '') != ''
OPAL = os.environ.get('OPAL', '') != ''
ART_BF = [0]
ARTS = {'Sol Ring', 'Mana Vault', 'Grim Monolith', 'Chrome Mox', 'Mox Diamond', 'Mox Amber', 'Springleaf Drum', 'Paradise Mantle', 'Defense Grid', 'Wishclaw Talisman', "Lion's Eye Diamond", 'Lotus Petal', 'Serum Powder', 'Mox Opal'}
NO_INTENT = os.environ.get('NO_INTENT', '') != ''
GRASP = int(os.environ.get('GRASP', '0') or 0)
LOOP = os.environ.get('LOOP', '') not in ('', '0')

KIND = collections.defaultdict(list); games = []; g = None
for line in open(POSITIONS, encoding='utf-8', errors='replace'):
    line = line.rstrip('\n')
    m = re.match(r'kind (\S+) = (.*)', line)
    if m: KIND[m.group(1)].append(m.group(2)); continue
    m = re.match(r'--- game \d+: (win attempt on turn (\d)|no attempt)', line)
    if m: g = {'turn': int(m.group(2) or 0), 'lines': []}; games.append(g); continue
    if g is not None: g['lines'].append(line)
# STANDIN="Peer into the Abyss=Demonic Consultation": a card the simulator plays as a blank (so it is never cast before
# the attempt) is read as another card from here on, for "held back for after Griselbrand"
for pair in [x for x in os.environ.get('STANDIN', '').split(';') if '=' in x]:
    a, b = pair.split('=', 1)
    for v in KIND.values():
        for i, n in enumerate(v):
            if n == a: v[i] = b
LANDS = {k for k in KIND if k.startswith(('FETCH', 'DUAL', 'LANDG', 'RAINBOW')) or k in ('TOMB', 'CITY', 'VEIN', 'CAVERNS', 'DEPL_B', 'SACL_B', 'TOWER', 'QUARRY', 'ORCHARD')}
LAND_NAMES = {n for k in LANDS for n in KIND[k]}
FETCH_NAMES = {n for k in KIND if k.startswith('FETCH') for n in KIND[k]}
PAIN = {'City of Brass': 1, 'Mana Confluence': 1, 'Tarnished Citadel': 3, 'Starting Town': 1, 'Sulfurous Springs': 1, 'Underground River': 1}
SHOCK = {'Blood Crypt', 'Watery Grave'}
NET = {'Sol Ring': (1, 2), 'Mana Vault': (1, 3), 'Grim Monolith': (2, 3), 'Dark Ritual': (1, 3), 'Cabal Ritual': (2, 3), 'Culling the Weak': (1, 4),
       'Rite of Flame': (1, 2), 'Pyretic Ritual': (2, 3), 'Desperate Ritual': (2, 3), 'Seething Song': (3, 5), "Jeska's Will": (3, 5)}
HAND_TUTOR = {'Demonic Tutor': 2, 'Diabolic Intent': 2, 'Wishclaw Talisman': 3, 'Tainted Pact': 2, 'Demonic Consultation': 1, 'Beseech the Mirror': 4}
TOP_TUTOR = {'Vampiric Tutor': 1, 'Imperial Seal': 1, 'Scheming Symmetry': 1, 'Mystical Tutor': 1, 'Personal Tutor': 1}
COST = {'Underworld Breach': 2, 'Brain Freeze': 2, "Praetor's Grasp": 5, 'Demonic Consultation': 1, 'Tainted Pact': 2}   # Grasp: 3, and 2 for the Oracle
BY_MYSTICAL = {'Brain Freeze', "Praetor's Grasp", 'Demonic Consultation', 'Tainted Pact'}

def mana(pool, land_drop, lands_out, led, start=0):
    """(mana without Lion's Eye Diamond, with it, free sources)"""
    lands = [c for c in pool if c in LAND_NAMES]
    free = ('Lotus Petal' in pool) + ('Chrome Mox' in pool) + ('Mox Amber' in pool)
    spare = len(lands)
    if land_drop and spare: free += 2 if any(l in ('Ancient Tomb', 'City of Traitors', 'Crystal Vein') for l in lands) else 1; spare -= 1
    if 'Mox Diamond' in pool and spare: free += 1
    # test: Mox Opal is a free source with two other artifacts in play (those already there, and the ones that cost nothing)
    if OPAL and 'Mox Opal' in pool and ART_BF[0] + sum(1 for c in ('Lotus Petal', 'Chrome Mox', 'Mox Amber', 'Mox Diamond', "Lion's Eye Diamond", 'Paradise Mantle') if c in pool) >= 2: free += 1
    m = free + start; todo = {c: NET[c] for c in pool if c in NET}
    for c in EXTRA:                                   # test cards: one black or blue mana for eight with Griselbrand in play
        if c in pool:
            # STRICT: its mana is black and red, and Brain Freeze needs blue: it only counts with a blue source besides the
            # mana that casts it (a second free source, Lion's Eye Diamond, or a tutor that finds the Diamond)
            if STRICT and not (free >= 2 or pool & {"Lion's Eye Diamond", 'Demonic Tutor', 'Wishclaw Talisman', 'Wishclaw*', 'Beseech the Mirror'}): continue
            todo[c] = (1, 8)
            if c != 'Energy Tap': todo.pop('Culling the Weak', None)      # both sacrifice the one creature
    if 'Burnt Offering' in todo: todo.pop('Sacrifice', None)                # one Griselbrand to sacrifice
    if 'Cabal Ritual' in todo and len(todo) >= 5: todo['Cabal Ritual'] = (2, 5)          # threshold, late in a long chain
    if 'Rain of Filth' in pool and lands_out >= 2: todo['Rain of Filth'] = (1, lands_out)
    while True:
        c = next((c for c, (cost, out) in todo.items() if cost <= m), None)
        if c is None: break
        m += todo[c][1] - todo[c][0]; del todo[c]
    return m, m + (3 if led else 0), free + start

def ways(piece, pool, lib, tops, stage1, used, breach_out, gy=()):
    """every way to have `piece` castable: (cost, cards used, top tutors used, chance)"""
    out = []
    if piece in pool and piece not in used: out.append((COST[piece], (piece,), 0, 1.0))
    if breach_out and piece in gy: out.append((COST[piece], (), 0, 1.0))
    if GRASP and piece in ('Underworld Breach', 'Brain Freeze') and "Praetor's Grasp" in pool and "Praetor's Grasp" not in used:
        out.append((3 + COST[piece], ("Praetor's Grasp",), 0, 1.0))      # from an opponent's library
    if 'Wishclaw*' in pool and 'Wishclaw*' not in used and piece in lib: out.append((1 + COST[piece], ('Wishclaw*',), 0, 1.0))
    if piece not in lib: return out
    for t, c in HAND_TUTOR.items():
        if t not in pool or t in used or t == piece: continue
        if NO_INTENT and t == 'Diabolic Intent' and any(x in pool for x in EXTRA): continue
        if t == 'Beseech the Mirror': out.append((4 + (2 if piece == "Praetor's Grasp" else 0), (t,), 0, 1.0))   # the piece is cast for free; the Oracle is not
        elif t == 'Demonic Consultation': out.append((1 + COST[piece], (t,), 0, max(0.0, 1 - 6 / max(len(lib), 6))))
        else: out.append((c + COST[piece], (t,), 0, 1.0))
    if tops:
        for t in TOP_TUTOR:
            if t not in stage1 or t in used: continue
            direct = t in ('Vampiric Tutor', 'Imperial Seal', 'Scheming Symmetry') or (t == 'Mystical Tutor' and piece in BY_MYSTICAL) or (t == 'Personal Tutor' and piece == "Praetor's Grasp")
            if direct: out.append((1 + COST[piece], (t,), 1, 1.0))
            elif 'Demonic Tutor' in lib and 'Demonic Tutor' not in used: out.append((3 + COST[piece], (t, 'Demonic Tutor'), 1, 1.0))
    if breach_out and piece == 'Brain Freeze':
        if 'Entomb' in pool: out.append((1 + 2, ('Entomb',), 0, 1.0))
        if 'Demonic Tutor' in used: out.append((2 + 2, (), 0, 1.0))
    return out

def wins(pool, stage1, lib, land_drop, lands_out, tops, oracle, start=0, gy=()):
    """(chance the cards in `pool` win this turn, whether the pieces are there at all); the chance is 1 or 0, in between
    only through Demonic Consultation"""
    m0, m1, free = mana(pool, land_drop, lands_out, 'Lion\'s Eye Diamond' in pool, start)
    free1 = mana(stage1, land_drop, lands_out, False, start)[2]
    # mana that must be left after Brain Freeze to start casting from the graveyard: none with a free artifact there,
    # else the cost of the cheapest ritual already used, else two for whatever the first Brain Freeze mills
    loop = 0 if pool & {'Lotus Petal', "Lion's Eye Diamond"} else min([NET[c][0] for c in pool if c in NET and c not in ('Sol Ring', 'Mana Vault', 'Grim Monolith', 'Culling the Weak')] or [2])
    finish = bool({'Mnemonic Betrayal', "Praetor's Grasp"} & (pool | lib))      # one of them is left to cast the Oracle
    best, pieces = 0.0, False
    if LOOP and not (pool & {"Lion's Eye Diamond", 'Lotus Petal'}) and not ({"Lion's Eye Diamond", 'Lotus Petal'} & set(gy)): finish = False
    for cb, ub, tb, pb in ways('Underworld Breach', pool, lib, tops, stage1, (), False) if finish else ():
        for cf, uf, tf, pf in ways('Brain Freeze', pool, lib, tops - tb, stage1, ub, True, gy):
            if tb + tf > tops: continue
            if GRASP == 1 and "Praetor's Grasp" in ub + uf and 'Mnemonic Betrayal' not in (pool | lib): continue
            pieces = True
            if cb <= m0 and cb + cf + loop <= m1 and tb + tf <= free1: best = max(best, pb * pf)
    if oracle:
        for cg, ug, tg, pg in ways("Praetor's Grasp", pool, lib, tops, stage1, (), False):
            for last in ('Demonic Consultation', 'Tainted Pact'):
                for cl, ul, tl, pl in ways(last, pool, lib, tops - tg, stage1, ug, False):
                    if tg + tl > tops: continue
                    pieces = True
                    if cg + cl <= m0 and tg + tl <= free1: best = max(best, pg * pl)
    return best, pieces

SPELL_COST = {'Reanimate': 1, 'Lukka, Coppercoat Outcast': 5, 'Chaos Mutation': 5}
def position(g):
    st = next((l.strip() for l in g['lines'] if l.strip().startswith('state:')), None)
    w = next((l for l in g['lines'] if 'WIN: ' in l), None)
    if not st or not w: return None                       # no attempt, or Necropotence
    m = re.match(r'state: land=(\d+) mana=(\d+) hand=(.*) \| bf=(.*) \| lib=(.*)', st)
    sp = lambda s: [x for x in s.split(',') if x]
    hand, bf, lib = sp(m.group(3)), [x.rstrip('*') for x in sp(m.group(4))], sp(m.group(5))
    spell = w.split('WIN: ')[1].replace(' (tutored)', '')
    reanimate = spell.endswith('Reanimate')
    gone = 'BESEECH' if spell.startswith('Beseech') else next(k for k, v in KIND.items() if spell in v)
    if gone in hand: hand.remove(gone)
    if 'GRISEL' in lib: lib.remove('GRISEL')
    played = [(int(t), n) for t, n in re.findall(r'  T(\d): land (.*)', '\n'.join(g['lines']))]
    fetches = sum(1 for _, n in played if any(f in n for f in FETCH_NAMES))      # the battlefield shows the land that was fetched
    if 'LED' in bf: hand.append('LED')                                             # on the battlefield, not cracked yet
    vamp = sum(1 for l in g['lines'] if 'tutor with Vampiric' in l); seal = sum(1 for l in g['lines'] if 'tutor with Imperial Seal' in l)
    left = max(0, int(m.group(2)) - (4 if spell.startswith('Beseech') else SPELL_COST.get(spell, 4)))
    return {'left': left, 'fetches': fetches, 'turn': g['turn'], 'hand': hand, 'bf': bf, 'lib': lib, 'land_drop': m.group(1) == '0', 'played': played, 'vamp': vamp, 'seal': seal, 'reanimate': reanimate}

def sample(p, max_act=5, oracle=True):
    left = {k: list(v) for k, v in KIND.items()}
    for v in left.values(): random.shuffle(v)
    take = lambda ks: [left[k].pop() for k in ks if left.get(k)]
    lib = take(p['lib']); hand = take(p['hand'])
    out = [left[k].pop() if left.get(k) else '' for k in p['bf']]            # what is on the battlefield, as far as kinds tell
    loss = 8 * p['reanimate'] + 2 * p['vamp'] + p['seal'] + p['fetches']
    lands_out = 0
    for k, n in zip(p['bf'], out):
        if k not in LANDS: continue
        lands_out += 1
        turns = p['turn'] - min([t for t, _ in p['played']] or [p['turn']]) + 1 if k == 'TOMB' else (p['turn'] + 1) // 2
        loss += 2 if n in SHOCK else 2 * turns if k == 'TOMB' else PAIN.get(n, 0) * turns
    acts = max(0, min(max_act, 5, (40 - loss - 1) // 7))
    ART_BF[0] = sum(1 for n in out if n in ARTS and n != 'Mox Opal')
    random.shuffle(lib)
    if 'WISHCLAW' in p['bf']: hand.append('Wishclaw*')                    # already out: one mana to use
    best, pieces = 0.0, False
    for tops in (0, 1, 2):                                # every top-of-library tutor costs the last activation one card
        if tops and acts < 1: break
        drawn = lib[:7 * acts - tops]
        stage1 = set(hand) | set(lib[:7 * (acts - 1)]) if acts else set(hand)
        rest = set(lib[len(drawn):])
        pool = set(hand) | set(drawn)
        w, pc = wins(pool, stage1, rest, p['land_drop'], lands_out, tops, oracle, p['left'])
        best = max(best, w); pieces = pieces or pc
        if best < 1.0 and "Lion's Eye Diamond" in pool:   # cracked in response to activation j + 1, for the mana to start
            for j in range(1, acts):
                early = set(hand) | set(lib[:7 * j])
                if "Lion's Eye Diamond" not in early or mana(early, p['land_drop'], lands_out, False, p['left'])[2] > 0: continue
                late = set(lib[7 * j:7 * acts - tops])
                w, pc = wins(late, set(lib[7 * j:7 * (acts - 1)]), rest, False, lands_out, tops, oracle, 3, early)
                best = max(best, w); break
        if best == 1.0: break
    return best, pieces, acts

pos = [p for p in map(position, games) if p]
res = {}
for label, cap, oracle in [('full', 5, True), ('no_oracle_line', 5, False), ('four_activations', 4, True), ('three_activations', 3, True), ('two_activations', 2, True)][:1 if len(sys.argv) > 3 else 9]:
    tot = collections.defaultdict(lambda: [0.0, 0.0, 0]); acts_n = collections.Counter()
    for p in pos:
        for _ in range(N):
            w, pc, a = sample(p, cap, oracle)
            for key in ('all', 'T%d' % p['turn'], 'reanimate' if p['reanimate'] else 'polymorph'):
                tot[key][0] += w; tot[key][1] += (1 - w) * pc; tot[key][2] += 1
            acts_n[a] += 1
    res[label] = {k: {'wins': round(v[0] / v[2], 4), 'stuck': round(v[1] / v[2], 4), 'short': round(1 - (v[0] + v[1]) / v[2], 4)} for k, v in sorted(tot.items())}
    res[label]['activations'] = {str(a): round(n / sum(acts_n.values()), 4) for a, n in sorted(acts_n.items())}
    print('%-18s' % label, '  '.join('%s %.1f/%.1f/%.1f' % (k, 100 * v['wins'], 100 * v['stuck'], 100 * v['short']) for k, v in res[label].items() if k != 'activations'), '  activations', res[label]['activations'])
print('(wins this turn / stuck for mana / short of pieces, %)')
json.dump({'positions': len(pos), 'samples': N, 'outcomes': res}, open(OUT, 'w'), indent=1)
