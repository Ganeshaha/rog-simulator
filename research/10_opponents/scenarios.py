"""Other tables for the optimiser's --resist option: fewer interactive opponents, and creature removal counted.
  python research/10_opponents/scenarios.py [pods]      (from the repository root)   -> research/10_opponents/scn_*.json

Same model as resist.py (read that first), with two changes:
  farms    how many of the three opponents are Blue Farm decks; the others never interact
  removal  a polymorph also fails when Rograkh is removed in response. One-mana removal in the hand of an opponent who has
           had a turn (Chain of Vapor, Into the Flood Maw, Swords to Plowshares, Path to Exile) and Orcish Bowmasters in
           the hand of one who has had two count as one-mana stops; Snuff Out counts as a free one, and so does Snapback
           (44 of the 48 lists) when its owner has a blue card left to exile for it. They do nothing against Necropotence.
Four corrections from the review of 2026-12-17 are in these tables and not in resist.json (which the searches used):
  Commandeer and Misdirection (24 and 29 of the 48 lists) are free stops when their owner has the blue cards to pitch
    after the Forces: Commandeer always against Necropotence, Reanimate, Lukka, Reality Scramble and Beseech the Mirror
    and with another creature in play against the targeted polymorphs; Misdirection against Reality Scramble and, with
    another creature in play, against the single-target polymorphs. "Another creature in play": 30% / 70% / 90% on our
    turn 1 / 2 / 3, a guess.
  Silence and Orim's Chant only count when we cast an earlier spell that turn to respond to (100% / 72% / 40%).
  Red Elemental Blast and Pyroblast are one-mana stops against the blue polymorphs (39% of polymorph attempts).
Still not counted: Flusterstorm's extra copies, and that a Reanimate attempt is hit by Mental Misstep and not by removal.

"pods_unc" is the same table for an attempt that cannot be countered (Boseiju, Who Shelters All paying for the polymorph,
or Mistrise Village's ability used first). Counterspells do not stop it. What still does: creature removal in response,
Commandeer and Misdirection (they do not counter), Mindbreak Trap (it exiles) and a Silence cast before it. Their
counterspells then only matter in the fight over one of those (we counter the removal, they counter our counterspell).
So a pod with none of those live is written as [0, 0, 0] and any other pod with everything it holds. Which one-mana
cards have the mana open is decided here, with the same q, on a random stream of its own (the other tables do not change);
the optimiser reads this table with q = 1.

For the two pods with removal, _qlow and _qhigh are the same tables with "q" (the chance that an opponent holding a
one-mana stop has the mana open) at 0.6 and 1.4 times the usual 0.3 / 0.5 / 0.6."""
import json, random, sys, collections, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pod import *

TRIALS = int(sys.argv[1]) if len(sys.argv) > 1 else 200000
RULE = [r for l, r in KEEP.items() if l.startswith('engine:')][0]
THREE_SPELLS = {1: 1.00, 2: 0.33, 3: 0.33}
PACT_USED = 0.5
EXTRA = {1: 0, 2: 1, 3: 2}
PAID_NECRO = {'Swan Song', "An Offer You Can't Refuse", 'Spell Pierce'}
SILENCE = {'Silence', "Orim's Chant"}
TWO_SPELLS = {1: 1.00, 2: 0.72, 3: 0.40}      # an earlier spell that turn for a Silence to answer
CREATURE = {1: 0.30, 2: 0.70, 3: 0.90}        # another creature in play to retarget a polymorph to
RED_BLAST = {'Red Elemental Blast', 'Pyroblast'}
REANIMATE = 0.135                               # share of the non-Necropotence attempts that are a Reanimate
BLUE_POLY = 0.39                               # share of polymorph attempts that are blue spells
# kinds of attempt, as shares of the non-Necropotence attempts of the final list: (up to, Commandeer, Misdirection)
#   'always', 'creature' (needs another creature in play) or 'never'
KINDS = [(0.076, 'always', 'always'),         # Reality Scramble
         (0.32, 'always', 'never'),           # Reanimate, Lukka, Beseech the Mirror
         (0.88, 'creature', 'creature'),      # Polymorph, Transmogrify, Chaos Mutation
         (1.01, 'creature', 'never')]         # Divergent Transformations (two targets)
PAID_POLY = PAID_NECRO | {'Flusterstorm', 'Miscast'}
REMOVAL_1 = {'Chain of Vapor', 'Into the Flood Maw', 'Swords to Plowshares', 'Path to Exile'}
REMOVAL_2 = {'Orcish Bowmasters'}
REMOVAL_FREE = {'Snuff Out'}

