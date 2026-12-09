// Lista, em cada bateria viva do telas.js, as linhas que leem a lista "para fora" ou os motivos de "sem ligação".
const fs = require('fs');
const s = fs.readFileSync('tools/precisao/telas.js', 'utf8');
const F2 = s.match(/FASE2 = '([^']+)'/)[1], ST = s.match(/STUDIO = '([^']+)'/)[1];
const re = /out_of_project|NO_CANDIDATE|no_candidate|ABOVE_CANDIDATE|fora do projeto|para fora|unresolved|sem candidat|Sem candidat|Fora do projeto|lacuna|Lacuna/;
for (const m of s.matchAll(/nome: '([^']+)', arquivo: (`[^`]+`|'[^']+')/g)) {
  const f = m[2].slice(1, -1).replace('${FASE2}', F2).replace('${STUDIO}', ST);
  const lines = fs.readFileSync(f, 'utf8').split('\n');
  const hits = lines.map((l, i) => [i + 1, l]).filter(([, l]) => re.test(l));
  console.log(`== ${m[1]} (${f}): ${hits.length}`);
  for (const [n, l] of hits.slice(0, 25)) console.log(`  ${n}: ${l.trim().slice(0, 170)}`);
}
