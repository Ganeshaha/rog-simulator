"""The win rate of the final list against a pod, from the pieces measured elsewhere.
  python research/13_win_rate/winrate.py      (from the repository root)   -> winrate.json, winrate.txt

  won early = sum over turns 1-3 of
                Griselbrand resolves on that turn (stats_<pod>.json: optimize stats --resist research/10_opponents/scn_<pod>.json)
                  x what a resolved Griselbrand is worth (convert.json: wins this turn / stuck for mana / short of pieces)
              + Necropotence resolves on that turn x what a resolved Necropotence is worth
  win rate  = won early + (games whose attempt did not resolve, or that had none) x the chance to win one of those later
              (a resolved attempt that does not win is already valued by the stuck / short / Necropotence values)

Measured: the resolve rates (simulator and the 48 Blue Farm lists) and the three Griselbrand outcomes (convert.py).
Judgment, each with a low and a high value: see JUDGE below. "low" and "high" move every judgment the same way at once
and use the pod tables where opponents have mana open for a one-mana stop more often (qhigh) and less often (qlow), so
the range is wide on purpose: the truth should be inside it."""
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
J = lambda f: json.load(open(os.path.join(HERE, f)))
JUDGE = {                      #  low   central  high
    'after':  (0.90, 0.95, 0.97),   # a win on the spot is not broken up by what the opponents still hold (Mindbreak Trap after three spells, ...)
    'stuck':  (0.40, 0.55, 0.70),   # Griselbrand and the best seven cards, no mana to start: he passes the turn and wins later
    'short':  (0.25, 0.35, 0.45),   # Griselbrand in play, pieces not found
    'necro':  (0.65, 0.75, 0.85),   # a resolved Necropotence wins (mostly on the next turn, with the best seven cards)
    'late':   (0.04, 0.08, 0.12),   # a game whose first attempt was stopped (or that had none by turn 3) is won later (a second polymorph, a slow hand that gets there)
}
conv = J('convert.json')['outcomes']['full']
def griselbrand(turn, i, conv=conv):
    o = conv.get('T%d' % turn) or conv['all']
    return o['wins'] * JUDGE['after'][i] + o['stuck'] * JUDGE['stuck'][i] + o['short'] * JUDGE['short'][i]

def rate(stats, i, conv=conv):
    b = J(stats)['base']; res, nec = b['resolves'], b['resolvesNecro']
    gris = necro = 0.0
    for t in (1, 2, 3):
        r = res[t - 1] - (res[t - 2] if t > 1 else 0); n = nec[t - 1] - (nec[t - 2] if t > 1 else 0)
        gris += (r - n) * griselbrand(t, i, conv); necro += n * JUDGE['necro'][i]
    early = gris + necro
    return {'attempt_by_t3': b['by'][2], 'resolves_by_t3': res[2], 'griselbrand_resolves': res[2] - nec[2], 'necropotence_resolves': nec[2],
            'won_by_griselbrand': gris, 'won_by_necropotence': necro, 'won_early': early, 'won_later': (1 - res[2]) * JUDGE['late'][i], 'win_rate': early + (1 - res[2]) * JUDGE['late'][i]}

if __name__ == '__main__':
    PODS = [('3farm', 'three Blue Farm, counterspells only', None), ('3farm_removal', 'three Blue Farm, removal on Rograkh counted', 1),
            ('2farm', 'two Blue Farm and one deck that never interacts, counterspells only', None), ('2farm_removal', 'two Blue Farm and one deck that never interacts, removal counted', 1),
            ('1farm_removal', 'one Blue Farm and two decks that never interact, removal counted', None)]
    out = {'judgment': {k: dict(zip(('low', 'central', 'high'), v)) for k, v in JUDGE.items()}, 'griselbrand_worth': {'T%d' % t: griselbrand(t, 1) for t in (1, 2, 3)}, 'pods': {}}
    P = lambda x: '%5.1f%%' % (100 * x)
    lines = ['A resolved Griselbrand is worth (central): turn 1 %s, turn 2 %s, turn 3 %s' % tuple(P(griselbrand(t, 1)) for t in (1, 2, 3)), '']
    for key, label, band in PODS:
        c = rate('stats_%s.json' % key, 1)
        row = {'label': label, 'central': c}
        lines += [label, '  attempt by turn 3 %s   resolves %s (Griselbrand %s, Necropotence %s)' % (P(c['attempt_by_t3']), P(c['resolves_by_t3']), P(c['griselbrand_resolves']), P(c['necropotence_resolves'])),
                  '  won early %s (Griselbrand %s, Necropotence %s)   won later %s' % (P(c['won_early']), P(c['won_by_griselbrand']), P(c['won_by_necropotence']), P(c['won_later'])),
                  '  WIN RATE %s' % P(c['win_rate'])]
        if band:
            row['low'] = rate('stats_%s_qhigh.json' % key, 0); row['high'] = rate('stats_%s_qlow.json' % key, 2)
            row['judgment_only'] = [rate('stats_%s.json' % key, 0)['win_rate'], rate('stats_%s.json' % key, 2)['win_rate']]
            row['mana_only'] = [rate('stats_%s_qhigh.json' % key, 1)['win_rate'], rate('stats_%s_qlow.json' % key, 1)['win_rate']]
            lines += ['  range %s to %s   (judgment values alone: %s to %s; how often opponents have mana open alone: %s to %s)' % (P(row['low']['win_rate']), P(row['high']['win_rate']),
                      P(row['judgment_only'][0]), P(row['judgment_only'][1]), P(row['mana_only'][0]), P(row['mana_only'][1]))]
        lines.append(''); out['pods'][key] = row
    json.dump(out, open(os.path.join(HERE, 'winrate.json'), 'w'), indent=1)
    open(os.path.join(HERE, 'winrate.txt'), 'w', encoding='utf-8').write('\n'.join(lines))
    print('\n'.join(lines))
