"""Three Blue Farm opponents: their lists, a mulligan rule and what they can stop us with.
Shared by analyze.py (the report) and resist.py (the table the optimiser reads). Run from the repository root."""
import json, glob, random, re, os

HERE = os.path.dirname(os.path.abspath(__file__))
db = json.load(open('data/cards.json', encoding='utf-8'))
db.update(json.load(open(os.path.join(HERE, 'cards_extra.json'), encoding='utf-8')))

ENGINE3 = {'Rhystic Study', 'Necropotence', 'Smothering Tithe'}
ENGINE_MORE = ENGINE3 | {'Mystic Remora', 'Esper Sentinel'}
TUTOR = {'Vampiric Tutor', 'Demonic Tutor', 'Imperial Seal', 'Enlightened Tutor', 'Diabolic Intent', 'Grim Tutor', 'Beseech the Mirror', 'Wishclaw Talisman'}
RITUAL = {'Dark Ritual', 'Cabal Ritual', 'Lotus Petal', 'Simian Spirit Guide', 'Elvish Spirit Guide', 'Rite of Flame', 'Culling the Weak', 'Chrome Mox', 'Mox Diamond', 'Mox Opal', 'Mox Amber'}
PACT = 'Pact of Negation'
FORCE = {'Force of Will', 'Force of Negation'}                    # free with one blue card to pitch
# Red Elemental Blast and Pyroblast are left out: of our win spells they only stop Polymorph and Chaos Mutation
ONE_MANA = {'Swan Song', 'Flusterstorm', "An Offer You Can't Refuse", 'Spell Pierce', 'Miscast'}
# our own turn, from 4,000 games of the list (research/10_opponents/our_logs.txt): spells cast on the turn of the attempt
P_THREE_SPELLS = {1: 1.00, 2: 0.33}     # Mindbreak Trap is free against us
P_TWO_SPELLS = {1: 1.00, 2: 0.72}       # a Silence in response to an earlier spell stops the turn
CMDR_FREE = {'Fierce Guardianship', 'Deflecting Swat'}            # free only with their commander in play
SILENCE = {'Silence', "Orim's Chant"}

def info(name):
    c = db[name]
    tl = c.get('type_line', '').split(' // ')[0]
    land = 'Land' in tl
    text = c.get('oracle_text', '') or ''
    fast = (not land) and (name in RITUAL or ('Artifact' in tl and c.get('cmc', 9) <= 2 and re.search(r'\{T\}[^.\n]*: Add', text) is not None and name != "Lion's Eye Diamond"))
    blue = (not land) and 'U' in (c.get('colors') or [])
    return land, fast, blue

decks = []
for f in sorted(glob.glob(os.path.join(HERE, 'lists', '*.txt'))):
    cards = []
    for l in open(f, encoding='utf-8'):
        l = l.strip()
        if l:
            n, name = l.split(' ', 1)
            cards += [name] * int(n)
    assert len(cards) == 98, f
    decks.append(cards)
INFO = {n: info(n) for d in decks for n in d}

def functional(hand, keep_n):
    lands = sum(INFO[c][0] for c in hand); fast = sum(INFO[c][1] for c in hand)
    if not (lands >= 2 or (lands >= 1 and fast >= 2)): return False
    return lands - (7 - keep_n) <= 4                      # too many lands, even after putting the extra ones on the bottom

def has(hand, group): return any(c in group for c in hand)

# keep rules: (hand of seven, cards we would keep) -> keep?
KEEP = {
    'loose: any hand with working mana': lambda h, n: n <= 5 or functional(h, n),
    'engine: wants Rhystic Study, Necropotence, Smothering Tithe, Mystic Remora, Esper Sentinel or a tutor at seven; any working hand at six':
        lambda h, n: n <= 5 or (functional(h, n) and (n <= 6 or has(h, ENGINE_MORE) or has(h, TUTOR))),
    'engine hunt: only Rhystic Study, Necropotence or Smothering Tithe will do at seven and at six; any working hand at five':
        lambda h, n: n <= 4 or (functional(h, n) and (n <= 5 or has(h, ENGINE3))),
}

def prio(c):   # what stays when cards go to the bottom: higher stays
    land, fast, blue = INFO[c]
    if c in ENGINE_MORE: return 9
    if c == PACT or c in FORCE or c == 'Mindbreak Trap': return 8
    if fast: return 7
    if c in TUTOR: return 6
    if c in ONE_MANA or c in CMDR_FREE or c in SILENCE: return 5
    return 3 if not land else 0   # lands are handled apart

def mulligan(deck, rule):
    """London mulligan with one free mulligan. Returns (kept hand, the rest of the library in random order, mulligans)."""
    m = 0
    while True:
        lib = deck[:]; random.shuffle(lib)
        seven, lib = lib[:7], lib[7:]
        n = 7 if m <= 1 else 8 - m
        if rule(seven, n):
            lands = [c for c in seven if INFO[c][0]]; rest = sorted((c for c in seven if not INFO[c][0]), key=prio, reverse=True)
            keep = lands[:3] + rest                       # three lands first, then spells by priority, then further lands
            keep += lands[3:]
            return keep[:n], lib, m
        m += 1

def counters(hand, turns):
    """(free counters they can cast, Mindbreak Traps, one-mana counters, free-with-commander, Silence effects)."""
    pact = hand.count(PACT)
    blue = sum(1 for c in hand if INFO[c][2] and c != PACT and not (turns >= 1 and c == 'Mystic Remora'))
    forces = sum(1 for c in hand if c in FORCE)
    k = min(forces, blue // 2)
    return (pact + k, hand.count('Mindbreak Trap'), sum(1 for c in hand if c in ONE_MANA) if turns >= 1 else 0,
            sum(1 for c in hand if c in CMDR_FREE), sum(1 for c in hand if c in SILENCE) if turns >= 1 else 0)

