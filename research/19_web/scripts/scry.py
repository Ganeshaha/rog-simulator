import json,subprocess,sys,time,os
D=json.load(open('raw/all_lists.json',encoding='utf8'))
names=sorted({c for L in D.values() for s in L for c in s})
cache='raw/scry_types.json'
T=json.load(open(cache)) if os.path.exists(cache) else {}
todo=[n for n in names if n not in T]
for i in range(0,len(todo),75):
    ch=todo[i:i+75]
    body=json.dumps({'identifiers':[{'name':n.split(' // ')[0]} for n in ch]})
    r=subprocess.run(['curl','-s','-m','60','-A','rog-simulator/1.0','-H','Accept: application/json','-H','Content-Type: application/json','-d',body,'https://api.scryfall.com/cards/collection'],capture_output=True)
    j=json.loads(r.stdout.decode('utf8'))
    for c in j['data']:
        key=[n for n in ch if n.split(' // ')[0]==c['name'].split(' // ')[0]]
        v=dict(t=c['type_line'],cmc=c['cmc'],ci=''.join(c['color_identity']),o=c.get('oracle_text','') or ' // '.join(f.get('oracle_text','') for f in c.get('card_faces',[])))
        for k in key+[c['name']]: T[k]=v
    for nf in j.get('not_found',[]): print('nf',nf)
    time.sleep(0.2)
json.dump(T,open(cache,'w'))
print(len(T),len(names))
