"""Variants of the final list: what happens without a whole package?
  python research/12_variants/run.py [threads]        (from the repository root; waits for research/11_resolve_search/DONE)

1. groups.txt / groups_result.txt: each package against blanks on 100,000 paired games (optimize packs).
2. For four packages the honest comparison: the package is taken out, a quick climb fills the slots with the best
   other cards (the package's own cards are not candidates), and the result plays the final list on 200,000 games.
     no_necro         without Necropotence, Final Fortune and Borne Upon a Wind. Black mana matters less there, so the
                      black rituals may be cut as well and this climb gets more games to rebalance the colours
     no_reanimation   without the reanimation cards
     no_risky_tutors  without Demonic Consultation, Tainted Pact and Gamble
     all_in           without any protection
   -> <name>.txt (the list), <name>_vs_final.txt, report.txt
Score: turn 1 counts 1.5, turn 2 1, turn 3 0.1, each attempt for its chance to resolve against three Blue Farm decks."""
import os, re, sys, time, subprocess, json
T = sys.argv[1] if len(sys.argv) > 1 else '20'
S = 'research/11_resolve_search'
D = 'research/12_variants'
O = os.path.abspath(f'{S}/optimize.exe')
W = ['--weights', '1.5,1,0.1', '--keepProt', '1000', '--resist', 'research/10_opponents/resist.json', '--threads', T]
while not os.path.exists(f'{S}/DONE'): time.sleep(30)
FINAL = f'{S}/final/list.txt'
txt = open(FINAL, encoding='utf-8').read().replace('\r', '')
cards = [m.group(1) for m in (re.match(r'^1 (.+?)\s*$', l) for l in txt.split('\n')) if m][2:]
have = lambda names: [n for n in names if n in cards]
def run(args, log):
    with open(log, 'w', encoding='utf-8') as f: subprocess.run([O] + args, stdout=f, stderr=subprocess.STDOUT)

NECRO = have(['Necropotence', 'Final Fortune', 'Borne Upon a Wind'])
REANIM = have(['Entomb', 'Reanimate', 'Animate Dead', 'Necromancy', 'Exhume', 'Unmarked Grave', 'Buried Alive', 'Shallow Grave', 'Corpse Dance', 'Dance of the Dead', 'Life // Death'])
RISKY = have(['Demonic Consultation', 'Tainted Pact', 'Gamble'])
PROT = have(['Pact of Negation', 'Fierce Guardianship', 'Force of Will', 'Force of Negation', 'Misdirection', 'Commandeer', 'Daze', 'Mental Misstep', 'Deflecting Swat', 'Red Elemental Blast', 'Pyroblast',
             'Redirect Lightning', 'Ricochet Trap', 'Flusterstorm', 'Swan Song', "An Offer You Can't Refuse", 'Dispel', 'Spell Pierce', 'Miscast', 'Mystical Dispute', 'Defense Grid', 'Vexing Bauble', "Conqueror's Flail"])
GROUPS = [('Necropotence line', NECRO), ('Necropotence alone', have(['Necropotence'])), ('Final Fortune + Borne Upon a Wind', have(['Final Fortune', 'Borne Upon a Wind'])),
          ('Reanimation', REANIM)] + [(f'{c} alone', [c]) for c in REANIM if len(REANIM) > 1] + [
          ('Breach win pile', have(['Underworld Breach', 'Brain Freeze', "Lion's Eye Diamond", 'Mnemonic Betrayal', "Praetor's Grasp"])),
          ('Lukka + Chaos Mutation', have(['Lukka, Coppercoat Outcast', 'Chaos Mutation'])),
          ('Risky tutors - ' + ' and '.join(RISKY), RISKY),          # no colon in a name: the packs file splits on it
          ('All protection (%d cards)' % len(PROT), PROT),
          ('Counterspells that cost no mana', have(['Pact of Negation', 'Fierce Guardianship', 'Force of Will', 'Misdirection', 'Commandeer', 'Daze', 'Mental Misstep', 'Deflecting Swat'])),
          ('Defense Grid, Vexing Bauble, Flail', have(['Defense Grid', 'Vexing Bauble', "Conqueror's Flail"])),
          ('Serum Powder', have(['Serum Powder'])),
          ('Two-mana lands that enter tapped', have(['Sandstone Needle', 'Peat Bog', 'Dwarven Ruins', 'Ebon Stronghold', 'Saprazzan Skerry', 'Svyelunite Temple'])),
          ('Wishclaw Talisman + Diabolic Intent', have(['Wishclaw Talisman', 'Diabolic Intent']))]
open(f'{D}/groups.txt', 'w', encoding='utf-8', newline='\n').write('# Packages of the final list (research/11_resolve_search/final/list.txt), each against blanks.\n'
    + ''.join(f'cut {name}: {"; ".join(g)}\n' for name, g in GROUPS if g))
if not os.path.exists(f'{D}/groups.json'):
    run(['packs', '--deck', FINAL, '--packs', f'{D}/groups.txt', *W, '--seed', '661201', '--games', '100000', '--json', f'{D}/groups.json'], f'{D}/groups_result.txt')

