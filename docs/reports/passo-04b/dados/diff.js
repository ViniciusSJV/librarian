const fs=require('fs');const S=process.argv[2];const sfx=process.argv[3]||'';
const load=f=>fs.readFileSync(f,'utf8').trim().split('\n').map(JSON.parse);
const cert=c=>{ // certainty as v2.rs maps it (test mark aside)
 if(c.res.startsWith('ruled_out')||c.res==='out_of_chain')return 'fora';
 if(c.res==='linked'&&c.targets.length===1)return c.how==='unique'?'tracejada(unique)':'cheia';
 if(c.res==='linked'||c.res==='homonym'||c.res==='overrides')return c.targets.length?'tracejada':'lacuna';
 return 'lacuna';};
const out={};
for(const l of ['hc','rt']){const A=load(`${S}/calls-${l}.base.jsonl`),B=load(`${S}/calls-${l}${sfx}.jsonl`);
 const key=c=>c.observer+'|'+c.occ;const m=new Map(A.map(c=>[key(c),c]));const ch=[];
 if(A.length!==B.length)console.log(l,'COUNT DIFF',A.length,B.length);
 for(const b of B){const a=m.get(key(b));const sa=JSON.stringify([a.res,a.how,a.targets]),sb=JSON.stringify([b.res,b.how,b.targets]);if(sa!==sb)ch.push({a,b});}
 const k={};for(const {a,b} of ch){const t=`${cert(a)} [${a.res}${a.how?':'+a.how:''}${a.targets.length>1?' n='+a.targets.length:''}] -> ${cert(b)} [${b.res}${b.how?':'+b.how:''}${b.targets.length>1?' n='+b.targets.length:''}]`;k[t]=(k[t]||0)+1;}
 console.log(l,'mudam',ch.length,k);out[l]=ch;}
fs.writeFileSync(`${S}/mudancas${sfx}.json`,JSON.stringify(out));
