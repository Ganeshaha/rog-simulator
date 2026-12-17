# print only the first-list log of each shown game (or second with arg 2)
import sys,re
t=open(sys.argv[1],encoding='utf-8',errors='replace').read()
which=sys.argv[2] if len(sys.argv)>2 else '1'
for g in t.split('\n=== ')[1:]:
    head,rest=g.split('\n',1)
    parts=re.split(r'\n--- [^\n]*\n',"\n"+rest)
    print('=== '+head)
    if which in('1','b'): print(parts[1].rstrip())
    if which in('2','b'): print('  ---- second'); print(parts[2].rstrip())
