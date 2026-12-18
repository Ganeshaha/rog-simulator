"""Compares outcome shares of the Python run (conv.py) and the Rust run on the same trace.  python after/verify/compare.py py.json rust.json
The standard error is the Rust cluster standard error (per-position means); the Python figure is taken to have the same one."""
import json, sys, math
py, rs = (json.load(open(f)) for f in sys.argv[1:3])
rows = []
for key in ('all', 'T1', 'T2', 'T3'):
    a, b = py['gris'][key], rs['gris'][key]; se = rs['se'][key]
    for what in ('wins', 'stuck'):
        pv, rv = a[what] / a['n'], b[what] / b['n']; s = math.sqrt(2) * se[what]
        rows.append(('gris %s %s' % (key, what), pv, rv, s))
n = py['necro']; m = rs['necro']
rows.append(('necro wins', n['wins'] / n['n'], m['wins'] / m['n'], math.sqrt(2) * rs['necro_win_se']))
for k in ('no Borne Upon a Wind or Final Fortune', 'enabler found, not two mana for it'):
    rows.append(('necro ' + k, n.get(k, 0) / n['n'], m.get(k, 0) / m['n'], float('nan')))
print('%-52s %9s %9s %9s %7s' % ('outcome share', 'python', 'rust', 'se(diff)', 'z'))
for name, pv, rv, s in rows:
    print('%-52s %9.5f %9.5f %9.5f %7.2f' % (name, pv, rv, s, (pv - rv) / s if s == s and s > 0 else float('nan')))
