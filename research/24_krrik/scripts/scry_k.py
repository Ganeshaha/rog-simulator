import json,subprocess,time,os,re
rows=json.load(open('freq.json'))['rows']
C=json.load(open('../../data/cards.json',encoding='utf8'))
old=json.load(open('../19_web/raw/scry_types.json',encoding='utf8')) if os.path.exists('../19_web/raw/scry_types.json') else {}
T={}
for c,n,t,o,k in rows:
    if c in C: T[c]=dict(t=C[c]['type_line'],cmc=C[c]['cmc'],o=C[c].get('oracle_text',''))
    elif c in old: T[c]=old[c]
todo=[c for c,*_ in rows if c not in T]
for i in range(0,len(todo),75):
    ch=todo[i:i+75]
    body=json.dumps({'identifiers':[{'name':n.split(' // ')[0]} for n in ch]})
    r=subprocess.run(['curl','-s','-m','60','-A','rog-simulator/1.0','-H','Accept: application/json','-H','Content-Type: application/json','-d',body,'https://api.scryfall.com/cards/collection'],capture_output=True)
    j=json.loads(r.stdout.decode('utf8'))
    for c in j['data']:
        v=dict(t=c['type_line'],cmc=c['cmc'],o=c.get('oracle_text','') or ' // '.join(f.get('oracle_text','') for f in c.get('card_faces',[])))
        for n in ch:
            if n.split(' // ')[0]==c['name'].split(' // ')[0]: T[n]=v
    for nf in j.get('not_found',[]): print('nf',nf)
    time.sleep(0.2)
json.dump(T,open('types.json','w',encoding='utf8'))
print(len(T),len(rows))
