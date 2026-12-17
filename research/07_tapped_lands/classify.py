# Reads the example games printed by "optimize cmp ... --show N" (burst lands against ordinary untapped lands)
# and sorts them by what the tapped land did.   python research/07_tapped_lands/classify.py <file> hurt|helped
import re, sys, collections

BURST = ['Sandstone Needle', 'Peat Bog', 'Dwarven Ruins', 'Ebon Stronghold']
PLAIN = ['Training Center', 'Morphic Pool', 'Shivan Reef', 'Darkslick Shores']
ROCKS = ['Mana Vault', 'Sol Ring', 'Grim Monolith', 'Springleaf Drum', 'Wishclaw Talisman', 'Defense Grid']

def games(path):
    txt = open(path, encoding='utf-8', errors='replace').read()
    for blk in txt.split('\n=== game ')[1:]:
        head, rest = blk.split('\n', 1)
        m = re.match(r'(\d+): (.+?) first list, (.+?) second list', head)
        a, b = rest.split('--- second list\n')
        a = a.split('--- first list\n')[1]
        yield int(m.group(1)), m.group(2), m.group(3), [l.strip() for l in a.strip().split('\n')], [l.strip() for l in b.strip().split('\n')]

def turn_lines(log, t):
    return [l for l in log if l.startswith('T%d:' % t) or l.startswith('T%d ' % t)]

def casts(log, t):
    out = []
    for l in log:
        if l.startswith('T%d:' % t):
            m = re.match(r'T\d: (?:cast|CAST NECRO:|WIN:) ?(.+)', l)
            if m: out.append(m.group(1).split(' [')[0].split(' ->')[0])
    return out

def land_turn(log, names):
    for l in log:
        m = re.match(r'T(\d): land (.+)', l)
        if m and any(n in m.group(2) for n in names): return int(m.group(1)), next(n for n in names if n in m.group(2))
    return 0, ''

def main():
    path, mode = sys.argv[1], sys.argv[2]
    c = collections.Counter(); rocks = collections.Counter(); byland = collections.Counter(); moves = collections.Counter()
    n = 0
    shown = collections.Counter()
    for g, ta, tb, a, b in games(path):
        n += 1
        moves['%s -> %s' % (ta, tb)] += 1
        hand = lambda l: [x.strip() for x in l.split(':', 1)[1].split(' [')[0].replace('Lukka, Coppercoat', 'Lukka Coppercoat').split(',')]
        ha, hb = collections.Counter(hand(a[0])), collections.Counter(hand(b[0]))
        da, db = list((ha - hb).elements()), list((hb - ha).elements())
        same_keep = a[0].split(':')[0] == b[0].split(':')[0] and len(da) == len(db) and all(x in BURST for x in da) and all(any(q in x for q in PLAIN) for x in db)
        t_burst, which = land_turn(a, BURST)
        in_keep = any(x in a[0] for x in BURST)
        ma, mb = int(re.search(r'after (\d+) mull', a[0]).group(1)), int(re.search(r'after (\d+) mull', b[0]).group(1))
        if not same_keep:
            cat = 'different hand kept (mulligan choice)'
            c['  ... burst list mulliganed more' if ma > mb else '  ... ordinary list mulliganed more' if mb > ma else '  ... same number of mulligans, other cards kept'] += 1
            # the first hand that differs: did the burst land sit in a hand one list kept and the other threw back?
            if ma > mb and any(q in b[0] for q in PLAIN): c['      (the hand the ordinary list kept holds the land in question)'] += 1
            if mb > ma and any(q in a[0] for q in BURST): c['      (the hand the burst list kept holds a burst land)'] += 1
        elif t_burst == 0: cat = 'burst land not played' if in_keep or any(x in ' '.join(a) for x in BURST) else 'burst land never seen (other difference)'
        else:
            cat = 'burst land was the turn-%d land drop' % t_burst
            byland[which] += 1
            if mode == 'helped':
                tw = {'turn 1': 1, 'turn 2': 2, 'turn 3': 3}.get(ta, 0)
                used = any(l.startswith('T%d: use %s' % (tw, which)) for l in a)
                c['  ... and its two mana are spent on the turn of the attempt' if used else '  ... its mana is spent earlier (or not at all)'] += 1
            if mode == 'hurt':
                # what the ordinary land paid for on that turn that the tapped land could not
                ca, cb = casts(a, t_burst), casts(b, t_burst)
                extra = [x for x in cb if x not in ca]
                won = any(l.startswith('T%d: WIN' % t_burst) or l.startswith('T%d: CAST NECRO' % t_burst) for l in b)
                r = [x for x in extra if any(k in x for k in ROCKS)]
                if won: c['  ... and the ordinary land wins that same turn'] += 1
                elif r: c['  ... and the ordinary land casts a mana rock that turn (%s)' % 'any'] += 1
                elif extra: c['  ... and the ordinary land casts something else that turn'] += 1
                else: c['  ... same plays that turn, the mana is missed later'] += 1
                for x in r: rocks[x] += 1
        c[cat] += 1
        if shown[cat] < 2:
            shown[cat] += 1
            print('--- example (%s): game %d, %s with burst lands, %s with ordinary lands' % (cat, g, ta, tb))
            print('    burst:    ' + ' | '.join(a)); print('    ordinary: ' + ' | '.join(b)); print()
    print('%d games read (%s)' % (n, mode))
    for k, v in sorted(moves.items(), key=lambda x: -x[1]): print('  %-34s %5d  %5.1f%%' % (k, v, 100.0 * v / n))
    print()
    for k, v in sorted(c.items(), key=lambda x: (x[0].startswith('  '), x[0].startswith('      '), -x[1])): print('  %-72s %5d  %5.1f%%' % (k, v, 100.0 * v / n))
    if rocks: print('\n  rocks the ordinary land cast on that turn: ' + ', '.join('%s %d' % kv for kv in rocks.most_common()))
    print('  by land: ' + ', '.join('%s %d' % kv for kv in byland.most_common()))

main()
