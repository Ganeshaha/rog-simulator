import re,sys
txt=open(sys.argv[1]).read().split('--- game ')[1:]
n=len(txt); seal_before=seal_same=wish_before=wish_same=vamp=0; att=0
for g in txt:
    m=re.search(r'  T(\d): WIN:',g)
    wt=int(m.group(1)) if m else 99
    if m: att+=1
    for t in re.findall(r'  T(\d)(?: upkeep)?: tutor with Imperial Seal or Scheming Symmetry',g):
        if int(t)<wt: seal_before+=1
        else: seal_same+=1
    for t in re.findall(r'  T(\d)(?: upkeep)?: tutor with Wishclaw',g):
        if int(t)<wt: wish_before+=1
        else: wish_same+=1
print('games',n,'attempts',att)
print('SEAL kind tutor before attempt turn: %.2f%% of games, same turn/after: %.2f%%'%(100*seal_before/n,100*seal_same/n))
print('Wishclaw tutor before attempt turn: %.2f%% of games, same turn/after: %.2f%%'%(100*wish_before/n,100*wish_same/n))
