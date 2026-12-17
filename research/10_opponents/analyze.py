"""How often does a pod of three Blue Farm decks (Tymna / Kraum) hold a free counterspell when we go for the win on
turn 1 or turn 2?   python research/10_opponents/analyze.py [trials]   -> research/10_opponents/report.txt

Lists: the 48 best-placed Tymna / Kraum lists of the last three months on EDHTop16 (research/10_opponents/lists).
Each opponent is one of those lists at random, mulligans by a simple rule (three versions, see KEEP), and draws a card
on each of its turns. We sit in a random seat: opponents before us have had as many turns as we have, the others one
fewer. Nothing is cast by the opponents except that a Mystic Remora they have had a turn to cast is not a pitch card."""
import json, random, sys, collections, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pod import *

TRIALS = int(sys.argv[1]) if len(sys.argv) > 1 else 200000
random.seed(20261217)
out = []
def say(s=''):
    out.append(s); print(s, flush=True)
P = lambda x: '%5.1f%%' % (100.0 * x)

say('Three Blue Farm opponents: free counterspells when we go for it (%d pods per mulligan rule)' % TRIALS)
say('Lists: %d Tymna / Kraum lists, 1st to 3rd place in events of 50+ players, September to December 2026.' % len(decks))
cnt = collections.Counter(c for d in decks for c in set(d))
say('In how many of the lists: ' + ', '.join('%s %d' % (c, cnt[c]) for c in ['Force of Will', 'Force of Negation', PACT, 'Mindbreak Trap', 'Fierce Guardianship', 'Deflecting Swat', 'Misdirection', 'Commandeer',
    'Swan Song', 'Flusterstorm', "An Offer You Can't Refuse", 'Red Elemental Blast', 'Pyroblast', 'Silence', "Orim's Chant", 'Mental Misstep', 'Rhystic Study', 'Necropotence', 'Smothering Tithe', 'Mystic Remora', 'Esper Sentinel']))
say('Average per list: %.1f lands, %.1f blue spells.' % (sum(sum(INFO[c][0] for c in d) for d in decks) / len(decks), sum(sum(INFO[c][2] for c in d) for d in decks) / len(decks)))

results = {}
for label, rule in KEEP.items():
    say('\n=== Mulligan rule - ' + label)
    # one opponent
    kept = collections.Counter(); one = collections.Counter(); eng = 0
    N1 = TRIALS
    for _ in range(N1):
        hand, lib, m = mulligan(random.choice(decks), rule)
        kept[len(hand)] += 1
        eng += has(hand, ENGINE3)
        free, trap, _, _, _ = counters(hand, 0)
        one['free'] += free > 0; one['raw'] += (PACT in hand or has(hand, FORCE)); one['trap'] += (free > 0 or trap > 0)
    say('One opponent, the hand they keep: seven cards %s, six %s, five %s, four %s; holds Rhystic Study, Necropotence or Smothering Tithe %s'
        % (P(kept[7] / N1), P(kept[6] / N1), P(kept[5] / N1), P(kept[4] / N1), P(eng / N1)))
    say('  holds Force of Will, Force of Negation or Pact of Negation: %s;  can cast one for free (a blue card to pitch): %s;  that or Mindbreak Trap: %s'
        % (P(one['raw'] / N1), P(one['free'] / N1), P(one['trap'] / N1)))
    # the pod
    tab = {}
    for T in (1, 2):
        for tier in ('free', 'trap', 'paid'):
            tab[(T, tier)] = collections.Counter()
    seatstat = {(T, s): [0, 0] for T in (1, 2) for s in range(4)}
    for _ in range(TRIALS):
        seat = random.randrange(4)                        # opponents who act before us
        opp = []
        for i in range(3):
            hand, lib, m = mulligan(random.choice(decks), rule)
            opp.append((hand, lib, i < seat))
        u = random.random()
        for T in (1, 2):
            tot = [0, 0, 0]
            for hand, lib, before in opp:
                turns = T if before else T - 1
                free, trap, paid, _, sil = counters(hand + lib[:turns], turns)
                if u >= P_THREE_SPELLS[T]: trap = 0
                if u >= P_TWO_SPELLS[T]: sil = 0
                tot[0] += free; tot[1] += free + trap; tot[2] += free + trap + paid + sil
            for j, tier in enumerate(('free', 'trap', 'paid')): tab[(T, tier)][min(tot[j], 3)] += 1
            seatstat[(T, seat)][0] += 1; seatstat[(T, seat)][1] += tot[0] > 0
    names = {'free': 'Force of Will / Force of Negation / Pact', 'trap': '...or Mindbreak Trap, when it is free against us',
             'paid': '...or Swan Song, Flusterstorm, the Offer, Silence (if mana is held)'}
    say('The pod of three, counterspells they can cast between them when we go for it:')
    say('  %-66s  none     one     two   three+   at least one   unprotected / protected' % '')
    for T in (1, 2):
        for tier in ('free', 'trap', 'paid'):
            c = tab[(T, tier)]; n = sum(c.values())
            p0, p1, p2, p3 = (c[i] / n for i in range(4))
            say('  our turn %d: %-54s %s  %s  %s  %s      %s          %.2f' % (T, names[tier], P(p0), P(p1), P(p2), P(p3), P(1 - p0), p0 / (p0 + p1)))
            results[(label, T, tier)] = (p0, p1, p2, p3)
    say('  by seat (free counterspells only), at least one: ' + ';  '.join('turn %d ' % T + ', '.join('%s %s' % (['first', 'second', 'third', 'fourth'][s], P(seatstat[(T, s)][1] / seatstat[(T, s)][0])) for s in range(4)) for T in (1, 2)))

say('\nMindbreak Trap is free when we cast three spells in the turn: always on our turn 1, in 33% of our turn-2 attempts. Silence and')
say("Orim's Chant count when we cast at least two (always on turn 1, 72% on turn 2). The last row is an upper limit: it assumes the")
say('opponent has a land, the right colour, and chose to leave it untapped.')
say('\n"unprotected / protected": the chance that nobody has a counterspell, divided by the chance that they have at most one. If our')
say('backup answers one counterspell, that is how much an attempt without backup is worth next to one with backup.')
open('research/10_opponents/report.txt', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
json.dump({'%s|%d|%s' % k: v for k, v in results.items()}, open('research/10_opponents/result.json', 'w'), indent=1)
