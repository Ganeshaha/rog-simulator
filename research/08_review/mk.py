# usage: mk.py out.txt "Old=>New" ["Old2=>New2" ...]   (writes research/08_review/<out>)
import sys
src=open('research/04_recheck/final.txt',encoding='utf-8').read().split('\n')
for sw in sys.argv[2:]:
    a,b=sw.split('=>'); hit=False
    for i,l in enumerate(src):
        if l.strip()=='1 '+a: src[i]='1 '+b; hit=True
    if not hit: sys.exit('not in list: '+a)
open('research/08_review/'+sys.argv[1],'w',encoding='utf-8',newline='\n').write('\n'.join(src))
