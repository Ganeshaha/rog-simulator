const K=require('../../tools/kinds.js');const d=require('../../data/cards.json');
const final=require('fs').readFileSync(process.argv[2],'utf8').split('\n').map(l=>(l.match(/^\d+\s+(.+?)\s*$/)||[])[1]).filter(Boolean);
const out={};
for(const n of Object.keys(d)){ if(K.NAME2KEY[n]) continue; const c=d[n]; const tl=c.type_line||''; const key=/\bLand\b/.test(tl)?'LAND(auto)':/Artifact/.test(tl)?'ART(auto)':'BLANK_'+((c.colors||[]).reduce((m,x)=>m|({U:1,B:2,R:4}[x]||0),0)); (out[key]=out[key]||[]).push(n+(final.includes(n)?'*':''));}
for(const k of Object.keys(out).sort()) console.log(k+': '+out[k].join('; '));