pool = [l.strip() for l in open(f'{S}/cands.txt', encoding='utf-8') if l.strip() and not l.startswith('#')]
FILL = ['Morphic Pool', 'Swan Song', 'Jeweled Amulet', 'Darkslick Shores', 'Flusterstorm', 'Dwarven Ruins', 'Watery Grave', 'Dispel', 'Arcane Signet', 'Sulfurous Springs', 'Luxury Suite', 'Glimmervoid',
        'Strike It Rich', 'Underground River', 'Training Center', 'Shivan Reef', 'Crystal Vein', 'Fellwar Stone', 'Blackcleave Cliffs', 'Badlands', 'Mox Opal', 'Talisman of Dominance', 'Hidden Strings',
        'Talisman of Indulgence', 'Talisman of Creativity', 'Sandstone Needle', 'Peat Bog', 'Ebon Stronghold', 'Thran Quarry', 'Demonic Consultation', 'Tainted Pact', 'Curse of Opulence']
out = []
for name, group in [('no_necro', NECRO), ('no_reanimation', REANIM), ('no_risky_tutors', RISKY), ('all_in', PROT)]:
    if not group: continue
    banned = set(group)
    if name == 'all_in': banned |= {'Pact of Negation', 'Fierce Guardianship', 'Force of Will', 'Force of Negation', 'Misdirection', 'Commandeer', 'Daze', 'Mental Misstep', 'Deflecting Swat', 'Red Elemental Blast',
                                    'Pyroblast', 'Redirect Lightning', 'Ricochet Trap', 'Flusterstorm', 'Swan Song', "An Offer You Can't Refuse", 'Dispel', 'Spell Pierce', 'Miscast', 'Mystical Dispute', 'Defense Grid',
                                    'Vexing Bauble', "Conqueror's Flail", 'Mindbreak Trap', 'Disrupting Shoal'}
    if name == 'no_risky_tutors': banned |= {'Demonic Consultation', 'Tainted Pact', 'Gamble'}
    if name == 'no_reanimation': banned |= {'Entomb', 'Reanimate', 'Animate Dead', 'Necromancy', 'Exhume', 'Unmarked Grave', 'Buried Alive', 'Shallow Grave', 'Corpse Dance', 'Dance of the Dead', 'Life // Death'}
    # the climb starts with stand-ins in the empty slots (a list file cannot hold a blank) and swaps them for better cards
    fill = [c for c in FILL if c not in cards and c not in banned and c in pool][:len(group)]
    assert len(fill) == len(group), (name, fill)
    t = txt
    for c, f in zip(group, fill): t = t.replace(f'\n1 {c}\n', f'\n1 {f}\n', 1)
    open(f'{D}/{name}_start.txt', 'w', encoding='utf-8', newline='\n').write(t)
    open(f'{D}/{name}_cands.txt', 'w', encoding='utf-8', newline='\n').write('\n'.join(c for c in pool if c not in banned) + '\n')
    # without Necropotence (BBB) black mana matters less: there the black rituals may be cut too, and the climb is
    # given more games so that it can rebalance the colours of the lands and rituals
    keep, sizes = 'tools/poly_core.txt', ['--games', '8000', '--verify', '40000']
    if name == 'no_necro':
        keep, sizes = f'{D}/no_necro_keep.txt', ['--games', '20000', '--verify', '100000']
        core = [l.strip() for l in open('tools/poly_core.txt', encoding='utf-8') if l.strip() and not l.startswith('#')]
        open(keep, 'w', encoding='utf-8', newline='\n').write('\n'.join(c for c in core if c not in ('Dark Ritual', 'Cabal Ritual', 'Culling the Weak', 'Final Fortune', 'Borne Upon a Wind')) + '\n')
    if not os.path.exists(f'{D}/{name}.json'):
        run(['climb', '--deck', f'{D}/{name}_start.txt', *W, '--seed', '5101', *sizes, '--z', '2', '--rounds', '30', '--cands', f'{D}/{name}_cands.txt',
             '--keep', keep, '--out', f'{D}/{name}.txt', '--title', f'Poly Rog - variant {name}', '--json', f'{D}/{name}.json'], f'{D}/{name}_climb.txt')
    if not os.path.exists(f'{D}/{name}_vs_final.json'):
        run(['cmp', '--deck', FINAL, '--with', f'{D}/{name}.txt', *W, '--seed', '995001', '--games', '200000', '--json', f'{D}/{name}_vs_final.json'], f'{D}/{name}_vs_final.txt')
    now = [m.group(1) for m in (re.match(r'^1 (.+?)\s*$', l) for l in open(f'{D}/{name}.txt', encoding='utf-8').read().replace('\r', '').split('\n')) if m][2:]
    a, b = sorted(cards), sorted(now)
    gone = [c for c in set(a) if a.count(c) > b.count(c)]; came = [c for c in set(b) if b.count(c) > a.count(c)]
    out += [f'=== {name}', 'out: ' + ', '.join(sorted(gone)), 'in:  ' + ', '.join(sorted(came)), open(f'{D}/{name}_vs_final.txt', encoding='utf-8').read().rstrip(), '']
open(f'{D}/report.txt', 'w', encoding='utf-8', newline='\n').write('Variants against the final list (first = final list, second = variant), 200,000 paired games each.\n\n' + '\n'.join(out)
    + '\n=== Packages against blanks, 100,000 games each\n' + open(f'{D}/groups_result.txt', encoding='utf-8').read())
open(f'{D}/DONE', 'w').write('done\n')
