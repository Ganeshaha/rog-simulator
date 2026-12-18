# throwaway tally of existing dumps: attempt class shares and protection, no model
import struct, sys
R='research/21_exploration/runs/full'
names={0:'poly-mix/AdN',1:'necro/breach',2:'poly blue',3:'transmog',4:'divergent',5:'scramble',6:'lukka',7:'reanimate',8:'beseech-poly',9:'beseech-necro',10:'staff new',11:'staff bf',12:'other rean'}
for lab in sys.argv[1:]:
    g=[]
    for s in (101,202,303,404):
        b=open('%s/%s/dump_3farm_removal_%d.bin'%(R,lab,s),'rb').read()
        g+= [struct.unpack_from('<If',b,8*i) for i in range(len(b)//8)]
    n=len(g); cnt={}; res={}; prot={}; cheap={}
    for w,r in g:
        t=w&3
        if t==0 or (w&8): continue
        c=(w>>17)&15
        cnt[c]=cnt.get(c,0)+1; res[c]=res.get(c,0)+r
        cell=(w>>8)&255
        if (cell&3) or ((cell>>2)&3) or (cell&(16|32|128)): prot[c]=prot.get(c,0)+1
        if (cell>>2)&3: cheap[c]=cheap.get(c,0)+1
    tot=sum(cnt.values())
    print(lab,'games',n,'attempts',tot)
    for c in sorted(cnt):
        print('  %-14s %5.1f%% of games  resolve %.3f  any prot %.2f  cheap %.2f'%(names[c],100*cnt[c]/n,res[c]/cnt[c],prot.get(c,0)/cnt[c],cheap.get(c,0)/cnt[c]))
