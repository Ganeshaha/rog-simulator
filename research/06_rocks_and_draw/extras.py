"""Two side questions about the best list, each on 200,000 paired games:
  A. Why are Curse of Opulence, Guild Artisan and the Talismans not in it? Each one in the weakest slot of the list, and the
     same in a copy of the list whose four burst lands (enter tapped, two mana) are ordinary two-colour lands.
  B. Mystic Remora and Rhystic Study in the place of the weakest lands: as blanks (their cost in speed), and under the
     what-if settings that say how many cards they draw per turn cycle.
Usage: extras.py <list> <threads>      -> research/06_rocks_and_draw/report.txt"""
import json, sys, os, re, subprocess, ctypes
try: ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)
except Exception: pass
F, T = sys.argv[1], sys.argv[2]
O = os.path.abspath('research/02_best_list_search/optimize_draw.exe')
D = 'research/02_best_list_search/extras'
os.makedirs(D, exist_ok=True)
W = ['--weights', '1.25,1,0.25', '--threads', T, '--noBackup', '0.5', '--games', '200000']
out = []
def say(s=''):
    out.append(s); print(s, flush=True)
    open(f'{D}/report.txt', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
txt = open(F, encoding='utf-8').read().replace('\r', '').rstrip('\n') + '\n'
cards = [m.group(1) for m in (re.match(r'^1 (.+?)\s*$', l) for l in txt.split('\n')) if m][2:]
def first(names, n=1):
    r = [c for c in names if c in cards][:n]
    assert len(r) == n, names
    return r
def packs(name, deck, lines, extra=()):
    pf, rf = f'{D}/{name}.packs.txt', f'{D}/{name}.txt'
    open(pf, 'w', encoding='utf-8', newline='\n').write('\n'.join(lines) + '\n')
    if not os.path.exists(f'{D}/{name}.json'):
        with open(rf, 'w', encoding='utf-8') as f: subprocess.run([O, 'packs', '--deck', deck, '--packs', pf, *W, *extra, '--json', f'{D}/{name}.json'], stdout=f, stderr=subprocess.STDOUT)
    t = open(rf, encoding='utf-8').read().split('\n')
    say('\n'.join(l for l in t[:2] + t[5:] if l.strip() and not l.startswith('(')))

# ---- A
slot = first(['Strike It Rich', 'Glimmervoid', 'Luxury Suite', 'Blackcleave Cliffs', 'Badlands'])[0]
ROCKS = ['Curse of Opulence', 'Guild Artisan', 'Talisman of Indulgence', 'Talisman of Dominance', 'Talisman of Creativity', 'Arcane Signet', 'Fellwar Stone', 'Jeweled Amulet']
rocks = [r for r in ROCKS if r not in cards]
burst = [c for c in ['Sandstone Needle', 'Dwarven Ruins', 'Ebon Stronghold', 'Peat Bog'] if c in cards]
plain = [c for c in ['Morphic Pool', 'Darkslick Shores', 'Steam Vents', 'Shivan Reef', 'Spirebluff Canal', 'Training Center'] if c not in cards][:len(burst)]
lines = [f'add {r} (for {slot}): {slot} => {r}' for r in rocks]
four = [r for r in ['Curse of Opulence', 'Guild Artisan', 'Talisman of Indulgence', 'Arcane Signet', 'Fellwar Stone'] if r in rocks][:len(burst)]
say(f'A. Mana that costs a card and pays back later, in the slot of {slot}.\n\nThe list as it is (burst lands: {", ".join(burst)}):')
packs('rocks_list', F, lines + [f'cut Burst lands, against {" + ".join(four)}: {"; ".join(burst)} => {"; ".join(four)}',
                               f'cut Burst lands, against {" + ".join(plain)}: {"; ".join(burst)} => {"; ".join(plain)}'])
nb = f'{D}/no_burst.txt'
t = txt
for a, b in zip(burst, plain): t = t.replace(f'\n1 {a}\n', f'\n1 {b}\n')
open(nb, 'w', encoding='utf-8', newline='\n').write(t)
say(f'\nThe same list with {", ".join(plain)} in place of the burst lands:')
packs('rocks_no_burst', nb, lines)

# ---- B
l1, l2 = first(['Glimmervoid', 'Luxury Suite', 'Blackcleave Cliffs', 'Badlands', 'Dwarven Ruins', 'Underground River'], 2)
lines = [f'add Mystic Remora (for {l1}): {l1} => Mystic Remora', f'add Rhystic Study (for {l1}): {l1} => Rhystic Study',
         f'add Mystic Remora + Rhystic Study (for {l1} + {l2}): {l1}; {l2} => Mystic Remora; Rhystic Study']
say('\n\nB. Mystic Remora and Rhystic Study in place of the weakest lands.\n\nAs the sim normally sees them (blue cards that do nothing but be pitched): what the slots cost.')
packs('draw_off', F, lines)
for r, s in [(2, 1), (3, 2), (4, 3)]:
    say(f'\nWhat if Remora draws {r} cards before our next turn (then is let go) and Rhystic Study {s} per turn cycle; each is only cast with mana that would go unused:')
    packs(f'draw_{r}_{s}', F, lines, ['--remoraDraws', str(r), '--rhysticDraws', str(s)])
say('\ndone')
open(f'{D}/DONE', 'w').write('done\n')
