"""The same win-rate sum for other lists: each gets its own trace, its own Griselbrand outcomes and its own resolve rates.
  python research/13_win_rate/lists.py [threads]      (from the repository root)   -> lists.txt, lists.json
Pod: three Blue Farm decks, removal counted (research/10_opponents/scn_3farm_removal.json), and two Blue Farm decks with
a deck that never interacts. Central judgment values of winrate.py."""
import json, os, subprocess, sys
import winrate as W
HERE = os.path.dirname(os.path.abspath(__file__)); T = sys.argv[1] if len(sys.argv) > 1 else '4'
LISTS = [('final', 'research/11_resolve_search/final/list.txt'), ('previous_best', 'research/11_resolve_search/start_previous_best.txt'), ('fast', 'research/11_resolve_search/start_fast.txt'),
         ('no_necro', 'research/12_variants/no_necro.txt'), ('no_reanimation', 'research/12_variants/no_reanimation.txt'), ('no_risky_tutors', 'research/12_variants/no_risky_tutors.txt'), ('all_in', 'research/12_variants/all_in.txt')]
os.makedirs(os.path.join(HERE, 'lists'), exist_ok=True)
out, lines = {}, ['%-16s %9s %9s %9s %9s   %s' % ('list', 'attempt', 'resolves', 'Gris.worth', 'WIN 3 BF', 'WIN 2 BF + passive')]
for name, deck in LISTS:
    if not os.path.exists(deck): continue
    pos, conv = os.path.join(HERE, 'lists', name + '_positions.txt'), os.path.join(HERE, 'lists', name + '_convert.json')
    if not os.path.exists(conv):
        with open(pos, 'w', encoding='utf-8') as f: subprocess.run([os.path.abspath('target/release/run.exe'), '--deck', deck, '--keepProt', '1000', '--kinds', '1', '--trace', '6000', '--seed', '20261217'], stdout=f)
        subprocess.run([sys.executable, os.path.join(HERE, 'convert.py'), '10', pos, conv], stdout=subprocess.DEVNULL)
    c = json.load(open(conv))['outcomes']['full']; row = {'griselbrand': c['all']}
    for pod in ('3farm_removal', '2farm_removal'):
        st = os.path.join(HERE, 'lists', '%s_%s.json' % (name, pod))
        if not os.path.exists(st):
            subprocess.run([os.path.abspath('target/release/optimize.exe'), 'stats', '--deck', deck, '--weights', '1.5,1,0.1', '--keepProt', '1000', '--resist', 'research/10_opponents/scn_%s.json' % pod,
                            '--threads', T, '--games', '100000', '--seed', '880011', '--json', st], stdout=subprocess.DEVNULL)
        row[pod] = W.rate(st, 1, c)
    out[name] = row; a = row['3farm_removal']
    lines.append('%-16s %8.1f%% %8.1f%% %8.1f%% %8.1f%%   %8.1f%%' % (name, 100 * a['attempt_by_t3'], 100 * a['resolves_by_t3'], 100 * W.griselbrand(2, 1, c), 100 * a['win_rate'], 100 * row['2farm_removal']['win_rate']))
json.dump(out, open(os.path.join(HERE, 'lists.json'), 'w'), indent=1)
open(os.path.join(HERE, 'lists.txt'), 'w', encoding='utf-8').write('\n'.join(lines) + '\n')
print('\n'.join(lines))
