"""Glue: write a variant list. Each swap replaces a card in place (same line), so paired shuffles stay aligned.
  python research/18_overnight/mk.py <base.txt> <out.txt> "Old=>New" ["Old=>New" ...] [--note "text"]
  python research/18_overnight/mk.py --check <list.txt> [...]     check a list against the owner's deck rules
"""
import sys, json, re

FORBIDDEN = {"Holdout Settlement", "Survivors' Encampment", "Crosis's Catacombs", "Undiscovered Paradise", "Tendo Ice Bridge"}
CMDRS = {"Rograkh, Son of Rohgahh", "Silas Renn, Seeker Adept"}

def read(path):
    return open(path, encoding='utf-8').read().split('\n')

def names(lines):
    out, sec = [], None
    for l in lines:
        s = l.strip()
        if s.startswith('~~'): sec = s; continue
        if not s or s.startswith('#'): continue
        m = re.match(r'^(\d+)\s+(.*)$', s)
        n, c = (int(m.group(1)), m.group(2).strip()) if m else (1, s)
        out.append((sec, n, c))
    return out

def check(path):
    db = json.load(open('data/cards.json', encoding='utf-8'))
    cards = names(read(path))
    main = [(n, c) for s, n, c in cards if s != '~~Commanders~~']
    cmd = [c for s, n, c in cards if s == '~~Commanders~~']
    errs = []
    total = sum(n for n, c in main)
    if total != 98: errs.append('main has %d cards' % total)
    if set(cmd) != CMDRS: errs.append('commanders %s' % cmd)
    seen = {}
    for n, c in main:
        seen[c] = seen.get(c, 0) + n
    for c, n in seen.items():
        if n > 1: errs.append('duplicate %s' % c)
        if c not in db: errs.append('unknown card %s' % c); continue
        d = db[c]
        cols = set(d.get('colors') or []) | set(re.findall(r'[WUBRG]', d.get('mana_cost') or ''))
        if cols - {'U', 'B', 'R'}: errs.append('colour %s %s' % (c, cols))
        if 'Creature' in d.get('type_line', '') and c != 'Griselbrand': errs.append('creature %s' % c)
        if c in FORBIDDEN: errs.append('forbidden %s' % c)
    return errs

if __name__ == '__main__':
    a = sys.argv[1:]
    if a[0] == '--check':
        bad = 0
        for p in a[1:]:
            e = check(p)
            print(p, 'OK' if not e else e); bad += bool(e)
        sys.exit(1 if bad else 0)
    base, out, swaps = a[0], a[1], a[2:]
    note = None
    if '--note' in swaps:
        i = swaps.index('--note'); note = swaps[i + 1]; swaps = swaps[:i] + swaps[i + 2:]
    lines = read(base)
    for sw in swaps:
        old, new = sw.split('=>')
        hits = [i for i, l in enumerate(lines) if re.match(r'^\s*1\s+' + re.escape(old.strip()) + r'\s*$', l)]
        if len(hits) != 1: sys.exit('%s: %s found %d times in %s' % (out, old, len(hits), base))
        lines[hits[0]] = '1 ' + new.strip()
    head = ['# %s with: %s' % (base, '; '.join(swaps) if swaps else 'no change')] + (['# ' + note] if note else [])
    open(out, 'w', encoding='utf-8').write('\n'.join(head + lines))
