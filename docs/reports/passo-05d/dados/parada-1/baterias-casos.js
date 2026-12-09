// Os locais (arquivo:linha) citados nas baterias vivas, cruzados com as chamadas que mudam no passo 5d.
const fs = require('fs');
const [REPO, MUD] = process.argv.slice(2);
const s = fs.readFileSync(`${REPO}/tools/precisao/telas.js`, 'utf8');
const F2 = s.match(/FASE2 = '([^']+)'/)[1], ST = s.match(/STUDIO = '([^']+)'/)[1];
const m = JSON.parse(fs.readFileSync(MUD, 'utf8'));
const changed = new Map([...m.hc.todas.chamadas, ...m.rt.todas.chamadas].map(c => [c.local, c]));
let total = 0;
for (const b of s.matchAll(/nome: '([^']+)', arquivo: (`[^`]+`|'[^']+')/g)) {
  const f = `${REPO}/${b[2].slice(1, -1).replace('${FASE2}', F2).replace('${STUDIO}', ST)}`;
  const locais = [...new Set([...fs.readFileSync(f, 'utf8').matchAll(/['"`]((?:hc|src|crates|tests)\/[\w./-]+\.(?:py|rs):\d+)/g)].map(x => x[1]))];
  total += locais.length;
  const hits = locais.filter(l => changed.has(l));
  console.log(`${b[1]}: ${locais.length} locais citados; mudam: ${hits.length}`, hits.map(l => `${l} ${changed.get(l).texto.slice(0, 40)} ${changed.get(l).antes} -> ${changed.get(l).depois}`));
}
console.log('total de locais citados', total);