Q = {1: 0.3, 2: 0.5, 3: 0.6}
QF = (1.0, 0.6, 1.4)                           # q as it is, and for the _qlow and _qhigh tables
def pods(farms, removal, seed):
    random.seed(seed)
    tab = {(w, T): collections.Counter() for w in ('poly', 'necro') for T in (1, 2, 3)}
    unc = {f: {(w, T): collections.Counter() for w in ('poly', 'necro') for T in (1, 2, 3)} for f in QF}
    rnd = {f: random.Random(seed * 7 + i) for i, f in enumerate(QF)}
    for _ in range(TRIALS):
        seat = random.randrange(4)
        seats = random.sample(range(3), farms)                 # which of the three opponents are Blue Farm
        opp = [mulligan(random.choice(decks), RULE)[:2] + (i < seat,) for i in seats]
        u = random.random(); u2 = random.random(); uc = random.random(); blue_poly = random.random() < BLUE_POLY
        uk = random.random(); com_rule, mis_rule = next((c, m) for top, c, m in KINDS if uk < top)
        reanimate_free = not (0.076 <= uk < 0.076 + REANIMATE)             # a Reanimate does not need Rograkh
        for T in (1, 2, 3):
            free = {'poly': 0, 'necro': 0}; mis = 0; paid = {'poly': 0, 'necro': 0}
            fstop = {'poly': 0, 'necro': 0}; pstop = {'poly': 0, 'necro': 0}   # of those, the ones that are not counterspells
            live = {'always': True, 'never': False, 'creature': uc < CREATURE[T]}
            for hand, lib, before in opp:
                turns = T if before else T - 1
                cards = hand + lib[:turns + (EXTRA[T] if turns >= 1 else 0)]
                blue = sum(1 for c in cards if INFO[c][2] and c != PACT and not (turns >= 1 and c == 'Mystic Remora'))
                forces = min(sum(1 for c in cards if c in FORCE), blue // 2)
                both = forces + sum(1 for c in cards if c == PACT and random.random() < PACT_USED)
                trap = cards.count('Mindbreak Trap') if u < THREE_SPELLS[T] else 0
                both += trap; fstop['poly'] += trap; fstop['necro'] += trap
                free['poly'] += both; free['necro'] += both
                spare = blue - 2 * forces                              # blue cards left to pitch, the spell itself included
                if 'Commandeer' in cards and spare >= 3:
                    spare -= 3; free['necro'] += 1; free['poly'] += live[com_rule]; fstop['necro'] += 1; fstop['poly'] += live[com_rule]
                if 'Misdirection' in cards and spare >= 2:
                    spare -= 2; free['poly'] += live[mis_rule]; fstop['poly'] += live[mis_rule]
                if removal and 'Snapback' in cards and spare >= 2 and reanimate_free:   # Rograkh returned to hand for a blue card
                    spare -= 2; free['poly'] += 1; fstop['poly'] += 1
                mis += cards.count('Mental Misstep')
                if turns >= 1:
                    silence = sum(1 for c in cards if c in SILENCE) if u2 < TWO_SPELLS[T] else 0
                    paid['poly'] += sum(1 for c in cards if c in PAID_POLY) + silence; paid['necro'] += sum(1 for c in cards if c in PAID_NECRO) + silence
                    if blue_poly: paid['poly'] += sum(1 for c in cards if c in RED_BLAST)
                    pstop['poly'] += silence; pstop['necro'] += silence
                    if removal:
                        rem = sum(1 for c in cards if c in REMOVAL_1) + (sum(1 for c in cards if c in REMOVAL_2) if turns >= 2 else 0)
                        paid['poly'] += rem; pstop['poly'] += rem
                if removal:
                    rem = sum(1 for c in cards if c in REMOVAL_FREE)
                    free['poly'] += rem; fstop['poly'] += rem
            tab[('poly', T)][(min(free['poly'], 4), min(paid['poly'], 4), min(mis, 3))] += 1
            tab[('necro', T)][(min(free['necro'], 4), min(paid['necro'], 4), min(mis, 3))] += 1
            for f in QF:                                   # the attempt cannot be countered
                q = min(1.0, Q[T] * f); r = rnd[f]
                for w in ('poly', 'necro'):
                    ls = sum(1 for _ in range(pstop[w]) if r.random() < q)                # live one-mana cards that are not counterspells
                    lc = sum(1 for _ in range(paid[w] - pstop[w]) if r.random() < q)      # live one-mana counterspells
                    unc[f][(w, T)][(min(free[w], 4), min(ls + lc, 4), min(mis, 3)) if fstop[w] + ls > 0 else (0, 0, 0)] += 1
    out = lambda t: {w: {str(T): [[f, m, x, n / TRIALS] for (f, m, x), n in sorted(t[(w, T)].items())] for T in (1, 2, 3)} for w in ('poly', 'necro')}
    return out(tab), {f: out(unc[f]) for f in QF}

P = lambda x: '%5.1f%%' % (100.0 * x)
for name, farms, removal in [('3farm', 3, False), ('3farm_removal', 3, True), ('2farm', 2, False), ('2farm_removal', 2, True), ('1farm_removal', 1, True)]:
    p, pu = pods(farms, removal, 20261219)
    d = {'q': {str(k): v for k, v in Q.items()}, 'daze': 0.75, 'answer': 0.5,
         'note': '%d Blue Farm opponents of three%s, %d pods; written by research/10_opponents/scenarios.py' % (farms, ', creature removal counted' if removal else '', TRIALS), 'pods': p, 'pods_unc': pu[1.0]}
    json.dump(d, open(os.path.join(HERE, 'scn_%s.json' % name), 'w'), separators=(',', ':'))
    if removal and farms >= 2:                             # the same pods with opponents holding mana up less and more often
        for tag, f in (('qlow', 0.6), ('qhigh', 1.4)):
            json.dump(dict(d, q={k: round(v * f, 3) for k, v in d['q'].items()}, pods_unc=pu[f]), open(os.path.join(HERE, 'scn_%s_%s.json' % (name, tag)), 'w'), separators=(',', ':'))
    print('%-14s' % name, '  '.join('poly T%d: nothing free %s, nothing at all %s' % (T, P(sum(r[3] for r in p['poly'][str(T)] if r[0] == 0)), P(sum(r[3] for r in p['poly'][str(T)] if r[0] == 0 and r[1] == 0))) for T in (1, 2)),
          ' | uncounterable, nothing live stops it: ' + '  '.join('%s T%d %s' % (w, T, P(sum(r[3] for r in pu[1.0][w][str(T)] if r[0] == 0 and r[1] == 0))) for w in ('poly', 'necro') for T in (1, 2)))
