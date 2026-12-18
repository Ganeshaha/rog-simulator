import json,collections,sys
sys.stdout.reconfigure(encoding='utf8')
D=json.load(open('raw/all_lists.json',encoding='utf8')); T=json.load(open('raw/scry_types.json',encoding='utf8'))
ours=set()
for l in open('../15_review/recommended.txt',encoding='utf8'):
    if l.startswith('#') or l.startswith('~~') or not l.strip(): continue
    ours.add(l.strip().split(' ',1)[1])
G=['rs','rv','rt','ri','ry']
C={g:collections.Counter(c for s in D[g] for c in s) for g in D}
R={ # reason, status note
'Infernal Plunge':'Sacrifice Rograkh (or any creature) for RRR (net +2 after its cost) ; Rograkh is the guaranteed creature. 47/48 in Rog+Tevesh poly decks, 41/48 Rog+Silas. Research/16 code mentions the Culling/Plunge exclusivity, so the engine may already model it; check.',
'Yawgmoth\'s Will':'Replays rituals/LED/Petal from graveyard; 38/48 Silas, 42/48 Tevesh. Research/14 says it belongs to the turn after the attempt (not modelled) so only a post-attempt win-rate effect.',
'Ad Nauseam':'Burst draw once mana is up; 47/48 Silas lists. Breach deck already has Necropotence; competes with it for the draw-engine slot.',
'Wheel of Fortune':'Restocks after LED/Breach emptied the hand; 38/48 Silas, 42/48 Tymna. Not modelled in the plan (post-attempt).',
'Timetwister':'Same role as Wheel (24/48 Silas).',
'Windfall':'Wheel effect (28/48 Silas).',
'Force of Negation':'Free counter vs noncreature; Silas 22/48, Ishai 48/48, and 46/48 Blue Farm lists. Only protects on opponent turns: it is another free protection spell that competes with Swan Song/Misstep. Owner-tested? Not found in research/ notes.',
'Mindbreak Trap':'Free counter vs 3rd spell in a turn; 42/48 Silas. Hits only on the opponent\'s turn once they cast 3 spells, so rarely live as protection.',
'Chain of Vapor':'1-mana instant bounce of any nonland permanent (can copy by sacrificing lands). 48/48 Silas, 47/48 Ishai: the field uses it as the cheap answer to a Staff, Breach or Rograkh. For us it is only a defensive card; low value, but it is the reason Blue Farm has an artifact answer in every list.',
'Snapback':'Free bounce spell (exile a blue card). 25/48 Silas. Could re-buy Rograkh for a second polymorph; engine already has an interaction in scenarios.py.',
'Silence':'Stops all spells for a turn; 48/48 Rog+Tymna W lists but needs white -> not castable. Listed only as a signal.',
'Arcane Signet':'Mana rock; 48/48 Silas and Ishai. Research/06 and 18 say it is below the cut.',
'Vexing Bauble':'Free colourless artifact that counters one spell per turn; 44/48 Silas. We removed it for Gamble (research/15).',
'Flare of Duplication':'Tested: negative -0.25 to -1.0 in research/16. 219/228 use it because the field lists it as free protection.',
'Grinding Station':'Mana-neutral artifact engine; 40/48 Silas, 42/48 Tymna. Needs creature sacrifice and artifacts to loop; the field uses it as a tutor-less win. Not for a no-creature deck.',
'Necrodominance':'Draw engine at cost life; 33/48 Silas. Research/01-02 excluded it by owner rule.',
'Gitaxian Probe':'Free cantrip, adds a spell count and thins; 36/48 Silas. Free spell fuels Flusterstorm storm count and Breach.',
'Talisman of Dominance':'U/B mana rock; 34/48 Silas. Tested class (talismans) below the cut.',
'Talisman of Indulgence':'B/R rock; 17/48 Silas, 18/48 Tymna. Same class.',
'Fellwar Stone':'Rock; 16/48 Silas. Tested class below the cut.',
'Last Chance':'Extra turn for 2 mana; 32/48 Silas. A Final Fortune alternative; post-attempt only.',
'Demonic Counsel':'Tutor for a Demon card (Griselbrand) or any card with delirium; 32/48 Silas. For us it would tutor Griselbrand to hand, which is the wrong zone for a polymorph.',
'Otawara, Soaring City':'Legendary land that taps for U (not an Island, so no fetch) with channel {3}{U}, discard: bounce an artifact, creature, enchantment or planeswalker, costing {1} less per legendary creature (Rograkh: {2}{U}). 46/48 Silas, 48/48 Ishai. Only a one-colour land, but with an ability; use it as a U source that can also bounce a blocker/Staff-answer permanent. Already in research/01-02 pools.',
'Undercity Sewers':'U/B surveil land; multi-colour, fixes both; 20/48 Silas. Fits the owner rule on multi-colour lands (enters tapped, surveil).',
'Steam Vents':'Blue/red shockland, fetchable; 10/48 Silas, 48/48 Ishai. We play no Steam Vents; the engine models it (research/16). A fetch target we lack.',
'Raucous Theater':'B/R surveil land (tapped); 14/48 Tevesh, 12/48 Tymna. Multi-colour tapped land: cheap test.',
'Blazemire Verge':'B/R verge land (untapped when it has a Swamp or Mountain); 22/48 Tevesh. Multi-colour and mostly untapped: cheap test.',
'Blightstep Pathway // Searstep Pathway':'B/R pathway land (untapped, either colour); 36/48 Tevesh. Multi-colour and untapped: cheap test.',
'Prismatic Vista':'Fetches any basic; 33/48 Tevesh. Needs basics in the deck: we run none.',
'Spire of Industry':'Any colour if we control an artifact; 28/48 Tevesh. Rainbow in an artifact deck.',
'Emergence Zone':'Colourless land: {1},T, sacrifice: cast spells this turn as though they had flash. 31/48 Tymna. Lets sorcery polymorphs (Polymorph, Transmogrify, Reality Scramble, Divergent) be cast at the end of the opponent turn, but costs a land plus 1 mana and taps for no colour. Never in an earlier pool: test.',
'Shatterskull Smashing // Shatterskull, the Hammer Pass':'Red MDFC land/spell; 33/48 Tevesh, 22/48 Reyhan. Counts as a land that can be a spell; red mono tapped land otherwise.',
'Fell the Profane // Fell Mire':'Black MDFC, a land (taps for B) or removal; 30/48 Tevesh. Pays life/tempo; marginal.',
'Sundering Eruption // Volcanic Fissure':'Red MDFC; 22/48 Reyhan.',
'Entomb':'Puts Griselbrand in the graveyard for Reanimate; 60/228 total, 24/48 Tymna. Research/18 retests reanimation; here as a signal.',
'Reanimate':'Back-up route to Griselbrand/Sire; 34/36 Reyhan decks, 11/48 Tevesh. Research/18 tests it.',
'Animate Dead':'Reanimation; 19/36 Reyhan decks. Research/18 tests the reanimation package.',
'Necromancy':'Reanimation, Reyhan decks.',
'Lively Dirge':'Reyhan build: Entomb-type spell. Not our plan.',
'Dread Return':'Reyhan reanimation; flashback needs 3 creatures: not for a no-creature deck.',
'Cabal Therapy':'Reyhan only.',
'Lightning Bolt':'Rare in the field.',
'Strike It Rich':'6/48 Silas. Tested class below the cut.',
'Curse of Opulence':'Rock-ish; 39/48 Ishai. Tested class below the cut.',
'Warrior\'s Oath':'Extra combat/turn; 17/48 Silas.',
'Chromatic Star':'Free artifact cantrip; 19/48 Silas, fixes and replaces itself. Fuels Breach with a cheap artifact.',
'Intuition':'Pile tutor for Breach/Brain Freeze/ LED; 48/48 Ishai. Blue; finds the combo with Breach graveyard.',
'Gifts Ungiven':'Pile tutor; Ishai 48/48.',
'Mystic Remora':'Card advantage on opponent\'s spells; 48/48 Silas, Ishai. Not part of our one-turn plan.',
'Rhystic Study':'Same.',
'Copy Enchantment':'Ishai only: Necropotence copy / Breach copy for 3 mana. Interesting: it is a second Necropotence/Breach for the same slot; 10/48 Silas.',
'Sink into Stupor // Soporific Springs':'Ishai: blue MDFC bounce/land.',
'Into the Flood Maw':'Ishai/Silas. Blue Farm tools; not for us.',
'Flash Photography':'Ishai: counter-clone for a spell.',
'Mirrormade':'Ishai: clone.',
'Disrupting Shoal':'Tested: answers only 4-7% of Blue Farm free counters.',
'Windswept Heath':'Fetches Forest/Plains: not usable.',
'Relic of Legends':'Ishai: mana for legendary creature tap; Rograkh is legendary, tap taps another creature -> would compete with Mantle/Drum for Rograkh\'s tap (owner rule on Rograkh tap).',
'Guild Artisan':'Tymna: background.',
'The One Ring':'Tevesh decks 43/48 + 9/48 Silas. Colourless protection/draw; 4 mana: only in turn-3 plans.',
'Urza\'s Saga':'Land that makes constructs; Tevesh 45/48. Artifact land.',
'Mount Doom':'Legendary land that makes a Wrath (destroy each creature that is not legendary) after chapters; Tevesh stax plan, Rograkh is legendary. Not for us.',
'Tezzeret, Cruel Captain':'Planeswalker, Tevesh 43/48: artifact value. No.',
'Commandeer':'Free (exile two blue cards) steal-a-spell counter for noncreature spells; Silas 21/48, Ishai 48/48. Blue Farm plays it in 16/48 lists. We play no stand-alone version. Needs blue cards to pitch.',
'Tangle Wire':'Tevesh stax piece (taps our permanents). Not for us.',
'Blood Moon':'Tevesh stax piece. Not for us.',
'Karn, the Great Creator':'Tevesh artifact/stax planeswalker. Not for us.',
'Blasphemous Act':'Tevesh sweeper. Not for us.',
'Toxic Deluge':'Tevesh sweeper. Not for us.',
'Deadly Rollick':'Free removal when we control a commander; 45/48 Tevesh decks. Rarely relevant (kills their creature).',
}
import re
pool=set()
for f in ['../01_overnight_climb/cands.txt','../02_best_list_search/final/cands_plus.txt','../02_best_list_search/cands.txt']:
    for l in open(f,encoding='utf8'):
        l=l.strip()
        if l and not l.startswith('#'): pool.add(re.sub(r'^\d+ ','',l).split(' // ')[0])
