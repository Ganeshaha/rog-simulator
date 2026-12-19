import random,sys
LANDS=set("""Bloodstained Mire,Ancient Tomb,Underground Sea,Volcanic Island,Thran Quarry,Starting Town,Blazemire Verge,Forbidden Orchard,Svyelunite Temple,Marsh Flats,Scalding Tarn,City of Brass,Blackcleave Cliffs,Command Tower,Badlands,Luxury Suite,Exotic Orchard,Misty Rainforest,Polluted Delta,Saprazzan Skerry,Arid Mesa,Sandstone Needle,Mana Confluence,Peat Bog,Crystal Vein,Phyrexian Tower,Gemstone Caverns,Wooded Foothills,Blood Crypt,Verdant Catacombs,City of Traitors,Gemstone Mine,Ebon Stronghold,Flooded Strand,Steam Vents""".split(','))
filt,seed,n=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
L=[l for l in open('loss.txt',encoding='utf-8') if l.startswith('LOSS') and all(f in l for f in filt.split('&'))]
random.seed(seed)
for i,l in enumerate(random.sample(L,min(n,len(L)))):
    r,head,bf,hand,drawn=l.strip().split(' | ')
    d=[c for c in drawn[7:].split(', ') if c not in LANDS]
    nl=len(drawn[7:].split(', '))-len(d)
    print(f"#{i+1} {r} | {head}\n  {bf}\n  {hand}\n  drawn non-land ({len(d)}, +{nl} lands): {', '.join(d)}\n")
