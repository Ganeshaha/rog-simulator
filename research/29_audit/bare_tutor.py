import re,sys
T={'VAMP','MYSTICAL','SEAL','DT','INTENT','GAMBLE','WISHCLAW','BESEECH','PERSONAL'}
txt=open(sys.argv[1]).read().split('--- game ')[1:]
att=bare=bare_tut=prot_tut=0; byturn={}
for g in txt:
    m=re.search(r'  T(\d): WIN: (.*)\n((?:     .*\n)*)',g)
    if not m: continue
    att+=1; t=int(m.group(1)); body=m.group(3)
    b=re.search(r'backup in hand: (.*)',body)
    st=re.search(r'state: .*?hand=([^|]*)\|',body)
    hand=set(st.group(1).split(',')) if st else set()
    has_t=bool(hand & T)
    if (not b) or b.group(1).strip()=="none":
        bare+=1
        if has_t: bare_tut+=1; byturn[t]=byturn.get(t,0)+1
    elif has_t: prot_tut+=1
print('attempts',att,'bare',bare,'bare with an unused tutor in hand',bare_tut,'by turn',byturn,'protected with unused tutor',prot_tut)
