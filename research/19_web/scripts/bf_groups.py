import glob,json,re,sys,statistics
sys.stdout.reconfigure(encoding='utf8')
FREE={'Force of Will','Force of Negation','Fierce Guardianship','Pact of Negation','Mindbreak Trap','Misdirection','Deflecting Swat','Commandeer','Daze','Disrupting Shoal','Flare of Denial'}
ONE={'Mental Misstep','Flusterstorm','Spell Pierce','An Offer You Can\'t Refuse','Swan Song','Miscast','Dispel','Stern Scolding','Spell Snare','Force Spike','Mana Tithe','Red Elemental Blast','Pyroblast','Redirect Lightning','Annul'}
OTHER={'Silence','Orim\'s Chant','Permission Denied','Trickbind','Abeyance','Counterspell','Mana Drain','Remand','Memory Lapse','Mana Leak','Arcane Denial'}
BOUNCE_REM={'Snapback','Chain of Vapor','Into the Flood Maw','Swords to Plowshares','Path to Exile','Cyclonic Rift','Snuff Out','Fire Covenant','Saw in Half','Deadly Rollick','Snap','Sudden Substitution','Otawara, Soaring City','Orcish Bowmasters','Containment Priest','Fading Hope','Pongify','Rapid Hybridization','Dismember','Lightning Bolt','Brazen Borrower'}
ART={'Chain of Vapor','Into the Flood Maw','Cyclonic Rift','Otawara, Soaring City','Abrade','Fragmentize','Nature\'s Claim','Disenchant','Boseiju, Who Endures','Smash to Smithereens'}
TUT={'Mystical Tutor','Vampiric Tutor','Demonic Tutor','Imperial Seal','Gamble','Grim Tutor','Final Parting','Diabolic Intent','Beseech the Mirror','Intuition','Gifts Ungiven','Lim-Dûl\'s Vault','Wishclaw Talisman','Spellseeker','Personal Tutor'}
PACT={'Demonic Consultation','Tainted Pact'}
TAX={'Rhystic Study','Mystic Remora','Esper Sentinel','Smothering Tithe','Lotho, Corrupt Shirriff','Grand Abolisher'}
def load(p):
    s=set();hdr=open(p,encoding='utf8').read().split('\n')
    for l in hdr:
        if l.startswith('#') or not l.strip(): continue
        s.add(l.strip().split(' ',1)[1])
    return s,hdr[0].split(': ',1)[1],hdr[1]
old=[]
for p in glob.glob('../10_opponents/lists/*.txt'):
    old.append({l.strip().split(' ',1)[1] for l in open(p,encoding='utf8') if l.strip() and not l.startswith('#') and not l.startswith('~~')})
rows=[]
for p in sorted(glob.glob('bf_lists/bf[0-9]*.txt')):
    s,src,h=load(p)
    m=re.search(r'event: (.*?); date (\S+); standing (\d+) of (\d+)',h)
    ev,date,st,n=m.groups()
    dup=max(len(s&o) for o in old)==98
    r=dict(file=p.split('\\')[-1][:-4],src=src,date=date,ev=ev,st=st,n=n,dup=dup,
      a=len(s&FREE),b=len(s&ONE),c=len(s&OTHER),d=len(s&BOUNCE_REM),e=len(s&ART),f=len(s&TUT),p=len(s&PACT),
      dn=sorted(s&BOUNCE_REM),en=sorted(s&ART),fn=sorted(s&TUT),an=sorted(s&FREE),tax=len(s&TAX))
    rows.append(r)
json.dump(rows,open('raw/bf_rows.json','w'),indent=1)
def avg(R,k): return statistics.mean(r[k] for r in R)
for name,R in [('all48',rows),('new26',[r for r in rows if not r['dup']]),('dup22',[r for r in rows if r['dup']])]:
    print(name,len(R),{k:round(avg(R,k),2) for k in 'abcdefp'},'tax',round(avg(R,'tax'),2))
import collections
print('d zero',sum(1 for r in rows if r['d']==0),'e zero',sum(1 for r in rows if r['e']==0), 'e>=1',sum(1 for r in rows if r['e']>=1))
print('d+f combos', collections.Counter((r['d']>0) for r in rows))
# markdown
out=[]
out.append('| # | Source | Date | Place | A free counters | B 1-mana counters | C other counters | D bounce/removal on creature | E artifact answers | F tutors that find an instant | In research/10? | Cards in D | Cards in E |')
out.append('|---|---|---|---|---|---|---|---|---|---|---|---|---|')
for i,r in enumerate(sorted(rows,key=lambda r:r['dup']),1):
    out.append(f"| {i} | {r['src']} | {r['date']} | {r['st']}/{r['n']} | {r['a']} | {r['b']} | {r['c']} | {r['d']} | {r['e']} | {r['f']} | {'yes' if r['dup'] else 'NEW'} | {', '.join(r['dn'])} | {', '.join(r['en'])} |")
open('raw/bf_table.md','w',encoding='utf8').write('\n'.join(out))
