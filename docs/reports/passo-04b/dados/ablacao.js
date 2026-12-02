const fs=require('fs');const S=process.argv[2];
const load=f=>fs.readFileSync(f,'utf8').trim().split('\n').map(JSON.parse);
const key=c=>c.observer+'|'+c.occ;const sig=c=>JSON.stringify([c.res,c.how,c.targets]);
const base=new Map(load(`${S}/calls-rt.base.jsonl`).map(c=>[key(c),c]));
const all=load(`${S}/calls-rt.jsonl`).filter(c=>sig(c)!==sig(base.get(key(c))));
const need={};for(const c of all)need[key(c)]=[];
for(const p of ['P1','P2','P3','P4','P5','P6']){const m=new Map(load(`${S}/calls-rt.off${p}.jsonl`).map(c=>[key(c),c]));
 let extra=0;for(const c of m.values()){const b=base.get(key(c));if(sig(c)!==sig(b)&&!(key(c) in need))extra++;}
 for(const k of Object.keys(need)) if(sig(m.get(k))===sig(base.get(k))) need[k].push(p);
 console.log(p,'desligado: mudancas que somem',Object.values(need).filter(v=>v.includes(p)).length,'mudancas novas',extra);}
const combo={};for(const c of all){const t=need[key(c)].join('+')||'(nenhum sozinho)';combo[t]=(combo[t]||0)+1}
console.log(combo);
const rows=[];for(const c of all)rows.push({at:c.path+':'+c.line,text:c.text.split('\n')[0].slice(0,70),padroes:need[key(c)],alvo:c.targets[0].label,antes:(b=>`${b.res}${b.how?':'+b.how:''} (${b.targets.length})`)(base.get(key(c))),occ:c.occ,observer:c.observer});
fs.writeFileSync(`${S}/mudancas-rt.json`,JSON.stringify(rows,null,1));
