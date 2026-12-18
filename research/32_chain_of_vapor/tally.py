"""Glue (a throwaway tally, no rules): how often Chain of Vapor is kept / drawn / cast in run.exe traces, and what it nets.
  python research/32_chain_of_vapor/tally.py <trace.txt> [...]
Reads the game log lines the engine writes ("T<n>: cast Chain of Vapor: return ... (k lands sacrificed ...; nets N mana once
recast)") and the attempt header of each game."""
import sys, re

for path in sys.argv[1:]:
    games = seen = cast = cast_att = att = 0
    nets, nets_att, sacs = [], [], []
    held_at_attempt = 0
    cur = None
    def flush(g):
        global seen, cast, cast_att, held_at_attempt
        if g is None: return
        if g['seen']: seen += 1
        if g['casts']:
            cast += 1
            for t, n, s in g['casts']:
                nets.append(n); sacs.append(s)
                if g['turn'] and t == g['turn']: nets_att.append(n)
            if g['turn'] and any(t == g['turn'] for t, _, _ in g['casts']): cast_att += 1
        if g['held']: held_at_attempt += 1
    for line in open(path, encoding='utf-8', errors='replace'):
        m = re.match(r'--- game \d+: (win attempt on turn (\d)|no attempt)', line)
        if m:
            flush(cur); games += 1
            cur = {'turn': int(m.group(2)) if m.group(2) else 0, 'seen': False, 'casts': [], 'held': False}
            if cur['turn']: att += 1
            continue
        if cur is None: continue
        if 'Chain of Vapor' in line and ('keep ' in line or 'drew ' in line or 'fetched ' in line): cur['seen'] = True
        m = re.search(r'T(\d): cast Chain of Vapor.*\((\d+) lands? sacrificed.*nets (-?\d+) mana', line)
        if m: cur['casts'].append((int(m.group(1)), int(m.group(3)), int(m.group(2))))
        if 'state:' in line and re.search(r'hand=[^|]*CHAIN', line): cur['held'] = True
    flush(cur)
    avg = lambda v: sum(v) / len(v) if v else 0.0
    print('%s: %d games, %d attempts; Chain kept/drawn/tutored in %d (%.1f%%); cast in %d games (%.2f%%), on the attempt turn in %d (%.2f%%);'
          ' casts %d, nets %.2f mana on average (attempt turn %.2f), lands sacrificed %.2f; still in hand at the attempt %d (%.1f%%)'
          % (path, games, att, seen, 100 * seen / games, cast, 100 * cast / games, cast_att, 100 * cast_att / games, len(nets), avg(nets), avg(nets_att), avg(sacs),
             held_at_attempt, 100 * held_at_attempt / max(att, 1)))
