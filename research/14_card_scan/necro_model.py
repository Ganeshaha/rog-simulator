"""What is a resolved Necropotence worth?   python research/14_card_scan/necro_model.py <trace> [samples]
The line, as played: the turn it resolves pay 8 life, keep the best seven (free counterspells, instant mana, the
enablers). Next turn keep all mana open, pay down to 1 life at the end step, and win there with Borne Upon a Wind
(2 mana, then everything has flash) or in the extra turn of Final Fortune (2 mana; the permanents untap again).
The enabler must be drawn, or found on the big turn by a tutor held from the first eight cards. The win itself is
checked by the rules of convert_test.py (Breach and Brain Freeze, or Praetor's Grasp; colours not checked).
Generous: the seven cards kept for Final Fortune's turn are assumed to be enough; nobody stops Necropotence's owner
in the turn cycle between; the two mana for the enabler may come from any ritual or free artifact in hand (a land, the
rocks and the instant mana are what is kept when discarding). Not counted: a win on the turn Necropotence resolves."""
import sys, re, random, collections
src = open('research/14_card_scan/convert_test.py', encoding='utf-8').read().split('\npos = [p for p in map(position, games) if p]')[0]
trace, N = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 5
sys.argv = ['x', '1', trace, 'none']
import os; os.environ.update({'EXTRA': '', 'OPAL': '1'})
exec(src)
random.seed(7)
ORDER = os.environ.get('KEEP', 'enabler,mana,counter,piece,tutor,land').split(',')      # what is kept first when discarding to seven (one land always first)
FREE_CTR = {'Force of Will', 'Pact of Negation', 'Fierce Guardianship', 'Deflecting Swat', 'Misdirection'}
ENABLE = ('Borne Upon a Wind', 'Final Fortune')
PERM = {'Sol Ring': 2, 'Chrome Mox': 1, 'Mox Diamond': 1, 'Mox Amber': 1, 'Mox Opal': 1, 'Ancient Tomb': 2, 'City of Traitors': 2}
tot = collections.Counter(); n = 0
for g in games:
    st = next((l.strip() for l in g['lines'] if l.strip().startswith('state:')), None)
    if not st or not any('CAST NECRO' in l for l in g['lines']): continue
    m = re.match(r'state: land=(\d+) mana=(\d+) hand=(.*) \| bf=(.*) \| lib=(.*)', st)
    sp = lambda s: [x for x in s.split(',') if x]
    hand0, bf0, lib0 = sp(m.group(3)), [x.rstrip('*') for x in sp(m.group(4))], sp(m.group(5))
    if 'NECRO' in hand0: hand0.remove('NECRO')
    text = '\n'.join(g['lines'])
    loss = sum(1 for t_, nm in re.findall(r'  T(\d): land (.*)', text) if any(f in nm for f in FETCH_NAMES)) + 2 * text.count('tutor with Vampiric') + text.count('tutor with Imperial Seal') + 3
    for _ in range(N):
        left = {k: list(v) for k, v in KIND.items()}
        for v in left.values(): random.shuffle(v)
        take = lambda ks: [left[k].pop() for k in ks if left.get(k)]
        lib = take(lib0); hand = take(hand0); out = take(bf0); random.shuffle(lib)
        rog = 'ROG' in bf0
        perm = sum(PERM.get(c, 1 if c in LAND_NAMES else 0) for c in out) + (('Springleaf Drum' in out or 'Paradise Mantle' in out) and rog)
        early = set(hand) | set(lib[:8])
        cat = lambda c: ('enabler' if c in ENABLE else 'piece' if c in ('Underworld Breach', 'Brain Freeze') else 'tutor' if c in HAND_TUTOR or c in TOP_TUTOR else
                         'mana' if c in NET or c in ('Lotus Petal', 'Chrome Mox', 'Mox Diamond', 'Mox Amber', 'Mox Opal', "Lion's Eye Diamond", 'Rain of Filth', 'Burnt Offering') else
                         'counter' if c in FREE_CTR else 'land' if c in LAND_NAMES else 'other')
        order = ORDER + ['other']; firstland = next((c for c in early if c in LAND_NAMES), None)
        early = set(sorted(early, key=lambda c: (-1 if c == firstland and 'land' in ORDER else order.index(cat(c)) if cat(c) in order else 9, c))[:7])   # discard to seven
        big = max(0, 40 - loss - 8 - 1)
        pool = early | set(lib[8:8 + big]); rest = set(lib[8 + big:])
        if any(c in LAND_NAMES for c in early): perm += 1                         # the land drop of the big turn
        extra = 0; en = [e for e in ENABLE if e in pool]
        if not en:                                                             # a tutor held from the first eight finds it on the big turn
            t = min([c for c in (HAND_TUTOR.keys() | TOP_TUTOR.keys()) if c in early and c not in ('Demonic Consultation', 'Tainted Pact')], key=lambda c: {**HAND_TUTOR, **TOP_TUTOR}[c], default=None)
            if t: en = ['Borne Upon a Wind' if 'Borne Upon a Wind' in rest else 'Final Fortune']; extra = {**HAND_TUTOR, **TOP_TUTOR}[t]; pool = pool - {t}
        n += 1; w = 0.0
        if not en: tot['no Borne Upon a Wind or Final Fortune'] += 1; continue
        if mana(pool, False, len(out), False, perm)[0] - extra < 2: tot['enabler found, not two mana for it'] += 1; continue
        if 'Borne Upon a Wind' in en: w = max(w, wins(pool - {'Borne Upon a Wind'}, pool, rest, False, len(out), 0, True, perm - extra - 2)[0])
        if 'Final Fortune' in en and w < 1: w = max(w, wins(pool - {'Final Fortune'}, pool, rest, True, len(out), 0, True, perm)[0])
        tot['wins'] += w; tot['enabler cast, no win (mana or pieces)'] += 1 - w
        if pool & FREE_CTR: tot['wins holding a free counterspell'] += w
print('%d Necropotence games x %d samples' % (n // N, N))
for k, v in tot.most_common(): print('  %-42s %5.1f%%' % (k, 100 * v / n))