rows=[]
for c in set().union(*[C[g] for g in G]):
    if c in ours: continue
    t=T.get(c,{}); tl=t.get('t','?'); ci=t.get('ci','?')
    if 'Basic' in tl: continue
    if 'Creature' in tl and c!='Griselbrand': continue
    if ci!='?' and set(ci)-set('UBR'): continue
    rows.append((c,tl,t.get('cmc'),[C[g][c] for g in G],sum(C[g][c] for g in G)))
rows.sort(key=lambda r:-(r[3][0]+r[3][1]+0.5*(r[3][2]+r[3][3]+r[3][4])))
L=['# Candidate cards (Rograkh / Grixis turbo lists vs our list)','',
'Source: 228 Rograkh decklists from EDHTop16 (see lists/, each file has its URL). Groups (48 = the 48 best-placed lists EDHTop16 shows for the pairing):',
'- **Silas** = Rograkh + Silas Renn (48 lists, U/B/R, Necropotence + Underworld Breach + LED + Thassa\'s Oracle: no polymorph at all)',
'- **Tevesh** = Rograkh + Tevesh Szat (48 lists, B/R, **polymorph build**: Transmogrify 43, Reality Scramble 43, Divergent Transformations 42, Lukka 43, LED 48; polymorph targets are Sire of Insanity / Valgavoth, not Griselbrand)',
'- **Tymna** = Rograkh + Tymna (48, Mardu: white cards ignored below), **Ishai** = Rograkh + Ishai (48, Jeskai: blue/red parts only), **Reyhan** = Rograkh + Reyhan (36, reanimator/Breach).',
'- Rograkh + Thrasios (48 lists, green creature deck) was fetched but ignored here; Dargo/Ardenn/Jeska pages had 6/3/1 lists (saved, not counted).','',
'Rules applied: creatures dropped (except Griselbrand: nobody plays it), cards outside U/B/R dropped, cards we already play dropped. Columns are number of lists that play the card.','',
'| Rank | Card | Type | MV | Silas /48 | Tevesh /48 | Tymna /48 | Ishai /48 | Reyhan /36 | Total /228 | In earlier optimizer pool (research/01-02) | What it does for a deck like ours |','|---|---|---|---|---|---|---|---|---|---|---|---|']
k=0
for c,tl,mv,cs,tot in rows[:90]:
    k+=1
    L.append(f"| {k} | {c} | {tl.split(' // ')[0]} | {int(mv) if mv is not None else '?'} | "+' | '.join(map(str,cs))+f" | {tot} | {'yes' if c.split(' // ')[0] in pool else 'NO'} | {R.get(c,'stax/value piece of that archetype; not relevant to a one-turn plan')} |")
