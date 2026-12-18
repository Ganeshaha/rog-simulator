import glob,re,statistics
G={'enter-yard (Entomb, Buried Alive, Unmarked Grave, Final Parting, Lively Dirge, Insatiable Avarice)':["Entomb","Buried Alive","Unmarked Grave","Final Parting","Lively Dirge","Insatiable Avarice"],
'reanimation spells':["Reanimate","Animate Dead","Necromancy","Dance of the Dead","Exhume","Shallow Grave","Corpse Dance","Goryo's Vengeance","Persist","Malakir Rebirth // Malakir Mire","Not Dead After All"],
'discard/sac outlets (non-creature)':["Sacrifice","Bazaar of Baghdad","Saw in Half","Corpse Dance"],
'draw / card advantage':["Necropotence","Peer into the Abyss","Bolas's Citadel","Ad Nauseam","Sensei's Divining Top","Yawgmoth's Will","The One Ring"],
'tutors':["Demonic Tutor","Vampiric Tutor","Grim Tutor","Imperial Seal","Beseech the Queen","Beseech the Mirror","Diabolic Tutor","Dark Petition","Insatiable Avarice","Mastermind's Acquisition","Final Parting","Mausoleum Secrets"]}
L=[]
for f in sorted(glob.glob('lists/k*.txt')):
    L.append({m[2].strip() for l in open(f,encoding='utf8') if not l.startswith('#') and (m:=re.match(r'(\d+) (.+)',l))})
for g,cs in G.items():
    v=[sum(c in s for c in cs) for s in L]
    print(g,round(statistics.mean(v),2),min(v),max(v))
# lists with Exhume / without Shallow
for c in ["Exhume","Shallow Grave","Necropotence","Peer into the Abyss","Yawgmoth's Will","Necromancy","Dance of the Dead","Buried Alive","Unmarked Grave","Final Parting","Corpse Dance","Jet Medallion","Grim Tutor","Beseech the Queen"]:
    print(c,sum(c in s for s in L))
