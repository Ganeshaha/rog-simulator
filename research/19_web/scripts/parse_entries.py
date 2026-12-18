import re,sys,json,html as H
MONTHS=['January','February','March','April','May','June','July','August','September','October','November','December']
def unhtml(t): return H.unescape(re.sub(r'<[^>]+>','',t)).strip()
def entries(h):
    out=[]
    rx=re.compile(r'<a [^>]*href="(/tournament/([^"/]+)/decklist/([^"/]+))"[^>]*>([\s\S]*?)</a>\s*<a [^>]*>([\s\S]*?)</a>\s*<span[^>]*>([\s\S]*?)</span>([\s\S]*?)(?=<div data-slot="card"|<button|$)')
    for m in rx.finditer(h):
        url,t,p,player,event,dt,rest=m.groups()
        d=re.search(r'(\w+) (\d+)\w* (\d{4})',unhtml(dt)); tail=unhtml(rest)
        st=re.search(r'(\d+)\w*\s*/\s*(\d+) players',tail)
        out.append(dict(url=url,event=re.sub(r'\s+',' ',unhtml(event)),date=f"{d[3]}-{MONTHS.index(d[1])+1:02d}-{int(d[2]):02d}" if d else None,standing=int(st[1]) if st else None,players=int(st[2]) if st else None))
    return out
def cards(h):
    return [(int(c),json.loads(n)) for c,n in re.findall(r'\{"count":(\d+),"spice":[^,]*,"commanderPlayRate":[^,]*,"card":\{"id":"[^"]*","name":("(?:[^"\\]|\\.)*")',h)]
if __name__=='__main__':
    e=entries(open(sys.argv[1],encoding='utf8').read())
    for x in e: print(x['date'],x['standing'],x['players'],x['event'],x['url'])
    print(len(e))