tot=collections.Counter()
for g in D:
    for s in D[g]:
        for c in s: tot[c]+=1
L+=['','## Cards we play that none of the Rograkh decks play','']
L.append('Checked over all 276 lists (all pairings). Cards at zero:')
L.append(', '.join(sorted(c for c in ours if tot[c]==0))+'.')
L.append('')
L.append('Cards we play that appear in 1-12 of the 276 lists: '+', '.join(f"{c} ({tot[c]})" for c in sorted(ours,key=lambda c:tot[c]) if 0<tot[c]<=12)+'.')
L+=['','Notes on the zero cards: Griselbrand, Polymorph, Chaos Mutation, Ricochet Trap, Personal Tutor, Underground River, Ebon Stronghold are absent from every list. Polymorph and Chaos Mutation are blue/red spells; the Tevesh decks cannot cast Polymorph (no blue), and no deck pairs Rograkh with Griselbrand, so the field has no Griselbrand polymorph deck to copy. Transmogrify, Reality Scramble, Divergent Transformations and Lukka are all in the Tevesh decks, which confirms our package of polymorph spells; Gamble (48/48), Seething Song (42), Pyretic Ritual (42), Desperate Ritual (36), Tainted Pact (34), Diabolic Intent (47) also match the Tevesh builds.','','## Notable creature packages (one line each, not for us)','- Silas: Thassa\'s Oracle, Valley Floodcaller, Simian Spirit Guide, Ragavan, Birgi, Hexing Squelcher (Tainted Fish / Oracle finish).','- Tevesh: Sire of Insanity + Valgavoth, Terror Eater as the polymorph/reanimate targets (each end step both players discard; Valgavoth exiles opposing graveyards).','- Ishai: Clever Impersonator, Mockingbird, Faerie Mastermind, Hullbreaker Horror, Subtlety, Phyrexian Metamorph.','- Tymna: Lotho, Esper Sentinel, Ranger-Captain of Eos, Voice of Victory, Orcish Bowmasters, Grand Abolisher, Tataru Taru.']
open('candidates.md','w',encoding='utf8').write('\n'.join(L))
print(len(L))
