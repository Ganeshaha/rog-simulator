"""The table behind the optimiser's --resist option: what three Blue Farm opponents hold between them when we go for
the win on our turn 1, 2 or 3.   python research/10_opponents/resist.py [pods]   -> research/10_opponents/resist*.json

For each pod (three of the 48 tournament lists at random, the "engine" mulligan rule of pod.py, a random seat for us):
  free      counterspells they can cast with no mana: Force of Will and Force of Negation with a blue card to pitch,
            Pact of Negation (PACT_USED of the time: on these turns its owner cannot pay for it and loses the game),
            Mindbreak Trap when we cast three spells in the turn (THREE_SPELLS)
  paid      one-mana stops in the hand of an opponent who has had a turn: Swan Song, An Offer You Can't Refuse, Spell
            Pierce, Silence, Orim's Chant, and against a polymorph also Flusterstorm and Miscast (they cannot counter
            Necropotence). The optimiser takes each of them as live with chance q (the mana was kept open).
  missteps  Mental Missteps: they answer our one-mana counterspells and Vexing Bauble
Opponents who had a turn have also seen EXTRA cards from a draw engine. Not counted: Fierce Guardianship and Deflecting
Swat (their commanders are not out this early), Red Elemental Blast and Pyroblast (two of our six polymorphs are blue).

q, "daze" (the chance that our Daze works) and "answer" (the chance that an opponent who can counters our Defense Grid,
Conqueror's Flail or Vexing Bauble when it is cast) are judgment values; the other files written here move them to
their ends so that a result can be checked against them."""
import json, random, sys, collections, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pod import *

TRIALS = int(sys.argv[1]) if len(sys.argv) > 1 else 200000
random.seed(20261218)
RULE = [r for l, r in KEEP.items() if l.startswith('engine:')][0]
THREE_SPELLS = {1: 1.00, 2: 0.33, 3: 0.33}      # our own games: research/10_opponents/our_logs.txt
PACT_USED = 0.5
EXTRA = {1: 0, 2: 1, 3: 2}                      # cards from Rhystic Study, Mystic Remora, Esper Sentinel and the like
PAID_NECRO = {'Swan Song', "An Offer You Can't Refuse", 'Spell Pierce', 'Silence', "Orim's Chant"}
PAID_POLY = PAID_NECRO | {'Flusterstorm', 'Miscast'}

tab = {(w, T): collections.Counter() for w in ('poly', 'necro') for T in (1, 2, 3)}
for _ in range(TRIALS):
    seat = random.randrange(4)
    opp = [mulligan(random.choice(decks), RULE)[:2] + (i < seat,) for i in range(3)]
    u = random.random()
    for T in (1, 2, 3):
        free = mis = 0; paid = {'poly': 0, 'necro': 0}
        for hand, lib, before in opp:
            turns = T if before else T - 1
            cards = hand + lib[:turns + (EXTRA[T] if turns >= 1 else 0)]
            blue = sum(1 for c in cards if INFO[c][2] and c != PACT and not (turns >= 1 and c == 'Mystic Remora'))
            free += min(sum(1 for c in cards if c in FORCE), blue // 2)
            free += sum(1 for c in cards if c == PACT and random.random() < PACT_USED)
            if u < THREE_SPELLS[T]: free += cards.count('Mindbreak Trap')
            mis += cards.count('Mental Misstep')
            if turns >= 1:
                paid['poly'] += sum(1 for c in cards if c in PAID_POLY); paid['necro'] += sum(1 for c in cards if c in PAID_NECRO)
        for w in ('poly', 'necro'): tab[(w, T)][(min(free, 4), min(paid[w], 4), min(mis, 3))] += 1

pods = {w: {str(T): [[f, m, x, n / TRIALS] for (f, m, x), n in sorted(tab[(w, T)].items())] for T in (1, 2, 3)} for w in ('poly', 'necro')}
note = 'three Blue Farm opponents, %d pods; written by research/10_opponents/resist.py' % TRIALS
BASE = {'q': {'1': 0.3, '2': 0.5, '3': 0.6}, 'daze': 0.75, 'answer': 0.5}
VARIANTS = {
    '': {},
    '_mana_never': {'q': {'1': 0.0, '2': 0.0, '3': 0.0}},      # nobody keeps mana open: free counterspells only
    '_mana_always': {'q': {'1': 1.0, '2': 1.0, '3': 1.0}},     # every one-mana stop is live
    '_answer_never': {'answer': 0.0},                           # Grid, Flail and Bauble always resolve
    '_answer_always': {'answer': 1.0},                          # they are countered whenever an opponent can
}
for name, change in VARIANTS.items():
    d = dict(BASE); d.update(change); d['note'] = note; d['pods'] = pods
    json.dump(d, open(os.path.join(HERE, 'resist%s.json' % name), 'w'), separators=(',', ':'))

P = lambda x: '%5.1f%%' % (100.0 * x)
for w in ('poly', 'necro'):
    for T in (1, 2, 3):
        c = tab[(w, T)]
        none = sum(n for (f, m, x), n in c.items() if f == 0) / TRIALS
        quiet = sum(n for (f, m, x), n in c.items() if f == 0 and m == 0) / TRIALS
        print('%-5s our turn %d: no free counterspell %s; nor a one-mana stop in hand %s; a Mental Misstep in the pod %s'
              % (w, T, P(none), P(quiet), P(sum(n for (f, m, x), n in c.items() if x > 0) / TRIALS)))
