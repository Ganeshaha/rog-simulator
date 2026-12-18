"""How the comparison of lists moves with each judgment:   python research/15_review/sens.py <label> [<label> ...]
Pod: three Blue Farm with removal (the main table). Every row changes one assumption from the central values of rate.py."""
import sys
sys.path.insert(0, 'research/15_review')
import rate as R
labels = sys.argv[1:]
data = {l: R.load(l) for l in labels}
ROWS = [('central (necro = necro_model.py as written)', {}),
        ('necro x 0.8 (some interference in the turn cycle)', dict(necro_factor=0.8)),
        ('necro x 0.6 (same survival as a stuck Griselbrand)', dict(necro_factor=0.6)),
        ('necro = 0.75 (old judgment value)', dict(necro=0.75)),
        ('stuck 0.40', dict(stuck=0.40)), ('stuck 0.70', dict(stuck=0.70)),
        ('short 0.25', dict(short=0.25)), ('short 0.45', dict(short=0.45)),
        ('late 0.04', dict(late=0.04)), ('late 0.12', dict(late=0.12)),
        ('after 0.90', dict(after=0.90)),
        ('turn discount 1 / 0.95 / 0.85', dict(disc=(1, 0.95, 0.85))),
        ('turn discount 1 / 0.9 / 0.7', dict(disc=(1, 0.9, 0.7))),
        ('turn discount 1 / 0.9 / 0.7 and necro x 0.8', dict(disc=(1, 0.9, 0.7), necro_factor=0.8)),
        ('low: stuck .4 short .25 late .04 after .9 necro x.6', dict(stuck=0.4, short=0.25, late=0.04, after=0.9, necro_factor=0.6)),
        ('high: stuck .7 short .45 late .12 after .97 necro x1', dict(stuck=0.7, short=0.45, late=0.12, after=0.97))]
pod = '3farm_removal'
print('%-52s' % 'assumption' + ''.join('%9s' % l[:9] for l in labels) + ('   %s-%s' % (labels[0][:6], labels[1][:6]) if len(labels) > 1 else ''))
for name, kw in ROWS:
    v = [100 * R.rate(l, pod, data[l], **kw)['win'] for l in labels]
    print('%-52s' % name + ''.join('%9.2f' % x for x in v) + ('   %+6.2f' % (v[0] - v[1]) if len(v) > 1 else ''))
