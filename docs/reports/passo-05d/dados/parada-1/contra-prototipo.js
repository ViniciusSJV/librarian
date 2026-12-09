// Compara, por ocorrência (path@início-fim), as chamadas que mudam aqui e no protótipo da documentação 5d.
const fs = require('fs');
const [S, P] = process.argv.slice(2);
const mine = JSON.parse(fs.readFileSync(`${S}/mudancas.json`, 'utf8'));
const readP = f => fs.readFileSync(`${P}/${f}.jsonl`, 'utf8').trim().split('\n').slice(1).map(JSON.parse);
const cert = x => {
  if (x.res.startsWith('ruled_out') || x.res === 'out_of_chain') return 'fora';
  if (x.res === 'no_candidate' || x.res === 'above_limit') return 'lacuna';
  if (x.res === 'homonym' || x.res === 'overrides') return 'tracejada';
  if (x.res === 'linked') { if (x.targets.length !== 1 || x.how === 'unique') return 'tracejada'; if (!x.test_caller && x.targets[0].test) return 'tracejada'; return 'cheia'; }
  return x.res;
};
const pairs = { m1: 'C', m2: 'Q2', m3: 'Q3', m4: 'Q4', todas: 'todas' };
for (const p of ['hc', 'rt']) {
  const z = readP(`${p}-zero`);
  for (const [m, v] of Object.entries(pairs)) {
    const b = readP(`${p}-${v}`), set = new Set();
    for (let i = 0; i < z.length; i++) {
      const x = z[i], y = b[i];
      if (cert(x) !== cert(y) || x.res !== y.res || JSON.stringify(x.targets.map(t => t.id)) !== JSON.stringify(y.targets.map(t => t.id))) set.add(`${x.path}@${x.start}-${x.end}`);
    }
    const my = new Set(mine[p][m].chamadas.map(c => c.occ));
    const soP = [...set].filter(o => !my.has(o)), soM = [...my].filter(o => !set.has(o));
    console.log(`${p} ${m}: aqui ${my.size}, protótipo ${set.size}, só no protótipo ${soP.length}, só aqui ${soM.length}`, soP.slice(0, 5), soM.slice(0, 5));
  }
}
