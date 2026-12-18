import sys,subprocess,json,time,os,re
sys.path.insert(0,os.path.dirname(__file__))
from parse_entries import entries,cards
page,prefix,cmdr=sys.argv[1],sys.argv[2],sys.argv[3]
E=entries(open(page,encoding='utf8').read())
idx=[]
for i,e in enumerate(E,1):
    url='https://edhtop16.com'+e['url']
    r=subprocess.run(['curl','-s','-m','40','-A','rog-simulator/1.0',url],capture_output=True)
    h=r.stdout.decode('utf8','replace')
    c=cards(h)
    tot=sum(n for n,_ in c)
    name=f"{prefix}{i:02d}_{e['date']}_{e['standing']}of{e['players']}"
    print(name,tot,e['event'][:40])
    if tot:
        with open(f'bf_lists/{name}.txt','w',encoding='utf8') as f:
            f.write(f"# source: {url}\n# event: {e['event']}; date {e['date']}; standing {e['standing']} of {e['players']}; commanders: {cmdr}\n")
            for n,nm in c: f.write(f"{n} {nm}\n")
        idx.append(dict(file=name+'.txt',cards=tot,commanders=cmdr,**e))
    time.sleep(0.7)
json.dump(idx,open(f'bf_lists/index_{prefix}.json','w'),indent=1)
